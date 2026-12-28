"""117 ENABLE_UV_TRANSFORM: model_common.fxh ApplyUVTransform in GLB, viewer and add-on."""
import filecmp
import itertools
import math
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser  # noqa: E402
import cfg_text  # noqa: E402
import glb_materials  # noqa: E402
import mesh_viewer  # noqa: E402
import package_glb  # noqa: E402
import uv_transform  # noqa: E402

UVS = ((0.0, 0.0), (1.0, 0.0), (0.25, 0.75), (-1.5, 2.25))


def record(tiling=(1.0, 1.0), flip=(False, False), offset=(0.0, 0.0), rotation=0.0,
           about_center=False):
    return {"tiling": list(tiling), "flip": list(flip), "offset": list(offset),
            "rotation": rotation, "about_center": about_center}


# Every combination glTF can store: equal tiling, or quarter turns.
STORABLE = [record(tiling, flip, (0.3, -0.2), rotation, centre)
            for tiling, rotation in (((2.0, 2.0), 33.0), ((0.5, 3.0), 0.0), ((0.5, 3.0), 90.0),
                                     ((2.0, 2.0), 180.0), ((4.0, 1.0), -90.0), ((1.0, 1.0), 200.0))
            for flip in itertools.product((False, True), repeat=2)
            for centre in (False, True)]


def shader_uv(rec, uv):
    """model_common.fxh ApplyUVTransform, line by line."""
    centre = 0.5 if rec["about_center"] else 0.0
    x, y = uv[0] - centre, uv[1] - centre
    angle = rec["rotation"] / 180.0 * math.pi
    s, c = math.sin(angle), math.cos(angle)
    x, y = x * c - y * s + centre, x * s + y * c + centre
    x *= rec["tiling"][0] * (-1.0 if rec["flip"][0] else 1.0)
    y *= rec["tiling"][1] * (-1.0 if rec["flip"][1] else 1.0)
    return x + rec["offset"][0], y + rec["offset"][1]


def shader_normal(rec, xy):
    """model_common.fxh ApplyUVTransformToNormalTS."""
    x = xy[0] * (-1.0 if rec["flip"][0] else 1.0)
    y = xy[1] * (-1.0 if rec["flip"][1] else 1.0)
    angle = -rec["rotation"] / 180.0 * math.pi
    s, c = math.sin(angle), math.cos(angle)
    return x * c - y * s, x * s + y * c


def blender_mapping(values, uv):
    """Blender's POINT mapping: scale, rotate about Z, translate."""
    (u, v), angle, (scale_u, scale_v) = values
    x, y = uv[0] * scale_u, uv[1] * scale_v
    return (x * math.cos(angle) - y * math.sin(angle) + u,
            x * math.sin(angle) + y * math.cos(angle) + v)


class FormulaTests(unittest.TestCase):
    def assertPair(self, got, want):
        self.assertAlmostEqual(got[0], want[0], 6)
        self.assertAlmostEqual(got[1], want[1], 6)

    def test_matrix_gltf_and_blender_match_the_shader(self):
        for rec in STORABLE:
            gltf = uv_transform.from_gltf(uv_transform.to_gltf(rec))
            mapping = uv_transform.to_blender(rec)
            for uv in UVS:
                with self.subTest(rec=rec, uv=uv):
                    want = shader_uv(rec, uv)
                    self.assertPair(uv_transform.apply(uv_transform.affine(rec), uv), want)
                    self.assertPair(uv_transform.apply(gltf, uv), want)
                    got = blender_mapping(mapping, (uv[0], 1.0 - uv[1]))
                    self.assertPair((got[0], 1.0 - got[1]), want)

    def test_normal_turns_back_without_tiling(self):
        for rec in STORABLE:
            a, b, c, d = uv_transform.normal_matrix(rec)
            self.assertPair((a * 0.3 + b * 0.6, c * 0.3 + d * 0.6), shader_normal(rec, (0.3, 0.6)))

    def test_decal_directions_rotate_forward_and_keep_the_tiling(self):
        for rec in STORABLE:
            a, b, c, d = uv_transform.direction_matrix(uv_transform.affine(rec))
            # ApplyUVTransformToDirectionTS: RotateVec2D(dir, +rotation) * tiling * flip.
            angle = rec["rotation"] / 180.0 * math.pi
            s, co = math.sin(angle), math.cos(angle)
            want = ((0.3 * co - 0.6 * s) * rec["tiling"][0] * (-1.0 if rec["flip"][0] else 1.0),
                    (0.3 * s + 0.6 * co) * rec["tiling"][1] * (-1.0 if rec["flip"][1] else 1.0))
            self.assertPair((a * 0.3 + b * 0.6, c * 0.3 + d * 0.6), want)
        self.assertIsNone(uv_transform.direction_matrix((0.0, 0.0, 0.0, 1.0, 0.0, 0.0)))

    def test_skew_is_only_kept_by_the_matrix(self):
        rec = record(tiling=(1.0, 3.0), rotation=30.0)
        self.assertIsNone(uv_transform.to_gltf(rec))
        self.assertIsNone(uv_transform.to_blender(rec))
        self.assertPair(uv_transform.apply(uv_transform.affine(rec), (0.2, 0.7)),
                        shader_uv(rec, (0.2, 0.7)))

    def test_addon_copy_is_identical(self):
        self.assertTrue(filecmp.cmp(
            os.path.join(ROOT, "app", "uv_transform.py"),
            os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "uv_transform.py"),
            shallow=False))

    def test_cached_renders_depend_on_the_module(self):
        self.assertIn("uv_transform.py", anno_asset_browser.CONVERSION_MODULES)


class RecordTests(unittest.TestCase):
    FIELDS = {"ENABLE_UV_TRANSFORM": "1", "cTexTiling.x": "2", "cTexTiling.y": "2",
              "cTexFlipU": "0", "cTexFlipV": "0", "cTexOffset.x": "0", "cTexOffset.y": "0.5",
              "cTexRotation": "0", "cTexRotateAboutCenter": "0"}

    def read(self, **changes):
        fields = {**self.FIELDS, **{k.replace("__", "."): v for k, v in changes.items()}}
        return cfg_text.uv_transform_record(lambda name: fields.get(name, ""))

    def test_values(self):
        self.assertEqual(self.read(), record((2.0, 2.0), offset=(0.0, 0.5)))

    def test_off_identity_or_unreadable_is_none(self):
        self.assertIsNone(self.read(ENABLE_UV_TRANSFORM="0"))
        self.assertIsNone(self.read(ENABLE_UV_TRANSFORM=""))
        self.assertIsNone(self.read(cTexTiling__x="1", cTexTiling__y="1", cTexOffset__y="0"))
        self.assertIsNone(self.read(cTexTiling__x="wide"))


class GlbTests(unittest.TestCase):
    def bound(self, rec):
        doc, info = {}, {}
        material = {"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}},
                    "normalTexture": {"index": 1}, "emissiveTexture": {"index": 2}}
        glb_materials._bind_uv_transform(doc, material, info, rec, trace_id="", model_path="")
        material["extras"] = {"annoRda": info}
        return doc, material, info

    def test_every_texture_slot_carries_the_transform(self):
        rec = record((2.0, 2.0))
        doc, material, info = self.bound(rec)
        self.assertEqual(doc["extensionsUsed"], ["KHR_texture_transform"])
        for slot in (material["pbrMetallicRoughness"]["baseColorTexture"],
                     material["normalTexture"], material["emissiveTexture"]):
            self.assertEqual(slot["extensions"]["KHR_texture_transform"]["scale"], [2.0, 2.0])
        got = uv_transform.apply(mesh_viewer._uv_matrix(material, info), (0.2, 0.7))
        self.assertAlmostEqual(got[1], 1.4)

    def test_skew_reaches_the_viewer_through_the_anno_record(self):
        rec = record((1.0, 3.0), rotation=30.0)
        doc, material, info = self.bound(rec)
        self.assertNotIn("extensionsUsed", doc)
        self.assertEqual(mesh_viewer._uv_matrix(material, info), uv_transform.affine(rec))

    def test_only_decal_pbr_transforms_its_parallax_directions(self):
        rec = record((4.0, 0.5), rotation=90.0)
        for shader, expected in ((1, uv_transform.affine(rec)[:4]), (8, None)):
            _doc, material, info = self.bound(rec)
            info.update(shaderId=shader, parallax={"scale": 1.0, "wrap": True},
                        decalAspect=2.5)
            surface = mesh_viewer.GlbModel._material_surfaces(
                {"materials": [material]}, {"height_fade": {0: object()}})[0]
            self.assertEqual(surface["has_parallax"], 1)
            self.assertEqual("uv_direction" in surface, expected is not None)
            self.assertEqual(surface.get("decal_aspect"), 2.5 if shader == 1 else None)
            for got, want in zip(surface.get("uv_direction", ()), expected or ()):
                self.assertAlmostEqual(got, want)

    def test_plain_material_has_no_matrix(self):
        self.assertIsNone(mesh_viewer._uv_matrix({"normalTexture": {"index": 0}}, {}))

    def test_package_merge_declares_the_extension_once(self):
        package = package_glb._MergedPackage(package_glb._new_package_doc({}, None))
        for _ in range(2):
            doc, material, _info = self.bound(record((2.0, 2.0)))
            package_glb._append_part(package, {**doc, "materials": [material]}, b"")
        self.assertEqual(package.doc["extensionsUsed"], ["KHR_texture_transform"])
        self.assertIn("extensions", package.doc["materials"][1]["normalTexture"])


if __name__ == "__main__":
    unittest.main()
