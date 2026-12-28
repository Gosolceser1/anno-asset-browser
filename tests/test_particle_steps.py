"""The library works out a picture's effects as particle_playback.frame_draws does."""
import math
import os
import random
import sys
import unittest
from types import SimpleNamespace as Made
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import day_fade  # noqa: E402
import figure_steps  # noqa: E402
import gl_particle_rows  # noqa: E402
import particle_assets  # noqa: E402
import particle_playback  # noqa: E402
import particle_rdp  # noqa: E402
import particle_scene  # noqa: E402
import particle_steps  # noqa: E402
import rust_library  # noqa: E402

RULES = particle_scene.Rules(0.5, 2.0, 0.01, 3.0, 0.4, 0.8, (5.0, 40.0, 1.0, 0.2))
LIGHT = {"ambient": (1.0,) * 3, "diffuse": (1.0,) * 3, "sun_dir": (0.0, 1.0, 0.0),
         "exposure": 1.5, "night_sprites": {"additive": 0.5, "lit": 0.25}}
WINDOW = {"mode": "clip", "length": 4.0, "speed": 2.0, "windows": [[0.5, 2.0], [3.0, 4.0]]}


def view_at(turn):
    c, s = math.cos(turn), math.sin(turn)
    return [c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, 1.0, -2.0, -30.0, 1.0]


def made_up(seed, game, others=False):
    """Effects of all kinds that the library takes over; *others*: and one that it does not."""
    chance, found = random.Random(seed), []
    for number in range(24):
        looped = number % 3 != 0
        materials = [particle_rdp.Material(
            additive=chance.random() < 0.5, order=chance.randrange(3),
            distance_fade=chance.random() < 0.5) for _ in range(1 + number % 2)]
        effect = Made(
            materials=materials, duration=1.0 + chance.random(), frame_count=30, starts=[0],
            looped=looped, lighting=True, self_occlusion=number % 2, frame_time=33.0,
            center=(chance.random(), 1.0, 0.0), occlusion_extents=(1.0, 2.0, 1.0))
        effect.frame_position = lambda time, effect=effect: particle_rdp.Rdp.frame_position(
            effect, time)
        matrix = [2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.5, 0.0,
                  *(chance.uniform(-9.0, 9.0) for _ in range(3)), 1.0]
        record = {"matrix": matrix, "index": number, "timeScale": chance.choice((1.0, 0.5)),
                  "tint": (0.5, 1.0, 0.8, chance.choice((1.0, 0.4, 0.0))),
                  "run": dict(chance.choice(({"mode": "own"}, WINDOW, {"mode": "off"},
                                             {**WINDOW, "looped": False}))),
                  "windImpact": chance.random(), "soft": number % 2 == 0,
                  "shadows": number % 4 == 0, "bypassExposure": number % 5 == 0}
        if number % 6 == 0:
            record.update(daySlice=number // 6 % 6, dayFade=1.0)
        found.append(particle_assets.Emitter(
            record, effect, {at: f"sheet {at}" for at in range(len(materials))}, game=game))
    if others:
        found[7].effect.materials[0] = particle_rdp.Material(line_type=1)
    return found


class StepTests(unittest.TestCase):
    def setUp(self):
        if rust_library.load("picture", figure_steps.VERSION) is None:
            self.skipTest("the compiled library is not there")

    def rows(self, batches):
        table = bytearray(gl_particle_rows.ROW.size * len(batches))
        steps = next((batch.steps[0] for batch in batches if batch.steps), None)
        if steps is not None:
            steps.fill(table, gl_particle_rows.ROW.size, batches, LIGHT, True, True, False)
        else:
            for number, batch in enumerate(batches):
                gl_particle_rows.ROW.pack_into(
                    table, number * gl_particle_rows.ROW.size,
                    *gl_particle_rows.row_of(batch, LIGHT, True, True))
        return bytes(table)

    def compare(self, game, others=False):
        clock = [0.0]
        with mock.patch.object(day_fade, "clock", lambda: clock[0]):
            self.compare_at(clock, game, others)

    def compare_at(self, clock, game, others):
        drawn = 0
        for seed in range(4):
            theirs, ours = made_up(seed, game, others), made_up(seed, game, others)
            keeper = particle_steps.Keeper()
            for picture in range(60):
                clock[0], view = 0.1 * picture, view_at(0.1 * picture)
                camera, elapsed = particle_playback.camera_axes(view), 0.17 * picture
                around = {"scene": particle_scene.Scene(
                    RULES, ((0.6, 0.8), 0.1 * picture), None, particle_scene.camera_place(view)),
                    "night": picture % 20 > 9, "ground": 0.2 * (picture % 3)}
                if picture % 2:
                    around["carry"] = lambda record, at: (
                        None if record["index"] == 5 else (1.0, 0.1 * at[0], -2.0))
                    around["thins"] = lambda record: 0.1 * (record["index"] % 11)
                a = particle_playback.frame_draws(theirs, elapsed, camera, {}, **around)
                b = keeper.draws(ours, ours, elapsed, camera, {}, **around)
                self.assertEqual([(own.texture_key, own.effect.duration) for own in a],
                                 [(own.texture_key, own.effect.duration) for own in b])
                self.assertEqual(self.rows(a), self.rows(b), f"seed {seed}, picture {picture}")
                drawn += len(a)
            self.assertTrue(keeper._made)
        self.assertGreater(drawn, 1000)

    def test_the_same_rows_for_anno_117(self):
        self.compare("117")

    def test_the_same_rows_for_anno_1800(self):
        self.compare("1800")

    def test_a_stream_stays_with_python_and_keeps_its_place(self):
        self.compare("1800", others=True)

    def test_a_list_made_anew_for_each_picture_stays_with_python(self):
        keeper, camera = particle_steps.Keeper(), particle_playback.camera_axes(view_at(0.0))
        scene = particle_scene.Scene(RULES)
        for _picture in range(3):
            own = made_up(1, "1800")
            keeper.draws(own, own, 1.0, camera, {}, scene=scene)
        self.assertFalse(keeper._made)


if __name__ == "__main__":
    unittest.main()
