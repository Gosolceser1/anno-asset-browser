"""Packed terrain material maps and alpha-only DDS previews.

Layout from the game's shader (functions_terrain_internal.fxh): each
R16G16_UINT texel holds packed = (g << 16) | r, six 5-bit fields.
"""
import os
import struct
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import dds_packed  # noqa: E402


def _dds_dx10(width, height, dxgi, texels):
    header = bytearray(128)
    header[:4] = b"DDS "
    struct.pack_into("<II", header, 4, 124, 0x1007)
    struct.pack_into("<II", header, 12, height, width)
    struct.pack_into("<II", header, 76, 32, 0x4)
    header[84:88] = b"DX10"
    dx10 = struct.pack("<IIIII", dxgi, 3, 0, 1, 0)
    return bytes(header) + dx10 + struct.pack(f"<{len(texels)}I", *texels)


def _word(*fields):
    return sum(field << (5 * slot) for slot, field in enumerate(fields))


class PackedMapTests(unittest.TestCase):
    def test_fields_become_rgb(self):
        texels = [_word(31, 0, 0), _word(0, 31, 0), _word(0, 0, 31), _word(10, 20, 30, 31, 31, 31)]
        data = _dds_dx10(2, 2, dds_packed.DXGI_R16G16_UINT, texels)
        self.assertEqual(dds_packed.packed_map_size(data), (2, 2))
        image = dds_packed.decode_packed_map(data, 760)
        self.assertEqual(image.size, (2, 2))
        self.assertEqual(image.getpixel((0, 0)), (255, 0, 0, 255))
        self.assertEqual(image.getpixel((1, 0)), (0, 255, 0, 255))
        self.assertEqual(image.getpixel((0, 1)), (0, 0, 255, 255))
        self.assertEqual(image.getpixel((1, 1)), (82, 165, 247, 255))

    def test_large_maps_are_nearest_sampled_to_the_preview_size(self):
        texels = [_word(column % 32, row % 32, 0) for row in range(8) for column in range(8)]
        image = dds_packed.decode_packed_map(_dds_dx10(8, 8, dds_packed.DXGI_R32_UINT, texels), 4)
        self.assertEqual(image.size, (4, 4))
        # Texel (2, 2) of the source: nearest, never averaged across IDs.
        self.assertEqual(image.getpixel((1, 1))[:2], (round(2 * 255 / 31), round(2 * 255 / 31)))

    def test_other_formats_are_not_packed_maps(self):
        self.assertIsNone(dds_packed.packed_map_size(_dds_dx10(1, 1, 98, [0])))
        self.assertIsNone(dds_packed.packed_map_size(b"DDS " + bytes(200)))
        truncated = _dds_dx10(4, 4, dds_packed.DXGI_R16G16_UINT, [0] * 16)[:-8]
        self.assertIsNone(dds_packed.packed_map_size(truncated))
        with self.assertRaises(ValueError):
            dds_packed.decode_packed_map(truncated, 64)

    def test_decode_image_routes_packed_maps(self):
        try:
            import anno_asset_browser as browser
        except Exception as exc:  # pragma: no cover - GUI deps missing
            self.skipTest(f"browser module unavailable: {exc}")
        texels = [_word(31, 31, 0)] * 4
        image = browser.decode_image(_dds_dx10(2, 2, dds_packed.DXGI_R16G16_UINT, texels), (64, 64))
        self.assertEqual(image.anno_source, (2, 2))
        self.assertEqual(image.getpixel((0, 0)), (255, 255, 0))


class AlphaOnlyTests(unittest.TestCase):
    def _a8(self, values):
        header = bytearray(128)
        header[:4] = b"DDS "
        struct.pack_into("<II", header, 4, 124, 0x100F)
        struct.pack_into("<III", header, 12, 1, len(values), len(values))
        struct.pack_into("<II", header, 76, 32, 0x2)  # DDPF_ALPHA
        struct.pack_into("<I", header, 88, 8)
        struct.pack_into("<I", header, 104, 0xFF)
        return bytes(header) + bytes(values)

    def test_alpha_only_detection(self):
        self.assertTrue(dds_packed.alpha_only_dds(self._a8([1, 2])))
        self.assertFalse(dds_packed.alpha_only_dds(_dds_dx10(1, 1, 98, [0])))
        self.assertFalse(dds_packed.alpha_only_dds(b"\x89PNG" + bytes(200)))


if __name__ == "__main__":
    unittest.main()
