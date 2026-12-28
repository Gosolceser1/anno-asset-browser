import json
import os
import struct
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import glb_animation
import mesh_viewer
import rdm_skin
from rdm_animation import AnimationTrack, RdmAnimation

IDENTITY = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]


def skinned_doc():
    return {"asset": {"version": "2.0"},
            "nodes": [{"name": "a"}, {"name": "b"}],
            "skins": [{"joints": [0, 1]}],
            "buffers": [{"byteLength": 0}]}


def track(name, times):
    return AnimationTrack(name, list(times),
                          [(0.0, 0.0, 0.0, 1.0)] * len(times),
                          [(float(i), 0.0, 0.0) for i in range(len(times))])


class GlbAnimationTests(unittest.TestCase):
    def export(self, tracks):
        doc, binary = skinned_doc(), bytearray()
        glb_animation.add_animation(doc, binary, RdmAnimation(1.0, 30, tracks))
        return doc

    def assert_counts_match(self, doc):
        acc = doc["accessors"]
        for sampler in doc["animations"][0]["samplers"]:
            self.assertEqual(acc[sampler["input"]]["count"],
                             acc[sampler["output"]]["count"])

    def test_single_key_outputs_padded(self):
        doc = self.export([track("a", [0.0])])
        self.assert_counts_match(doc)
        self.assertEqual(doc["accessors"][0]["count"], 2)

    def test_empty_track_skipped(self):
        doc = self.export([track("a", []), track("b", [0.0, 1.0])])
        self.assertEqual(len(doc["animations"][0]["channels"]), 2)
        self.assertEqual(doc["animations"][0]["channels"][0]["target"]["node"], 1)

    def test_non_increasing_keys_dropped(self):
        doc = self.export([track("a", [0.0, 0.5, 0.5, 1.0])])
        self.assert_counts_match(doc)
        self.assertEqual(doc["accessors"][0]["count"], 3)
        times, _, translations = glb_animation._clean_keys(
            track("a", [0.0, 0.5, 0.5, 1.0]))
        self.assertEqual(times, [0.0, 0.5, 1.0])
        self.assertEqual([p[0] for p in translations], [0.0, 1.0, 3.0])

    def test_extra_buffers_preserved(self):
        doc = skinned_doc()
        doc["buffers"] = [{"byteLength": 0, "name": "main"},
                          {"byteLength": 8, "uri": "extra.bin"}]
        static = glb_animation.write_glb(doc, bytearray())
        anim = RdmAnimation(1.0, 30, [track("a", [0.0, 1.0])])
        with mock.patch.object(glb_animation, "parse_animation",
                               return_value=anim):
            data, _ = glb_animation.animated_glb(static, b"")
        out, binary, _ = glb_animation.read_glb(data)
        self.assertEqual(len(out["buffers"]), 2)
        self.assertEqual(out["buffers"][0]["byteLength"], len(binary))
        self.assertEqual(out["buffers"][0]["name"], "main")
        self.assertEqual(out["buffers"][1]["uri"], "extra.bin")


class SkinRigOrderTests(unittest.TestCase):
    def test_child_listed_before_parent(self):
        parent_rest = rdm_skin.trs_matrix((1.0, 0.0, 0.0))
        child_rest = rdm_skin.trs_matrix((0.0, 2.0, 0.0))
        rig = rdm_skin.SkinRig(["child", "root"], [1, -1],
                               [child_rest, parent_rest],
                               [list(IDENTITY), list(IDENTITY)])
        world = rig.sample(None, 0.0)
        self.assertAlmostEqual(world[0][12], 1.0)
        self.assertAlmostEqual(world[0][13], 2.0)


class GlbModelTests(unittest.TestCase):
    def load(self, doc, binary):
        fd, path = tempfile.mkstemp(suffix=".glb")
        os.close(fd)
        self.addCleanup(os.remove, path)
        with open(path, "wb") as fh:
            fh.write(glb_animation.write_glb(doc, bytearray(binary)))
        return mesh_viewer.GlbModel(path)

    def tri_doc(self, binary_len, position):
        return {"asset": {"version": "2.0"}, "scene": 0,
                "scenes": [{"nodes": [0]}],
                "nodes": [{"mesh": 0, "children": [0]}],
                "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
                "accessors": [position],
                "bufferViews": [{"buffer": 0, "byteOffset": 0,
                                 "byteLength": binary_len}],
                "buffers": [{"byteLength": binary_len}]}

    def test_cycle_and_normalized(self):
        binary = bytes([255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0])
        doc = self.tri_doc(len(binary), {
            "bufferView": 0, "componentType": 5121, "normalized": True,
            "count": 3, "type": "VEC3"})
        model = self.load(doc, binary)  # cyclic node graph must not recurse
        self.assertEqual(len(model.triangles), 1)
        self.assertAlmostEqual(model.triangles[0][0][0][0], 1.0)

    def test_missing_buffer_view_is_zeros(self):
        doc = self.tri_doc(0, {"componentType": 5126, "count": 3,
                               "type": "VEC3"})
        model = self.load(doc, b"")
        self.assertEqual(len(model.triangles), 1)


if __name__ == "__main__":
    unittest.main()


class SkinnedMeshNodeTransformTests(unittest.TestCase):
    """glTF ignores a skinned mesh node's transform; joints carry placement."""

    load = GlbModelTests.load

    def skinned_tri(self):
        # Armature node 0 (mesh + skin) moved +5 X, joint node 1 its child
        # rotated 90 deg about Z. Inverse bind = inverse(T * R).
        import math
        s = math.sqrt(0.5)
        positions = struct.pack("<9f", 1, 0, 0, 0, 1, 0, 0, 0, 1)
        joints = struct.pack("<12B", *([0, 0, 0, 0] * 3))
        weights = struct.pack("<12f", *([1, 0, 0, 0] * 3))
        world = rdm_skin.mat_mul(rdm_skin.trs_matrix((5, 0, 0), None),
                                 rdm_skin.trs_matrix(None, (0, 0, s, s)))
        # rigid inverse: transpose rotation, -R^T t
        r = [[world[c * 4 + r_] for c in range(3)] for r_ in range(3)]
        t = world[12:15]
        inv = [0.0] * 16
        for c in range(3):
            for r_ in range(3):
                inv[c * 4 + r_] = r[c][r_]
        for r_ in range(3):
            inv[12 + r_] = -sum(r[k][r_] * t[k] for k in range(3))
        inv[15] = 1.0
        ibm = struct.pack("<16f", *inv)
        binary = positions + joints + weights + ibm
        views, offset = [], 0
        for chunk in (positions, joints, weights, ibm):
            views.append({"buffer": 0, "byteOffset": offset,
                          "byteLength": len(chunk)})
            offset += len(chunk)
        doc = {"asset": {"version": "2.0"}, "scene": 0,
               "scenes": [{"nodes": [0]}],
               "nodes": [{"mesh": 0, "skin": 0, "translation": [5, 0, 0],
                          "children": [1]},
                         {"name": "j", "rotation": [0, 0, s, s]}],
               "skins": [{"joints": [1], "inverseBindMatrices": 3}],
               "meshes": [{"primitives": [{"attributes": {
                   "POSITION": 0, "JOINTS_0": 1, "WEIGHTS_0": 2}}]}],
               "accessors": [
                   {"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3"},
                   {"bufferView": 1, "componentType": 5121, "count": 3, "type": "VEC4"},
                   {"bufferView": 2, "componentType": 5126, "count": 3, "type": "VEC4"},
                   {"bufferView": 3, "componentType": 5126, "count": 1, "type": "MAT4"}],
               "bufferViews": views,
               "buffers": [{"byteLength": len(binary)}]}
        return self.load(doc, binary)

    def test_mesh_space_positions_and_rest_pose(self):
        model = self.skinned_tri()
        self.assertIsNotNone(model.skin)
        first = model.triangles[0][0][0]
        # Not shifted by the mesh node's +5 X (that was the double transform).
        self.assertAlmostEqual(first[0], 1.0, places=5)
        bones = model.skin.sample(None, 0.0)
        # Rest pose reproduces the bind pose exactly: T*R*inverse(T*R) = I.
        for got, want in zip(bones[0], IDENTITY):
            self.assertAlmostEqual(got, want, places=5)

    def test_root_joint_keeps_armature_placement_when_animated(self):
        model = self.skinned_tri()
        clip = RdmAnimation(1.0, 30, [AnimationTrack("j", [0.0, 1.0],
                                                 [(0, 0, 0, 1)] * 2,
                                                 [(0, 0, 0)] * 2)])
        bone = model.skin.sample(clip, 0.5)[0]
        # Joint unrotated under the +5 X armature. Bind point (1,0,0) is
        # (0,4,0) in joint space, so it lands at (5,4,0). Dropping the
        # armature's placement would give (0,4,0).
        x = bone[0] * 1 + bone[12]
        y = bone[1] * 1 + bone[13]
        self.assertAlmostEqual(x, 5.0, places=5)
        self.assertAlmostEqual(y, 4.0, places=5)


class LogBugRegressionTests(unittest.TestCase):
    def test_gl_texture5_defined(self):
        import gl_viewer
        self.assertEqual(gl_viewer.GL_TEXTURE5, 0x84C5)

    def test_click_without_hit_map_does_not_crash(self):
        selected = []
        viewer = mock.Mock(spec=[])
        viewer._gl = None
        viewer._hit_map = None
        viewer.screen_tris = [((0, 0, 10, 0, 0, 10), 3, 1.0)]
        viewer.selected_material = None
        viewer.render = lambda: None
        viewer.on_select = selected.append
        mesh_viewer.MeshViewer._click(viewer, 1, 1)
        self.assertEqual(selected, [3])

    def test_hit_map_background_click_selects_nothing(self):
        selected = []
        viewer = mock.Mock(spec=[])
        viewer._gl = None
        viewer._hit_map = (1, 1, 1, 1, [-1])
        viewer.selected_material = None
        viewer.on_select = selected.append
        mesh_viewer.MeshViewer._click(viewer, 0, 0)
        self.assertEqual(selected, [])

    def test_truncated_accessor_is_value_error(self):
        doc = GlbModelTests.tri_doc(None, 12, {
            "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3"})
        with self.assertRaises(ValueError):
            GlbModelTests.load(self, doc, b"\0" * 12)


class BackFaceCullingTests(unittest.TestCase):
    def test_single_sided_model_materials_cull_even_when_alpha_tested(self):
        from gl_viewer import should_cull_back_faces as cull
        base = {"double_sided": False, "shader_id": 8, "material_name": "pbr_wall",
                "shader_name": "default", "prop_type": ""}
        self.assertTrue(cull(base))
        # model_pbr USE_ALPHA_REF sets alphaMode MASK (mode=1) on every
        # shader 8 material; the engine still back-face culls single-sided walls.
        self.assertTrue(cull(base, mode=1))
        self.assertTrue(cull(base, mode=2))
        self.assertFalse(cull({**base, "double_sided": True}))
        # 117 model_plant/model_grass/model_tree/model_hair/model_skin and
        # 1800 prop_plant/prop_grass/prop_decal use CullMode CCW unless the
        # material's DOUBLE_SIDED define is set (model_common.fxh:17-22,
        # prop_plant.fx:115-121 / :1050-1054). DOUBLE_SIDED is already in
        # info["double_sided"], so single-sided plant/grass/prop materials cull.
        for info in ({"shader_id": 22}, {"material_name": "anno_plant"},
                     {"material_name": "Grass material 1"},
                     {"shader_name": "prop_grass"},
                     {"prop_type": "decal detail"}, {"shader_id": 6},
                     {"shader_name": "hair"}, {"shader_id": 11}):
            self.assertTrue(cull({**base, **info}), info)
        # State blocks with CullMode = NONE unconditionally.
        for info in ({"shader_id": 0}, {"shader_id": 4}, {"shader_id": 5},
                     {"shader_id": 19}, {"shader_name": "cloth"},
                     {"cutout": True}, {"cloth": True}):
            self.assertFalse(cull({**base, **info}), info)
        self.assertFalse(cull(base, flat=1.0))
        self.assertFalse(cull({"shader_id": 8}))  # unknown sidedness: keep both
