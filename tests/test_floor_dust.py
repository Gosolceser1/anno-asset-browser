"""Dust and weight where floors break loose and land (floor_dust.py, thud.py)."""
import dataclasses
import math
import os
import random
import sys
import types
import unittest
import unittest.mock
from types import SimpleNamespace

from PIL import Image

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import billows  # noqa: E402
import dust_trails  # noqa: E402
import camera_shakes_117  # noqa: E402
import debris  # noqa: E402
import particle_rdp  # noqa: E402
import rubble_117  # noqa: E402
import rubble_1800  # noqa: E402
import single_things  # noqa: E402
import disassembly  # noqa: E402
import effect_pace  # noqa: E402
import dust_cloud  # noqa: E402
import dust_colour  # noqa: E402
import floor_dust  # noqa: E402
import floors_rise  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402
from falling import Landing  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402
from thud import Thud  # noqa: E402

BOXES = [Box((0, 0, 0), (10, 3, 10)), Box((0, 3, 0), (10, 6, 10)), Box((-1, 6, -1), (11, 9, 11))]
# Dust that shoots out, rises a little, grows and thins out, as in the games' files.
COURSE = billows.Course(3.0, (0.0, 0.7, 0.9, 1.0), (0.0, 0.1, 0.2, 0.3), (0.3, 0.7, 0.9, 1.0),
                        (1.0, 0.9, 0.4, 0.0))
COURSES = {billows.IMPACT: COURSE, billows.COLLAPSE: COURSE}


def _thud(viewer, game="1800"):
    found = Thud(viewer)
    found.game = game
    return found


def setUpModule():
    """The seconds here are those of a house, for this model too (its size: test_slow_motion)."""
    longest = unittest.mock.patch.object(effect_pace, "LONGEST", 1.0)
    longest.start()
    unittest.addModuleCleanup(longest.stop)


class SunkTests(unittest.TestCase):
    def test_dust_goes_down_with_what_raised_it_but_not_below_the_ground(self):
        place = 1.0, 5.0, 2.0
        puff = billows.Billow(place, (0.0, 0.0), 1.0, COURSE, 0.0, 1.0, 1.0, 0.0, 1, (0,),
                              carried=-1.0)
        for now, high in ((-1.0, 5.0), (0.0, 5.0), (-3.0, 3.0), (-9.0, 0.5)):
            self.assertEqual(floor_dust.sunk(puff, place, [(0.0, now, 0.0)], 0.5),
                             (1.0, high, 2.0))
        low = 1.0, 0.2, 2.0                             # raised below it: it stays
        self.assertEqual(floor_dust.sunk(puff, low, [(0.0, -9.0, 0.0)], 0.5), low)
        stays = puff._replace(carried=None)
        self.assertEqual(floor_dust.sunk(stays, place, [(0.0, -9.0, 0.0)], 0.5), place)


class ThinLayerTests(unittest.TestCase):
    def test_only_soft_clouds_that_cover_are_drawn_small(self):
        """Nothing but its soft edge hides them there behind a wall."""
        import gl_thin_layer
        cloud = dict(soft=True, additive=False, line=None, refractive=False)
        self.assertTrue(gl_thin_layer.fits(SimpleNamespace(**cloud)))
        for other in (dict(soft=False), dict(additive=True), dict(line="trail"),
                      dict(refractive=True)):
            self.assertFalse(gl_thin_layer.fits(SimpleNamespace(**{**cloud, **other})))


class BillowTests(unittest.TestCase):
    """How the clouds of dust move."""

    def raised(self, kind, half=(3.0, 2.0), hard=1.0):
        return billows.raised(kind, COURSE, (1.0, 0.0, 2.0), half, hard, 10.0, 5.0,
                              random.Random(4))

    def test_it_comes_and_goes_without_a_jump(self):
        for one in self.raised(billows.LANDS):
            steps = [billows.now(one, one.starts + at / 160.0)
                     for at in range(int(one.lasts * 160.0) + 1)]
            steps = [step for step in steps if step]
            self.assertLess(steps[0][2], 0.05)
            self.assertLess(steps[-1][2], 0.01 * billows.LANDS.thick)
            for was, step in zip(steps, steps[1:]):
                self.assertLess(abs(step[2] - was[2]), 0.15 * one.thick)
                self.assertGreater(step[1], was[1])                         # it only grows
        self.assertIsNone(billows.now(one, one.starts - 0.01))
        self.assertIsNone(billows.now(one, one.starts + one.lasts + 1e-6))

    def test_it_shoots_out_and_the_air_brakes_it(self):
        one = self.raised(billows.ROLLS)[0]
        far = [billows.now(one, one.starts + share * one.lasts)[0][0] - one.place[0]
               for share in (0.0, 0.33, 0.66, 0.999)]
        self.assertGreater(abs(far[1] - far[0]), 2.0 * abs(far[2] - far[1]))
        self.assertAlmostEqual(far[3], one.out[0], delta=0.01 * abs(one.out[0]))

    def test_each_games_dust_goes_as_its_own_effect_does(self):
        """Two effects: one is there at once and rises, one comes slowly and spreads."""
        def effect(places, colours):
            def frame(time):
                share = time / 2.0
                return [SimpleNamespace(position=places(share, side), scale=(1.0 + share,) * 3,
                                        color=(1.0, 1.0, 1.0, colours(share)))
                        for side in (-1.0, 1.0)]
            return SimpleNamespace(duration=2.0, center=(0.0, 0.0, 0.0), frame=frame)
        rises = billows.course(effect(lambda share, side: (side, 4.0 * share, 0.0),
                                      lambda share: 1.0 - share), 1.5)
        spreads = billows.course(effect(lambda share, side: (side * (1.0 + 4.0 * share), 0.0, 0.0),
                                        lambda share: math.sin(math.pi * share)))
        self.assertEqual((rises.lasts, spreads.lasts), (3.0, 2.0))
        self.assertEqual((max(rises.out), max(spreads.up)), (0.0, 0.0))
        self.assertGreater(max(rises.up), 1.5)
        self.assertGreater(max(spreads.out), 1.5)
        self.assertGreater(rises.at(0.05)[3], 0.9)
        self.assertLess(spreads.at(0.05)[3], 0.2)
        for own in (rises, spreads):
            self.assertEqual(own.at(1.0)[3], 0.0)
            self.assertLess(own.at(0.0)[2], own.at(1.0)[2])
        self.assertIsNone(billows.course(effect(lambda *_any: (0.0,) * 3, lambda _share: 0.0)))

    def test_no_cloud_changes_its_speed_from_one_picture_to_the_next(self):
        """User: "everything on dust looks jerky": measured in steps, drawn in straight lines."""
        def frame(time):
            far = 0.5 * int(4.0 * time)             # particles are born: it jumps
            return [SimpleNamespace(position=(far, far, 0.0), scale=(1.0 + far,) * 3,
                                    color=(1.0, 1.0, 1.0, max(0.0, 1.0 - 0.5 * time)))]
        own = billows.course(SimpleNamespace(duration=2.0, center=(0.0, 0.0, 0.0), frame=frame))
        seen = [own.at(at / 320.0) for at in range(321)]        # 2 seconds, 160 a second
        for one in range(4):
            speeds = [b[one] - a[one] for a, b in zip(seen, seen[1:])]
            fastest = max(map(abs, speeds))
            self.assertLess(max(abs(b - a) for a, b in zip(speeds, speeds[1:])), 0.05 * fastest)
        ways = [b[0] - a[0] for a, b in zip(seen, seen[1:])]
        self.assertTrue(all(b <= a + 1e-9 for a, b in zip(ways, ways[1:])))     # only braked

    def test_it_sinks_into_a_low_bank_settles_and_goes_with_the_wind(self):
        one = self.raised(billows.ROLLS)[0]._replace(out=(0.0, 3.0))
        early, late, last = (billows.now(one, one.starts + share * one.lasts, (0.0, 1.0))
                             for share in (0.05, 0.6, 0.999))
        self.assertGreater(early[4], late[4])
        self.assertGreater(late[4], last[4])
        self.assertLess(last[0][1], late[0][1])
        still = billows.now(one, one.starts + 0.999 * one.lasts)
        self.assertAlmostEqual(last[0][2] - still[0][2], billows.DRIFTS * one.size, delta=0.1)
        self.assertAlmostEqual(last[0][0], still[0][0])

    def test_nothing_is_sucked_back(self):
        """User: "on explosion the dust pushing and sucks in like jerking"."""
        found = self.raised(billows.ROLLS)
        for wind in ((1.0, 0.0), (0.0, -1.0), (-0.6, 0.8)):
            for one in found:       # no cloud goes back to the wall, however the wind blows
                long, far = math.hypot(*one.out), -1.0
                for step in range(100):
                    place = billows.now(one, one.starts + step / 100 * one.lasts, wind)[0]
                    way = ((place[0] - one.place[0]) * one.out[0]
                           + (place[2] - one.place[2]) * one.out[1]) / long
                    self.assertGreaterEqual(way, far - 1e-6)
                    far = way
        near, *_rest, last = sorted(found, key=lambda one: math.hypot(*one.out) / one.size)
        self.assertLess(last.starts, near.starts)       # the front draws the others behind it
        ends = sorted(found, key=lambda one: one.starts + one.lasts)
        half = len(found) // 2

        def reach(those):
            return sum(math.hypot(*one.out) for one in those) / len(those)
        self.assertGreater(reach(ends[half:]), 0.8 * reach(ends[:half]))    # not the edge first

    def test_all_go_away_from_what_raised_them_and_no_two_are_alike(self):
        found = self.raised(billows.ROLLS)
        for one in found:
            x, z = one.place[0] - 1.0, one.place[2] - 2.0
            self.assertLessEqual(max(abs(x) / 3.0, abs(z) / 2.0), 1.0 + 1e-9)
            self.assertGreater(max(x / 3.0 * one.out[0], z / 2.0 * one.out[1]), 0.0)
        for what in ("size", "starts", "lasts", "turn", "number"):
            self.assertEqual(len({getattr(one, what) for one in found}), len(found))

    def test_a_collapse_raises_a_closed_mound(self):
        """Measured on the film of a demolition: no hole in the middle, a hump over it."""
        found = [(math.hypot((one.place[0] - 1.0) / 3.0, (one.place[2] - 2.0) / 2.0), one)
                 for one in billows.raised(billows.ROLLS, COURSES[billows.IMPACT], (1.0, 0.0, 2.0),
                                           (3.0, 2.0), 1.0, 8.0, 0.0, random.Random(1), mound=6.0)]
        inner = [one for far, one in found if far < 0.6]
        outer = [one for far, one in found if far > 0.8]
        self.assertGreaterEqual(len(inner), 4)
        self.assertGreater(max(one.mounts for one in inner), max(one.mounts for one in outer))
        self.assertLess(min(one.starts for one in outer), min(one.starts for one in inner))
        for _far, one in found:
            self.assertTrue(0.0 <= one.mounts <= billows.PEAK * 6.0)

    def test_a_light_hit_raises_less(self):
        light, hard = (self.raised(billows.LANDS, hard=hard) for hard in (0.1, 1.0))
        for what in ("size", "thick", "lasts"):
            self.assertGreater(sum(getattr(one, what) for one in hard) / len(hard),
                               1.3 * sum(getattr(one, what) for one in light) / len(light))
        self.assertEqual(len(self.raised(billows.BREAKS, (0.0, 0.0))), billows.BREAKS.few)
        self.assertEqual(len(self.raised(billows.LANDS, (90.0, 9.0))), billows.LANDS.most)


class RollTests(unittest.TestCase):
    def test_the_foot_is_that_of_the_walls_without_the_ground_and_a_tree(self):
        boxes = [Box((-20, 0, -20), (20, 0.1, 20)), Box((-6, -4, -5), (6, 9, 5)),
                 Box((-9, -4, -9), (9, 0.1, 9)), Box((15, 0, 15), (16, 5, 16))]
        self.assertEqual(floor_dust.foot(boxes, 30.0, 0.0), ((0.0, 0.0, 0.0), (6.0, 5.0)))
        self.assertIsNone(floor_dust.foot(boxes[:1], 30.0, 0.0))

    def test_dust_rolls_out_on_all_sides_of_the_hardest_hit_alone(self):
        boxes = [Box((-6, 0, -5), (6, 9, 5))]
        house = SimpleNamespace(split=SimpleNamespace(boxes=boxes),
                                flight=SimpleNamespace(pushes=None))
        dust = floor_dust.FloorDust(SimpleNamespace())
        dust._key, dust._courses = (house,), COURSES
        dust._strongest, body = (None, 0.4), floor_dust.Body((0,), boxes[0], None)
        hit = Landing(0.0, 0.4, (0.0, 1.0, 0.0), (6.0, 5.0))
        for light in (hit._replace(hard=0.1), hit._replace(place=(0.0, 7.0, 0.0))):
            dust._roll(body, house, light)
            self.assertEqual(dust.puffs, [])
        self.assertTrue(dust._pushes(1.0))
        dust._roll(body, house, hit)
        rolled = len(dust.puffs)
        self.assertGreaterEqual(rolled, billows.ROLLS.few + billows.HANGS.few)
        for axis, half in ((0, 6.0), (2, 5.0)):
            for side in (-1, 1):
                self.assertTrue(any(puff.place[axis] * side > 0.9 * half for puff in dust.puffs))
        dust._rolls(body, house, 0.6)
        shaken = len(dust.puffs)
        self.assertGreater(shaken, rolled)
        dust._rolls(body, house, 0.6)               # so soon after it: no more
        self.assertEqual(len(dust.puffs), shaken)

    def test_it_comes_from_under_the_piece_that_hits_not_from_round_the_house(self):
        """User: "the dust doesn't feel that it's a part of the building's destruction"."""
        boxes = [Box((-20, 0, -20), (20, 9, 20)), Box((10, 0, 10), (14, 6, 14))]
        house = SimpleNamespace(split=SimpleNamespace(boxes=boxes),
                                flight=SimpleNamespace(pushes=None))
        dust = floor_dust.FloorDust(SimpleNamespace())
        dust._key, dust._courses, dust._strongest = (house,), COURSES, (None, 0.4)
        self.assertTrue(dust._pushes(1.0))
        dust._roll(floor_dust.Body((1,), boxes[1], None), house,
                   Landing(0.0, 0.4, (12.0, 0.0, 12.0), (2.0, 2.0)))
        self.assertTrue(dust.puffs)
        for puff in dust.puffs:
            self.assertLessEqual(math.hypot(puff.place[0] - 12.0, puff.place[2] - 12.0), 3.0)


class PushTests(unittest.TestCase):
    def play(self, apart):
        """The kinds of clouds that twelve hard hits in three seconds raise."""
        dust, kinds = floor_dust.FloorDust(SimpleNamespace(show_dust=None)), []
        box = Box((-6, 0, -5), (6, 9, 5))
        hits = [Landing(0.1 + 0.25 * at, 0.5, (0.0, 0.0, 0.0), (3.0, 3.0)) for at in range(12)]
        flight = SimpleNamespace(landings=lambda _piece, before, now: [
            hit for hit in hits if before < hit.at <= now])
        if apart:
            flight.pushes = None
        house = SimpleNamespace(split=SimpleNamespace(boxes=[box]), flight=flight, flown=0.0,
                                offsets=[(0.0, 0.0, 0.0)], faded=[0.0],
                                is_hidden=lambda _pieces: False)
        dust._key, dust._courses = (house,), COURSES
        dust._stuff = SimpleNamespace(walls=lambda _pieces: (), names=lambda _pieces: ())
        dust._bodies, dust._strongest = [floor_dust.Body((0,), box, None)], (flight, 0.5)
        dust._raise = lambda kind, *_any, **_more: kinds.append(kind)
        for step in range(320):
            house.flown = dust.clock = step / 100
            dust._fall(house)
        return kinds, dust.smalls

    def test_a_collapse_pushes_once_and_the_other_hits_feed_it(self):
        """User: "dust sequences are exploding repeatedly on destructions and assembly"."""
        kinds, smalls = self.play(apart=True)
        for kind in (billows.LANDS, billows.ROLLS):
            self.assertEqual(kinds.count(kind), 1)
        self.assertEqual(kinds.count(billows.FEEDS), 11)
        self.assertLessEqual(len(smalls), 1)
        kinds, smalls = self.play(apart=False)
        self.assertEqual(set(kinds), {billows.JOINTS})      # a puff at each joint, no blast
        self.assertNotIn(billows.LANDS, kinds)
        self.assertLessEqual(len(smalls), 1)

    def test_no_kind_runs_away_as_a_ring(self):
        for kind in (billows.BREAKS, billows.LANDS, billows.BURSTS, billows.FEEDS,
                     billows.JOINTS, billows.HANGS, billows.ROLLS):
            self.assertLessEqual(kind.far, 1.1)     # about its own width at the most


class TrailTests(unittest.TestCase):
    BOX = Box((0, 10, 0), (4, 14, 4))

    def fall(self, speed, faded=0.0, seconds=2.0):
        body, trails, found = floor_dust.Body((0,), self.BOX, None), dust_trails.Trails(), []
        for step in range(round(seconds * 100)):
            house = SimpleNamespace(offsets=[(0.0, -speed * step / 100, 0.0)], faded=[faded])
            for _body, one in trails.shed([body], house, 30.0, step / 100, 0.01,
                                          COURSES[billows.IMPACT], random.Random(step)):
                found.append((self.BOX.at(house.offsets[0]), one))
        return found

    def test_a_falling_piece_draws_dust_behind_it_less_and_less(self):
        found = self.fall(12.0)
        self.assertGreater(len(found), 5)
        for box, one in found:
            self.assertGreater(one.place[1], box.middle[1] - 1.1)
            self.assertLess(one.place[1], box.high[1] + 2.0)
            self.assertLess(max(abs(one.place[axis] - 2.0) for axis in (0, 2)), 2.1)
        self.assertGreater(found[0][1].thick, 2.0 * found[-1][1].thick)

    def test_what_hardly_moves_or_is_not_seen_draws_none(self):
        self.assertEqual(self.fall(0.5), [])
        self.assertEqual(self.fall(12.0, faded=1.0), [])


class DustTests(unittest.TestCase):
    def setUp(self):
        self.house = Explosion(Split([0], [[0, 1, 2]], BOXES, []), "Layers")
        self.dust = floor_dust.FloorDust(SimpleNamespace(
            model=SimpleNamespace(triangles=[(None,) * 3] * 3),
            _color=lambda *_any: None))
        self.dust._courses = COURSES
        self.now, self.raised = 1.0, {}         # the second: all clouds, in turn

    def play(self, seconds):
        landed = []
        for _step in range(round(seconds * 50)):
            self.house.step(self.now)
            landed += self.dust.step(self.house, 0.02)
            self.raised.update(dict.fromkeys(self.dust.puffs))
            self.now += 0.02
        return landed

    def test_each_floor_raises_dust_once_when_it_leaves_and_when_it_lands(self):
        self.play(0.1)
        self.house.open_to(1.0)
        self.assertEqual(self.play(2.0), [])
        over = max(billows.UNEVEN) * billows.BREAKS.size * box_around(BOXES).diagonal
        for floor, height in (((2,), 6.0), ((1,), 3.0)):
            clouds = [puff for puff in self.raised if puff.pieces == floor]
            self.assertGreaterEqual(len(clouds), 2)
            for puff in clouds:
                self.assertTrue(height < puff.place[1] < height + over)
        self.raised.clear()
        self.dust.puffs = []
        self.house.open_to(0.0)
        self.assertEqual([body.pieces for body in self.play(3.0)], [(1,), (2,)])
        self.assertEqual({puff.pieces for puff in self.raised}, {(1,), (2,)})

    def test_dust_and_rubble_do_not_come_back_once_the_building_is_home(self):
        """User: "the light switches when it rebuilds itself": it was the dust that lay there."""
        self.dust.viewer.show_dust = SimpleNamespace(get=lambda: True)
        self.dust._debris = [StaysTests.KIND]
        self.play(0.1)
        flight = disassembly.Disassembly(BOXES, box_around(BOXES), [[0], [1], [2]],
                                          frozenset(), "Blown up")
        self.house.assemble(flight)
        most, old, came = 0.0, [], []
        for _step in range(round(50 * (flight.seconds + 6.0))):
            before = set(self.raised)
            self.play(0.02)
            if self.dust._home:
                came += set(self.raised) - before
            lies = self.dust.lies_now()
            shown = lies.dust[-1] if lies else 0.0
            if self.house.flight is None:
                self.assertEqual(shown, 0.0)
                self.assertFalse([chip for chip in self.dust.chips if chip in old])
            else:
                most, old = max(most, shown), self.dust.chips
        self.assertGreater(most, 0.1)
        # Nothing has fallen down there: no cloud over the roofs, a little along the foot.
        self.assertTrue(came)
        self.assertFalse([puff for puff in came if puff.wave])
        self.assertLess(len(came), 25)

    def test_a_house_that_falls_shut_raises_dust_on_the_ground_too(self):
        """User: "dust only have middle and the top and not the ground"."""
        self.play(0.1)
        self.house.open_to(1.0)
        self.play(3.0)
        self.raised.clear()
        self.house.open_to(0.0)
        self.play(3.0)
        low = [puff for puff in self.raised if puff.place[1] < 1.3 * puff.size]
        self.assertGreaterEqual(len(low), 5)
        high = [puff for puff in self.raised if puff.pieces == (2,) and not puff.wave]
        self.assertTrue(high)
        for puff in high:                           # and what comes high above it sinks
            self.assertGreater(puff.sinks, 0.0)

    def test_what_comes_up_out_of_the_ground_raises_no_wave_before_there_is_a_house(self):
        """User: "why dust comes up first before even something happening"."""
        thick = []
        for came in (-3.0, 3.0):
            hit = Landing(0.5, 0.5, (0.0, 0.0, 0.0), (3.0, 3.0))
            flight = SimpleNamespace(landings=lambda _piece, before, now, hit=hit: [
                hit] if before < 0.5 <= now else [])
            house = SimpleNamespace(
                split=SimpleNamespace(boxes=[Box((-6, 0, -5), (6, 9, 5)),
                                             Box((-6, 9, -5), (6, 18, 5))]),
                flight=flight, flown=1.0, offsets=[(0.0, 0.0, 0.0), (0.0, 30.0, 0.0)],
                faded=[0.0, 0.0], is_hidden=lambda _pieces: False)
            dust = floor_dust.FloorDust(SimpleNamespace(show_dust=None))
            dust._key, dust._courses = (house,), COURSES
            dust._stuff = SimpleNamespace(walls=lambda _pieces: (), names=lambda _pieces: ())
            dust._bodies = [floor_dust.Body((0,), house.split.boxes[0], None)]
            dust._strongest, dust._came = (flight, 0.5), {0: came}
            dust._fall(house)
            self.assertFalse(any(puff.wave for puff in dust.puffs))
            self.assertTrue(all(puff.place[1] < 9.0 for puff in dust.puffs))    # what stands
            thick.append(sum(puff.thick for puff in dust.puffs))
        self.assertLess(thick[0], 0.8 * thick[1])   # rising gently it dusts less than landing

    def test_dust_on_a_piece_that_bounces_does_not_jump_up_with_it(self):
        dust, seen = floor_dust.FloorDust(SimpleNamespace()), []
        puff = SimpleNamespace(carried=5.0, pieces=(0,), number=7)
        for step in range(200):
            dust.clock = step / 100
            high = max(0.0, 5.0 - 5.0 * step / 40) if step < 60 else abs(math.sin(step / 9))
            house = SimpleNamespace(offsets=[(0.0, high, 0.0)], flight=None,
                                    split=SimpleNamespace(boxes=BOXES))
            seen.append(dust._lowered(puff, (0.0, 9.0, 0.0), house)[1])
        steps = [b - a for a, b in zip(seen, seen[1:])]
        self.assertLessEqual(max(steps), 1e-9)
        self.assertLess(seen[-1], 5.0)

    def test_a_floor_that_bursts_in_the_air_pops_once(self):
        column = Box((4, 3.5, 10), (5, 5.5, 13))
        self.house = Explosion(Split([0], [[0, 1, 2, 3]], [*BOXES, column], []), "Layers")
        self.dust.viewer.model = SimpleNamespace(triangles=[(None,) * 3] * 4)
        self.assertTrue(self.house.way.fronts.clouds)
        self.play(0.1)
        popped = []
        self.house.open_to(1.0)
        for _step in range(200):
            self.play(0.02)
            popped += self.dust.popped
        self.assertEqual([len(body.pieces) for body in popped], [2])
        self.house.open_to(0.0)
        for _step in range(200):
            self.play(0.02)
            self.assertFalse(self.dust.popped)

    def test_a_piece_that_flies_in_raises_dust_where_it_lands(self):
        self.play(0.1)
        self.house.assemble(assembly.Assembly(BOXES, box_around(BOXES), [[0], [1], [2]],
                                              frozenset()))
        landed = self.play(5.0)
        self.assertEqual(sorted(body.pieces for body in landed), [(0,), (1,), (2,)])
        self.assertGreater(min(body.hard for body in landed), 0.5)      # each is a whole floor
        self.assertFalse(self.house.flies)

    def test_what_falls_away_leaves_no_dust_in_the_air(self):
        self.play(0.1)
        flight = disassembly.Disassembly(BOXES, box_around(BOXES), [[0], [1], [2]], frozenset(),
                                         "Collapsing into a heap")
        self.house.assemble(flight)
        self.play(0.6)
        self.assertEqual(self.dust.puffs, [])       # all fall, none has hit
        self.assertEqual(len(self.play(2.0)), 3)
        for puff in (own for own in self.dust.puffs if not own.wave):   # on the ground, at 0
            self.assertLess(puff.place[1], puff.size)

    def test_the_heavier_a_piece_is_the_more_dust_it_raises_and_the_longer(self):
        boxes = [*BOXES, Box((4, 9, 4), (6, 11, 6))]
        self.house = Explosion(Split([0], [[0, 1, 2, 3]], boxes, []), "Layers")
        self.dust.viewer.model = SimpleNamespace(triangles=[(None,) * 3] * 4)
        self.play(0.1)
        self.house.assemble(assembly.Assembly(boxes, box_around(boxes), [[0], [1], [2], [3]],
                                              frozenset()))
        while self.house.flies:
            self.play(0.02)
        floor, chimney = ([puff for puff in self.raised if puff.pieces == own]
                          for own in ((2,), (3,)))
        for what, times in (("thick", 1.2), ("size", 1.1), ("lasts", 1.1)):
            self.assertGreater(sum(getattr(puff, what) for puff in floor) / len(floor),
                               times * sum(getattr(puff, what) for puff in chimney) / len(chimney))

    def test_in_slow_motion_the_dust_hangs_in_the_air_too(self):
        flown = {}
        for name in ("Blown up", "Blown up in slow motion"):
            self.setUp()
            self.play(0.1)
            flight = disassembly.Disassembly(BOXES, box_around(BOXES), [[0], [1], [2]],
                                             frozenset(), name)
            self.house.assemble(flight)
            before = self.dust.clock
            self.play(2.5)
            self.assertGreaterEqual(len(self.raised), 3)            # that of the blast itself
            flown[name] = self.dust.clock - before
        self.assertAlmostEqual(flown["Blown up"], 2.5, delta=0.3)     # it brakes for a blink
        self.assertLess(flown["Blown up in slow motion"], 1.5)

    def test_in_a_large_building_it_is_slower_but_only_in_a_flight(self):
        flown = {}
        for size in (6.0, 24.0):
            for flies in (True, False):
                self.setUp()
                boxes = [Box(*(tuple(size / box_around(BOXES).diagonal * at for at in end)
                               for end in (box.low, box.high))) for box in BOXES]
                self.house = Explosion(Split([0], [[0, 1, 2]], boxes, []), "Layers")
                self.play(0.1)
                if flies:
                    with unittest.mock.patch.object(effect_pace, "LONGEST", 1.5):
                        self.house.assemble(disassembly.Disassembly(
                            boxes, box_around(boxes), [[0], [1], [2]], frozenset(),
                            "Collapsing into a heap"))
                before = self.dust.clock
                self.play(1.0)
                flown[size, flies] = self.dust.clock - before
        self.assertAlmostEqual(flown[6.0, True], 1.5 * flown[24.0, True], 3)
        self.assertAlmostEqual(flown[6.0, False], flown[24.0, False])

    def test_the_ground_that_comes_up_raises_only_a_little_dust(self):
        thick = {}
        for ground in (frozenset(), frozenset({0})):
            self.setUp()
            self.play(0.1)
            self.house.assemble(assembly.Assembly(BOXES, box_around(BOXES), [[0], [1], [2]],
                                                  ground))
            while not self.dust.puffs:
                self.play(0.02)
            thick[len(ground)] = self.dust.puffs[0].thick
        self.assertLess(thick[1], 0.4 * thick[0])

    def test_another_direction_makes_no_dust_by_itself(self):
        self.house.open_to(1.0, at_once=True)
        self.play(0.1)
        self.house.turn_to("Upward")
        self.assertEqual(self.play(0.02), [])
        self.assertEqual(self.dust.puffs, [])

    def test_there_are_never_too_many_clouds(self):
        self.play(0.1)
        for _time in range(40):
            self.dust._raise(billows.ROLLS, (0,), (0.0,) * 3, (5.0, 5.0), 1.0)
        self.assertLess(len(self.dust.puffs),
                        floor_dust.WAVES + 1)


class StaysTests(unittest.TestCase):
    """User: "don't forget what needs to be added on destructions, debris, all things"."""
    WALL = ((-1.0, 3.0, 2.0), (1.0, 3.0, 2.0), (0.0, 3.5, 2.0))
    KIND = debris.Kind(None, (0.0,) * 3, 2.0, None)

    def bits(self, stays):
        return debris.thrown([(self.WALL, (0.0, 1.0))], [0], 60, 3.0, (0.0,) * 3, 10.0, 0.0,
                             random.Random(4), debris.FEELS["117"], stays)

    def test_the_rubble_of_a_collapse_stays_and_then_goes_home(self):
        self.assertEqual(debris.left(self.bits(False), 30.0), [])
        found = self.bits(True)
        self.assertEqual(debris.left(found, 30.0), found)
        for chip in found:
            lies, still, back = (debris.stands(chip, self.KIND, 30.0 + at, 10.0, gone)
                                 for at, gone in ((0.0, 0.0), (5.0, 0.0), (0.0, 1.0)))
            self.assertEqual(lies, still)
            self.assertLess(lies[13], 0.5)
            self.assertAlmostEqual(math.hypot(*lies[:3]), chip.size / 2.0)
            self.assertAlmostEqual(math.hypot(*back[:3]), 0.0)
            self.assertLess(math.dist(back[12:15], chip.place), 1e-6)

    def test_some_stones_come_loose_later_and_are_not_seen_before(self):
        late = [chip for chip in self.bits(True) if chip.starts > 0.0]
        self.assertTrue(1 <= len(late) <= 20)
        for chip in late:
            hidden = debris.stands(chip, self.KIND, 0.5 * chip.starts, 10.0)
            self.assertAlmostEqual(math.hypot(*hidden[:3]), 0.0)

    def test_when_something_else_begins_it_vanishes_softly(self):
        found = debris.released(self.bits(True), 30.0)
        self.assertEqual(len(debris.left(found, 30.1)), len(found))
        self.assertEqual(debris.left(found, 31.0), [])


class ComingTests(StaysTests):
    """While a building is put together the bits come from the ground (debris.coming)."""

    def test_the_rubble_of_a_collapse_stays_and_then_goes_home(self):
        chips = [chip._replace(starts=2.0) for chip in debris.coming(self.bits(False))]
        self.assertEqual(debris.left(chips, 1.9), chips)
        self.assertEqual(debris.left(chips, 2.1), [])
        for chip in chips:
            low, near = (debris.stands(chip, self.KIND, 2.0 - at, 10.0)
                         for at in (chip.falls, 1e-6))
            self.assertLess(low[13], 0.5)
            self.assertLess(math.dist(near[12:15], chip.place), 0.01)
            self.assertLess(math.hypot(*near[:3]), 0.01 * chip.size)


class RoofTests(unittest.TestCase):
    """Roof tiles and splinters of Anno 117 (rubble_117)."""
    KINDS = [debris.Kind(None, (0.0,) * 3, 1.0, None, stuff)
             for stuff in (None, rubble_117.TILE, rubble_117.SPLINTER)]

    def test_only_a_tiled_roof_loses_tiles_and_only_wood_splinters(self):
        for names, wanted in (({"terracotta_shingles_tier01_diff.psd"}, {0, 1}),
                              ({"thatch_roof_layers_01_light_diff.psd"}, {0, 2}),
                              ({"plaster_01_diff.psd"}, {0}), ((), {0})):
            self.assertEqual(set(debris.fitting(self.KINDS, names)), wanted)

    def test_tiles_slide_off_one_by_one(self):
        wall = ((-1.0, 3.0, 2.0), (1.0, 3.0, 2.0), (0.0, 3.5, 2.0)), (0.0, 1.0)
        chance = random.Random(5)
        for kind in (0, 1):
            chips = debris.one_by_one(debris.thrown(
                [wall], [kind], 12, 3.0, (0.0,) * 3, 10.0, 2.0, chance, debris.FEELS["117"]),
                self.KINDS, chance)
            self.assertEqual(len({chip.starts for chip in chips}), 12 if kind else 1)


class CloudTests(unittest.TestCase):
    def test_a_cloud_has_no_dense_spot_where_its_dust_comes_from(self):
        """Two particles: one always large at the side, one that starts tiny in the middle."""
        ticks = 11
        effect = particle_rdp.Rdp(
            ticks, 100.0, True, False, 2.0, (0.0,) * 3, (1.0,) * 3, "", [], [0, 0],
            [ticks - 1] * 2, bytes(2), [(3.0, 1.0, 0.0)] * ticks + [(0.0, 0.0, 0.0)] * ticks,
            [(0.0,) * 3] * 2 * ticks,
            [(2.0,) * 3] * ticks + [(0.2 * at,) * 3 for at in range(ticks)],
            [(1.0, 1.0, 1.0, 0.5)] * 2 * ticks, _born=[2], _first_tick=[0, ticks])
        cloud = dust_cloud.of(effect)
        seen = [color[3] for color in cloud.effect.colors]
        self.assertEqual(seen[:ticks], [0.5] * ticks)
        self.assertEqual(seen[ticks:ticks + 5], [0.0] * 5)      # smaller than YOUNG
        self.assertEqual(seen[-1], 0.5)
        self.assertEqual(effect.colors[ticks][3], 0.5)          # the game's stays as it is
        self.assertTrue(0.0 < cloud.middle[0] < 3.0 and cloud.half > 1.0)
        self.assertLessEqual(cloud.denser * max(seen), dust_cloud.MOST)
        self.assertIsNone(dust_cloud.of(dataclasses.replace(effect, scales=[(0.0,) * 3] * 22)))


class ColourTests(unittest.TestCase):
    def test_no_dust_is_green(self):
        for rgb in ((200, 190, 90), (60, 120, 50), (90, 100, 130), (150, 80, 60), (255,) * 3):
            red, green, blue = dust_colour.of_dust(rgb)
            self.assertTrue(red >= green >= blue)
            self.assertLessEqual(green, 0.5 * (red + blue) + 1e-9)
            self.assertAlmostEqual(dust_colour.brightness((red, green, blue)), 1.0)

    def test_the_dust_of_light_stone_is_paler_than_that_of_bricks(self):
        old, new = (dust_colour.paler(dust_colour.EARTH, game) for game in ("1800", "117"))
        earth = dust_colour.EARTH           # that of bricks is paler than earth, it is mortar
        self.assertLess(max(old) - min(old), 0.9 * (max(earth) - min(earth)))
        self.assertLess(max(new) - min(new), 0.8 * (max(old) - min(old)))

    def test_bricks_give_redder_dust_than_stone(self):
        brick, stone = (dust_colour.of_dust(rgb) for rgb in ((150, 80, 60), (190, 180, 165)))
        self.assertGreater(brick[0] / brick[2], stone[0] / stone[2])

    def test_a_picture_that_is_sandy_itself_is_not_coloured_twice(self):
        coloured = dust_colour.tint((1.278, 1.233, 0.645), dust_colour.EARTH)
        self.assertGreater(coloured[0], 2.0 * coloured[2])
        plain = dust_colour.tint((0.6, 0.6, 0.6), dust_colour.EARTH)
        for value in plain:
            self.assertAlmostEqual(value, dust_colour.LIGHT, delta=0.01)

    def test_grey_smoke_looks_like_the_dust_whose_colour_comes_from_a_ramp(self):
        def emitter(textures, maps):
            effect = SimpleNamespace(colors=[(1.0, 1.0, 1.0, 1.0)])
            return SimpleNamespace(textures=textures, maps=maps, effect=effect)
        images = {"grey": Image.new("RGBA", (4, 4), (200, 200, 200, 90)),
                  "ramp": Image.new("RGBA", (4, 4), (140, 120, 90, 255))}
        dust = dust_colour.picture(emitter({0: "grey"}, {0: {"albedo": "ramp"}}), images)
        smoke = dust_colour.picture(emitter({0: "grey"}, {}), images)
        self.assertGreater(dust[0], 2.0 * dust[2])
        self.assertAlmostEqual(smoke[0], smoke[2])
        tint = dust_colour.like((1.2, 1.1, 1.0), dust, smoke)
        for own, seen, wanted in zip(tint, smoke, (1.2 * dust[0], 1.1 * dust[1], dust[2])):
            self.assertAlmostEqual(own * seen, wanted)
        self.assertIsNone(dust_colour.picture(emitter({}, {}), images))

    def test_one_building_has_one_dust(self):
        stuff = dust_colour.Stuff(None, None)
        stuff._of = {(0,): (1.0, 1.0, 1.0), (1,): (2.0, 1.0, 0.0)}
        self.assertEqual(stuff.of((0,)), dust_colour.EARTH)     # nobody knows yet
        stuff._whole = (1.5, 1.0, 0.5)
        self.assertAlmostEqual(stuff.of((1,))[0] - stuff.of((0,))[0], dust_colour.OWN)
        self.assertEqual(stuff.of((7,)), stuff._whole)

    def test_the_mean_leaves_out_what_is_not_there(self):
        triangles = [(None, None, material) for material in (0, 1, 2)]
        colours = [(10, 20, 30), None, (30, 40, 50)]
        self.assertEqual(dust_colour.mean(lambda material, _at: colours[material], triangles),
                         (20.0, 30.0, 40.0))
        self.assertIsNone(dust_colour.mean(lambda *_any: None, triangles))


class DebrisTests(unittest.TestCase):
    # A wall that faces to +x, once wound either way, a floor, and a wall high above.
    WALL = ((4, 3, -4), (4, 6, -4), (4, 3, 4)), None, 7
    BACK = tuple(reversed(WALL[0])), None, 7
    FLAT = ((-4, 3, -4), (4, 3, -4), (4, 3, 4)), None, 7
    HIGH = tuple((x, y + 2.5, z) for x, y, z in WALL[0]), None, 7
    BOX = Box((-4, 3, -4), (4, 6, 4))

    def test_each_game_has_its_own_folder(self):
        names = [folder + name for folder in debris.FOLDERS.values()
                 for name in ("debris01.cfg", "splash01.cfg", "rdm/debris_01.rdm")]
        for game, folder in debris.FOLDERS.items():
            self.assertEqual(debris.paths(names, game), [folder + "debris01.cfg"])
        self.assertEqual(debris.paths(names, "2070"), [])

    def test_only_walls_at_the_seam_and_they_face_outward(self):
        found = debris.seam([self.WALL, self.BACK, self.FLAT, self.HIGH], self.BOX)
        self.assertEqual([way for _corners, way in found], [(1.0, 0.0)] * 2)

    def test_it_starts_at_the_seam_flies_out_and_lies_on_the_ground(self):
        walls = debris.seam([self.WALL], self.BOX)
        own = debris.Kind(None, (1.0, 2.0, 3.0), 2.0, None)
        found = debris.thrown(walls, range(5), 20, 3.0, (0.0, 1.0, 0.0), 10.0, 5.0,
                              random.Random(3), debris.FEELS["1800"])
        self.assertEqual(len(found), 20)
        for chip in found:
            def middle(clock, chip=chip):
                m = debris.stands(chip, own, clock, 10.0)
                return [m[a] * 1.0 + m[4 + a] * 2.0 + m[8 + a] * 3.0 + m[12 + a]
                        for a in range(3)]
            start, lands = middle(5.0), middle(5.0 + chip.falls)
            self.assertAlmostEqual(start[0], 4.0)
            self.assertAlmostEqual(start[1], 4.0)
            self.assertAlmostEqual(lands[1], 0.2 * chip.size)
            self.assertGreater(lands[0], 4.0)
        self.assertEqual(debris.left(found, 5.1), found)
        self.assertEqual(debris.left(found, 50.0), [])

    def test_each_games_bits_fly_their_own_way(self):
        """Those of Anno 1800 fly higher, tumble faster and jump; those of 117 hardly do."""
        walls, own = debris.seam([self.WALL], self.BOX), debris.Kind(None, (0.0,) * 3, 2.0, None)
        most, turns, jumps = {}, {}, {}
        for game, feel in debris.FEELS.items():
            chips = debris.thrown(walls, [0], 60, 3.0, (0.0,) * 3, 10.0, 0.0, random.Random(7), feel)
            most[game] = sum(max(debris.stands(chip, own, 0.02 * at, 10.0)[13]
                                 for at in range(40)) for chip in chips)
            turns[game] = sum(chip.spin for chip in chips)
            jumps[game] = sum(debris.stands(chip, own, chip.falls + 0.05, 10.0)[13]
                              - 0.2 * chip.size for chip in chips)
        for found in (most, turns, jumps):
            self.assertGreater(found["1800"], found["117"])
        self.assertGreater(jumps["1800"], 3.0 * jumps["117"])

    def test_without_walls_or_debris_nothing_flies(self):
        for walls, kinds in (((), [0, 1]), ([1], [])):
            self.assertEqual(debris.thrown(walls, kinds, 9, 0.0, (0, 0, 0), 1.0, 0.0,
                                           random.Random(1), debris.FEELS["117"]), [])


class RubbleTests(unittest.TestCase):
    """Anno 1800's stones, planks and girders (rubble_1800)."""

    @staticmethod
    def bar(x, long, thick, material=0):
        """Two triangles side by side, so *long* and *thick*, from *x* on."""
        a, b, c, e = (x, 0, 0), (x + long, 0, 0), (x + long, thick, 0), (x, thick, 0)
        return [((a, b, c), None, material), ((a, c, e), None, material)]

    def test_a_stack_falls_into_its_planks_and_the_thick_ones_stay_out(self):
        planks = [self.bar(3 * n, 2.0, 0.1) for n in range(7)]
        stack = [one for own in (*planks, self.bar(50, 2.0, 0.5, 1)) for one in own]
        model = types.SimpleNamespace(triangles=stack, embedded_textures={0: "wood", 1: "end"})
        found = rubble_1800.pieces(rubble_1800.PLANK, model)
        self.assertEqual(len(found), rubble_1800.MOST[rubble_1800.PLANK])
        for own in found:
            self.assertIn(own.triangles, planks)
            self.assertEqual(own.embedded_textures, {0: "wood"})

    def test_a_grid_of_beams_of_anno_117_flies_as_single_beams(self):
        left, right = self.bar(0, 1.0, 1.0), self.bar(4, 1.0, 1.0)
        found = rubble_117.beams(SimpleNamespace(triangles=[*left, *right]))
        self.assertEqual([own.triangles for own in found], [left, right])

    def test_what_is_joined_later_is_one_thing(self):
        left, right = self.bar(0, 1.0, 1.0), self.bar(2, 1.0, 1.0)
        bridge = (((1, 0, 0), (2, 0, 0), (2, 1, 0)), None, 0)
        self.assertEqual([len(own) for own in single_things.joined([*left, *right, bridge])], [5])
        self.assertEqual(len(single_things.joined([*left, *right])), 2)


class WeightTests(unittest.TestCase):
    def test_it_falls_faster_and_faster_hits_and_jumps_once(self):
        ways = [floors_rise.falls(step / 100) for step in range(101)]
        hit = next(at for at, way in enumerate(ways) if way < 1e-3)
        steps = [a - b for a, b in zip(ways[:hit], ways[1:hit])]
        self.assertEqual(steps, sorted(steps))
        self.assertEqual((ways[0], round(ways[-1], 9)), (1.0, 0.0))
        self.assertLess(max(ways[hit:]), 0.03)

    def test_the_lowest_floor_lands_first(self):
        fall = floors_rise.Fall(4, True)
        fall.step(0.7)
        ways = [fall.floor(wait) for wait in (1.0, 0.5, 0.0)]
        self.assertEqual(ways, sorted(ways))
        self.assertEqual(fall.part(), 1.0)
        self.assertFalse(fall.step(9.0))
        self.assertAlmostEqual(max(fall.floor(0.0), fall.part(), fall.shown), 0.0)

    def bump(self, *hits):
        """The furthest the picture goes and how many frames it moves after all of *hits*,
        (a Thud's method, how hard), in the same moment."""
        viewer = SimpleNamespace(pan=[3.0, 5.0], canvas=SimpleNamespace(
            winfo_height=lambda: 1000))
        bump, far, frames = _thud(viewer), 0.0, 0
        for how, hard in hits:
            how(bump, hard)
        while bump.step(0.016):
            far, frames = max(far, abs(viewer.pan[1] - 5.0)), frames + 1
            self.assertLess(frames, 100)
        self.assertAlmostEqual(viewer.pan[1], 5.0)
        return far, frames

    def test_a_bump_leaves_the_picture_where_it_was(self):
        self.assertTrue(1.0 < self.bump((Thud.hit, 1.0))[0] < 10.0)

    def test_the_picture_never_jumps(self):
        viewer = SimpleNamespace(pan=[0.0, 0.0], canvas=SimpleNamespace(winfo_height=lambda: 2000))
        bump, was, steps, far = _thud(viewer), 0.0, [], 0.0
        bump.hit(1.0)
        for picture in range(200):
            if picture == 30:
                bump.slam(1.9)      # in the middle of the first
            bump.step(1.0 / 160.0)
            steps.append(abs(viewer.pan[1] - was))
            was, far = viewer.pan[1], max(far, abs(viewer.pan[1]))
        self.assertGreater(far, 10.0)
        self.assertLess(max(steps), 0.25 * far)
        self.assertLess(steps[0], 0.25 * far)

    def test_what_is_slammed_down_is_felt_more_and_longer(self):
        closes, slams = self.bump((Thud.hit, 1.0)), self.bump((Thud.slam, 1.9))
        self.assertGreater(slams[0], 1.7 * closes[0])
        self.assertGreater(slams[1], closes[1])
        self.assertGreaterEqual(self.bump((Thud.slam, 1.9), (Thud.hit, 0.1)), slams)
        many = self.bump(*[(Thud.slam, 1.0)] * 9)
        self.assertLess(many[0], 3.0 * closes[0])       # a hundred pieces at once are no more

    def test_while_the_ground_shakes_the_picture_does_and_then_it_is_where_it_was(self):
        viewer = SimpleNamespace(pan=[3.0, 5.0], canvas=SimpleNamespace(
            winfo_height=lambda: 1000))
        bump, seen = _thud(viewer), []
        bump.rumble(1.0)
        for _frame in range(120):
            self.assertTrue(bump.step(0.016))
            seen.append(viewer.pan[1] - 5.0)
        self.assertTrue(1.0 < max(seen) < 6.0)
        self.assertTrue(-6.0 < min(seen) < -1.0)
        bump.rumble(0.0)
        self.assertFalse(bump.step(0.016))
        self.assertAlmostEqual(viewer.pan[1], 5.0)


class ThudOfEachGameTests(unittest.TestCase):
    """Anno 117 shakes as its own CameraShakeConfig says, Anno 1800 has none and only sinks."""

    ASSETS = """<Asset><Values><Projectile><CameraShakeImpact>7</CameraShakeImpact></Projectile>
<Object/></Values></Asset><Asset><Values><Standard><GUID>7</GUID></Standard><CameraShakeConfig>
<Duration>1000</Duration><TranslationConfig><OscillationSpeed>0.0055</OscillationSpeed>
</TranslationConfig></CameraShakeConfig></Values></Asset>
<ActionStartCameraShake>
<CameraShakeConfig>8</CameraShakeConfig></ActionStartCameraShake>
<Asset><Values><Standard><GUID>8</GUID></Standard><CameraShakeConfig><TranslationConfig>
<MaxIntensity>0.2</MaxIntensity></TranslationConfig></CameraShakeConfig></Values></Asset>"""
    DEFAULTS = """<CameraShakeConfig><EasingConfig/></CameraShakeConfig><CameraShakeConfig>
<Duration>2000</Duration><TranslationConfig><OscillationSpeed>0.01</OscillationSpeed>
</TranslationConfig></CameraShakeConfig>"""

    def swings(self, game):
        """Where the picture is in each of 320 pictures after a blow."""
        viewer = SimpleNamespace(pan=[0.0, 0.0], canvas=SimpleNamespace(winfo_height=lambda: 2000))
        thud, seen = _thud(viewer, game), []
        thud.slam(1.0)
        for _picture in range(320):
            thud.step(1.0 / 160.0)
            seen.append(viewer.pan[1])
        self.assertAlmostEqual(seen[-1], 0.0)
        return seen

    def test_the_shakes_are_those_that_the_games_assets_use(self):
        found = camera_shakes_117.shakes_in(self.ASSETS, self.DEFAULTS)
        self.assertEqual(found["hit"], (1.0, 5.5))
        self.assertEqual(found["tremor"], (2.0, 10.0))      # what it leaves out: the defaults
        self.assertEqual(camera_shakes_117.shakes_in("", self.DEFAULTS), {})

    def test_anno_117_swings_and_anno_1800_sinks_once(self):
        found = camera_shakes_117.shakes_in(self.ASSETS, self.DEFAULTS)
        with unittest.mock.patch.dict(camera_shakes_117.SHAKES, found, clear=True):
            new, old = self.swings("117"), self.swings("1800")
        self.assertLess(min(new), -0.2 * max(new))
        self.assertGreater(min(old), -0.1 * max(old))
        self.assertGreater(max(old), 3.0)

    def test_without_the_games_own_shakes_its_picture_stands_still(self):
        with unittest.mock.patch.dict(camera_shakes_117.SHAKES, {}, clear=True):
            self.assertEqual(set(self.swings("117")), {0.0})
        self.assertEqual(set(self.swings(None)), {0.0})


class TakenApartThudTests(unittest.TestCase):
    """While a building is taken apart its ground moves too: the picture shakes little."""

    def most(self, *hits, moves):
        viewer = SimpleNamespace(pan=[0.0, 0.0], canvas=SimpleNamespace(winfo_height=lambda: 2000))
        bump, found = _thud(viewer), 0.0
        for hard in hits:
            bump.slam(hard, moves)
        while bump.step(0.004):
            found = max(found, abs(viewer.pan[1]))
        self.assertAlmostEqual(viewer.pan[1], 0.0)
        return found

    def test_it_shakes_a_third_as_much_and_does_not_add_up(self):
        one = self.most(1.0, moves=True)
        self.assertLess(one, 0.4 * self.most(1.0, moves=False))
        self.assertAlmostEqual(self.most(1.0, 0.8, 0.9, 1.0, moves=True), one)
        self.assertLess(self.most(5.0, 5.0, moves=True), 0.005 * 2000)


if __name__ == "__main__":
    unittest.main()
