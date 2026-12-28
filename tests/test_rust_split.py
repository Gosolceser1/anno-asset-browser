"""How rust/render cuts the sun's shadow map over the view (split.rs) beside the Python code.

Needs the library that `cargo build --example beside_python -p anno_render` makes, named in
$ANNO_BESIDE_PYTHON.
"""
import ctypes
import math
import os
import random
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import shadow_glide  # noqa: E402
import shadow_partitions_117  # noqa: E402
import shadow_partitions_1800  # noqa: E402

LIBRARY = os.environ.get("ANNO_BESIDE_PYTHON", "")
TOLD, FOUND = 81, 57
PARTS = 4
VIEWS = 4000


def spread(chance, low, high):
    return chance.uniform(low, high)


def rules_of(game, chance):
    """Made-up rules: each game's own are read from its files."""
    shared = {
        "map_size": 4096, "most": chance.randint(1, PARTS), "step": spread(chance, 0.1, 0.5),
        "one": 1.0, "look_range": spread(chance, 1.0, 1.6), "look_power": spread(chance, 1.0, 3.0),
        "half": 0.5, "parts": PARTS, "farthest": spread(chance, 200.0, 900.0),
        "overlap": spread(chance, 1.02, 1.3), "unused_split": 9999.0,
        "nearest": spread(chance, 1.0, 8.0),
        "empty_depth": spread(chance, 0.9, 1.0) if game == "1800" else spread(chance, 1e-5, 1e-2),
        "plane_limit": 0.01, "margin": spread(chance, 1.0, 20.0)}
    if game == "1800":
        return shadow_partitions_1800.PartitionRules1800(
            **shared, short_count=chance.randint(1, PARTS), short_part=chance.randint(0, 3),
            short_factor=spread(chance, 0.4, 0.9))
    return shadow_partitions_117.PartitionRules117(
        **shared, volume_share=spread(chance, 0.3, 0.9), volume_start=spread(chance, 0.1, 2.0),
        sky_fall=spread(chance, 0.0, 0.2))


def told_of(game, rules):
    own = ((rules.short_count, rules.short_part, rules.short_factor) if game == "1800" else
           (rules.volume_share, rules.volume_start, rules.sky_fall))
    return [float(game), *(getattr(rules, name) for name in (
        "map_size", "most", "step", "one", "look_range", "look_power", "half", "farthest",
        "overlap", "unused_split", "nearest", "empty_depth", "plane_limit", "margin")), *own]


def by_python(rules, glide, view):
    count = rules.count(view[0], view[1])
    ends = rules.splits(count, view[2], view[3])
    gliding = shadow_glide.Ends(glide, rules.overlap)
    gliding.next(count, rules.splits(count, view[4], view[5]), view[6:9], view[9:12])
    following = gliding.next(count, ends, view[12:15], view[15:18])
    pieces = [part for piece in rules.rectangles(count) for part in piece]
    corners = [part for point in rules.corners((view[20:36], None, None, view[36:52]))
               for part in point]
    box = rules.box(view[52:55], view[55:58])
    return [count, rules.mixed(count), rules.nothing_at(view[18], view[19]), *ends, *following,
            gliding.moving, *pieces, *[0.0] * (4 * PARTS - len(pieces)),
            *corners, *[0.0] * (12 - len(corners)), box is not None,
            *(box.projection() if box else [0.0] * 16)]


@unittest.skipUnless(LIBRARY, "$ANNO_BESIDE_PYTHON names no library")
class SplitTests(unittest.TestCase):
    def test_every_view_is_cut_the_same_way(self):
        ask = ctypes.CDLL(LIBRARY).beside_python_split
        for game in ("1800", "117"):
            chance, seen = random.Random(5), set()
            for number in range(VIEWS):
                rules = rules_of(game, chance)
                glide = shadow_glide.Glide(
                    jump=spread(chance, 2.0, 9.0), jump_slope=-spread(chance, 0.1, 0.9),
                    turn=spread(chance, 0.8, 0.99), turn_range=spread(chance, 0.01, 0.2),
                    most=spread(chance, 0.5, 0.99))
                eye = [spread(chance, -50.0, 50.0) for _ in range(3)]
                near, wide = spread(chance, 0.5, 9.0), spread(chance, 20.0, 1200.0)
                low = [spread(chance, -40.0, 5.0) for _ in range(3)]
                view = [spread(chance, -1.0, 0.6), spread(chance, -1.0, 0.9),
                        near, wide,
                        near * spread(chance, 0.9, 1.1), wide * spread(chance, 0.9, 1.1),
                        *eye, 0.0, 0.0, 1.0,
                        *(at + spread(chance, -3.0, 3.0) for at in eye),
                        0.0, *(lambda turn: (math.sin(turn), math.cos(turn)))(
                            spread(chance, 0.0, 0.4)),
                        spread(chance, 0.05, 1.0), spread(chance, 300.0, 3000.0),
                        *(spread(chance, 0.2, 2.0) for _ in range(32)),
                        *low, *(at + spread(chance, -2.0, 60.0) for at in low)]
                told = [*told_of(game, rules), glide.jump, glide.jump_slope, glide.turn,
                        glide.turn_range, glide.most, *view]
                self.assertEqual(len(told), TOLD)
                found = (ctypes.c_double * FOUND)()
                self.assertEqual(ask((ctypes.c_double * TOLD)(*told), found), 1)
                wanted = by_python(rules, glide, view)
                self.assertEqual(len(wanted), FOUND)
                for place, (own, other) in enumerate(zip(found, wanted)):
                    if not math.isclose(own, other, rel_tol=1e-12, abs_tol=1e-9):
                        self.fail(f"{game}, view {number}, place {place}: {own} and not {other}")
                seen.add((int(found[0]), bool(found[11]), bool(found[40])))
            # All numbers of parts, gliding and standing, with a box and without one.
            self.assertEqual({one[0] for one in seen}, {1, 2, 3, 4})
            self.assertEqual({one[1] for one in seen}, {True, False})
            self.assertEqual({one[2] for one in seen}, {True, False})


if __name__ == "__main__":
    unittest.main()
