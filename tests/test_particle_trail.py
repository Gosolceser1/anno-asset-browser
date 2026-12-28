"""Smoke that stays behind its owner (IsEmitterBound 0, particle_trail)."""
import math
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_particle_trail  # noqa: E402
import gl_particles  # noqa: E402
import gl_refraction  # noqa: E402
import particle_lines  # noqa: E402
import particle_playback  # noqa: E402
import particle_trail  # noqa: E402

TURN = particle_trail.Turn(-0.449, 0.449, -2.0)
CAMERA = {"right": (1.0, 0.0, 0.0), "up": (0.0, 1.0, 0.0)}


def standing(x, y=0.0, z=0.0):
    return [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0]


def an_emitter(line_type=0, invincible=False, bound=False):
    material = types.SimpleNamespace(line_type=line_type, draws_colour=False, bends_scene=False)
    effect = types.SimpleNamespace(
        frame_count=10, duration=1.0, invincible=invincible, looped=False,
        materials=[material], has_lines=line_type > 0,
        frame_position=lambda time: time * 10.0 if 0.0 <= time < 1.0 else None)
    return types.SimpleNamespace(record={
        "matrix": standing(0.0), "bound": bound, "run": {"mode": particle_playback.RUN_OWN}},
        effect=effect, textures={}, game="1800", follow=None)


class TrailsTest(unittest.TestCase):
    def test_a_puff_stays_where_it_was_born(self):
        trails, emitter = particle_trail.Trails(TURN), an_emitter()
        trails.of(emitter, 0.0, standing(0.0))
        trail = trails.of(emitter, 0.55, standing(5.0))
        self.assertAlmostEqual(trail.matrix_at(2, 0.0, 1.0)[0][12], 2.0)
        self.assertAlmostEqual(trail.matrix_at(2, 0.5, 1.0)[0][12], 1.5)
        self.assertAlmostEqual(trail.matrix_at(5, 0.0, 1.0)[0][12], 5.0)

    def test_smoke_is_all_there_at_the_start_and_a_trail_is_not(self):
        for line_type, invincible, alive in ((0, False, 1.0), (1, False, 1.0),
                                             (2, False, 0.0), (2, True, 1.0)):
            emitter = an_emitter(line_type, invincible)
            trail = particle_trail.Trails(TURN).of(emitter, 0.3, standing(0.0))
            self.assertEqual(trail.alive, [alive] * 10, (line_type, invincible))

    def test_what_the_viewer_moves_takes_its_smoke_along(self):
        trails, emitter = particle_trail.Trails(TURN), an_emitter()
        trails.of(emitter, 0.0, standing(0.0))
        trails.of(emitter, 0.5, standing(5.0))
        trail = trails.of(emitter, 0.5, standing(5.0, 7.0), (0.0, 7.0, 0.0))
        matrix, _size = trail.matrix_at(2, 0.0, 1.0)
        self.assertEqual((round(matrix[12], 6), matrix[13]), (2.0, 7.0))
        self.assertEqual(trail.changes, 2)      # the card keeps its places

    def test_a_tilted_emitter_leaves_its_smoke_upright(self):
        c, s = math.cos(0.5), math.sin(0.5)
        tilted = [1.0, 0, 0, 0, 0, c, s, 0, 0, -s, c, 0, 0.0, 0.0, 0.0, 1.0]
        trail = particle_trail.Trails(TURN).of(an_emitter(), 0.0, tilted)
        self.assertEqual(tuple(trail.matrix_at(0, 0.0, 1.0)[0][4:7]), (0.0, 1.0, 0.0))


class DrawsTest(unittest.TestCase):
    def draws(self, emitter, trails):
        seen = []
        real = particle_playback.material_batches
        particle_playback.material_batches = lambda effect, here, *rest: seen.append(here) or []
        try:
            particle_playback.frame_draws([emitter], 0.2, CAMERA, {}, trails=trails)
        finally:
            particle_playback.material_batches = real
        return seen

    def test_only_what_is_not_bound_is_left_behind(self):
        trails = particle_trail.Trails(TURN)
        self.assertIsNotNone(self.draws(an_emitter(), trails)[0].get("trail"))
        self.assertIsNone(self.draws(an_emitter(bound=True), trails)[0].get("trail"))

    def test_without_the_games_turn_it_is_not_drawn(self):
        trails = particle_trail.Trails(None)
        self.assertEqual(self.draws(an_emitter(), trails), [])
        self.assertEqual(len(self.draws(an_emitter(bound=True), trails)), 1)


class ShaderTest(unittest.TestCase):
    def test_every_use_of_the_emitter_is_the_one_of_its_birth(self):
        for name, shader in (("sprites", gl_particles.VERTEX_SHADER),):
            body = shader[shader.index("void main() {"):]
            self.assertIn("find_emitter(", body, name)
            self.assertNotIn("u_model", body, name)
            self.assertNotIn("u_size", body, name)

    def test_every_pass_knows_the_places(self):
        import gl_particle_lines
        for names in (gl_particles.UNIFORMS, gl_refraction.UNIFORMS, gl_particle_lines.UNIFORMS):
            self.assertLessEqual(set(gl_particle_trail.UNIFORMS), set(names))

    def test_a_trail_reads_its_places_itself(self):
        self.assertEqual(particle_lines.TRAIL, particle_trail.TRAIL)
        # Without a trail there is nothing to bind: this gl has no function at all.
        gl_particle_trail.PlaceTextures(types.SimpleNamespace()).bind(
            types.SimpleNamespace(trail=None, line=0))


if __name__ == "__main__":
    unittest.main()
