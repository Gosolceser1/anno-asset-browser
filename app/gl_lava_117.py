"""Draws Anno 117's lava rivers with the game's own shaders (lava_glsl_117).

Once per set of rivers the flow picture is made as the engine makes it: the
rivers' strips, one ExpandFlow, one Dilate (0x142513c40). Every frame then draws
the lava itself, tessellated, after the solid parts of the scene: the state block
sbInlandWater blends by alpha, tests and writes depth and drops back faces.
"""
from __future__ import annotations

import ctypes
from array import array
from typing import NamedTuple

import lava_glsl_117
import lava_rivers_117
from gl_targets import (GL_CLAMP_TO_EDGE, GL_FRAMEBUFFER, GL_NEAREST, GL_RGBA8, GL_TEXTURE_2D,
                        GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER, GL_TEXTURE_WRAP_S,
                        GL_TEXTURE_WRAP_T, RenderTarget)

GL_VERTEX_SHADER, GL_FRAGMENT_SHADER = 0x8B31, 0x8B30
GL_TESS_CONTROL_SHADER, GL_TESS_EVALUATION_SHADER = 0x8E88, 0x8E87
GL_LINK_STATUS = 0x8B82
GL_PATCHES, GL_PATCH_VERTICES = 0x000E, 0x8E72
GL_TRIANGLES, GL_TRIANGLE_STRIP = 0x0004, 0x0005
GL_ARRAY_BUFFER, GL_STATIC_DRAW, GL_FLOAT = 0x8892, 0x88E4, 0x1406
GL_TEXTURE0, GL_LINEAR = 0x84C0, 0x2601
GL_RED, GL_SHORT, GL_R16_SNORM = 0x1903, 0x1402, 0x8F98
GL_BLEND, GL_DEPTH_TEST, GL_CULL_FACE = 0x0BE2, 0x0B71, 0x0B44
GL_ONE, GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA = 1, 0x0302, 0x0303
GL_SRC1_ALPHA, GL_ONE_MINUS_SRC1_ALPHA = 0x8589, 0x88FB
_ATTRIBUTES = (3, 4, 4, 4, 2, 3, 1)
# Units the scene binds anew for every block; the sky's two stay as bound.
FLOW_UNIT, TERRAIN_UNIT = 2, 3


class LavaScene(NamedTuple):
    """The lava rivers a model shows."""
    rivers: tuple
    terrain: lava_rivers_117.Terrain
    flags: lava_rivers_117.Flags
    numbers: object             # lava_numbers_117.Numbers
    origin: tuple               # the island's place that is the scene's 0, 0, 0
                                # (the scene is the game's mirrored along X)
    started: float              # seconds since the lava broke out when the clock is 0
    read: object                # read(path): a shipped file's text

    def lava_time(self, seconds):
        """cLavaTimer: seconds since the lava started, below 0 when it is not
        running."""
        return self.started + seconds


class LavaPass:
    """The buffers, pictures and programs of one renderer."""

    def __init__(self, renderer, log):
        self.renderer, self.gl, self.log = renderer, renderer.gl, log
        self.scene = None           # the one the buffers are for
        self.failed = None          # the one that cannot be drawn
        self.programs = {}
        self.array, self.buffer = ctypes.c_uint(), ctypes.c_uint()
        self.heights = 0
        self.targets = ()           # the flow picture, last made first
        self.draws = ()             # (river, first patch corner, count)
        self.cluster = {}

    def draw(self, scene, proj, view, seconds, light, sky, hdr):
        """Draw *scene* into *hdr*'s scene. *light*: ``sh``, ``sun_dir``,
        ``sun_col``; *sky*: ``(cube unit, table unit, top level)`` or None.
        True when it was drawn."""
        if scene is self.failed or not self._ready(scene, hdr):
            return False
        gl = self.gl
        program, loc = self.programs["surface"]
        gl.glUseProgram(program)
        self._camera(loc, scene, proj, view)
        now = float(seconds)
        gl.glUniform4f(loc("cTimer"), now, 0.0, 0.0, 0.0)
        gl.glUniform1f(loc("cLavaTimer"), scene.lava_time(now))
        gl.glUniform3fv(loc("u_sh"), 9, _floats(v for rgb in light["sh"] for v in rgb))
        gl.glUniform3f(loc("u_sun_dir"), *light["sun_dir"])
        gl.glUniform3f(loc("u_sun_col"), *light["sun_col"])
        gl.glUniform1i(loc("u_has_sky"), int(sky is not None))
        if sky is not None:
            gl.glUniform1f(loc("u_env_max_lod"), sky[2])
        # Two kinds of sampler may not share a unit, not even unread.
        gl.glUniform1i(loc("u_env_specular"), sky[0] if sky else TERRAIN_UNIT + 1)
        gl.glUniform1i(loc("u_brdf_map"), sky[1] if sky else TERRAIN_UNIT)
        self._bind(loc, "cInlandWaterClusterFlowTex", FLOW_UNIT, self.targets[0].colors[0])
        self._bind(loc, "cFlowTerrainHeightTex", TERRAIN_UNIT, self.heights)
        hdr.draw_to_scene()
        gl.glEnable(GL_DEPTH_TEST)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA,
                               GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
        gl.glEnable(GL_CULL_FACE)
        gl.glBindVertexArray(self.array)
        gl.glPatchParameteri(GL_PATCH_VERTICES, 4)
        for river, first, count in self.draws:
            gl.glUniform1i(loc("cIWFlags"), river.flags)
            gl.glUniform1f(loc("cIWLavaFlowOffset"), river.offset)
            gl.glDrawArrays(GL_PATCHES, first, count)
        gl.glDisable(GL_CULL_FACE)
        gl.glActiveTexture(GL_TEXTURE0)
        self.renderer._particle_pass().restore_scene_state()
        hdr.resume_scene()
        return True

    def destroy(self):
        gl = self.gl
        for program, _loc in self.programs.values():
            gl.glDeleteProgram(program)
        self._release_scene()
        self.programs = {}

    # -- once per scene -------------------------------------------------
    def _ready(self, scene, hdr):
        if scene is self.scene:
            return True
        try:
            self._programs(scene)
            self._release_scene()
            self._upload(scene)
            self._make_flow(scene)
            self.scene = scene
        except Exception as exc:  # noqa: BLE001 - the rest of the scene still draws
            self.failed = scene
            self.log("flowing lava not drawn", level="WARN", error=str(exc)[:600])
        finally:
            gl = self.gl
            width, height, _samples = hdr.frame.shape
            gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo)
            gl.glViewport(0, 0, width, height)
            gl.glActiveTexture(GL_TEXTURE0)
            self.renderer._particle_pass().restore_scene_state()
            gl.glEnable(GL_DEPTH_TEST)
            hdr.resume_scene()
        return self.scene is scene

    def _programs(self, scene):
        if self.programs:
            return
        import gl_viewer
        gl = self.gl
        gl._ext("glPatchParameteri", None, ctypes.c_uint, ctypes.c_int)
        texts = lava_glsl_117.Shaders(scene.read, scene.numbers, gl_viewer._FRAGMENT_SHADER)
        whole = lava_glsl_117.WHOLE
        control, evaluation = GL_TESS_CONTROL_SHADER, GL_TESS_EVALUATION_SHADER
        vertex, first, second, pixel = texts.surface
        stages = {"flow": ((GL_VERTEX_SHADER, texts.flow[0]), (GL_FRAGMENT_SHADER, texts.flow[1])),
                  "surface": ((GL_VERTEX_SHADER, vertex), (control, first),
                              (evaluation, second), (GL_FRAGMENT_SHADER, pixel))}
        for name in ("still", "expand", "dilate"):
            stages[name] = ((GL_VERTEX_SHADER, whole), (GL_FRAGMENT_SHADER, getattr(texts, name)))
        made = {name: self._linked(name, parts) for name, parts in stages.items()}
        program, loc = made["surface"]
        gl.glUseProgram(program)
        for name, value in scene.numbers.fields.items():
            if isinstance(value, float):
                gl.glUniform1f(loc(name), value)
            else:
                gl.glUniform3f(loc(name), *value)
        # The engine loads the one 1.0 for both.
        for name in ("cIWWaveSpeed", "cIWWaveSize"):
            gl.glUniform1f(loc(name), scene.numbers.wave_speed)
        # Zero: the flow comes from the rivers, not from a picture file.
        gl.glUniform1i(loc("cIWShaderFlags"), 0)
        self.programs = made

    def _linked(self, name, parts):
        gl, label = self.gl, f"lava 117 {name}"
        program = gl.glCreateProgram()
        shaders = [self.renderer._compile(kind, text, label) for kind, text in parts]
        for shader in shaders:
            gl.glAttachShader(program, shader)
        gl.glLinkProgram(program)
        for shader in shaders:
            gl.glDeleteShader(shader)
        done = ctypes.c_int()
        gl.glGetProgramiv(program, GL_LINK_STATUS, ctypes.byref(done))
        if not done.value:
            text, length = ctypes.create_string_buffer(4096), ctypes.c_int()
            gl.glGetProgramInfoLog(program, 4096, ctypes.byref(length), text)
            gl.glDeleteProgram(program)
            raise RuntimeError(f"{label}: {text.value.decode('utf-8', 'replace')}")
        places = {}

        def find(uniform):
            if uniform not in places:
                places[uniform] = gl.glGetUniformLocation(program, uniform.encode("ascii"))
            return places[uniform]
        return program, find

    def _upload(self, scene):
        gl, step = self.gl, lava_rivers_117.VERTEX_FLOATS
        values, draws, strips = array("f"), [], []
        made = [lava_rivers_117.strip(river, scene.numbers.pieces, scene.flags)
                for river in scene.rivers]
        for river, (vertices, patches) in zip(scene.rivers, made):
            draws.append((river, len(values) // step, len(patches)))
            for corner in patches:
                values.extend(vertices[corner * step:(corner + 1) * step])
        for vertices, _patches in made:
            strips.append((len(values) // step, len(vertices) // step))
            values.extend(vertices)
        gl.glGenVertexArrays(1, ctypes.byref(self.array))
        gl.glGenBuffers(1, ctypes.byref(self.buffer))
        gl.glBindVertexArray(self.array)
        gl.glBindBuffer(GL_ARRAY_BUFFER, self.buffer)
        gl.glBufferData(GL_ARRAY_BUFFER, 4 * len(values),
                        (ctypes.c_float * len(values)).from_buffer(values), GL_STATIC_DRAW)
        at = 0
        for place, count in enumerate(_ATTRIBUTES):
            gl.glEnableVertexAttribArray(place)
            gl.glVertexAttribPointer(place, count, GL_FLOAT, 0, 4 * step, ctypes.c_void_p(at))
            at += 4 * count
        self.draws, self.strips = tuple(draws), tuple(strips)
        self.cluster = _cluster([vertices for vertices, _patches in made])
        self.heights = self._heights(scene.terrain)

    def _heights(self, terrain):
        gl, texture = self.gl, ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(texture))
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, texture)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_R16_SNORM, terrain.texels, terrain.texels, 0,
                        GL_RED, GL_SHORT, terrain.heights)
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_LINEAR), (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        return texture.value

    def _make_flow(self, scene):
        gl = self.gl
        size = self.cluster["size"]
        self.targets = tuple(RenderTarget(gl, GL_RGBA8, has_depth=False) for _ in range(2))
        for target in self.targets:
            refused = target.ensure(*size)
            if refused:
                raise RuntimeError(f"flow picture refused ({refused:#x})")
            gl.glBindTexture(GL_TEXTURE_2D, target.colors[0])
            for name in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
                gl.glTexParameteri(GL_TEXTURE_2D, name, GL_NEAREST)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glDisable(GL_CULL_FACE)
        gl.glDisable(GL_BLEND)
        gl.glViewport(0, 0, *size)
        gl.glBindVertexArray(self.array)
        drawn, made = self.targets
        gl.glBindFramebuffer(GL_FRAMEBUFFER, drawn.fbo)
        gl.glUseProgram(self.programs["still"][0])
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        program, loc = self.programs["flow"]
        gl.glUseProgram(program)
        self._cluster_uniforms(loc, scene)
        self._bind(loc, "cFlowTerrainHeightTex", TERRAIN_UNIT, self.heights)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_SRC1_ALPHA, GL_ONE_MINUS_SRC1_ALPHA,
                               GL_SRC1_ALPHA, GL_ONE_MINUS_SRC1_ALPHA)
        for first, count in self.strips:
            gl.glDrawArrays(GL_TRIANGLE_STRIP, first, count)
        gl.glDisable(GL_BLEND)
        for name in ("expand", "dilate"):
            program, loc = self.programs[name]
            gl.glBindFramebuffer(GL_FRAMEBUFFER, made.fbo)
            gl.glUseProgram(program)
            self._bind(loc, "cExpandFlowSrc", FLOW_UNIT, drawn.colors[0])
            gl.glDrawArrays(GL_TRIANGLES, 0, 3)
            drawn, made = made, drawn
        self.targets = drawn, made
        self.log("lava rivers ready", rivers=len(self.draws), flow_picture=list(size),
                 patches=sum(count for *_rest, count in self.draws) // 4)

    def _release_scene(self):
        gl = self.gl
        for target in self.targets:
            target.release()
        if self.heights:
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self.heights)))
        if self.array.value:
            gl.glDeleteVertexArrays(1, ctypes.byref(self.array))
            gl.glDeleteBuffers(1, ctypes.byref(self.buffer))
        self.array, self.buffer = ctypes.c_uint(), ctypes.c_uint()
        self.targets, self.heights, self.scene = (), 0, None

    # -- uniforms -------------------------------------------------------
    def _bind(self, loc, name, unit, texture):
        gl = self.gl
        gl.glActiveTexture(GL_TEXTURE0 + unit)
        gl.glBindTexture(GL_TEXTURE_2D, texture)
        gl.glUniform1i(loc(name), unit)

    def _cluster_uniforms(self, loc, scene):
        gl = self.gl
        width, height = self.cluster["size"]
        gl.glUniform2f(loc("cClusterFlowOriginWS"), *self.cluster["origin"])
        gl.glUniform2f(loc("cClusterFlowRecSizeWS"), 1.0 / width, 1.0 / height)
        gl.glUniform4f(loc("cClusterFlowTextureSize"), width, height, 1.0 / width, 1.0 / height)
        gl.glUniform2f(loc("cClusterFlowRecTerrainSize"), *(1.0 / scene.terrain.size,) * 2)

    def _camera(self, loc, scene, proj, view):
        """The camera in the island's own space, which is not mirrored."""
        gl = self.gl
        self._cluster_uniforms(loc, scene)
        view = [-value for value in view[:4]] + list(view[4:])
        moved = view.copy()
        for row in range(3):
            moved[12 + row] -= sum(view[4 * axis + row] * scene.origin[axis] for axis in range(3))
        eye = [-sum(moved[4 * axis + row] * moved[12 + row] for row in range(3))
               for axis in range(3)]
        gl.glUniform4f(loc("cCameraBuffer[0].CamPosition"), *eye, 1.0)
        for name, matrix in (("MtxView", moved), ("MtxProj", proj)):
            gl.glUniformMatrix4fv(loc(f"cCameraBuffer[0].{name}"), 1, 0, _floats(matrix))


def _cluster(strips):
    """Origin and size of the flow picture: whole metres around all vertices."""
    step = lava_rivers_117.VERTEX_FLOATS
    origin, size = [], []
    for axis in (0, 2):
        values = [value for vertices in strips for value in vertices[axis::step]]
        low = int(min(values) // 1)
        origin.append(low)
        size.append(int(-(-max(values) // 1)) - low)
    return {"origin": origin, "size": size}


def _floats(values):
    values = [float(value) for value in values]
    return (ctypes.c_float * len(values))(*values)
