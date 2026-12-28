"""The light and shade of all dust together (dust_shade, gl_dust_shade)."""
import math
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import dust_shade  # noqa: E402
import floor_dust  # noqa: E402
import gl_dust_shade  # noqa: E402

SUN = (0.3, 0.8, 0.2)


def placed(matrix, place):
    return [sum(matrix[4 * axis + row] * place[axis] for axis in range(3)) + matrix[12 + row]
            for row in range(3)]


def sums(view, at):
    """What the small picture holds there (gl_dust_shade.CLOUD_FRAGMENT)."""
    found = [0.0, 0.0, 0.0]
    for start in range(0, len(view.numbers), dust_shade.FLOATS):
        x, y, far, wide, high, deep, thick, _none = view.numbers[start:start + dust_shade.FLOATS]
        left = max(0.0, 1.0 - ((at[0] - x) / wide) ** 2 - ((at[1] - y) / high) ** 2) ** 2
        for index, value in enumerate((1.0, far, far * far + 0.2 * deep * deep)):
            found[index] += thick * left * value
    return found


class ViewTests(unittest.TestCase):
    CLOUDS = [((x, 1.0, z), 1.5, 0.8) for x in (-4.0, 0.0, 4.0) for z in (-3.0, 3.0)]

    def test_every_cloud_is_whole_in_the_picture(self):
        for sun in (SUN, (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)):
            view = dust_shade.view(self.CLOUDS, sun)
            long = math.hypot(*sun)
            for (place, half, _hides), start in zip(self.CLOUDS, range(0, 99, dust_shade.FLOATS)):
                middle = placed(view.matrix, place)
                for axis in range(3):
                    self.assertAlmostEqual(middle[axis], view.numbers[start + axis])
                    self.assertGreaterEqual(middle[axis] - view.numbers[start + 3 + axis], 0.0)
                    self.assertLessEqual(middle[axis] + view.numbers[start + 3 + axis], 1.0)
                nearer = placed(view.matrix, [p + 0.5 * s / long for p, s in zip(place, sun)])
                self.assertLess(nearer[2], middle[2])       # the sun looks from its side
                self.assertAlmostEqual(nearer[0], middle[0])
                self.assertAlmostEqual(nearer[1], middle[1])

    def test_the_whole_cloud_has_one_light_and_one_dark_side(self):
        """Google's review of the user's pictures: "nearly uniform brightness"."""
        pile = [((x, y, 0.0), 1.5, 0.8) for x in (-1.0, 0.0, 1.0) for y in (1.0, 2.0, 3.0)]
        view = dust_shade.view(pile, (0.0, 1.0, 0.0))
        dust = []
        for height in (5.0, 3.5, 2.0, 0.5, -1.0):
            at = placed(view.matrix, (0.0, height, 0.0))
            dust.append(dust_shade.before(*sums(view, at), at[2]))
        self.assertEqual(dust, sorted(dust))
        self.assertLess(dust[0], 0.1 * dust[-1])

    def test_no_dust_throws_no_shade(self):
        self.assertIsNone(dust_shade.view([], SUN))
        self.assertIsNone(dust_shade.view([((0.0, 0.0, 0.0), 1.0, 0.0)], SUN))
        self.assertEqual(dust_shade.before(0.0, 0.0, 0.0, 0.5), 0.0)


class FallTests(unittest.TestCase):
    def test_what_the_sky_lights_stays(self):
        self.assertEqual(gl_dust_shade.darkest(None), 0.0)
        noon = gl_dust_shade.darkest({"ambient": (0.2,) * 3, "diffuse": (1.0,) * 3})
        grey = gl_dust_shade.darkest({"ambient": (1.0,) * 3, "diffuse": (0.2,) * 3})
        self.assertLess(grey, noon)
        self.assertLess(noon, 1.0)


class SoftTests(unittest.TestCase):
    def test_the_dust_of_both_games_fades_before_a_wall_and_takes_its_shadow(self):
        """Anno 1800's file has neither: its dust was cut off hard at the walls."""
        for game in ("1800", "117"):
            dust = floor_dust.FloorDust(SimpleNamespace(model=SimpleNamespace(mirror_x=False)))
            own = SimpleNamespace(record={"soft": False}, textures={}, game=game, maps={},
                                  effect=None)
            dust._kinds, dust._pictures = {floor_dust.CLOUD: [[own]]}, {}
            dust._cloud = SimpleNamespace(half=1.0, middle=(0.0, 0.0, 0.0), denser=1.0, effect=None)
            dust._stuff = SimpleNamespace(of=lambda _pieces: (0.5, 0.5, 0.5))
            dust.effects = SimpleNamespace(clouds=[])
            box = floor_dust.box_around([SimpleNamespace(low=(0, 0, 0), high=(1, 1, 1))])
            dust._key = (SimpleNamespace(split=SimpleNamespace(boxes=[box]), flight=None,
                                         offsets=[(0.0, 0.0, 0.0)]),)
            course = SimpleNamespace(at=lambda _share: (0.0, 0.0, 1.0, 1.0))
            puff = floor_dust.billows.Billow((0.0, 1.0, 0.0), (0.0, 0.0), 1.0, course, -1.0, 2.0,
                                             1.0, 0.0, 1, (0,))
            [found] = dust._emitters(puff)
            self.assertTrue(found.record["soft"] and found.record["shadows"])
            self.assertEqual(len(dust.effects.clouds), 1)


if __name__ == "__main__":
    unittest.main()
