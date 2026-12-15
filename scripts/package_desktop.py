"""Package the unsigned GUI development preview with available dependency notices."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "apps/desktop"
TARGET = "x86_64-pc-windows-msvc"
SOURCE = ROOT / "target" / TARGET / "debug" / "folyari-desktop.exe"
OUTPUT = ROOT / "target" / "desktop-preview"

def notices(source, destination):
    destination.mkdir(parents=True, exist_ok=True)
    files = [p for p in source.iterdir() if p.is_file() and p.name.upper().startswith(
        ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE"))]
    for path in files:
        shutil.copy2(path, destination / path.name)
    return ", ".join(sorted(p.name for p in files)) or "see upstream"

def main():
    if OUTPUT.exists():
        shutil.rmtree(OUTPUT)
    OUTPUT.mkdir(parents=True)
    data = SOURCE.read_bytes()
    pe = int.from_bytes(data[60:64], "little")
    assert data[:2] == b"MZ" and data[pe:pe+6] == b"PE\0\0\x64\x86"
    shutil.copy2(SOURCE, OUTPUT / "FOLYARI.exe")
    shutil.copy2(ROOT / "LICENSE", OUTPUT / "LICENSE")
    rows = []
    # Cargo emits UTF-8 JSON, regardless of the Windows ANSI code page.
    meta = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET],
        cwd=ROOT, encoding="utf-8"))
    version = next(p["version"] for p in meta["packages"] if p["name"] == "folyari-desktop" and p["id"] in meta["workspace_members"])
    for p in meta["packages"]:
        if p["id"] in meta["workspace_members"]:
            continue
        name = f"{p['name']}-{p['version']}"
        source = Path(p["manifest_path"]).parent
        destination = OUTPUT / "third-party" / "rust" / name
        copied = notices(source, destination)
        if p["license_file"]:
            file = source / p["license_file"]
            if file.is_file():
                shutil.copy2(file, destination / file.name)
        rows.append(f"Rust {name} | {p['license'] or p['license_file']} | {copied} | {p['repository'] or 'https://crates.io/crates/' + p['name']}")
    lock = json.loads((APP / "package-lock.json").read_text(encoding="utf-8"))
    for rel in sorted(lock["packages"]):
        if not rel:
            continue
        source = APP / rel
        if not (source / "package.json").is_file():
            continue
        p = json.loads((source / "package.json").read_text(encoding="utf-8"))
        copied = notices(source, OUTPUT / "third-party" / "npm" / rel)
        if p.get('name') == 'three':
            assert p.get('license') == 'MIT' and copied != 'see upstream', 'Three.js MIT notice missing'
        rows.append(f"npm {p.get('name')} {p.get('version')} | {p.get('license', 'see upstream')} | {copied}")
    (OUTPUT / "THIRD-PARTY.txt").write_text("\n".join(rows) + "\n", encoding="utf-8")
    (OUTPUT / "SHA256SUMS.txt").write_text(f"{hashlib.sha256(data).hexdigest()}  FOLYARI.exe\n", encoding="utf-8")
    (OUTPUT / "START-HERE.txt").write_text(
        f"FOLYARI Desktop {version}\nCommit: {os.environ.get('GITHUB_SHA', 'local')}\n"
        "Unsigned unoptimized debug development preview for Windows x64; Microsoft Edge WebView2 Runtime required.\n"
        "Extract and open FOLYARI.exe. No Rust, Node or terminal needed.\n"
        "Login: Operator ID operator / Access Key demo. Esc returns or exits. Stellar Atlas: WASD/arrows, +/- or wheel, Q/E rotate, G/O layers, Space pause, [ ] speed, F3 diagnostics.\n"
        "See LICENSE and third-party notices. Not an official game release.\n", encoding="utf-8")

if __name__ == "__main__":
    main()
