"""The sizes of the sun shadow's parts, asked for without waiting (gl_shadow_partitions)."""
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_shadow_partitions  # noqa: E402


class Reader:
    """gl_readback.Readback of a card that is *late* or not."""
    late, value = False, 0.0

    def __init__(self, *_shape):
        self.under_way = False

    def ask(self):
        self.under_way, self.own = True, Reader.value

    def answer(self):
        if Reader.late or not self.under_way:
            return None
        self.under_way = False
        return [self.own] * 4

    def forget(self):
        self.under_way = False


class MeasuredLaterTests(unittest.TestCase):
    def setUp(self):
        self.parts = gl_shadow_partitions.SunShadowParts.__new__(gl_shadow_partitions.SunShadowParts)
        self.parts.gl = mock.Mock()
        self.parts._readers, self.parts._known, self.parts._asked = {}, {}, {}
        self.parts._before = {}
        self.parts._shrink = mock.Mock()
        self.parts._shrunk = lambda _name, count: [(-1.0,) * 4] * count
        Reader.late, Reader.value = False, 0.0
        patch = mock.patch.object(gl_shadow_partitions.gl_readback, "Readback", Reader)
        patch.start()
        self.addCleanup(patch.stop)

    def measured(self, ends, later=True):
        return self.parts._measured("all", 2, ends, later)

    def test_a_new_view_waits_and_the_next_frames_have_the_last_answer_with_its_ends(self):
        self.assertEqual(self.measured("first", later=False), ([(-1.0,) * 4] * 2, "first"))
        Reader.value = 5.0
        self.assertEqual(self.measured("second")[1], "first")
        self.assertEqual(self.measured("third"), ([(5.0,) * 4] * 2, "second"))

    def test_nothing_more_is_asked_for_while_the_card_is_late(self):
        self.measured("first", later=False)
        self.measured("second")
        Reader.late = True
        self.assertEqual([self.measured(name)[1] for name in ("third", "fourth")], ["first"] * 2)
        self.assertEqual(self.parts._shrink.call_count, 1)
        Reader.late = False
        self.assertEqual(self.measured("fifth")[1], "second")

    def test_what_grows_is_taken_further_and_what_shrinks_is_not(self):
        self.parts._before["all"] = [(1.0, 5.0, 1.0e30)]
        grown, shrunk, nothing = self.parts._on("all", [(0.5, 6.0, 3.0)])[0]
        self.assertEqual((shrunk, nothing), (6.0, 3.0))
        self.assertEqual(grown, 0.5 - 0.5 * gl_shadow_partitions.AHEAD)

    def test_a_part_that_moves_gets_a_little_room_and_an_empty_one_stays_empty(self):
        parts, slack = gl_shadow_partitions.PARTS, gl_shadow_partitions.SLACK
        found = self.parts._wider([(0.0,)] + [(1.0e30,)] * (parts - 1)
                                  + [(-100.0,)] + [(1.0e30,)] * (parts - 1))
        self.assertAlmostEqual(found[0][0], -100.0 * slack)
        self.assertAlmostEqual(found[parts][0], -100.0 - 100.0 * slack)
        self.assertEqual(found[1], (1.0e30,))
        self.assertEqual(self.parts._on("other", [(0.5,)]), [(0.5,)])

    def test_the_first_answer_after_a_wait_has_nothing_before_it(self):
        self.measured("first", later=False)
        self.measured("second")
        self.measured("third")
        self.assertEqual(self.parts._before["all"], [(-1.0,) * 4] * 2)
        self.measured("turned", later=False)
        self.assertEqual(self.parts._before, {})

    def test_only_a_small_step_of_the_camera_need_not_wait(self):
        import gl_viewer
        seen = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        frame = mock.Mock(count=2, splits=(10.0, 100.0))
        here = (0.0, 0.0, 0.0), (0.0, 0.0, 1.0), 2, "light"
        self.assertFalse(seen._moved_little(here, frame))
        seen._sun_from = here
        for other, little in ((here, True), (((1.0, 0.0, 0.0), *here[1:]), True),
                              (((9.0, 0.0, 0.0), *here[1:]), False),
                              ((here[0], (0.0, 0.6, 0.8), *here[2:]), False),
                              ((*here[:2], 3, "light"), False)):
            self.assertEqual(seen._moved_little(other, frame), little)
        self.assertFalse(seen._moved_little(here, None))

    def test_what_was_asked_for_another_view_is_forgotten(self):
        self.measured("first", later=False)
        self.measured("second")
        self.measured("turned", later=False)
        self.assertEqual(self.measured("still")[1], "turned")


if __name__ == "__main__":
    unittest.main()
