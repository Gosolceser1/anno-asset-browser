import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import sequence_names
from anno_asset_browser import AssetBrowser
from rdm_animation import AnimationTrack, RdmAnimation, clip_moves

# One animated model with two clips; idle (1000) and work (3000) sequences.
CFG = """<Config><Models><Config><ConfigType>MODEL</ConfigType>
<FileName>data/u/rdm/unit_lod0.rdm</FileName>
<Animations>
<Config><ConfigType>ANIMATION</ConfigType><FileName>data/u/anim/idle.rdm</FileName></Config>
<Config><ConfigType>ANIMATION</ConfigType><FileName>data/u/anim/work.rdm</FileName></Config>
</Animations></Config></Models>
<Sequences>
<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>1000</SequenceID><Speed>1</Speed><Looped>1</Looped>
<Track><TrackElement><StartTime>0</StartTime><EndTime>2000</EndTime><ModelID>0</ModelID><AnimationID>0</AnimationID></TrackElement></Track></Config>
<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>3000</SequenceID><Speed>1</Speed><Looped>0</Looped>
<Track><TrackElement><StartTime>0</StartTime><EndTime>4500</EndTime><ModelID>0</ModelID><AnimationID>1</AnimationID></TrackElement></Track></Config>
</Sequences></Config>"""


def _browser(choice=None, current="data/u/unit.cfg"):
    browser = object.__new__(AssetBrowser)
    browser.entries = {"data/u/unit.cfg": ("a.rda", None)}
    browser.current_cfg_path = current
    browser._sequence_choice = choice
    browser._sequence_tables = None
    browser._read_entry = lambda path: CFG if path == "data/u/unit.cfg" else ""
    return browser


class SequenceNameTests(unittest.TestCase):
    LUA = "datasets.X = {\n\tInvalid = -1,\n    Neutral = 6,\n    Idle = 1,\n}\n"

    def test_lua_table_and_117_id(self):
        table = sequence_names.parse_lua_table(self.LUA)
        self.assertEqual(table, {-1: "Invalid", 6: "Neutral", 1: "Idle"})
        # 100691457 = 0x06006E01: action 6, info 0x6E - 52 = 58, variant 1.
        infos = {58: "Idle"}
        self.assertEqual(sequence_names.sequence_name(100691457, table, infos), "Neutral Idle 1")

    def test_high_info_range_uses_offset_204(self):
        # 251734785 = 0x0F012B01: action 15 Work, raw info 299 = 95 + 204
        # (Broom; the shipped CFGs play work_clean_broom_01 for it).
        actions, infos = {15: "Work", 6: "Neutral"}, {95: "Broom", 58: "Idle"}
        self.assertEqual(sequence_names.sequence_name(251734785, actions, infos), "Work Broom 1")
        # The +52 range still wins where it names an info.
        self.assertEqual(sequence_names.sequence_name(100691457, actions, infos), "Neutral Idle 1")

    def test_unknown_id_reads_as_number(self):
        self.assertEqual(sequence_names.sequence_name(1000, {}, {}), "Sequence 1000")

    def test_unknown_id_names_the_animation_it_plays(self):
        # 1800 has no tables: id 1000 plays m_resident_normal_idle_01 there.
        self.assertEqual(sequence_names.sequence_name(1000, {}, {}, "m_resident_normal_idle_01"),
                         "Sequence 1000 · m_resident_normal_idle_01")
        entries = {0: [("walk_01.rdm", "x", 1.0, 0)], 1: []}
        clips = [{"model": 1, "animation": 0}, {"model": 0, "animation": 0}]
        self.assertEqual(sequence_names.clip_animation_name(clips, entries.get), "walk_01")


    def test_anno_1800_names_its_plain_ids(self):
        types = {"idle01": 1000, "work11": 3020, "riotspecial01": 5350, "wave": 7,
                 "default": 0}
        self.assertEqual([sequence_names.sequence_name(ident, {}, {}, "clip_01", types)
                          for ident in (1000, 3020, 5350, 7, 8, 0)],
                         ["Idle 1 · 1000", "Work 11 · 3020", "Riotspecial 1 · 5350", "Wave · 7",
                          "Sequence 8 · clip_01", "Sequence 0 · clip_01"])

    def test_the_names_of_1800_stay_in_1800(self):
        for game, first in (("1800", "Idle 1 · 1000 (default)"),
                            ("117", "Sequence 1000 · idle (default)")):
            browser = _browser()
            browser._game_id = lambda now=game: now
            browser._sequence_ids_by_game = {"1800": {"idle01": 1000}}
            info = browser._sequence_info(["data/u/unit.cfg"], "data/u/unit.cfg")
            self.assertEqual(info["choices"][0]["label"], first)


class PickedSequenceTests(unittest.TestCase):
    def test_default_plays_idle_and_pick_plays_work(self):
        browser = _browser()
        raw, timing = browser._cfg_default_animation(CFG, 0)
        self.assertEqual((raw, timing["sequence"]), ("data/u/anim/idle.rdm", 1000))
        raw, timing = browser._cfg_default_animation(CFG, 0, sequence_id=3000)
        self.assertEqual((raw, timing["sequence"], timing["looped"]),
                         ("data/u/anim/work.rdm", 3000, False))

    def test_looped_work_is_the_default_over_idle(self):
        # Heavy 06: idle 1000 barely moves; the viewer opens on work 3000.
        looped_work = CFG.replace(
            "<SequenceID>3000</SequenceID><Speed>1</Speed><Looped>0</Looped>",
            "<SequenceID>3000</SequenceID><Speed>1</Speed><Looped>1</Looped>")
        raw, timing = _browser()._cfg_default_animation(looped_work, 0)
        self.assertEqual((raw, timing["sequence"]), ("data/u/anim/work.rdm", 3000))
        # A one-shot work sequence would stop: idle stays the default.
        self.assertEqual(_browser()._cfg_default_animation(CFG, 0)[1]["sequence"], 1000)

    def test_117_work_is_the_work_action(self):
        import cfg_text
        self.assertTrue(cfg_text.is_work_sequence(251734785))   # Work Broom 1
        self.assertFalse(cfg_text.is_work_sequence(100694785))  # Neutral Walk 1
        self.assertFalse(cfg_text.is_work_sequence(2000))       # 1800 walk

    def test_missing_pick_falls_back_to_default(self):
        raw, timing = _browser()._cfg_default_animation(CFG, 0, sequence_id=42)
        self.assertEqual(timing["sequence"], 1000)

    def test_pick_applies_only_to_its_cfg(self):
        self.assertEqual(_browser(choice=("data/u/unit.cfg", 3000))._picked_sequence(), 3000)
        self.assertIsNone(_browser(choice=("data/u/unit.cfg", 3000),
                                   current="data/other.cfg")._picked_sequence())

    def test_sequence_info_lists_choices_with_default(self):
        info = _browser(choice=("data/u/unit.cfg", 3000))._sequence_info(
            ["data/u/unit.cfg"], "data/u/unit.cfg")
        self.assertEqual([(c["id"], c["label"], c["length"], c["looped"])
                          for c in info["choices"]],
                         [(1000, "Sequence 1000 · idle (default)", 2.0, True),
                          (3000, "Sequence 3000 · work", 4.5, False)])
        self.assertEqual((info["default"], info["current"]), (1000, 3000))

    def test_effect_only_sequences_can_be_picked(self):
        # 117 Volcano: no model moves; Work Attack 1 runs its smoke and lava,
        # the calm sequences only raise a state.
        def sequence(ident, looped, element):
            return (f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{ident}</SequenceID>"
                    f"<Speed>1</Speed><Looped>{looped}</Looped><Track><TrackElement>{element}"
                    "</TrackElement></Track></Config>")
        times = "<StartTime>0</StartTime><EndTime>{}</EndTime>"
        calm = "<Type>2</Type>" + times.format(600) + "<Condition>64</Condition>"
        erupt = "<Type>1</Type>" + times.format(47933) + "<ParticleID>1</ParticleID>"
        volcano = ("<Config><Sequences>" + sequence(251691777, 1, calm)
                   + sequence(251684353, 0, erupt) + "</Sequences></Config>")
        browser = _browser(choice=("data/u/unit.cfg", 251684353))
        browser._read_entry = lambda path: volcano if path == "data/u/unit.cfg" else ""
        info = browser._sequence_info(["data/u/unit.cfg"], "data/u/unit.cfg")
        self.assertEqual([(c["id"], c["length"], c["looped"]) for c in info["choices"]],
                         [(251684353, 47.933, False), (251691777, 0.6, True)])
        self.assertEqual((info["default"], info["current"]), (251691777, 251684353))

    def test_still_clip_is_marked_no_motion(self):
        # 1800 electricity_02: the default el_idle01 holds every bone still.
        still = RdmAnimation(0.333, 4, [AnimationTrack("gen", [0.0, 0.333],
                                                       [(0, 0, 0, 1), (0, 0, 0, -1)],
                                                       [(1, 2, 3), (1, 2, 3)])])
        shaking = RdmAnimation(6.666, 15, [AnimationTrack("gen", [0.0, 0.1],
                                                          [(0, 0, 0, 1)] * 2,
                                                          [(1, 2, 3), (1, 2, 3.008)])])
        clips = {"data/u/anim/idle.rdm": still, "data/u/anim/work.rdm": shaking}
        browser = _browser()
        browser._load_cfg_clip = lambda cfg, raw, trace_id="": (clips.get(raw), raw)
        info = browser._sequence_info(["data/u/unit.cfg"], "data/u/unit.cfg")
        self.assertEqual([c["label"] for c in info["choices"]],
                         ["Sequence 1000 · idle (default, no motion)", "Sequence 3000 · work"])

    def test_unreadable_clip_is_not_called_still(self):
        browser = _browser()
        browser._load_cfg_clip = lambda cfg, raw, trace_id="": (None, "")
        info = browser._sequence_info(["data/u/unit.cfg"], "data/u/unit.cfg")
        self.assertNotIn("no motion", " ".join(c["label"] for c in info["choices"]))


class ClipMotionTests(unittest.TestCase):
    def test_threshold(self):
        def clip(turn_w, move):
            return RdmAnimation(1.0, 30, [AnimationTrack(
                "b", [0.0, 1.0], [(0, 0, 0, 1), (0, 0, (1 - turn_w * turn_w) ** 0.5, turn_w)],
                [(0, 0, 0), (0, 0, move)])])
        self.assertFalse(clip_moves(clip(1.0, 0.0)))
        self.assertFalse(clip_moves(clip(1.0, 0.000009)))  # under 0.01 mm
        self.assertTrue(clip_moves(clip(1.0, 0.00002)))
        self.assertTrue(clip_moves(clip(0.99999, 0.0)))  # about 0.5 degrees


if __name__ == "__main__":
    unittest.main()
