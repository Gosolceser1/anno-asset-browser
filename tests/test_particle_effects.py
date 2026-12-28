"""Anno 1800 particle effects: .rdp reader, sequence gating and sprite quads.

User report (Heavy 06, Advanced Weapons): "missing effects" - the viewer drew
only overlay markers. Rules ported from anno-editor formats/src/rdp.rs and
src/model/playback.rs, checked against the 1800 shader data/shaders/fx/
particle.fx and all 307 shipped 1800 effects (docs/shared/engine/game-data-scan.md).
"""
import math
import os
import struct
import sys
import unittest
from array import array

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import cfg_text  # noqa: E402
import package_glb  # noqa: E402
import particle_assets  # noqa: E402
import particle_playback as pp  # noqa: E402
import particle_rdp  # noqa: E402
import scene_markers  # noqa: E402

VERTEX = pp.VERTEX_FLOATS
QUAD = 6 * VERTEX
IDENTITY = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


def blob(name, data):
    return (f"<{name}>".encode() + b"CDATA[" + struct.pack("<I", len(data)) + data
            + b"]</>\r\n")


def sample_rdp(looped=True, additive=True, color_boost=0, view_aligned=1, extra=b"",
               self_occlusion=False):
    """Two particles over four frames of 125 ms: particle 0 lives frames
    0..2, particle 1 is born on frame 3 and lives across the seam to 1."""
    b = bytearray()
    b += b"<FrameCount>4</>\r\n<FrameTime>125.000000</>\r\n"
    b += f"<Looped>{int(looped)}</>\r\n".encode()
    b += f"<ParticleCount>2</>\r\n<SelfOcclusion>{int(self_occlusion)}</>\r\n".encode()
    b += b"<Lighting>0</>\r\n"
    b += b"<MaxScale>2</>\r\n<Center><x>1</>\r\n<y>0</>\r\n<z>0</>\r\n</>\r\n"
    b += b"<Extents><x>2</>\r\n<y>0.000000</>\r\n<z>1</>\r\n</>\r\n"
    b += b"<TexturePath>data\\a\\atlas.psd</>\r\n"
    b += b"<Materials><Material>\r\n<Order>0</>\r\n"
    b += f"<ColorBoost>{color_boost}.000000</>\r\n<ViewAligned>{view_aligned}</>\r\n".encode()
    b += b"<cropUVWH><w>0.5</>\r\n<x>0</>\r\n<y>0</>\r\n<z>0.5</>\r\n</>\r\n"
    b += f"<Additive>{int(additive)}</>\r\n".encode()
    b += b"<Unknown><Deep>3</>\r\n</>\r\n" + extra + b"</>\r\n</>\r\n"
    b += blob("P_Starts", struct.pack("<2H", 0, 3))
    b += blob("P_Ends", struct.pack("<2H", 2, 1))
    b += blob("P_Materials", bytes([0, 0]))
    b += b"<TotalTickCount>6</>\r\n"
    positions = [(0, 0, 0), (32767, 0, 0), (-32767, 0, 32767),
                 (0, 0, 0), (16384, 0, 0), (32767, 0, 0)]
    b += blob("T_Positions", b"".join(struct.pack("<3h", *p) for p in positions))
    b += blob("T_Rotations", bytes(18))
    b += blob("T_Scales", bytes([255, 255, 255] * 6))
    # Stored B, G, R, A.
    b += blob("T_Colors", bytes([0, 0, 255, 255] * 6))
    return bytes(b)


class RdpReaderTest(unittest.TestCase):
    def test_what_is_made_ready_is_what_the_card_would_get(self):
        ready, plain = (particle_rdp.parse_rdp(sample_rdp()) for _ in range(2))
        ready.make_ready()
        self.assertEqual(ready.tick_texels(), array("f", plain.tick_texels()))

    def test_header_materials_and_ticks(self):
        rdp = particle_rdp.parse_rdp(sample_rdp())
        self.assertEqual((rdp.frame_count, rdp.looped), (4, True))
        self.assertAlmostEqual(rdp.duration, 0.5)
        self.assertEqual(rdp.texture_path, "data\\a\\atlas.psd")
        material = rdp.materials[0]
        self.assertTrue(material.additive)
        self.assertEqual(material.view_aligned, 1)
        # Vector children in any order; "0.000000" counts read as 0.
        self.assertEqual(material.crop, (0.0, 0.0, 0.5, 0.5))
        self.assertEqual(material.color_boost, 0)
        self.assertEqual([rdp.life(0), rdp.life(1)], [3, 3])
        # -1..1 of center +- extents; an extent of 0 keeps the centre.
        self.assertAlmostEqual(rdp.positions[1][0], 3.0, places=4)
        self.assertAlmostEqual(rdp.positions[2][0], -1.0, places=4)
        self.assertAlmostEqual(rdp.positions[2][2], 1.0, places=4)
        self.assertEqual(rdp.scales[0], (2.0, 2.0, 2.0))
        self.assertEqual(rdp.colors[0], (1.0, 0.0, 0.0, 1.0))

    def test_inconsistent_files_are_refused(self):
        data = sample_rdp()
        with self.assertRaises(particle_rdp.RdpError):
            particle_rdp.parse_rdp(data.replace(b"<TotalTickCount>6", b"<TotalTickCount>7"))
        with self.assertRaises(particle_rdp.RdpError):
            # Particle 1 starts on frame 3.
            particle_rdp.parse_rdp(data.replace(b"<FrameCount>4", b"<FrameCount>3"))
        with self.assertRaises(particle_rdp.RdpError):
            particle_rdp.parse_rdp(data.replace(b"<MaxScale>", b"<NotScale>"))

    def test_color_boost_curve(self):
        material = particle_rdp.Material(color_boost=29)
        self.assertAlmostEqual(material.boost, 1.0 + (29 * 0.07) ** 2.2)
        self.assertEqual(particle_rdp.Material().boost, 1.0)

    def test_rotation_of_zero_angles_is_identity(self):
        self.assertEqual(particle_rdp.rotation((0.0, 0.0, 0.0)), (0.0, 0.0, 0.0, 1.0))
        q = particle_rdp.rotation((0.0, math.pi, 0.0))
        self.assertAlmostEqual(abs(q[1]), 1.0, places=6)


class RdpFrameTest(unittest.TestCase):
    def test_looped_effect_wraps_and_seam_particle_lives(self):
        rdp = particle_rdp.parse_rdp(sample_rdp())
        # Frame 1.5 (0.1875 s): particle 0 on its tick 0.5 + (1 - 1) = 1.5 - 1.
        live = rdp.frame(0.1875)
        indices = sorted(p.index for p in live)
        self.assertIn(0, indices)
        self.assertIn(1, indices)  # born on frame 3, alive across the seam
        again = rdp.frame(0.1875 + rdp.duration)
        self.assertEqual([p.position for p in live], [p.position for p in again])

    def test_one_shot_effect_ends(self):
        rdp = particle_rdp.parse_rdp(sample_rdp(looped=False))
        self.assertTrue(rdp.frame(0.2))
        self.assertEqual(rdp.frame(rdp.duration), [])
        self.assertEqual(rdp.frame(-0.01), [])

    def test_ticks_blend_between_frames(self):
        rdp = particle_rdp.parse_rdp(sample_rdp())
        # Particle 0 alone is born on frame 0, so its lerp is 0 and it sits
        # one frame back: at frame 1.5 it is half way from tick 0 to tick 1.
        live = {p.index: p for p in rdp.frame(1.5 * 0.125)}
        self.assertAlmostEqual(live[0].position[0], 2.0, places=3)
        self.assertAlmostEqual(live[0].age, 0.5, places=6)


def sequence_cfg(disable, particle_track=""):
    return ("<Config><Sequences><Config><ConfigType>SEQUENCE</ConfigType>"
            f"<SequenceID>3000</SequenceID><Looped>1</Looped><Speed>1</Speed>"
            f"<DisableEffects>{disable}</DisableEffects>"
            "<Track><TrackID>1</TrackID><TrackElement><Type>2</Type><StartTime>0</StartTime>"
            "<EndTime>10000</EndTime><Condition>64</Condition></TrackElement></Track>"
            + particle_track + "</Config></Sequences></Config>")


PARTICLE_TRACK = ("<Track><TrackID>2</TrackID><TrackElement><Type>1</Type>"
                  "<StartTime>2000</StartTime><EndTime>4000</EndTime>"
                  "<ParticleID>1</ParticleID></TrackElement></Track>")


class SequenceGatingTest(unittest.TestCase):
    def test_sequence_reads_disable_effects_and_particle_elements(self):
        (sequence,) = cfg_text.cfg_sequences(sequence_cfg(1, PARTICLE_TRACK))
        self.assertTrue(sequence["disable_effects"])
        self.assertEqual(sequence["particles"], [{"particle": 1, "start": 2.0, "end": 4.0}])
        self.assertEqual(sequence["conditions"], 64)
        self.assertEqual(sequence["clips"], [])

    def plan(self, record, cfg):
        (sequence,) = cfg_text.cfg_sequences(cfg)
        named = {clip["particle"] for clip in sequence["particles"]}
        return pp.plan_run(record, sequence, named)

    def test_disable_effects_stops_no_particles(self):
        # Anno1800.exe reads DisableEffects only for the model glow bit and
        # the effect clock (sub_141cbf5d0 -> ZDG::vfunc11). The 117 grove's
        # fires, under Neutral Idle 1 with DisableEffects, were off.
        cfg = sequence_cfg(1, PARTICLE_TRACK)
        own, _ = self.plan({"index": 0}, cfg)
        self.assertEqual(own["mode"], pp.RUN_OWN)
        started, _ = self.plan({"index": 1}, cfg)
        self.assertEqual(started["mode"], pp.RUN_CLIP)
        self.assertEqual(started["windows"], [[2.0, 4.0]])

    def test_what_an_entry_says_is_handed_out_as_a_copy(self):
        block = ("<Alpha>0.5</Alpha><SubImageSize><x>2</x><y>3</y></SubImageSize>")
        first = pp.particle_entry_fields(block)
        first["tint"][3] = 9.0
        first["subImages"].clear()
        first.pop("soft")
        again = pp.particle_entry_fields(block)
        self.assertEqual((again["tint"][3], again["subImages"], again["soft"]),
                         (0.5, [2, 3, 6], False))

    def test_own_effects_run_and_visibility_gates(self):
        cfg = sequence_cfg(0)
        run, _ = self.plan({"index": 0, "shownIf": 64}, cfg)
        self.assertEqual(run["mode"], pp.RUN_OWN)
        hidden, _ = self.plan({"index": 0, "shownIf": 32}, cfg)
        self.assertEqual(hidden["mode"], pp.RUN_OFF)
        self.assertIn("VISIBILITY_TRANSFORM needs 32", hidden["reason"])
        nothing, _ = pp.plan_run({"index": 0, "shownIf": 32}, None, set())
        self.assertEqual(nothing["mode"], pp.RUN_OWN)

    def test_color_transform_tints_and_clears(self):
        config = ("<Config><ConfigType>COLOR_TRANSFORM</ConfigType><Conditions>0</Conditions>"
                  "<State><Color.r>1</Color.r><Color.g>0.5</Color.g><Color.b>1</Color.b>"
                  "<Color.a>{}</Color.a><Condition>0</Condition></State></Config>")
        run, tint = pp.plan_run({"index": 0, "tint": [1, 1, 1, 0.8],
                                 "colorTransform": config.format("0.5")}, None, set())
        self.assertEqual(run["mode"], pp.RUN_OWN)
        self.assertEqual(tint, [1.0, 0.5, 1.0, 0.4])
        clear, _ = pp.plan_run({"index": 0, "colorTransform": config.format("0")}, None, set())
        self.assertEqual(clear["mode"], pp.RUN_OFF)

    def test_bone_link_fields(self):
        block = ("<Config><ConfigType>PARTICLE</ConfigType><Transformer><Config>"
                 "<ConfigType>BONELINK_TRANSFORM</ConfigType><ModelID>5</ModelID>"
                 "<BoneHash>123</BoneHash></Config></Transformer></Config>")
        fields = pp.particle_entry_fields(block)
        self.assertEqual(fields["boneLink"], {"model": 5, "joint": "hash 123"})
        run, _ = pp.plan_run(dict(fields, index=0), None, set())
        self.assertEqual(run["mode"], pp.RUN_OWN)
        # 1800 particle entries name the joint by index (heavy_06's ladles).
        by_index = block.replace("<BoneHash>123</BoneHash>", "<SkeletonID>0</SkeletonID>"
                                 "<BoneID>8</BoneID>")
        self.assertEqual(pp.particle_entry_fields(by_index)["boneLink"],
                         {"model": 5, "joint": "bone 8"})
        none = block.replace("123", "4294967295")
        self.assertNotIn("boneLink", pp.particle_entry_fields(none))

    def test_joints_resolve_by_index_and_hash(self):
        # heavy_06: ModelID 1, BoneID 8 is part02_lil_c_01_Baked (a molten pot).
        names = ["part02_lil_c_002_Baked", "part02_root", "part02_lil_c_01_Baked"]
        hosts = {("a.cfg", 1): 2}
        records = [
            {"cfg": "A.cfg", "index": 0, "run": {"mode": "own"},
             "boneLink": {"model": 1, "joint": "bone 2"}},
            {"cfg": "a.cfg", "index": 1, "run": {"mode": "own"},
             "boneLink": {"model": 1, "joint": f"hash {package_glb.bone_hash('part02_root')}"}},
            {"cfg": "a.cfg", "index": 2, "run": {"mode": "own"},
             "boneLink": {"model": 1, "joint": "bone 9"}},
            {"cfg": "a.cfg", "index": 3, "run": {"mode": "own"},
             "boneLink": {"model": 4, "joint": "bone 0"}},
        ]
        reads, lines = [], []
        pp.hang_on_joints(records, hosts, lambda placement: reads.append(placement) or names,
                          log=lambda message, **fields: lines.append(message))
        self.assertEqual(records[0]["joint"], {"placement": 2, "name": "part02_lil_c_01_Baked"})
        self.assertEqual(records[1]["joint"]["name"], "part02_root")
        self.assertEqual(reads, [2])
        self.assertEqual(records[2]["run"]["mode"], pp.RUN_OFF)
        self.assertIn("bone 9 is not a joint of model 1 (3 joints)", records[2]["run"]["reason"])
        self.assertIn("model 4, which is not placed", records[3]["run"]["reason"])
        self.assertEqual(lines.count("effect joint unresolved"), 2)

    def test_clip_windows_run_at_the_sequence_speed(self):
        # Speed 0.5: the 2-4 s window is 4-8 s of playback, and the effect
        # inside it still ages in viewer seconds.
        run = {"mode": pp.RUN_CLIP, "windows": [[2.0, 4.0]], "length": 10.0,
               "looped": True, "speed": 0.5}
        self.assertIsNone(pp.effect_time(run, 3.0))
        self.assertAlmostEqual(pp.effect_time(run, 5.0), 1.0)
        self.assertIsNone(pp.effect_time(run, 8.5))
        self.assertAlmostEqual(pp.effect_time(run, 25.0), 1.0)   # wraps at 20 s

    def test_clip_windows_follow_the_sequence_clock(self):
        run = {"mode": pp.RUN_CLIP, "windows": [[2.0, 4.0]], "length": 10.0, "looped": True}
        self.assertIsNone(pp.effect_time(run, 1.0))
        self.assertAlmostEqual(pp.effect_time(run, 3.0), 1.0)
        self.assertAlmostEqual(pp.effect_time(run, 13.5), 1.5)  # wrapped
        self.assertIsNone(pp.effect_time(run, 4.5))
        held = dict(run, windows=[[2.0, 10.0]])
        self.assertAlmostEqual(pp.effect_time(held, 9.99), 7.99)
        self.assertEqual(pp.effect_time({"mode": pp.RUN_OWN}, 7.0), 7.0)
        self.assertIsNone(pp.effect_time({"mode": pp.RUN_OFF}, 7.0))

    def test_plan_runs_reads_each_cfg_once_and_logs(self):
        cfg = sequence_cfg(1, PARTICLE_TRACK)
        reads, lines = [], []
        records = [{"cfg": "a.cfg", "index": 0}, {"cfg": "a.cfg", "index": 1}]
        pp.plan_runs(records, lambda path: reads.append(path) or cfg, 3000,
                     log=lambda message, **fields: lines.append(fields))
        self.assertEqual(reads, ["a.cfg"])
        self.assertEqual([r["run"]["mode"] for r in records], [pp.RUN_OWN, pp.RUN_CLIP])
        self.assertEqual([line["mode"] for line in lines], ["own", "clip"])


class EntryFieldsTest(unittest.TestCase):
    BLOCK = ("<Config><ConfigType>PARTICLE</ConfigType><Transformer>"
             "<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
             "<Position.x>1</Position.x><Position.y>2</Position.y><Position.z>3</Position.z>"
             "<Scale>2</Scale></Config>"
             "<Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType><Conditions>64</Conditions>"
             "</Config></Transformer><Name></Name>"
             "<FileName>data\\fx\\smoke.rdp</FileName><TimeScale>6.000000</TimeScale>"
             "<Color><x>1</x><y>0.5</y><z>0.25</z></Color><Alpha>0.88</Alpha>"
             "<SubImageSize><x>4</x><y>2</y></SubImageSize></Config>")

    def test_fields(self):
        fields = pp.particle_entry_fields(self.BLOCK)
        self.assertEqual(fields["timeScale"], 6.0)
        self.assertEqual(fields["tint"], [1.0, 0.5, 0.25, 0.88])
        self.assertEqual(fields["shownIf"], 64)
        self.assertEqual(fields["subImages"], [4, 2, 8])

    def test_collector_adds_effect_fields_only_when_asked(self):
        text = "<Config><Particles>" + self.BLOCK + "</Particles></Config>"
        plain = scene_markers.collect_scene_markers(
            "a.cfg", read_entry=lambda _p: text, engine_cfg_path=lambda p: p)
        self.assertNotIn("matrix", plain["particles"][0])
        rich = scene_markers.collect_scene_markers(
            "a.cfg", read_entry=lambda _p: text, engine_cfg_path=lambda p: p, effects=True)
        record = rich["particles"][0]
        self.assertEqual((record["cfg"], record["index"]), ("a.cfg", 0))
        self.assertEqual(record["matrix"][12:15], [1.0, 2.0, 3.0])
        self.assertEqual(record["matrix"][0], 2.0)

    def test_collector_keeps_every_joint_hung_entry(self):
        # heavy_06 hangs ten pots' effects at one offset on ten joints.
        hung = self.BLOCK.replace(
            "<Transformer>", "<Transformer>"
            "<Config><ConfigType>BONELINK_TRANSFORM</ConfigType>"
            "<ModelID>1</ModelID><BoneID>{}</BoneID></Config>", 1)
        text = ("<Config><Particles>" + hung.format(0) + hung.format(1)
                + "</Particles></Config>")
        found = scene_markers.collect_scene_markers(
            "a.cfg", read_entry=lambda _p: text, engine_cfg_path=lambda p: p, effects=True)
        self.assertEqual([r["boneLink"]["joint"] for r in found["particles"]],
                         ["bone 0", "bone 1"])
        self.assertEqual(found["particles"][0]["local"][12:15], [1.0, 2.0, 3.0])

    def test_mirror_maps_the_matrix_into_the_package(self):
        record = {"pos": [1.0, 2.0, 3.0], "matrix": list(IDENTITY[:12]) + [1.0, 2.0, 3.0, 1.0]}
        flipped = package_glb.mirror_scene_markers({"particles": [record]})["particles"][0]
        self.assertEqual(flipped["pos"], [-1.0, 2.0, 3.0])
        self.assertEqual(flipped["matrix"][0], -1.0)
        self.assertEqual(flipped["matrix"][12], -1.0)
        self.assertEqual(flipped["matrix"][5], 1.0)
        self.assertTrue(flipped["mirrored"])


class SpriteTest(unittest.TestCase):
    CAMERA = {"right": (1.0, 0.0, 0.0), "up": (0.0, 1.0, 0.0),
              "view": IDENTITY[:14] + [-10.0, 1.0]}

    def batches(self, rdp, tint=(1.0, 1.0, 1.0, 1.0), matrix=IDENTITY):
        live = rdp.frame(0.1875)
        emitter = {"matrix": matrix, "tint": tint, "subImages": None, "time": 0.1875,
                   "textures": {0: "atlas"}}
        return pp.sprite_batches(rdp, live, emitter, self.CAMERA, {"atlas": (64, 64)})

    def corners(self, batch):
        """The corners the GPU builds from *batch*'s sprite records."""
        return pp.corner_vertices(batch, self.CAMERA)

    def test_facing_quads_lie_in_the_view_plane(self):
        rdp = particle_rdp.parse_rdp(sample_rdp())
        (batch,) = self.batches(rdp)
        self.assertTrue(batch.additive)
        self.assertFalse(batch.lit)
        for quad in range(batch.quad_count):
            zs = {round(self.corners(batch)[quad * QUAD + i + 2], 6) for i in range(0, QUAD, VERTEX)}
            self.assertEqual(len(zs), 1)  # a facing quad is flat in view depth
        xs = [self.corners(batch)[i] for i in range(0, QUAD, VERTEX)]
        self.assertAlmostEqual(max(xs) - min(xs), 2.0, places=4)  # 2 m wide

    def test_emitter_scale_grows_facing_quads(self):
        rdp = particle_rdp.parse_rdp(sample_rdp())
        scaled = [3.0, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, 1.0]
        (batch,) = self.batches(rdp, matrix=scaled)
        xs = [self.corners(batch)[i] for i in range(0, QUAD, VERTEX)]
        self.assertAlmostEqual(max(xs) - min(xs), 6.0, places=4)

    def test_crop_insets_a_texel_and_covering_takes_boost(self):
        rdp = particle_rdp.parse_rdp(sample_rdp(additive=False, color_boost=20))
        (batch,) = self.batches(rdp, tint=(0.5, 0.5, 0.5, 0.5))
        self.assertFalse(batch.additive)
        us = [self.corners(batch)[i + 3] for i in range(0, QUAD, VERTEX)]
        self.assertAlmostEqual(min(us), 1.0 / 64)
        self.assertAlmostEqual(max(us), 0.5 - 1.0 / 64)
        red, alpha = self.corners(batch)[5], self.corners(batch)[8]
        # particle.fx:200-203: boost x tint, unclamped (HDR target).
        self.assertGreater(rdp.materials[0].boost * 0.5, 1.0)
        self.assertAlmostEqual(red, 0.5 * rdp.materials[0].boost, places=5)
        self.assertLessEqual(alpha, 0.5)

    def test_lit_sprites_carry_sphere_normals(self):
        # functions_particle.fxh:567: corner normals bend 0.8 toward the
        # centre-to-corner direction; the quad faces the camera (+z here).
        b = bytearray(sample_rdp())
        b = bytes(b).replace(b"<Lighting>0</>", b"<Lighting>1</>")
        rdp = particle_rdp.parse_rdp(b)
        (batch,) = self.batches(rdp)
        self.assertTrue(batch.lit)
        for i in range(0, QUAD, VERTEX):
            nx, ny, nz = self.corners(batch)[i + 12:i + 15]
            self.assertAlmostEqual(nx * nx + ny * ny + nz * nz, 1.0, places=5)
            self.assertGreater(nz, 0.0)                 # still faces the camera
            self.assertGreater(abs(nx), 0.5)            # leans out to its corner

    def test_clear_particles_are_dropped(self):
        rdp = particle_rdp.parse_rdp(sample_rdp())
        self.assertEqual(self.batches(rdp, tint=(1.0, 1.0, 1.0, 0.01)), [])

    def test_flipbook_frames(self):
        movie = particle_rdp.Material(movie_fps=0.0, movie_tex_path="m.psd")
        grid = pp.flipbook_grid(None, (1500, 100))
        self.assertEqual(grid, (15, 1, 15))
        first, after_first, lerp = pp.particle_uv(movie, grid, (1500, 100), 0.0, 0, 0.0,
                                                  30.0)
        self.assertAlmostEqual(first[0], 0.5 / 1500)
        self.assertAlmostEqual(after_first[0], 1 / 15 + 0.5 / 1500)
        self.assertEqual(lerp, 0.0)
        last, _after, lerp = pp.particle_uv(movie, grid, (1500, 100), 0.0, 0, 30.0, 30.0)
        self.assertAlmostEqual(last[0], 14 / 15 + 0.5 / 1500)
        self.assertAlmostEqual(lerp, 0.0)  # the last frame shows unmixed
        # A third of the way through life: frame 14 * 1/3 = 4.67, between 4 and 5.
        rect, after, lerp = pp.particle_uv(movie, grid, (1500, 100), 0.0, 0, 10.0, 30.0)
        self.assertAlmostEqual(rect[0], 4 / 15 + 0.5 / 1500)
        self.assertAlmostEqual(after[0], 5 / 15 + 0.5 / 1500)
        self.assertAlmostEqual(lerp, 14 / 3 - 4)
        looping = particle_rdp.Material(movie_fps=15.0, movie_tex_path="m.psd")
        rect, after, lerp = pp.particle_uv(looping, grid, None, 1.0 - 1 / 30, 0, 0.0, 30.0)
        self.assertAlmostEqual(rect[0], 14 / 15)  # frame 14.5: mixing 14 into 0
        self.assertAlmostEqual(after[0], 0.0)
        self.assertAlmostEqual(lerp, 0.5)
        still, still_next, lerp = pp.particle_uv(particle_rdp.Material(), grid, (64, 64),
                                                 0.0, 0, 0.0, 30.0)
        self.assertEqual((still_next, lerp), (still[:2], 0.0))

    def test_draw_order_covering_far_to_near_then_additive(self):
        a = pp.SpriteBatch("a", True, False, -1.0, 0)
        b = pp.SpriteBatch("b", False, False, -2.0, 0)
        c = pp.SpriteBatch("c", False, False, -9.0, 0)
        self.assertEqual([x.texture_key for x in pp.ordered([a, b, c])], ["c", "b", "a"])


class SelfOcclusionTest(unittest.TestCase):
    """functions_particle.fxh GetSelfOcclusion and particle.fx's use of it
    (enabled for SelfOcclusion && !Additive, the 1800
    system's byte P+0x41). sample_rdp: centre (1, 0, 0), extents
    (2, 0 -> MIN_EXTENT, 1)."""

    SUN = (1.0, 0.0, 0.0)
    LIGHT = {"ambient": (0.5, 0.5, 0.5), "diffuse": (1.0, 1.0, 1.0), "sun_dir": SUN}

    def batch(self, additive=False, self_occlusion=True):
        rdp = particle_rdp.parse_rdp(sample_rdp(additive=additive, self_occlusion=self_occlusion))
        emitter = {"matrix": IDENTITY, "tint": (1.0, 1.0, 1.0, 1.0), "subImages": None,
                   "time": 0.0, "textures": {0: "atlas"}}
        (batch,) = pp.material_batches(rdp, emitter, SpriteTest.CAMERA, {"atlas": (64, 64)})
        return rdp, batch

    def test_flag_is_read_and_gated_by_additive(self):
        rdp, batch = self.batch()
        self.assertTrue(rdp.self_occlusion)
        self.assertTrue(batch.occluded)
        self.assertFalse(self.batch(additive=True)[1].occluded)
        self.assertFalse(self.batch(self_occlusion=False)[1].occluded)

    def test_occlusion_follows_the_centre_toward_the_sun(self):
        rdp, _batch = self.batch()
        self.assertEqual(rdp.occlusion_extents[1], particle_rdp.MIN_EXTENT)
        # At the centre: half; the centre one extent sunward: fully shaded.
        self.assertAlmostEqual(pp.self_occlusion(IDENTITY, rdp, (1.0, 0.0, 0.0), self.SUN), 0.5)
        self.assertAlmostEqual(pp.self_occlusion(IDENTITY, rdp, (-1.0, 0.0, 0.0), self.SUN), 1.0)
        self.assertAlmostEqual(pp.self_occlusion(IDENTITY, rdp, (2.0, 0.0, 0.0), self.SUN), 0.25)
        self.assertEqual(pp.self_occlusion(IDENTITY, rdp, (5.0, 0.0, 0.0), self.SUN), 0.0)

    def test_placement_moves_and_scales_the_volume(self):
        rdp, _batch = self.batch()
        moved = IDENTITY[:12] + [10.0, 0.0, 0.0, 1.0]
        doubled = [2.0 if i in (0, 5, 10) else v for i, v in enumerate(IDENTITY)]
        self.assertAlmostEqual(pp.self_occlusion(moved, rdp, (11.0, 0.0, 0.0), self.SUN), 0.5)
        # Centre at x 2, reach 4: one metre sunward of the side is 0.5 + 1/8.
        self.assertAlmostEqual(pp.self_occlusion(doubled, rdp, (1.0, 0.0, 0.0), self.SUN), 0.625)

    def test_light_darkens_only_the_diffuse_term(self):
        _rdp, batch = self.batch()
        self.assertEqual(pp.sprite_light(batch, (0, 0, 1), 0.0, self.LIGHT),
                         (pp.UNLIT_BRIGHTNESS,) * 3)
        self.assertAlmostEqual(pp.sprite_light(batch, (0, 0, 1), 1.0, self.LIGHT)[0],
                               pp.AMBIENT_FACTOR)
        self.assertAlmostEqual(pp.sprite_light(batch, (0, 0, 1), 0.25, None)[0],
                               pp.UNLIT_BRIGHTNESS)   # no sun: no occlusion
        _rdp, additive = self.batch(additive=True)
        self.assertEqual(pp.sprite_light(additive, (0, 0, 1), 1.0, self.LIGHT),
                         (pp.UNLIT_BRIGHTNESS,) * 3)

    def test_gpu_shader_carries_the_formula(self):
        import gl_particles
        self.assertIn("u_occlude", gl_particles.UNIFORMS)
        self.assertIn("dot((centre - world) / reach, u_sun) * 0.5 + 0.5", gl_particles.VERTEX_SHADER)
        self.assertIn("diffuse *= clamp(1.0 - v_occlusion, 0.0, 1.0)", gl_particles.FRAGMENT_SHADER)


class Picture:
    """Stands for a decoded texture."""


class LoaderTest(unittest.TestCase):
    def test_a_texture_is_kept_while_a_package_uses_it(self):
        cache, decoded = particle_assets.EffectCache(), []

        def decode(key):
            decoded.append(key)
            return Picture()

        first = cache.image("a.dds", decode)
        self.assertIs(cache.image("a.dds", decode), first)
        self.assertEqual(decoded, ["a.dds"])
        del first
        cache.image("a.dds", decode)
        self.assertEqual(decoded, ["a.dds"] * 2)
        self.assertIsNone(cache.image("gone.dds", lambda _key: None))

    def test_1800_flipbooks_are_read_at_their_first_level(self):
        import gl_particles
        self.assertIn("u_movie != 0 ? textureLod(u_tex, at, 0.0) : texture(u_tex, at)",
                      gl_particles.FRAGMENT_SHADER)

    def test_load_skip_reasons_and_cache(self):
        data = sample_rdp()
        reads, lines = [], []
        records = [
            {"run": {"mode": "own"}, "matrix": IDENTITY, "file": "data\\fx\\a.rdp", "index": 0},
            {"run": {"mode": "own"}, "matrix": IDENTITY, "file": "data\\fx\\a.rdp", "index": 1},
            {"run": {"mode": "off", "reason": "COLOR_TRANSFORM/Alpha makes it clear"},
             "matrix": IDENTITY, "file": "data\\fx\\a.rdp", "index": 2},
            {"run": {"mode": "own"}, "matrix": IDENTITY, "file": "data\\fx\\gone.rdp",
             "index": 3},
        ]
        found = particle_assets.load_emitters(
            records,
            read_bytes=lambda p: reads.append(p) or (data if p.endswith("a.rdp") else None),
            resolve_texture=lambda source: source.replace(".psd", ".dds"),
            decode_texture=lambda key: Picture(),
            log=lambda message, **fields: lines.append((message, fields.get("reason"))))
        self.assertEqual(len(found.emitters), 2)
        self.assertEqual(reads.count("data/fx/a.rdp"), 1)
        self.assertEqual(found.emitters[0].textures, {0: "data/a/atlas.dds"})
        reasons = [reason for message, reason in lines if message == "effect skipped"]
        self.assertEqual(reasons, ["COLOR_TRANSFORM/Alpha makes it clear",
                                   "file not in the archives"])

    def test_frame_batches_runs_only_live_emitters(self):
        rdp = particle_rdp.parse_rdp(sample_rdp())
        emitter = particle_assets.Emitter({"run": {"mode": "own"}, "matrix": IDENTITY,
                                           "timeScale": 1.0, "index": 0}, rdp, {0: "atlas"})
        off = particle_assets.Emitter({"run": {"mode": "off"}, "matrix": IDENTITY},
                                      rdp, {0: "atlas"})
        batches = pp.frame_batches([emitter, off], 0.1875, SpriteTest.CAMERA,
                                   {"atlas": (64, 64)})
        self.assertEqual(len(batches), 1)

    def test_joint_hung_emitter_rides_its_joint(self):
        class Rig:
            names = ["root", "pot"]
            # The pot joint's bind world is a translation to (0, 0, -4).
            inverse_bind = [IDENTITY, IDENTITY[:12] + [0.0, 0.0, 4.0, 1.0]]

        class Skin:
            rigs = [Rig()]
            offsets = [3]

        own = IDENTITY[:12] + [1.0, 0.5, 0.0, 1.0]
        rdp = particle_rdp.parse_rdp(sample_rdp())
        hung = particle_assets.Emitter(
            {"run": {"mode": "own"}, "matrix": IDENTITY, "local": own, "mirrored": True,
             "joint": {"placement": 2, "name": "pot"}, "index": 0}, rdp, {})
        lost = particle_assets.Emitter(
            {"run": {"mode": "own"}, "matrix": IDENTITY, "local": own,
             "joint": {"placement": 9, "name": "pot"}, "index": 1}, rdp, {})
        effects = particle_assets.EffectSet([hung, lost])
        lines = []
        particle_assets.follow_joints(effects, Skin(), [{"placement": 2}],
                                      log=lambda message, **fields: lines.append(message))
        self.assertEqual(effects.emitters, [hung])
        self.assertIn("effect skipped", lines)
        self.assertEqual(hung.follow[0], 4)
        # Bind pose: joint * own; the joint's own matrix holds the mirror.
        self.assertEqual(pp.emitter_matrix(hung)[12:15], [1.0, 0.5, -4.0])
        # The joint's skinning matrix (here: lift by 2) carries it along.
        palette = [IDENTITY] * 4 + [IDENTITY[:12] + [0.0, 2.0, 0.0, 1.0]]
        self.assertEqual(pp.emitter_matrix(hung, palette)[12:15], [1.0, 2.5, -4.0])


if __name__ == "__main__":
    unittest.main()
