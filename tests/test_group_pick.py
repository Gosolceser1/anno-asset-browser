"""With Group on, the files inside an asset's group must stay reachable.

Tester report (1800): "difficulty selecting assets when grouping was enabled".
A collapsed group opens on double-click, but the drawer closed 60 ms after the
first click, so the second click never reached the list.
"""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import anno_asset_browser  # noqa: E402

LEAD = "a/x.cfg"
FILES = [LEAD, "a/x.fc", "a/rdm/x_lod0.rdm"]


def _browser(paths, members, expanded=(), selection=(0,)):
    browser = object.__new__(anno_asset_browser.AssetBrowser)
    browser.asset_drawer_open = True
    browser.paths = list(paths)
    browser._group_members = members
    browser._expanded_groups = set(expanded)
    browser._member_of = {path.lower(): lead for lead, files in members.items()
                          if lead in expanded for path in files[1:]}
    browser.listbox = SimpleNamespace(curselection=lambda: selection)
    browser.close_asset_drawer = mock.Mock()
    browser.after = mock.Mock()
    return browser


class GroupPickTests(unittest.TestCase):
    def test_first_click_on_collapsed_group_waits_for_a_double_click(self):
        browser = _browser([LEAD], {LEAD: FILES})
        browser._close_after_single_pick()
        browser.close_asset_drawer.assert_not_called()
        browser.after.assert_called_once_with(
            anno_asset_browser.GROUP_DOUBLE_CLICK_MS, browser._close_after_single_pick, True)
        browser._close_after_single_pick(True)  # no double-click came: it was a pick
        browser.close_asset_drawer.assert_called_once_with()

    def test_deferred_close_is_skipped_once_the_group_opened(self):
        browser = _browser([LEAD, *FILES[1:]], {LEAD: FILES}, expanded={LEAD})
        browser._close_after_single_pick(True)
        browser.close_asset_drawer.assert_not_called()

    def test_single_file_pick_still_closes_at_once(self):
        browser = _browser(["a/y.dds"], {"a/y.dds": ["a/y.dds"]})
        browser._close_after_single_pick()
        browser.close_asset_drawer.assert_called_once_with()
        browser.after.assert_not_called()

    def test_return_on_a_member_row_does_not_collapse_its_group(self):
        browser = _browser([LEAD, *FILES[1:]], {LEAD: FILES}, expanded={LEAD}, selection=(2,))
        browser._toggle_group = mock.Mock(return_value=True)
        browser._toggle_group_at_event(SimpleNamespace(keysym="Return", y=None))
        browser._toggle_group.assert_not_called()


if __name__ == "__main__":
    unittest.main()
