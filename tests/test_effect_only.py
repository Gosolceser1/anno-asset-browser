"""Objects of particle effects without a model open and play in the 3D view.

User report (117 River, lava_splash_01.cfg): "No referenced images" although
the CFG holds two effects.
"""
import os
import sys
import types
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.join(ROOT, "tests"))

import effect_only  # noqa: E402
import package_glb  # noqa: E402
import particle_playback as pp  # noqa: E402
import particle_rdp  # noqa: E402
from mesh_viewer import GlbModel  # noqa: E402
from test_particle_effects import IDENTITY, sample_rdp  # noqa: E402

BOX = {"center": [1.0, 2.0, 3.0], "extent": [4.0, 5.0, 6.0]}
FIELDS = "".join(f"<{name}.{axis}>{value}</{name}.{axis}>" for name, key in
                 (("Center", "center"), ("Extent", "extent"))
                 for axis, value in zip("xyz", BOX[key]))
CFG = ("<Config><ConfigType>MAIN</ConfigType>" + FIELDS + "<Particles><Config>"
       "<ConfigType>PARTICLE</ConfigType></Config></Particles></Config>")


def emitter(effect_looped, **run):
    effect = particle_rdp.parse_rdp(sample_rdp(looped=effect_looped))
    record = {"matrix": list(IDENTITY), "tint": [1.0] * 4, "timeScale": 2.0, "index": 0,
              "run": {"mode": pp.RUN_OWN, **run}}
    return types.SimpleNamespace(record=record, effect=effect, textures={0: "a"}, game="1800",
                                 maps={}, follow=None)


class BoxTests(unittest.TestCase):
    def test_the_box_is_the_cfgs_own(self):
        self.assertEqual(effect_only.own_box(CFG), BOX)
        self.assertIsNone(effect_only.own_box("<Config><ConfigType>MAIN</ConfigType></Config>"))

    def test_corners_span_the_box_and_mirror_in_x(self):
        points = effect_only.corners(BOX)
        self.assertEqual(len(points), 8)
        self.assertEqual([min(axis) for axis in zip(*points)], [-3.0, -3.0, -3.0])
        self.assertEqual(effect_only.mirrored(BOX)["center"], [-1.0, 2.0, 3.0])


class PackageTests(unittest.TestCase):
    def model(self, **markers):
        glb, _ = package_glb.merge_glb_instances({}, [], None, scene_markers=markers)
        return GlbModel(glb)

    def test_a_package_of_effects_loads_without_triangles(self):
        model = self.model(lights=[], particles=[{"pos": [0, 0, 0]}], effectBox=BOX)
        self.assertEqual((model.triangles, model.effect_box), ([], BOX))

    def test_an_empty_package_without_effects_is_still_an_error(self):
        with self.assertRaisesRegex(ValueError, "no triangles"):
            self.model(lights=[], particles=[])


class ReplayTests(unittest.TestCase):
    def test_effects_that_play_once_start_again_together(self):
        once, forever = emitter(False), emitter(True)
        self.assertEqual(effect_only.replay([once, forever]), 1.0)  # 4 x 125 ms x TimeScale 2
        self.assertAlmostEqual(pp.effect_time(once.record["run"], 2.25), 0.25)
        self.assertEqual(pp.effect_time(forever.record["run"], 2.25), 2.25)

    def test_a_sequence_that_plays_once_repeats_after_its_effects(self):
        # 1800 water_impact_01.cfg: sequence 0 is not looped.
        clip = {"mode": pp.RUN_CLIP, "windows": [[0.5, 1.2]], "length": 1.2, "speed": 1.0}
        once, looped = emitter(False, looped=False, **clip), emitter(False, looped=True, **clip)
        self.assertEqual(effect_only.replay([once]), 1.5)
        self.assertAlmostEqual(pp.effect_time(once.record["run"], 2.1), 0.1)
        self.assertEqual(effect_only.replay([looped]), 0.0)

    def test_the_frame_holds_every_sprite_shown(self):
        effects = types.SimpleNamespace(
            emitters=[emitter(False)], images={"a": types.SimpleNamespace(size=(64, 64))})
        box = effect_only.seen_box(effects)
        camera = {"right": (1.0, 0.0, 0.0), "up": (0.0, 1.0, 0.0), "view": tuple(IDENTITY)}
        for batch in pp.frame_batches(effects.emitters, 1.0 / 32, camera, {"a": (64, 64)}):
            xs = pp.corner_vertices(batch, camera)[0::pp.VERTEX_FLOATS]
            self.assertLessEqual(box["center"][0] - box["extent"][0], min(xs) + 1e-6)
            self.assertGreaterEqual(box["center"][0] + box["extent"][0], max(xs) - 1e-6)
        self.assertIsNone(effect_only.seen_box(types.SimpleNamespace(emitters=[], images={})))

    def test_only_an_entry_another_sequence_plays_waits_for_a_pick(self):
        off = {"run": {"mode": pp.RUN_OFF}, "tint": [1.0] * 4}
        self.assertTrue(effect_only.waits_for_sequence([off]))
        self.assertFalse(effect_only.waits_for_sequence([{**off, "damageScale": 0.0}]))


if __name__ == "__main__":
    unittest.main()
