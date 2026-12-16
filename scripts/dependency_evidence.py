"""Evidence for locked dependency notices; not a legal-compliance opinion."""
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import tomllib
from urllib.error import HTTPError, URLError
from urllib.request import urlopen

NOTICE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE")
# Only known packages whose registry archives omit a standalone notice.
UPSTREAM = {
    ("alloc-stdlib", "0.3.0"): "dropbox/rust-alloc-no-stdlib",
    ("webview2-com", "0.39.1"): "wravery/webview2-rs",
    ("webview2-com-macros", "0.8.1"): "wravery/webview2-rs",
    ("webview2-com-sys", "0.39.1"): "wravery/webview2-rs",
}


def notice_files(source, destination, declared_file=None):
    """Copy original notices, including an explicit Cargo license-file."""
    source = source.resolve()
    files = [p for p in source.iterdir() if p.is_file()
             and p.name.upper().startswith(NOTICE_PREFIXES)]
    if declared_file:
        path = (source / declared_file).resolve()
        if path.is_file() and path.is_relative_to(source):
            files.append(path)
    copied = {}
    for path in sorted(set(files)):
        if not path.resolve().is_relative_to(source):
            raise ValueError(f"Notice escapes package: {path.name}")
        destination.mkdir(parents=True, exist_ok=True)
        data = path.read_bytes()
        if not data.strip():
            continue
        if path.name in copied and copied[path.name] != hashlib.sha256(data).hexdigest():
            raise ValueError(f"Conflicting notice names: {path.name}")
        shutil.copy2(path, destination / path.name)
        copied[path.name] = hashlib.sha256(data).hexdigest()
    return copied


def pinned_notice(package, source, destination):
    """Use only the crate's published VCS revision, never a floating branch."""
    repository = UPSTREAM.get((package["name"], package["version"]))
    vcs = source / ".cargo_vcs_info.json"
    if not repository or not vcs.is_file():
        return None
    info = json.loads(vcs.read_text(encoding="utf-8"))
    revision = info.get("git", {}).get("sha1", "")
    if not re.fullmatch(r"[a-f0-9]{40}", revision) or info.get("git", {}).get("dirty"):
        return None
    subdir = PurePosixPath(info.get("path_in_vcs", ""))
    if subdir.is_absolute() or ".." in subdir.parts or not all(
        re.fullmatch(r"[A-Za-z0-9_.-]+", part) for part in subdir.parts
    ):
        raise ValueError("Invalid crate VCS path")
    base = f"https://raw.githubusercontent.com/{repository}/{revision}/"
    for folder in dict.fromkeys((subdir, PurePosixPath("."))):
        for name in ("LICENSE", "LICENSE.md", "LICENSE.txt", "COPYING"):
            url = base + str(folder / name)
            try:
                with urlopen(url, timeout=8) as response:
                    data = response.read(262145)
                    if len(data) > 262144 or not data.strip():
                        raise ValueError("Invalid upstream notice size")
            except HTTPError as error:
                if error.code == 404:
                    continue
                raise
            except URLError as error:
                raise RuntimeError(f"Cannot retrieve pinned notice {url}") from error
            destination.mkdir(parents=True, exist_ok=True)
            filename = "UPSTREAM-" + name
            (destination / filename).write_bytes(data)
            return {"url": url, "revision": revision, "file": filename,
                    "sha256": hashlib.sha256(data).hexdigest()}
    return None


def locked_crates(lockfile):
    packages = tomllib.loads(lockfile.read_text(encoding="utf-8"))["package"]
    return {(p["name"], p["version"], p.get("source")): p.get("checksum") for p in packages}


def copy_mpl_archive(package, source, checksum, destination):
    """Preserve exact registry source bytes, checked against Cargo.lock."""
    filename = f'{package["name"]}-{package["version"]}.crate'
    archive = source.parent.parent.parent / "cache" / source.parent.name / filename
    if not checksum or not archive.is_file():
        raise ValueError(f"Locked source archive unavailable: {filename}")
    if hashlib.sha256(archive.read_bytes()).hexdigest() != checksum:
        raise ValueError(f"Locked source archive checksum mismatch: {filename}")
    destination.mkdir(parents=True, exist_ok=True)
    shutil.copy2(archive, destination / filename)
    return filename


def rust_evidence(meta, lockfile, output):
    locks = locked_crates(lockfile)
    packages = [p for p in meta["packages"] if p["id"] not in meta["workspace_members"]]
    # The published MPL text in cssparser is the same license identifier
    # declared by selectors. Do not manufacture a copyright notice.
    mpl = next((Path(p["manifest_path"]).parent / "LICENSE" for p in packages
                if p["name"] == "cssparser" and p["license"] == "MPL-2.0"), None)
    records, errors = [], []
    for p in sorted(packages, key=lambda p: (p["name"], p["version"])):
        name = f'{p["name"]}-{p["version"]}'
        source = Path(p["manifest_path"]).parent
        dest = output / "third-party" / "rust" / name
        license_id = p.get("license")
        checksum = locks.get((p["name"], p["version"], p.get("source")))
        record = {"ecosystem": "Rust", "name": p["name"], "version": p["version"],
                  "license": license_id, "declared_license_file": p.get("license_file"),
                  "repository": p.get("repository"), "registry_checksum": checksum,
                  "scope": "target-filtered Cargo resolution (conservative, includes build dependencies)",
                  "notices": {}, "status": "incomplete"}
        records.append(record)
        try:
            if not checksum or not (license_id or p.get("license_file")):
                raise ValueError("Missing locked provenance or license metadata")
            record["notices"] = notice_files(source, dest, p.get("license_file"))
            if not record["notices"]:
                if p["name"] == "selectors" and license_id == "MPL-2.0" and mpl and mpl.is_file():
                    data = mpl.read_bytes()
                    if b"Mozilla Public License Version 2.0" not in data:
                        raise ValueError("MPL license reference text mismatch")
                    dest.mkdir(parents=True, exist_ok=True)
                    (dest / "MPL-2.0.txt").write_bytes(data)
                    record["notices"]["MPL-2.0.txt"] = hashlib.sha256(data).hexdigest()
                    record["notice_origin"] = "MPL-2.0 text from locked cssparser; original crate source retained"
                else:
                    upstream = pinned_notice(p, source, dest)
                    if upstream:
                        record["notices"][upstream["file"]] = upstream["sha256"]
                        record["notice_origin"] = upstream
            if not record["notices"]:
                raise ValueError("No verifiable notice text")
            if license_id and "MPL-2.0" in license_id:
                record["source_archive"] = copy_mpl_archive(p, source, checksum, dest / "source")
                record["source_archive_sha256"] = checksum
            record["status"] = "evidence-collected"
        except (OSError, ValueError, RuntimeError) as error:
            record["error"] = str(error)
            errors.append(f"Rust {name}: {error}")
    return records, errors


def frontend_inventory(app):
    # SvelteKit's adapter may move the client output. The server-side
    # build report is deliberately never used as evidence for the client.
    paths = [app / "build" / "third-party-licenses.json",
             app / ".svelte-kit" / "output" / "client" / "third-party-licenses.json"]
    available = [p for p in paths if p.is_file()]
    if not available:
        raise ValueError("Vite client license inventory missing")
    rows = json.loads(available[0].read_text(encoding="utf-8"))
    if not isinstance(rows, list) or not rows:
        raise ValueError("Empty Vite client license inventory")
    lock = json.loads((app / "package-lock.json").read_text(encoding="utf-8"))["packages"]
    installed = {}
    for rel, item in sorted(lock.items()):
        if not rel:
            continue
        manifest = app / rel / "package.json"
        if manifest.is_file():
            p = json.loads(manifest.read_text(encoding="utf-8"))
            key = (p.get("name"), p.get("version"))
            if p.get("version") != item.get("version"):
                raise ValueError(f"Installed npm version differs from lock: {rel}")
            installed.setdefault(key, []).append((rel, p, item))
    seen = set()
    for row in rows:
        key = (row.get("name"), row.get("version"))
        if key in seen or key not in installed:
            raise ValueError(f"Duplicate or unlocked bundle dependency: {key}")
        seen.add(key)
        if not isinstance(row.get("identifier"), str) or not row["identifier"].strip():
            raise ValueError(f"Bundled dependency license identifier missing: {key}")
    if not {"three", "svelte", "@tauri-apps/api"}.issubset({name for name, _ in seen}):
        raise ValueError("Client inventory omits expected application dependencies")
    return rows, installed


def npm_evidence(app, output):
    rows, installed = frontend_inventory(app)
    bundle = {(p["name"], p["version"]): p for p in rows}
    (output / "FRONTEND-BUNDLE-LICENSES.json").write_text(
        json.dumps(rows, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    records, errors = [], []
    for key, entries in sorted(installed.items()):
        for rel, p, lock in entries:
            source = app / rel
            dest = output / "third-party" / "npm" / rel
            bundled = key in bundle
            record = {"ecosystem": "npm", "name": key[0], "version": key[1],
                      "license": p.get("license"), "lock_integrity": lock.get("integrity"),
                      "package_path": rel, "scope": "Vite client bundle" if bundled else
                      "not listed by Vite client report; installed build dependency or other use",
                      "status": "incomplete", "notices": {}}
            records.append(record)
            try:
                record["notices"] = notice_files(source, dest)
                if bundled and not record["notices"]:
                    original = bundle[key].get("text")
                    if isinstance(original, str) and original.strip():
                        data = original.encode("utf-8")
                        dest.mkdir(parents=True, exist_ok=True)
                        (dest / "VITE-LICENSE.txt").write_bytes(data)
                        record["notices"]["VITE-LICENSE.txt"] = hashlib.sha256(data).hexdigest()
                        record["notice_origin"] = "Vite client report from installed locked package"
                if bundled and (not record["notices"] or not record["lock_integrity"]):
                    raise ValueError("Bundled notice or lock integrity missing")
                if bundled and "MPL-2.0" in str(bundle[key]["identifier"]):
                    raise ValueError("Bundled MPL npm package requires explicit source archive review")
                record["status"] = ("evidence-collected" if record["notices"] else
                                    "not-in-client-report; notice-unavailable")
            except (OSError, ValueError) as error:
                record["error"] = str(error)
                errors.append(f"npm {key}: {error}")
    return records, errors
