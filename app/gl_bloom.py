"""The bloom of both games: light around what is very bright (gl_hdr adds it).

Anno 1800 (posteffect_aa_bloom.fx psBright, psBlur; order of default.pfx): the
light above the bias at half size, blurred twice, then twice more and wider.
Anno 117 (light.fx csBloomHighlight, csBloomDownscale, csBloomUpscale): the
light above the threshold at half size, halved again and again and mixed back
up; its lens flare (csLensFlareFeatures, csLensFlareBlur) mirrors one of the
levels through the middle of the picture. Each game runs its own shaders with its own numbers (bloom_1800, bloom_117).

Screen rows run upwards here and downwards in the games' shaders: ``game_pixel``
is the shader's own pixel. The preview's empty backdrop gives no light.
"""
from __future__ import annotations

import ctypes

import gl_color_grade
from gl_targets import (GL_FRAMEBUFFER, GL_RGBA16F, GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER,
                        GL_TEXTURE_MIN_FILTER, RenderTarget)

GL_TEXTURE0 = 0x84C0
GL_LINEAR = 0x2601
GL_TRIANGLES = 0x0004
GL_BLEND = 0x0BE2
GL_DEPTH_TEST = 0x0B71
GRADE_UNIT = 3
MOST_SAMPLES = 16       # size of the shaders' tables below

_HEAD = """
#version 330 core
uniform ivec2 u_in;              // size of the texture read
uniform ivec2 u_out;             // size of the texture written
out vec4 frag;
ivec2 game_pixel() {
    return ivec2(int(gl_FragCoord.x), u_out.y - 1 - int(gl_FragCoord.y));
}
vec2 here(vec2 game_uv) { return vec2(game_uv.x, 1.0 - game_uv.y); }
"""

# The frame's light at a pixel of the shader; outside there is none.
_SCENE = """
uniform sampler2D u_scene;
uniform sampler2D u_glow;
vec4 scene_at(ivec2 pixel) {
    if (any(lessThan(pixel, ivec2(0))) || any(greaterThanEqual(pixel, u_in))) return vec4(0.0);
    ivec2 at = ivec2(pixel.x, u_in.y - 1 - pixel.y);
    vec4 scene = texelFetch(u_scene, at, 0);
    return vec4(scene.rgb + texelFetch(u_glow, at, 0).rgb, scene.a);
}
"""

BRIGHT_1800 = _HEAD + _SCENE + """
uniform float u_bias;
uniform float u_brightness;
uniform float u_post_blur;
uniform float u_limit;
void main() {
    vec3 sum = vec3(0.0);
    for (int y = 0; y < 2; ++y) for (int x = 0; x < 2; ++x) {
        // int2(Position.xy * 2 + (x, y)) with Position at the pixel's middle.
        vec3 light = clamp(scene_at(game_pixel() * 2 + 1 + ivec2(x, y)).rgb, 0.0, u_limit);
        sum += mix(max(light - u_bias, 0.0) * u_brightness, light, u_post_blur);
    }
    frag = vec4(sum / 4.0, 1.0);
}
"""

BLUR_1800 = _HEAD + """
uniform sampler2D u_image;
uniform vec2 u_dir;
uniform float u_scale;
uniform int u_count;             // samples on one side
uniform float u_steps[@MOST@];
uniform float u_weights[@MOST@]; // the middle one first
void main() {
    vec2 uv = gl_FragCoord.xy / vec2(u_out), texel = 1.0 / vec2(u_in);
    vec3 sum = texture(u_image, uv).rgb * u_weights[0];
    float total = u_weights[0];
    for (int i = 0; i < u_count; ++i) {
        vec2 away = u_dir * (texel * u_steps[i] * u_scale + texel * 0.5);
        sum += (texture(u_image, uv + away).rgb + texture(u_image, uv - away).rgb)
             * u_weights[i + 1];
        total += 2.0 * u_weights[i + 1];
    }
    frag = vec4(sum / total, 1.0);
}
"""

HIGHLIGHT_117 = _HEAD + _SCENE + """
uniform float u_threshold;       // already divided by the eye's exposure
uniform float u_power;
@GRADE@
vec3 graded(ivec2 pixel) {
    vec4 light = scene_at(pixel);
    if (light.a <= 0.0) return color_grade(light.rgb);
    return color_grade(light.rgb / light.a) * light.a;
}
void main() {
    // One linear sample between four pixels.
    ivec2 first = game_pixel() * 2;
    ivec2 last = u_in - 1;
    vec3 sum = (graded(min(first, last)) + graded(min(first + ivec2(1, 0), last))
              + graded(min(first + ivec2(0, 1), last)) + graded(min(first + 1, last))) / 4.0;
    if (any(isinf(sum)) || any(isnan(sum))) sum = vec3(0.0);
    float norm = length(sum);
    frag = vec4(norm < u_threshold ? vec3(0.0)
                : sum * pow(max(norm - u_threshold, 0.0), u_power) / norm, 1.0);
}
"""

DOWN_117 = _HEAD + """
uniform sampler2D u_image;
uniform int u_count;
uniform vec3 u_samples[@MOST@];  // offset in pixels, weight
void main() {
    vec2 uv = vec2(2 * game_pixel() + 1) / vec2(u_in);
    vec3 sum = vec3(0.0);
    for (int i = 0; i < u_count; ++i)
        sum += u_samples[i].z * texture(u_image, here(uv + u_samples[i].xy / vec2(u_in))).rgb;
    frag = vec4(sum, 1.0);
}
"""

UP_117 = _HEAD + """
uniform sampler2D u_image;       // the smaller, blurrier level
uniform sampler2D u_sharper;
uniform float u_radius;
uniform float u_weight;
void main() {
    vec2 uv = gl_FragCoord.xy / vec2(u_out);
    vec3 blurred = vec3(0.0);
    for (int y = -1; y <= 1; ++y) for (int x = -1; x <= 1; ++x) {
        float weight = float((x == 0 ? 2 : 1) * (y == 0 ? 2 : 1)) / 16.0;
        blurred += weight * texture(u_image, uv + u_radius * vec2(x, y) / vec2(u_in)).rgb;
    }
    frag = vec4(mix(blurred, texelFetch(u_sharper, ivec2(gl_FragCoord.xy), 0).rgb, u_weight), 1.0);
}
"""

# The mirror through the middle looks the same with the rows either way up.
FLARE_117 = _HEAD + """
uniform sampler2D u_image;
uniform float u_ghost_strength;
uniform float u_halo_strength;
uniform float u_dispersal;
uniform float u_halo_size;
uniform float u_distortion;
uniform int u_ghosts;
vec3 split_sample(vec2 at, vec2 direction, float drift) {
    return vec3(texture(u_image, at - direction * drift).r, texture(u_image, at).g,
                texture(u_image, at + direction * drift).b);
}
void main() {
    vec2 uv = 1.0 - gl_FragCoord.xy / vec2(u_out);
    vec2 ghost = (0.5 - uv) * (u_dispersal / float(u_ghosts));
    if (length(ghost) < 0.001) ghost = vec2(1.0, 0.0);
    vec2 direction = normalize(ghost);
    float drift = u_distortion / float(u_out.x), corner = length(vec2(0.5));
    vec3 sum = vec3(0.0);
    for (int i = 0; i < u_ghosts; ++i) {
        vec2 at = clamp(uv + ghost * float(i), 0.0, 1.0);
        float weight = pow(abs(1.0 - length(0.5 - at) / corner), 10.0);
        sum += u_ghost_strength * weight * split_sample(at, direction, drift);
    }
    vec2 halo = direction * u_halo_size;
    float weight = pow(abs(1.0 - length(0.5 - fract(uv + halo)) / corner), 5.0);
    frag = vec4(sum + u_halo_strength * weight * split_sample(uv + halo, direction, drift), 1.0);
}
"""

FLARE_BLUR_117 = _HEAD + """
uniform sampler2D u_image;
uniform vec2 u_dir;
uniform int u_count;             // the middle sample included
uniform vec3 u_samples[@MOST@];  // offset in pixels, weight, 0
vec3 mirrored(vec2 pixel) {
    vec2 uv = mod(pixel / vec2(u_in), 2.0);
    return texture(u_image, 1.0 - abs(1.0 - uv)).rgb;
}
void main() {
    vec3 sum = u_samples[0].y * mirrored(gl_FragCoord.xy);
    for (int i = 1; i < u_count; ++i) {
        vec2 away = u_samples[i].x * u_dir;
        sum += u_samples[i].y * (mirrored(gl_FragCoord.xy - away) + mirrored(gl_FragCoord.xy + away));
    }
    frag = vec4(sum, 1.0);
}
"""

_SOURCES = {"1800 bright": BRIGHT_1800, "1800 blur": BLUR_1800, "117 highlight": HIGHLIGHT_117,
            "117 down": DOWN_117, "117 up": UP_117, "117 flare": FLARE_117,
            "117 flare blur": FLARE_BLUR_117}

# What the composite adds. 1800 takes both blurs half a texel up and left
# (psBloomCombineAA); 117 bloom and flare through the lens dirt (psBloomApply).
APPLY_UNIFORMS = ("u_bloom_game", "u_bloom_first", "u_bloom_second", "u_bloom_dirt",
                  "u_bloom_factors")
APPLY_GLSL = """
uniform int u_bloom_game;        // 0: none, 1: Anno 117, 2: Anno 1800
uniform sampler2D u_bloom_first;
uniform sampler2D u_bloom_second; // 1800: the wider blur; 117: the lens flare
uniform sampler2D u_bloom_dirt;  // 117
uniform vec3 u_bloom_factors;    // 1800: scene, first, second; 117: bloom, flare, dirt
vec3 bloom_light(vec2 uv) {
    if (u_bloom_game == 2) {
        vec2 at = uv + vec2(-0.5, 0.5) / vec2(textureSize(u_bloom_first, 0));
        return u_bloom_factors.y * texture(u_bloom_first, at).rgb
             + u_bloom_factors.z * texture(u_bloom_second, at).rgb;
    }
    if (u_bloom_game == 1) {
        vec3 dirt = textureLod(u_bloom_dirt, vec2(uv.x, 1.0 - uv.y), 0.0).rgb;
        return mix(vec3(1.0), dirt, u_bloom_factors.z)
             * (u_bloom_factors.x * texture(u_bloom_first, uv).rgb
                + u_bloom_factors.y * texture(u_bloom_second, uv).rgb);
    }
    return vec3(0.0);
}
"""


def level_sizes(width, height, least):
    """The sizes of Anno 117's levels: half the frame, then halves of that
    while both sides keep *least* pixels."""
    base = (max(width >> 1, 1), max(height >> 1, 1))
    sizes = [base]
    while True:
        size = tuple(max(side >> len(sizes), 1) for side in base)
        if min(size) < least or size == sizes[-1]:
            return sizes
        sizes.append(size)


class BloomPass:
    """Makes the bloom of one frame; :meth:`bind` hands it to the composite."""

    def __init__(self, renderer):
        self.renderer = renderer
        self.gl = renderer.gl
        self.targets = {}       # name -> RenderTarget
        self.programs, self._places = {}, {}    # (program, uniform) -> where it is
        self.dirt = 0           # Anno 117's lens dirt texture
        self.failed = False
        self.ready = None       # (game, first, second, dirt texture, factors)

    def run(self, bloom, frame, scene, glow, vao, grade=None, exposure=1.0):
        """Make the bloom of the averaged linear light *scene* + *glow*, both of
        *frame*'s size. *grade*: Anno 117's colour table; *exposure*: how far its
        eye adaptation brightens the frame."""
        self.ready = None
        if self.failed or bloom is None:
            return
        gl = self.gl
        gl.glDisable(GL_BLEND)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glBindVertexArray(vao)
        width, height = frame.shape[:2]
        light = (("u_scene", scene), ("u_glow", glow))
        try:
            if hasattr(bloom, "threshold"):
                self.ready = self._run_117(bloom, width, height, light, grade, exposure)
            else:
                self.ready = self._run_1800(bloom, width, height, light)
        except Exception as exc:  # noqa: BLE001 - the frame still draws without bloom
            from gl_viewer import _dbg_viewer
            self.failed = True
            _dbg_viewer("bloom failed; the picture is drawn without it", error=str(exc),
                        level="WARN")
        gl.glViewport(0, 0, width, height)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glEnable(GL_DEPTH_TEST)

    def bind(self, locations, unit):
        """Set the composite's bloom uniforms, on texture *unit* and the next two."""
        gl = self.gl
        game, *textures, factors = self.ready or (0, 0, 0, 0, (1.0, 0.0, 0.0))
        for offset, (name, texture) in enumerate(zip(
                ("u_bloom_first", "u_bloom_second", "u_bloom_dirt"), textures)):
            gl.glActiveTexture(GL_TEXTURE0 + unit + offset)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(locations[name], unit + offset)
        gl.glUniform1i(locations["u_bloom_game"], game)
        gl.glUniform3f(locations["u_bloom_factors"], *factors)

    def destroy(self):
        for target in self.targets.values():
            target.release()
        for program in self.programs.values():
            self.gl.glDeleteProgram(program)
        if self.dirt:
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self.dirt)))
        self.targets, self.programs, self.ready, self.dirt = {}, {}, None, 0
        self._places = {}

    # -- internals ------------------------------------------------------
    def _run_1800(self, bloom, width, height, light):
        size = (max(width // 2, 1), max(height // 2, 1))
        images = [self._target(f"1800 {index}", size) for index in range(3)]
        self._draw("1800 bright", images[0], (width, height), light,
                   u_bias=bloom.bias, u_brightness=bloom.brightness,
                   u_post_blur=bloom.post_blur, u_limit=bloom.limit)
        # default.pfx: bright1 = blur(bright0), bright2 = blur(bright1),
        # bright1 = blur(bright2), bright0 = blur(bright1).
        for (source, target), (x, y, scale) in zip(((0, 1), (1, 2), (2, 1), (1, 0)), bloom.passes):
            self._draw("1800 blur", images[target], size,
                       (("u_image", images[source].colors[0]),), u_dir=(x, y), u_scale=scale,
                       u_count=len(bloom.steps), u_steps=bloom.steps, u_weights=bloom.weights)
        return 2, images[2].colors[0], images[0].colors[0], 0, bloom.factors

    def _run_117(self, bloom, width, height, light, grade, exposure):
        if not self.dirt:
            raise RuntimeError("lens dirt NOT FOUND")
        sizes = level_sizes(width, height, bloom.least_size)
        down = [self._target(f"117 down {n}", size) for n, size in enumerate(sizes)]
        self._draw("117 highlight", down[0], (width, height), light, grade=grade,
                   u_threshold=bloom.threshold / exposure, u_power=bloom.power)
        for level in range(1, len(sizes)):
            self._draw("117 down", down[level], sizes[level - 1],
                       (("u_image", down[level - 1].colors[0]),),
                       u_count=len(bloom.samples), u_samples=bloom.samples)
        flare = self._run_flare(bloom.flare, down)
        blurred = down[-1]
        for level in reversed(range(len(sizes) - 1)):
            mixed = self._target(f"117 up {level}", sizes[level])
            self._draw("117 up", mixed, sizes[level + 1],
                       (("u_image", blurred.colors[0]), ("u_sharper", down[level].colors[0])),
                       u_radius=bloom.radius, u_weight=bloom.weight)
            blurred = mixed
        return (1, blurred.colors[0], flare, self.dirt,
                (bloom.strength, bloom.flare.strength if flare else 0.0, bloom.dirt))

    def _run_flare(self, flare, down):
        """The blurred lens flare's texture; 0 when the frame is too small for
        the level it takes."""
        if flare.level >= len(down):
            return 0
        source = down[flare.level]
        size = source.shape[:2]
        first, second = (self._target(f"117 flare {n}", size) for n in range(2))
        self._draw("117 flare", first, size, (("u_image", source.colors[0]),),
                   u_ghost_strength=flare.ghost_strength, u_halo_strength=flare.halo_strength,
                   u_dispersal=flare.dispersal, u_halo_size=flare.halo_size,
                   u_distortion=flare.distortion, u_ghosts=flare.ghosts)
        samples = tuple((offset, weight, 0.0) for offset, weight in flare.blur)
        for image, target, across in ((first, second, (1.0, 0.0)), (second, first, (0.0, 1.0))):
            self._draw("117 flare blur", target, size, (("u_image", image.colors[0]),),
                       u_dir=across, u_count=len(samples), u_samples=samples)
        return first.colors[0]

    def _target(self, name, size):
        target = self.targets.get(name)
        if target is None:
            target = self.targets[name] = RenderTarget(self.gl, GL_RGBA16F, has_depth=False)
        if target.shape != (*size, 0):
            status = target.ensure(*size)
            if status:
                raise RuntimeError(f"bloom target refused ({hex(status)})")
            self.gl.glBindTexture(GL_TEXTURE_2D, target.colors[0])
            for kind in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
                self.gl.glTexParameteri(GL_TEXTURE_2D, kind, GL_LINEAR)
        return target

    def _draw(self, name, target, source_size, textures, grade=None, **values):
        gl = self.gl
        program = self._program(name)
        width, height = target.shape[:2]
        gl.glBindFramebuffer(GL_FRAMEBUFFER, target.fbo)
        gl.glViewport(0, 0, width, height)
        gl.glUseProgram(program)
        for unit, (sampler, texture) in enumerate(textures):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(self._at(program, sampler), unit)
        if name == "117 highlight":
            locations = {uniform: self._at(program, uniform) for uniform in gl_color_grade.UNIFORMS}
            gl.glUniform1i(locations["u_graded"], int(grade is not None))
            gl.glUniform1i(locations["u_grade_table"], GRADE_UNIT)
            if grade is not None:
                grade.bind(locations, GRADE_UNIT)
        for uniform, size in (("u_in", source_size), ("u_out", (width, height))):
            gl.glUniform2iv(self._at(program, uniform), 1, (ctypes.c_int * 2)(*size))
        for uniform, value in values.items():
            self._set(self._at(program, uniform), value)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)

    def _set(self, location, value):
        """A number, a pair, or a table of numbers or of triples."""
        gl = self.gl
        if isinstance(value, int):
            gl.glUniform1i(location, value)
        elif isinstance(value, float):
            gl.glUniform1f(location, value)
        elif len(value) == 2:
            gl.glUniform2f(location, *value)
        elif isinstance(value[0], tuple):
            flat = [number for triple in value for number in triple]
            gl.glUniform3fv(location, len(value), (ctypes.c_float * len(flat))(*flat))
        else:
            gl.glUniform1fv(location, len(value), (ctypes.c_float * len(value))(*value))

    def _at(self, program, name):
        place = self._places.get((program, name))       # to ask the driver takes 1.3 ms a picture
        if place is None:
            place = self._places[program, name] = self.gl.glGetUniformLocation(
                program, name.encode("ascii"))
        return place

    def _program(self, name):
        if name not in self.programs:
            from gl_hdr import COMPOSITE_VERTEX_SHADER
            source = _SOURCES[name].replace("@MOST@", str(MOST_SAMPLES)).replace(
                "@GRADE@", gl_color_grade.COLOR_GRADE_GLSL)
            self.programs[name] = self.renderer._build_program(
                COMPOSITE_VERTEX_SHADER, source, f"bloom {name}")
        return self.programs[name]
