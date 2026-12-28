"""The rows of the pieces that rust/crowd writes are those that Python writes."""
import os
import sys
import unittest
from array import array
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import exploded_shows  # noqa: E402
import gl_exploded  # noqa: E402
import piece_rows  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402
from small_things import Things  # noqa: E402

# A plate, a house whose wall (1) is cut into the stories 3 and 4, a sign, two small things.
BOXES = [Box((-9, 0, -9), (9, 0.2, 9)), Box((-4, 0.2, -4), (4, 12, 4)),
         Box((5, 0.2, 0), (9, 6, 0.4)), Box((-4, 0.2, -4), (4, 6, 4)), Box((-4, 6, -4), (4, 12, 4))]
SMALL = [Box((8.4, 5, 0.4), (8.7, 5.5, 0.7)), Box((3.9, 9, 0), (4.2, 9.5, 0.3))]
LAMP = 5


def explosion():
    things = Things(array("H", [0, 1, 2, LAMP, LAMP + 1]), LAMP, [2, 4], SMALL)
    return Explosion(Split(array("H", [0, 1, 2, 2, 1]), [[0], [1, 2, 3, 4]], BOXES, [],
                           stories={1: ((6.0,), (3, 4))}, things=things))


@unittest.skipIf(piece_rows.compiled() is None, "rust/crowd is not built")
class RowsTests(unittest.TestCase):
    def setUp(self):
        self.moves = gl_exploded.PieceMoves(None)

    def same(self, own):
        """Both write the same rows; how many drawings there are."""
        count = gl_exploded._most(own.split, own.shards)
        got = self.moves._texels = self.moves._from_rust(own, count, self.moves._texels)
        self.assertEqual(len(got), count)
        for story, texels in enumerate(got):
            self.assertEqual(texels, gl_exploded._texels(own, story))
        return count

    def play(self, name):
        own = explosion()
        own.assemble(exploded_shows.flight_of(own.split, name, frozenset(), 30.0, (0.0, 1.0)))
        self.assertTrue(own.shards.cells)
        broken = 0
        for step in range(int(20 * own.flight.seconds) + 5):
            own.step(step / 20)
            broken += bool(own.shards and own.shards.poses)
            self.same(own)
        self.assertTrue(broken)

    def test_in_every_picture_of_an_effect(self):
        for name in ("Blown up", "Collapsing into a heap", "Felled like a tree",
                     assembly.MIDDLE_OUT):
            with self.subTest(name):
                self.play(name)     # with the same PieceMoves: each begins as another ends

    def test_what_is_hidden_alone_or_moved_by_itself(self):
        own = explosion()
        own.open_to(1.0, at_once=True)
        own.step(1.0)
        self.assertEqual(self.same(own), 2)
        own.hidden, own.shown_things = {2, LAMP, 99}, frozenset({LAMP, LAMP + 1})
        own.things_moved = {LAMP + 1: (0.1, 0.2, 0.3), 2: (1.0, 1.0, 1.0)}
        own.things_faded = {LAMP + 1: 0.7}
        self.same(own)

    def test_what_does_not_fit_is_left_to_python(self):
        own = explosion()
        own.step(1.0)
        own.faded = own.faded[:-1]
        self.assertEqual(self.moves._from_rust(own, 2, []), [])

    def test_without_the_library_python_writes_them(self):
        own = explosion()
        own.open_to(1.0, at_once=True)
        own.step(1.0)
        want = [bytes(texels) for texels in self.moves._all_texels(own)]
        with mock.patch.object(piece_rows, "compiled", return_value=None):
            self.assertEqual([bytes(texels) for texels in
                              gl_exploded.PieceMoves(None)._all_texels(own)], want)


if __name__ == "__main__":
    unittest.main()
