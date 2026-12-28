"""A building opens once most of its people have faded in."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import crowd_start  # noqa: E402


def comes_at(second):
    return SimpleNamespace(moment=lambda at: (1.0 if at >= second else 0.0, None))


class CrowdStartTests(unittest.TestCase):
    def test_it_waits_for_most_people_not_for_the_last(self):
        crowd = [comes_at(number % 9) for number in range(99)] + [comes_at(50)]
        self.assertEqual(crowd_start.seconds(crowd), 8.0)

    def test_people_who_fade_out_at_the_start_do_not_count(self):
        leaving = SimpleNamespace(moment=lambda at: (0.0 if 0 < at < 7 else 1.0, None))
        self.assertEqual(crowd_start.seconds([leaving] * 5), 7.0)

    def test_without_people_it_opens_at_once(self):
        self.assertEqual(crowd_start.seconds([]), 0.0)
        self.assertEqual(crowd_start.of(SimpleNamespace()), 0.0)

    def test_people_and_walkers_count_and_it_is_found_once(self):
        model = SimpleNamespace(_feedback_parts=[(0, comes_at(3), (), (), {})],
                                _feedback_walkers=[(0, comes_at(5), None, None), (1, None, 0, 0)])
        self.assertEqual(crowd_start.of(model), 5.0)
        model._feedback_parts = None
        self.assertEqual(crowd_start.of(model), 5.0)


if __name__ == "__main__":
    unittest.main()
