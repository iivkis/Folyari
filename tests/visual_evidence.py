"""Native screenshot evidence, integrity and coverage contract. Stdlib only."""
import hashlib
import json
import os
from pathlib import Path
import struct
import sys
import zlib

REQUIRED = {
    "01-login", "01b-login-denied", "02-atlas", "03-diagnostics", "04-narrow",
    "05-model-lab", "06-model-lab-low", "07-model-lab-medium",
    "08-model-lab-high", "09-model-lab-rotated", "10-model-lab-narrow",
    "11-model-lab-diagnostics", "12-login-return",
}
LAB_LEVELS = {"06-model-lab-low": "LOW", "07-model-lab-medium": "MEDIUM",
              "08-model-lab-high": "HIGH", "09-model-lab-rotated": "HIGH"}

def png_dimensions(data):
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("Not a PNG")
    pos, dimensions, image_data = 8, None, False
    while pos + 12 <= len(data):
        size, kind = struct.unpack_from(">I4s", data, pos)
        end = pos + 12 + size
        if end > len(data):
            raise ValueError("Truncated PNG chunk")
        payload = data[pos+8:end-4]
        if zlib.crc32(kind + payload) != struct.unpack_from(">I", data, end-4)[0]:
            raise ValueError("PNG CRC mismatch")
        if pos == 8:
            if kind != b"IHDR" or size != 13:
                raise ValueError("Missing PNG IHDR")
            dimensions = struct.unpack_from(">II", payload)
            if min(dimensions) <= 100:
                raise ValueError("Screenshot too small")
        if kind == b"IDAT":
            image_data = True
        if kind == b"IEND":
            if size or end != len(data) or not dimensions or not image_data:
                raise ValueError("Incomplete PNG")
            return dimensions
        pos = end
    raise ValueError("Missing PNG IEND")

class Evidence:
    def __init__(self, directory, capabilities):
        self.directory = Path(directory)
        self.directory.mkdir(parents=True, exist_ok=True)
        self.report = {"schema": 1, "source_sha": os.environ.get("GITHUB_SHA", "local"),
                       "run_id": os.environ.get("GITHUB_RUN_ID", "local"),
                       "capture": "native WebView2 W3C WebDriver screenshot",
                       "dpi_mode": "actual runner devicePixelRatio; no emulation",
                       "runtime": {k: capabilities[k] for k in ("browserName", "browserVersion", "platformName") if k in capabilities},
                       "status": "incomplete", "screenshots": []}
        self.flush()

    def flush(self):
        path = self.directory / "manifest.json"
        tmp = path.with_suffix(".tmp")
        tmp.write_text(json.dumps(self.report, indent=2, ensure_ascii=True) + "\n", encoding="utf-8")
        tmp.replace(path)

    def add(self, name, data, state):
        if name not in REQUIRED | {"failure"} or any(x["name"] == name for x in self.report["screenshots"]):
            raise ValueError("Unexpected or duplicate screenshot: " + name)
        w, h = png_dimensions(data)
        filename = name + ".png"
        (self.directory / filename).write_bytes(data)
        self.report["screenshots"].append({"name": name, "file": filename, "width": w, "height": h,
            "sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data), "state": state})
        self.flush()

    def finish(self):
        validate(self.directory, self.report, require_complete=False)
        self.report["status"] = "complete"
        self.flush()

def validate(directory, report=None, require_complete=True):
    directory = Path(directory)
    if report is None:
        report = json.loads((directory / "manifest.json").read_text(encoding="utf-8"))
    if report.get("schema") != 1 or (require_complete and report.get("status") != "complete"):
        raise ValueError("Incomplete visual evidence")
    if os.environ.get("GITHUB_SHA") and report["source_sha"] != os.environ["GITHUB_SHA"]:
        raise ValueError("Screenshot source SHA mismatch")
    rows = report["screenshots"]
    names = {row["name"] for row in rows}
    if names != REQUIRED or len(rows) != len(REQUIRED):
        raise ValueError("Screenshot coverage mismatch: " + str(sorted(REQUIRED - names)))
    for row in rows:
        name = row["name"]
        if row["file"] != name + ".png":
            raise ValueError("Invalid screenshot filename")
        data = (directory / row["file"]).read_bytes()
        if png_dimensions(data) != (row["width"], row["height"]) or len(data) != row["bytes"] or hashlib.sha256(data).hexdigest() != row["sha256"]:
            raise ValueError("Screenshot integrity mismatch: " + name)
        state = row["state"]
        if not isinstance(state.get("dpr"), (int, float)) or not state["dpr"] > 0:
            raise ValueError("Missing actual DPR: " + name)
        if name in LAB_LEVELS and state.get("lod") != LAB_LEVELS[name]:
            raise ValueError("Wrong rendered model LOD: " + name)
    by_name = {r["name"]: r for r in rows}
    low, medium, high, turned = (by_name[n] for n in LAB_LEVELS)
    if not low["state"]["triangles"] < medium["state"]["triangles"] < high["state"]["triangles"]:
        raise ValueError("LOD triangle budgets do not increase")
    if high["state"]["azimuth"] == turned["state"]["azimuth"] or high["sha256"] == turned["sha256"]:
        raise ValueError("Rotated model evidence did not change")
    if not by_name["10-model-lab-narrow"]["state"]["viewportWidth"] < by_name["05-model-lab"]["state"]["viewportWidth"]:
        raise ValueError("Missing narrow Model Lab viewport")
    print("Verified", len(rows), "native screenshots for", report["source_sha"])

if __name__ == "__main__":
    validate(Path(sys.argv[1]))
