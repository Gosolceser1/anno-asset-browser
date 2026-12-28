"""The names beside an open view stand where exploded_labels puts them without rust/crowd."""
import math
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import exploded_labels  # noqa: E402
import label_places  # noqa: E402
import slice_plane  # noqa: E402
from exploded_layout import LAYERS, OUTWARD, Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from tests.test_moving_pieces import house  # noqa: E402

SIZE = 900, 500


def camera(yaw):
    """The projection and view of a camera at *yaw* that sees all of the house."""
    near, far, wide = 0.1, 500.0, 2.0
    projection = [wide * SIZE[1] / SIZE[0], 0.0, 0.0, 0.0, 0.0, wide, 0.0, 0.0, 0.0, 0.0,
                  (far + near) / (near - far), -1.0, 0.0, 0.0, 2 * far * near / (near - far), 0.0]
    across, along = math.cos(yaw), math.sin(yaw)
    return projection, [across, 0.0, along, 0.0, 0.0, 1.0, 0.0, 0.0, -along, 0.0, across, 0.0,
                        0.0, -10.0, -60.0, 1.0], 1.0


class Labels(exploded_labels.PartLabels):
    """With the names of the parts, but without their pictures."""
    def _tag(self, text, bright=False):
        size = 20 + 8 * len(text), 22
        return SimpleNamespace(text=text, size=size, width=size[0], height=size[1])

    def _title_look(self):
        return ()

    def _text(self, _explosion, key):
        return "sign" if key[1] is None else f"floor {key[1]}"

    def title_of_small(self, thing, _material=None):
        return f"thing {thing}"

    def land_of(self, _explosion, _part):
        return None


@unittest.skipIf(label_places.made() is None, "rust/crowd is not built")
class LabelPlacesTests(unittest.TestCase):
    def setUp(self):
        self.split = house()
        self.explosion = Explosion(self.split, LAYERS)
        self.camera, self.now = camera(0.3), 10.0
        viewer = SimpleNamespace(
            explosion=self.explosion, _gl=SimpleNamespace(_camera=lambda _viewer: self.camera),
            canvas=SimpleNamespace(winfo_width=lambda: SIZE[0], winfo_height=lambda: SIZE[1]))
        self.both = Labels(viewer, None), Labels(viewer, None)
        self.both[0]._places = None
        points = [[box.middle, box.low] for box in self.split.boxes]
        for labels in self.both:
            labels._names = SimpleNamespace(points=points)
        self.explosion.open_to(1.0)

    def pictures(self, count, *given, turns=0.02):
        """Both find the same in so many pictures; how many names there were in the last."""
        for number in range(count):
            self.now += 0.02
            self.camera = camera(0.3 + turns * number)
            self.explosion.step(self.now)
            with mock.patch.object(exploded_labels.time, "perf_counter", lambda: self.now):
                python, rust = (labels.arrange(True, *given) for labels in self.both)
            python_tags, rust_tags = (
                [(tag.text, at) for tag, at in labels.tags()] for labels in self.both)
            self.assertEqual(python_tags, rust_tags)
            self.assertEqual(self.both[0].moving, self.both[1].moving)
            self.assertEqual(len(python), len(rust))
            for ours, theirs in zip(python, rust):
                for one, other in zip(ours, theirs):
                    self.assertLess(math.dist(one, other), 1e-9)
        return len(python_tags)

    def test_while_it_opens_and_the_camera_turns(self):
        self.assertGreater(self.pictures(150), 2)

    def test_another_way_to_open_and_one_part_alone(self):
        self.pictures(100)
        self.explosion.turn_to(OUTWARD, 0.3)
        self.pictures(60)
        self.explosion.open_alone(0, 1)
        self.assertGreater(self.pictures(60), 0)
        self.explosion.open_alone(None)
        self.explosion.hide([0])
        self.pictures(60, (300, 200), [(0, 2)])

    def test_what_a_cut_leaves_and_a_small_thing_alone(self):
        cut = slice_plane.Plane(0.0, -1.0, 0.0, 7.0)
        self.assertGreater(self.pictures(100, (0, 0), (), cut), 0)
        self.explosion.open_alone(0, 0, None, len(self.split.boxes))
        self.assertTrue(self.explosion.shown_things)
        self.assertEqual(self.pictures(40), 1)

    def test_a_small_thing_under_the_mouse_has_its_name_above_it(self):
        self.pictures(50)
        self.assertGreater(self.pictures(5, (0, 0), (), None, {len(self.split.boxes): None}), 1)

    def test_nothing_is_named_behind_the_camera(self):
        self.pictures(50)
        self.camera = camera(0.3)
        self.camera[1][14] = 60.0
        self.assertEqual([labels.arrange(True) for labels in self.both], [[], []])
        self.assertFalse(self.both[1].named())

    def test_equally_large_parts_keep_the_order_of_their_numbers(self):
        boxes = [Box((x / 10, 0.1, 0.0), (x / 10 + 0.3, 0.4, 1.0)) for x in range(6)]
        with mock.patch.object(Explosion, "box_of", lambda _self, part, *_rest: boxes[part]), \
                mock.patch.object(Explosion, "named_keys", lambda _self: [
                    (part, None) for part in range(6)]):
            self.assertEqual([key[0] for key, _box in self.explosion.named_boxes()],
                             [*range(6)])


if __name__ == "__main__":
    unittest.main()
