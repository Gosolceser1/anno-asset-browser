"""Exported animations pose the joints a clip does not name as the game does.

The viewer's ``rdm_skin.SkinRig`` is the reference: both must give the same
skinning matrices for the same model, clip and pose path.
"""
import importlib.util
import os
import struct
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import glb_animation  # noqa: E402
from rdm_animation import AnimationTrack, RdmAnimation  # noqa: E402
from rdm_skin import SkinRig, mat_inverse, mat_mul, trs_matrix  # noqa: E402

HALF = 0.5 ** 0.5
NO_TURN = (0.0, 0.0, 0.0, 1.0)
TURN_X = (HALF, 0.0, 0.0, HALF)
TURN_Y = (0.0, HALF, 0.0, HALF)


def _track(name, rotation=NO_TURN, translation=(0.0, 0.0, 0.0)):
    return AnimationTrack(name, [0.0, 1.0], [rotation] * 2, [translation] * 2)


def _clip(*tracks):
    return RdmAnimation(1.0, 30, list(tracks))


def _chain_doc(*names):
    """An armature node holding a chain of joints, each turned and offset."""
    nodes = [{"name": name, "rotation": list(TURN_X), "translation": [0.0, 1.0, 0.5],
              "children": [slot + 1]} for slot, name in enumerate(names)]
    del nodes[-1]["children"]
    nodes.append({"name": "armature", "children": [0]})
    return {"asset": {"version": "2.0"}, "nodes": nodes, "scene": 0,
            "scenes": [{"nodes": [len(names)]}],
            "skins": [{"joints": list(range(len(names))), "skeleton": 0}],
            "buffers": [{"byteLength": 0}]}


def _node_matrix(node):
    return trs_matrix(node.get("translation"), node.get("rotation"))


def _world(doc, locals_):
    parents = {child: index for index, node in enumerate(doc["nodes"])
               for child in node.get("children", ())}
    worlds = []
    for index in range(len(doc["nodes"])):
        matrix = locals_[index]
        while index in parents:
            index = parents[index]
            matrix = mat_mul(locals_[index], matrix)
        worlds.append(matrix)
    return worlds


def _first_key_locals(doc, binary):
    nodes = [dict(node) for node in doc["nodes"]]
    for clip in doc.get("animations", ()):
        for channel in clip["channels"]:
            accessor = doc["accessors"][clip["samplers"][channel["sampler"]]["output"]]
            at = doc["bufferViews"][accessor["bufferView"]]["byteOffset"]
            count = {"VEC3": 3, "VEC4": 4}[accessor["type"]]
            nodes[channel["target"]["node"]][channel["target"]["path"]] = \
                struct.unpack_from(f"<{count}f", binary, at)
    return [_node_matrix(node) for node in nodes]


class UnnamedJointTests(unittest.TestCase):
    NAMES = ("hip", "spine", "head", "hat")

    def export(self, names, clip, live):
        doc, binary = _chain_doc(*names), bytearray()
        glb_animation.add_animation(doc, binary, clip)
        count = glb_animation.pose_unnamed_joints(doc, binary, clip, live)
        return doc, binary, count

    def assert_matches_viewer(self, names, clip, live):
        static = _chain_doc(*names)
        rest = [_node_matrix(node) for node in static["nodes"]]
        inverse = [mat_inverse(m) for m in _world(static, rest)[:len(names)]]
        rig = SkinRig(list(names), list(range(-1, len(names) - 1)), rest[:-1], inverse)
        expected = rig.sample(clip, 0.0, live=live)
        doc, binary, _count = self.export(names, clip, live)
        worlds = _world(doc, _first_key_locals(doc, binary))
        for slot, want in enumerate(expected):
            for a, b in zip(mat_mul(worlds[slot], inverse[slot]), want):
                self.assertAlmostEqual(a, b, places=5, msg=names[slot])

    def test_every_choice_of_unnamed_joints_matches_the_viewer(self):
        for bits in range(1, 1 << len(self.NAMES)):
            clip = _clip(*(_track(name, TURN_Y, (slot + 1.0, 0.25, 0.0))
                           for slot, name in enumerate(self.NAMES) if bits >> slot & 1))
            for live in (False, True):
                with self.subTest(named=[t.name for t in clip.tracks], live=live):
                    self.assert_matches_viewer(self.NAMES, clip, live)

    def test_only_the_first_joint_of_a_repeated_name_is_driven(self):
        clip = _clip(_track("hip", TURN_Y, (1.0, 2.0, 3.0)), _track("hat", TURN_Y))
        for live in (False, True):
            self.assert_matches_viewer(("hip", "hip", "hat"), clip, live)

    def test_a_fully_named_skeleton_keeps_its_hierarchy(self):
        clip = _clip(*(_track(name) for name in self.NAMES))
        for live in (False, True):
            doc, _binary, count = self.export(self.NAMES, clip, live)
            self.assertEqual(count, 0)
            self.assertEqual(doc["nodes"], _chain_doc(*self.NAMES)["nodes"])

    def test_a_clip_that_names_no_joint_is_dropped(self):
        # rdm4 writes such a clip without channels, which is invalid glTF.
        doc = dict(_chain_doc("hip", "spine"), animations=[{"name": "walk"}])
        glb_animation.pose_unnamed_joints(doc, bytearray(), _clip(_track("Hip")), False)
        self.assertNotIn("animations", doc)
        self.assertEqual(doc["nodes"], _chain_doc("hip", "spine")["nodes"])

    def test_one_name_drives_each_separate_skeleton(self):
        doc = _chain_doc("pin")
        doc["nodes"].append({"name": "pin"})
        doc["nodes"][1]["children"].append(2)
        doc["skins"][0]["joints"].append(2)
        glb_animation.add_animation(doc, bytearray(), _clip(_track("pin")))
        self.assertEqual({channel["target"]["node"]
                          for channel in doc["animations"][0]["channels"]}, {0, 2})

    def test_the_file_on_disk_is_rewritten_with_a_matching_buffer(self):
        clip = _clip(_track("hip"))
        doc, binary = _chain_doc("hip", "spine"), bytearray()
        glb_animation.add_animation(doc, binary, clip)
        with tempfile.TemporaryDirectory() as folder:
            path, rdm = os.path.join(folder, "out.glb"), os.path.join(folder, "clip.rdm")
            for name, data in ((path, glb_animation.write_glb(doc, binary)), (rdm, b"")):
                with open(name, "wb") as fh:
                    fh.write(data)
            with mock.patch.object(glb_animation, "parse_animation", return_value=clip):
                self.assertEqual(glb_animation.pose_unnamed_joints_file(path, rdm, True), 1)
            with open(path, "rb") as fh:
                out, out_binary, _chunks = glb_animation.read_glb(fh.read())
        self.assertEqual(out["buffers"][0]["byteLength"], len(out_binary))
        self.assertEqual(len(out["animations"][0]["channels"]), 4)


class AddonPathChoiceTests(unittest.TestCase):
    CFG = "<Config><RenderPropertyFlags>{}</RenderPropertyFlags></Config>"
    AIRSHIP, BENCH = 201458304, 134348928  # shipped airship.cfg, bench_01.cfg

    def setUp(self):
        path = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "clip_pose.py")
        spec = importlib.util.spec_from_file_location("addon_clip_pose", path)
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)

    def choose(self, flags, game="1800", mask=str(1 << 26)):
        with mock.patch.dict(os.environ, {self.module.MASK_ENV: mask}):
            return self.module.uses_live_pose(self.CFG.format(flags), game)

    def test_the_bit_the_app_hands_over_selects_the_path(self):
        self.assertTrue(self.choose(self.AIRSHIP))
        self.assertFalse(self.choose(self.BENCH))
        self.assertTrue(self.choose(self.BENCH, game="117"))

    def test_without_the_bit_the_default_path_is_used_and_reported(self):
        with self.assertLogs(self.module.log, "WARNING"):
            self.assertFalse(self.choose(self.AIRSHIP, mask=""))

    def test_a_model_takes_the_path_of_its_nearest_file(self):
        class Node(dict):
            parent = None

        outer, inner, model = Node(), Node(), Node()
        outer[self.module.LIVE_POSE_KEY] = True
        inner[self.module.LIVE_POSE_KEY] = False
        model.parent, inner.parent = inner, outer
        self.assertFalse(self.module.stored_live_pose(model, default=True))
        self.assertTrue(self.module.stored_live_pose(Node(), default=True))


if __name__ == "__main__":
    unittest.main()
