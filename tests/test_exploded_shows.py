"""The hologram build-up and the assembly of the exploded view."""
import functools
import math
import os
import sys
import unittest
import unittest.mock
from dataclasses import replace
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import assembly_ways  # noqa: E402
import disassembly  # noqa: E402
import effect_pace  # noqa: E402
import exploded_shows  # noqa: E402
import falling  # noqa: E402
import film_shots  # noqa: E402
import hologram  # noqa: E402
import moved_air  # noqa: E402
import hologram_looks  # noqa: E402
import piece_weights  # noqa: E402
import slice_plane  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import STILL, Explosion  # noqa: E402
from model_parts import Split, Spot  # noqa: E402
from small_things import Things  # noqa: E402

BOXES = [Box((-9, 0, -9), (9, 0.2, 9)), Box((-2, 0, -2), (2, 5, 2)),
         Box((5, 0, 0), (7, 4, 2)), Box((-2, 5, -2), (2, 8, 2))]


def split():
    return Split([0], [[0], [1, 2, 3]], BOXES, [])


def turned(old, new, piece):
    """The radians that *piece* turned between two answers of a flight, about whatever line."""
    one, other = (tumbling.quaternion(*answer[2][piece]) if piece in answer[2]
                  else (0.0, 0.0, 0.0, 1.0) for answer in (old, new))
    return 2.0 * math.acos(min(1.0, abs(sum(a * b for a, b in zip(one, other)))))


def left_at(flight, piece, far=0.05):
    """The first time at which *piece* is so *far* from its place, of the model's size."""
    size = exploded_shows.box_around(BOXES).diagonal
    return next(at / 100 for at in range(int(100 * flight.seconds))
                if math.hypot(*flight.at(at / 100)[0][piece]) > far * size)


def setUpModule():
    """The seconds here are those of a house, for this model too (its size: test_slow_motion)."""
    longest = unittest.mock.patch.object(effect_pace, "LONGEST", 1.0)
    longest.start()
    unittest.addModuleCleanup(longest.stop)


class HologramTests(unittest.TestCase):
    LOW, HIGH = (-5.0, 0.0, -5.0), (5.0, 20.0, 5.0)

    def at(self, seconds):
        return hologram.scan(seconds, self.LOW, self.HIGH)

    def test_the_real_model_goes_first_and_all_that_is_left_of_it_is_real(self):
        before = 21.0
        for step in range(9):
            leaving = self.at(hologram.LEAVE * step / 9)
            self.assertEqual(leaving.real, leaving.top)
            self.assertLess(leaving.top, before)
            before = leaving.top
        self.assertGreater(self.at(0.0).top, 20.0)      # it begins with the whole model

    def test_the_scan_rises_first_and_then_becomes_real(self):
        self.assertLess(self.at(hologram.LEAVE).top, 0.0)
        risen = self.at(hologram.LEAVE + hologram.RISE + 0.1)
        self.assertGreater(risen.top, 20.0)
        self.assertLess(risen.real, 0.0)
        half = self.at(hologram.STYLES[hologram.BLUE].seconds - hologram.TURN / 2)
        self.assertAlmostEqual(half.real, 10.0)
        seconds = hologram.STYLES[hologram.BLUE].seconds
        self.assertGreater(self.at(seconds - 1e-4).real, 20.0)
        self.assertIsNone(self.at(seconds))

    def test_every_build_up_shows_nothing_first_and_all_of_it_real_at_the_end(self):
        low, high = (-3.0, 0.0, -8.0), (4.0, 12.0, 8.0)
        points = [(x, y, z) for x in (-3.0, 0.5, 4.0) for y in (0.0, 5.0, 12.0)
                  for z in (-8.0, 0.3, 8.0)]
        for name, style in hologram.STYLES.items():
            scans = style.seconds - style.turn
            whole, first, risen, last = (hologram.scan(seconds, low, high, name) for seconds in (
                0.0, hologram.LEAVE, scans, style.seconds - 1e-6))
            for point in points:
                self.assertGreater(whole.left(point), 0.0, name)
                self.assertGreater(first.along(point), first.top, name)
                self.assertLess(risen.along(point), risen.top, name)
                self.assertLess(risen.left(point), 0.0, name)
                self.assertGreater(last.left(point), 0.0, name)
            self.assertIsNone(hologram.scan(style.seconds, low, high, name))

    def test_a_cube_appears_as_one(self):
        cubes = hologram.scan(2.0, self.LOW, self.HIGH, "Glass cubes")
        cell = cubes.look[1]
        middle = [(7.5 - hologram.CELL_SHIFT + 64) * cell] * 3
        self.assertEqual(cubes.along(middle),
                         cubes.along([value + 0.4 * cell for value in middle]))
        self.assertNotEqual(cubes.along(middle), cubes.along([middle[0] + cell, *middle[1:]]))

    def test_every_build_up_has_a_light(self):
        self.assertEqual(len(hologram.STYLES), len(hologram_looks.LIGHTS))

    def test_smoke_and_lamps_wait_until_their_place_is_real(self):
        half = self.at(hologram.STYLES[hologram.BLUE].seconds - hologram.TURN / 2)
        carry = slice_plane.carrying(half, None)
        self.assertIsNone(carry({}, (0.0, 15.0, 0.0)))
        self.assertEqual(carry({}, (0.0, 5.0, 0.0)), (0.0, 0.0, 0.0))
        self.assertTrue(slice_plane.without_cut(half, [{"pos": (0, 15, 0)}])[0]["off"])


def with_places():
    """``split`` with what tells on which piece a lamp stands."""
    return replace(split(), spots=[Spot(box, piece, None)
                                   for piece, box in enumerate(BOXES)])


class AssemblyTests(unittest.TestCase):
    def test_all_land_at_their_places(self):
        for order in assembly.ORDERS:
            flight = exploded_shows.flight_of(split(), order)
            self.assertEqual(flight.at(flight.seconds), ([STILL] * 4, [0.0] * 4, {}))
            _ways, faded, _turns = flight.at(0.0)
            self.assertEqual(faded, [1.0] * 4)

    def test_the_ground_is_there_first_and_comes_from_below(self):
        flight = exploded_shows.flight_of(split(), assembly.OUTSIDE_IN)
        ways, faded, _turns = flight.at(0.1)
        self.assertLess(faded[0], 1.0)
        self.assertLess(ways[0][1], 0.0)
        for order in assembly.ORDERS:
            flight = exploded_shows.flight_of(split(), order)
            for piece in (1, 2, 3):
                self.assertLess(flight.hits(0), flight._ways[piece].strikes[0].at, order)

    def test_rubble_that_is_one_part_with_its_ruin_stays_on_the_ground(self):
        ruin = Split([0], [[0, 1, 2, 3]], BOXES, [])
        for order in assembly.ORDERS:
            offsets, _faded, turns = exploded_shows.flight_of(ruin, order).at(0.2)
            self.assertEqual((offsets[0][0], offsets[0][2]), (0.0, 0.0))
            self.assertNotIn(0, turns)

    def test_the_order_is_that_from_the_middle_or_from_outside(self):
        inner, outer = (exploded_shows.flight_of(split(), order)
                        for order in (assembly.MIDDLE_OUT, assembly.OUTSIDE_IN))
        self.assertLess(inner.starts(1), inner.starts(2))
        self.assertGreater(outer.starts(1), outer.starts(2))

    def test_no_piece_jumps_on_its_way_or_as_it_lands(self):
        step, size = 0.005, exploded_shows.box_around(BOXES).diagonal
        for order in assembly.ORDERS:
            flight = exploded_shows.flight_of(split(), order)
            before = flight.at(0.0)
            for number in range(1, int(flight.seconds / step) + 3):
                now = flight.at(number * step)
                for piece in range(4):
                    if before[1][piece] < 1.0:      # it is seen
                        moved = math.dist(before[0][piece], now[0][piece])
                        self.assertLess(moved, 0.04 * size, (order, piece, number * step))
                        self.assertLess(turned(before, now, piece), 0.1,
                                        (order, piece, number * step))
                before = now

    def test_what_grows_is_not_drawn_under_the_ground(self):
        flight, ground = (exploded_shows.flight_of(split(), "Growing out of the ground"),
                          BOXES[0].high[1])
        for number in range(100):
            offsets, faded, _turns = flight.at(number * flight.seconds / 100)
            for piece in (1, 2, 3):
                if faded[piece] < 1.0 and BOXES[piece].low[1] + offsets[piece][1] < ground:
                    self.assertEqual(flight.cut_at(number * flight.seconds / 100), ground)
        self.assertIsNone(flight.cut_at(0.1))       # the ground itself comes from there
        self.assertIsNone(exploded_shows.flight_of(split(), "Whirlwind").cut_at(3.0))

    def test_a_tumbling_flight_that_is_broken_off_rights_itself(self):
        explosion = Explosion(split())
        explosion.assemble(exploded_shows.flight_of(split(), "Rebuilt from its ruin"))
        for number in range(12):
            explosion.step(1.0 + number * 0.04)
        before = {piece: angle for piece, (_spin, angle) in explosion.turns.items()}
        self.assertEqual(set(before), {1, 2, 3})
        explosion.open_to(1.0)
        explosion.step(1.48)
        for piece, angle in before.items():
            self.assertAlmostEqual(explosion.turns[piece][1], angle, delta=0.1)
        for number in range(200):
            explosion.step(1.5 + number * 0.04)
        self.assertFalse(set(before) & set(explosion.turns))

    def test_people_go_with_the_floor_they_stand_on(self):
        for name in (*assembly.STYLES, *disassembly.STYLES):
            flight = exploded_shows.flight_of(split(), name, frozenset({3}))    # on the house
            for share in range(41):
                ways, faded, turns = flight.at(share * flight.seconds / 40)
                self.assertEqual((ways[3], faded[3], turns.get(3)),
                                 (ways[1], faded[1], turns.get(1)), name)
            self.assertEqual((ways, faded), ([STILL] * 4, [0.0] * 4), name)

    def test_a_flat_lowest_floor_over_the_ground_is_no_ground(self):
        def ground(*boxes):
            boxes = [Box(low, high) for low, high in boxes]
            return exploded_shows.ground_in(Split([0], [[n] for n in range(len(boxes))], boxes, []))
        street, house = ((-8, 0.0, -8), (8, 0.0, 8)), ((-5, 1.6, -5), (5, 6, 5))
        self.assertEqual(ground(street, ((-6, 0.7, -5), (6, 1.5, 5)), house), {0})
        self.assertEqual(ground(street, ((-6, 0.05, -5), (6, 0.8, 5)), house), {0, 1})  # steps
        self.assertEqual(ground(house), frozenset())

    def test_a_blast_throws_over_who_stands_on_the_ground_and_they_come_back(self):
        """Somebody of a crowd on the ground, one on the house and one who is a piece alone."""
        feet = (9.0, 0.05, 9.0)
        there = Box(feet, (9.1, 0.3, 9.1))
        boxes = [*BOXES, there]
        crowd = Things({0: 5, 1: 6}, 5, [0, 1], [there, BOXES[1]])
        own = Split([0], [[0], [1, 2, 3], [4]], boxes, [], things=crowd, crowd=frozenset({5, 6}))
        explosion = Explosion(own)
        flight = exploded_shows.flight_of(own, "Blown up", frozenset({4}))
        self.assertEqual(set(flight.on_the_ground()), {4})
        explosion.assemble(flight)
        thrown = 0
        for number in range(400):
            explosion.step(1.0 + number * 0.04)
            if not explosion.flies:
                break
            self.assertNotIn(6, explosion.things_moved)
            if 5 in explosion.things_moved and 5 in explosion.turns:
                thrown += 1
                self.assertIn(4, explosion.turns)
        self.assertGreater(thrown, 20)
        self.assertEqual((explosion.things_moved, explosion.turns), ({}, {}))
        self.assertEqual(explosion.offsets, [STILL] * 5)

    def test_smoke_and_lamps_fade_with_what_they_are_on(self):
        explosion = Explosion(with_places())
        on_house = {"pos": BOXES[1].middle}
        explosion.place([on_house])
        explosion.assemble(exploded_shows.flight_of(split(), "Into a black hole"))
        seen = set()
        for number in range(200):
            explosion.step(1.0 + number * 0.04)
            if not explosion.flies:
                break
            lamp = explosion.carried([on_house])[0]
            piece = explosion._carriers[id(on_house)]
            left = 1.0 - explosion.faded[piece]
            shown = 0.0 if lamp.get("off") else lamp.get("opacity", 1.0)
            self.assertAlmostEqual(shown, left)
            way = explosion.carry_effect(on_house, on_house["pos"])
            self.assertEqual(way is None, left <= 0.0)
            self.assertAlmostEqual(explosion.thins(on_house), left)
            seen.add(0.0 if left <= 0.0 else 1.0 if left >= 1.0 else 0.5)
        self.assertEqual(seen, {0.0, 0.5, 1.0})
        self.assertEqual(explosion.thins(on_house), 1.0)

    def test_what_moves_by_itself_is_slow_in_slow_motion_too(self):
        plays = SimpleNamespace(get=lambda: True)
        viewer = SimpleNamespace(play=plays, _anim_start=10.0)
        shows = exploded_shows.Shows(viewer, lambda: None)
        flight = SimpleNamespace(runs=lambda seconds: 0.1 if seconds > 1.0 else 1.0)
        for flown in (0.5, 1.0, 2.0):
            shows._brake(SimpleNamespace(flown=flown), flight)
        self.assertAlmostEqual(viewer._anim_start, 10.9)    # 0.9 of the slow second is lost
        shows._brake(None, None)
        plays.get = lambda: False
        shows._brake(SimpleNamespace(flown=5.0), flight)
        self.assertAlmostEqual(viewer._anim_start, 10.9)

    def test_how_much_of_the_building_is_there(self):
        explosion = Explosion(split())
        self.assertEqual(exploded_shows.there_of(explosion), 1.0)
        explosion.faded = [1.0] * 4
        self.assertEqual(exploded_shows.there_of(explosion), 0.0)
        explosion.faded = [0.0, 0.5, 0.0, 0.0]
        self.assertTrue(0.5 < exploded_shows.there_of(explosion) < 1.0)

    def test_what_lies_on_the_ground_goes_with_it(self):
        explosion = Explosion(split())
        self.assertIsNone(explosion.ground_pose())
        explosion.assemble(exploded_shows.flight_of(explosion.split, "Blown up"))
        [ground] = explosion.flight.uncut
        spin = tumbling.Spin((0.0, 0.0, 1.0), (2.0, 0.0, 0.0), 1.0)
        explosion.offsets = [STILL] * 4
        explosion.offsets[ground] = 0.0, 1.0, 0.0
        explosion.turns = {ground: (spin, math.pi / 2)}
        pose = explosion.ground_pose()      # (3, 0, 5): a quarter round (2, 0), and up by 1
        found = [sum(pose[column * 4 + row] * value for column, value in enumerate((3, 0, 5, 1)))
                 for row in range(4)]
        for value, right in zip(found, (2.0, 2.0, 5.0, 1.0)):
            self.assertAlmostEqual(value, right)

    def test_the_beam_of_a_lamp_turns_with_its_piece(self):
        explosion = Explosion(with_places())
        lamp = {"pos": list(explosion.split.boxes[1].middle), "type": 2}
        explosion.assemble(exploded_shows.flight_of(explosion.split, "Blown up"))
        explosion.place([lamp])
        piece = explosion._carriers[id(lamp)]
        spin = tumbling.Spin((1.0, 0.0, 0.0), (5.0, 6.0, 7.0), 3.0)
        explosion.turns = {piece: (spin, math.pi / 2)}
        for aim, wanted in ((None, (0.0, 0.0, -1.0)), ((0.0, 0.0, -1.0), (0.0, 1.0, 0.0))):
            [found] = explosion.carried([{**lamp, "_gate_key": id(lamp),
                                          **({"aim": aim} if aim else {})}])
            for value, right in zip(found["aim"], wanted):
                self.assertAlmostEqual(value, right)
        [round_one] = explosion.carried([{**lamp, "_gate_key": id(lamp), "type": 1}])
        self.assertNotIn("aim", round_one)

    def test_nothing_burns_or_shines_below_the_ground(self):
        explosion = Explosion(with_places())
        on_house = {"pos": BOXES[1].middle}
        explosion.assemble(exploded_shows.flight_of(split(), "Swallowed by the ground"))
        hidden = 0
        for number in range(200):
            explosion.step(1.0 + number * 0.04)
            if not explosion.flies:
                break
            way = explosion.carry_effect(on_house, on_house["pos"])
            at = on_house["pos"][1] + explosion.carry(id(on_house), on_house["pos"], None)[1]
            if explosion.floor is not None and at < explosion.floor:
                hidden += 1
                self.assertIsNone(way)
                self.assertTrue(explosion.carried([on_house])[0].get("off"))
        self.assertGreater(hidden, 5)

    def test_many_pieces_take_no_longer(self):
        flight = assembly.Assembly([BOXES[1]] * 200, BOXES[0], [[n] for n in range(200)],
                                   frozenset())
        self.assertLess(flight.seconds, assembly.SECONDS + piece_weights.SETTLED + 1.0)

    def test_the_explosion_flies_them_in_and_is_closed_then(self):
        explosion = Explosion(split())
        flight = exploded_shows.flight_of(split(), assembly.MIDDLE_OUT)
        explosion.assemble(flight)
        self.assertEqual(explosion.arranged_boxes(), BOXES)     # the camera stays
        self.assertNotEqual(explosion.boxes(), BOXES)
        now = 1.0
        while explosion.step(now):
            now += 0.04
            self.assertLess(now, 9.0)
        self.assertFalse(explosion.flies)
        self.assertEqual((explosion.boxes(), explosion.faded), (BOXES, [0.0] * 4))

    def test_the_slider_takes_over_from_where_they_are(self):
        explosion = Explosion(split())
        explosion.assemble(exploded_shows.flight_of(split(), assembly.MIDDLE_OUT))
        for number in range(12):
            explosion.step(1.0 + number * 0.04)
        before = explosion.offsets
        explosion.open_to(1.0)
        explosion.step(1.48)
        self.assertFalse(explosion.flies)
        moved = max(abs(a - b) for old, new in zip(before, explosion.offsets)
                    for a, b in zip(old, new))
        self.assertLess(moved, 2.0)


GROUND_GOES = {"Carried off by a whirlwind", "Into a black hole", "Lifted off piece by piece"}


class DisassemblyTests(unittest.TestCase):
    def test_the_building_stands_first_goes_and_is_back_at_the_end(self):
        for name in disassembly.STYLES:
            flight = exploded_shows.flight_of(split(), name)
            whole = [STILL] * 4, [0.0] * 4, {}
            self.assertEqual(flight.at(0.0), whole, name)
            self.assertEqual(flight.at(flight.seconds), whole, name)
            away = flight.at(flight._returns - 0.1)
            self.assertEqual(away[1][0], float(name in GROUND_GOES), name)
            for piece in (1, 2, 3):
                self.assertTrue(away[1][piece] == 1.0 or math.hypot(*away[0][piece]) > 0.3, name)

    def test_it_runs_back_and_shuts_with_a_blow(self):
        for name in disassembly.STYLES:
            flight = exploded_shows.flight_of(split(), name)
            left = [sum(math.hypot(*way) for way in flight.at(at)[0]) for at in (
                flight.seconds - share * flight._back for share in (0.9, 0.5, 0.2, 0.05))]
            self.assertGreater(left[0], left[-1], name)
            last = [hit for piece in range(4) for hit in flight.landings(
                piece, flight._returns, flight.seconds)]
            last = [hit for hit in last if hit.at > flight._returns]
            self.assertEqual(len(set(last)), 1, name)

    def test_no_piece_jumps_while_it_is_seen(self):
        step, size = 0.005, exploded_shows.box_around(BOXES).diagonal
        for name in disassembly.STYLES:
            flight = exploded_shows.flight_of(split(), name)
            before = flight.at(0.0)
            for number in range(1, int(flight.seconds / step) + 2):
                now = flight.at(number * step)
                for piece in range(4):
                    if min(before[1][piece], now[1][piece]) < 0.99:
                        self.assertLess(math.dist(before[0][piece], now[0][piece]),
                                        (0.04 if number * step < flight.calm else 0.08) * size,
                                        (name, piece, number * step))
                        self.assertLess(turned(before, now, piece), 0.1 if number * step
                                        < flight.calm else 0.4,
                                        (name, piece, number * step))
                before = now

    def test_what_falls_lies_on_the_ground_and_has_hit_something(self):
        for name in ("Blown up", "Collapsing into a heap", "Felled like a tree",
                     "Losing its weight, then crashing down"):
            flight = exploded_shows.flight_of(split(), name)
            offsets, faded, _turns = flight.at(flight.calm - 0.01)
            self.assertEqual(faded, [0.0] * 4)
            for piece in (1, 2, 3):
                middle = BOXES[piece].middle[1] + offsets[piece][1]
                self.assertGreater(middle, BOXES[0].high[1])
                self.assertLess(middle, 7.0)
                hits = [hit for at in range(int(50 * flight.seconds) + 2)
                        for hit in flight.landings(piece, at / 50, (at + 1) / 50)]
                self.assertEqual(hits, flight.landings(piece, 0.0, flight.seconds + 1.0))
                self.assertTrue([hit for hit in hits if hit.at < flight.calm], name)
        lifted = exploded_shows.flight_of(split(), "Lifted off piece by piece")
        self.assertEqual(lifted.landings(1, 0.0, lifted.calm), [])

    def test_people_on_the_ground_go_with_it(self):
        man = Box((-8, 0.2, -8), (-7.6, 1.0, -7.6))
        made = Split([0], [[0], [1, 2, 3], [4]], [*BOXES, man], [])
        for name in disassembly.STYLES:
            flight = exploded_shows.flight_of(made, name, frozenset({4}))
            for share in range(21):
                offsets, faded, turns = flight.at(share * flight.seconds / 20)
                self.assertEqual((offsets[4], faded[4], turns.get(4)),
                                 (offsets[0], faded[0], turns.get(0)), name)

    def test_no_two_effects_share_a_name(self):
        self.assertFalse(assembly.STYLES.keys() & disassembly.STYLES.keys())


class HeavyTests(unittest.TestCase):
    """Houses are heavy: that is what the effects have to look like."""
    LAMP = Box((-0.2, 8, -0.2), (0.2, 8.6, 0.2))

    def flight(self, name):
        """Of the house with a lamp on its upper floor, which stands on the lower one."""
        return exploded_shows.flight_of(
            Split([0], [[0], [1, 2, 3, 4]], [*BOXES, self.LAMP], []), name)

    def test_nothing_lands_before_what_carries_it(self):
        for order in assembly.ORDERS:
            hits = [self.flight(order).hits(piece) for piece in (0, 1, 3, 4)]
            self.assertEqual(hits, sorted(hits), order)

    def test_nothing_goes_while_something_stands_on_it(self):
        at_once = {"Blown up", "Blown up in slow motion", "Shaken down by an earthquake",
                   "Lifted and slammed by gravity", "Collapsing into a heap", "Felled like a tree",
                   disassembly.AROUND, disassembly.THROUGH, disassembly.FIRE,
                   disassembly.SHELLED}
        for name in disassembly.STYLES.keys() - at_once:
            goes = [left_at(self.flight(name), piece) for piece in (4, 3, 1)]
            self.assertEqual(goes, sorted(goes), name)

    def test_what_is_heavy_stops_dead_and_what_is_light_hops(self):
        scene, _ground = assembly.scene_of(BOXES, exploded_shows.box_around(BOXES), frozenset({0}))
        heavy, light = (assembly_ways.Drop(mover, scene, 0.0, 1.0) for mover in assembly.movers(
            [BOXES[1], self.LAMP], None, [[0], [1]], scene))
        self.assertGreater(heavy.at(0.99).way[1], 0.0)
        self.assertEqual(heavy.at(1.0), assembly_ways.HOME)
        self.assertGreater(light.at(1.05).way[1], 0.0)
        self.assertEqual(light.at(light.ends + 1e-9), assembly_ways.HOME)

    def test_the_heavier_the_slower_it_is_brought_and_the_harder_it_hits(self):
        brought = [assembly_ways.Carried.takes(1.5, weight) for weight in (0.05, 0.3, 0.5)]
        self.assertEqual(brought, sorted(brought))
        self.assertLess(brought[0], brought[-1])
        for name in (*assembly.ORDERS, "Blown up", "Collapsing into a heap"):
            flight = self.flight(name)
            hard = [max(hit.hard for hit in flight.landings(piece, 0.0, 99.0))
                    for piece in (4, 3, 1)]
            self.assertEqual(hard, sorted(hard), name)      # what moves in one hits as one
        self.assertEqual(len(set(hard)), 3)

    def test_after_a_heavy_piece_the_next_one_waits_longer(self):
        heavy, light = (assembly.Mover((0,), 0, weight, self.LAMP, self.LAMP)
                        for weight in (0.6, 0.05))
        turns = assembly.in_turn([heavy, light, light], [0, 1, 2],
                                 assembly.STYLES[assembly.MIDDLE_OUT])
        self.assertGreater(turns[1] - turns[0], 2.0 * (turns[2] - turns[1]))

    def test_what_stands_gives_way_under_a_heavy_blow(self):
        flight = self.flight("Floor by floor from the sky")
        upper = flight.hits(3)
        before = flight.at(upper - 0.01)[0][1][1]
        self.assertLess(flight.at(upper + piece_weights.SINKS)[0][1][1], before - 0.02)

    def test_what_is_heavy_waits_behind_the_place(self):
        for order in ("Magnet, floating pieces snap in", "Rebuilt from its ruin"):
            for toward in ((0.0, 1.0), (1.0, 0.0), (-0.6, -0.8)):
                flight = exploded_shows.flight_of(split(), order, toward=toward)
                x, _y, z = flight.at(0.9)[0][1]
                self.assertLess(x * toward[0] + z * toward[1], 0.0, (order, toward))

    def test_a_beam_that_goes_with_a_small_piece_lies_down_with_it(self):
        ends = [(2.0, 0.0, 2.0), (2.2, 9.0, 2.2)]
        shown = replace(split(), things=Things([], 4, [3], [Box(*ends)]))
        for name in ("Blown up", "Collapsing into a heap", "Rebuilt from its ruin"):
            flight = exploded_shows.flight_of(shown, name)
            offsets, _faded, turns = flight.at(getattr(flight, "_returns", 1.0))
            for end in ends:
                high = end[1] + tumbling.shift(*turns[3], end)[1] + offsets[3][1]
                self.assertLess(high, 6.5, name)

    def test_what_lies_there_in_the_end_lies_flat(self):
        for name in ("Blown up", "Collapsing into a heap", "Felled like a tree",
                     "Torn away by a storm", "Losing its weight, then crashing down"):
            flight = exploded_shows.flight_of(split(), name)
            turns = flight.at(flight.calm)[2]
            for piece in (1, 2, 3):
                turn = tumbling.quaternion(*turns[piece]) if piece in turns else falling.UNTURNED
                half = falling.halves(BOXES[piece], turn)[1]
                sides = falling.halves(BOXES[piece], falling.UNTURNED)
                self.assertTrue(any(math.isclose(half, side) for side in sides), (name, piece))

    def test_the_card_is_told_where_the_ground_is(self):
        explosion = Explosion(split())
        self.assertIsNone(explosion.floor)
        explosion.assemble(exploded_shows.flight_of(split(), "Swallowed by the ground"))
        explosion.step(1.0)
        explosion.step(1.04)
        self.assertLess(explosion.floor, min(box.low[1] for box in BOXES))
        for number in range(1, 40):
            explosion.step(1.04 + 0.04 * number)
        self.assertEqual(explosion.floor, BOXES[0].high[1])


class ShowsTests(unittest.TestCase):
    def shows(self, explosion):
        viewer = mock.Mock(explosion=explosion, yaw=0.0, engine_files=None)
        viewer.is_moving.return_value = False
        viewer.framing_distance.return_value = 20.0
        viewer.whole_extent.return_value = (0, 0, 0), (1, 1, 1), None
        viewer.exploded.labels.people_among.return_value = frozenset()
        viewer.exploded.film = mock.Mock(there=True, away=None, side=0.0, wants_way=False,
                                         shows_round=False)
        viewer.model.triangles, viewer._gl._sun_dir = [], (0.6, 0.8, 0.1)
        viewer.model.surface = None
        viewer._gl.gl.ready = False         # no card in here
        return exploded_shows.Shows(viewer, mock.Mock()), viewer

    def test_the_hologram_plays_and_ends(self):
        shows, viewer = self.shows(None)
        shows.play_hologram(10.0)
        shows.before_frame(11.0)
        self.assertIsNotNone(shows.scan)
        viewer._schedule_drag_render.reset_mock()
        shows.after_frame()
        viewer._schedule_drag_render.assert_called_once()
        shows.before_frame(10.0 + hologram.STYLES[hologram.BLUE].seconds)
        self.assertIsNone(shows.scan)

    def test_the_scan_reaches_the_spire_too(self):
        own = split()
        spire = Box((0, 8, 0), (0.1, 11, 0.1))
        found = Split(own.piece_of, own.parts, own.boxes, own.spots,
                      things=SimpleNamespace(boxes=[spire]))
        self.assertEqual(exploded_shows.small_reach(found), (0, 3))
        self.assertEqual(exploded_shows.small_reach(own), (0, 0))

    def test_an_open_model_closes_before_its_pieces_fly(self):
        explosion = SimpleNamespace(target=0.0, amount=0.5, split=split(), assemble=mock.Mock())
        shows, _viewer = self.shows(explosion)
        shows.fly()
        shows._put_together.assert_called_once()
        shows.before_frame()
        explosion.assemble.assert_not_called()
        explosion.amount = 0.0
        shows.before_frame()
        shows.before_frame()
        explosion.assemble.assert_called_once()

    def test_pieces_fly_no_further_than_the_camera_has_room(self):
        whole = exploded_shows.box_around(BOXES).diagonal
        shows, viewer = self.shows(SimpleNamespace(split=split()))
        for distance, room in ((10 * whole, whole), (0.8 * whole, 0.672 * whole),
                               (0.1 * whole, 0.5 * whole)):
            viewer.framing_distance.return_value = distance
            self.assertAlmostEqual(shows._room(), room)
        near, far = (exploded_shows.flight_of(split(), "Orbit, docking one by one", size=size)
                     .at(1.0)[0][3] for size in (0.6 * whole, whole))
        self.assertLess(math.hypot(near[0], near[2]), math.hypot(far[0], far[2]))

    def test_what_is_taken_apart_waits_until_the_film_camera_is_there(self):
        for name, waits in ((assembly.MIDDLE_OUT, False), ("Blown up", True)):
            explosion = SimpleNamespace(target=0.0, amount=0.0, split=split(),
                                        assemble=mock.Mock())
            explosion.flown, explosion.waits, explosion.faded = 0.0, False, []
            explosion.assemble.side_effect = functools.partial(setattr, explosion, "flight")
            shows, viewer = self.shows(explosion)
            film = viewer.exploded.film
            film.there = False
            shows.fly(name)
            film.play.assert_called_once()
            shows.before_frame()
            explosion.assemble.assert_called_once()     # worked out, but it stands there
            self.assertEqual(explosion.waits, waits)
            film.there = True
            shows.before_frame()
            self.assertFalse(explosion.waits)
            explosion.assemble.assert_called_once()

    def test_the_camera_goes_around_a_building_once_and_again_after_a_pause(self):
        """The user: "show 360 first and adjust camera to the front facing building and then do
        all effects"."""
        shows, viewer = self.shows(SimpleNamespace(target=0.0, amount=0.0, split=split(),
                                                   assemble=mock.Mock()))
        play = viewer.exploded.film.play
        for now, around in ((10.0, True), (60.0, False), (230.0, False), (500.0, True)):
            shows._film_effect("Blown up", now)
            self.assertEqual(play.call_args.kwargs["around"], around)
            self.assertTrue(math.isfinite(play.call_args.kwargs["front"]))
        viewer.explosion.split = split()
        shows._film_effect("Blown up", 510.0)
        self.assertTrue(play.call_args.kwargs["around"])

    def test_the_camera_goes_into_what_is_open_from_above_once_that_is_found(self):
        """The user: "these buildings have things inside to show too"."""
        shows, viewer = self.shows(SimpleNamespace(target=0.0, amount=0.0, split=split(),
                                                   assemble=mock.Mock()))
        play, own = viewer.exploded.film.play, viewer.explosion.split
        shows._room_in = own, []                            # still looking for it
        shows.film(film_shots.INSIDE)
        play.assert_not_called()
        viewer._flash_hint.assert_called_once_with(exploded_shows.LOOKS_INSIDE)
        shows._film_effect("Blown up", 10.0)
        self.assertIsNone(play.call_args.args[1].room)
        room = object()
        shows._room_in = own, [room]
        for now, around in ((20.0, True), (30.0, False)):   # it has not been in there yet
            shows._film_effect("Blown up", now)
            self.assertIs(play.call_args.args[1].room, room)
            self.assertEqual(play.call_args.kwargs["around"], around)
        shows.film(film_shots.INSIDE)
        self.assertTrue(play.call_args.args[0].inside)
        self.assertIs(play.call_args.args[1].room, room)

    def test_no_effect_begins_while_the_camera_goes_around(self):
        shows, viewer = self.shows(SimpleNamespace(target=0.0, amount=0.0, split=split(),
                                                   assemble=mock.Mock()))
        viewer.exploded.film.shows_round, viewer.exploded.film.there = True, False
        shows.fly(assembly.MIDDLE_OUT)
        shows.before_frame()
        viewer.explosion.assemble.assert_not_called()
        viewer.exploded.film.shows_round = False
        shows.before_frame()
        viewer.explosion.assemble.assert_called_once()

    def test_the_picture_does_not_stop_for_the_program_of_the_collisions(self):
        """It is made beside the drawing; the building stands until that is done."""
        flight = SimpleNamespace(seconds=5.0, calm=4.0, air=lambda _at: moved_air.STILL,
                                 falls=lambda _n: 1.0)
        explosion = SimpleNamespace(target=0.0, amount=0.0, split=split(), flown=0.0, waits=False)
        explosion.assemble = lambda _flight: setattr(explosion, "flight", flight)
        shows, viewer = self.shows(explosion)
        viewer.exploded.film.shows_round = viewer.exploded.film.wants_way = False
        viewer.exploded.film.there, viewer.exploded.film.side = True, 0.0
        with mock.patch.object(shows, "_is_made", return_value=False) as made, \
                mock.patch.object(shows, "_collide") as collide, \
                mock.patch.object(shows, "_brake"), \
                mock.patch.object(exploded_shows, "there_of", return_value=1.0):
            shows._order = "Blown up"
            shows.before_frame()
            shows.before_frame()
            collide.assert_not_called()
            self.assertTrue(explosion.waits)
            made.return_value = True
            shows.before_frame()
            shows.before_frame()
            collide.assert_called_once_with(explosion)
            self.assertFalse(explosion.waits)

    def test_that_program_is_used_once_before_any_effect(self):
        shows, viewer = self.shows(None)
        gl = SimpleNamespace(make_current=lambda: None)
        shows._collider = SimpleNamespace(gl=gl), None, (7, 0)
        with mock.patch.object(shows, "_is_made", return_value=False) as made, \
                mock.patch.object(exploded_shows.rigid_bodies, "program_of",
                                  return_value=7) as program, \
                mock.patch.object(exploded_shows.rigid_bodies, "use_once") as used:
            shows._try_collider()
            program.assert_not_called()
            made.return_value = True
            shows._try_collider()
            shows._try_collider()
            used.assert_called_once_with(gl, 7)
        self.assertEqual(shows._collider[1:], (7, None))

    def test_the_film_camera_stays_away_when_it_is_switched_off(self):
        explosion = SimpleNamespace(target=0.0, amount=0.0, split=split())
        shows, viewer = self.shows(explosion)
        viewer.film_camera.get.return_value = False
        shows.fly()
        viewer.exploded.film.play.assert_not_called()
        self.addCleanup(setattr, exploded_shows.Shows, "filmed", True)
        shows.switch_film()
        viewer.exploded.film.go_home.assert_called_once()
        self.assertFalse(exploded_shows.Shows.filmed)       # nor for the next model
        shows.film("Straight from the front")               # but what is asked for plays
        viewer.exploded.film.play.assert_called_once()

    def test_a_shot_of_its_own_stops_the_turntable(self):
        shows, viewer = self.shows(SimpleNamespace(
            amount=1.0, flies=False, split=split(), arranged_boxes=lambda: BOXES))
        shows.film("Past it, sideways")
        viewer.exploded.turntable.switch.assert_called_once_with(False)
        (shot, stage, alone), _names = viewer.exploded.film.play.call_args
        self.assertIs(shot, film_shots.ALONE["Past it, sideways"])
        self.assertEqual(stage.boxes, tuple(BOXES))         # those of the open model
        self.assertTrue(alone)

    def test_the_film_camera_goes_along_with_a_hologram(self):
        shows, viewer = self.shows(SimpleNamespace(amount=0.0, flies=False, split=split()))
        shows.play_hologram(10.0)
        (shot, stage, alone), _names = viewer.exploded.film.play.call_args
        self.assertEqual((shot.seconds, alone), (hologram.STYLES[hologram.BLUE].seconds, True))
        self.assertEqual(stage, exploded_shows.stage_of(split()))
        viewer.film_camera.get.return_value = False
        shows.play_hologram(20.0)
        viewer.exploded.film.play.assert_called_once()

    def test_the_film_camera_sees_all_of_the_model_and_stands_on_its_ground(self):
        stage = exploded_shows.stage_of(split())
        self.assertEqual((stage.ground, stage.box.low, stage.box.high),
                         (0.2, (-2, 0, -2), (7, 8, 2)))
        deep = Split([0], [[0]], [Box((0, -3, 0), (1, 5, 1))], [])     # it stands in the ground
        self.assertEqual(exploded_shows.stage_of(deep).ground, 0.0)
        opened = exploded_shows.stage_of(deep, [Box((0, 1, 0), (2, 9, 2))])
        self.assertEqual((opened.box.high[1], opened.ground), (9, 0.0))

    def test_without_parts_it_says_so(self):
        shows, viewer = self.shows(None)
        shows.fly()
        viewer._flash_hint.assert_called_once_with(exploded_shows.NOT_YET)


if __name__ == "__main__":
    unittest.main()
