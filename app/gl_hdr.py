"""Scene-linear HDR target for packages that draw Anno 1800 particle effects.

The game draws buildings and particle sprites into one HDR buffer and tone
maps once (particle.fx writes scene-linear light; posteffect_aa_bloom.fx
maps it). The viewer's scene shader normally tone maps per fragment, which
leaves nothing linear for sprites to blend into. With effects on, the scene
is drawn with ``u_linear_out`` into this target instead, sprites blend into
it, and :meth:`HdrTarget.composite` tone maps the result to the screen (or
the post-effect target) with the scene shader's own display transform.

Two colour attachments: the scene (meshes and covering sprites, alpha =
coverage) and the additive glow. The composite keeps the background a
display colour: ``mix(background, T(scene / a), a) + T(scene / a + glow) -
T(scene / a)``. Over geometry (a = 1) that is the game's T(scene + glow). The
ground grid is a part of the background (gl_ground_grid): what covers that,
also smoke, covers its lines.

With edge smoothing (gl_antialias) the target is multisampled and the
composite runs once per sample, so every sample is tone mapped before the
samples are averaged, as Anno 1800's psBloomCombineAA does. Its colour table
(gl_color_grade) works on that average, so a graded pixel averages its samples
itself and gives all of them the same colour. Anno 117 smooths
and sharpens the linear frame, grades its colours and tone maps last, so there
the composite reads the averaged, sharpened frame (gl_sharpen) and runs it
through the colour table (gl_color_grade). The glow's alpha marks water, which
Anno 117 does not sharpen.
"""
from __future__ import annotations

import ctypes

import gl_banding
import gl_bloom
import gl_color_grade
import gl_ground_grid
import gl_readback
from gl_targets import (GL_DRAW_FRAMEBUFFER, GL_FLOAT, GL_FRAMEBUFFER, GL_NEAREST,
                        GL_READ_FRAMEBUFFER, GL_RGBA, GL_RGBA16F, GL_RGBA8, GL_TEXTURE_2D,
                        GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER, RenderTarget)

GL_RGBA32F = 0x8814
GL_TEXTURE0 = 0x84C0
GL_LINEAR = 0x2601
GL_COLOR_BUFFER_BIT = 0x4000
GL_DEPTH_BUFFER_BIT = 0x0100
GL_DEPTH_TEST = 0x0B71
GL_BLEND = 0x0BE2
GL_ALWAYS = 0x0207
GL_LESS = 0x0201
GL_TRIANGLES = 0x0004
GL_TRUE = 1
SCENE, GLOW = 0, 1
GRADE_UNIT = 3
BLOOM_UNIT = 4            # and the two after it
BANDING_UNIT = 6          # Anno 1800, where Anno 117's bloom has its lens dirt; 7 is the bone palette

COMPOSITE_VERTEX_SHADER = """
#version 330 core
out vec2 v_uv;
void main() {
    vec2 corner = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = corner;
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
"""

COMPOSITE_FRAGMENT_SHADER = """
#version @VERSION@ core
#define MULTISAMPLED_COLOR @MULTISAMPLED_COLOR@
#define MULTISAMPLED_DEPTH @MULTISAMPLED_DEPTH@
in vec2 v_uv;
#if MULTISAMPLED_COLOR
uniform sampler2DMS u_scene;
uniform sampler2DMS u_glow;
#define COLOR_SAMPLE gl_SampleID
#else
uniform sampler2D u_scene;
uniform sampler2D u_glow;
#define COLOR_SAMPLE 0
#endif
#if MULTISAMPLED_DEPTH
uniform sampler2DMS u_depth;
#define DEPTH_SAMPLE gl_SampleID
#else
uniform sampler2D u_depth;
#define DEPTH_SAMPLE 0
#endif
uniform vec3 u_background;
uniform int u_game_light;
uniform float u_exposure;
uniform float u_tm_max;
uniform float u_tm_white;
uniform int u_samples;           // of the colour textures, 1 without edge smoothing
out vec4 frag;
@TONEMAP@
@COLOR_GRADE@
@BLOOM@
@BANDING@
@GROUND@
// *bloom*: Anno 117 adds it to the graded colour, Anno 1800 to the raw light.
vec3 display_of(vec3 c, vec3 bloom) {
    return u_game_light == 1 ? anno117_tonemap(color_grade(c) + bloom)
         : u_game_light == 2 ? anno1800_tonemap(c * (u_bloom_game == 2 ? u_bloom_factors.x : 1.0)
                                                + bloom)
         : agx_tonemap_srgb(c);
}
vec3 bloom_here() {
#if MULTISAMPLED_COLOR
    return bloom_light(gl_FragCoord.xy / vec2(textureSize(u_scene)));
#else
    return bloom_light(gl_FragCoord.xy / vec2(textureSize(u_scene, 0)));
#endif
}
// The viewer's background with the ground on it. *cover*: how much of it the scene hides.
vec3 backdrop(float cover) {
    if (cover >= 1.0) return u_background;
    return with_ground(u_background);
}
// The same with bloom over it, added in linear display light.
vec3 background_with(vec3 bloom, float cover) {
    vec3 behind = backdrop(cover);
    if (u_bloom_game == 0) return behind;
    return pow(pow(behind, vec3(2.2)) + pow(display_of(vec3(0.0), bloom), vec3(2.2)),
               vec3(1.0 / 2.2));
}
// Anno 1800 looks the averaged, tone mapped colour up in its table
// (default.pfx: posteffect_colorgrade.fx after BloomCombineAA). The background
// is the viewer's and stays as it is.
vec3 graded_1800(ivec2 here) {
    vec3 shown = vec3(0.0), lifted = vec3(0.0), bloom = bloom_here();
    float cover = 0.0;
    for (int i = 0; i < u_samples; ++i) {
        vec4 scene = texelFetch(u_scene, here, i);
        vec3 glow = texelFetch(u_glow, here, i).rgb;
        float a = clamp(scene.a, 0.0, 1.0);
        vec3 base = a > 1e-4 ? scene.rgb / a : vec3(0.0);
        vec3 covered = display_of(base, bloom);
        shown += covered * a;
        lifted += display_of(base + glow, bloom) - covered;
        cover += a;
    }
    shown = shown / max(cover, 1e-4) + banding(here);
    vec3 graded = color_grade_1800(shown);
    vec3 glowing = color_grade_1800(shown + lifted / float(u_samples));
    cover /= float(u_samples);
    return mix(background_with(bloom, cover), graded, cover) + glowing - graded;
}
void main() {
    ivec2 here = ivec2(gl_FragCoord.xy);
    vec4 scene = texelFetch(u_scene, here, COLOR_SAMPLE);
    vec3 glow = texelFetch(u_glow, here, COLOR_SAMPLE).rgb;
    float a = clamp(scene.a, 0.0, 1.0);
    gl_FragDepth = texelFetch(u_depth, here, DEPTH_SAMPLE).r;
    if (u_game_light == 0) {
        // A studio world, as Blender's viewport shows a frame with alpha
        // (overlay_background.bsl.hh, gpu_shader_display_transform_frag.glsl):
        // the covered light is tone mapped and the background is added behind
        // it, both in linear display light.
        vec3 shown = pow(display_of(scene.rgb + glow, vec3(0.0)), vec3(2.2))
                   + pow(backdrop(a), vec3(2.2)) * (1.0 - a);
        frag = vec4(clamp(pow(shown, vec3(1.0 / 2.2)), 0.0, 1.0), 1.0);
        return;
    }
    if (u_game_light == 2 && u_graded == 1) {
        frag = vec4(clamp(graded_1800(here), 0.0, 1.0), 1.0);
        return;
    }
    vec3 base = a > 1e-4 ? scene.rgb / a : vec3(0.0);
    vec3 bloom = bloom_here();
    vec3 covered = display_of(base, bloom) + banding(here);
    vec3 lifted = any(greaterThan(glow, vec3(0.0)))
        ? display_of(base + glow, bloom) - display_of(base, bloom) : vec3(0.0);
    frag = vec4(clamp(mix(background_with(bloom, a), covered, a) + lifted, 0.0, 1.0), 1.0);
}
"""

SAMPLED = (96, 60)          # pixels scene_colours looks at

COMPOSITE_UNIFORMS = ("u_scene", "u_glow", "u_depth", "u_background", "u_game_light",
                      "u_exposure", "u_tm_max", "u_tm_white", "u_samples") + (
    gl_color_grade.UNIFORMS + gl_bloom.APPLY_UNIFORMS + gl_banding.UNIFORMS
    + gl_ground_grid.UNIFORMS)


class HdrTarget:
    """The HDR framebuffer and its composite programs for one renderer."""

    def __init__(self, renderer):
        self.renderer = renderer
        self.gl = renderer.gl
        self.frame = RenderTarget(self.gl, GL_RGBA16F, color_count=2)
        self.averaged = RenderTarget(self.gl, GL_RGBA16F, color_count=2, has_depth=False)
        self.copy = RenderTarget(self.gl, GL_RGBA16F, has_depth=False)
        # In the format it is read in: the driver waits for the card to convert another.
        self.small = RenderTarget(self.gl, GL_RGBA32F, has_depth=False)
        self.behind = RenderTarget(self.gl, GL_RGBA8)      # copy_depth
        self.mark_water = False
        self.bloom = gl_bloom.BloomPass(renderer)
        self.colours_later = gl_readback.Readback(self.gl, *SAMPLED)
        self.banding = gl_banding.BandingNoise(self.gl)
        self.banding_asked = False   # True once the viewer put the game's noise there
        self.programs = {}       # (multisampled colour, multisampled depth) -> (id, uniforms)
        self.vao = ctypes.c_uint()
        self.failed = set()      # sample counts that do not work

    def ensure(self, width, height, samples=0):
        """True when the target is ready at this size."""
        if samples in self.failed:
            return False
        try:
            self._program(bool(samples), bool(samples))
        except Exception as exc:  # noqa: BLE001 - the scene still draws without effects
            self._refuse(samples, "HDR composite program failed", error=str(exc))
            return False
        status = self.frame.ensure(width, height, samples)
        if status:
            self._refuse(samples, "HDR effects target incomplete", status=hex(status))
            return False
        return True

    def begin(self, mark_water=False):
        """Bind the target, clear both attachments, leave the scene one drawn.

        *mark_water* also keeps the scene shader's water mark (glow alpha).
        """
        gl = self.gl
        self.mark_water = bool(mark_water)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.frame.fbo)
        self.frame.draw_to(SCENE, GLOW)
        gl.glClearColor(0.0, 0.0, 0.0, 0.0)
        gl.glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT)
        self.resume_scene()

    def resume_scene(self):
        """Send the scene shader's outputs where begin() asked for them."""
        if self.mark_water:
            self.frame.draw_to(SCENE, GLOW)
        else:
            self.draw_to_scene()

    def copy_scene(self):
        """A texture holding the scene drawn so far, averaged over samples
        and read with linear filtering (the game's cColorBufferCopy); 0 when
        the driver refuses it. The target stays bound."""
        gl = self.gl
        width, height, _samples = self.frame.shape
        fresh = self.copy.shape != (width, height, 0)
        refused = self.copy.ensure(width, height)
        if not refused:
            if fresh:
                gl.glBindTexture(GL_TEXTURE_2D, self.copy.colors[0])
                for name in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
                    gl.glTexParameteri(GL_TEXTURE_2D, name, GL_LINEAR)
            self.frame.resolve(self.copy.fbo)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.frame.fbo)
        self.resume_scene()
        return 0 if refused else self.copy.colors[0]

    def copy_depth(self):
        """A texture holding the depth drawn so far, one sample of each pixel (the
        games' cReadOnlyDepthBuffer); 0 when the driver refuses it. The target
        stays bound."""
        width, height, _samples = self.frame.shape
        refused = self.behind.ensure(width, height)
        if not refused:
            self.frame.resolve_depth(self.behind.fbo)
        self.gl.glBindFramebuffer(GL_FRAMEBUFFER, self.frame.fbo)
        self.resume_scene()
        return 0 if refused else self.behind.depth

    def scene_colours(self):
        """The scene light (r, g, b) of evenly spread pixels the scene covers;
        the empty background is left out. The target stays bound."""
        self.colours_later.forget()
        if not self._sample():
            return []
        data = (ctypes.c_float * (SAMPLED[0] * SAMPLED[1] * 4))()
        self.gl.glReadPixels(0, 0, *SAMPLED, GL_RGBA, GL_FLOAT, data)
        self._sampled()
        return _covered(data)

    def ask_scene_colours(self):
        """Ask for the same without waiting: scene_colours_then has it some frames later."""
        if not self.colours_later.under_way and self._sample():
            self.colours_later.ask()
            self._sampled()

    def scene_colours_then(self):
        """What was asked for, once; None as long as it is not there."""
        data = self.colours_later.answer()
        return None if data is None else _covered(data)

    def _sample(self):
        """Read from now on the few pixels of the scene; False when that cannot be."""
        gl = self.gl
        columns, rows = SAMPLED
        if not self.copy_scene() or self.small.ensure(columns, rows):
            self.resume_scene()
            return False
        width, height, _samples = self.copy.shape
        gl.glBindFramebuffer(GL_READ_FRAMEBUFFER, self.copy.fbo)
        gl.glBindFramebuffer(GL_DRAW_FRAMEBUFFER, self.small.fbo)
        gl.glBlitFramebuffer(0, 0, width, height, 0, 0, columns, rows,
                             GL_COLOR_BUFFER_BIT, GL_NEAREST)
        gl.glBindFramebuffer(GL_READ_FRAMEBUFFER, self.small.fbo)
        return True

    def _sampled(self):
        self.gl.glBindFramebuffer(GL_FRAMEBUFFER, self.frame.fbo)
        self.resume_scene()

    def draw_to_scene(self):
        self.gl.glColorMaski(1, 1, 1, 1, 1)
        self.frame.draw_to(SCENE)

    def draw_covering(self):
        """Send output 0 to the scene and output 1 to the glow, whose alpha (the
        water mark) stays: a covering sprite also hides the light added so far
        behind it, as it does in the games' single picture."""
        self.frame.draw_to(SCENE, GLOW)
        self.gl.glColorMaski(1, 1, 1, 1, 0)

    def draw_to_glow(self):
        self.frame.draw_to(GLOW)

    def composite(self, target_fbo, background, game_light, tone, sharpen=None, grade=None,
                  bloom=None, brightened=1.0, ground=None):
        """Tone map the target into *target_fbo* with its depth.

        *game_light*: the scene shader's ``u_game_light`` value; *tone*:
        ``(exposure, tm_max_linear, tm_white)`` for the game transforms;
        *sharpen*: a gl_sharpen.SharpenPass run on the averaged linear frame;
        *grade*: a gl_color_grade.ColorGrade, applied before the tone map in
        Anno 117 and after it in Anno 1800; *bloom*: a bloom_117 or bloom_1800
        Bloom, for a frame Anno 117's eye adaptation has *brightened* so far;
        *ground*: a ground_grid.Floor to show on the *background*.
        """
        gl = self.gl
        frame = self.frame
        multisampled = bool(frame.samples)
        scene, glow = frame.colors
        color_multisampled = multisampled
        if sharpen is not None:
            linear = self._averaged() if multisampled else frame
            if linear is not None:
                scene, glow = sharpen.run(frame, linear, self.vao), linear.colors[GLOW]
                color_multisampled = False
        even = frame if not multisampled else self._averaged() if bloom is not None else None
        self.bloom.run(bloom if even is not None else None, frame,
                       scene if sharpen is not None and not color_multisampled
                       else even.colors[SCENE] if even is not None else 0,
                       even.colors[GLOW] if even is not None else 0, self.vao, grade, brightened)
        program, loc = self._program(color_multisampled, multisampled)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, target_fbo)
        self._use(program, loc, scene, glow, color_multisampled, background, game_light,
                  tone, grade)
        gl_ground_grid.bind(gl, loc, ground)
        gl.glDisable(GL_BLEND)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthFunc(GL_ALWAYS)
        gl.glDepthMask(GL_TRUE)
        gl.glBindVertexArray(self.vao)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glDepthFunc(GL_LESS)
        gl.glActiveTexture(GL_TEXTURE0)

    def _use(self, program, loc, scene, glow, color_multisampled, background, game_light,
             tone, grade):
        """Make a composite program current with its textures and values."""
        gl, frame = self.gl, self.frame
        gl.glUseProgram(program)
        color_kind = frame.texture_target if color_multisampled else GL_TEXTURE_2D
        for unit, name, kind, tex in ((0, "u_scene", color_kind, scene),
                                      (1, "u_glow", color_kind, glow),
                                      (2, "u_depth", frame.texture_target, frame.depth)):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(kind, tex)
            gl.glUniform1i(loc[name], unit)
        gl.glUniform1i(loc["u_samples"], frame.samples if color_multisampled else 1)
        gl.glUniform1i(loc["u_graded"], int(grade is not None))
        gl.glUniform1i(loc["u_grade_table"], GRADE_UNIT)
        if grade is not None:
            grade.bind(loc, GRADE_UNIT)
        self.bloom.bind(loc, BLOOM_UNIT)
        self.banding.bind(loc, BANDING_UNIT, self.frame.shape[1], game_light == 2)
        gl.glUniform3f(loc["u_background"], *background)
        gl.glUniform1i(loc["u_game_light"], int(game_light))
        exposure, tm_max, tm_white = tone
        gl.glUniform1f(loc["u_exposure"], float(exposure))
        gl.glUniform1f(loc["u_tm_max"], float(tm_max))
        gl.glUniform1f(loc["u_tm_white"], float(tm_white))

    def destroy(self):
        self.frame.release()
        self.averaged.release()
        self.copy.release()
        self.small.release()
        self.behind.release()
        self.bloom.destroy()
        self.banding.destroy()
        self.colours_later.destroy()
        for program, _loc in self.programs.values():
            self.gl.glDeleteProgram(program)
        self.programs = {}
        if self.vao.value:
            self.gl.glDeleteVertexArrays(1, ctypes.byref(self.vao))
            self.vao = ctypes.c_uint()

    # -- internals ------------------------------------------------------
    def _averaged(self):
        """The multisampled frame averaged in linear light, or None."""
        width, height, _samples = self.frame.shape
        if self.averaged.ensure(width, height):
            return None
        self.frame.resolve_colors(self.averaged)
        return self.averaged

    def _program(self, multisampled_color, multisampled_depth):
        key = (multisampled_color, multisampled_depth)
        if key in self.programs:
            return self.programs[key]
        from gl_viewer import _TONEMAP_GLSL
        fragment = COMPOSITE_FRAGMENT_SHADER
        # gl_SampleID, which runs the shader once per sample, needs GLSL 4.00.
        for token, value in (("@TONEMAP@", _TONEMAP_GLSL),
                             ("@COLOR_GRADE@", gl_color_grade.COLOR_GRADE_GLSL),
                             ("@BLOOM@", gl_bloom.APPLY_GLSL),
                             ("@BANDING@", gl_banding.GLSL),
                             ("@GROUND@", gl_ground_grid.GLSL),
                             ("@VERSION@", "400" if multisampled_depth else "330"),
                             ("@MULTISAMPLED_COLOR@", str(int(multisampled_color))),
                             ("@MULTISAMPLED_DEPTH@", str(int(multisampled_depth)))):
            fragment = fragment.replace(token, value)
        program = self.renderer._build_program(COMPOSITE_VERTEX_SHADER, fragment,
                                               "hdr composite")
        gl = self.gl
        loc = {name: gl.glGetUniformLocation(program, name.encode("ascii"))
               for name in COMPOSITE_UNIFORMS}
        if not self.vao.value:
            gl.glGenVertexArrays(1, ctypes.byref(self.vao))
        self.programs[key] = (program, loc)
        return self.programs[key]

    def _refuse(self, samples, message, **fields):
        from gl_viewer import _dbg_viewer
        self.failed.add(samples)
        _dbg_viewer(message, samples=samples, level="WARN", **fields)


def _covered(data):
    """The light (r, g, b) of the pixels in *data* that the scene covers."""
    values = iter(data)
    return [(red / share, green / share, blue / share)
            for red, green, blue, share in zip(values, values, values, values)
            if share > 0.5]
