"""OpenGL pass for refractive particles: heat haze, bubbling oil, shock waves.

The game copies the scene colour and draws these particles over it, each
sampling the copy a little off its own place (particle_refraction). It does so
after the opaque scene and before the transparent models and the ordinary
particles (graph pass DefaultTransparent), so this pass runs between the
viewer's opaque and blended blocks.

The scene attachment holds coverage in its alpha (gl_hdr), so the copy's alpha
is bent along with its colour; that needs the blend share as a second output.
"""
from __future__ import annotations

import ctypes

import gl_particle_rows
import gl_particles
import particle_playback
import particle_refraction
import particle_steps

GL_ONE_MINUS_SRC1_ALPHA = 0x88FB
# Slots every scene block binds for itself. Slot 1 is not one of them: it
# holds the shadow map for the whole frame.
SPRITE_UNIT, TICK_UNIT, SCENE_UNIT = 2, 3, 4

FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
in vec4 v_color;
uniform sampler2D u_tex;
uniform sampler2D u_scene;
uniform vec2 u_direction;      // GL screen direction (v runs up)
uniform float u_strength;
uniform float u_far_strength;
uniform float u_far_distance;
uniform float u_alpha_power;
uniform float u_alpha_clip;
@SOFT@layout(location = 0, index = 0) out vec4 frag;
layout(location = 0, index = 1) out vec4 cover;
void main() {
    float factor = texture(u_tex, v_uv).a * v_color.a;
    float alpha = pow(abs(factor), u_alpha_power);
    if (alpha < u_alpha_clip) discard;
    alpha *= soft_edge();
    float depth = 1.0 / gl_FragCoord.w;      // view depth in metres
    factor *= mix(1.0, u_far_strength, clamp(depth / u_far_distance, 0.0, 1.0));
    vec2 here = gl_FragCoord.xy / vec2(textureSize(u_scene, 0));
    frag = texture(u_scene, here + u_direction * u_strength * factor) * alpha;
    cover = vec4(alpha);
}
""".replace("@SOFT@", gl_particles.SOFT_GLSL)

UNIFORMS = gl_particles.UNIFORMS + (
    "u_scene", "u_direction", "u_strength", "u_far_strength", "u_far_distance",
    "u_alpha_power", "u_alpha_clip")


class RefractionPass:
    """Draws the refractive materials of a gl_particles.ParticlePass."""

    def __init__(self, particles, changing=False):
        """*changing*: its effects have other emitters in every frame."""
        self.particles = particles
        self.changing = changing
        self.gl = particles.gl
        self.programs = {}       # game -> (program, uniform locations)
        self.failed = set()      # games whose rules or program are missing
        self.effects, self.steps = None, particle_steps.Keeper()
        self.emitters = []

    def draw(self, proj, view, elapsed, hdr, log=None, bones=None, night=False,
             eye=None, ground=0.0, carry=None, thins=None, scene=None, context=None):
        """Bend the scene in *hdr* (arguments as ParticlePass.draw); returns
        the number of particles drawn. Restores the main program's state."""
        self._follow(self.particles.effects)
        if not self.emitters:
            return 0
        game = str(getattr(self.effects, "game", "1800"))
        camera = particle_playback.camera_axes(view)
        draws = [batch for batch in self.steps.draws(
                     self.emitters, self.emitters, elapsed, camera, self.particles.sheets,
                     bones=bones, night=night, eye=eye, ground=ground, carry=carry,
                     thins=thins, scene=scene, trails=self.particles.emitter_trails(), context=context)
                 if batch.refractive]
        draws = self.particles.uploaded(draws, log)
        if not draws or not self.ready(game, log):
            return 0
        behind = self.particles.behind(draws, hdr, scene)
        colours = hdr.copy_scene()
        if not colours:
            return 0
        self._draw_batches(draws, proj, view, camera, colours, hdr, *self.programs[game], behind)
        return sum(count for *_rest, count in draws)

    def _follow(self, effects):
        if effects is self.effects and not self.changing:
            return
        if effects is not self.effects:
            self.failed.clear()
        self.effects, self.steps = effects, particle_steps.Keeper()
        self.emitters = [
            emitter for emitter in getattr(effects, "emitters", None) or ()
            if any(emitter.effect.materials[k].bends_scene for k in emitter.textures)]

    def ready(self, game, log=None):
        """Build *game*'s program, once; False when it cannot be."""
        if game in self.programs:
            return True
        if game in self.failed:
            return False
        from gl_viewer import GLUnavailable
        found = particle_refraction.rules(game)
        try:
            if found is None:
                raise GLUnavailable("refraction numbers not found in the game's shader")
            program = self.particles.renderer._build_program(
                gl_particle_rows.source(
                    gl_particles.game_source(gl_particles.VERTEX_SHADER, game)),
                gl_particle_rows.source(FRAGMENT_SHADER), label=f"refractive particles {game}")
        except GLUnavailable as exc:
            self.failed.add(game)
            if log is not None:
                log("refractive particles not drawn", level="WARN", reason=str(exc))
            return False
        gl = self.gl
        loc = {name: gl.glGetUniformLocation(program, name.encode("ascii"))
               for name in UNIFORMS}
        gl_particle_rows.RowTable.attach(gl, program)
        gl.glUseProgram(program)
        gl.glUniform1i(loc["u_tex"], SPRITE_UNIT)
        gl.glUniform1i(loc["u_ticks"], TICK_UNIT)
        gl.glUniform1i(loc["u_scene"], SCENE_UNIT)
        gl.glUniform2f(loc["u_direction"], found.direction[0], -found.direction[1])
        for name, value in (("u_strength", found.strength),
                            ("u_far_strength", found.far_strength),
                            ("u_far_distance", found.far_distance),
                            ("u_alpha_power", found.alpha_power),
                            ("u_alpha_clip", found.alpha_clip)):
            gl.glUniform1f(loc[name], value)
        self.programs[game] = (program, loc)
        return True

    def _draw_batches(self, draws, proj, view, camera, scene, hdr, program, loc, behind=0):
        gl = self.gl
        particles = self.particles
        gl.glUseProgram(program)
        particles.camera_uniforms(loc, proj, view, camera, behind)
        particles.bind_vertex_array()
        gl.glActiveTexture(gl_particles.GL_TEXTURE0 + SCENE_UNIT)
        gl.glBindTexture(gl_particles.GL_TEXTURE_2D, scene)
        hdr.draw_to_scene()
        gl.glEnable(gl_particles.GL_BLEND)
        gl.glBlendFuncSeparate(gl_particles.GL_ONE, GL_ONE_MINUS_SRC1_ALPHA,
                               gl_particles.GL_ONE, GL_ONE_MINUS_SRC1_ALPHA)
        gl.glDisable(gl_particles.GL_CULL_FACE)
        gl.glDepthMask(gl_particles.GL_FALSE)
        particles.rows.fill([batch for batch, *_rest in draws], None, bool(behind), bends=True)
        for number, (batch, ticks, buffer, count) in enumerate(draws):
            particles.rows.use(number)
            particles.places.bind(batch)
            particles.draw_quads(batch, ticks, buffer, count, SPRITE_UNIT, TICK_UNIT)
        gl.glActiveTexture(gl_particles.GL_TEXTURE0)
        particles.restore_scene_state()
        hdr.resume_scene()
