"""Engine animation rules: sequence choice and clock, motion, bone links, cloth."""
import math
import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
import anno_asset_browser as ab  # noqa: E402
import package_glb  # noqa: E402
import gl_viewer  # noqa: E402
import rdm_skin  # noqa: E402


class _Track:
    def __init__(self, length):
        self.name = "j"
        self.times = [0.0, length]
        self._length = length

    def duration(self):
        return self._length


def _clip(length):
    return types.SimpleNamespace(tracks=[_Track(length)], record_name="")


def _anim(name, scale=1, loops=0):
    return (f"<Config><ConfigType>ANIMATION</ConfigType><FileName>{name}</FileName>"
            f"<LoopCount>{loops}</LoopCount><Scale>{scale}</Scale></Config>")


def _sequence(ident, looped, elements):
    body = "".join(
        f"<TrackElement><ModelID>{m}</ModelID><AnimationID>{a}</AnimationID>"
        f"<StartTime>{s}</StartTime><EndTime>{e}</EndTime></TrackElement>"
        for m, a, s, e in elements)
    return (f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{ident}</SequenceID>"
            f"<Speed>1</Speed><Looped>{int(looped)}</Looped><Tracks>{body}</Tracks></Config>")


def _cfg(sequences):
    return ("<Models><Config><ConfigType>MODEL</ConfigType><FileName>m.rdm</FileName>"
            "<Animations>" + _anim("walk.rdm") + _anim("idle.rdm", loops=2)
            + "</Animations></Config></Models><Sequences>" + "".join(sequences)
            + "</Sequences>")


class SequenceChoiceTests(unittest.TestCase):
    def setUp(self):
        self.browser = ab.AssetBrowser.__new__(ab.AssetBrowser)

    def test_idle_wins_over_an_earlier_looped_sequence(self):
        text = _cfg([_sequence(2000, True, [(0, 0, 0, 1000)]),
                     _sequence(100691457, True, [(0, 1, 0, 2000)])])
        raw, timing = self.browser._cfg_default_animation(text, 0)
        self.assertEqual(raw, "idle.rdm")
        self.assertEqual(timing["sequence"], 100691457)
        self.assertEqual(timing["clips"][0]["loops"], 2)

    def test_every_clip_of_the_model_is_kept_in_order(self):
        text = _cfg([_sequence(1000, True, [(0, 0, 0, 1000), (0, 1, 1000, 3000)])])
        _raw, timing = self.browser._cfg_default_animation(text, 0)
        self.assertEqual([c["raw"] for c in timing["clips"]], ["walk.rdm", "idle.rdm"])
        self.assertAlmostEqual(timing["length"], 3.0)

    def test_no_looped_sequence_plays_the_first_animation_alone(self):
        text = _cfg([_sequence(5, False, [(0, 0, 0, 1000)])])
        raw, timing = self.browser._cfg_default_animation(text, 0)
        self.assertEqual(raw, "walk.rdm")
        self.assertTrue(timing["alone"])

    def test_no_looped_sequence_does_not_loop_death_or_sink_clip(self):
        die_cfg = (
            "<Config><Models><Config><ConfigType>MODEL</ConfigType>"
            "<Animations><Config><ConfigType>ANIMATION</ConfigType>"
            "<FileName>anim/ship_01_die.rdm</FileName><Scale>1</Scale>"
            "<LoopCount>0</LoopCount></Config></Animations></Config></Models>"
            "<Sequences>"
            + _sequence(16804353, False, [(0, 0, 0, 10000)])
            + "</Sequences></Config>"
        )
        raw, timing = self.browser._cfg_default_animation(die_cfg, 0)
        self.assertEqual(raw, "")
        self.assertEqual(timing, {})
        # Explicitly picking the die sequence still plays it.
        raw_picked, timing_picked = self.browser._cfg_default_animation(
            die_cfg, 0, sequence_id=16804353)
        self.assertEqual(raw_picked, "anim/ship_01_die.rdm")
        self.assertEqual(timing_picked["sequence"], 16804353)


class SequenceClockTests(unittest.TestCase):
    def test_clip_time_repeats_then_holds(self):
        self.assertAlmostEqual(rdm_skin.clip_time(2.5, 1.0, 0), 0.5)
        self.assertAlmostEqual(rdm_skin.clip_time(1.5, 1.0, 2), 0.5)
        self.assertAlmostEqual(rdm_skin.clip_time(2.5, 1.0, 2), 1.0)

    def test_clips_play_in_turn(self):
        walk, idle = _clip(1.0), _clip(2.0)
        timing = {"looped": True, "speed": 1.0, "length": 3.0, "clips": [
            {"clip": walk, "start": 0.0, "end": 1.0, "scale": 1.0, "loops": 0},
            {"clip": idle, "start": 1.0, "end": 3.0, "scale": 1.0, "loops": 0}]}
        self.assertIs(rdm_skin.sequence_pose(None, timing, 0.5)[0], walk)
        clip, local = rdm_skin.sequence_pose(None, timing, 1.5)
        self.assertIs(clip, idle)
        self.assertAlmostEqual(local, 0.5)
        self.assertIs(rdm_skin.sequence_pose(None, timing, 3.2)[0], walk)

    def test_an_endless_clip_runs_through_the_sequences_wrap(self):
        # 117 worker_lean_m_01: a 2.733 s clip in a 2.8 s sequence.
        entry = {"clip": _clip(2.0), "start": 0.0, "end": 2.5, "scale": 1.0, "loops": 0}
        timing = {"looped": True, "speed": 1.0, "length": 2.5, "clips": [entry]}

        def at(seconds):
            return rdm_skin.sequence_pose(None, timing, seconds)[1]
        self.assertAlmostEqual(at(2.4), 0.4)
        self.assertAlmostEqual(at(2.6), 0.6)     # not back at 0.1
        entry["loops"] = 1                       # one with an end starts anew
        self.assertAlmostEqual(at(2.6), 0.1)
        entry.update(loops=0, start=0.5)         # and so does a later one
        self.assertAlmostEqual(at(3.5), 0.5)

    def test_one_shot_sequence_holds_the_last_frame(self):
        clip = _clip(2.0)
        timing = {"looped": False, "speed": 1.0, "length": 2.0, "clips": [
            {"clip": clip, "start": 0.0, "end": 2.0, "scale": 1.0, "loops": 0}]}
        self.assertAlmostEqual(rdm_skin.sequence_pose(None, timing, 9.0)[1], 2.0)

    def test_short_clip_keeps_playing_instead_of_bind_pose(self):
        rider = _clip(1.0)
        timing = {"looped": True, "speed": 1.0, "length": 5.0, "clips": [
            {"clip": rider, "start": 0.0, "end": 3.0, "scale": 1.0, "loops": 0}]}
        clip, local = rdm_skin.sequence_pose(None, timing, 4.25)
        self.assertIs(clip, rider)
        self.assertAlmostEqual(local, 0.25)


class TransformerTests(unittest.TestCase):
    WHEEL = ("<Config><ConfigType>MODEL</ConfigType><Transformer>"
             "<Config><ConfigType>ANIMATION_TRANSFORM</ConfigType>"
             "<Rotation.x>0</Rotation.x><Rotation.y>0</Rotation.y>"
             "<Rotation.z>-0.087266</Rotation.z><RotationSpeed>1</RotationSpeed></Config>"
             "<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
             "<Position.x>2</Position.x></Config></Transformer>"
             "<Animations>" + _anim("a.rdm", scale=1.6) + "</Animations></Config>")

    def test_spin_axis_and_clip_scale_are_not_the_placement(self):
        parts = package_glb.orient_components(self.WHEEL)
        self.assertEqual(parts["rotation"], (0.0, 0.0, 0.0, 1.0))
        self.assertEqual(parts["scale"], (1.0, 1.0, 1.0))
        self.assertEqual(parts["position"], (2.0, 0.0, 0.0))

    def test_motion_and_bone_link_are_read(self):
        link, motion = package_glb.entry_rig(self.WHEEL)
        self.assertIsNone(link)
        self.assertAlmostEqual(motion["rotation"][2], -0.087266)
        linked = ("<Transformer><Config><ConfigType>BONELINK_TRANSFORM</ConfigType>"
                  "<ModelID>1</ModelID><BoneHash>3963261774</BoneHash></Config></Transformer>")
        self.assertEqual(package_glb.entry_rig(linked)[0],
                         package_glb.BoneLink(model=1, hash=3963261774))

    def test_1800_bone_link_reads_bone_id(self):
        linked = ("<Transformer><Config><ConfigType>BONELINK_TRANSFORM</ConfigType>"
                  "<Conditions>0</Conditions><ModelID>2</ModelID>"
                  "<SkeletonID>0</SkeletonID><BoneID>5</BoneID></Config></Transformer>")
        self.assertEqual(package_glb.entry_rig(linked)[0],
                         package_glb.BoneLink(model=2, bone=5, skeleton=0))
        # Conditions-only 117 blocks (BoneHash 0) link to nothing.
        empty = ("<Transformer><Config><ConfigType>BONELINK_TRANSFORM</ConfigType>"
                 "<Conditions>0</Conditions><ModelID>0</ModelID>"
                 "<SkeletonID>0</SkeletonID><BoneHash>0</BoneHash></Config></Transformer>")
        self.assertIsNone(package_glb.entry_rig(empty)[0])

    def test_trailing_config_type_bone_link_and_orientation(self):
        block = (
            "<Transformer>"
            "<Config><ModelID>0</ModelID><SkeletonID>0</SkeletonID>"
            "<BoneID>1</BoneID><ConfigType>BONELINK_TRANSFORM</ConfigType></Config>"
            "<Config><Position.x>2</Position.x>"
            "<ConfigType>ORIENTATION_TRANSFORM</ConfigType></Config>"
            "</Transformer>")
        link, _motion = package_glb.entry_rig(block)
        self.assertEqual(link, package_glb.BoneLink(model=0, bone=1, skeleton=0))
        self.assertEqual(package_glb.orient_components(block)["position"],
                         (2.0, 0.0, 0.0))

    def test_sub_joint_world_finds_a_joint_by_bone_id(self):
        nodes = [
            {"name": "armature", "children": [1]},
            {"name": "root", "children": [2]},
            {"name": "hook", "translation": [0.0, 2.0, 0.0]},
        ]
        skins = [{"joints": [1, 2]}]
        link = package_glb.BoneLink(model=0, bone=1, skeleton=0)
        found = package_glb.sub_joint_world(nodes, [0], skins=skins, link=link)
        self.assertIsNotNone(found)
        self.assertEqual(found[0], "hook")
        self.assertAlmostEqual(found[1][13], 2.0)
        missing = package_glb.BoneLink(model=0, bone=9, skeleton=0)
        self.assertIsNone(package_glb.sub_joint_world(nodes, [0], skins=skins,
                                                      link=missing))

    def test_apply_package_rig_hangs_on_bone_id(self):
        nodes = [
            {"name": "armature", "children": [1]},
            {"name": "root", "children": [2]},
            {"name": "hook", "translation": [0.0, 2.0, 0.0]},
        ]
        skins = [{"joints": [1, 2]}]
        identity = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
                    0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        instances = [
            ("host.rdm", "pkg.cfg", list(identity), (), ()),
            ("part.rdm", "pkg.cfg", list(identity), (), ()),
        ]
        host = package_glb.instance_key("host.rdm", "pkg.cfg", (), ())
        key_roots = {host: (nodes, 0, [0], skins, 0)}
        link = package_glb.BoneLink(model=1, bone=1, skeleton=0)
        chain = ({"kind": "bone", "host": 1, "link": link,
                  "parent": list(identity)},)

        world, extras = package_glb.apply_package_rig(
            chain, list(identity), instances, key_roots, False)

        self.assertEqual(extras["annoBoneLink"],
                         {"host": 1, "joint": "hook", "motionsAbove": 0})
        self.assertAlmostEqual(world[13], 2.0)

    def test_motion_turns_about_its_pivot(self):
        motion = {"rotation": (0.0, 0.0, -0.087266), "rotation_speed": 1.0}
        period = rdm_skin.motion_period(motion)
        self.assertAlmostEqual(period, 72.0, places=1)
        pivot = rdm_skin.mat_translation(2.0, 0.0, 0.0)
        chain = [{"world": pivot, "local": pivot, "motion": motion}]
        delta = rdm_skin.motion_delta(chain, period / 4.0)
        # The pivot itself does not move; a quarter turn later it has turned.
        self.assertAlmostEqual(delta[0] * 2.0 + delta[12], 2.0, places=5)
        self.assertAlmostEqual(abs(delta[1]), 1.0, places=3)

    def test_bone_hash_is_fnv1a(self):
        self.assertEqual(package_glb.bone_hash(""), 0x811C9DC5)
        self.assertEqual(package_glb.bone_hash("a"), 0xE40C292C)

    def test_sub_joint_world_finds_the_joint_by_name_hash(self):
        # Bone-linked package parts (117 harbor_repair_crane) hang on a host
        # joint found by FNV hash; a parameter shadowing bone_hash() once made
        # this raise "'int' object is not callable" and failed the preview.
        nodes = [
            {"name": "root", "children": [1]},
            {"name": "hook", "translation": [0.0, 2.0, 0.0]},
        ]
        found = package_glb.sub_joint_world(nodes, [0], package_glb.bone_hash("hook"))
        self.assertIsNotNone(found)
        name, world = found
        self.assertEqual(name, "hook")
        self.assertAlmostEqual(world[13], 2.0)
        self.assertIsNone(package_glb.sub_joint_world(nodes, [0], 12345))


class ClothTests(unittest.TestCase):
    def test_cloth_draws_both_faces(self):
        info = {"double_sided": False, "shader_id": 8, "material_name": "sail"}
        self.assertTrue(gl_viewer.should_cull_back_faces(info))
        self.assertFalse(gl_viewer.should_cull_back_faces(dict(info, cloth=True)))


if __name__ == "__main__":
    unittest.main()


class ShaderTableTests(unittest.TestCase):
    def test_tables_are_per_game(self):
        self.assertEqual(ab.anno_shader("117", 20)[0], "vertex_anim")
        self.assertEqual(ab.anno_shader("1800", 16), ("planet", "model_planet.fx"))
        # 1800 MODEL table ids 15 Video, 19 Impostor, 20 Houdini Vertex
        # Animation exist in the installed exe (0x141cb0260 table
        # 0x145f24700..0x145f24850); the Old project had no 1800 id 20.
        self.assertEqual(ab.anno_shader("1800", 15), ("video", "model_video.fx"))
        self.assertEqual(ab.anno_shader("1800", 19),
                         ("impostor", "model_impostor.fx"))
        self.assertEqual(ab.anno_shader("1800", 20),
                         ("vertex_anim", "model_vertex_anim.fx"))
        self.assertEqual(ab.anno_shader("117", 12)[1], "model_hair.fx")
        self.assertEqual(ab.anno_shader("117", 99), ("", ""))
        # 117 MODEL/DECAL tables are class-specific (installed exe):
        # MODEL 2 Glass, 18 Low-Poly, 24 Terrain, 26 Ocean Decal; DECAL 2
        # Terrain-Baked.
        self.assertEqual(ab.anno_shader("117", 18),
                         ("lowpoly", "model_lowpoly.fx"))
        self.assertEqual(ab.anno_shader("117", 24),
                         ("terrain", "model_terrain.fx"))
        self.assertEqual(ab.anno_shader("117", 26),
                         ("decal", "model_ocean_decal.fx"))
        self.assertEqual(ab.anno_shader("117", 2, "model"),
                         ("glass", "model_glass.fx"))
        self.assertEqual(ab.anno_shader("117", 2, "decal"),
                         ("decal", "decal_terrain.fx"))
        self.assertEqual(ab.anno_shader("117", 0, "cloth"),
                         ("cloth", "cloth.fx"))
        self.assertEqual(ab.anno_shader("117", 1, "decal"),
                         ("decal", "decal_pbr.fx"))


class ShaderKindTests(unittest.TestCase):
    def test_water_glass_decal_get_their_own_path(self):
        self.assertEqual(gl_viewer.shader_kind({"shader_name": "liquid"}), 1)
        self.assertEqual(gl_viewer.shader_kind({"shader_name": "glass"}), 2)
        self.assertEqual(gl_viewer.shader_kind({"shader_name": "decal"}), 3)
        self.assertEqual(gl_viewer.shader_kind({"shader_name": "default"}), 0)
        self.assertIn("u_kind", gl_viewer._FRAGMENT_SHADER)
        self.assertIn("u_time", gl_viewer._MAIN_UNIFORMS)
