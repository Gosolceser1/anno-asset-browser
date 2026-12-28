"""An Anno 1800 material whose colour texture has no shipped file samples zeros."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import null_texture_117  # noqa: E402
import null_texture_1800  # noqa: E402
from test_null_texture_117 import _colour_picture, _patched, _record  # noqa: E402

NAMED = "<cModelDiffTex>test_data/rocks/rock_01_diff.psd</cModelDiffTex>"


def _marked(record, game="1800", shipped=False):
    null_texture_1800.mark(game, [record], lambda _record: shipped)
    return record


class NullTexture1800Tests(unittest.TestCase):
    def test_a_named_texture_without_a_file_is_zeros(self):
        doc, binary = _patched("1800", _marked(_record(texture=NAMED)))
        self.assertEqual(_colour_picture(doc, binary, 0), null_texture_117.picture())

    def test_a_shipped_texture_stays(self):
        doc, binary = _patched("1800", _marked(_record(texture=NAMED), shipped=True))
        self.assertEqual(_colour_picture(doc, binary, 0), b"old!")

    def test_a_texture_switched_off_or_not_named_stays(self):
        for record in (_record(enabled="0", texture=NAMED), _record()):
            doc, binary = _patched("1800", _marked(record))
            self.assertEqual(_colour_picture(doc, binary, 0), b"old!")

    def test_117_is_unchanged(self):
        doc, binary = _patched("117", _marked(_record(texture=NAMED), game="117"))
        self.assertEqual(_colour_picture(doc, binary, 0), b"old!")
        self.assertFalse(null_texture_1800.samples_nothing(
            "117", {null_texture_1800.KEY: True}))


if __name__ == "__main__":
    unittest.main()
