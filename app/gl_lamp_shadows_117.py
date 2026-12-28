"""OpenGL side of Anno 117's lamp shadows (lamp_shadow_rules_117).

All maps lie in one depth picture. A map is drawn at once when it is new or its
lamp moved. While things that cast move, the game follows with 8 faces a frame, the
most important lamps first, and so does this, but the maps that waited longest come
first: here every map holds moving things, and none may be left behind for good.
All faces of a frame are drawn together: each block as many times as there are
faces, the vertex shader sending each to its map.

The game keeps two maps for each lamp, one for things that stand still and one
for things that move, and multiplies what they let through; here one map holds
both, which gives the same shadows but for the soft edges where two cross.
"""
from __future__ import annotations

import ctypes
import math
from array import array
from typing import NamedTuple

import lamp_shadow_glsl_117 as glsl
import lamp_shadow_plan_117
import scene_markers
from gl_targets import GL_CLAMP_TO_EDGE, GL_DEPTH_ATTACHMENT, GL_DEPTH_BUFFER_BIT, \
    GL_DEPTH_COMPONENT, GL_FLOAT, GL_FRAMEBUFFER, GL_FRAMEBUFFER_COMPLETE, GL_TEXTURE_2D, \
    GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER, GL_TEXTURE_WRAP_S, GL_TEXTURE_WRAP_T
from gl_uniforms import Locations

GAME = "117"
_FACES_BINDING = 3          # after lamp_grid's blocks
GL_DEPTH_COMPONENT32F = 0x8CAC
GL_LINEAR = 0x2601
GL_TEXTURE_COMPARE_MODE, GL_TEXTURE_COMPARE_FUNC = 0x884C, 0x884D
GL_COMPARE_REF_TO_TEXTURE = 0x884E
GL_LESS, GL_GREATER, GL_GEQUAL = 0x0201, 0x0204, 0x0206
GL_NONE = 0
GL_DEPTH_TEST, GL_BLEND, GL_SCISSOR_TEST = 0x0B71, 0x0BE2, 0x0C11
GL_CLIP_DISTANCE0 = 0x3000
GL_FRONT_AND_BACK, GL_FILL = 0x0408, 0x1B02
GL_UNIFORM_BUFFER, GL_DYNAMIC_DRAW = 0x8A11, 0x88E8
GL_TRUE = 1
_CLIPS = 4


class LampShadowPass:
    """The maps of one renderer's lamps."""

    def __init__(self, renderer, rules, shaders, casters, log):
        self.renderer, self.gl = renderer, renderer.gl
        self.rules, self.shaders = rules, shaders
        self.casters = casters          # skinned -> (vertex shader, position, normal, fragment)
        self.log = log
        self.programs = {}              # skinned -> (program, locations)
        self.atlas = self.fbo = self.faces = None
        self.failed = False
        self.plan = self.model = None
        self.drawn = {}                 # lamp's place in the list -> _Shown
        self.frame, self.stamp = 0, None
        self.maps_drawn = 0             # in the last frame
        self.behind = False             # a map still shows things where they were

    def update(self, lamps, lit, seconds, eye, casters_stamp):
        """Draw what changed of the maps of the *lit* ones of *lamps*, seen from
        *eye*. *casters_stamp* differs when something that casts moved. Returns
        ``{id(lamp): (x, y, size)}``, the maps' places in the picture (0..1)."""
        self.maps_drawn = 0
        if self.failed or (self.atlas is None and not self._create()):
            self.behind = False
            return {}
        self.caster_program(bool(getattr(self.renderer, "_draws_skinned", False)))
        if self.renderer.model is not self.model:
            self.model, self.drawn = self.renderer.model, {}
            self.plan = lamp_shadow_plan_117.Plan(self.rules)
        shining = {index: _Lamp(lamp, seconds) for index, lamp in enumerate(lamps)
                   if lamp.get("castShadows") and id(lamp) in lit}
        shining = {index: lamp for index, lamp in shining.items() if lamp.reach > self.rules.near}
        self.plan.settle([(index, lamp.place, lamp.reach, lamp.cos_outer)
                          for index, lamp in shining.items()], eye)
        tiles = self.plan.tiles
        chosen = self._stale(tiles, shining, casters_stamp)
        if chosen:
            self._draw([(tiles[index], shining[index]) for index in chosen])
        self.frame, self.maps_drawn = self.frame + 1, len(chosen)
        self.drawn = {index: _Shown(tiles[index], shining[index], casters_stamp, self.frame)
                      if index in chosen else self.drawn[index] for index in tiles}
        self.behind = any(shown.stamp != casters_stamp for shown in self.drawn.values())
        size = float(self.rules.atlas)
        return {id(lamps[index]): (tile.x / size, tile.y / size, tile.size / size)
                for index, tile in tiles.items()}

    def _stale(self, tiles, shining, stamp):
        """The lamps whose maps this frame draws."""
        moving, self.stamp = stamp != self.stamp, stamp
        chosen, late = [], []
        for index, tile in tiles.items():
            shown = self.drawn.get(index)
            if shown is None or shown[:2] != (tile, shining[index]):
                chosen.append(index)
            elif shown.stamp != stamp:
                late.append((shown.frame, index))
        faces = 0
        for _frame, index in sorted(late):
            faces += shining[index].faces
            if moving and chosen and faces > self.rules.faces_a_frame:
                break
            chosen.append(index)
        return chosen

    def caster_program(self, skinned):
        """Program and uniform locations that draw into the maps."""
        if skinned not in self.programs:
            vertex, position, normal, fragment = self.casters[skinned]
            program = self.renderer._build_program(
                glsl.caster(vertex, position, normal, self.rules, self.shaders), fragment,
                "skinned lamp shadow" if skinned else "lamp shadow")
            self.gl.glUniformBlockBinding(
                program, self.gl.glGetUniformBlockIndex(program, glsl.FACES_BLOCK.encode()),
                _FACES_BINDING)
            self.programs[skinned] = (program, Locations(self.gl, program))
        return self.programs[skinned]

    def _faces_of(self, tile, lamp):
        """The uniform rows of a map's faces."""
        size = float(self.rules.atlas)
        half = math.pi / 4.0 if lamp.cos_outer is None else math.acos(lamp.cos_outer)
        # 0x14247fca0: cLocalShadowBiasFactor, the width of a texel one metre away.
        bias = 2.0 * math.tan(half) / tile.size
        for face in range(lamp.faces):
            yield (*lamp.place, bias, *lamp.away, 1.0 / math.tan(half),
                   (tile.x + face % 3 * tile.size) / size, (tile.y + face // 3 * tile.size) / size,
                   tile.size / size, lamp.reach,
                   -1.0 if lamp.cos_outer is not None else float(face), 0.0, 0.0, 0.0)

    def _draw(self, maps):
        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.fbo.value)
        gl.glViewport(0, 0, self.rules.atlas, self.rules.atlas)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthMask(GL_TRUE)
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glClearDepth(0.0)
        gl.glEnable(GL_SCISSOR_TEST)
        for tile, lamp in maps:
            across, down = (lamp_shadow_plan_117.CUBE if lamp.cos_outer is None
                            else lamp_shadow_plan_117.CONE)
            gl.glScissor(tile.x, tile.y, across * tile.size, down * tile.size)
            gl.glClear(GL_DEPTH_BUFFER_BIT)
        gl.glDisable(GL_SCISSOR_TEST)
        gl.glClearDepth(1.0)
        gl.glDepthFunc(GL_GREATER)          # near 1, far 0
        for clip in range(_CLIPS):
            gl.glEnable(GL_CLIP_DISTANCE0 + clip)
        faces = [face for one in maps for face in self._faces_of(*one)]
        for first in range(0, len(faces), glsl.MAX_FACES):
            part = faces[first:first + glsl.MAX_FACES]
            data = array("f", (value for face in part for value in face))
            gl.glBindBuffer(GL_UNIFORM_BUFFER, self.faces)
            gl.glBufferSubData(GL_UNIFORM_BUFFER, 0, len(data) * data.itemsize,
                               ctypes.c_void_p(data.buffer_info()[0]))
            gl.glBindBuffer(GL_UNIFORM_BUFFER, 0)
            gl.glBindBufferBase(GL_UNIFORM_BUFFER, _FACES_BINDING, self.faces)
            self.renderer.draw_lamp_casters(self, len(part))
        for clip in range(_CLIPS):
            gl.glDisable(GL_CLIP_DISTANCE0 + clip)
        gl.glDepthFunc(GL_LESS)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)

    def _create(self):
        gl = self.gl
        self.atlas, self.fbo, self.faces = (ctypes.c_uint() for _ in range(3))
        gl.glGenTextures(1, ctypes.byref(self.atlas))
        gl.glBindTexture(GL_TEXTURE_2D, self.atlas.value)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_DEPTH_COMPONENT32F, self.rules.atlas,
                        self.rules.atlas, 0, GL_DEPTH_COMPONENT, GL_FLOAT, None)
        # cLinearClampCmpSampler; lit where the point is no farther than the map.
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_LINEAR), (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_COMPARE_MODE, GL_COMPARE_REF_TO_TEXTURE),
                            (GL_TEXTURE_COMPARE_FUNC, GL_GEQUAL)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        gl.glGenFramebuffers(1, ctypes.byref(self.fbo))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.fbo.value)
        gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_TEXTURE_2D,
                                  self.atlas.value, 0)
        gl.glDrawBuffer(GL_NONE)
        gl.glReadBuffer(GL_NONE)
        status = gl.glCheckFramebufferStatus(GL_FRAMEBUFFER)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        gl.glGenBuffers(1, ctypes.byref(self.faces))
        gl.glBindBuffer(GL_UNIFORM_BUFFER, self.faces)
        gl.glBufferData(GL_UNIFORM_BUFFER, glsl.MAX_FACES * glsl.FACE_ROWS * 16, None,
                        GL_DYNAMIC_DRAW)
        gl.glBindBuffer(GL_UNIFORM_BUFFER, 0)
        if status != GL_FRAMEBUFFER_COMPLETE:
            self.failed = True
            self.log("lamp shadows off: the driver has no such depth picture",
                     status=hex(status), level="WARN")
        return not self.failed

    def destroy(self):
        gl = self.gl
        for program, _locations in self.programs.values():
            gl.glDeleteProgram(program)
        self.programs = {}
        if self.atlas is not None:
            gl.glDeleteFramebuffers(1, ctypes.byref(self.fbo))
            gl.glDeleteTextures(1, ctypes.byref(self.atlas))
            gl.glDeleteBuffers(1, ctypes.byref(self.faces))
            self.atlas = None


class _Shown(NamedTuple):
    """What a map was drawn with, and in which frame."""
    tile: tuple
    lamp: object
    stamp: object
    frame: int


class _Lamp:
    """Where a lamp shines from and to; equal while its map stays right."""

    def __init__(self, lamp, seconds):
        self.place = tuple(scene_markers.light_position_at(lamp, seconds))
        self.reach = scene_markers.light_reach(lamp, GAME)
        spot = scene_markers.light_spot(lamp)
        self.cos_outer, self.away = None, (0.0, 0.0, 0.0)
        if spot and spot[2] > 0.0:
            self.cos_outer, self.away = spot[1], tuple(-value for value in spot[0])

    @property
    def faces(self):
        return 6 if self.cos_outer is None else 1

    def __eq__(self, other):
        return isinstance(other, _Lamp) and vars(self) == vars(other)

    __hash__ = None
