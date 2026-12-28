"""What one draw of particles needs, as a row of a table that goes to the graphics card once
for a picture: for each draw only its row is named, where each value was a call before.

The shaders of gl_particles, gl_particle_lines and gl_refraction declare these values as
uniforms; ``source`` puts the block in their place, under the same names.
"""
from __future__ import annotations

import ctypes
import re
import struct

import particle_117
import particle_lamps_117
import particle_normal
import particle_playback
import particle_trail

GL_UNIFORM_BUFFER, GL_STREAM_DRAW = 0x8A11, 0x88E0
GL_UNIFORM_BUFFER_OFFSET_ALIGNMENT = 0x8A34
BLOCK = "ParticleRow"
BINDING = 7                 # lamp_grid and gl_lamp_shadows_117 have those below
MAP_BITS = {"albedo": 1, "emissive": 2, "rtbk": 4, "motion": 8}

# In the order of the block (std140: a vec3 and the number behind it fill 16 bytes).
_LAMPS = particle_lamps_117.MOST
FIELDS = (
    ("mat4", "u_model"), ("vec4", "u_tint"), ("vec4", "u_crop"),
    ("vec3", "u_grid"), ("float", "u_fps"), ("vec3", "u_center"), ("float", "u_time"),
    ("vec3", "u_extents"), ("float", "u_frame"), ("vec3", "u_shift"), ("float", "u_side"),
    ("vec2", "u_offset"), ("vec2", "u_texel"), ("vec2", "u_wind"), ("float", "u_size"),
    ("float", "u_boost"), ("float", "u_pull"), ("float", "u_frame_seconds"),
    ("float", "u_night_left"), ("float", "u_emissive_intensity"),
    ("float", "u_unexposed"), ("float", "u_motion_by"), ("int", "u_count"), ("int", "u_movie"),
    ("int", "u_aligned"), ("int", "u_edge_fade"), ("int", "u_occlude"), ("int", "u_soft"),
    ("int", "u_born"), ("int", "u_bumped"), ("int", "u_additive"), ("int", "u_lit"),
    ("int", "u_shadowed"), ("int", "u_maps"), ("int", "u_lamp_count"), ("int", "u_row_end"),
    (f"vec4[{_LAMPS}]", "u_lamp_place"), (f"vec4[{_LAMPS}]", "u_lamp_colour"))
_SIZES = {"mat4": 16, "vec4": 4, "vec3": 3, "vec2": 2, "float": 1, "int": 1,
          f"vec4[{_LAMPS}]": 4 * _LAMPS}
ROW = struct.Struct("<" + "".join(
    ("i" if kind == "int" else f"{_SIZES[kind]}f") for kind, _name in FIELDS))
_GLSL = f"layout(std140) uniform {BLOCK} {{\n" + "".join(
    f"    {kind} {name};\n" for kind, name in FIELDS) + "};\n"
_DECLARED = re.compile(r"^uniform \w+ (?:%s)(?:\[\w+\])?;.*\n" % "|".join(
    name for _kind, name in FIELDS), re.M)
_NO_LAMPS = (0.0,) * (8 * _LAMPS)


def source(text):
    """The shader *text* with the block in place of the uniforms that are in it."""
    text = _DECLARED.sub("", text.lstrip("\n"))
    head = re.match(r"(?:#(?!ifdef).*\n)+", text).end()      # the version and the game's defines
    return text[:head] + _GLSL + text[head:]


def row_of(batch, light, soft, shaded=False, bends=False):
    """The values of the draw *batch* (particle_playback.SpriteBatch) in the order of FIELDS.
    *light*: as ParticlePass.draw has it; *soft*: whether the depth behind is known; *shaded*:
    whether shadows fall on effects in this picture; *bends*: it is drawn by gl_refraction."""
    effect, trail = batch.effect, batch.trail
    crop, mode, fps, grid, texel = batch.uv
    is_117, bumped = batch.game == "117", particle_normal.ROLE in batch.maps
    maps, unexposed, lamps = 0, 1.0, _NO_LAMPS
    if is_117:
        for role in batch.maps:
            maps |= MAP_BITS.get(role, 0)
        unexposed = particle_117.exposure_bypass(
            batch.bypass_exposure, batch.lit and light, (light or {}).get("exposure"))
        if batch.lamps:
            lamps = lamp_values(batch.lamps)
    lit = bool(light)
    return (*batch.matrix, *batch.tint, *crop, *grid, fps, *effect.center, batch.time,
            *effect.occlusion_extents, batch.frame,
            *(trail.shift if trail is not None else (0.0, 0.0, 0.0)),
            trail.side if trail is not None else 1.0,
            *batch.center_offset, *texel, *batch.wind, batch.size, batch.rgb_scale,
            batch.pull, batch.frame_seconds, particle_playback.night_share(batch, light),
            batch.emissive_intensity, unexposed, batch.motion,
            effect.frame_count, mode,
            batch.view_mode if is_117 and not bends else int(batch.aligned),
            int(batch.edge_fade), int(batch.occluded and lit), int(batch.soft and soft),
            int(trail is not None and batch.line != particle_trail.TRAIL), int(bumped),
            int(batch.additive), int(batch.lit and lit), int(shaded and batch.shadowed and lit),
            maps, len(batch.lamps) if is_117 else 0, 0, *lamps)


def lamp_values(lamps):
    """The end of a row: *lamps* (particle_lamps_117.strongest)."""
    left = _LAMPS - len(lamps)
    return (*(value for place, reach, *_ in lamps for value in (*place, reach)),
            *(0.0,) * (4 * left),
            *(value for *_, colour, radius in lamps for value in (*colour, radius)),
            *(0.0,) * (4 * left))


class RowTable:
    """The table on the graphics card, filled again by each pass that draws particles."""

    def __init__(self, gl):
        self.gl = gl
        self.buffer = None
        self.stride = ROW.size

    @staticmethod
    def attach(gl, program):
        """Let *program* read its row from the table."""
        gl.glUniformBlockBinding(
            program, gl.glGetUniformBlockIndex(program, BLOCK.encode("ascii")), BINDING)

    def _make(self):
        gl, self.buffer, step = self.gl, ctypes.c_uint(), ctypes.c_int()
        gl.glGenBuffers(1, ctypes.byref(self.buffer))
        gl.glGetIntegerv(GL_UNIFORM_BUFFER_OFFSET_ALIGNMENT, ctypes.byref(step))
        step = max(step.value, 16)
        self.stride = (ROW.size + step - 1) // step * step

    def fill(self, batches, light, soft, shaded=False, bends=False):
        """Bring the rows of *batches* (see row_of) to the card."""
        if self.buffer is None:
            self._make()
        gl, stride = self.gl, self.stride
        table = bytearray(stride * len(batches))
        steps = next((batch.steps[0] for batch in batches if batch.steps), None)
        if steps is not None:
            steps.fill(table, stride, batches, light, soft, shaded, bends)
        else:
            for number, batch in enumerate(batches):
                ROW.pack_into(table, number * stride,
                              *row_of(batch, light, soft, shaded, bends))
        gl.glBindBuffer(GL_UNIFORM_BUFFER, self.buffer)
        gl.glBufferData(GL_UNIFORM_BUFFER, len(table),
                        (ctypes.c_char * len(table)).from_buffer(table), GL_STREAM_DRAW)

    def use(self, number):
        """The next draw is that of row *number*."""
        self.gl.glBindBufferRange(
            GL_UNIFORM_BUFFER, BINDING, self.buffer, number * self.stride, ROW.size)
