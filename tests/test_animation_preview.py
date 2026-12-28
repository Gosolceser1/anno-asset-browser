import os
import struct
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module
import rdm_animation


def rdm_bytes(meta=0, anim=0, order=1):
    """A minimal RDM container: preamble plus one 20-byte root record."""
    root = 0x1C
    head = bytearray(0x40)
    head[0:3] = b"RDM"
    head[3] = order
    fmt = "<" if order == 1 else ">"
    struct.pack_into(fmt + "I", head, 4, 0x14)
    struct.pack_into(fmt + "I", head, 0x10, root)
    struct.pack_into(fmt + "I", head, root + 4, meta)
    struct.pack_into(fmt + "I", head, root + 16, anim)
    return bytes(head)


def rdm_with_skeleton(joint_names, parents):
    """A minimal mesh RDM carrying one skeleton (layout from anno-editor rdm.rs)."""
    buf = bytearray(0x1C)
    # preamble: magic, little-endian marker, header size, root pointer (filled last)
    buf[0:4] = b"RDM\x01"
    struct.pack_into("<I", buf, 4, 0x14)

    def add_block(count, stride, payload):
        buf.extend(struct.pack("<II", count, stride))
        offset = len(buf)
        buf.extend(payload)
        return offset

    name_offsets = []
    for name in joint_names:
        raw = name.encode("utf-8")
        name_offsets.append(add_block(len(raw), 1, raw))
    joints_payload = bytearray()
    for index, (name_offset, parent) in enumerate(zip(name_offsets, parents)):
        record = bytearray(36)
        struct.pack_into("<I", record, 0, name_offset)
        struct.pack_into("<I", record, 32, parent & 0xFFFFFFFF)
        joints_payload += record
    joints_offset = add_block(len(joint_names), 36, bytes(joints_payload))
    skeleton = bytearray(32)
    struct.pack_into("<I", skeleton, 0, joints_offset)
    skeleton_offset = add_block(1, 32, bytes(skeleton))
    mesh = bytearray(64)
    struct.pack_into("<I", mesh, 24, 0)   # mesh record -> skeleton 0
    mesh_offset = add_block(1, 64, bytes(mesh))
    root = bytearray(20)
    struct.pack_into("<I", root, 4, mesh_offset)    # META
    struct.pack_into("<I", root, 12, skeleton_offset)  # SKIN
    buf.extend(struct.pack("<II", 1, 20))
    root_offset = len(buf)
    buf.extend(root)
    struct.pack_into("<I", buf, 0x10, root_offset)
    return bytes(buf)


def rdm_with_skeleton_parts(parts):
    """A mesh RDM with one skeleton record (part) per (names, parents) entry."""
    buf = bytearray(0x1C)
    buf[0:4] = b"RDM\x01"
    struct.pack_into("<I", buf, 4, 0x14)

    def add_block(count, stride, payload):
        buf.extend(struct.pack("<II", count, stride))
        offset = len(buf)
        buf.extend(payload)
        return offset

    skeleton_payload = bytearray()
    for joint_names, parents in parts:
        name_offsets = []
        for name in joint_names:
            raw = name.encode("utf-8")
            name_offsets.append(add_block(len(raw), 1, raw))
        joints_payload = bytearray()
        for name_offset, parent in zip(name_offsets, parents):
            record = bytearray(36)
            struct.pack_into("<I", record, 0, name_offset)
            struct.pack_into("<I", record, 32, parent & 0xFFFFFFFF)
            joints_payload += record
        joints_offset = add_block(len(joint_names), 36, bytes(joints_payload))
        skeleton = bytearray(32)
        struct.pack_into("<I", skeleton, 0, joints_offset)
        skeleton_payload += skeleton
    skin_offset = add_block(len(parts), 32, bytes(skeleton_payload))
    meshes = bytearray()
    for index in range(len(parts)):
        mesh = bytearray(64)
        struct.pack_into("<I", mesh, 24, index)   # mesh record -> its skeleton
        meshes += mesh
    mesh_offset = add_block(len(parts), 64, bytes(meshes))
    root = bytearray(20)
    struct.pack_into("<I", root, 4, mesh_offset)   # META
    struct.pack_into("<I", root, 12, skin_offset)  # SKIN
    buf.extend(struct.pack("<II", 1, 20))
    root_offset = len(buf)
    buf.extend(root)
    struct.pack_into("<I", buf, 0x10, root_offset)
    return bytes(buf)


class RdmKindTests(unittest.TestCase):
    def test_mesh_animation_and_unknown_roots_are_distinguished(self):
        self.assertEqual(rdm_animation.rdm_kind(rdm_bytes(meta=0x12E)),
                         rdm_animation.RDM_KIND_MESH)
        self.assertEqual(rdm_animation.rdm_kind(rdm_bytes(anim=0x138)),
                         rdm_animation.RDM_KIND_ANIMATION)
        self.assertEqual(rdm_animation.rdm_kind(rdm_bytes(meta=0x12E, anim=0x138)),
                         rdm_animation.RDM_KIND_MESH_ANIMATION)
        self.assertEqual(rdm_animation.rdm_kind(rdm_bytes()),
                         rdm_animation.RDM_KIND_UNKNOWN)

    def test_big_endian_and_foreign_files_are_handled(self):
        self.assertEqual(rdm_animation.rdm_kind(rdm_bytes(anim=0x138, order=0)),
                         rdm_animation.RDM_KIND_ANIMATION)
        self.assertEqual(rdm_animation.rdm_kind(b"XXXX" + bytes(60)),
                         rdm_animation.RDM_KIND_NOT_RDM)
        self.assertEqual(rdm_animation.rdm_kind(b"RDM"),
                         rdm_animation.RDM_KIND_NOT_RDM)

    def test_truncated_root_is_unknown_not_a_crash(self):
        data = bytearray(rdm_bytes(anim=0x138))
        struct.pack_into("<I", data, 0x10, 0xFFFFFF)
        self.assertEqual(rdm_animation.rdm_kind(bytes(data)),
                         rdm_animation.RDM_KIND_UNKNOWN)


class SkeletonJointTests(unittest.TestCase):
    def test_skeleton_joint_names_and_parents_are_read(self):
        data = rdm_with_skeleton(
            ["Bip01", "Bip01 Pelvis", "Bip01 Spine"],
            [0xFFFFFFFF, 0, 1])
        self.assertEqual(rdm_animation.rdm_kind(data), rdm_animation.RDM_KIND_MESH)
        names, parents = rdm_animation.skeleton_joints(data)
        self.assertEqual(names, ["Bip01", "Bip01 Pelvis", "Bip01 Spine"])
        self.assertEqual(parents, [0xFFFFFFFF, 0, 1])

    def test_every_skeleton_part_is_read(self):
        data = rdm_with_skeleton_parts([
            (["body_root", "body_head"], [0xFFFFFFFF, 0]),
            (["tail_root"], [0xFFFFFFFF]),
        ])
        names, parents = rdm_animation.skeleton_joints(data)
        self.assertEqual(names, ["body_root", "body_head", "tail_root"])
        self.assertEqual(parents, [0xFFFFFFFF, 0, 0xFFFFFFFF])

    def test_a_second_part_parent_moves_past_the_first(self):
        data = rdm_with_skeleton_parts([
            (["a"], [0xFFFFFFFF]),
            (["b", "b_child"], [0xFFFFFFFF, 0]),
        ])
        _names, parents = rdm_animation.skeleton_joints(data)
        self.assertEqual(parents, [0xFFFFFFFF, 0xFFFFFFFF, 1])

    def test_animation_only_file_has_no_skeleton(self):
        names, parents = rdm_animation.skeleton_joints(rdm_bytes(anim=0x138))
        self.assertEqual((names, parents), ([], []))

    def test_foreign_bytes_do_not_raise(self):
        self.assertEqual(rdm_animation.skeleton_joints(b"not an rdm at all"),
                         ([], []))

    def test_rig_matching_needs_most_track_names(self):
        browser = FakeBrowser({}, {})
        joints = ["Bip01", "Bip01 Pelvis", "Bip01 Spine", "Bip01 Neck"]
        self.assertTrue(browser._rig_matches(
            ["Bip01", "Bip01 Pelvis", "Bip01 Spine"], joints))
        self.assertFalse(browser._rig_matches(
            ["Bip01", "tail_01", "tail_02", "tail_03"], joints))
        self.assertFalse(browser._rig_matches([], joints))
        self.assertFalse(browser._rig_matches(["Bip01"], []))

    def test_rig_compatible_candidate_is_preferred(self):
        good = rdm_with_skeleton(["wrench_bone"], [0xFFFFFFFF])
        plain = rdm_with_skeleton(["unrelated_bone"], [0xFFFFFFFF])
        entries = {
            "data/a/rdm/wrench_lod0.rdm": ("a.rda", 0),
            "data/a/rdm/other_lod0.rdm": ("a.rda", 1),
        }
        browser = FakeBrowser(entries, {("a.rda", 0): good, ("a.rda", 1): plain})
        self.assertEqual(
            browser._pick_rig_matched(
                ["data/a/rdm/other_lod0.rdm", "data/a/rdm/wrench_lod0.rdm"],
                ["wrench_bone"]),
            "data/a/rdm/wrench_lod0.rdm")


CFG_TEXT = """<Config><ConfigType>MAIN</ConfigType>
<Models>
<Config><ConfigType>MODEL</ConfigType><FileName>data/a/rdm/base_lod0.rdm</FileName></Config>
<Config><ConfigType>MODEL</ConfigType><FileName>data/a/rdm/elevator_lod1.rdm</FileName></Config>
<Config><ConfigType>MODEL</ConfigType><FileName>data/a/rdm/other_lod0.rdm</FileName></Config>
</Models>
<Animations>
<Config><ConfigType>ANIMATION</ConfigType><FileName>data\\a\\anim\\idle_01.rdm</FileName></Config>
<Config><ConfigType>ANIMATION</ConfigType><FileName>data\\a\\anim\\elevator_down.rdm</FileName></Config>
</Animations>
<Sequences>
<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>1</SequenceID>
<Track><TrackID>1</TrackID><TrackElement><Type>0</Type>
<ModelID>2</ModelID><AnimationID>0</AnimationID></TrackElement></Track></Config>
<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>2</SequenceID>
<Track><TrackID>1</TrackID><TrackElement><Type>0</Type>
<ModelID>2</ModelID><AnimationID>1</AnimationID></TrackElement></Track></Config>
</Sequences>
</Config>
"""


class FakeBrowser(browser_module.AssetBrowser):
    """Only the state the animation-mesh resolver touches."""

    def __init__(self, entries, blobs, game="1800"):
        self.entries = entries
        self._blobs = blobs
        self._cfg_text = {}
        self.app = SimpleNamespace(game=game)

    def _read_bytes(self, archive, entry):
        return self._blobs[(archive, entry)]

    def _read_entry(self, path):
        return self._cfg_text.get(path.lower(), "")


class AnimationOwnerTests(unittest.TestCase):
    def browser(self, entries=None, blobs=None, game="1800"):
        entries = entries or {}
        blobs = blobs or {}
        return FakeBrowser(entries, blobs, game=game)

    def test_animation_list_and_sequence_mapping(self):
        index = browser_module.AssetBrowser._cfg_animation_index(
            CFG_TEXT, "data/a/anim/elevator_down.rdm")
        self.assertEqual(index, 1)
        self.assertIsNone(browser_module.AssetBrowser._cfg_animation_index(
            CFG_TEXT, "data/a/anim/missing.rdm"))
        models = ["data/a/rdm/base_lod0.rdm", "data/a/rdm/elevator_lod1.rdm",
                  "data/a/rdm/other_lod0.rdm"]
        self.assertEqual(
            browser_module.AssetBrowser._cfg_animation_model(CFG_TEXT, 0, models),
            "data/a/rdm/other_lod0.rdm")
        self.assertEqual(
            browser_module.AssetBrowser._cfg_animation_model(CFG_TEXT, 7, models), "")

    def test_animation_files_are_listed_in_cfg_order(self):
        names = browser_module.AssetBrowser._xml_animation_files(CFG_TEXT)
        self.assertEqual(names, ["idle_01.rdm", "elevator_down.rdm"])
        self.assertEqual(
            browser_module.AssetBrowser._xml_animation_files("<Config/>"), [])

    def test_record_names_normalize_case_and_lod_suffix(self):
        candidates = [
            "data/a/rdm/wrench_lod0.rdm",
            "data/a/rdm/wrench_lod1.rdm",
            "data/a/rdm/huntsman_lod2.rdm",
            "data/a/rdm/giraffe.rdm",
            "data/a/rdm/gun_boat_02_cutout.rdm",
            "data/a/rdm/gun_boat_02_lod0.rdm",
        ]
        self.assertEqual(
            browser_module.AssetBrowser._match_mesh_by_stem(candidates, "wrench"),
            "data/a/rdm/wrench_lod0.rdm")
        self.assertEqual(
            browser_module.AssetBrowser._match_mesh_by_stem(candidates, "huntsman_LOD2"),
            "data/a/rdm/huntsman_lod2.rdm")
        self.assertEqual(
            browser_module.AssetBrowser._match_mesh_by_stem(candidates, "giraffe_lod0"),
            "data/a/rdm/giraffe.rdm")
        self.assertEqual(
            browser_module.AssetBrowser._match_mesh_by_stem(candidates, "gun_boat"),
            "data/a/rdm/gun_boat_02_lod0.rdm")
        self.assertEqual(
            browser_module.AssetBrowser._match_mesh_by_stem(candidates, "organ"), "")

    def test_best_lod_never_downgrades_an_already_best_path(self):
        entries = {
            "data/a/rdm/m_lod0.rdm": ("a.rda", None),
            "data/a/rdm/m_lod1.rdm": ("a.rda", None),
        }
        browser = self.browser(entries)
        self.assertEqual(browser._best_lod("data/a/rdm/m_lod0.rdm"),
                         "data/a/rdm/m_lod0.rdm")
        self.assertEqual(browser._best_lod("data/a/rdm/m_lod1.rdm"),
                         "data/a/rdm/m_lod0.rdm")
        self.assertEqual(browser._best_lod("data/a/rdm/missing_lod0.rdm"),
                         "data/a/rdm/missing_lod0.rdm")
        self.assertEqual(browser._best_lod("data/a/rdm/plain.rdm"),
                         "data/a/rdm/plain.rdm")

    def test_best_lod_uses_the_2070_ordering(self):
        entries = {
            "data/a/rdm/m_lod3.rdm": ("a.rda", None),
            "data/a/rdm/m_lod4.rdm": ("a.rda", None),
        }
        browser = self.browser(entries, game="2070")
        self.assertEqual(browser._best_lod("data/a/rdm/m_lod3.rdm"),
                         "data/a/rdm/m_lod4.rdm")

    def test_owner_model_comes_from_the_cfg_sequence(self):
        anim = "data/a/anim/elevator_down.rdm"
        entries = {
            anim: ("a.rda", 0),
            "data/a/anim/idle_01.rdm": ("a.rda", 1),
            "data/a/rdm/base_lod0.rdm": ("a.rda", 2),
            "data/a/rdm/elevator_lod0.rdm": ("a.rda", 3),
            "data/a/rdm/other_lod0.rdm": ("a.rda", 4),
            "data/a/a.cfg": ("a.rda", 5),
        }
        browser = self.browser(entries, {("a.rda", 0): rdm_bytes(anim=0x138)})
        browser._cfg_text["data/a/a.cfg"] = CFG_TEXT
        model, cfg, reason = browser._animation_owner_model(anim, "data/a/a.cfg")
        self.assertEqual(model, "data/a/rdm/other_lod0.rdm")
        self.assertEqual(cfg, "data/a/a.cfg")
        self.assertEqual(reason, "cfg sequence")

    def test_owner_model_falls_back_to_the_folder_model_name(self):
        anim = "data/a/anim/elevator_down.rdm"
        entries = {
            anim: ("a.rda", 0),
            "data/a/rdm/base_lod0.rdm": ("a.rda", 2),
            "data/a/rdm/elevator_lod0.rdm": ("a.rda", 3),
            "data/a/a.cfg": ("a.rda", 5),
        }
        browser = self.browser(entries, {("a.rda", 0): rdm_bytes(anim=0x138)})
        browser._cfg_text["data/a/a.cfg"] = (
            "<Config><Models>"
            "<Config><ConfigType>MODEL</ConfigType>"
            "<FileName>data/a/rdm/base_lod0.rdm</FileName></Config>"
            "<Config><ConfigType>MODEL</ConfigType>"
            "<FileName>data/a/rdm/elevator_lod1.rdm</FileName></Config>"
            "</Models></Config>")
        model, cfg, reason = browser._animation_owner_model(anim, "")
        self.assertEqual(model, "data/a/rdm/elevator_lod0.rdm")
        self.assertEqual(cfg, "data/a/a.cfg")
        self.assertEqual(reason, "folder model name")

    def test_owner_model_uses_the_animation_record_name(self):
        anim = "data/s/wrench/anims/wrench_work_09.rdm"
        entries = {
            anim: ("a.rda", 0),
            "data/s/wrench/rdm/wrench_lod0.rdm": ("a.rda", 1),
        }
        browser = self.browser(entries, {("a.rda", 0): rdm_bytes(anim=0x138)})
        with mock.patch.object(
                browser_module, "parse_animation",
                return_value=SimpleNamespace(record_name="wrench", tracks=[])):
            model, _cfg, reason = browser._animation_owner_model(anim, "")
        self.assertEqual(model, "data/s/wrench/rdm/wrench_lod0.rdm")
        self.assertEqual(reason, "animation record")

    def test_mesh_rdm_is_not_redirected(self):
        mesh = "data/a/rdm/base_lod0.rdm"
        browser = self.browser({mesh: ("a.rda", 0)},
                               {("a.rda", 0): rdm_bytes(meta=0x12E)})
        self.assertEqual(browser._animation_owner_model(mesh), ("", "", ""))

    def test_unresolvable_animation_returns_empty_with_reason(self):
        anim = "data/shared_animations/a/walk_01.rdm"
        browser = self.browser({anim: ("a.rda", 0)},
                               {("a.rda", 0): rdm_bytes(anim=0x138)})
        self.assertEqual(browser._animation_owner_model(anim), ("", "", ""))


class AnimationMessageTests(unittest.TestCase):
    def test_shared_clip_message_explains_why_nothing_renders(self):
        text = browser_module.AssetBrowser._animation_only_message(
            "data/graphics/units/inhabitants/shared_animations/large/protest/"
            "walk_01.rdm", "", ["data/x/resident_lod0.rdm"], "trace-1")
        self.assertIn("reusable shared clip", text)
        self.assertNotIn("Meshes in this asset folder", text)
        self.assertIn("trace-1", text)

    def test_folder_message_lists_candidate_meshes_and_cfg(self):
        text = browser_module.AssetBrowser._animation_only_message(
            "data/a/anims/work_01.rdm", "data/a/a.cfg",
            ["data/a/rdm/a_lod0.rdm", "data/a/rdm/b_lod0.rdm"], "trace-2")
        self.assertIn("Owning cfg: data/a/a.cfg", text)
        self.assertIn("a_lod0.rdm, b_lod0.rdm", text)
        self.assertIn("trace-2", text)
        self.assertNotIn("reusable shared clip", text)


if __name__ == "__main__":
    unittest.main()
