"""Terrain decals lie on the ground even when their CFG raises them.

1800 airship_landing_platform.cfg places its Terrain decal at y=3.122422; the
app drew it as a white sheet floating above the snow.
"""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import package_glb

BLOCK = """<Transformer><Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>
<Position.x>1.0</Position.x><Position.y>3.122422</Position.y><Position.z>2.0</Position.z>
<Rotation.x>0</Rotation.x><Rotation.y>0</Rotation.y><Rotation.z>0</Rotation.z><Rotation.w>1</Rotation.w>
</Config></Transformer><Type>{kind}</Type>
<Extents.x>6.0</Extents.x><Extents.y>0.25</Extents.y><Extents.z>8.0</Extents.z>"""


class TerrainDecalHeightTests(unittest.TestCase):
    def test_terrain_decal_drops_its_height(self):
        matrix = package_glb.decal_matrix(BLOCK.format(kind="Terrain"))
        self.assertEqual(matrix[12:15], [1.0, 0.0, 2.0])
        self.assertEqual((matrix[0], matrix[5], matrix[10]), (6.0, 0.25, 8.0))

    def test_other_decal_types_keep_their_height(self):
        matrix = package_glb.decal_matrix(BLOCK.format(kind="Vehicle"))
        self.assertAlmostEqual(matrix[13], 3.122422)


if __name__ == "__main__":
    unittest.main()
