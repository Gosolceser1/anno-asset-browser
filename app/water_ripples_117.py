"""Anno 117's ripple map: the ocean simulation's highest band on the graphics card.

Port of the shipped ``ocean_simulation.fx`` (line numbers below) from compute to
OpenGL 3.3 fragment passes, one pass per dispatch and one per FFT step:

* csInitWaveSpectrum :169, once: H0 and the angular speed of every wave;
* csUpdateWaveSpectrum :250, per frame: the waves at cWaveTime;
* csFFTRadix2Vertical / Horizontal :662 / :708: the height in metres;
* csOceanWaveGradients :767: the slopes, then the mips.

The result stands in for ``cWaveGradients``: a one-slice 2D array whose red and
green are the slopes along world x and z. Blue is 0 there, as in the game;
alpha (the fold, for ocean foam) is not made, no model shader reads it.
Texel formats are the engine's, because 16-bit speeds shift the phases.

A box filter makes the mips, as in generate_mips.fx; that the engine uses that
shader for this texture is INFERRED. Numbers: wave_settings_117.
"""
from __future__ import annotations

import ctypes
import math
from contextlib import contextmanager

import wave_settings_117
from gl_targets import (GL_COLOR_ATTACHMENT0, GL_DRAW_FRAMEBUFFER, GL_FLOAT, GL_FRAMEBUFFER,
                        GL_FRAMEBUFFER_COMPLETE, GL_READ_FRAMEBUFFER, GL_RGBA, GL_RGBA16F,
                        GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER,
                        GL_TEXTURE_WRAP_S, GL_TEXTURE_WRAP_T, RenderTarget)

GAME = wave_settings_117.GAME

GL_R16F = 0x822D
GL_RG16F = 0x822F
GL_RG32F = 0x8230
GL_TEXTURE_2D_ARRAY = 0x8C1A
GL_TEXTURE0 = 0x84C0
GL_TEXTURE_MAX_LEVEL = 0x813D
GL_TEXTURE_MAX_ANISOTROPY_EXT = 0x84FE
GL_LINEAR = 0x2601
GL_LINEAR_MIPMAP_LINEAR = 0x2703
GL_REPEAT = 0x2901
GL_TRIANGLES = 0x0004
GL_FRONT_AND_BACK, GL_FILL = 0x0408, 0x1B02
# Saved and restored around the passes.
GL_CURRENT_PROGRAM = 0x8B8D
GL_VERTEX_ARRAY_BINDING = 0x85B5
GL_ACTIVE_TEXTURE = 0x84E0
GL_TEXTURE_BINDING_2D = 0x8069
GL_TEXTURE_BINDING_2D_ARRAY = 0x8C1D
GL_DRAW_FRAMEBUFFER_BINDING = 0x8CA6
GL_READ_FRAMEBUFFER_BINDING = 0x8CAA
GL_VIEWPORT = 0x0BA2
GL_POLYGON_MODE = 0x0B40
SWITCHES = (0x0BE2, 0x0B71, 0x0B44, 0x0C11)     # blend, depth test, cull face, scissor
MAX_ERRORS = 16                 # a lost context reports errors for ever

VERTEX_SHADER = """#version 330 core
void main() {
    vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
"""

SPECTRUM_SHADER = """
out vec4 o_wave;                // H0, the angular speed (cOmega), unused

// functions.fxh:1046
uint tea_rand(uint v0, uint v1) {
    v0 += ((v1 << tea_left) + tea_key0) ^ (v1 + tea_delta) ^ ((v1 >> tea_right) + tea_key1);
    v1 += ((v0 << tea_left) + tea_key2) ^ (v0 + tea_delta) ^ ((v0 >> tea_right) + tea_key3);
    return v1;
}

// functions_water.fxh:1026
float gauss(uint x, uint y) {
    float u1 = float(tea_rand(x, y) % SEED) / float(SEED);
    float u2 = float(tea_rand(y, x) % SEED) / float(SEED);
    return sqrt(gauss_scale * log(max(u1, gauss_floor))) * cos(TWOPI * u2);
}

// :65 and :94
float jonswap(float alpha, float omega_p, float omega) {
    float frac = omega_p / omega;
    float diff = omega - omega_p;
    float sigma = omega <= omega_p ? sigma_below : sigma_above;
    float r = exp(-diff * diff / (2.0 * sigma * sigma * omega_p * omega_p));
    return alpha * gravity * gravity / (omega * omega * omega * omega * omega)
         * exp(peak_falloff * frac * frac * frac * frac) * pow(gamma, r);
}
float tma(float alpha, float omega_p, float omega) {
    float omega_h = omega * sqrt(OCEAN_DEPTH / gravity);
    float phi = 1.0;
    if (omega_h <= shallow_end) phi = omega_h * omega_h / shallow_divisor;
    else if (omega_h < deep_start)
        phi = 1.0 - deep_curve * (deep_centre - omega_h) * (deep_centre - omega_h);
    return phi * jonswap(alpha, omega_p, omega);
}

// :123
float directional_spread(float theta, float omega_p, float omega) {
    float frac = omega / omega_p;
    float beta;
    if (frac < spread_low_end) beta = spread_low_scale * pow(frac, spread_low_power);
    else if (frac < spread_mid_end) beta = spread_mid_scale * pow(frac, spread_mid_power);
    else beta = pow(spread_high_base, spread_high_offset
                    + spread_high_scale * exp(spread_high_decay * log(frac * frac)));
    float sech = 1.0 / cosh(beta * theta);
    float donelan_banner = spread_share * beta * sech * sech / tanh(beta * PI);
    return mix(1.0 / TWOPI, donelan_banner, DIRECTIONALITY);
}

void main() {
    uvec2 texel = uvec2(gl_FragCoord.xy);
    float delta_k = TWOPI / PATCH;
    vec2 k = (vec2(texel) - float(SIZE) / 2.0) * delta_k;
    float k_length = length(k);
    float omega = sqrt(gravity * k_length);
    o_wave = vec4(0.0, 0.0, omega, 0.0);
    if (omega == 0.0 || MIN_K > k_length || MAX_K < k_length) return;
    float alpha = alpha_scale * pow(WIND_SPEED * WIND_SPEED / (FETCH * gravity), alpha_power);
    float omega_p = peak_scale * pow(gravity * gravity / (WIND_SPEED * FETCH), peak_power);
    // :214 hands the wind's x to atan2 as y; :263 reads the result transposed.
    float theta = atan(k.y, k.x) - atan(WIND.x, WIND.y);
    if (theta < -PI) theta += TWOPI;
    if (theta > PI) theta -= TWOPI;
    float phase = TWOPI * gauss(BAND, texel.y);
    float d_omega = gravity / (2.0 * omega);
    float energy = energy_scale * tma(alpha, omega_p, omega) * d_omega / k_length
                 * directional_spread(theta, omega_p, omega) * delta_k * delta_k;
    o_wave.xy = gauss(texel.x, texel.y) * vec2(cos(phase), sin(phase)) * sqrt(energy);
}
"""

ANIMATE_SHADER = """
uniform sampler2D u_input;      // SPECTRUM_SHADER's
uniform float u_seconds;        // cWaveTime
out vec4 o_wave;
void main() {
    ivec2 texel = ivec2(gl_FragCoord.xy);
    vec2 a = texelFetch(u_input, texel.yx, 0).xy;
    vec2 b = texelFetch(u_input, SIZE - 1 - texel.yx, 0).xy;    // not the conjugate (:263)
    float turn = texelFetch(u_input, texel, 0).z * u_seconds;
    float s = sin(turn), c = cos(turn);
    o_wave = vec4((a.x + b.x) * c - (a.y - b.y) * s,
                  (a.x - b.x) * s + (a.y + b.y) * c, 0.0, 0.0);
}
"""

# One turn of the loop at :678 / :724, seen from the element it stores.
FFT_SHADER = """
uniform sampler2D u_input;
uniform int u_part;             // inPartSize
uniform int u_rows;             // 0: along the columns, 1: along the rows
uniform int u_last;             // 1: keep the height (StoreRow), its sign corrected
out vec4 o_wave;
vec2 stored(int index, ivec2 texel) {
    return texelFetch(u_input, u_rows == 1 ? ivec2(index, texel.y)
                                           : ivec2(texel.x, index), 0).xy;
}
void main() {
    ivec2 texel = ivec2(gl_FragCoord.xy);
    int target = u_rows == 1 ? texel.x : texel.y;
    int in_part = target % u_part;
    int thread = target / (2 * u_part) * u_part + in_part;
    float angle = -PI / float(u_part) * float(in_part);
    vec2 w = vec2(cos(angle), sin(angle));
    vec2 even = stored(thread, texel);
    vec2 odd = stored(thread + SIZE / 2, texel);
    odd = vec2(w.x * odd.x - w.y * odd.y, w.y * odd.x + w.x * odd.y);
    vec2 sum = target % (2 * u_part) < u_part ? even + odd : even - odd;
    if (u_last == 1) sum = vec2(((texel.x + texel.y) & 1) == 1 ? -sum.x : sum.x, 0.0);
    o_wave = vec4(sum, 0.0, 0.0);
}
"""

GRADIENT_SHADER = """
uniform sampler2D u_input;      // the height
out vec4 o_wave;
float height(ivec2 texel) { return texelFetch(u_input, (texel + SIZE) % SIZE, 0).x; }
void main() {
    ivec2 texel = ivec2(gl_FragCoord.xy);
    float span = difference_span * PATCH / float(SIZE);
    o_wave = vec4((height(texel - ivec2(1, 0)) - height(texel + ivec2(1, 0))) / span,
                  (height(texel - ivec2(0, 1)) - height(texel + ivec2(0, 1))) / span, 0.0, 0.0);
}
"""

SHADERS = {"spectrum": SPECTRUM_SHADER, "animate": ANIMATE_SHADER,
           "fft": FFT_SHADER, "gradient": GRADIENT_SHADER}
UNIFORMS = ("u_input", "u_seconds", "u_part", "u_rows", "u_last")


def open_ripples(renderer, engine_files, game_light):
    """The ripple pass of the shown asset's region, or None: not Anno 117, or a
    setting is NOT FOUND (logged). *engine_files* is the viewer's ``(game,
    read_bytes)`` and *game_light* its ambient record (game_lighting.load)."""
    if not engine_files:
        return None
    game, read_bytes = engine_files
    settings = wave_settings_117.load(game, read_bytes, (game_light or {}).get("path"))
    return RipplePass(renderer, settings) if settings is not None else None


def settings_glsl(settings):
    """The GLSL constants of *settings* (WaveSettings) every pass starts with."""
    tea = {name: f"const uint {name} = {value}u;"
           for name, value in settings.numbers.items() if name.startswith("tea_")}
    floats = {name: value for name, value in settings.numbers.items() if name not in tea}
    floats |= {"PI": math.pi, "TWOPI": math.tau, "PATCH": settings.patch,
               "MIN_K": settings.min_k, "MAX_K": settings.max_k, "FETCH": settings.fetch,
               "WIND_SPEED": settings.wind_speed, "OCEAN_DEPTH": settings.ocean_depth,
               "DIRECTIONALITY": settings.directionality}
    return "\n".join((
        *tea.values(),
        *(f"const float {name} = {float(value)!r};" for name, value in floats.items()),
        "const vec2 WIND = vec2({!r}, {!r});".format(*settings.wind),
        f"const int SIZE = {settings.size};",
        f"const uint SEED = {settings.seed}u;",
        f"const uint BAND = {settings.band}u;"))


class RipplePass:
    """Keeps ``cWaveGradients``' highest slice at the time of the frame."""

    def __init__(self, renderer, settings):
        self.renderer = renderer
        self.gl = renderer.gl
        self.settings = settings
        self.texture = 0            # GL_TEXTURE_2D_ARRAY of one slice
        self.failed = False
        self._seconds = None        # the time self.texture shows
        self._programs = {}         # name -> (program, locations)
        self._texture_frame = ctypes.c_uint()
        self._targets = {name: RenderTarget(self.gl, kind, has_depth=False)
                         for name, kind in (("spectrum", GL_RGBA16F), ("waves", GL_RG16F),
                                            ("first", GL_RG32F), ("second", GL_RG32F),
                                            ("columns", GL_RG16F), ("height", GL_R16F))}

    def update(self, seconds, anisotropy=0.0):
        """The ripple texture *seconds* after the scene started, 0 when the
        driver refuses a pass (logged once). *anisotropy*: the game's limit
        (cAnisoWrapSampler), read when the texture is made. Leaves the OpenGL
        state as it was."""
        if self.failed:
            return 0
        if self.texture and seconds == self._seconds:
            return self.texture
        with _kept_state(self.gl):
            try:
                if not self.texture:
                    self._drain_errors()        # an older one is not ours
                    self._build(anisotropy)
                    self._draw("spectrum", self._targets["spectrum"].fbo, 0)
                self._animate(self.settings.start_seconds + seconds)
                if self._seconds is None and (error := self._drain_errors()):
                    raise RuntimeError(f"GL error {error:#x}")
            except Exception as exc:  # noqa: BLE001 - the water is drawn without ripples
                self._fail(exc)
                return 0
        self._seconds = seconds
        return self.texture

    def destroy(self):
        """Free everything; the next update builds it again."""
        gl = self.gl
        for target in self._targets.values():
            target.release()
        for program, _locations in self._programs.values():
            gl.glDeleteProgram(program)
        self._programs = {}
        if self._texture_frame.value:
            gl.glDeleteFramebuffers(1, ctypes.byref(self._texture_frame))
            self._texture_frame = ctypes.c_uint()
        if self.texture:
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self.texture)))
        self.texture, self._seconds = 0, None

    def _build(self, anisotropy):
        gl, size = self.gl, self.settings.size
        if size < 2 or size & (size - 1):
            raise RuntimeError(f"a grid of {size} has no radix-2 FFT")
        header = "#version 330 core\n" + settings_glsl(self.settings)
        for name, body in SHADERS.items():
            program = self.renderer._build_program(VERTEX_SHADER, header + body,
                                                   f"117 ripples {name}")
            self._programs[name] = (program, {
                uniform: gl.glGetUniformLocation(program, uniform.encode("ascii"))
                for uniform in UNIFORMS})
        for name, target in self._targets.items():
            status = target.ensure(size, size)
            if status:
                raise RuntimeError(f"the {name} target was refused ({status:#x})")
        self._make_texture(anisotropy)

    def _make_texture(self, anisotropy):
        gl, size = self.gl, self.settings.size
        if not hasattr(gl, "glFramebufferTextureLayer"):
            u, i = ctypes.c_uint, ctypes.c_int
            gl._ext("glFramebufferTextureLayer", None, u, u, u, i, i)
        made = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(made))
        self.texture = made.value
        gl.glBindTexture(GL_TEXTURE_2D_ARRAY, self.texture)
        gl.glTexImage3D(GL_TEXTURE_2D_ARRAY, 0, GL_RG16F, size, size, 1, 0,
                        GL_RGBA, GL_FLOAT, None)
        for name, value in ((GL_TEXTURE_MAX_LEVEL, self.settings.mips - 1),
                            (GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_REPEAT), (GL_TEXTURE_WRAP_T, GL_REPEAT)):
            gl.glTexParameteri(GL_TEXTURE_2D_ARRAY, name, value)
        if anisotropy > 1.0:
            gl.glTexParameterf(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_MAX_ANISOTROPY_EXT, anisotropy)
        gl.glGenFramebuffers(1, ctypes.byref(self._texture_frame))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self._texture_frame.value)
        gl.glFramebufferTextureLayer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, self.texture, 0, 0)
        if gl.glCheckFramebufferStatus(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE:
            raise RuntimeError("the ripple texture cannot be drawn into")

    def _animate(self, wave_time):
        gl, targets = self.gl, self._targets
        self._draw("animate", targets["waves"].fbo, targets["spectrum"].colors[0],
                   seconds=wave_time)
        self._transform(targets["waves"], targets["columns"], rows=0)
        self._transform(targets["columns"], targets["height"], rows=1)
        self._draw("gradient", self._texture_frame.value, targets["height"].colors[0])
        gl.glBindTexture(GL_TEXTURE_2D_ARRAY, self.texture)
        gl.glGenerateMipmap(GL_TEXTURE_2D_ARRAY)

    def _transform(self, source, result, rows):
        """One direction of the FFT, from *source* to *result*."""
        spare = [self._targets["first"], self._targets["second"]]
        part = 1
        while part < self.settings.size:
            last = part * 2 == self.settings.size
            target = result if last else spare[0]
            self._draw("fft", target.fbo, source.colors[0], part=part, rows=rows,
                       last=int(last and rows == 1))
            source = target
            spare.reverse()
            part *= 2

    def _draw(self, name, frame, source, seconds=None, **numbers):
        gl = self.gl
        program, locations = self._programs[name]
        gl.glBindFramebuffer(GL_FRAMEBUFFER, frame)
        gl.glViewport(0, 0, self.settings.size, self.settings.size)
        gl.glUseProgram(program)
        gl.glBindVertexArray(self.renderer._post_vao)
        gl.glBindTexture(GL_TEXTURE_2D, source)
        gl.glUniform1i(locations["u_input"], 0)
        if seconds is not None:
            gl.glUniform1f(locations["u_seconds"], seconds)
        for uniform, value in numbers.items():
            gl.glUniform1i(locations["u_" + uniform], value)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)

    def _drain_errors(self):
        """The first pending GL error, 0 without one; forgets them all."""
        first = 0
        for _error in range(MAX_ERRORS):
            error = self.gl.glGetError()
            if not error:
                break
            first = first or error
        return first

    def _fail(self, exc):
        from gl_viewer import _dbg_viewer
        _dbg_viewer("Anno 117 water ripples failed; the water is drawn without them",
                    level="WARN", error=f"{type(exc).__name__}: {exc}")
        self.failed = True
        self.destroy()


@contextmanager
def _kept_state(gl):
    """Set the state the passes need (texture unit 0, filled, no tests) and put
    back what was there."""
    def read(name, count=1):
        values = (ctypes.c_int * count)()
        gl.glGetIntegerv(name, values)
        return list(values)

    def switch(cap, on):
        (gl.glEnable if on else gl.glDisable)(cap)

    unit, program, vao, drawn, was_read = (
        read(name)[0] for name in (GL_ACTIVE_TEXTURE, GL_CURRENT_PROGRAM, GL_VERTEX_ARRAY_BINDING,
                                   GL_DRAW_FRAMEBUFFER_BINDING, GL_READ_FRAMEBUFFER_BINDING))
    viewport, fill = read(GL_VIEWPORT, 4), read(GL_POLYGON_MODE, 2)[0]
    switches = [(cap, read(cap)[0]) for cap in SWITCHES]
    gl.glActiveTexture(GL_TEXTURE0)
    textures = ((GL_TEXTURE_2D, read(GL_TEXTURE_BINDING_2D)[0]),
                (GL_TEXTURE_2D_ARRAY, read(GL_TEXTURE_BINDING_2D_ARRAY)[0]))
    try:
        for cap in SWITCHES:
            gl.glDisable(cap)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        yield
    finally:
        for kind, texture in textures:
            gl.glBindTexture(kind, texture)
        gl.glActiveTexture(unit)
        for cap, on in switches:
            switch(cap, on)
        gl.glPolygonMode(GL_FRONT_AND_BACK, fill)
        gl.glViewport(*viewport)
        gl.glBindVertexArray(vao)
        gl.glUseProgram(program)
        gl.glBindFramebuffer(GL_DRAW_FRAMEBUFFER, drawn)
        gl.glBindFramebuffer(GL_READ_FRAMEBUFFER, was_read)
