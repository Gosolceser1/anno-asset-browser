"""The line of times over the 3D picture."""
import ast
import os
import sys
import unittest
from collections import Counter
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import speed_line  # noqa: E402


class Counts:
    """The count of one library."""

    def __init__(self):
        self.spent, self.counts = 0, False

    def __call__(self, counts):
        self.counts = counts
        return self.spent


class LineTests(unittest.TestCase):
    def setUp(self):
        self.now, self.worked = 100.0, 50.0
        self.load = mock.Mock(**{"shares.return_value": {"3D": 0.25}})
        for owner, name, value in (
                (speed_line.thread_watch, "Worked", lambda: lambda: self.worked),
                (speed_line.card_load, "CardLoad", lambda: self.load)):
            patched = mock.patch.object(owner, name, value)
            patched.start()
            self.addCleanup(patched.stop)
        self.line = speed_line.SpeedLine(SimpleNamespace(), clock=lambda: self.now)
        self.people = Counts()
        self.line._rust._calls = lambda: {"picture": self.people}

    def draw(self, pictures, every=0.01):
        for _picture in range(pictures):
            self.now += every
            self.worked += 0.004
            self.people.spent += 200_000
            self.line.picture()

    def test_switched_off_it_does_nothing(self):
        self.draw(200)
        self.assertEqual(self.line.tags(800), [])
        self.assertFalse(self.people.counts)
        self.load.shares.assert_not_called()

    def test_it_tells_what_one_picture_takes(self):
        self.line.switch(True)
        self.assertEqual(self.line.text, speed_line.NOTHING_YET)
        self.draw(51)
        self.assertEqual(self.line.text, "100 pictures a second  ·  one every 10.0 ms  ·  "
                         "Python 4.0 ms  ·  card 2.5 ms  ·  Rust: people 0.20 ms")

    def test_a_rest_is_no_slow_picture(self):
        self.line.switch(True)
        self.draw(51)
        self.now += 20.0
        self.draw(52)
        self.assertTrue(self.line.text.startswith("100 pictures a second"))

    def test_a_saved_picture_is_without_it(self):
        viewer = SimpleNamespace(speed_line=self.line, render=mock.Mock())
        self.assertEqual(speed_line.without(viewer, lambda: "as it is"), "as it is")
        viewer.render.assert_not_called()
        self.line.switch(True)
        self.assertEqual(speed_line.without(viewer, lambda: self.line.tags(800)), [])
        self.assertEqual(viewer.render.call_count, 2)
        self.assertFalse(self.line._away)

    def test_it_stops_the_counting(self):
        self.line.switch(True)
        self.assertTrue(self.people.counts)
        self.line.switch(False)
        self.assertFalse(self.people.counts)
        self.load.close.assert_called_once_with()

    def test_without_rust_or_the_count_of_windows_it_says_so(self):
        self.assertEqual(speed_line.told(0.02, 0.01, None, {}),
                         "50 pictures a second  ·  one every 20.0 ms  ·  Python 10.0 ms  ·  "
                         "Rust: not in use")

    def test_the_libraries_that_are_not_in_use_are_not_loaded(self):
        self.assertEqual(speed_line.RustTimes("no such folder").take(), {})

    def test_no_method_of_the_view_is_written_twice(self):
        """The second would silently take the place of the first."""
        path = os.path.join(os.path.dirname(speed_line.__file__), "mesh_viewer.py")
        with open(path, encoding="utf-8") as source:
            tree = ast.parse(source.read())
        view = next(one for one in tree.body
                    if isinstance(one, ast.ClassDef) and one.name == "MeshViewer")
        names = Counter(one.name for one in view.body
                        if isinstance(one, ast.FunctionDef) and not one.decorator_list)
        self.assertEqual([name for name, times in names.items() if times > 1], [])


if __name__ == "__main__":
    unittest.main()
