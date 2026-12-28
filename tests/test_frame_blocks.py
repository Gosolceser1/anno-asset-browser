"""What a picture draws, and in which order: gl_viewer._frame_blocks."""
import os
import sys
import unittest
from types import SimpleNamespace as Made

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import gl_viewer  # noqa: E402

VIEW = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -9.0, 1.0]
BEHIND = [*VIEW[:10], -1.0, *VIEW[11:]]       # looks from the other side
RENDERER = next(own for own in vars(gl_viewer).values()
                if isinstance(own, type) and "_frame_blocks" in vars(own))


def renderer():
    made = RENDERER.__new__(RENDERER)
    made.model = Made(material_factors={0: (0.5, 1.0, 1.0, 1.0)}, material_info={},
                      material_alpha={1: "BLEND", 2: "BLEND", 3: "MASK"},
                      material_alpha_cutoffs={3: 0.25})
    made.blocks = [{"material": at, "centroid": (0.0, 0.0, float(at))} for at in range(4)]
    made.textures, made._white, made._tex_ids = {}, 7, {0: 11}
    made.shift = 0.0
    made._piece_moves = lambda: Made(centre=lambda block: (
        0.0, 0.0, block["centroid"][2] + made.shift * (block["material"] == 1)))
    return made


class FrameBlockTests(unittest.TestCase):
    def shown(self, made, view=VIEW):
        made._blocks_of_frame = None        # as each picture begins
        solid, blended = made._frame_blocks(view)
        return [item[1]["material"] for item in solid], [item[1]["material"] for item in blended]

    def test_the_far_ones_come_first_from_every_side(self):
        made = renderer()
        self.assertEqual(self.shown(made), ([0, 3], [1, 2]))
        self.assertEqual(self.shown(made, BEHIND), ([0, 3], [2, 1]))

    def test_a_piece_that_flies_changes_the_order(self):
        made = renderer()
        self.shown(made)
        made.shift = 5.0
        self.assertEqual(self.shown(made), ([0, 3], [2, 1]))

    def test_the_solid_ones_are_kept(self):
        made = renderer()
        solid = made._frame_blocks(VIEW)[0]
        made._blocks_of_frame = None
        self.assertIs(made._frame_blocks(BEHIND)[0], solid)
        self.assertEqual(solid[0][2:], ((0.5, 1.0, 1.0, 1.0), 0, 11, 0.5))

    def test_what_is_hidden_goes_and_comes_back(self):
        made = renderer()
        self.shown(made)
        made._hidden = frozenset((0, 2))
        self.assertEqual(self.shown(made), ([3], [1]))
        made._hidden = frozenset()
        self.assertEqual(self.shown(made), ([0, 3], [1, 2]))

    def test_new_textures_blocks_and_models_are_seen(self):
        made = renderer()
        self.shown(made)
        made._tex_ids = {0: 12}
        self.assertEqual(made._looks_of_blocks()[0][0][4], 12)
        made.blocks = made.blocks[:1]
        self.assertEqual(self.shown(made), ([0], []))
        made.model = Made(material_alpha={0: "BLEND"})
        self.assertEqual(made._looks_of_blocks()[0], [])


if __name__ == "__main__":
    unittest.main()
