"""The keys Anno 117 makes of a clip (clip_resample_117)."""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import clip_resample_117  # noqa: E402
from rdm_animation import AnimationRecord, AnimationTrack, RdmAnimation  # noqa: E402

STEP = 100


def about_z(degrees, sign=1.0):
    half = math.radians(degrees) / 2.0
    return (0.0, 0.0, sign * math.sin(half), sign * math.cos(half))


def clip(times, rotations, places):
    track = AnimationTrack("bone", list(times), list(rotations),
                           [(place, 0.0, 0.0) for place in places])
    return RdmAnimation(times[-1], 30, [track], "body",
                        [AnimationRecord("body", times[-1], 30, [track])])


class ClipResample117Tests(unittest.TestCase):
    def played(self, source):
        return clip_resample_117.resampled(source, STEP)

    def test_keys_lie_one_step_apart_and_cover_the_clip(self):
        new = self.played(clip([0.0, 0.25], [about_z(0), about_z(0)], [0.0, 1.0]))
        self.assertEqual(new.tracks[0].times, [0.0, 0.1, 0.2, 0.3])
        self.assertEqual(new.duration, 0.25)
        self.assertIs(new.records[0].tracks[0], new.tracks[0])

    def test_the_clip_still_ends_on_its_own_last_key(self):
        source = clip([0.0, 0.22, 0.25], [about_z(0), about_z(10), about_z(40)], [0.0, 1.0, 5.0])
        new = self.played(source)
        (_x, _y, z, w), move = new.sample_track(new.tracks[0], 0.25)
        self.assertAlmostEqual(move[0], 5.0, places=2)
        # The new key is made a unit again, so a fast turn ends a little off, as in the game.
        self.assertAlmostEqual(math.degrees(2.0 * math.atan2(abs(z), abs(w))), 40.0, delta=1.5)

    def test_a_movement_between_two_steps_is_lost(self):
        source = clip([0.0, 0.1, 0.15, 0.2], [about_z(0)] * 4, [0.0, 0.0, 8.0, 0.0])
        self.assertEqual(self.played(source).sample_track(
            self.played(source).tracks[0], 0.15)[1][0], 0.0)

    def test_shipped_sign_changes_turn_the_short_way(self):
        source = clip([0.0, 0.1, 0.2], [about_z(0), about_z(10, -1.0), about_z(20)], [0.0] * 3)
        new = self.played(source)
        for seconds, wanted in ((0.05, 5.0), (0.15, 15.0)):
            (_x, _y, z, w), _move = new.sample_track(new.tracks[0], seconds)
            self.assertAlmostEqual(math.degrees(2.0 * math.atan2(abs(z), abs(w))), wanted, places=1)

    def test_new_keys_are_mixed_as_they_are(self):
        # More than half a turn between two steps: the shader does not look for the short way.
        source = clip([0.0, 0.05, 0.1], [about_z(0), about_z(100), about_z(200)], [0.0] * 3)
        new = self.played(source)
        (_x, _y, z, w), _move = new.sample_track(new.tracks[0], 0.05)
        self.assertAlmostEqual(math.degrees(2.0 * math.atan2(abs(z), abs(w))), 100.0, places=1)

    def test_nothing_is_changed_without_the_engines_step(self):
        source = clip([0.0, 0.25], [about_z(0), about_z(0)], [0.0, 1.0])
        self.assertIs(clip_resample_117.resampled(source, None), source)


if __name__ == "__main__":
    unittest.main()
