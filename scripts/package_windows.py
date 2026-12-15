"""Package a Windows development preview with provenance and license notices."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"
BINARY = ROOT / "target" / TARGET / "release" / "folyari.exe"
OUTPUT = ROOT / "target" / "preview"

def main():
    if OUTPUT.exists():
        shutil.rmtree(OUTPUT)
    OUTPUT.mkdir(parents=True)
    data = BINARY.read_bytes()
    if data[:2] != b"MZ" or len(data) < 64:
        raise ValueError("Expected a Windows PE executable")
    pe = int.from_bytes(data[60:64], "little")
    if data[pe:pe+4] != b"PE\0\0" or data[pe+4:pe+6] != b"\x64\x86":
        raise ValueError("Expected an AMD64 PE executable")
    shutil.copy2(BINARY, OUTPUT / "folyari.exe")
    shutil.copy2(ROOT / "LICENSE", OUTPUT / "LICENSE")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1",
         "--filter-platform", TARGET], cwd=ROOT, text=True
    ))
    workspace = set(metadata["workspace_members"])
    notices = OUTPUT / "third-party"
    notices.mkdir()
    entries = []
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if package["id"] in workspace:
            continue
        name = f"{package['name']}-{package['version']}"
        source = Path(package["manifest_path"]).parent
        destination = notices / name
        destination.mkdir()
        license_files = {
            file for file in source.iterdir()
            if file.is_file() and file.name.upper().startswith(
                ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE")
            )
        }
        if package["license_file"]:
            file = source / package["license_file"]
            if file.is_file():
                license_files.add(file)
        for file in sorted(license_files):
            shutil.copy2(file, destination / file.name)
        declared = package["license"] or package["license_file"] or "Not declared"
        entries.append(f"{name} | {declared} | files: {', '.join(sorted(f.name for f in license_files)) or 'see upstream source'} | {package['repository'] or 'https://crates.io/crates/' + package['name']}")
    (OUTPUT / "THIRD-PARTY.txt").write_text(
        "Third-party package license metadata and available upstream notices.\n"
        + "\n".join(entries) + "\n", encoding="utf-8"
    )
    version = next(p["version"] for p in metadata["packages"] if p["id"] in workspace and p["name"] == "folyari")
    digest = hashlib.sha256(data).hexdigest()
    (OUTPUT / "SHA256SUMS.txt").write_text(f"{digest}  folyari.exe\n", encoding="utf-8")
    (OUTPUT / "START-HERE.txt").write_text(
        f"FOLYARI {version} - Windows x64 development preview\n"
        f"Commit: {os.environ.get('GITHUB_SHA', 'local build')}\n"
        "This is an offline technical prototype, not an official game release.\n"
        "Extract the archive. Open Windows Terminal or PowerShell in this folder.\n"
        "Run .\\folyari.exe\n"
        "Operator ID: operator\nAccess Key: demo\n"
        "Enter: login; Tab/Shift+Tab: focus; WASD/arrows: pan; +/- or wheel: zoom.\n"
        "Space: pause local simulation; F3: diagnostics; Esc: back/exit.\n"
        "Recommended terminal size: 100x30 or larger.\n"
        "The executable is unsigned. No Rust installation is needed.\n"
        "See LICENSE and third-party notices.\n",
        encoding="utf-8"
    )
    print(f"Packaged {version}: {len(data)} bytes; SHA256 {digest}")

if __name__ == "__main__":
    main()
