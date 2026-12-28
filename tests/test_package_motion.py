import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import package_motion  # noqa: E402

CFG = """<Config><Models><Config><ConfigType>MODEL</ConfigType>
<FileName>data/a/body.rdm</FileName>
<Animations><Config><ConfigType>ANIMATION</ConfigType><FileName>data/a/walk.rdm</FileName></Config></Animations>
</Config><Config><ConfigType>MODEL</ConfigType>
<FileName>data/a/tool.rdm</FileName>
<Animations><Config><ConfigType>ANIMATION</ConfigType><FileName>data/a/tool_swing.rdm</FileName></Config></Animations>
</Config></Models>
<Sequences><Config><ConfigType>SEQUENCE</ConfigType><SequenceID>3000</SequenceID><Looped>1</Looped>
<Tracks><Config><TrackElements>
<TrackElement><ModelID>0</ModelID><AnimationID>0</AnimationID><StartTime>0</StartTime><EndTime>1000</EndTime></TrackElement>
</TrackElements></Config></Tracks></Config></Sequences></Config>"""


def browser(entries, models):
    return types.SimpleNamespace(
        entries=entries,
        _read_entry=lambda path: CFG,
        _cfg_model_rows=lambda cfg, text: [("model", path, None) for path in models],
        _picked_sequence=lambda: None,
        _sequence_name_tables=lambda: ({}, {}),
        _asset_default_sequence=lambda cfg, trace="": None,
        _collect_cfg_package_nodes=lambda *a, **k: [],
        _feedback_actor_cfgs=lambda *a, **k: [])


class MotionTests(unittest.TestCase):
    """The reader lists sequences and flags drawn models left still."""

    def build(self, placed, entries=("data/a/walk.rdm",)):
        rows = [{"owner": "x.cfg", "rdm": path} for path in placed]
        b = browser(dict.fromkeys(entries, 1), ["data/a/body.rdm", "data/a/tool.rdm"])
        return package_motion.build(b, "x.cfg", {"placement_rows": rows})

    def test_lists_the_played_sequence(self):
        row = self.build(["data/a/body.rdm"])["cfgs"][0]
        self.assertEqual(row["played"], 3000)
        self.assertTrue(row["sequences"][0]["played"])

    def test_a_drawn_still_model_is_a_problem(self):
        problems = self.build(["data/a/body.rdm", "data/a/tool.rdm"])["problems"]
        self.assertTrue(any("tool.rdm" in p and "stands still" in p for p in problems))

    def test_an_undrawn_still_model_is_not(self):
        self.assertEqual(self.build(["data/a/body.rdm"])["problems"], [])

    def test_a_117_feedback_actor_is_known_by_its_copy(self):
        b = browser({}, ["data/a/body.rdm"])
        b._feedback_actor_cfgs = lambda *_a, **_k: [("data/a/man.cfg", None, "")]
        rows = {"placement_rows": [{"owner": "shared/a/man.cfg", "rdm": "data/a/body.rdm"}]}
        for game, actor in (("117", True), ("1800", False)):
            b.app = types.SimpleNamespace(game=game)
            report = package_motion.build(b, "x.cfg", rows)
            self.assertEqual([row["feedback_actor"] for row in report["cfgs"]], [False, actor])

    def test_a_117_file_and_its_copy_are_reported_once(self):
        b = browser({}, ["data/a/body.rdm"])
        rows = {"placement_rows": [{"owner": "shared/x.cfg", "rdm": "data/a/body.rdm"}]}
        for game, count in (("117", 1), ("1800", 2)):
            b.app = types.SimpleNamespace(game=game)
            self.assertEqual(len(package_motion.build(b, "data/x.cfg", rows)["cfgs"]), count)

    def test_a_missing_clip_is_a_problem(self):
        problems = self.build(["data/a/body.rdm"], entries=())["problems"]
        self.assertTrue(any("not in the archives" in p for p in problems))


if __name__ == "__main__":
    unittest.main()
