"""An <Animations> clip's <Scale> is a playback speed, never a model's size.

Anno 1800 heavy_04 (Weapons Heavy Industry): the cannons MODEL has no
<Transformer>, so the placement fallback read its work clip's Scale 8 as the
model's scale and drew both cannons 8x too big, far off the building.
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import package_glb  # noqa: E402

# The heavy_04.cfg cannons MODEL block, materials trimmed.
HEAVY_04_CANNONS = (
    "<Config><ConfigType>MODEL</ConfigType>"
    "<Materials><Config><ConfigType>MATERIAL</ConfigType><Name>heavy_04</Name>"
    "<cParallaxScale>1.000000</cParallaxScale></Config></Materials>"
    "<Name></Name>"
    "<FileName>data\\graphics\\buildings\\production\\heavy_04\\rdm\\heavy_04_cannons_lod0.rdm</FileName>"
    "<IgnoreRuinState>1</IgnoreRuinState>"
    "<Animations><Config><ConfigType>ANIMATION</ConfigType>"
    "<FileName>data\\graphics\\buildings\\production\\heavy_04\\animations\\heavy_04_cannons_work_01.rdm</FileName>"
    "<LoopCount>0</LoopCount><Scale>8.000000</Scale></Config>"
    "<Config><ConfigType>ANIMATION</ConfigType>"
    "<FileName>data\\graphics\\buildings\\production\\heavy_04\\animations\\heavy_04_cannons_idle_01.rdm</FileName>"
    "<LoopCount>0</LoopCount><Scale>15.151515</Scale></Config>"
    "</Animations></Config>")

IDENTITY = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


class ClipScaleIsNotPlacementTests(unittest.TestCase):
    def test_heavy_04_cannons_stand_at_identity(self):
        self.assertEqual(package_glb.orient_components(HEAVY_04_CANNONS)["scale"],
                         (1.0, 1.0, 1.0))
        self.assertEqual(package_glb.orient_matrix(HEAVY_04_CANNONS), IDENTITY)

    def test_transformer_scale_still_applies_beside_clips(self):
        block = HEAVY_04_CANNONS.replace(
            "<Name></Name>",
            "<Transformer><Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
            "<Scale>2.000000</Scale></Config></Transformer><Name></Name>")
        self.assertEqual(package_glb.orient_components(block)["scale"], (2.0, 2.0, 2.0))

    def test_flat_prop_scale_still_applies(self):
        # PROP entries carry their placement flat, without a Transformer.
        prop = ("<Config><ConfigType>PROP</ConfigType><FileName>a.prp</FileName>"
                "<Position.x>1.5</Position.x><Scale.x>0.8</Scale.x>"
                "<Scale.y>0.7</Scale.y><Scale.z>0.8</Scale.z></Config>")
        components = package_glb.orient_components(prop)
        self.assertEqual(components["scale"], (0.8, 0.7, 0.8))
        self.assertEqual(components["position"], (1.5, 0.0, 0.0))


if __name__ == "__main__":
    unittest.main()
