"""Broken pieces that fly apart in Anno 117 (vertex_animation_117)."""
import math
import struct
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import effect_only
import gl_viewer
import particle_playback
import plant_wind_1800
import rdm_mesh
import vertex_animation_117 as pieces

SHIPPED = {     # impact_stone_mid_01.cfg
    "VTX_ANIMATION_TEXTURES_ENABLED": "1", "VTX_ANIMATION_TEXTURES_TYPE": "1",
    "cVtxAnimPosMin": "-3.02182", "cVtxAnimPosMax": "3.02677",
    "cVtxAnimPivMin": "-0.24681", "cVtxAnimPivMax": "0.42622",
    "cVtxAnimNumFrames": "59", "cVtxAnimSpeed": "0.608475",
    "VTX_ANIM_AXIS_MODE": "1", "VTX_ANIM_FLIP_Z": "1",
    "VTX_ANIM_INTERPOLATE_KEY_FRAMES": "1",
    "cVtxAnimPosTex": "a_pos.exr.dds", "cVtxAnimRotTex": "a_rot.exr.dds"}
IDENTITY = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]


def record(**changes):
    fields = {**SHIPPED, **changes}
    return pieces.record(lambda name: fields.get(name, ""))


def dds(rows, code=113):
    head = bytearray(b"DDS " + bytes(124))
    struct.pack_into("<II", head, 12, len(rows), len(rows[0]))
    struct.pack_into("<I", head, 84, code)
    return bytes(head) + b"".join(struct.pack("<4e", *texel) for row in rows for texel in row)


class Record(unittest.TestCase):
    def test_reads_the_shipped_fields(self):
        found = record()
        self.assertEqual((found["frames"], found["axis"], found["flipZ"], found["looped"]),
                         (59.0, 1, True, False))
        self.assertAlmostEqual(pieces.seconds(found), 1.0 / 0.608475)

    def test_off_soft_or_unported_kinds_stay_still(self):
        self.assertIsNone(record(VTX_ANIMATION_TEXTURES_ENABLED="0"))
        self.assertIsNone(record(VTX_ANIMATION_TEXTURES_TYPE="0"))
        self.assertIsNone(record(VTX_ANIM_DOUBLE_TEX="1"))
        self.assertIsNone(record(cVtxAnimSpeed=""))
        self.assertIsNone(record(cVtxAnimRotTex=""))

    def test_only_anno_117s_own_shader_draws_them(self):
        material = {"shader": 20, "vertex_animation": record()}
        self.assertIsNotNone(pieces.drawn("117", material))
        self.assertIsNone(pieces.drawn("1800", material))
        self.assertIsNone(pieces.drawn("117", {**material, "shader": 8}))


class Picture(unittest.TestCase):
    def test_takes_half_floats_only(self):
        data = dds([[(0.5, 0.25, 1.0, 0.0)]] * 3)
        self.assertEqual(pieces.picture(data)[:2], (1, 3))
        self.assertIsNone(pieces.picture(dds([[(0, 0, 0, 0)]], code=0x31545844)))
        self.assertIsNone(pieces.picture(data[:-1]))


class Placement(unittest.TestCase):
    def test_gives_the_matrix_back(self):
        angle = 0.7
        c, s = math.cos(angle), math.sin(angle)
        for sx in (2.0, -2.0):
            matrix = [sx * c, sx * s, 0, 0, -3.0 * s, 3.0 * c, 0, 0, 0, 0, 0.5, 0, 4, 5, 6, 1]
            turn, scales, at = pieces.placement(matrix)
            for point in ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.2, -0.4, 0.9)):
                got = pieces._turned(turn, [p * k for p, k in zip(point, scales)])
                for axis in range(3):
                    wanted = sum(matrix[4 * k + axis] * point[k] for k in range(3))
                    self.assertAlmostEqual(got[axis], wanted, places=6)
            self.assertEqual(at, (4, 5, 6))

    def test_refuses_a_sheared_one(self):
        self.assertIsNone(pieces.placement([1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]))

    def test_flip_mirrors_z_before_the_placement(self):
        matrix = [*IDENTITY[:12], 1.0, 2.0, 3.0, 1.0]
        self.assertEqual(pieces.drawn_matrix(record(), matrix)[8:],
                         [0, 0, -1.0, 0, 1.0, 2.0, 3.0, 1.0])
        self.assertIs(pieces.drawn_matrix(record(VTX_ANIM_FLIP_Z="0"), matrix), matrix)


class Movement(unittest.TestCase):
    def setUp(self):
        self.piece = {**record(cVtxAnimNumFrames="2", cVtxAnimSpeed="1", cVtxAnimPosMin="0",
                               cVtxAnimPosMax="10", cVtxAnimPivMin="0", cVtxAnimPivMax="1",
                               VTX_ANIM_FLIP_Z="0")}
        still = (0.5, 0.5, 0.5, 1.0)                    # no turn
        half = math.sqrt(0.5) * 0.5 + 0.5
        quarter = (0.5, half, 0.5, half)                # a quarter turn about y
        self.pictures = [pieces.picture(dds(rows)) for rows in (
            [[(0.1, 0.0, 0.0, 0.0)], [(0.0, 0.5, 0.0, 0.0)]], [[still], [quarter]])]

    def corner(self):
        model = types.SimpleNamespace()
        pieces.note_triangles(model, piece=self.piece, triangle_start=7, corners=[0, 0, 0],
                              pivots=[(1.0, 0.0, 0.0)], columns=[(0.5, 0.0)], matrix=IDENTITY)
        self.assertEqual(model.piece_seconds, 1.0)
        return model.plant_wind[7][:16]

    def test_moves_and_turns_about_the_pivot(self):
        floats = self.corner()
        self.assertEqual(floats[5], pieces.MODE)
        # The pivot's and the place's x change sign (axis mode 1).
        first = pieces.moved((-1.0, 0.0, 1.0), floats, self.piece, self.pictures, 0.0)
        for value, wanted in zip(first, (-1.0, 0.0, 1.0)):
            self.assertAlmostEqual(value, wanted, places=2)
        # A turn about y changes sign as well: +z goes to -x.
        for now in (0.6, 50.0):         # and the last frame stays
            last = pieces.moved((-1.0, 0.0, 1.0), floats, self.piece, self.pictures, now)
            for value, wanted in zip(last, (-1.0, 5.0, 0.0)):
                self.assertAlmostEqual(value, wanted, places=2)


class Programs(unittest.TestCase):
    def test_every_vertex_program_flies_the_pieces_first(self):
        for name in ("_VERTEX_SHADER", "_SKINNED_VERTEX_SHADER", "_SHADOW_VERTEX_SHADER",
                     "_SKINNED_SHADOW_VERTEX_SHADER"):
            text = getattr(gl_viewer, name)
            main = text[text.index("void main()"):]
            self.assertIn("fly(rest, rest_normal);", main, name)
            self.assertNotIn("plant_wind(a_pos", main, name)
            for uniform in pieces.UNIFORMS:
                self.assertIn(uniform, text)

    def test_the_wind_leaves_pieces_alone(self):
        self.assertIn(f"if (mode == {pieces.MODE})", plant_wind_1800.GLSL)
        self.assertIn(f"!= {pieces.MODE})", pieces.GLSL)


class Repeat(unittest.TestCase):
    @staticmethod
    def emitter(duration, **run):
        return types.SimpleNamespace(record={"run": run}, effect=types.SimpleNamespace(
            duration=duration, looped=False))

    def test_dust_and_pieces_start_again_together(self):
        once = self.emitter(1.0, mode=particle_playback.RUN_OWN)
        self.assertEqual(effect_only.replay([once], 1.6), 1.6)
        self.assertEqual(once.record["run"]["replay"], 1.6)
        self.assertEqual(effect_only.replay([], 0.0), 0.0)

    def test_pieces_wait_for_a_looped_sequence(self):
        looped = self.emitter(2.0, mode=particle_playback.RUN_CLIP, looped=True, length=3.0,
                              speed=2.0)
        self.assertEqual(effect_only.whole_rounds([looped], 1.6), 3.0)
        self.assertEqual(effect_only.whole_rounds([], 1.6), 1.6)


class Mesh(unittest.TestCase):
    def test_reads_the_second_uvs_and_unrounded_pivots(self):
        fmt = (rdm_mesh.Attribute(rdm_mesh.POSITION, rdm_mesh.F32, 0, 3),
               rdm_mesh.Attribute(rdm_mesh.TEXCOORD, rdm_mesh.F32, 0, 2),
               rdm_mesh.Attribute(rdm_mesh.TEXCOORD, rdm_mesh.F32, 1, 2),
               rdm_mesh.Attribute(rdm_mesh.COLOR, rdm_mesh.F16, 0, 4))
        raw = struct.pack("<3f2f2f4e", 1, 2, 3, 0.1, 0.2, 0.25, 0.75, 0.125, 0.5, 0.3, 1.0)
        uvs, pivots = rdm_mesh._piece_data(fmt, raw, 1, False)
        self.assertEqual(list(uvs), [0.25, 0.75])
        self.assertEqual(list(pivots)[:2], [0.125, 0.5])
        self.assertAlmostEqual(pivots[2], 0.3, places=3)
        self.assertEqual(rdm_mesh._piece_data(fmt[:2], raw[:20], 1, False), (None, None))


if __name__ == "__main__":
    unittest.main()
