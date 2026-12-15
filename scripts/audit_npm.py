"""Report actual locked npm advisories; generate a non-forced candidate only in a temp dir."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

result = subprocess.run(["npm", "audit", "--package-lock-only", "--json"], check=False)
if result.returncode:
    with tempfile.TemporaryDirectory() as directory:
        for name in ("package.json", "package-lock.json"):
            shutil.copyfile(name, Path(directory) / name)
        subprocess.run(["npm", "audit", "fix", "--package-lock-only", "--ignore-scripts", "--json"],
                       cwd=directory, check=False)
        for tag, name in (("MANIFEST", "package.json"), ("NPM", "package-lock.json")):
            content = (Path(directory) / name).read_text(encoding="utf-8")
            print(f"REPAIR_BEGIN {tag} {len(content)} {hashlib.sha256(content.encode()).hexdigest()}")
            for offset in range(0, len(content), 2000):
                print(f"REPAIR_DATA {tag} {offset} {json.dumps(content[offset:offset+2000], ensure_ascii=True)}")
            print(f"REPAIR_END {tag}")
sys.exit(result.returncode)
