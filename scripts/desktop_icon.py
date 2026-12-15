"""Generate a deterministic temporary native window icon."""
from pathlib import Path
import struct
import zlib

SIZE = 32
DIR = Path(__file__).resolve().parents[1] / "apps/desktop/src-tauri/icons"

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

rows = bytearray()
for y in range(SIZE):
    rows.append(0)
    for x in range(SIZE):
        mark = (7 <= x < 11 and 7 <= y < 25) or (11 <= x < 25 and 7 <= y < 11) or (11 <= x < 21 and 15 <= y < 19)
        rows.extend((130, 200, 212, 255) if mark else (20, 29, 41, 255))
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")
DIR.mkdir(parents=True, exist_ok=True)
(DIR / "icon.png").write_bytes(png)
ico = struct.pack("<HHHBBBBHHII", 0, 1, 1, SIZE, SIZE, 0, 0, 1, 32, len(png), 22) + png
(DIR / "icon.ico").write_bytes(ico)
