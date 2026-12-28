"""The preview's archive/size line describes the previewed file."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import anno_asset_browser as browser  # noqa: E402


class FakeList:
    def curselection(self):
        return (0,)

    def get(self, _index):
        return "data/a.cfg"


class ArchiveLineTests(unittest.TestCase):
    def test_the_previewed_texture_wins_over_the_selected_row(self):
        fake = SimpleNamespace(listbox=FakeList(), entries={
            "data/a.cfg": ("graphics_celtic.rda", SimpleNamespace(raw_size=12102)),
            "data/maps/b_diff_0.dds": ("graphics_roman.rda", SimpleNamespace(raw_size=699192)),
        })
        self.assertEqual(browser.archive_line(fake, "data/maps/b_diff_0.dds"),
                         "graphics_roman.rda   682.8 KiB")
        self.assertEqual(browser.archive_line(fake), "graphics_celtic.rda   11.8 KiB")


if __name__ == "__main__":
    unittest.main()
