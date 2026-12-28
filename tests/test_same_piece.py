"""What was clicked in one LOD is found again in another (same_piece.py)."""
import math
import os
import sys
import unittest

sys.path[:0] = [os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"),
                os.path.dirname(os.path.abspath(__file__))]

import clicked_place  # noqa: E402
import model_parts  # noqa: E402
import same_piece  # noqa: E402
from exploded_layout import LAYERS  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from part_rows import PartRows  # noqa: E402
from test_exploded_view import cube, model  # noqa: E402

GROUND, UPPER = ((0, 0, 0), (4, 2, 4)), ((0, 2.01, 0), (4, 4, 4))
LAMP = ((1, 1, -0.2), (1.2, 1.3, 0.0))          # on the wall of the lower floor
SHUTTER = ((2, 1, -0.02), (2.5, 1.6, -0.02))    # flat, on the same wall
BARREL = ((4.2, 0, 1), (4.3, 0.2, 1.1))
WALL, IRON = "wall", "iron"


def lod(*placed, names=(WALL, IRON), entries=None):
    """``(model, its Explosion)`` of ``(placement, name of the material, cubes)`` runs; the
    materials are numbered in the order of *names*."""
    made = model(*((own, names.index(name), cubes) for own, name, cubes in placed))
    made.materials = dict.fromkeys(range(len(names)))
    made.material_info = {number: {"cfg_path": "a/house.cfg", "material_name": name,
                                   "diffuse_path": f"{name}.dds"}
                          for number, name in enumerate(names)}
    made.part_entries = {own: {"text": f"entry {own}"} for own, _name, _cubes in placed}
    made.part_entries.update(entries or {})
    explosion = Explosion(model_parts.split(made), LAYERS)
    explosion.open_to(1.0, at_once=True)
    return made, explosion


FINE = (1, WALL, [GROUND, UPPER, LAMP, SHUTTER]), (2, IRON, [BARREL])


def thing_at(explosion, box):
    """The number of the small thing that is in *box*."""
    things = explosion.split.things
    return things.first + things.boxes.index(same_piece.Box(*box))


def key_of(made, explosion, number):
    return PartRows(explosion, None, made.triangles).key_of(number)


def click(made, explosion, number, name, point, bones=None):
    """The Mark of a click on *number* at *point*, on the material called *name*, while the
    joints stand in *bones*."""
    material = next(own for own, info in made.material_info.items()
                    if info["material_name"] == name)
    return same_piece.mark(
        made, explosion, key_of(made, explosion, number), material,
        *clicked_place.hit(made, explosion.split, number, material, point, bones))


class SmallThingTests(unittest.TestCase):
    def setUp(self):
        self.old = lod(*FINE)

    def clicked(self, box, name=WALL):
        return click(*self.old, thing_at(self.old[1], box), name, box[0])

    def test_it_is_found_whatever_the_numbers_are(self):
        lamp = ((1.01, 1, -0.19), (1.2, 1.29, 0.0))
        new = lod((2, IRON, [BARREL]), (1, WALL, [SHUTTER, lamp, UPPER, GROUND]),
                  names=(IRON, WALL))
        found = same_piece.find(self.clicked(LAMP), *new)
        self.assertEqual(found.number, thing_at(new[1], lamp))
        self.assertEqual(found.key, key_of(*new, found.number))
        self.assertEqual((found.material, found.places), (1, {1}))
        self.assertEqual(same_piece.find(self.clicked(BARREL, IRON), *new).number,
                         thing_at(new[1], BARREL))

    def test_a_flat_one_is_found_though_it_moved_a_little(self):
        shutter = ((2.01, 1.01, -0.05), (2.5, 1.6, -0.05))
        new = lod((1, WALL, [GROUND, UPPER, LAMP, shutter]))
        self.assertEqual(same_piece.find(self.clicked(SHUTTER), *new).number,
                         thing_at(new[1], shutter))

    def test_the_one_next_to_it_is_not_meant(self):
        beside = ((1.4, 1, -0.2), (1.6, 1.3, 0.0))
        new = lod((1, WALL, [GROUND, UPPER, beside]))
        self.assertIsNone(same_piece.find(self.clicked(LAMP), *new))

    def test_nor_what_another_entry_places_there(self):
        new = lod((1, WALL, [GROUND, UPPER]), (3, WALL, [LAMP]))
        self.assertIsNone(same_piece.find(self.clicked(LAMP), *new))

    def test_what_is_cut_up_there_is_the_piece_under_the_click(self):
        scaffold = ((0.5, 1, -0.2), (1.5, 1.3, 0.0))
        old = lod((1, WALL, [GROUND, UPPER, scaffold]))
        halves = [((0.5, 1, -0.2), (1.0, 1.3, 0.0)), ((1.01, 1, -0.2), (1.5, 1.3, 0.0))]
        new = lod((1, WALL, [GROUND, UPPER, *halves]))
        for half in halves:
            mark = click(*old, thing_at(old[1], scaffold), WALL, half[1])
            self.assertEqual(same_piece.find(mark, *new).number, thing_at(new[1], half))
        gone = lod((1, WALL, [GROUND, UPPER]))
        self.assertIsNone(same_piece.find(mark, *gone))     # the wall it was on is not it

    def test_it_may_be_a_part_of_its_own_there(self):
        new = lod((2, IRON, [BARREL]))          # nothing else is left
        found = same_piece.find(self.clicked(BARREL, IRON), *new)
        self.assertEqual((found.key, found.number), ((0, None, None, None), 0))

    def test_parts_before_it_may_have_gone(self):
        entries = {1: {"text": "entry 1"}, 2: {"text": "entry 1"}}
        old = lod((1, WALL, [GROUND, UPPER]), (2, WALL, [((9, 0, 0), (12, 3, 3))]),
                  (3, IRON, [BARREL]), entries=entries)
        mark = click(*old, thing_at(old[1], BARREL), IRON, BARREL[0])
        new = lod((1, WALL, [GROUND, UPPER]), (2, IRON, [BARREL]),
                  entries={2: {"text": "entry 3"}})
        self.assertEqual(same_piece.find(mark, *new).places, {2})


class SurfaceTests(unittest.TestCase):
    def setUp(self):
        self.old = lod(*FINE)

    def test_the_floor_where_the_click_was_is_found(self):
        new = lod((2, IRON, [BARREL]), (1, WALL, [UPPER, GROUND]), names=(IRON, WALL))
        for height, floor in ((1.5, 0), (3.5, 1)):
            place = next(number for number, box in enumerate(self.old[1].split.boxes)
                         if box.low[1] <= height <= box.high[1])
            mark = click(*self.old, place, WALL, (3.5, height, 0.0))
            found = same_piece.find(mark, *new)
            self.assertEqual((found.key[1], found.material), (floor, 1))
            self.assertEqual(found.number, new[1].way.group.units[found.key[0]][floor][0])

    def test_what_touches_the_wall_there_is_not_meant(self):
        """In the open model the lamp is off the wall, and the wall behind it is clicked."""
        on_top = ((2.0, 2.0, 2.0), "upper", 0), ((1.1, 1.1, 0.0), "wall", 0), (
            (2.0, 2.01, 2.0), "upper", 1)
        for point, _what, floor in on_top:
            piece = self.old[1].way.group.units[0][floor][0]
            for new in (self.old, lod((1, WALL, [LAMP, UPPER, SHUTTER, GROUND]))):
                found = same_piece.find(click(*self.old, piece, WALL, point), *new)
                self.assertEqual(found.key, (0, floor, None, None))

    def test_a_lod_may_have_one_material_for_all(self):
        new = lod((1, "all of it", [GROUND, UPPER]), names=("all of it",))
        found = same_piece.find(click(*self.old, 0, WALL, (3.5, 1.5, 0.0)), *new)
        self.assertEqual((found.key[1], found.material), (0, 0))

    def test_a_story_of_a_cut_wall_is_found_with_its_material(self):
        """Only the lowest story has triangles; the upper one is drawn with the same."""
        tower = ((4.01, 0, 0), (5.2, 4, 1.2))
        old = lod((1, WALL, [GROUND, UPPER, tower]))
        new = lod((1, WALL, [tower, UPPER, GROUND]), names=(IRON, WALL))
        upper, there = (next(iter(explosion.split.stories.values()))[1][1]
                        for _model, explosion in (old, new))
        for point in ((5.0, 3.0, 0.0), None):       # None: no depth under the mouse
            mark = same_piece.mark(*old, key_of(*old, upper), 0, *clicked_place.hit(
                old[0], old[1].split, upper, 0, point))
            found = same_piece.find(mark, *new)
            self.assertEqual((found.number, found.material, found.places), (there, 1, {1}))

    def test_what_is_far_from_the_click_is_not_it(self):
        new = lod((1, WALL, [((0, 6, 0), (4, 8, 4)), ((0, 8.01, 0), (4, 10, 4))]))
        self.assertIsNone(same_piece.find(click(*self.old, 0, WALL, (3.5, 1.5, 0.0)), *new))


class MovedTests(unittest.TestCase):
    """Two men of one mesh, made at the same place: only their joints tell them apart."""
    MAN = ((0, 0, 0), (0.1, 0.4, 0.08))
    STILL = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]

    @staticmethod
    def stands(x, z, yaw):
        cos, sin = math.cos(yaw), math.sin(yaw)
        return [cos, 0, -sin, 0, 0, 1.0, 0, 0, sin, 0, cos, 0, x, 2.0, z, 1.0]

    def view(self, bones, *materials):
        made, _explosion = lod((1, WALL, [GROUND]), *((own, "coat", [self.MAN]) for own in (2, 3)),
                               names=materials)
        corners = range(len(cube(*self.MAN)) * 3)       # of the wall and of each man
        made.skin, made.vertex_skin = object(), [
            ((joint, 0, 0, 0), (1.0, 0.0, 0.0, 0.0)) for joint in range(3) for _own in corners]
        return made, Explosion(model_parts.split(made, bones), LAYERS)

    def test_the_very_man_is_found_wherever_the_two_stand(self):
        now = [self.STILL, self.stands(1.0, 1.0, 0.4), self.stands(3.0, 2.0, 2.0)]
        later = [self.STILL, self.stands(3.0, 2.5, 1.0), self.stands(0.5, 3.0, -1.0)]
        old, new = self.view(now, WALL, "coat"), self.view(later, "coat", WALL)
        chest = 0.05, 0.3, 0.08         # as the file has it
        for joint, placement in ((1, 2), (2, 3)):
            man = now[joint]
            point = tuple(man[k] * chest[0] + man[4 + k] * chest[1] + man[8 + k] * chest[2]
                          + man[12 + k] for k in range(3))
            number = old[1].split.things.numbers[joint * len(cube(*self.MAN))]
            places, there = clicked_place.hit(old[0], old[1].split, number, 1, point, now)
            self.assertEqual(places, {placement})
            for one, other in zip(there, chest):
                self.assertAlmostEqual(one, other)
            found = same_piece.find(click(*old, number, "coat", point, now), *new)
            self.assertEqual((found.places, found.material), ({placement}, 0))
            self.assertEqual(found.number,
                             new[1].split.things.numbers[joint * len(cube(*self.MAN))])


class ChosenTests(unittest.TestCase):
    """Rows of the parts tree, and what a double click opened: no surface was clicked."""

    def test_a_floor_is_the_one_that_is_most_there(self):
        old = lod((1, WALL, [GROUND, UPPER, ((0, 4.02, 0), (4, 6, 4))]))
        new = lod((1, WALL, [((0, 0, 0), (4, 4, 4)), ((0, 4.02, 0), (4, 6.1, 4))]))
        for floor, there in ((0, 0), (1, 0), (2, 1)):
            mark = same_piece.mark(*old, (0, floor, None, None))
            found = same_piece.find(mark, *new)
            self.assertEqual((found.key, found.material), ((0, there, None, None), None))

    def test_a_whole_part_and_a_small_thing_are_found(self):
        yard = [((8, 0, 0), (12, 3, 4))]
        old, new = lod(*FINE, (3, WALL, yard)), lod((3, WALL, yard), *FINE)
        for box in (GROUND, yard[0]):
            part, = (part for part, own in enumerate(old[1].way.group.whole)
                     if own.low[0] == box[0][0])
            found = same_piece.find(same_piece.mark(*old, (part, None, None, None)), *new)
            self.assertEqual(found.key[1:], (None, None, None))
            self.assertEqual(new[1].way.group.whole[found.key[0]].low[0], box[0][0])
        lamp = key_of(*old, thing_at(old[1], LAMP))
        found = same_piece.find(same_piece.mark(*old, lamp), *new)
        self.assertEqual((found.number, found.material), (thing_at(new[1], LAMP), None))


class NameTests(unittest.TestCase):
    def test_a_model_without_a_cfg_is_one_part(self):
        old = lod((None, WALL, [GROUND, UPPER, LAMP]))
        new = lod((None, WALL, [LAMP, GROUND, UPPER]))
        for made, _explosion in (old, new):
            del made.part_runs, made.part_entries
        mark = click(*old, thing_at(old[1], LAMP), WALL, LAMP[0])
        self.assertEqual(same_piece.find(mark, *new).number, thing_at(new[1], LAMP))


if __name__ == "__main__":
    unittest.main()
