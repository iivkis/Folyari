import os
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch
import zlib
from visual_evidence import Evidence, REQUIRED, LAB_LEVELS, png_dimensions, validate

def png(color=0):
    def chunk(kind, payload):
        return struct.pack(">I", len(payload)) + kind + payload + struct.pack(">I", zlib.crc32(kind+payload))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 128,128,8,2,0,0,0))
            + chunk(b"IDAT", zlib.compress((b"\x00"+bytes([color])*384)*128)) + chunk(b"IEND", b""))

class VisualEvidenceTest(unittest.TestCase):
    def test_png_validation(self):
        self.assertEqual(png_dimensions(png()), (128,128))
        for bad in (b"fake", png()[:-1], png()[:35]+b"x"+png()[36:]):
            with self.assertRaises(ValueError):
                png_dimensions(bad)

    def test_complete_manifest_and_corruption(self):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {"GITHUB_SHA": "test-sha"}):
            evidence = Evidence(tmp, {"browserName": "webview2"})
            for i, name in enumerate(sorted(REQUIRED)):
                lod = LAB_LEVELS.get(name)
                state = {"dpr":1, "lod":lod, "triangles":{"LOW":100,"MEDIUM":200,"HIGH":300}.get(lod,0),
                         "azimuth":65 if name=="09-model-lab-rotated" else 35,
                         "viewportWidth":680 if name=="10-model-lab-narrow" else 1200}
                evidence.add(name,png(i),state)
            evidence.finish()
            validate(tmp)
            (Path(tmp)/"01-login.png").write_bytes(png(255))
            with self.assertRaises(ValueError):
                validate(tmp)

    def test_incomplete_and_duplicate(self):
        with tempfile.TemporaryDirectory() as tmp:
            evidence=Evidence(tmp,{})
            evidence.add("01-login",png(),{"dpr":1})
            with self.assertRaises(ValueError):
                evidence.add("01-login",png(),{"dpr":1})
            with self.assertRaises(ValueError):
                evidence.finish()
            with self.assertRaises(ValueError):
                validate(tmp)
