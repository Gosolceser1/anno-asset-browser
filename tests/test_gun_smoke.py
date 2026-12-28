"""The fire and smoke of the guns that shell a building (gun_smoke)."""
import math
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gun_smoke  # noqa: E402
import shell_ride  # noqa: E402
import shelling  # noqa: E402
from exploded_layout import Box  # noqa: E402
from shots import Shot  # noqa: E402

GUN = SimpleNamespace(fires=(1.0, 3.0), muzzles=((90.0, 1.0, 0.0), (91.0, 1.0, 0.0)),
                      ways=((-1.0, 0.0, 0.0),) * 2, size=4.0)


def fire(scale):
    return SimpleNamespace(effect=SimpleNamespace(extents=(2.0, 1.0, 2.0)),
                           record={"ownScale": scale})


WHOLE = Box((-5.0, 0.0, -5.0), (5.0, 6.0, 5.0))


class Barrage:
    """One shell of a gun so large, from where the guns really stand."""
    fires, hits = (shelling.RAISES,), (shelling.RAISES + shelling.FLIES,)

    def __init__(self, size, toward):
        x, y, z = place = shelling.gun_place(WHOLE, 0.0, toward, 0, size)
        self.gun = SimpleNamespace(places=(place,))
        self.muzzle = x - 0.45 * size * toward[0], y + 0.45 * size, z - 0.45 * size * toward[1]

    def along(self, _number, share):
        return tuple(a + (b - a) * share for a, b in zip(self.muzzle, WHOLE.middle))

    def path(self, _number):
        return *self.muzzle, *WHOLE.middle, 0.0

    def thick(self, _number):
        return shelling.THICK * WHOLE.diagonal


class GunSmokeTests(unittest.TestCase):
    def test_the_camera_goes_round_the_smoke_of_the_shot(self):
        for size in (2.0, 4.0, 9.0):
            for toward in ((0.0, 1.0), (0.6, 0.8), (-1.0, 0.0)):
                barrage = Barrage(size, toward)
                x, _y, z = barrage.gun.places[0]
                gun = SimpleNamespace(size=size, muzzle_at=lambda *_: barrage.muzzle,
                                      middle_at=lambda *_: (x, 0.3 * size, z))
                ride = shell_ride.Ride(barrage, WHOLE, 0.0, toward, gun)
                nearest = min(math.dist(barrage.muzzle, ride.at(
                    shelling.RAISES + step / 100.0, ((0, 8, 25), (0, 3, 0)), 12.0)[0])
                              for step in range(200))
                self.assertGreater(nearest, gun_smoke.REACHES * size, (size, toward))

    def test_each_shot_smokes_once_when_it_is_fired(self):
        flight = SimpleNamespace(gun=GUN)
        self.assertEqual(gun_smoke.fired(flight, 0.0, 0.9, 5.0), [])
        found = gun_smoke.fired(flight, 0.9, 1.1, 5.0)
        self.assertEqual([(one.starts, one.muzzle) for one in found], [(5.0, GUN.muzzles[0])])

    def test_an_effect_without_guns_has_none(self):
        for flight in (None, SimpleNamespace(gun=None), SimpleNamespace(gun=SimpleNamespace())):
            self.assertEqual(gun_smoke.fired(flight, 0.0, 9.0, 0.0), [])

    def test_the_whole_effect_is_as_large_as_the_gun_and_its_parts_keep_their_sizes(self):
        shot = gun_smoke.Fired(5.0, GUN.muzzles[0], GUN.ways[0], GUN.size)
        kinds = {gun_smoke.MUZZLE: [[fire(2.0), fire(1.0)]]}
        large, small = gun_smoke.placed(kinds, [shot], (), 5.0)
        self.assertAlmostEqual(2.0 * large[2], gun_smoke.REACHES * GUN.size)
        self.assertAlmostEqual(large[2], 2.0 * small[2])

    def test_only_what_burns_goes_with_the_shot(self):
        flying = [Shot((5.0, 6.0, 7.0), (0.0, 0.0, 1.0), 3.0, 0.2)]
        self.assertEqual(gun_smoke.placed({}, [], flying, 1.0), [])
        found = gun_smoke.placed({gun_smoke.BURNS: [[fire(1.0)]]}, [], flying, 1.0)
        self.assertEqual([one[1] for one in found], [(5.0, 6.0, 7.0)])

    def test_each_game_has_its_own(self):
        self.assertIn(gun_smoke.MUZZLE, gun_smoke.SOURCES["1800"])
        self.assertNotIn(gun_smoke.MUZZLE, gun_smoke.SOURCES["117"])


if __name__ == "__main__":
    unittest.main()
