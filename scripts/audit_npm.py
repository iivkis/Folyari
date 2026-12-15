"""Report actual locked npm advisories; resolve the explicit upgrade in an isolated candidate."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

result = subprocess.run(["npm", "audit", "--package-lock-only", "--json"], check=False)
if result.returncode:
    manifest = json.loads(Path("package.json").read_text(encoding="utf-8"))
    locked = json.loads(Path("package-lock.json").read_text(encoding="utf-8"))["packages"]
    for group in ("dependencies", "devDependencies"):
        for name in manifest[group]:
            manifest[group][name] = locked["node_modules/" + name]["version"]
    manifest["devDependencies"].update({
        "@sveltejs/kit": "3.5.3",
        "@sveltejs/adapter-static": "4.0.1",
        "@sveltejs/vite-plugin-svelte": "^7.0.0",
        "vite": "^8.0.0",
        "typescript": "6.0.3",
    })
    for name in ("@sveltejs/kit@3.5.3", "@sveltejs/adapter-static@4.0.1", "@sveltejs/vite-plugin-svelte@7", "vite@8"):
        subprocess.run(["npm", "view", name, "peerDependencies", "engines", "--json"], check=True)
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory)
        (path / "package.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        subprocess.run(["npm", "install", "--package-lock-only", "--ignore-scripts", "--json"], cwd=path, check=True)
        subprocess.run(["npm", "audit", "--package-lock-only", "--json"], cwd=path, check=False)
        for tag, name in (("MANIFEST", "package.json"), ("NPM", "package-lock.json")):
            content = (path / name).read_text(encoding="utf-8")
            print(f"REPAIR_BEGIN {tag} {len(content)} {hashlib.sha256(content.encode()).hexdigest()}")
            for offset in range(0, len(content), 2000):
                print(f"REPAIR_DATA {tag} {offset} {json.dumps(content[offset:offset+2000], ensure_ascii=True)}")
            print(f"REPAIR_END {tag}")
sys.exit(result.returncode)
