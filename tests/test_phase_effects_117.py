"""Effects a volcano phase of Anno 117 switches on at an object's markers."""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import cfg_text
import ifo_markers
import particle_playback
import phase_effects_117

ERUPTION, WINTER = 144837, 145212
PHASE = ("<Name>Phase 2 - Eruption</Name><VolcanoPhase><Duration><BaseDuration>480000"
         "</BaseDuration></Duration><PhaseSequence><Action>Work</Action><Info>Attack</Info>"
         "<Variant>1</Variant><StartTime>8000</StartTime></PhaseSequence></VolcanoPhase>")


def _config(phases, cfgs, extra="", condition="VolcanoPhase"):
    active = "".join(f"<Item><PhaseGUID>{guid}</PhaseGUID><StartTime>{start}</StartTime></Item>"
                     for guid, start in phases)
    paths = "".join(f"<Item><CFGPath>{path}</CFGPath></Item>" for path in cfgs)
    return (f"<Name>effect</Name><VisualEffectConfig><DummyVisibilityCondition>{condition}"
            f"</DummyVisibilityCondition><ActivePhases>{active}</ActivePhases>"
            f"<CFGs>{paths}</CFGs>{extra}</VisualEffectConfig>")


def _tables():
    tables = phase_effects_117.Tables()
    tables.add(ERUPTION, "VolcanoPhase", None, PHASE)
    tables.add(WINTER, "VolcanoPhase", None, "<Name>Phase 3 - Winter</Name>")
    tables.add(1, "VisualEffectConfig", None, _config([(ERUPTION, 45000)], ["smoke.cfg"]))
    tables.add(2, "VisualEffectConfig", None, _config(
        [(ERUPTION, 30000)], ["a.cfg", "b.cfg", "c.cfg"],
        "<IsLooping>1</IsLooping><AverageEffectDuration>6000</AverageEffectDuration>"))
    tables.add(3, "VisualEffectConfig", None, _config([(WINTER, 0)], ["cloud.cfg"]))
    tables.add(4, "VisualEffectConfig", None, _config([], ["sand.cfg"], condition="None"))
    return tables


def _collect(tags, sequence="Work Attack 1"):
    lines = []

    def collect_cfg(cfg, world):
        return {"lights": [{"name": cfg, "at": world[12:15]}],
                "particles": [{"name": cfg, "at": world[12:15]}]}

    def plan(markers):
        for record in markers["particles"]:
            record["run"] = {"mode": particle_playback.RUN_OWN}
    box = {"kind": "Dummy", "name": "crater", "pos": (1.0, 2.0, 3.0),
           "rot": (0.0, 0.0, 0.0, 1.0), "tags": tags}
    found = phase_effects_117.collect([box], _tables(), sequence, collect_cfg, plan,
                                      lambda message, **fields: lines.append((message, fields)))
    return found, lines


class PhaseEffectTests(unittest.TestCase):
    def test_effect_starts_with_its_phase_and_outlasts_the_sequence(self):
        found, _lines = _collect((1,))
        smoke, = found["particles"]
        self.assertEqual(list(smoke["at"]), [1.0, 2.0, 3.0])
        # 45 s into the phase, whose sequence starts at 8 s.
        self.assertIsNone(particle_playback.effect_time(smoke["run"], 36.9))
        self.assertAlmostEqual(particle_playback.effect_time(smoke["run"], 60.0), 23.0)
        light = cfg_text.GateRun(found["lights"][0]["gates"][0])
        self.assertEqual([light.shown(at) for at in (36.9, 37.1, 300.0)], [False, True, True])

    def test_looping_effects_take_turns(self):
        found, _lines = _collect((2,))
        for at, shown in ((21.0, None), (23.0, "a.cfg"), (29.0, "b.cfg"), (35.0, "c.cfg"),
                          (41.0, "a.cfg")):
            live = [record["name"] for record in found["particles"]
                    if particle_playback.effect_time(record["run"], at) is not None]
            self.assertEqual(live, [shown] if shown else [], at)

    def test_other_phases_and_unknown_tags_are_reported(self):
        found, lines = _collect((3, 4, 99))
        self.assertEqual(found, {"lights": [], "particles": []})
        self.assertEqual([fields["guid"] for _message, fields in lines], [3, 4, 99])
        found, lines = _collect((1,), sequence="Work Neutral 1")
        self.assertEqual(found["particles"], [])
        self.assertEqual(lines[0][0], "no phase plays this sequence")


class MarkerTagTests(unittest.TestCase):
    IFO = ("<Info><Dummy><Name>light</Name><MetaTags>{}</MetaTags></Dummy>"
           "<Dummy><Name>plain</Name></Dummy></Info>")

    def test_repeated_tags_are_read_once(self):
        tag = "<Tag><Type>1</Type><Value>{}</Value></Tag>\n"
        text = self.IFO.format((tag.format(149420) + tag.format(152542)) * 500)
        short = ifo_markers.drop_repeated_tags(text)
        self.assertEqual(short.count("<Tag>"), 2)
        tagged, plain = ifo_markers.parse_ifo(short)["boxes"]
        self.assertEqual(tagged["tags"], (149420, 152542))
        self.assertNotIn("tags", plain)
        self.assertEqual(ifo_markers.parse_ifo(text), ifo_markers.parse_ifo(short))
        self.assertEqual(ifo_markers.mirror_x({"boxes": [tagged]})["boxes"][0]["tags"],
                         (149420, 152542))


if __name__ == "__main__":
    unittest.main()
