"""Coarse native screenshot regression against a reviewed CI snapshot.

Only opaque 8-bit RGB/RGBA, non-interlaced WebDriver PNGs are supported.
Compare stable palette occupancy in a 4x4 grid; this is not aesthetic
approval or full pixel equality. Dynamic stars/text are intentionally
not matched pixel-by-pixel. Changed viewport/DPR requires a new baseline.
"""
import json
from pathlib import Path
import struct
import sys
import zlib

from visual_evidence import REQUIRED, png_dimensions, validate

BASELINE = Path(__file__).with_name("visual_baseline.json")
PALETTES = (
    {(3, 6, 21)},
    {(21, 33, 59), (15, 25, 48), (10, 17, 36), (42, 37, 46)},
    {(255, 195, 77), (255, 212, 90), (255, 218, 99), (255, 232, 117)},
)
COLOR_GROUP = {color: index for index, palette in enumerate(PALETTES) for color in palette}
GRID = 4
MAX_PIXELS = 4096 * 2160
MAX_PNG_BYTES = 64 * 1024 * 1024


def paeth(a, b, c):
    p = a + b - c
    da, db, dc = abs(p - a), abs(p - b), abs(p - c)
    return a if da <= db and da <= dc else b if db <= dc else c


def pixel_profile(data):
    if len(data) > MAX_PNG_BYTES:
        raise ValueError("Screenshot exceeds byte limit")
    w, h = png_dimensions(data)
    if w * h > MAX_PIXELS:
        raise ValueError("Screenshot exceeds raster limit")
    _, _, depth, kind, compression, filtering, interlace = struct.unpack_from(">IIBBBBB", data, 16)
    if depth != 8 or kind not in (2, 6) or compression or filtering or interlace:
        raise ValueError("Unsupported screenshot PNG format")
    bpp = 3 if kind == 2 else 4
    stride = w * bpp
    pos = 8
    chunks = []
    while pos < len(data):
        size, name = struct.unpack_from(">I4s", data, pos)
        if name == b"IDAT":
            chunks.append(data[pos + 8:pos + 8 + size])
        pos += size + 12
    expected = h * (stride + 1)
    stream = zlib.decompressobj()
    raw = stream.decompress(b"".join(chunks), expected + 1)
    if len(raw) != expected or not stream.eof or stream.unused_data or stream.unconsumed_tail:
        raise ValueError("Invalid screenshot pixel stream")
    previous = bytearray(stride)
    totals = [[0] * len(PALETTES) for _ in range(GRID * GRID)]
    area = [0] * (GRID * GRID)
    # Exact floor-divided tile boundaries match the reference profile.
    x_tiles = [min(GRID - 1, ((x + 1) * GRID - 1) // w) for x in range(w)]
    for y in range(h):
        start = y * (stride + 1)
        mode = raw[start]
        row = bytearray(raw[start + 1:start + 1 + stride])
        if mode > 4:
            raise ValueError("Invalid PNG row filter")
        if mode:
            for i in range(stride):
                a = row[i-bpp] if i >= bpp else 0
                b = previous[i]
                c = previous[i-bpp] if i >= bpp else 0
                prediction = (a if mode == 1 else b if mode == 2 else
                              (a+b)//2 if mode == 3 else paeth(a,b,c))
                row[i] = (row[i] + prediction) & 255
        ty = min(GRID - 1, ((y + 1) * GRID - 1) // h) * GRID
        for x, tx in enumerate(x_tiles):
            i = x * bpp
            if bpp == 4 and row[i+3] != 255:
                raise ValueError("Unexpected transparent screenshot")
            tile = ty + tx
            area[tile] += 1
            color = (row[i], row[i+1], row[i+2])
            group = COLOR_GROUP.get(color)
            if group is not None:
                totals[tile][group] += 1
        previous = row
    return [w, h], [[round(100 * n / a) for n in tile] for tile, a in zip(totals, area)]


def compare(actual, expected, mean_limit, tile_limit):
    errors = [[abs(a-b) for a,b in zip(row, ref)] for row,ref in zip(actual, expected)]
    mean = [sum(row[c] for row in errors) / len(errors) for c in range(len(PALETTES))]
    maximum = [max(row[c] for row in errors) for c in range(len(PALETTES))]
    return {"mean_pp": mean, "max_pp": maximum,
            "pass": all(v <= lim for v,lim in zip(mean,mean_limit))
                    and all(v <= lim for v,lim in zip(maximum,tile_limit))}


def run(directory):
    directory = Path(directory)
    validate(directory)
    evidence = json.loads((directory / "manifest.json").read_text(encoding="utf-8"))
    baseline = json.loads(BASELINE.read_text(encoding="utf-8"))
    if baseline["schema"] != 1 or baseline["grid"] != GRID or set(baseline["scenes"]) != REQUIRED:
        raise ValueError("Invalid visual baseline")
    report = {"schema": 1, "source_sha": evidence["source_sha"],
              "reference_sha": baseline["source_sha"], "reference_run": baseline["source_run"],
              "runtime": evidence["runtime"], "results": [], "status": "incomplete"}
    try:
        for item in evidence["screenshots"]:
            name = item["name"]
            ref = baseline["scenes"][name]
            result = {"name": name, "pass": False}
            report["results"].append(result)
            if [item["width"], item["height"]] != ref["size"] or item["state"]["dpr"] != baseline["dpr"]:
                result.update({"error": "Incomparable viewport/DPR; review baseline",
                               "actual_size": [item["width"], item["height"]], "expected_size": ref["size"]})
                continue
            size, profile = pixel_profile((directory / item["file"]).read_bytes())
            if size != ref["size"]:
                raise ValueError("Screenshot dimensions changed")
            result["profile"] = profile
            result.update(compare(profile, ref["profile"], baseline["mean_limit_pp"], baseline["tile_limit_pp"]))
        report["status"] = "pass" if all(r["pass"] for r in report["results"]) else "fail"
    finally:
        (directory / "visual-regression.json").write_text(json.dumps(report, indent=2)+"\n", encoding="utf-8")
    if report["status"] != "pass":
        raise ValueError("Native visual regression: " + ", ".join(r["name"] for r in report["results"] if not r["pass"]))
    print("Native palette/layout regression passed for", len(report["results"]), "screenshots")


if __name__ == "__main__":
    run(Path(sys.argv[1]))
