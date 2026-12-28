"""The cfg/ifo writers format floats as shortest plain decimals, not 6 zeros."""
import importlib.util
import os
import struct
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PATH = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "anno_floats.py")
spec = importlib.util.spec_from_file_location("anno_floats", PATH)
anno_floats = importlib.util.module_from_spec(spec)
spec.loader.exec_module(anno_floats)


def f32(value):
    return struct.unpack("<f", struct.pack("<f", float(value)))[0]


class FormatFloatTests(unittest.TestCase):
    def test_shipped_values_keep_their_own_digits(self):
        cases = {
            "0.95": 0.95,
            "0.3": 0.3,
            "0.7": 0.7,
            "-2.143782": -2.143782,
            "0.18531676": 0.18531676,
            "0.052951165": 0.052951165,
            "0.24665383": 0.24665383,
            "3.774853": 3.774853,
            "0.008856535": 0.008856535,
        }
        for expected, value in cases.items():
            with self.subTest(expected=expected):
                self.assertEqual(anno_floats.format_float(f32(value)), expected)

    def test_every_result_reads_back_as_the_same_float32(self):
        for raw in ("0.1", "0.2", "0.333333333", "-0.00041077382", "12345.678",
                    "1e-05", "0.00012345678"):
            value = f32(raw)
            text = anno_floats.format_float(value)
            self.assertNotIn("e", text.lower(), text)
            self.assertEqual(struct.pack("<f", float(text)),
                             struct.pack("<f", value), f"{raw} -> {text}")

    def test_zero_and_integers_have_no_decimals(self):
        self.assertEqual(anno_floats.format_float(0), "0")
        self.assertEqual(anno_floats.format_float(-0.0), "0")
        self.assertEqual(anno_floats.format_float(1), "1")
        self.assertEqual(anno_floats.format_float(f32(2.0)), "2")


if __name__ == "__main__":
    unittest.main()
