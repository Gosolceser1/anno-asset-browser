"""A crowd in the exploded view: everybody goes with what is under their own feet."""
import os
import random
import struct
import sys
import unittest
from array import array
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import disassembly  # noqa: E402
import exploded_labels  # noqa: E402
import gl_exploded  # noqa: E402
import model_parts  # noqa: E402
import model_places  # noqa: E402
import small_things  # noqa: E402
import spectators  # noqa: E402
import standing_on  # noqa: E402
import timetables  # noqa: E402
from exploded_layout import DIRECTIONS, LAYERS, Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from exploded_shows import flight_of  # noqa: E402
from feedback_motion import TURN, Piece  # noqa: E402
from feedback_timeline import EngineTimeline  # noqa: E402
from part_rows import PartRows  # noqa: E402
from shared_geometry import Run  # noqa: E402
from thing_tracker import ThingTracker  # noqa: E402

STONE, WOOD, LEAVES, CLOTHES, GRASS, PAVING, HORSE = range(7)
PEOPLE = "data/base/graphics/units/roman/inhabitants/roman_tier01/roman_tier01_m.rdm"
LOOKS = {STONE: {"model_path": "stands.rdm", "material_name": "marble"},
         WOOD: {"model_path": "gallery.rdm"},
         LEAVES: {"model_path": "tree.rdm", "plant_wind": True}, GRASS: {"model_path": "yard.rdm"},
         PAVING: {"model_path": "paving.rdm", "terrain_decal": True},
         CLOTHES: {"model_path": PEOPLE, "material_name": "toga"},
         HORSE: {"model_path": "data/base/graphics/library/wildlife/horses/rdm/horse.rdm"}}
YARD = GRASS, [((-20, -0.2, -20), (120, 0, 60))]
STANDS = STONE, [((0, 0, 0), (100, 6, 40))]
# Its posts reach down, so that the box around it has all the people on the stands in it.
GALLERY = WOOD, [((0, 14, 0), (100, 16, 40)), ((0, 5, 0), (1, 14, 1))]
BASKET = WOOD, [((50, 2, 40), (51, 3, 41))]        # hangs on the side of the stands
FIGURE = [((-0.3, 0, -0.3), (0.3, 1.8, 0.3))]
IDENTITY = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]
MIRROR = [-1.0, *IDENTITY[1:]]
JOINTS = [IDENTITY, [0.0] * 16]     # the second one is put away
STILL = Box((0.0,) * 3, (1.0,) * 3)
# Where the figures of one group are: most on the stands, some on the gallery and the yard.
SPOTS_X = range(5, 95, 10)
SPOTS = [(x, 6, 20) for x in SPOTS_X] + [(15, 16, 20), (85, 16, 30), (110, 0, 5)]


def cube(low, high):
    (a, b, c), (d, e, f) = low, high
    ends = [(x, y, z) for x in (a, d) for y in (b, e) for z in (c, f)]
    faces = ((0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1),
             (2, 3, 7), (2, 7, 6), (0, 2, 6), (0, 6, 4), (1, 5, 7), (1, 7, 3))
    return [tuple(map(tuple, (ends[k] for k in face))) for face in faces]


def group(spots):
    """The same figure at all of *spots*."""
    rows = b"".join(struct.pack("<12f", 1, 0, 0, x, 0, 1, 0, y, 0, 0, 1, z) for x, y, z in spots)
    return CLOTHES, FIGURE, model_places.Places(model_places.stored(rows), IDENTITY)


def on_a_box(low, material=HORSE):
    """One that stands on its feet at *low*, all by itself."""
    x, y, z = low
    return material, [((x - 0.3, y, z - 0.3), (x + 0.3, y + 1.8, z + 0.3))]


def way(place, comes=0, goes=100):
    """The way (GlbModel.part_ways) of who stands at *place*, and is seen from the second
    *comes* to *goes* of a hundred. The model is the other way round than the game."""
    x, y, z = place
    still = Piece(TURN, 1, (-x, y, z), (-x, y, z), 0.0)
    marks = {0: 0.0, comes * 1000: 1.0, goes * 1000: 0.0}
    before = {at - 1: 1.0 - marks[at] for at in marks if at}
    return (EngineTimeline([(0, 0, still)], [], sorted((marks | before).items()), [(0, 1.0)],
                           0, 100_000), MIRROR)


def model(*placed, away=(), ways=None):
    """A model of ``(material, cubes[, places])``; what has places is the same mesh each time.
    The joint of those whose numbers are in *away* is put away; *ways*: number -> its way."""
    triangles, runs, shared, skins = [], [], [], []
    for placement, (material, cubes, *places) in enumerate(placed):
        start = len(triangles)
        triangles += [(points, None, material) for ends in cubes for points in cube(*ends)]
        runs.append((start, len(triangles) - start, placement))
        skins += [((int(placement in away),), (1.0,))] * 3 * (len(triangles) - start)
        if places:
            source = shared[0].source if shared else start
            shared.append(Run(start, len(triangles) - start, source, 0, places[0]))
    return SimpleNamespace(
        triangles=triangles, part_runs=runs, part_hosts={}, skin=object(), shared_runs=shared,
        vertex_skin=skins, material_info=LOOKS, part_ways=ways or {})


def split_of(made):
    return model_parts.split(made, JOINTS)


class SurfaceTests(unittest.TestCase):
    def test_it_is_the_highest_surface_that_is_not_above_them(self):
        floors = [(points, None, 0) for height in (0, 3, 9)
                  for points in cube((0, height - 0.2, 0), (10, height, 10))]
        found = standing_on.below(floors, [(0, 36, 0)], [
            (4.5, 4.8, 4.4), (4.5, 1.8, 4.4), (4.5, 99.0, 4.4), (20.0, 2.0, 4.4)])
        self.assertEqual([hit and (hit[0] // 12, round(hit[1], 6)) for hit in found],
                         [(1, 3), (0, 0), (2, 9), None])
        self.assertEqual(standing_on.below(floors, [(0, 36, 0)], []), [])

    def test_the_strips_find_what_looking_at_every_triangle_finds(self):
        chance = random.Random(4)

        def corner(size=1.0, at=(0.0, 0.0, 0.0)):
            return tuple(middle + size * chance.uniform(-9, 9) for middle in at)
        triangles = [(tuple(corner(size, at) for _corner in range(3)), None, 0)
                     for size, at in [(chance.choice((0.02, 0.2, 1.0)), corner())
                                      for _triangle in range(400)]]
        places = [corner() for _place in range(150)]
        found = standing_on.below(triangles, [(0, 100, 0), (150, 250, 1)], places)
        looked_at = [*range(100), *range(150, 400)]
        self.assertGreater(sum(hit is not None for hit in found), 50)
        for (x, top, z), hit in zip(places, found):
            heights = {}
            for number in looked_at:
                (ax, ay, az), (bx, by, bz), (cx, cy, cz) = triangles[number][0]
                whole = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz)
                one = ((bz - cz) * (x - cx) + (cx - bx) * (z - cz)) / whole
                two = ((cz - az) * (x - cx) + (ax - cx) * (z - cz)) / whole
                height = one * ay + two * by + (1.0 - one - two) * cy
                if min(one, two, 1.0 - one - two) >= 0.0 and height <= top:
                    heights[number] = height
            best = max(heights, key=heights.get, default=None)
            self.assertEqual(hit and hit[0], best)


class CrowdTests(unittest.TestCase):
    def setUp(self):
        self.model = model(YARD, STANDS, GALLERY, BASKET, *[group(SPOTS)] * 3)
        self.split = split_of(self.model)
        self.yard, self.stands, self.gallery = (own[0] for own in self.split.parts)
        self.hosts = [self.stands] * 9 + [self.gallery] * 2 + [self.yard]

    def on_the_card(self):
        """The number of each figure there, which counts from 1."""
        return gl_exploded.numbers(
            self.model, self.split.piece_of, self.split.things, self.split.copies)

    def test_people_are_no_parts_of_their_own(self):
        self.assertEqual(len(self.split.parts), 3)
        self.assertEqual(sorted(map(self.split.things.piece_of, self.split.crowd)),
                         sorted([self.yard, self.stands, self.gallery] * 3))

    def test_everybody_goes_with_what_is_under_their_own_feet(self):
        split, found = self.split, self.on_the_card()
        numbers = [number - 1 for number in found.copies[CLOTHES]]
        self.assertEqual(len(numbers), 3 * len(SPOTS))
        self.assertEqual([split.things.piece_of(number) for number in numbers], self.hosts * 3)
        self.assertEqual(found.shares[CLOTHES],
                         {self.stands: 9 / 12, self.gallery: 2 / 12, self.yard: 1 / 12})
        for direction in DIRECTIONS:
            with self.subTest(direction):
                explosion = Explosion(split, direction)
                explosion.open_to(1.0, at_once=True)
                self.assertTrue(any(map(any, explosion.offsets)))
                self.assertEqual([explosion.offset_of(number) for number in numbers],
                                 [explosion.offsets[piece] for piece in self.hosts] * 3)

    def test_a_click_means_those_of_the_group_that_are_on_the_same_piece(self):
        things = self.split.things
        on_the_card = [number - 1 for number in self.on_the_card().copies[CLOTHES]]
        self.assertEqual(set(on_the_card), self.split.crowd)
        self.assertEqual(len(self.split.crowd), 9)              # 3 groups on 3 pieces
        wide = {self.stands: (4.7, 85.3), self.gallery: (14.7, 85.3), self.yard: (109.7, 110.3)}
        high = {self.stands: 6.0, self.gallery: 16.0, self.yard: 0.0}
        lifted = [[*IDENTITY[:13], 0.5, *IDENTITY[14:]]]        # by their joints
        now = ThingTracker(self.model, things, self.split.copies).boxes(self.split.crowd, lifted)
        for number in self.split.crowd:
            with self.subTest(number):
                piece, box = things.piece_of(number), things.box_of(number)
                self.assertEqual((round(box.low[0], 4), round(box.high[0], 4)), wide[piece])
                self.assertAlmostEqual(box.low[1], high[piece], 4)
                self.assertAlmostEqual(now[number].low[1], high[piece] + 0.5, 4)
                self.assertAlmostEqual(now[number].high[0], wide[piece][1], 4)
                # The whole figure is outlined, though its triangles have one number.
                self.assertEqual({self.model.triangles[at][2] for at in
                                  things.triangles_of(number)}, {CLOTHES})

    def test_what_the_stands_are_called_and_made_of_is_not_told_by_the_people(self):
        made = model(YARD, STANDS, GALLERY, *[group(SPOTS)] * 3)
        split = split_of(made)
        yard, stands, gallery = (own[0] for own in split.parts)
        names = exploded_labels.names_of(made, split)
        self.assertEqual((names.file_of([stands]), names.material_of([stands])),
                         ("stands", "marble"))
        self.assertFalse(names.several_files([stands]))
        self.assertEqual([names.triangles[piece] for piece in (yard, stands, gallery)],
                         [12, 12, 24])
        self.assertEqual([set(names.surface[piece]) for piece in (yard, stands, gallery)],
                         [{GRASS}, {STONE}, {WOOD}])
        self.assertEqual(names.material_name(CLOTHES), "toga")     # a click still names them

    def test_the_lines_of_the_names_do_not_end_at_the_mesh_of_the_people(self):
        """It hangs beside the gallery here, below its floor, and all of them are on top."""
        mesh, up = [((-0.3, 9.6, 19.7), (0.3, 11.4, 20.3))], group([(x, 6.4, 0) for x in SPOTS_X])
        full, bare = model(YARD, STANDS, GALLERY, *[(CLOTHES, mesh, up[2])] * 3), model(
            YARD, STANDS, GALLERY)
        split = split_of(full)
        self.assertEqual([split.things.piece_of(number) for number in split.crowd],
                         split.parts[2] * 3)
        self.assertEqual(exploded_labels.names_of(full, split).points,
                         exploded_labels.names_of(bare, split_of(bare)).points)

    def test_each_floor_lists_the_people_on_it(self):
        labels = SimpleNamespace(title_of_small=lambda thing, material: f"of {material}",
                                 title=str, title_of_piece=lambda piece, pieces: str(piece),
                                 triangles_of=len, land_of=lambda explosion, part: None)
        explosion = Explosion(self.split, "Outward")
        rows = PartRows(explosion, labels, self.model.triangles)
        for piece in (self.yard, self.stands, self.gallery):
            part, unit = explosion.place_of(piece)
            own = [row for row in rows.inside((part, None, None, None))
                   if row.key[3] in self.split.crowd]
            self.assertEqual([row.triangles for row in own], [12] * 3)
            self.assertEqual({rows.materials(row.key)[0] for row in own}, {CLOTHES})

    def test_people_get_their_numbers_before_small_bits_do(self):
        bits = [(WOOD, [((x, 6, 30), (x + 3, 9, 33))]) for x in range(5, 90, 8)]
        with mock.patch.object(small_things, "MOST", 6):
            split = split_of(model(YARD, STANDS, GALLERY, *bits, *[group(SPOTS)] * 3))
        self.assertEqual(len(split.crowd), 9)
        self.assertEqual(len(split.things.hosts) - len(split.crowd), 3)

    def test_when_the_numbers_run_out_the_rest_has_that_of_the_piece(self):
        things = self.split.things
        with mock.patch.object(small_things, "NUMBERS", things.first + len(things.hosts) + 1):
            one = things.on_each(min(self.split.crowd), {
                self.stands: STILL, 90: STILL, 91: STILL})
        self.assertEqual(one, {self.stands: min(self.split.crowd),
                               90: things.first + len(things.hosts) - 1, 91: 91})
        self.assertEqual(things.on_each(self.yard, {self.yard: STILL, 90: STILL}),
                         {self.yard: self.yard, 90: 90})

    def test_they_do_not_fly_off_in_layers(self):
        """A column on the gallery does, and so would all that stand around it."""
        both = STONE, [*STANDS[1], *GALLERY[1]]
        column = WOOD, [((50, 16, 18), (53, 26, 21))]
        split = split_of(model(YARD, both, column, *[group(SPOTS)] * 3))
        self.assertEqual((len(split.parts), len(split.crowd)), (3, 9))
        fronts = Explosion(split, LAYERS).way.fronts
        self.assertEqual((set(fronts.ways), fronts.things), (set(split.parts[2]), {}))

    def test_they_stay_on_the_stands_when_these_are_opened_alone(self):
        explosion = Explosion(self.split, "Outward")
        explosion.open_alone(*explosion.place_of(self.stands))
        basket = self.split.things.numbers[self.model.part_runs[3][0]]
        self.assertTrue(self.split.things.is_one(basket))
        self.assertEqual(set(explosion._off), {basket})

    def seen(self, explosion):
        """The shares of the people and of the stands that the card draws."""
        texels = gl_exploded._texels(explosion, 0)
        return ({round(1.0 - texels[number * 8 + 11], 6) for number in self.split.crowd},
                round(1.0 - texels[self.stands * 8 + 11], 6))

    def test_everybody_goes_with_their_own_piece_in_every_effect(self):
        """But for those on the ground where the effect pushes them (pushed_people)."""
        for name in (*assembly.STYLES, *disassembly.STYLES):
            explosion, now, flew = Explosion(self.split), 1.0, False
            explosion.assemble(flight_of(self.split, name))
            while explosion.step(now):
                now += 0.2
                self.assertLess(now, 200.0)
                texels = gl_exploded._texels(explosion, 0)
                for number in self.split.crowd:
                    host = self.split.things.piece_of(number)
                    if number in explosion.things_moved:
                        self.assertIn(host, explosion.flight.uncut)
                        continue
                    if explosion.shards is not None and host in explosion.shards.poses:
                        # Its piece is broken: they go with the chunk they are on.
                        on, chunk = explosion.shards.things[number]
                        way = explosion.shards.poses[on][chunk][0]
                        self.assertEqual(texels[number * 8 + 8:number * 8 + 11],
                                         array("f", way), name)
                        continue
                    self.assertEqual(texels[number * 8 + 8:number * 8 + 12],
                                     texels[host * 8 + 8:host * 8 + 12], name)
                flew = flew or any(map(any, explosion.offsets))
            self.assertTrue(flew, name)
            self.assertEqual(self.seen(explosion), ({1.0}, 1.0), name)

    def test_who_is_over_nothing_goes_with_the_nearest_piece(self):
        split = split_of(model(YARD, STANDS, GALLERY, *[group([*SPOTS, (400, 16, 20)])] * 3))
        self.assertEqual({split.things.piece_of(each[-1]) for each in split.copies.values()},
                         {split.parts[0][0]})

    @staticmethod
    def under(made):
        """The piece that each figure of the first group goes with."""
        split, first = split_of(made), made.shared_runs[0]
        own = split.copies.get(first.start) or (
            [split.things.numbers[first.start]] * len(first.places))
        return [split.things.piece_of(number) for number in own]

    def test_paving_carries_nobody_where_the_game_cuts_the_ground_away(self):
        """The hippodrome's paving lies under the whole of it, but shows only around it."""
        floor = STONE, [((0, -4, 0), (100, -0.1, 40)), ((104, 0, 20), (116, 3, 40))]
        paving = PAVING, [((-20, 0, -20), (120, 0, 60))]
        spots = [(50, 0, 20), (20, 0, 10), (110, 0, 5), (110, 3, 30)]     # and on a terrace
        made = model(floor, paving, *[group(spots)] * 9)
        stands, ground = (own[0] for own in split_of(made).parts)
        self.assertEqual(self.under(made), [ground] * 3 + [stands])
        made.terrain_cutouts = [((0, 0), (100, 0), (100, 40)), ((0, 0), (100, 40), (0, 40))]
        self.assertEqual(self.under(made), [stands, stands, ground, stands])

    def test_the_horses_of_a_parade_go_with_what_is_under_them_too(self):
        """They are no people, but they walk by a timetable like those."""
        crowd = [group(SPOTS)] * 2
        made = model(YARD, STANDS, GALLERY, on_a_box((50, 6, 20)), *crowd,
                     ways={3: way((50, 6, 20))})
        split = split_of(made)
        horse, (stands,) = split.things.numbers[made.part_runs[3][0]], split.parts[1]
        self.assertEqual((horse in split.crowd, split.things.piece_of(horse)), (True, stands))

    def test_who_comes_later_goes_with_what_they_will_stand_on(self):
        """Until then all of them is in the middle of the model, which is on the yard."""
        crowd, late = [group(SPOTS)] * 2, on_a_box((0, 0, 0), CLOTHES)
        for name, place, seen, on in (("gallery", (85, 16, 30), (60, 90), 2),
                                      ("stands", (85, 6, 30), (5, 95), 1),
                                      ("never", (85, 16, 30), (0, 0), 0)):
            with self.subTest(name):
                made = model(YARD, STANDS, GALLERY, late, *crowd, away={3},
                             ways={3: way(place, *seen)})
                split = split_of(made)
                number = split.things.numbers[made.part_runs[3][0]]
                self.assertEqual(split.things.piece_of(number), split.parts[on][0])
                self.assertIn(number, split.crowd)
                if on:
                    self.assertEqual(split.things.box_of(number).low, place)

    def test_a_timetable_that_cannot_be_read_has_no_place(self):
        self.assertIsNone(timetables.stands_at(({"steps": []}, MIRROR)))

    def test_a_tool_that_is_put_away_does_not_count(self):
        """Its joint has it in the middle of the model then, far from who carries it."""
        tool = WOOD, [((90, 7, 30.3), (90.1, 8, 30.4))]
        for number, crowd in enumerate(([], [group(SPOTS)] * 3)):
            made = model(YARD, STANDS, on_a_box((90, 6, 30), CLOTHES), tool, *crowd, away={3})
            made.part_hosts = {3: 2}
            split = split_of(made)
            self.assertEqual(len(split.parts), 2)
            man = split.things.numbers[made.part_runs[2][0]]
            self.assertEqual((man in split.crowd, split.things.piece_of(man)),
                             (bool(number), split.parts[1][0]))
            followed = ThingTracker(made, split.things).boxes([man], JOINTS)[man]
            for box in (split.things.box_of(man), followed):
                self.assertEqual([[round(value, 6) for value in end] for end in (box.low, box.high)],
                                 [[89.7, 6, 29.7], [90.3, 7.8, 30.3]])

    def test_nobody_stands_on_a_tree(self):
        tree = LEAVES, [((0, 6.5, 0), (100, 7.0, 40))]
        split = split_of(model(YARD, STANDS, tree, *[group(SPOTS[:9])] * 3))
        self.assertEqual({split.things.piece_of(number) for number in split.crowd},
                         {split.parts[1][0]})
        self.assertEqual(split.copies, {})      # all of a group are on one piece

    def test_a_few_people_are_parts_like_any_other(self):
        spots = SPOTS[:spectators.CROWD // 3]
        few = split_of(model(YARD, STANDS, GALLERY, *[group(spots)] * 3))
        self.assertEqual((few.crowd, few.copies, len(few.parts)), (frozenset(), {}, 6))
        many = split_of(model(YARD, STANDS, GALLERY, *[group(spots)] * 3, group(SPOTS[:1])))
        self.assertEqual((len(many.crowd), len(many.parts)), (4, 3))

    def test_a_crowd_without_a_building_comes_apart(self):
        split = split_of(model(*[group(SPOTS)] * 3))
        self.assertEqual((split.crowd, split.copies, len(split.parts)), (frozenset(), {}, 3))


if __name__ == "__main__":
    unittest.main()
