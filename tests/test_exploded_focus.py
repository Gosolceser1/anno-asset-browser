"""Hiding, showing alone and going from part to part in the exploded view."""
import sys
import unittest
from dataclasses import replace
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import exploded_focus
import exploded_motion
import gl_exploded
import model_parts
import slice_plane
import small_things
import thing_tracker
from exploded_layout import LAYERS, OUTWARD, Box, box_around
from exploded_motion import Explosion
from test_exploded_view import model

HOUSE = [((0, 0, 0), (4, 2, 4)), ((0, 2.01, 0), (4, 4, 4)), ((0, 4.02, 0), (4, 6, 4))]


def opened(direction=LAYERS, *others):
    made = Explosion(model_parts.split(model((1, 7, HOUSE), *others)), direction)
    made.open_to(1.0, at_once=True)
    return made


class Tool:
    """What exploded_focus uses of an ExplodedTool."""

    def __init__(self, explosion, clicked=None):
        self.viewer = SimpleNamespace(
            explosion=explosion, show_exploded=SimpleNamespace(get=lambda: True),
            _flash_hint=lambda _text: None)
        self.labels = SimpleNamespace(title=str)
        self._clicked, self.clicked_thing = clicked, None

    def chosen_pieces(self):
        return self._clicked and frozenset(self.viewer.explosion.pieces_of(*self._clicked))

    def let_go(self):
        self._clicked = None

    def open_there(self, *place):
        self.viewer.explosion.open_alone(*place)

    def _draw(self):
        pass


class HideTests(unittest.TestCase):
    def test_only_the_clicked_floor_goes_and_all_comes_back(self):
        house = opened()
        tool, version = Tool(house, (0, 1)), house.version
        self.assertTrue(exploded_focus.hide_clicked(tool))
        self.assertGreater(house.version, version)
        self.assertEqual([share == 1.0 for share in house.faded], [False, True, False])
        self.assertEqual({key for key, _box in house.named_boxes()}, {(0, 0), (0, 2)})
        exploded_focus.show_hidden(tool)
        self.assertEqual(house.faded, [0.0] * 3)

    def test_without_a_click_the_key_is_for_the_material(self):
        self.assertFalse(exploded_focus.hide_clicked(Tool(opened())))

    def test_the_card_leaves_out_what_is_hidden_also_when_nothing_is_apart(self):
        house = Explosion(model_parts.split(model((1, 7, HOUSE))), LAYERS)
        moves = gl_exploded.PieceMoves(None)
        moves._moves = house
        self.assertFalse(moves.moved)
        house.hide({1})
        self.assertTrue(moves.moved)
        self.assertEqual(gl_exploded._texels(house, 0)[8 * 2 + 3], 1.0)

    def test_no_smoke_from_a_chimney_that_does_not_show(self):
        house, smoke = opened(), {"pos": (2, 5.9, 2)}
        self.assertIsNotNone(house.carry_effect(smoke, smoke["pos"]))
        self.assertEqual(len(house.carried([smoke])), 1)
        house.hide({house.split.piece_at(smoke["pos"], None)})
        self.assertIsNone(house.carry_effect(smoke, smoke["pos"]))
        self.assertEqual(house.carried([smoke]), [])
        cut = slice_plane.carrying(SimpleNamespace(left=lambda _at: 1.0), house.carry_effect)
        self.assertIsNone(cut(smoke, smoke["pos"]))

    def test_smoke_belongs_to_the_roof_under_it_not_to_the_one_beside(self):
        place = opened(LAYERS, (2, 8, [((4.3, 0, 0), (8.3, 5.6, 4))]))
        low, high = (place.split.piece_at((4.35, 5.99, 2), None, rises) for rises in (False, True))
        self.assertEqual(place.place_of(low)[0], 0)     # nearer, but beside
        self.assertEqual(place.place_of(high)[0], 1)


class StepTests(unittest.TestCase):
    def test_floors_are_gone_through_upwards_and_round(self):
        house = opened()
        tool, seen = Tool(house), []
        for by in (1, 1, 1, 1, -1):
            self.assertTrue(exploded_focus.step(tool, by))
            seen.append(house.unit)
        self.assertEqual(seen, [0, 1, 2, 0, 2])

    def test_down_begins_at_the_top_and_leaves_out_what_is_hidden(self):
        house = opened()
        tool, seen = Tool(house), []
        house.hide({house.pieces_of(0, 1)[0]})
        for _time in range(3):
            exploded_focus.step(tool, -1)
            seen.append(house.unit)
        self.assertEqual(seen, [2, 0, 2])

    def test_parts_of_a_place_come_whole(self):
        shed = [((20, 0, 0), (24, 3, 4))]
        place = opened(OUTWARD, (2, 8, shed))
        tool, seen = Tool(place), []
        for _time in range(3):
            exploded_focus.step(tool, 1)
            seen.append((place.part, place.unit))
        self.assertEqual(seen, [(0, None), (1, None), (0, None)])

    def test_one_piece_has_no_next(self):
        alone = Explosion(model_parts.split(model((1, 7, HOUSE[:1]))), LAYERS)
        self.assertFalse(exploded_focus.step(Tool(alone), 1))


class LookTests(unittest.TestCase):
    def settled(self, house):
        for moment in range(400):
            house.step(moment * 0.05)
        return box_around(house.arranged_boxes())

    def test_the_camera_goes_to_what_is_alone_and_back(self):
        house = opened()
        whole = self.settled(house)
        house.open_alone(0, 2)
        self.assertEqual(box_around(house.arranged_boxes()), whole)     # it glides there
        self.assertEqual(house.looks_close, 0.0)
        near = self.settled(house)
        self.assertEqual(house.looks_close, 1.0)
        self.assertLess(near.diagonal, whole.diagonal)
        self.assertAlmostEqual(near.middle[1], house.split.boxes[2].middle[1])
        house.open_alone(None)
        self.assertEqual(house.looks_close, 1.0)
        self.assertEqual(self.settled(house), whole)
        self.assertEqual(house.looks_close, 0.0)

    def test_a_tiny_thing_is_shown_with_its_surroundings(self):
        house = opened()
        house.open_alone(0, 2)
        small = exploded_motion.LEAST_LOOK * house._home.diagonal
        house._home = SimpleNamespace(diagonal=1000.0, low=house._home.low, high=house._home.high)
        self.assertAlmostEqual(house._box_alone().diagonal, 1000.0 * exploded_motion.CLOSEST_LOOK)
        self.assertLess(small, 1000.0)

    def test_the_camera_looks_where_a_thing_stands_once_it_came_off(self):
        house = opened()
        roof = house.split.boxes[2]
        house.split = SimpleNamespace(things=SimpleNamespace(box_of=lambda _thing: roof))
        house.part, house.shown_things, house._off = 0, frozenset((9,)), {9: (0.0, 50.0, 0.0)}
        self.assertAlmostEqual(house._box_alone().middle[1],
                               roof.middle[1] + 50.0)


class FollowTests(unittest.TestCase):
    def test_the_next_thing_alone_is_drawn_although_nothing_moves(self):
        house, man = opened(), Box((1.0, 0.0, 1.0), (1.2, 0.5, 1.2))
        house.split = replace(house.split, things=small_things.Things([], 9, [0, 0], [man, man]))
        house.open_alone(0, 0, None, 9)
        drawn = house.version
        house.open_alone(0, 0, None, 10)
        self.assertGreater(house.version, drawn)

    def test_a_thing_alone_on_a_floor_of_several_pieces_has_no_lines(self):
        house = opened()
        group = house.way.group
        group.units[0][:] = [[0, 1], [2]]
        house.open_alone(0, 0, 1)
        self.assertEqual(house.guides(), [])

    def test_a_tiny_thing_is_seen_from_closer(self):
        house = opened()
        home = house._home.diagonal

        def looks(size):
            box = Box((0.0,) * 3, (size * home / 3 ** 0.5,) * 3)
            house.split = SimpleNamespace(things=SimpleNamespace(box_of=lambda _thing: box))
            house.part, house.shown_things, house._off = 0, frozenset((9,)), {}
            return house._box_alone().diagonal / home
        for size, wanted in ((0.001, 0.04), (0.03, 0.09), (0.1, 0.2), (0.5, 0.5)):
            self.assertAlmostEqual(looks(size), wanted)

    def test_the_camera_goes_after_a_man_but_not_for_every_step(self):
        house, man = opened(), Box((1.0, 0.0, 1.0), (1.2, 0.5, 1.2))
        house.split = replace(house.split, things=small_things.Things([], 9, [0], [man]))
        house.open_alone(0, 0, None, 9)
        looks = house._looks_at
        self.assertFalse(house.follow({9: man.at((0.01, 0.0, 0.0))}))
        self.assertEqual(house._looks_at, looks)
        self.assertTrue(house.follow({9: man.at((50.0, 0.0, 0.0))}))
        self.assertLess(abs(house._looks_at.middle[0] - looks.middle[0] - 50.0), looks.diagonal)
        self.assertAlmostEqual(house._looks_at.diagonal, looks.diagonal)
        (_key, named), = house.named_boxes()
        self.assertAlmostEqual(named.middle[0], 51.1)

    def test_a_man_is_where_his_joints_have_him(self):
        made = model((1, 7, HOUSE))
        count, still = len(made.triangles), ((0,), (1.0,))
        made.vertex_skin = [still] * 3 * count
        things = SimpleNamespace(triangles_of=lambda _thing: range(count))
        there = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 7.0, 0, 0, 1.0]
        tracker = thing_tracker.ThingTracker(made, things)
        self.assertEqual(tracker.boxes({3}, [there])[3].low, (7.0, 0.0, 0.0))
        self.assertEqual(tracker.boxes({3}, None), {})


if __name__ == "__main__":
    unittest.main()
