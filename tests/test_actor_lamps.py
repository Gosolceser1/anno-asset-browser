"""Lamps of people and vehicles (app/actor_lamps.py): they burn while the script
plays their sequence, and go where their owner goes."""
import os
import sys
import types
import unittest

sys.path[:0] = [os.path.join(os.path.dirname(__file__), "..", "app"), os.path.dirname(__file__)]

import actor_effects  # noqa: E402
import actor_lamps  # noqa: E402
import anno_asset_browser  # noqa: E402
import package_glb  # noqa: E402
import scene_markers  # noqa: E402
from test_actor_effects import HOSE, RUN, placed, walker  # noqa: E402


def lamp(**fields):
    return {"name": "Light", "pos": [0.0, 1.0, 0.0], "type": 2, "aim": [1.0, 0.0, 0.0],
            "range": 2.0, "scale": 1.0, "diffuse": [1.0, 1.0, 1.0], "intensity": 1.0, **fields}


def lamps_of(plan, timeline=None):
    return actor_effects.collect(placed(timeline or walker()), plan)


class ActorLampTests(unittest.TestCase):
    def test_a_lamp_burns_while_its_sequence_plays(self):
        lights = lamps_of(lambda sequence: [lamp()] if sequence == HOSE else [])
        posed = actor_lamps.ActorLamps().posed
        self.assertTrue(posed(lights, 1.5)[0].get("off"))
        burning, = posed(lights, 2.5)
        self.assertNotIn("off", burning)
        self.assertAlmostEqual(burning["_seconds"], 0.5)

    def test_a_lamp_walks_with_its_owner(self):
        lights = lamps_of(lambda sequence: [lamp()])
        posed, = actor_lamps.ActorLamps().posed(lights, 2.5)
        for found, wanted in zip(posed["pos"], (2.0, 1.0, 0.0)):
            self.assertAlmostEqual(found, wanted, places=4)
        self.assertEqual(lights[0]["pos"], [0.0, 1.0, 0.0])     # the record stays

    def test_the_x_mirror_mirrors_the_walk(self):
        lights = lamps_of(lambda sequence: [lamp()])
        mirrored = package_glb.mirror_scene_markers({"lights": lights})["lights"]
        posed, = actor_lamps.ActorLamps().posed(mirrored, 2.5)
        self.assertAlmostEqual(posed["pos"][0], -2.0, places=4)

    def test_a_lamp_on_a_joint_is_not_moved_twice(self):
        light = lamps_of(lambda sequence: [lamp()])[0]
        light["follow"] = (0, None, None)
        posed, = actor_lamps.ActorLamps().posed([light], 2.5)
        self.assertEqual(posed["pos"], [0.0, 1.0, 0.0])

    def test_building_lamps_pass_through(self):
        still = lamp()
        self.assertFalse(actor_lamps.any_move([still]))
        self.assertIs(actor_lamps.ActorLamps().posed([still], 3.0)[0], still)

    def test_growing_makes_the_reach_grow(self):
        light = lamp()
        actor_lamps._grow(light, [2.0, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 1.0])
        self.assertAlmostEqual(light["scale"], 2.0)
        self.assertEqual(light["aim"], [1.0, 0.0, 0.0])

    def test_a_fading_owner_dims_its_lamp(self):
        for game, light in (("1800", lamp()), ("117", lamp(gain_117=1.0))):
            full = scene_markers.light_color_at(light, game)
            half = scene_markers.light_color_at({**light, "opacity": 0.5}, game)
            if any(full):       # 1800's rules need its installed exe
                self.assertLess(half[0], full[0])


class KnownDarkTests(unittest.TestCase):
    """AssetBrowser._actor_lights does not look twice where no lamp burns."""

    def _lights(self, dark=()):
        asked = []

        def collect(cfg, *, sequence_id, skipped, **_where):
            asked.append(sequence_id)
            return {"lights": [lamp()] if sequence_id == HOSE else []}
        browser = types.SimpleNamespace(
            _package_actors=[placed(walker()) for _person in range(3)],
            _collect_cfg_scene_markers=collect, _hang_lights_on_joints=lambda *_args: None)
        found = anno_asset_browser.AssetBrowser._actor_lights(browser, [], dark=dark)
        return [record["pos"] for record in found], asked

    def test_each_sequence_without_a_lamp_is_read_once(self):
        found, asked = self._lights()
        self.assertEqual(len(found), 3)
        self.assertEqual((asked.count(RUN), asked.count(HOSE)), (1, 3))

    def test_what_the_effects_found_out_is_not_read_again(self):
        found, asked = self._lights(dark={("a.cfg", RUN)})
        self.assertEqual(asked, [HOSE] * 3)
        self.assertEqual(found, self._lights()[0])


if __name__ == "__main__":
    unittest.main()
