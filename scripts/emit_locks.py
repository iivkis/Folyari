"""One-time lockfile handoff through CI logs; no credentials or write permissions."""
from pathlib import Path
import json
import hashlib

for tag, name in (("CARGO", "Cargo.lock"), ("NPM", "apps/desktop/package-lock.json")):
    content = Path(name).read_text(encoding="utf-8")
    print(f"LOCK_BEGIN {tag} {len(content)} {hashlib.sha256(content.encode()).hexdigest()}")
    for i in range(0, len(content), 2000):
        print(f"LOCK_DATA {tag} {i} {json.dumps(content[i:i+2000], ensure_ascii=True)}")
    print(f"LOCK_END {tag}")
