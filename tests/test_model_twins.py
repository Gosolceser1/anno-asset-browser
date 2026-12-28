"""Entries of one CFG that share a mesh keep their own clip and clothes."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import anno_asset_browser  # noqa: E402
import cfg_text  # noqa: E402
import model_twins  # noqa: E402
import package_glb  # noqa: E402

MESH, CFG = "data/x/rdm/military_01_lod0.rdm", "data/x/turret.cfg"


def entry(clip, texture):
    return ("<Config><ConfigType>MODEL</ConfigType><FileName>" + MESH + "</FileName>"
            f"<Animations><Config><ConfigType>ANIMATION</ConfigType><FileName>{clip}</FileName>"
            "</Config></Animations><Materials><Config><ConfigType>MATERIAL</ConfigType>"
            f"<cModelDiffTex>{texture}</cModelDiffTex></Config></Materials></Config>")


def track(model):
    return ("<Track><TrackID>1</TrackID><TrackElement><Type>0</Type><StartTime>0</StartTime>"
            f"<EndTime>1000</EndTime><ModelID>{model}</ModelID><AnimationID>0</AnimationID>"
            "</TrackElement></Track>")


def cfg(*entries):
    return ("<Config><Models>" + "".join(entries) + "</Models><Sequences><Config>"
            "<ConfigType>SEQUENCE</ConfigType><SequenceID>1000</SequenceID><Looped>1</Looped>"
            "<Speed>1.0</Speed>" + "".join(map(track, range(len(entries))))
            + "</Config></Sequences></Config>")


def blocks(text):
    return [(MESH, block) for block in
            cfg_text.config_blocks(cfg_text.cfg_section(text, "Models"), "MODEL")]


class TwinTest(unittest.TestCase):
    GAMES = ("1800", "117")

    def browser(self, text, game):
        found = object.__new__(anno_asset_browser.AssetBrowser)
        found.entries = {"any": None}
        found._read_entry = lambda _cfg: text
        found._game_id = lambda: game
        found._sequence_choice = None
        clip = type("Clip", (), {"tracks": [1]})()
        found._load_cfg_clip = lambda _cfg, raw, _trace="": (clip, raw)
        return found

    def test_each_entry_plays_the_clip_its_number_names(self):
        text = cfg(entry("left.rdm", "a.psd"), entry("right.rdm", "a.psd"))
        for game in self.GAMES:
            with self.subTest(game=game):
                found = self.browser(text, game)
                played = [found._package_part_animation(
                    MESH, CFG, {"sequence": 1000, "model": number})[1]["clips"][0]["path"]
                    for number in (0, 1)]
                self.assertEqual(played, ["left.rdm", "right.rdm"])

    def test_entries_with_the_same_clothes_share_one_part(self):
        text = cfg(entry("left.rdm", "a.psd"), entry("right.rdm", "a.psd"))
        self.assertEqual(model_twins.own_materials(text, blocks(text)), [None, None])

    def test_an_entry_with_other_clothes_gets_a_part_of_its_own(self):
        text = cfg(entry("c.rdm", "a.psd"), entry("c.rdm", "b.psd"), entry("d.rdm", "b.psd"))
        first, second, third = model_twins.own_materials(text, blocks(text))
        self.assertIsNone(first)
        self.assertIs(second, third)
        records = cfg_text.material_records(text, MESH, chunk=second.block)
        self.assertEqual([record["diffuse"] for record in records], ["b.psd"])
        self.assertEqual(cfg_text.diffuses_from_cfg(text, MESH), ["a.psd"])
        self.assertNotEqual(package_glb.instance_key(MESH, CFG, None, second),
                            package_glb.instance_key(MESH, CFG, None, ()))

    def test_the_picker_names_every_entry_that_looks_or_moves_differently(self):
        text = cfg(entry("left.rdm", "a.psd"), entry("right.rdm", "a.psd"),
                   entry("", "b.psd"), entry("", "b.psd"))
        for game in self.GAMES:
            with self.subTest(game=game):
                found = self.browser(text, game)
                found._pick_ref = lambda mesh, _ext, with_confidence: (mesh, "")
                names = found._with_twins(CFG, [MESH, "data/x/rdm/other.rdm"])
                self.assertEqual(names, [MESH, MESH + "#1", MESH + "#2",
                                         "data/x/rdm/other.rdm"])
                self.assertEqual([model_twins.split_choice(name) for name in names[:2]],
                                 [(MESH, None), (MESH, 1)])
                played = [found._model_animation_clip(MESH, CFG, model=number)[1]
                          for number in (None, 1)]
                self.assertEqual(played, ["left.rdm", "right.rdm"])

    def test_a_picked_entry_wears_its_own_clothes(self):
        text = cfg(entry("c.rdm", "a.psd"), entry("c.rdm", "b.psd"))
        for game in self.GAMES:
            with self.subTest(game=game):
                found = self.browser(text, game)
                found.archive = type("Archive", (), {"material_schema": lambda *_: None})()
                found._resolve_cfg_diffs = lambda _cfg, diffuses: diffuses
                self.assertEqual(
                    found._lone_mesh_materials(MESH, None, CFG, number=1)[1], ["b.psd"])

    def test_an_entry_without_a_mesh_still_counts(self):
        empty = "<Config><ConfigType>MODEL</ConfigType></Config>"
        text = cfg(empty, entry("c.rdm", "a.psd"))
        for game in self.GAMES:
            with self.subTest(game=game):
                self.assertEqual(self.browser(text, game)._cfg_model_index(CFG, text, MESH), 1)

    def test_a_mesh_used_once_is_left_alone(self):
        text = cfg(entry("c.rdm", "a.psd"))
        self.assertEqual(model_twins.own_materials(text, blocks(text)), [None])


if __name__ == "__main__":
    unittest.main()
