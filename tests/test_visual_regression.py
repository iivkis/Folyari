import struct
import unittest
import zlib

from visual_regression import compare, paeth, pixel_profile


def png(mode, color=(3,6,21), alpha=None):
    w, h = 128, 128
    pixel = bytes(color) + (bytes([alpha]) if alpha is not None else b"")
    bpp = len(pixel)
    decoded = pixel * w
    previous = bytes(len(decoded))
    rows = []
    for _ in range(h):
        encoded = bytearray()
        for i, value in enumerate(decoded):
            a = decoded[i-bpp] if i >= bpp else 0
            b = previous[i]
            c = previous[i-bpp] if i >= bpp else 0
            predict = [0, a, b, (a+b)//2, paeth(a,b,c)][mode]
            encoded.append((value-predict)&255)
        rows.append(bytes([mode])+encoded)
        previous = decoded
    def chunk(name, data):
        return struct.pack(">I",len(data))+name+data+struct.pack(">I",zlib.crc32(name+data))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR",struct.pack(">IIBBBBB",w,h,8,2 if alpha is None else 6,0,0,0))
            + chunk(b"IDAT",zlib.compress(b"".join(rows))) + chunk(b"IEND",b""))


class VisualRegressionTest(unittest.TestCase):
    def test_all_png_filters(self):
        for mode in range(5):
            self.assertEqual(pixel_profile(png(mode)), ([128,128], [[100,0,0]]*16))

    def test_alpha_and_palette(self):
        self.assertEqual(pixel_profile(png(4,(255,195,77),255))[1], [[0,0,100]]*16)
        with self.assertRaises(ValueError):
            pixel_profile(png(0,alpha=0))

    def test_regression_detects_large_change(self):
        ref = [[80,20,0]]*16
        actual = [[81,19,0]]*16
        self.assertTrue(compare(actual,ref,[5,5,1.5],[20,20,5])["pass"])
        self.assertFalse(compare([[10,90,0]]*16,ref,[5,5,1.5],[20,20,5])["pass"])
        self.assertFalse(compare([[80,20,0]]*15+[[80,20,20]],ref,[5,5,1.5],[20,20,5])["pass"])
