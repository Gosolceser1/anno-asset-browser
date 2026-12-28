"""One animated figure at many places: a stadium's audience.

The figure is posed once, and the graphics card draws it again at each place
(Anno 117 model_base.fxh ApplyEntityTransformations: bones, then the place, then
the model's own world matrix). Every copy carries the number of its place; a
small texture holds the place's matrix and the copy's clothing colours.

In a package the places are kept once per CFG entry (asset extra) and named by
the placements that use them (node extra).
"""
from __future__ import annotations

import base64
import ctypes
import struct
from array import array

EXTRA = "annoPlaces"        # asset extra: the lists; node extra: the number of one
NUMBER = "annoPlacesRandom"     # node extra: the model's random number
UNIT = 44                   # the texture slot; gl_viewer.LAST_TEXTURE_UNIT counts it
UNIFORM = "u_places"
FIRST = 2                   # the first place: 1 is what the card fills in without a number
_TEXELS = 5                 # a place's: three rows of its matrix, two colours
_PER_ROW = 256
_ROW = struct.Struct("<12f")
_WHITE = (1.0, 1.0, 1.0)
GL_TEXTURE0, GL_TEXTURE_2D = 0x84C0, 0x0DE1
GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER, GL_NEAREST = 0x2801, 0x2800, 0x2600
GL_RGBA, GL_RGBA32F, GL_FLOAT = 0x1908, 0x8814, 0x1406

GLSL = """
uniform sampler2D u_places;
flat out vec4 v_place_dye;              // the copy's own clothing colours; w: it has some
flat out vec3 v_place_dye2;
// Put a posed corner at the place of its copy.
void to_place(float number, inout vec3 position, inout vec3 normal) {
    v_place_dye = vec4(0.0);
    v_place_dye2 = vec3(0.0);
    int place = int(number + 0.5) - %d;
    if (place < 0) return;
    ivec2 at = ivec2((place %% %d) * %d, place / %d);
    vec4 x = texelFetch(u_places, at, 0);
    vec4 y = texelFetch(u_places, at + ivec2(1, 0), 0);
    vec4 z = texelFetch(u_places, at + ivec2(2, 0), 0);
    v_place_dye = texelFetch(u_places, at + ivec2(3, 0), 0);
    v_place_dye2 = texelFetch(u_places, at + ivec2(4, 0), 0).rgb;
    vec4 posed = vec4(position, 1.0);
    position = vec3(dot(x, posed), dot(y, posed), dot(z, posed));
    normal = vec3(dot(x.xyz, normal), dot(y.xyz, normal), dot(z.xyz, normal));
    float size = length(normal);
    if (size > 0.0) normal /= size;
}
""" % (FIRST, _PER_ROW, _TEXELS, _PER_ROW)


_MIRROR_X = (1, -1, -1, -1, -1, 1, 1, 1, -1, 1, 1, 1)   # M * place * M, value by value


def stored(rows, mirror=False):
    """The places *rows* (48 bytes each) as a package's document holds them, on
    its side of the X mirror with *mirror*."""
    if mirror:
        rows = b"".join(_ROW.pack(*(value * sign for value, sign in zip(row, _MIRROR_X)))
                        for row in _ROW.iter_unpack(rows))
    return base64.b64encode(rows).decode("ascii")


class Places:
    """The places of one placed figure, in the space of the package."""

    def __init__(self, text, world, number=0):
        """*text*: ``stored`` places, in the space of the model, whose matrix
        by columns is *world*; *number*: the model's random number."""
        self.number = int(number or 0)
        self.world = tuple(world)
        outer = [[world[axis + 4 * column] for column in range(4)] for axis in range(3)]
        inner = _inverse(outer)
        self.rows = [_product(_product(outer, (row[0:4], row[4:8], row[8:12])), inner)
                     for row in _ROW.iter_unpack(base64.b64decode(text))]

    def __len__(self):
        return len(self.rows)

    def moved(self, points):
        """*points* at every place."""
        return [tuple(a * x + b * y + c * z + d for a, b, c, d in row)
                for row in self.rows for x, y, z in points]


def _product(a, b):
    """Two matrices of three rows, the last (0, 0, 0, 1) left out."""
    return tuple(tuple(sum(row[k] * b[k][column] for k in range(3))
                       + (row[3] if column == 3 else 0.0) for column in range(4)) for row in a)


def _inverse(m):
    a, b, c = (row[:3] for row in m)
    turned = [(b[1] * c[2] - b[2] * c[1], a[2] * c[1] - a[1] * c[2], a[1] * b[2] - a[2] * b[1]),
              (b[2] * c[0] - b[0] * c[2], a[0] * c[2] - a[2] * c[0], a[2] * b[0] - a[0] * b[2]),
              (b[0] * c[1] - b[1] * c[0], a[1] * c[0] - a[0] * c[1], a[0] * b[1] - a[1] * b[0])]
    size = sum(a[k] * turned[k][0] for k in range(3))
    if not size:
        raise ValueError("a figure with places is flat")
    rows = [[value / size for value in row] for row in turned]
    return [(*row, -sum(row[k] * m[k][3] for k in range(3))) for row in rows]


def colours(columns, place):
    """The two clothing colours of the copy at place number *place*:
    model_common.fxh takes column (random number + place) of the palette."""
    channels = [tuple(min(1.0, max(0.0, float(value))) for value in colour[:3])
                for colour in columns[place % len(columns)][:2]]
    return (*channels[0], 1.0), (*channels[-1], 1.0)


def texels(copies):
    """The texture of *copies*: ``(places, palette columns or None)`` per drawn
    figure, in the order of their numbers."""
    found = array("f")
    for places, columns in copies:
        known = [colours(columns, place) for place in range(len(columns))] if columns else ()
        for place, row in enumerate(places.rows):
            for values in row:
                found.extend(values)
            first, second = (known[(places.number + place) % len(known)] if known
                             else ((*_WHITE, 0.0), (*_WHITE, 0.0)))
            found.extend(first)
            found.extend(second)
    whole = _PER_ROW * _TEXELS * 4
    found.extend(array("f", bytes(4 * (-len(found) % whole))))
    return found


class PlaceTexture:
    """The places of one renderer's model on the graphics card."""

    def __init__(self, gl):
        self.gl = gl
        self._texture = 0
        self.used = False

    def upload(self, copies):
        """Take over *copies* (``texels``); none: the model has no such figure."""
        self.used = bool(copies)
        if not self.used:
            return
        gl, data = self.gl, texels(copies)
        gl.glActiveTexture(GL_TEXTURE0 + UNIT)
        if not self._texture:
            handle = ctypes.c_uint()
            gl.glGenTextures(1, ctypes.byref(handle))
            self._texture = handle.value
        gl.glBindTexture(GL_TEXTURE_2D, self._texture)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA32F, _PER_ROW * _TEXELS,
                        len(data) // (_PER_ROW * _TEXELS * 4), 0, GL_RGBA, GL_FLOAT,
                        ctypes.c_void_p(data.buffer_info()[0]))
        gl.glActiveTexture(GL_TEXTURE0)

    def bind(self, locations):
        """Set the current program's sampler; also while there are no places:
        two kinds of sampler may not share a slot."""
        gl = self.gl
        gl.glUniform1i(locations[UNIFORM], UNIT)
        if self.used:
            gl.glActiveTexture(GL_TEXTURE0 + UNIT)
            gl.glBindTexture(GL_TEXTURE_2D, self._texture)
            gl.glActiveTexture(GL_TEXTURE0)

    def destroy(self):
        if self._texture:
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self._texture)))
        self._texture, self.used = 0, False
