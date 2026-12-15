"""CI review of the resolved workspace and declared third-party license metadata."""
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT, text=True
))
packages = {p["id"]: p for p in metadata["packages"]}
members = {packages[i]["name"]: packages[i] for i in metadata["workspace_members"]}
assert set(members) == {"engine", "folyari"}
assert {d["name"] for d in members["engine"]["dependencies"]} == {"ratatui", "crossterm"}
assert {d["name"] for d in members["folyari"]["dependencies"]} == {"engine"}
for package in members.values():
    assert package["version"] == "0.1.0"
    assert package["license"] is None
    license_path = Path(package["manifest_path"]).parent / package["license_file"]
    assert license_path.resolve() == ROOT / "LICENSE"
    assert license_path.is_file()
for package in sorted(packages.values(), key=lambda p: (p["name"], p["version"])):
    if package["id"] in metadata["workspace_members"]:
        continue
    declared = package["license"] or package["license_file"]
    assert declared, f"No license metadata: {package['name']} {package['version']}"
    print(f"DEPENDENCY {package['name']} {package['version']} | {declared}")
print("Dependency boundaries and license references verified; metadata is not a legal or advisory audit.")
