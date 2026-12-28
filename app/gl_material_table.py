"""All materials of a building in one table on the graphics card.

A part used to be drawn after some hundred settings of its material were compared and the
different ones sent, part by part, in every picture. Here the scene shader looks them up
itself: they stand in a buffer, one row for each material, and the textures stand there too,
by handles (ARB_bindless_texture). Then the card draws all solid parts in a few calls
(glMultiDrawElementsIndirect, OpenGL 4.6), and each finds its row by the number of its draw.

What is in a row is not written down anywhere twice: the code that sends the settings of a
material (GLMeshRenderer._set_material) runs once into a ``Noted``, and the shader is the
scene's own text, with those uniforms turned into look-ups (``tabled``). Where the driver
lacks something the parts are drawn one by one as before. NV_gpu_shader5 is asked for because
neighbouring pixels of one call may read different textures: the specification of
ARB_bindless_texture leaves that undefined without it.
"""
from __future__ import annotations

import ctypes
import re
import struct
from array import array

import gl_bundles
import gl_corners

GL_TRIANGLES, GL_TEXTURE_2D, GL_TEXTURE0 = 0x0004, 0x0DE1, 0x84C0
GL_DRAW_INDIRECT_BUFFER, GL_SHADER_STORAGE_BUFFER = 0x8F3F, 0x90D2
GL_STATIC_DRAW, GL_CULL_FACE = 0x88E4, 0x0B44
MATERIALS_BINDING, ROWS_BINDING = 1, 2      # gl_least_alpha uses 0
FIRST = "u_table_first"     # the number of a call's first draw
SIZES = {"float": 1, "int": 1, "vec2": 2, "vec3": 3, "vec4": 4, "sampler2D": 2}
# The settings that only some materials have. Every table has a place for them: with each
# mixture of materials came shaders of its own, and to build one takes half a second.
RARE = ("u_parallax_samples", "u_parallax_fade", "u_cutout_rect", "u_window_placing",
        "u_window_numbers", "u_piece_position", "u_piece_rotation", "u_piece_ranges",
        "u_piece_frames", "u_piece_signs", "u_piece_turns", "u_piece_repeat")
_DECLARED = re.compile(r"^uniform (\w+) (\w+);[^\n]*\n", re.M)
_MAIN = re.compile(r"^void main\(\) \{\n", re.M)
_EXTENSION = re.compile(r"^#extension [^\n]*\n", re.M)
_VERSION = """#version 460 core
#extension GL_ARB_bindless_texture : require
#extension GL_NV_gpu_shader5 : require
"""
_BUFFER = """layout(std430, binding = %d) readonly buffer Materials { uvec4 g_materials[]; };
""" % MATERIALS_BINDING
_VERTEX_HEAD = """layout(std430, binding = %d) readonly buffer Rows { uint g_rows[]; };
uniform int %s;
flat out int v_material;
#define THIS_MATERIAL int(g_rows[%s + gl_DrawID])
""" % (ROWS_BINDING, FIRST, FIRST)
_FRAGMENT_HEAD = """flat in int v_material;
#define THIS_MATERIAL v_material
"""


class NoTable(Exception):
    """This driver or this shader cannot draw from a table."""


class Noted:
    """Stands in for the GL functions while a material is set: its uniforms are written
    down by name and not sent; everything else goes on to the driver."""

    def __init__(self, gl):
        self._gl, self._unit = gl, GL_TEXTURE0
        self.values, self._textures = {}, {}

    def __getattr__(self, name):
        if name.startswith("glUniform"):
            raise NoTable(f"{name} in a material's settings")
        return getattr(self._gl, name)

    def _note(self, place, *values):
        name = getattr(place, "name", None)
        if name is not None:        # None: the program has no such setting
            self.values[name] = values

    glUniform1i = glUniform1f = glUniform2f = glUniform3f = glUniform4f = _note

    def glActiveTexture(self, unit):
        self._gl.glActiveTexture(unit)
        self._unit = unit

    def glBindTexture(self, target, texture):
        self._gl.glBindTexture(target, texture)
        self._textures[self._unit - GL_TEXTURE0, target] = texture

    def texture(self, name):
        """The texture in the slot that the sampler *name* reads; 0: none was bound."""
        return self._textures.get((self.values[name][0], GL_TEXTURE_2D), 0)


class Layout:
    """Where each setting stands in a row of vec4s."""

    def __init__(self, kinds):
        """*kinds*: ``{name: GLSL type}`` of the settings."""
        self.kinds, self.places, used = dict(kinds), {}, []
        # The larger ones first; each goes where there is room for the whole of it.
        for name, kind in sorted(kinds.items(), key=lambda item: (-SIZES[item[1]], item[0])):
            size = SIZES[kind]
            row = next((row for row, filled in enumerate(used) if filled + size <= 4), len(used))
            if row == len(used):
                used.append(0)
            self.places[name] = row, used[row]
            used[row] += size
        self.rows = max(1, len(used))

    @property
    def key(self):
        return tuple(sorted(self.kinds.items()))

    def defines(self):
        """GLSL that reads the settings of THIS_MATERIAL under their own names."""
        lines = []
        for name, (row, first) in sorted(self.places.items()):
            kind = self.kinds[name]
            taken = f"g_materials[THIS_MATERIAL * {self.rows} + {row}]." + (
                "xyzw"[first:first + SIZES[kind]])
            lines.append(f"#define {name} " + (
                f"int({taken})" if kind == "int" else f"sampler2D({taken})"
                if kind == "sampler2D" else f"uintBitsToFloat({taken})"))
        return "\n".join(lines) + "\n"

    def packed(self, noted, handle_of):
        """The bytes of one material's row."""
        row = bytearray(16 * self.rows)
        for name, (line, first) in self.places.items():
            kind, at = self.kinds[name], 16 * line + 4 * first
            values = noted.values.get(name)
            if kind == "sampler2D":
                struct.pack_into("<Q", row, at,
                                 handle_of(0 if values is None else noted.texture(name)))
            elif values is not None:
                struct.pack_into(f"<{len(values)}{'i' if kind == 'int' else 'f'}", row, at,
                                 *(map(int, values) if kind == "int" else values))
        return bytes(row)


def declared(sources):
    """``{name: type}`` of the uniforms in the shader *sources* that a table can hold."""
    return {name: kind for text in sources for kind, name in _DECLARED.findall(text)
            if kind in SIZES}


def tabled(vertex, fragment, layout):
    """The two shader texts, reading the settings of *layout* from the table."""
    made = []
    for text, head in ((vertex, _VERTEX_HEAD), (fragment, _FRAGMENT_HEAD)):
        text = text.lstrip()
        version, _line, body = text.partition("\n")
        if not version.startswith("#version") or len(_MAIN.findall(body)) != 1:
            raise NoTable("the scene shader is not as expected")
        body = _DECLARED.sub(
            lambda found: "" if found[2] in layout.kinds else found[0], body)
        if head is _VERTEX_HEAD:
            body = _MAIN.sub("void main() {\n    v_material = THIS_MATERIAL;\n", body)
        extensions = "".join(_EXTENSION.findall(body))      # they stand before all else
        body = _EXTENSION.sub("", body)
        made.append(_VERSION + extensions + _BUFFER + head + layout.defines() + body)
    return tuple(made)


class Handles:
    """The textures' handles, usable by every shader."""

    def __init__(self, gl):
        self.gl, self._found = gl, {}
        number, whole = ctypes.c_uint, ctypes.c_uint64
        for name, result, kind in (
                ("glGetTextureHandleARB", whole, number),
                ("glMakeTextureHandleResidentARB", None, whole),
                ("glIsTextureHandleResidentARB", ctypes.c_ubyte, whole)):
            if getattr(gl, name, None) is None:
                gl._ext_optional(name, result, kind)
            if getattr(gl, name, None) is None:
                raise NoTable(f"{name} is not there")
        if getattr(gl, "glMultiDrawElementsIndirect", None) is None:
            raise NoTable("glMultiDrawElementsIndirect is not there")

    def of(self, texture):
        handle = self._found.get(texture)
        if handle is None:
            handle = self.gl.glGetTextureHandleARB(texture)
            if not handle:
                raise NoTable(f"no handle for texture {texture}")
            if not self.gl.glIsTextureHandleResidentARB(handle):
                self.gl.glMakeTextureHandleResidentARB(handle)
            self._found[texture] = handle
        return handle

    def forget(self):
        """The textures are gone, and others may get their names."""
        self._found = {}


class Table:
    """The rows of the materials of one run of parts, and their draws."""

    def __init__(self, gl):
        self.gl = gl
        self._buffers = (ctypes.c_uint * 3)()   # the materials, a row for each draw, the draws
        gl.glGenBuffers(3, self._buffers)
        self.calls, self.stories = [], []
        self._following = gl_bundles.Following(gl)

    def _fill(self, target, buffer, data):
        self.gl.glBindBuffer(target, buffer)
        self.gl.glBufferData(target, len(data), ctypes.c_char_p(data), GL_STATIC_DRAW)
        self.gl.glBindBuffer(target, 0)

    def set_materials(self, rows):
        self._fill(GL_SHADER_STORAGE_BUFFER, self._buffers[0], b"".join(rows))

    def set_draws(self, draws, stories=()):
        """*draws*: ``(cull, row, gl_bundles.Draw)`` in any order; a Draw whose source is
        None is a wall and not a shared mesh. *stories*: for each story of the exploded view
        the draws of the walls that it cuts there, for ``draw_story``."""
        rows, self._following = array("I"), gl_bundles.Following(self.gl)
        self.calls = self._sorted(draws, rows)
        self.stories = [self._sorted(own, rows) for own in stories]
        if rows:
            self._fill(GL_SHADER_STORAGE_BUFFER, self._buffers[1], rows.tobytes())
        if self._following.commands:
            self._fill(GL_DRAW_INDIRECT_BUFFER, self._buffers[2],
                       self._following.commands.tobytes())

    def _sorted(self, draws, rows):
        """The calls that make *draws*; adds what they need to *rows* and to the commands."""
        sorts, calls = {}, []
        for cull, row, draw in draws:
            sorts.setdefault((bool(cull), draw.array, draw.source), []).append((row, draw))
        # Walls first: changing to the shared meshes and back costs.
        for (cull, name, source), alike in sorted(
                sorts.items(), key=lambda item: (item[0][2] is not None, item[0][1])):
            calls.append((cull, name, source, len(rows), len(alike)))
            for row, draw in alike:
                rows.append(row)
                self._following.add(draw)
        return calls

    def follow(self, levels):
        """Draw people with the meshes that the PlaceLevels *levels* chose last."""
        self._following.follow(levels, self._buffers[2])

    def draw(self, first_place, read, each_story=None):
        """Draw it all. *first_place*: of the uniform FIRST; *read(array, source)* binds a
        vertex array that reads its copies from *source*; *each_story(count)* goes through
        the stories (gl_exploded.PieceMoves)."""
        gl = self.gl
        gl.glBindBufferBase(GL_SHADER_STORAGE_BUFFER, MATERIALS_BINDING, self._buffers[0])
        gl.glBindBufferBase(GL_SHADER_STORAGE_BUFFER, ROWS_BINDING, self._buffers[1])
        self._make(self.calls, first_place, read)
        if self.stories:
            for story in each_story(len(self.stories)):
                self._make(self.stories[story], first_place, read)

    def _make(self, calls, first_place, read):
        gl = self.gl
        for cull, name, source, first, count in calls:
            read(name, source)
            gl.glBindBuffer(GL_DRAW_INDIRECT_BUFFER, self._buffers[2])
            gl.glUniform1i(first_place, first)
            if cull:
                gl.glEnable(GL_CULL_FACE)
            gl.glMultiDrawElementsIndirect(
                GL_TRIANGLES, gl_corners.GL_UNSIGNED_INT,
                ctypes.c_void_p(gl_bundles.BYTES * first), count, 0)
            if cull:
                gl.glDisable(GL_CULL_FACE)

    def destroy(self):
        if self._buffers is not None:
            self.gl.glDeleteBuffers(3, self._buffers)
            self._buffers = None
