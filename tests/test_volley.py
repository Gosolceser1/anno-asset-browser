"""The archers who light the burning hole (volley, archers_117, arrow_flight_117)."""
import math
import os
import sys
import unittest
from array import array
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "app"))

import archers_117
import arrow_flight_117
import figures
import gl_figure_shadows
import volley

ASSETS = f"""<Asset><Template>Projectile</Template><Values><Projectile>
<ProjectileSpeed>10</ProjectileSpeed><ShotAngle>30</ShotAngle></Projectile><Standard>
<GUID>1</GUID></Standard><Filename>data/plain.cfg</Filename></Values></Asset>
<Asset><BaseAssetGUID>1</BaseAssetGUID><Values><Standard><GUID>2</GUID></Standard>
<Filename>data/Burning.cfg</Filename></Values></Asset>
<Asset><Values><Standard><GUID>3</GUID></Standard><AttackBehaviorTorch>
<ProjectileGUID>2</ProjectileGUID></AttackBehaviorTorch>
<ModelPath>{archers_117.ARCHER}</ModelPath></Values></Asset>"""
ARCHER = """<Config><Files><Config><ConfigType>FILE</ConfigType><Transformer><Config>
<ConfigType>VISIBILITY_TRANSFORM</ConfigType><Conditions>32</Conditions></Config></Transformer>
<FileName>data/bow/bow.cfg</FileName></Config><Config><ConfigType>FILE</ConfigType><Transformer>
<Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType><Conditions>256</Conditions></Config>
</Transformer><FileName>data/arrow/arrow_01.cfg</FileName></Config></Files></Config>"""
SHOOTING = {"speed": 1.0, "condition_windows": [
    {"bits": 32, "start": 0.0, "end": 0.868}, {"bits": 256, "start": 0.0, "end": 0.901}]}
STILL = figures.STILL
TROOP = volley.Troop("archer", "arrow", STILL, STILL, 0.9, (0.1, 0.4, 0.0), 0.0, 0.6,
                     10.0, 30.0, 0.14, -1.0)
LOW, HIGH = (-1.0, 0.0, -1.0), (1.0, 2.0, 1.0)
TARGET = (0.0, 1.0, 1.0)
WALL = [(((-1.0, 0.0, 1.0), (1.0, 0.0, 1.0), (1.0, 2.0, 1.0)), 0.0, 2.0, 0, False),
        (((-1.0, 0.0, 1.0), (1.0, 2.0, 1.0), (-1.0, 2.0, 1.0)), 0.0, 2.0, 1, False)]
TOWARD = (0.0, 0.0, 1.0)


def begun():
    return volley.Volley(TROOP, TARGET, 0.6, volley.line_up(TROOP, TARGET, TOWARD, LOW, HIGH))


class FlightTests(unittest.TestCase):
    FLIGHT = arrow_flight_117.Flight((0.0, 0.3, 0.0), (4.0, 1.2, 3.0), 10.0, 30.0)

    def test_it_goes_evenly_over_the_ground_and_hits(self):
        self.assertAlmostEqual(self.FLIGHT.seconds, 0.5)
        place, _way = self.FLIGHT.at(0.25)
        self.assertAlmostEqual(place[0], 2.0)
        for a, b in zip(self.FLIGHT.at(0.5)[0], self.FLIGHT.target):
            self.assertAlmostEqual(a, b)

    def test_it_leaves_at_its_angle(self):
        way = self.FLIGHT.at(0.0)[1]
        self.assertAlmostEqual(math.degrees(math.asin(way[1])), 30.0)

    def test_after_the_hit_it_stays(self):
        self.assertEqual(self.FLIGHT.at(9.0), self.FLIGHT.at(0.5))


class GameDataTests(unittest.TestCase):
    def test_what_the_burning_arrow_leaves_out_its_base_says(self):
        self.assertEqual(archers_117.burning_shot(ASSETS),
                         archers_117.Shot(10.0, 30.0, "data/burning.cfg"))

    def test_nothing_is_made_up(self):
        self.assertIsNone(archers_117.burning_shot(ASSETS.replace("ShotAngle", "Other")))
        self.assertIsNone(archers_117.burning_shot(""))

    def test_the_arrow_leaves_when_the_hand_no_longer_shows_it(self):
        self.assertEqual(archers_117.leaves_bow(ARCHER, SHOOTING), 0.901)
        self.assertIsNone(archers_117.leaves_bow(ARCHER.replace("256", "512"), SHOOTING))


class LineUpTests(unittest.TestCase):
    def test_all_stand_on_the_ground_outside_the_building(self):
        for archer in begun().archers:
            x, y, z = archer.place
            self.assertEqual(y, LOW[1])
            self.assertFalse(LOW[0] <= x <= HIGH[0] and LOW[2] <= z <= HIGH[2])

    def test_a_foundation_below_the_ground_does_not_sink_them(self):
        found = volley.line_up(TROOP, TARGET, TOWARD, (-1.0, -0.7, -1.0), HIGH)
        self.assertEqual({archer.place[1] for archer in found}, {0.0})

    def test_their_shadows_lie_away_from_the_sun_and_fit_the_picture(self):
        x, z = gl_figure_shadows.lies((1.0, 1.0, 0.0))
        self.assertAlmostEqual(x, -1.0)
        self.assertAlmostEqual(z, 0.0)
        low = gl_figure_shadows.lies((1.0, 0.0, 0.0))[0]        # no endless ones
        self.assertGreater(low, -5.0)
        middle_x, middle_z, half = gl_figure_shadows.field([(0, 0, 0), (4, 0, 0)], 0.5, (1, 1, 0))
        for place in (0.0, 4.0, -0.5):
            self.assertLess(abs(place - middle_x), half)
        self.assertEqual(middle_z, 0.0)

    def test_the_way_to_a_high_spot_is_long_enough_for_the_angle(self):
        high = (0.0, 9.0, 1.0)
        flight = volley.line_up(TROOP, high, TOWARD, LOW, HIGH)[0].flight
        self.assertGreater(flight.far * math.tan(math.radians(30.0)), high[1] - flight.start[1])

    def test_they_choose_the_side_the_wall_looks_to(self):
        self.assertEqual(volley.faces(WALL, TARGET, TOWARD), (0.0, 0.0, 1.0))
        way = (math.sin(1.0), 0.0, math.cos(1.0))
        for aside in volley.sides(way, (0.0, 0.0, 1.0)):
            self.assertGreaterEqual(volley._turned(way, aside)[2], volley.FACED)

    def test_a_roof_leaves_every_side_open(self):
        roof = [(((-1, 1, 0), (1, 1, 0), (0, 1, 2)), 0.0, 2.0, 0, False)]
        self.assertIsNone(volley.faces(roof, TARGET, (0.0, 1.0, 0.0)))
        self.assertEqual(volley.sides(TOWARD, None), volley.ASIDES)


class VolleyTests(unittest.TestCase):
    def test_the_first_hits_the_middle_and_the_others_the_wall(self):
        flying = begun()
        flying.seek(iter(WALL))
        while flying._search is not None:
            flying.work()
        targets = [archer.flight.target for archer in flying.archers]
        self.assertEqual(targets[0], TARGET)
        for target in targets[1:]:
            self.assertAlmostEqual(target[2], 1.0)
            self.assertNotEqual(target, TARGET)

    def test_no_arrow_flies_before_it_left_the_bow(self):
        flying = begun()
        self.assertEqual(flying.arrows_at(flying.archers[0].draws + 0.89), [])
        self.assertEqual(len(flying.arrows_at(flying.archers[0].draws + 0.91)), 1)

    def test_an_arrow_goes_with_the_wall_it_sticks_in(self):
        flying = begun()        # all in the middle, no spots sought
        late = flying.ends()
        self.assertEqual(len(flying.arrows_at(late)), volley.MANY)
        self.assertEqual(flying.arrows_at(late, gone=0.1), [])

    def test_they_leave_in_the_end(self):
        flying = begun()
        self.assertEqual(len(flying.archers_at(flying.hits)), volley.MANY)
        self.assertEqual(flying.archers_at(flying.ends()), [])

    def test_the_tip_points_the_way_it_flies(self):
        way = (0.6, 0.0, 0.8)
        for tip in (1.0, -1.0):
            matrix = volley.pointed((1.0, 2.0, 3.0), way, tip)
            for i in range(3):
                self.assertAlmostEqual(matrix[i] * tip, way[i])

    def test_a_game_without_archers_is_told_apart(self):
        viewer = SimpleNamespace(model=SimpleNamespace())
        self.assertFalse(volley.Archers(viewer).can_come)
        viewer.model.load_archers = lambda: None
        self.assertTrue(volley.Archers(viewer).can_come)

    def test_when_nobody_comes_the_hole_does_not_wait_for_ever(self):
        said = []
        archers = volley.Archers(SimpleNamespace(model=None, _flash_hint=said.append))
        archers._target, archers._failed = TARGET, True
        self.assertIsNone(archers.step(None, LOW, HIGH, None))
        self.assertFalse(archers.waits or archers.busy)
        self.assertEqual(said, [volley.NOBODY])


    def test_they_shoot_at_nothing_smaller_than_themselves(self):
        said = []
        archers = volley.Archers(SimpleNamespace(model=None, _flash_hint=said.append))
        archers._target, archers._troop = TARGET, TROOP
        self.assertIsNone(archers.step(None, LOW, (1.0, 0.5, 1.0), None))
        self.assertFalse(archers.waits or archers.busy)
        self.assertEqual(said, [volley.TOO_SMALL])


class FigureTests(unittest.TestCase):
    MODEL = SimpleNamespace(
        triangles=[(((0, 0, 0), (1, 0, 0), (0, 1, 0)), ((0, 0), (1, 0), (0, 1)), 4)],
        vertex_skin=[((1, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * 3,
        skin=SimpleNamespace(names=["a", "b"]), material_alpha={4: "MASK"})

    def test_a_figure_has_its_joints_and_normals(self):
        found = figures.figure(self.MODEL)
        self.assertEqual((found.runs, found.joints, found.masked), (((4, 0, 3),), 2, {4}))
        self.assertEqual(list(found.corners[5:8]), [0.0, 0.0, 1.0])

    def test_what_a_pose_no_longer_shows_is_found(self):
        corners = figures.figure(self.MODEL).corners
        whole = array("f", STILL.poses[0] * 2)
        gone = array("f", [*STILL.poses[0], *[0.0] * 16])
        self.assertEqual(len(figures.vanishes(corners, whole, gone)), 3)
        self.assertEqual(figures.vanishes(corners, whole, whole), [])


if __name__ == "__main__":
    unittest.main()
