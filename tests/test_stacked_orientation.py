"""Several ORIENTATION_TRANSFORMs in one <Transformer> compose outer-first.

Verified on the game's own baked shared/ meshes: for the 117 flower04 bed's
grass entries (4 stacked translations) and the celtic residence's axe, logs
and vase (rotation then translation), only outer-first M1*M2 puts every child
vertex on the bake; first-only and inner-first put none.
"""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import package_glb  # noqa: E402


def _orient(x=0.0, y=0.0, z=0.0, rot=(0.0, 0.0, 0.0, 1.0), scale=1.0):
    return ("<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
            f"<Position.x>{x}</Position.x><Position.y>{y}</Position.y><Position.z>{z}</Position.z>"
            f"<Rotation.x>{rot[0]}</Rotation.x><Rotation.y>{rot[1]}</Rotation.y>"
            f"<Rotation.z>{rot[2]}</Rotation.z><Rotation.w>{rot[3]}</Rotation.w>"
            f"<Scale>{scale}</Scale></Config>")


def _block(*orients):
    return "<Config><FileName>a.cfg</FileName><Transformer>" + "".join(orients) + "</Transformer></Config>"


class StackedOrientationTests(unittest.TestCase):
    def test_translations_add_up(self):
        # The flower04_04x04_v1 grass entry: the bake sits at the sum.
        block = _block(_orient(-1.85056, 0, 2.1130319), _orient(-0.61952186, 0, -2.3890212),
                       _orient(3.0676095, 0, 0.9763582), _orient(-1.4131372, 0, -0.46279025))
        position = package_glb.orient_components(block)["position"]
        for got, want in zip(position, (-0.81563, 0.0, 0.23758)):
            self.assertAlmostEqual(got, want, places=4)
        self.assertEqual(package_glb.orient_components(block)["stacked_orientations"], 4)

    def test_rotation_applies_to_the_later_translation(self):
        half = math.sqrt(0.5)
        block = _block(_orient(1, 0, 0, rot=(0.0, half, 0.0, half), scale=2), _orient(0, 0, 1))
        matrix = package_glb.orient_matrix(block)
        components = package_glb.orient_components(block)
        # Outer-first: the second offset (0,0,1) is turned 90 deg about Y and
        # scaled by 2 before the first offset is added.
        self.assertAlmostEqual(matrix[12], 3.0, places=5)
        self.assertAlmostEqual(matrix[14], 0.0, places=5)
        self.assertEqual(components["position"], (matrix[12], matrix[13], matrix[14]))
        self.assertEqual(components["scale"], (2.0, 2.0, 2.0))
        for got, want in zip(components["rotation"], (0.0, half, 0.0, half)):
            self.assertAlmostEqual(got, want, places=6)

    def test_single_orientation_is_unchanged(self):
        components = package_glb.orient_components(_block(_orient(1, 2, 3)))
        self.assertEqual(components["position"], (1.0, 2.0, 3.0))
        self.assertNotIn("stacked_orientations", components)


_LINK = ("<Config><ConfigType>BONELINK_TRANSFORM</ConfigType><ModelID>1</ModelID>"
         "<SkeletonID>0</SkeletonID><BoneID>0</BoneID></Config>")


class PropContainerFrameTests(unittest.TestCase):
    """Anno1800.exe runs a PROPCONTAINER's Transformer in file order on one
    state: a BONELINK_TRANSFORM (0x141c907f0) overwrites pos and quat and keeps
    the scale, so an ORIENTATION_TRANSFORM before it leaves only its Scale."""

    def test_orientation_before_link_keeps_only_scale(self):
        # heavy_07's lamp container: offset (2.83, 2.49, -1.0) then the link.
        block = _block(_orient(2.834061, 2.485542, -0.999646,
                               rot=(0.0, 0.03573, 0.0, -0.999361), scale=2), _LINK)
        matrix = package_glb.prop_container_frame(block)
        self.assertEqual(matrix[12:15], [0.0, 0.0, 0.0])
        for index, want in ((0, 2.0), (5, 2.0), (10, 2.0), (1, 0.0), (2, 0.0)):
            self.assertAlmostEqual(matrix[index], want, places=6)

    def test_orientation_after_link_still_applies(self):
        # The explorers' hat container: link to bone 9, then a small offset.
        block = _block(_LINK, _orient(0.091328, 0.002563, -0.002168))
        matrix = package_glb.prop_container_frame(block)
        for got, want in zip(matrix[12:15], (0.091328, 0.002563, -0.002168)):
            self.assertAlmostEqual(got, want, places=6)

    def test_kept_scale_scales_the_later_offset(self):
        block = _block(_orient(5, 5, 5, scale=3), _LINK, _orient(1, 0, 0))
        self.assertAlmostEqual(package_glb.prop_container_frame(block)[12], 3.0, places=6)

    def test_no_link_composes_every_orientation(self):
        block = _block(_orient(1, 0, 0), _orient(0, 2, 0))
        self.assertEqual(package_glb.prop_container_frame(block)[12:15], [1.0, 2.0, 0.0])

    def test_link_only_gives_no_frame(self):
        self.assertIsNone(package_glb.prop_container_frame(_block(_LINK)))

    def test_every_owner_loses_an_offset_before_its_link(self):
        # Both exes run one step list for every kind of entry (transform_steps).
        self.assertEqual(package_glb.orient_matrix(_block(_orient(1, 2, 3), _LINK))[12:15],
                         [0.0, 0.0, 0.0])


def _load_fold_module():
    import importlib.util
    path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                        "tools", "blender-addons", "io_annocfg", "orientation_stack.py")
    spec = importlib.util.spec_from_file_location("orientation_stack", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class AddonFoldTests(unittest.TestCase):
    """The Blender add-on folds a stack into its first config on import."""

    def setUp(self):
        import xml.etree.ElementTree as ET
        self.ET = ET
        self.fold = _load_fold_module()

    def _fold(self, *orients):
        node = self.ET.fromstring(_block(*orients))
        before = package_glb.orient_matrix(_block(*orients))
        result = self.fold.fold_orientation_stack(node)
        return result, node, before, package_glb.orient_matrix(self.ET.tostring(node, encoding="unicode"))

    def test_fold_keeps_the_composed_placement(self):
        half = math.sqrt(0.5)
        result, node, before, after = self._fold(
            _orient(1, 0, 0, rot=(0.0, half, 0.0, half), scale=2), _orient(0, 0, 1))
        self.assertEqual(result, "folded")
        self.assertEqual(len(self.fold.orientation_configs(node)), 1)
        for got, want in zip(after, before):
            self.assertAlmostEqual(got, want, places=6)

    def test_single_config_is_left_alone(self):
        result, node, before, after = self._fold(_orient(1, 2, 3))
        self.assertEqual(result, "single")
        self.assertEqual(before, after)

    def test_conditional_and_linked_steps_stay_apart(self):
        waits = _orient(0, 1, 0).replace("<Config>", "<Config><Conditions>4096</Conditions>")
        for later in ((waits,), (_LINK, _orient(0, 1, 0))):
            node = self.ET.fromstring(_block(_orient(1, 0, 0), *later))
            before = self.ET.tostring(node)
            self.assertEqual(self.fold.fold_orientation_stack(node), "separate")
            self.assertEqual(self.ET.tostring(node), before)
        node = self.ET.fromstring(_block(_orient(1, 0, 0), _orient(2, 0, 0), waits))
        self.assertEqual(self.fold.fold_orientation_stack(node), "folded")
        self.assertEqual([config.findtext("Conditions")
                          for config in self.fold.orientation_configs(node)], [None, "4096"])

    def test_skewing_stack_is_kept(self):
        # An outer non-uniform scale over an inner 45 deg turn is a shear:
        # no single position/rotation/scale reproduces it.
        turn = math.sin(math.pi / 8), math.cos(math.pi / 8)
        stretch = ("<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
                   "<NonUniformScale.x>3</NonUniformScale.x></Config>")
        node = self.ET.fromstring(_block(stretch, _orient(rot=(0.0, turn[0], 0.0, turn[1]))))
        self.assertEqual(self.fold.fold_orientation_stack(node), "kept")
        self.assertEqual(len(self.fold.orientation_configs(node)), 2)


if __name__ == "__main__":
    unittest.main()
