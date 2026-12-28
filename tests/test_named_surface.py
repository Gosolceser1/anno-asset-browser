"""rust/crowd finds the same surfaces for the names of pieces as Python does (named_surface)."""
import os
import random
import sys
import unittest
from array import array
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import exploded_labels  # noqa: E402
import joined_triangles  # noqa: E402
import model_parts  # noqa: E402
import model_triangles  # noqa: E402
import named_surface  # noqa: E402
import rust_library  # noqa: E402
import strips  # noqa: E402

LIBRARY = rust_library.load("crowd", joined_triangles.VERSION)
RUN = 12                # triangles of a mesh
AROUND = model_parts.Box((0.0, 0.0, 0.0), (9.0, 6.0, 7.0))


def model(seed):
    """Seven meshes of large and small triangles; the third is there four times."""
    rng = random.Random(seed)
    surface = model_triangles.Surface()
    for number in range(7):
        size = rng.choice((0.05, 1.0, 9.0))
        middle = [rng.uniform(-1, end) for end in AROUND.high]
        place = [array("f", (at + rng.choice((0.0, rng.uniform(-size, size)))
                             for _vertex in range(30))) for at in middle]
        surface.add(model_triangles.Primitive(model_triangles.Vertices(place), array(
            rng.choice("HI"), (rng.randrange(30) for _corner in range(3 * RUN)))),
            f"material {rng.randrange(4)}")
    for _copy in range(3):
        surface.repeat(2 * RUN, 0)
    runs = [SimpleNamespace(start=start * RUN, count=RUN, source=source * RUN)
            for start, source in ((2, 2), (4, 4), (7, 2), (8, 2), (9, 2))]
    return SimpleNamespace(surface=surface, triangles=surface.view("triangles"),
                           shared_runs=runs), rng


def split(rng, crowd=()):
    """Five pieces, of which the third is cut into the last two."""
    piece_of = array("H")
    for _mesh in range(10):
        piece_of += array("H", [rng.randrange(3)]) * RUN
    piece_of[RUN:2 * RUN] = array("H", (rng.randrange(3) for _number in range(RUN)))
    numbers = array("H", (piece + 5 if number // RUN in (1, 4, 8) else piece
                          for number, piece in enumerate(piece_of)))
    own = SimpleNamespace(piece_of=piece_of, boxes=[AROUND] * 5, crowd=frozenset(crowd),
                          stories={2: ([1.5, 3.0], [2, 3, 4])},
                          things=SimpleNamespace(numbers=numbers))
    own.story_at = lambda piece, height: model_parts._story_at(own.stories, piece, height)
    return own


@unittest.skipIf(LIBRARY is None, "rust/crowd is not built")
class SameAsPythonTests(unittest.TestCase):
    def test_surfaces_and_what_shows(self):
        cells = 0
        for seed in range(16):
            own, rng = model(seed)
            parts = split(rng, (5, 7) if seed % 2 else ())
            found = named_surface.of(own, parts, exploded_labels._stretches(own), AROUND)
            wanted = exploded_labels._looked_over(own, parts, AROUND)
            # The order counts too: of two that are alike the first one gives the name.
            self.assertEqual(repr(found), repr(wanted) if len(wanted[2]) < 2 else repr(
                (*wanted[:2], found[2], wanted[3])))
            self.assertEqual(found[2], wanted[2])
            cells += sum(map(len, found[3]))
        self.assertGreater(cells, 16)

    def test_the_surface_of_strips(self):
        for seed in range(20):
            own, rng = model(seed)
            bits = [(None, rng.sample(range(120), count)) for count in (5, 1, 40, 17)]
            plain = SimpleNamespace(triangles=list(own.triangles))
            self.assertEqual(strips.surfaces(own, bits), strips.surfaces(plain, bits))


if __name__ == "__main__":
    unittest.main()
