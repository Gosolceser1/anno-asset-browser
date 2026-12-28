"""The flames on the edge of the burning hole: where they are and when they burn."""
import math
import random
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import burn_edge  # noqa: E402
import burn_fire  # noqa: E402
import burn_loose  # noqa: E402
import burn_points  # noqa: E402
from slice_hole import HoleCut  # noqa: E402

LOW, HIGH = (-4.0, 0.0, -4.0), (4.0, 6.0, 4.0)
# A wall of two triangles, one material; nobody stands on it.
WALL = [(((-4.0, 0.0, 0.0), (4.0, 0.0, 0.0), (4.0, 6.0, 0.0)), None, 0),
        (((-4.0, 0.0, 0.0), (4.0, 6.0, 0.0), (-4.0, 6.0, 0.0)), None, 0)]
HOLE = HoleCut((0.0, 3.0, 0.0), 0.4, burns=True).shape(LOW, HIGH)
STILL = burn_points._WHOLE


def found(model=None, bones=None, materials=(0,), explosion=None):
    near = burn_points.triangles_near(
        model or SimpleNamespace(triangles=WALL), bones, materials, HOLE.centre,
        HOLE.radius + HOLE.burn.ragged, explosion)
    return [place for place in burn_points.places(near, HOLE) if place]


class NoiseTests(unittest.TestCase):
    def test_it_is_smooth_and_between_its_ends(self):
        values = [burn_edge.noise(x * 0.01, 3.4, -2.2) for x in range(-300, 300)]
        self.assertTrue(all(0.0 <= value <= 1.0 for value in values))
        self.assertLess(max(abs(a - b) for a, b in zip(values, values[1:])), 0.03)
        self.assertGreater(max(values) - min(values), 0.3)

    def test_reaches_is_opened_backwards(self):
        for seconds in (burn_edge.SCORCH, 1.3, 2.9, burn_edge.SECONDS):
            self.assertAlmostEqual(burn_edge.reaches(burn_edge.opened(seconds)), seconds)

    def test_radius_at_is_where_the_ragged_edge_comes_by(self):
        for away in (0.2, 1.0, 1.9):
            for wave in (-0.7, 0.0, 0.6):
                radius = burn_edge.radius_at(away, wave, burn_edge.Burn.of(10.0, 2.0))
                now = burn_edge.Burn.of(10.0, 2.0, radius / 2.0)
                self.assertAlmostEqual(away - radius + wave * now.ragged, 0.0)


class PlacesTests(unittest.TestCase):
    def test_no_more_from_inside_once_there_are_enough(self):
        near = list(burn_points.triangles_near(SimpleNamespace(triangles=WALL), None, (0,),
                                               HOLE.centre, 9.0))
        kinds = {place[0] for place in burn_points.places(near, HOLE, {"inside"}) if place}
        self.assertEqual(kinds, {"edge"})

    def test_what_joints_move_is_kept_for_others_but_gets_no_flames(self):
        still, moved = (WALL[0][0], 0.0, 1.0, 0, False), (WALL[1][0], 0.0, 1.0, 1, True)
        there = []
        handed = list(burn_points.kept([still, None, moved], there))
        self.assertEqual((handed, there), ([still, None], [still, None, moved]))

    def test_they_follow_the_ragged_edge_all_around(self):
        edge = [place for kind, place, *_ in found() if kind == "edge"]
        off = [abs(HOLE.burnt_away(place)) for place in edge]
        self.assertLess(max(off), 0.05 * HOLE.radius)
        around = {int((math.atan2(y - 3.0, x) + math.pi) / math.tau * 7.999)
                  for x, y, _z in edge}
        self.assertEqual(around, set(range(8)))

    def test_what_burns_away_is_inside(self):
        inside = [place for kind, place, *_ in found() if kind == "inside"]
        self.assertTrue(inside)
        self.assertTrue(all(HOLE.left(place) < 0.0 for place in inside))

    def test_they_say_where_their_wall_looks(self):
        self.assertEqual({tuple(map(abs, way)) for _kind, _place, way, _source in found()},
                         {(0.0, 0.0, 1.0)})

    def test_other_materials_get_none(self):
        self.assertEqual(found(materials=(1,)), [])

    def test_what_a_joint_moves_gets_none(self):
        moved = (*STILL[:12], 5.0, 0.0, 0.0, 1.0)
        model = SimpleNamespace(triangles=WALL, vertex_skin=[((1, 0, 0, 0), (1.0, 0, 0, 0))] * 3
                                + [((0, 0, 0, 0), (1.0, 0, 0, 0))] * 3)
        some = found(model, [STILL, moved])
        self.assertTrue(some)
        self.assertLess(len(some), len(found()))
        self.assertEqual(found(model, [moved, moved]), [])

    def test_parts_that_went_away_take_the_edge_along(self):
        split = SimpleNamespace(stories={}, piece_of=[0, 0])
        away = SimpleNamespace(split=split, offsets=[(0.0, 0.0, 30.0)], faded=[0.0])
        near = SimpleNamespace(split=split, offsets=[(0.0, 0.0, 0.5)], faded=[0.0])
        self.assertEqual(found(explosion=away), [])
        self.assertTrue(all(place[2] == 0.5 for _kind, place, *_ in found(explosion=near)))

    def test_they_keep_their_distance(self):
        spread = burn_points.Spread(1.0, 2)
        self.assertEqual([spread.offer((x, 0.0, 0.0)) for x in (0.0, 0.9, 1.1, 5.0)],
                         [True, False, True, False])


class BurningTests(unittest.TestCase):
    def test_every_flame_goes_out_once_the_hole_is_open(self):
        fire = burn_fire.BurnFire(SimpleNamespace(
            model=SimpleNamespace(triangles=WALL), bones_now=lambda: None))
        kinds = burn_fire.WALL, burn_fire.ROOF, burn_fire.SMOKE, burn_fire.SPARKS
        fire._kinds = {kind: [None, None] for kind in kinds}
        fire.effects = SimpleNamespace(game="117")
        for _step in fire._laid_out(HOLE, (0,), None):
            pass
        burning = lambda seconds: sum(  # noqa: E731
            burn_fire.strength(flame, seconds) > 0.0 for flame in fire.flames)
        self.assertGreater(burning(burn_edge.SECONDS), 8)
        self.assertEqual(burning(burn_fire.SECONDS), 0)
        # A wall, no roof; and each of its fires gets its turn.
        self.assertEqual({flame.kind for flame in fire.flames}, {"wall", "smoke", "sparks"})
        self.assertEqual({flame.number for flame in fire.flames}, {0, 1})

    def test_a_roof_is_what_looks_up_more_than_sideways(self):
        for facing, flat in (((0.0, 1.0, 0.0), True), ((0.6, 0.8, 0.0), True),
                             ((0.8, 0.6, 0.0), False), ((0.0, -1.0, 0.0), True)):
            self.assertIs(burn_fire._is_flat(facing), flat)

    def test_only_a_117_wall_fire_looks_out_of_the_house(self):
        for game, turned in (("117", True), ("1800", False)):
            fire = burn_fire.BurnFire(None)
            fire._kinds = {burn_fire.WALL: [None]}
            fire.effects = SimpleNamespace(game=game)
            for way in ((1.0, 0.0, 0.0), (0.0, 0.0, 1.0), (0.0, 0.0, -1.0)):
                fire.flames = []
                fire._light(burn_fire.WALL, (0, 0, 0), random.Random(3), 0.0, 1.0, way)
                x_axis = burn_fire.placed((0, 0, 0), 1.0, fire.flames[0].turn)[:3]
                self.assertIs(math.dist(x_axis, way) < 1e-9, turned)

    def test_the_fire_lasts_until_it_is_known_what_hangs(self):
        fire = burn_fire.BurnFire(None)
        fire._search = iter(())
        self.assertEqual(fire.lasts, math.inf)
        fire._search = None
        self.assertEqual(fire.lasts, 0.0)
        fire.loose = [burn_loose.Loose((0, 0, 0), (0, 1, 0), 0.1, 9.0)]
        self.assertGreater(fire.lasts, 9.0 + burn_loose.LASTS)

    def test_an_1800_flame_is_a_tongue_on_the_edge(self):
        import particle_assets
        for game, x in (("1800", 0.0), ("117", 0.7)):
            own = particle_assets.Emitter({"matrix": [*STILL[:12], 0.7, 1.0, 0.0, 1.0],
                                           "growth": [1.0] * 256}, None, game=game)
            fire = burn_fire.BurnFire(None)
            fire._kinds, fire._fits = {burn_fire.WALL: [[own]]}, {burn_fire.WALL: [1.0]}
            fire.flames = [burn_fire.Flame((0.0,) * 3, burn_fire.WALL, 0, 1.0, 0.0, 0.0, 9.0)]
            matrices = [emitter.record["matrix"] for emitter in fire.emitters(5.0, 1.0)]
            self.assertEqual({matrix[12] for matrix in matrices}, {x})
            self.assertEqual(len(matrices), len(burn_fire.LOOKS[game].tongue) or 1)
            if game == "1800":          # smaller the higher it is
                self.assertEqual(matrices, sorted(matrices, key=lambda m: (m[13], -m[5])))
                self.assertGreater(matrices[0][5], 2.0 * matrices[-1][5])

    def test_a_flame_is_as_large_as_the_damage_makes_it(self):
        import particle_assets
        growth = [damage / 255.0 for damage in range(256)]
        own = particle_assets.Emitter({"matrix": [*STILL[:12], 0.0, 1.0, 0.0, 1.0],
                                       "growth": growth}, None, game="117")
        fire = burn_fire.BurnFire(None)
        fire._kinds, fire._fits = {burn_fire.WALL: [[own]]}, {burn_fire.WALL: [0.5]}
        fire.flames = [burn_fire.Flame((0.0, 0.0, 0.0), burn_fire.WALL, 0, 1.0, 0.0, 0.0, 10.0)]
        scale = lambda seconds: [  # noqa: E731
            emitter.record["matrix"][5] for emitter in fire.emitters(seconds, 1.0)]
        self.assertAlmostEqual(scale(5.0)[0], 0.5)
        half, = scale(burn_fire.GROWING / 2)
        self.assertAlmostEqual(half, 0.25, delta=0.01)
        self.assertEqual(scale(0.0), [])            # no damage, nothing drawn
        self.assertEqual(fire.emitters(5.0, 1.0)[0].record["matrix"][13], 0.5)

    def test_strength_never_jumps(self):
        flame = burn_fire.Flame((0, 0, 0), "wall", 0, 1.0, 0.0, 0.5, 2.5)
        values = [burn_fire.strength(flame, step * 0.01) for step in range(300)]
        self.assertEqual(max(values), 1.0)
        self.assertLess(max(abs(a - b) for a, b in zip(values, values[1:])), 0.07)


class RecordTests(unittest.TestCase):
    TEXT = """<Config><Particles><Config><ConfigType>PARTICLE</ConfigType><Transformer><Config>
        <ConfigType>ORIENTATION_TRANSFORM</ConfigType><Position.x>1</Position.x>
        <Scale>1.5</Scale></Config></Transformer><FileName>data\\x\\{0}.rdp</FileName>
        {1}<TimeScale>2</TimeScale><Color><x>3</x><y>2</y><z>1</z></Color><Alpha>0.5</Alpha>
        </Config></Particles></Config>"""

    GROWS = """<Transformer><Config><ConfigType>DAMAGE_TRANSFORM</ConfigType>
        <StartDamage>20</StartDamage><EndDamage>90</EndDamage><StartScale>0</StartScale>
        <EndScale>1</EndScale></Config></Transformer>"""

    def test_each_game_reads_its_own_files_and_their_values(self):
        for game, sources in burn_fire.SOURCES.items():
            texts = {path: self.TEXT.format(only or "any", "")
                     for files in sources.values() for path, only in files}
            found = burn_fire.records(game, texts.get)
            self.assertEqual({kind: len(files) for kind, files in sources.items()},
                             {kind: len(fires) for kind, fires in found.items()})
            flame, = found[burn_fire.WALL][0]
            self.assertEqual((flame["timeScale"], flame["tint"]), (2.0, [3.0, 2.0, 1.0, 0.5]))
            self.assertAlmostEqual(flame["ownScale"], 1.5)
            self.assertEqual(flame["matrix"][12], 1.0)
            self.assertEqual(set(flame["growth"]), {1.0})
            # Sparks are only borrowed: not where the ship has them.
            self.assertEqual(found[burn_fire.SPARKS][0][0]["matrix"][12:15], [0.0, 0.0, 0.0])
        paths = [{path for files in sources.values() for path, _only in files}
                 for sources in burn_fire.SOURCES.values()]
        self.assertFalse(paths[0] & paths[1])

    def test_it_grows_as_the_file_says(self):
        text = self.TEXT.replace("<Transformer>", self.GROWS.replace("</Transformer>", ""), 1)
        text = text.replace("{1}", "").replace("{0}", "any")
        (flame,), = burn_fire.records("1800", lambda _path: text)[burn_fire.WALL]
        self.assertEqual([flame["growth"][damage] for damage in (0, 19, 55, 90, 255)],
                         [0.0, 0.0, 0.5, 1.0, 1.0])

    def test_a_fire_without_its_effects_is_not_picked(self):
        kept, lost = {"file": "a"}, {"file": "b"}
        emitter = SimpleNamespace(record=kept)
        self.assertEqual(burn_fire.loaded({"wall": [[lost], [kept, lost]], "roof": [[lost]]},
                                          [emitter]), {"wall": [[emitter]]})

    def test_what_is_not_there_is_left_out(self):
        self.assertEqual(burn_fire.records("1800", lambda _path: None), {})
        self.assertEqual(burn_fire.records("another", lambda _path: None), {})


if __name__ == "__main__":
    unittest.main()
