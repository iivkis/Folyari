"""Package the unsigned GUI development preview and locked dependency evidence."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
from dependency_evidence import rust_evidence, npm_evidence

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "apps/desktop"
TARGET = "x86_64-pc-windows-msvc"
SOURCE = ROOT / "target" / TARGET / "debug" / "folyari-desktop.exe"
OUTPUT = ROOT / "target" / "desktop-preview"

def main():
    if OUTPUT.exists():
        shutil.rmtree(OUTPUT)
    OUTPUT.mkdir(parents=True)
    data = SOURCE.read_bytes()
    pe = int.from_bytes(data[60:64], "little")
    assert data[:2] == b"MZ" and data[pe:pe+6] == b"PE\0\0\x64\x86"
    shutil.copy2(SOURCE, OUTPUT / "FOLYARI.exe")
    shutil.copy2(ROOT / "LICENSE", OUTPUT / "LICENSE")
    meta = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET],
        cwd=ROOT, encoding="utf-8"))
    version = next(p["version"] for p in meta["packages"]
                   if p["name"] == "folyari-desktop" and p["id"] in meta["workspace_members"])
    rust, rust_errors = rust_evidence(meta, ROOT / "Cargo.lock", OUTPUT)
    npm, npm_errors = npm_evidence(APP, OUTPUT)
    records = rust + npm
    errors = rust_errors + npm_errors
    evidence = {"schema": 1, "source_sha": os.environ.get("GITHUB_SHA", "local"),
                "target": TARGET, "status": "incomplete" if errors else "evidence-collected",
                "limitations": "Conservative Cargo resolution and Vite client dependency report; not a legal opinion or a binary-level SBOM.",
                "records": records, "errors": errors}
    (OUTPUT / "DEPENDENCY-EVIDENCE.json").write_text(
        json.dumps(evidence, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    lines = ["Third-party evidence (not a legal opinion).",
             "Rust scope includes build dependencies; npm client scope is based on the Vite report.",
             "Exact original source archives for listed MPL Rust crates are under their source directories.",
             "See DEPENDENCY-EVIDENCE.json for provenance and unresolved records.", ""]
    lines.extend(f'{p["ecosystem"]} {p["name"]} {p["version"]} | {p.get("license")} | '
                 f'{p["status"]} | {", ".join(p["notices"])} | {p["scope"]}' for p in records)
    (OUTPUT / "THIRD-PARTY.txt").write_text("\n".join(lines)+"\n", encoding="utf-8")
    if errors:
        raise ValueError("Dependency evidence incomplete:\n" + "\n".join(errors))
    (OUTPUT / "SHA256SUMS.txt").write_text(f"{hashlib.sha256(data).hexdigest()}  FOLYARI.exe\n", encoding="utf-8")
    (OUTPUT / "START-HERE.txt").write_text(
        f"FOLYARI Desktop {version}\nCommit: {os.environ.get('GITHUB_SHA', 'local')}\n"
        "Unsigned unoptimized debug development preview for Windows x64; Microsoft Edge WebView2 Runtime required.\n"
        "Extract and open FOLYARI.exe. No Rust, Node or terminal needed.\n"
        "Login: Operator ID operator / Access Key demo. Esc returns or exits. Stellar Atlas: WASD/arrows, +/- or wheel, Q/E rotate, G/O layers, Space pause, [ ] speed, F3 diagnostics.\n"
        "See LICENSE and third-party notices. Not an official game release.\n", encoding="utf-8")

if __name__ == "__main__":
    main()
