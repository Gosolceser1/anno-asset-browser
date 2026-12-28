"""OpenGL side of the games' ambient occlusion (ssao_glsl).

As in the games' frames: the scene is drawn once for its depth and the direction
its surfaces look, then ``ambient_ssao.fx`` turns that into one darkening value
per pixel, which the scene shader mixes into its light. What a game does its own
way is in gl_ambient_occlusion_1800 and gl_ambient_occlusion_117.
"""
from __future__ import annotations

import ctypes

from gl_targets import GL_FRAMEBUFFER, GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, \
    GL_TEXTURE_MIN_FILTER, RenderTarget
from gl_uniforms import Locations

GL_R8 = 0x8229
GL_R16F = 0x822D
GL_RG16F = 0x822F
GL_RGBA16F = 0x881A
GL_R11F_G11F_B10F = 0x8C3A
GL_LINEAR = 0x2601
GL_TEXTURE0 = 0x84C0
GL_TRIANGLES = 0x0004
GL_DEPTH_TEST = 0x0B71
GL_BLEND = 0x0BE2
GL_LESS = 0x0201
GL_TRUE, GL_FALSE = 1, 0
GL_COLOR_BUFFER_BIT, GL_DEPTH_BUFFER_BIT = 0x4000, 0x0100
GL_FRONT_AND_BACK, GL_FILL = 0x0408, 0x1B02

def _unavailable():
    """gl_viewer's error; that module imports this one."""
    from gl_viewer import GLUnavailable
    return GLUnavailable


class AmbientOcclusionPass:
    """Makes the darkening texture of a frame, or none."""

    GAME = ""
    RULES = SHADER = None       # the game's modules: its numbers, its shader
    SCENE_FORMAT = 0            # of the picture that holds the normals
    EMPTY = (0.0, 0.0, 0.0, 0.0)    # its colour where nothing is drawn
    TARGETS = {}                # name -> format of the pictures in between
    SMOOTH = ()                 # those that are read between two pixels
    # (shader, target it fills, {map: target or picture it reads})
    STEPS = ()
    PARALLEL = False            # whether it has shaders for a view without perspective

    def __init__(self, renderer, screen_vertex_shader, log):
        self.renderer = renderer
        self.gl = renderer.gl
        self.screen_vertex_shader = screen_vertex_shader
        self.log = log
        self.rules = None
        self.failed = False
        self.programs = {}                      # (shader name, parallel) -> (program, locations)
        self.defines = {}
        gl = self.gl
        self.scene = RenderTarget(gl, self.SCENE_FORMAT)
        self.targets = {name: RenderTarget(gl, kind, has_depth=False)
                        for name, kind in self.TARGETS.items()}
        self.model = None
        self.parts = {}                         # material -> what part_of says
        self.told = set()

    def draw_scene(self, proj, view):
        """Draw the depth and the normals (its own framebuffer is bound)."""
        raise NotImplementedError

    def part_of(self, material, info, model):
        """``(how it is drawn into them, whether it receives, alpha limit or None)``."""
        raise NotImplementedError

    def depth_numbers(self, near, far):
        """Uniforms with the range of the depth buffer being read."""
        raise NotImplementedError

    def shader_text(self, entry, defines, parallel):
        """GLSL of one step, None when it is NOT FOUND."""
        return self.SHADER.fragment_source(entry, defines)

    def prepare(self):
        """Build what draw_scene needs; raises GLUnavailable."""

    def draw(self, proj, view, width, height, distance=0.0):
        """The frame's darkening texture; 0 when it cannot be made. *distance*:
        for a parallel view, how far the eye of an equally large view stands."""
        if self.failed or min(width, height) < 8:
            return 0
        parallel = proj[15] != 0.0
        if parallel and not (self.PARALLEL and distance > 0.0):
            self._tell("ambient occlusion is off in the orthographic view: "
                       "the game's shader needs a perspective camera")
            return 0
        if self.rules is None and not self._load():
            return 0
        if not self._programs_ready(parallel):
            return 0
        if not self._sized(width, height):
            return 0
        gl = self.gl
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthFunc(GL_LESS)
        gl.glDepthMask(GL_TRUE)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.scene.fbo)
        gl.glViewport(0, 0, width, height)
        gl.glClearColor(*self.EMPTY)
        gl.glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT)
        gl.glBindVertexArray(self.renderer.vao)
        try:
            self.draw_scene(proj, view)
        except _unavailable() as exc:
            self._give_up(exc)
            gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
            return 0
        gl.glDisable(GL_DEPTH_TEST)
        self._compute(proj, view, width, height, distance if parallel else 0.0)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindVertexArray(self.renderer.vao)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        return self.targets[self.STEPS[-1][1]].colors[0]

    def part(self, material):
        """part_of() of a material of the model shown."""
        model = self.renderer.model
        if model is not self.model:
            self.model, self.parts = model, {}
        if material not in self.parts:
            info = (getattr(model, "material_info", None) or {}).get(material) or {}
            self.parts[material] = self.part_of(material, info, model)
        return self.parts[material]

    def destroy(self):
        for target in (self.scene, *self.targets.values()):
            target.release()
        for program, _loc in self.programs.values():
            self.gl.glDeleteProgram(program)
        self.programs = {}

    def _load(self):
        found = self.RULES.rules()
        try:
            if found is None:
                raise _unavailable()("a number of the game's settings was NOT FOUND")
            self.defines = {"NUM_DIRECTIONS": found.directions, "NUM_STEPS": found.steps,
                            "KERNEL_RADIUS": found.kernel, "SLICES": len(found.jitter)}
            if found.adaptive:
                self.defines["USE_ADAPTIVE_SAMPLING"] = 1
            self.prepare()
        except _unavailable() as exc:
            self._give_up(exc)
            return False
        self.rules = found
        self.log("ambient occlusion ready", game=self.GAME, directions=found.directions, steps=found.steps,
                 blur=found.kernel, view_distance=found.camera_far)
        return True

    def _programs_ready(self, parallel):
        """Build the steps of a perspective or a *parallel* view on first use."""
        for entry, _target, _maps in self.STEPS:
            if (entry, parallel) in self.programs:
                continue
            try:
                source = self.shader_text(entry, self.defines, parallel)
                if source is None:
                    raise _unavailable()(f"{entry} NOT FOUND in the game's shader")
                program = self.renderer._build_program(
                    self.screen_vertex_shader, source, f"ambient occlusion {entry}")
            except _unavailable() as exc:
                self._give_up(exc)
                return False
            self.programs[entry, parallel] = (program, Locations(self.gl, program))
        return True

    def _sized(self, width, height):
        gl = self.gl
        for target in (self.scene, *self.targets.values()):
            fresh = target.shape != (width, height, 0)
            status = target.ensure(width, height)
            if status:
                self.failed = True
                self._tell("ambient occlusion is off: a render target was refused",
                           status=hex(status))
                return False
            if fresh and any(target is self.targets[name] for name in self.SMOOTH):
                # The blur's outer samples read between two pixels.
                gl.glBindTexture(GL_TEXTURE_2D, target.colors[0])
                for name in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
                    gl.glTexParameteri(GL_TEXTURE_2D, name, GL_LINEAR)
        return True

    def _compute(self, proj, view, width, height, distance):
        gl = self.gl
        if distance:        # depth grows evenly from the eye's place
            near = distance + (proj[14] + 1.0) / proj[10]
            far = distance + (proj[14] - 1.0) / proj[10]
            numbers = self.rules.constants(width, height, proj[0] * distance,
                                           proj[5] * distance, near, far)
            numbers.update(cLinearizeDepth0=far - near, cLinearizeDepth1=near,
                           u_eye_distance=distance)
        else:
            near = proj[14] / (proj[10] - 1.0)
            far = proj[14] / (proj[10] + 1.0)
            numbers = self.rules.constants(width, height, proj[0], proj[5], near, far)
        numbers.update(self.depth_numbers(near, far))
        # The shader multiplies row vectors and looks along +z, OpenGL along -z.
        turned = [(-1.0 if column == 2 else 1.0) * view[row * 4 + column]
                  if row < 3 and column < 3 else float(row == column)
                  for column in range(4) for row in range(4)]
        jitter = [value for row in self.rules.jitter for value in row]
        pictures = {"scene depth": self.scene.depth, "normals": self.scene.colors[0],
                    **{name: target.colors[0] for name, target in self.targets.items()}}
        gl.glBindVertexArray(self.renderer._post_vao)
        for entry, target, maps in self.STEPS:
            program, loc = self.programs[entry, bool(distance)]
            gl.glBindFramebuffer(GL_FRAMEBUFFER, self.targets[target].fbo)
            gl.glUseProgram(program)
            gl.glUniform2i(loc["u_size"], width, height)
            gl.glUniform4fv(loc["u_jitter"], len(self.rules.jitter),
                            (ctypes.c_float * len(jitter))(*jitter))
            gl.glUniformMatrix4fv(loc[self.SHADER.VIEW_MATRIX], 1, GL_FALSE,
                                  (ctypes.c_float * 16)(*turned))
            for name, value in numbers.items():
                if isinstance(value, tuple):
                    gl.glUniform2f(loc[name], *value)
                else:
                    gl.glUniform1f(loc[name], value)
            for unit, (name, picture) in enumerate(maps.items()):
                gl.glActiveTexture(GL_TEXTURE0 + unit)
                gl.glBindTexture(GL_TEXTURE_2D, pictures[picture])
                gl.glUniform1i(loc[name], unit)
            gl.glDrawArrays(GL_TRIANGLES, 0, 3)

    def _give_up(self, reason):
        self.failed = True
        self._tell("ambient occlusion is off", reason=str(reason)[:600])

    def _tell(self, message, **fields):
        if message not in self.told:
            self.told.add(message)
            self.log(message, level="WARN", **fields)
