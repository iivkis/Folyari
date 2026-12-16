"""Verify the new workspace boundaries, without requiring the desktop backend."""
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1", "--no-deps"], cwd=ROOT, text=True
))
packages = {p["name"]: p for p in metadata["packages"]}
assert set(packages) == {"engine", "folyari", "folyari-desktop"}
assert not packages["engine"]["dependencies"]
assert {d["name"] for d in packages["folyari"]["dependencies"]} == {"engine", "serde", "serde_json"}
assert {d["name"] for d in packages["folyari-desktop"]["dependencies"]} == {"folyari", "serde", "tauri", "tauri-build"}
for package in packages.values():
    assert package["version"] == "0.1.4"
    assert package["license"] is None
    assert (Path(package["manifest_path"]).parent / package["license_file"]).resolve() == ROOT / "LICENSE"
lock = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
assert 'name = "ratatui"' not in lock and 'name = "crossterm"' not in lock
print("Independent engine/domain, desktop host boundary and absence of TUI verified.")
