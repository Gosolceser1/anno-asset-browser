"""The per-frame bone pose fast paths give the same pose as the plain math.

Measured on a 19-resident package (largegroup.cfg, 826 bones): the pose took
23.8 ms per frame with ``sum()``-generator matrix products; the unrolled
products, the cached still-part pose and the written-out slerp take 2.4 ms.
"""
import math
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import rdm_animation  # noqa: E402
import rdm_skin  # noqa: E402


def reference_mul(a, b):
    return [math.fsum(a[k * 4 + r] * b[c * 4 + k] for k in range(4))
            for c in range(4) for r in range(4)]


class MatMulTests(unittest.TestCase):
    def test_matches_the_reference_product(self):
        rng = random.Random(7)
        for _ in range(200):
            a = [rng.uniform(-3, 3) for _ in range(16)]
            b = [rng.uniform(-3, 3) for _ in range(16)]
            for got, want in zip(rdm_skin.mat_mul(a, b), reference_mul(a, b)):
                self.assertAlmostEqual(got, want, delta=1e-12)


class TrsMatrixTests(unittest.TestCase):
    def test_uneven_scale_on_a_rotated_node_is_t_r_s(self):
        # glTF node order: M = T * R * S. Rows scaled gave S * R instead.
        half = math.sqrt(0.5)
        rotation = (0.0, 0.0, half, half)  # 90 degrees about Z
        scale = (2.0, 3.0, 4.0)
        want = reference_mul(
            reference_mul(rdm_skin.mat_translation(1.0, 2.0, 3.0),
                          rdm_skin.quat_to_matrix(rotation)),
            [2.0, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, 4.0, 0, 0, 0, 0, 1.0])
        got = rdm_skin.trs_matrix((1.0, 2.0, 3.0), rotation, scale)
        for g, w in zip(got, want):
            self.assertAlmostEqual(g, w, places=12)
        # The local X axis (column 0) turns onto +Y and keeps its scale 2.
        self.assertAlmostEqual(got[1], 2.0, places=12)


class StillPartTests(unittest.TestCase):
    def _rig(self):
        rest = [rdm_skin.mat_translation(0, 1, 0), rdm_skin.mat_translation(0, 0, 2)]
        inverse = [rdm_skin.mat_translation(0, -1, 0), rdm_skin.mat_translation(0, -1, -2)]
        return rdm_skin.SkinRig(["root", "tip"], [-1, 0], rest, inverse)

    def test_bind_pose_is_computed_once_and_unchanged(self):
        rig = self._rig()
        first = rig.sample(None, 0.0)
        self.assertEqual(first, self._rig().sample(None, 0.0))
        first.append("caller's own list")
        self.assertEqual(rig.sample(None, 5.0), self._rig().sample(None, 0.0))


class SampleTrackTests(unittest.TestCase):
    def test_slerp_and_lerp_match_the_reference(self):
        half = math.sqrt(0.5)
        track = rdm_animation.AnimationTrack(
            "bone", [0.0, 1.0], [(0.0, 0.0, 0.0, 1.0), (0.0, half, 0.0, half)],
            [(0.0, 0.0, 0.0), (2.0, 4.0, -6.0)])
        clip = rdm_animation.RdmAnimation(1.0, 30, [track])
        rotation, translation = clip.sample_track(track, 0.5)
        # Stored keys have w negated by the sampler (0x142399210), so the
        # stored +90 degree key plays as -90: halfway is -22.5 about Y.
        angle = math.radians(22.5)
        for got, want in zip(rotation, (0.0, math.sin(angle), 0.0, -math.cos(angle))):
            self.assertAlmostEqual(got, want, places=12)
        self.assertEqual(translation, (1.0, 2.0, -3.0))

    def test_opposite_hemisphere_key_takes_the_short_way(self):
        track = rdm_animation.AnimationTrack(
            "bone", [0.0, 1.0], [(0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0, -1.0)],
            [(0.0, 0.0, 0.0), (0.0, 0.0, 0.0)])
        clip = rdm_animation.RdmAnimation(1.0, 30, [track])
        rotation, _translation = clip.sample_track(track, 0.5)
        self.assertEqual(tuple(map(abs, rotation)), (0.0, 0.0, 0.0, 1.0))


if __name__ == "__main__":
    unittest.main()
