"""Shared corners: which corner each names, and what the card is told."""
import ctypes
import random
import sys
import unittest
from array import array
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import figure_steps  # noqa: E402
import gl_corners  # noqa: E402
import rust_library  # noqa: E402

SECTION = gl_corners.SECTION


def by_hand(count, streams):
    """The same, plainly: first corner of its section with the same bytes."""
    rows = [memoryview(own).cast("B") for own in streams]
    known, first = {}, []
    for corner in range(count):
        key = corner // SECTION, *(bytes(own[corner * len(own) // count:
                                            (corner + 1) * len(own) // count]) for own in rows)
        first.append(known.setdefault(key, corner))
    return first


class Card:
    """Remembers what is in its buffers."""

    def __init__(self):
        self.buffers, self.bound, self.targets = {}, {}, []

    def glGenBuffers(self, _count, handle):
        handle._obj.value = 5

    def glBindBuffer(self, target, buffer):
        self.bound[target] = buffer
        self.targets.append(target)

    def glBufferData(self, target, size, pointer, _usage):
        self.buffers[self.bound[target]] = bytearray(ctypes.string_at(pointer, size))

    def glBufferSubData(self, target, at, size, pointer):
        self.buffers[self.bound[target]][at:at + size] = ctypes.string_at(pointer, size)

    def list(self):
        return list(memoryview(self.buffers[5]).cast("I"))


class FirstLikeTests(unittest.TestCase):
    @unittest.skipIf(rust_library.load("picture", figure_steps.VERSION) is None, "not built")
    def test_the_library_finds_the_same_as_a_plain_search(self):
        chance = random.Random(4)
        count = SECTION + 900
        places = array("f", [chance.randrange(40) for _corner in range(count * 2)])
        shares = array("f", [chance.randrange(3) for _corner in range(count)])
        found = gl_corners.first_like(count, (places, None, shares))
        self.assertEqual(list(found), by_hand(count, (places, shares)))
        self.assertLess(len(set(found)), count)

    def test_without_it_every_corner_names_itself(self):
        with mock.patch.object(rust_library, "load", lambda *_args: None):
            self.assertEqual(list(gl_corners.first_like(4, (array("f", [1.0] * 4),))),
                             [0, 1, 2, 3])

    def test_a_buffer_of_another_length_is_not_compared(self):
        self.assertEqual(list(gl_corners.first_like(4, (array("f", [1.0] * 5),))), [0, 1, 2, 3])


class CornersTests(unittest.TestCase):
    def setUp(self):
        self.gl, self.corners = Card(), gl_corners.Corners()

    @unittest.skipIf(rust_library.load("picture", figure_steps.VERSION) is None, "not built")
    def test_corners_of_two_pieces_are_no_longer_one(self):
        self.corners.upload(self.gl, array("I", [0, 0, 2, 0]))
        self.corners.divide(self.gl, array("f", [1, 1, 1, 2]))
        self.assertEqual(self.gl.list(), [0, 0, 2, 3])
        self.corners.divide(self.gl, array("f", [1, 1, 1, 1]))      # other pieces: from anew
        self.assertEqual(self.gl.list(), [0, 0, 2, 0])

    def test_nobody_names_a_corner_that_moves_by_itself(self):
        count = SECTION + 6
        first = array("I", [corner // SECTION * SECTION for corner in range(count)])
        self.corners.upload(self.gl, first)
        self.corners.loosen(self.gl, 6, 3)
        told = self.gl.list()
        self.assertEqual(told[:6], [0] * 6)
        self.assertEqual(told[6:SECTION], list(range(6, SECTION)))
        self.assertEqual(told[SECTION:], [SECTION] * 6)

    def test_it_is_told_once_and_not_through_a_vertex_array(self):
        self.corners.upload(self.gl, array("I", [0] * 9))
        self.gl.targets.clear()
        self.corners.loosen(self.gl, 3, 3)
        self.corners.loosen(self.gl, 3, 3)
        self.assertEqual(self.gl.targets, [gl_corners.GL_COPY_WRITE_BUFFER] * 2)


if __name__ == "__main__":
    unittest.main()
