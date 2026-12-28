"""Points of an outside review: folders per game, comparing, a lost object."""
import os
import sys
import types
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import extract_folders  # noqa: E402
import mesh_viewer  # noqa: E402
import scene_layout  # noqa: E402
from anno_asset_browser import AssetBrowser  # noqa: E402

EMPTY = dict.fromkeys(extract_folders.KEYS, "")


class FoldersPerGame(unittest.TestCase):
    def setUp(self):
        self.fields = dict(EMPTY)
        self.kept = extract_folders.PerGame(
            lambda: dict(self.fields), lambda fields: self.fields.update(fields))

    def test_a_folder_stays_with_its_game(self):
        self.kept.restore({}, "117")
        self.fields["include"] = "data/base/graphics/"
        self.kept.switch("117", "1800")
        self.assertEqual(self.fields, EMPTY)
        self.fields["include"] = "data/graphics/"
        self.kept.switch("1800", "117")
        self.assertEqual(self.fields["include"], "data/base/graphics/")
        saved = self.kept.to_save("117")
        self.assertEqual({game: kept["include"] for game, kept in saved.items()},
                         {"117": "data/base/graphics/", "1800": "data/graphics/"})
        self.kept.restore(saved, "1800")
        self.assertEqual(self.fields["include"], "data/graphics/")

    def test_settings_of_an_older_version_go_to_the_game_that_opens(self):
        self.fields["include"] = "data/graphics/"
        self.kept.restore(None, "117")
        self.kept.switch("117", "1800")         # the start: 117 until a game is found
        self.assertEqual(self.fields["include"], "data/graphics/")
        self.kept.switch("1800", "117")
        self.assertEqual(self.fields, EMPTY)

    def test_the_two_games_share_no_graphics_or_config_folder(self):
        one, other = (dict(extract_folders.FOLDERS[game]) for game in ("117", "1800"))
        for name in ("graphics", "config"):
            self.assertNotEqual(one[name], other[name])
        self.assertNotIn("shared", other)


class Compare(unittest.TestCase):
    def browser(self, held=()):
        browser = mock.Mock(spec=AssetBrowser)
        browser._scene_name = str.lower
        browser._scene_entries.return_value = [scene_layout.SceneEntry(cfg) for cfg in held]
        browser.scene_extent.return_value = (-1.0, 1.0)
        browser._scene_panel, browser.status_var = None, mock.Mock()
        browser._game_id.return_value = "117"
        return browser

    def scene_after(self, browser, *args):
        AssetBrowser.add_to_scene(browser, *args)
        return [entry.cfg for entry in browser._scene[1]]

    def test_both_objects_stand_in_the_scene_once(self):
        self.assertEqual(self.scene_after(self.browser(), "B.cfg", "A.cfg"), ["a.cfg", "b.cfg"])
        self.assertEqual(self.scene_after(self.browser(["a.cfg"]), "B.cfg", "A.cfg"),
                         ["a.cfg", "b.cfg"])
        self.assertEqual(self.scene_after(self.browser(), "B.cfg"), ["b.cfg"])


class LostObject(unittest.TestCase):
    def test_only_past_the_edge(self):
        viewer = types.SimpleNamespace(
            canvas=mock.Mock(**{"winfo_width.return_value": 1000,
                                "winfo_height.return_value": 600}),
            radius=10.0, zoom=1.0)
        for pan, lost in (([0, 0], False), ([500, 0], False), ([3000, 0], True),
                          ([0, -3000], True)):
            viewer.pan = pan
            self.assertEqual(mesh_viewer.MeshViewer._out_of_view(viewer), lost, pan)


if __name__ == "__main__":
    unittest.main()
