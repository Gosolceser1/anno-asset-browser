import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract


class TexconvBatchTests(unittest.TestCase):
    def test_respects_file_count_limit(self):
        batches, oversized = anno_rda_extract._texconv_batches(
            [f"image_{i}.dds" for i in range(5)],
            ["texconv.exe", "-nologo", "-o", "out"],
            max_files=2,
            max_chars=24_000,
        )

        self.assertEqual([len(batch) for batch in batches], [2, 2, 1])
        self.assertEqual(oversized, [])

    def test_splits_at_command_length_and_reports_single_path_that_cannot_fit(self):
        long_path = "C:\\" + ("very-long-folder\\" * 8) + "texture.dds"
        batches, oversized = anno_rda_extract._texconv_batches(
            ["a.dds", long_path, "b.dds"],
            ["texconv.exe", "-o", "out"],
            max_files=12,
            max_chars=64,
        )

        self.assertEqual(batches, [["a.dds"], ["b.dds"]])
        self.assertEqual(oversized, [long_path])


if __name__ == "__main__":
    unittest.main()
