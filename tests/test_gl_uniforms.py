"""app/gl_uniforms.py: uniforms that are already right are not sent again."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import gl_uniforms  # noqa: E402


class SentTests(unittest.TestCase):
    def test_only_what_changes_is_sent_and_each_program_has_its_own(self):
        sent, calls = gl_uniforms.Sent(), []
        one, two = {"u_size": 3}, {"u_size": 5}

        def send(*values):
            calls.append(values)
        for loc, value in ((one, 1.0), (one, 1.0), (two, 1.0), (one, 2.0), (two, 1.0)):
            sent.to(loc)("u_size", send, value)
        self.assertEqual(calls, [(3, 1.0), (5, 1.0), (3, 2.0)])


if __name__ == "__main__":
    unittest.main()
