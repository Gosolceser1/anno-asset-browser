"""Streams (particle_lines, particle_trail): each game reads its own shader and exe;
ribbons run back along a particle's way or along the places of its emitter."""
import math
import os
import struct
import sys
import types
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(__file__))

import exe_instructions  # noqa: E402
import gl_particle_lines  # noqa: E402
import particle_lines  # noqa: E402
import particle_playback  # noqa: E402
import particle_rdp  # noqa: E402
import particle_scene  # noqa: E402
import particle_trail  # noqa: E402
import shader_sources  # noqa: E402
from test_particle_effects import IDENTITY, sample_rdp  # noqa: E402

FUNCTIONS = """
const float HIGHEST_INTENSITY_AT = 0.2;
float3 normalVS = normalize(lerp(float3(0,0,-1), positionOffsetVSNorm, 0.6));
lightingAtFront = saturate(mad(lightingAtFront, 2.4, -0.7));
float contrastyAge = saturate(mad(age, 2.0, -0.5));
occlusion *= SELF_OCCLUSION_INFLUENCE * 0.8;
"""
EFFECT = """
float particleAge = saturate(data.PerConfig.Age - 0.0001);
blendOutLastSegmentsFactor *= saturate(3.5 - relativeSegmentAge * 4);
"""
TURN = particle_trail.Turn(0.449, -2.0, -0.449)
RULES = particle_lines.Rules(16, 0.0625, TURN, 0.2, 0.0001, (3.5, 4.0), 0.6,
                             (2.4, 0.7), (2.0, 0.5), 0.8)
CAMERA = {"right": (1.0, 0.0, 0.0), "up": (0.0, 1.0, 0.0), "view": IDENTITY}
MIRRORED = [-1.0, *IDENTITY[1:]]


def effect(line=particle_lines.MARCHING, **material):
    rdp = particle_rdp.parse_rdp(sample_rdp(
        extra=f"<LineType>{line}</>\r\n<LineLength>0.8</>\r\n<LineTiling>3</>\r\n".encode()))
    for name, value in material.items():
        setattr(rdp.materials[0], name, value)
    return rdp


def batch(rdp, frame, trail=None, matrix=IDENTITY):
    return types.SimpleNamespace(
        effect=rdp, frame=frame, trail=trail, matrix=tuple(matrix), size=1.0,
        tint=(1.0,) * 4, line=rdp.materials[0].line_type, material_index=0)


def turned(angle, place=(0.0, 0.0, 0.0)):
    c, s = math.cos(angle), math.sin(angle)
    return [c, 0.0, s, 0.0, 0.0, 1.0, 0.0, 0.0, -s, 0.0, c, 0.0, *place, 1.0]


class RulesTest(unittest.TestCase):
    def setUp(self):
        shader_sources._CACHE.clear()
        shader_sources._CONSTANT_CACHE.clear()
        self.addCleanup(shader_sources._CACHE.clear)
        self.addCleanup(shader_sources._CONSTANT_CACHE.clear)

    def read(self, game, functions=FUNCTIONS, exe=(16, 0.0625, TURN)):
        texts = {particle_scene.EFFECTS[game]: EFFECT}      # one file in Anno 117
        path = particle_scene.FUNCTIONS[game]
        texts[path] = texts.get(path, "") + functions
        with mock.patch.object(particle_lines, "exe_numbers", return_value=exe):
            return particle_lines.rules(game, read=lambda path: texts[path].encode())

    def test_each_game_reads_its_own_files(self):
        for game in ("1800", "117"):
            self.assertEqual(self.read(game), RULES)

    def test_a_missing_number_draws_nothing(self):
        for game in ("1800", "117"):
            shader_sources._CACHE.clear()
            shader_sources._CONSTANT_CACHE.clear()
            self.assertIsNone(self.read(game, FUNCTIONS.replace("HIGHEST", "OTHER")))
        self.assertIsNone(self.read("1800", exe=(None, 0.0625, TURN)))
        self.assertIsNone(particle_lines.rules("2205"))

    def test_the_piece_count_of_each_exe(self):
        pieces = b"\x10\0\0\0"
        loads = {"segments": (pieces, particle_lines._NAME), "step": (b"\0\0\x80\x3d",),
                 "emitter turn": (b"\0\0\0\x3f",) * 3}
        with mock.patch.multiple(
                exe_instructions, open_game=mock.Mock(return_value=object()),
                loads=lambda _exe, name, *_rest: loads[name],
                operands=lambda *_args: (34, 96)):
            for game in ("1800", "117"):
                self.assertEqual(particle_lines._from_exe(game, mock.Mock())[:2], (16, 0.0625))
            loads["segments"] = (pieces, b"another define")
            self.assertIsNone(particle_lines._from_exe("1800", mock.Mock())[0])


    def test_the_exe_is_read_once(self):
        with mock.patch.object(particle_lines, "_EXE_NUMBERS", {}), \
                mock.patch.object(particle_lines, "_from_exe", return_value=(16, 0.0625, TURN)) as read:
            for game in ("1800", "117", "1800", "117"):
                particle_lines.exe_numbers(game)
        self.assertEqual([call.args[0] for call in read.call_args_list], ["1800", "117"])


class ColumnTest(unittest.TestCase):
    def test_outside_its_life_a_particle_waits_at_the_nearer_end_without_size(self):
        rdp = particle_rdp.parse_rdp(
            sample_rdp().replace(b"<FrameCount>4", b"<FrameCount>9")
            .replace(struct.pack("<2H", 2, 1), struct.pack("<2H", 2, 5)))
        first, last = rdp.positions[0], rdp.positions[2]      # alive in frames 0 to 2
        self.assertEqual([particle_lines.column(rdp, 0, k)[0] for k in range(9)],
                         [*rdp.positions[:3], last, last, last, first, first, first])
        self.assertEqual(particle_lines.column(rdp, 0, 4)[1:], ((0.0,) * 3, (0.0,) * 4, 0.0))
        self.assertEqual(particle_lines.column(rdp, 0, -9), particle_lines.column(rdp, 0, 0))

    def test_the_card_gets_each_ticks_material(self):
        rdp = effect()
        rdp.materials, rdp.particle_materials = rdp.materials * 3, bytes([0, 2])
        self.assertEqual(rdp.tick_texels()[11::16], [0.0] * 3 + [2.0] * 3)


class MarchingTest(unittest.TestCase):
    def test_a_line_runs_back_along_its_way_and_repeats_its_picture(self):
        rdp = effect()
        points = particle_lines.marching_points(RULES, batch(rdp, 1.9), 0)
        self.assertEqual(len(points), 17)
        self.assertEqual(points[0].centre, particle_lines.sample(rdp, 0, 1.9)[0])
        step = 0.8 * 0.0625
        base = math.floor(1.9 / 4 / step) * step
        self.assertAlmostEqual(points[3].centre[0],
                               particle_lines.sample(rdp, 0, (base - 2 * step) * 4)[0][0])
        self.assertAlmostEqual(points[3].along, -3.0 * points[3].age)

    def test_it_fades_in_over_the_first_fifth_and_out_to_the_end(self):
        self.assertEqual([round(particle_lines.brightness(RULES, x), 6)
                          for x in (0.0, 0.1, 0.2, 0.6, 1.0)], [0.0, 0.5, 1.0, 0.5, 0.0])

    def test_the_ribbon_stands_across_its_way_on_the_screen(self):
        found = particle_lines.Point((0.0,) * 3, (0.0, 1.0, 0.0), 2.0, (1.0,) * 4, 0.0, 0.0)
        self.assertEqual(particle_lines._beside(found, 1.0, CAMERA["right"], CAMERA["up"]),
                         (2.0, 0.0, 0.0))

    def test_no_length_draws_nothing(self):
        self.assertEqual(particle_lines.ribbon(
            RULES, batch(effect(line_length=0.0), 1.0), CAMERA), [])

    def test_the_table_holds_what_a_material_needs(self):
        rdp = effect(line_tiling=3.0)
        self.assertEqual(particle_lines.material_table(rdp, 0.0625, None),
                         [0.8 * 0.0625, 3.0, 1.0, 0.0, 0.0, 0.0, 0.5, 0.5])
        rdp.materials[0].movie_fps, rdp.materials[0].line_type = 0.0, particle_lines.TRAIL
        self.assertEqual(particle_lines.material_table(rdp, 0.0625, None)[::4],
                         [0.0, 0.0])
        self.assertEqual(particle_lines.material_table(rdp, 0.0625, None)[4:], [0, 0, 1, 1])


class TrailTest(unittest.TestCase):
    def trail(self, frames=10, always=False):
        return particle_trail.Trail(TURN, frames, always)

    def test_the_turn_of_an_emitter(self):
        for angle in (0.3, 2.0, 4.5):
            self.assertAlmostEqual(particle_trail.yaw(TURN, turned(angle)), angle)
            mirrored = [-v if i % 4 == 0 and i < 12 else v for i, v in enumerate(turned(angle))]
            self.assertAlmostEqual(particle_trail.yaw(TURN, mirrored), angle)

    def test_it_starts_empty_and_grows(self):
        trail = self.trail()
        trail.follow(0.05, turned(0.0))
        self.assertEqual(sum(trail.alive), 0.0)
        trail.follow(0.35, turned(0.0, (3.0, 0.0, 0.0)))
        self.assertEqual([round(p[0], 6) for p in trail.places[:4]], [0.0, 1.0, 2.0, 3.0])
        self.assertEqual(trail.alive[:4], [0.0, 0.0, 0.0, 1.0])
        self.assertEqual(sum(self.trail(always=True).follow(0.0, IDENTITY).alive), 10.0)

    def test_the_same_moment_changes_nothing_and_a_jump_starts_again(self):
        trail = self.trail()
        for age in (0.0, 0.5, 0.5):
            trail.follow(age, IDENTITY)
        self.assertEqual((trail.changes, sum(trail.alive)), (2, 1.0))
        trail.follow(0.2, IDENTITY)
        self.assertEqual(sum(trail.alive), 0.0)

    def test_a_particle_stays_where_its_emitter_was_when_it_was_born(self):
        trail = self.trail().standing(turned(0.7, (1.0, 2.0, 3.0)))
        matrix, size = trail.matrix_at(4, 0.0, 2.0)
        self.assertEqual(size, 2.0)
        wanted = turned(0.7, (1.0, 2.0, 3.0))
        for i, value in enumerate(matrix):
            self.assertAlmostEqual(value, wanted[i] * (2.0 if i < 12 else 1.0))

    def test_a_trail_runs_along_the_places(self):
        rdp = effect(particle_lines.TRAIL)
        rdp.positions = [(0.0,) * 3] * len(rdp.positions)
        trail = self.trail(4, True)
        for i in range(4):
            trail.follow(i / 4, turned(0.0, (float(i), 0.0, 0.0)))
        here = batch(rdp, 3.5, trail, turned(0.0, (3.5, 0.0, 0.0)))
        points = particle_lines.trail_points(RULES, here, 0)
        self.assertEqual([p.centre[0] for p in points[:5]], [3.5, 3.0, 2.0, 1.0, 0.0])
        self.assertEqual(points[0].ahead, (1.0, 0.0, 0.0))
        self.assertAlmostEqual(points[1].along, 0.4996 / 17, places=4)
        self.assertEqual(points[16].colour[3], 0.0)

    def test_offsets_follow_the_mirror_of_1800(self):
        trail = self.trail().standing(MIRRORED)
        self.assertEqual(trail.beside((0.0,) * 3, (1.0, 2.0, 3.0)), (-1.0, 2.0, 3.0))

    def test_each_emitter_keeps_its_own(self):
        trails = particle_trail.Trails(TURN)
        one, two = (types.SimpleNamespace(effect=effect(particle_lines.TRAIL)) for _ in "12")
        first = trails.of(one, 0.0, IDENTITY)
        self.assertIs(trails.of(one, 0.1, IDENTITY), first)
        self.assertIsNot(trails.of(two, 0.1, IDENTITY), first)


class RecordTest(unittest.TestCase):
    def test_a_free_emitter_is_read_from_the_cfg(self):
        fields = particle_playback.particle_entry_fields
        self.assertTrue(fields("<A></A>")["bound"])
        self.assertFalse(fields("<IsEmitterBound>0</IsEmitterBound>")["bound"])


class ShaderTest(unittest.TestCase):
    def test_the_picture_repeats_in_each_pixel_before_the_crop(self):
        for game in ("1800", "117"):
            source = gl_particle_lines.gl_particles.game_source(
                gl_particle_lines.fragment_source(), game)
            self.assertEqual(source.count("v_line.x - floor(v_line.x)"),
                             source.count("void main() {"))
            self.assertNotIn("in vec2 v_uv;", source)


if __name__ == "__main__":
    unittest.main()
