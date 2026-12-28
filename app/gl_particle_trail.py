"""The places of emitters that leave their particles behind (particle_trail) on
the graphics card: a small texture for each trail, and the GLSL that stands a
particle where its emitter was when it was born."""
from __future__ import annotations

import ctypes
from array import array


GL_TEXTURE0 = 0x84C0
GL_TEXTURE_2D = 0x0DE1
GL_RGBA = 0x1908
GL_FLOAT = 0x1406
GL_RGBA32F = 0x8814
GL_NEAREST = 0x2600
GL_TEXTURE_MIN_FILTER = 0x2801
GL_TEXTURE_MAG_FILTER = 0x2800

UNIT = 47       # no scene material and no particle map uses it
UNIFORMS = ("u_places", "u_born", "u_side", "u_shift")
# After u_model and u_size. The emitter of the particle being drawn is
# g_model and g_size.
GLSL = """
uniform sampler2D u_places;  // Trail: row 0 places and turns, row 1 alive
uniform int u_born;          // 1: the particle stays where its emitter was
uniform float u_side;        // particle_trail.mirrored
uniform vec3 u_shift;        // Trail.shift
mat4 g_model;
float g_size;
vec3 place_at(int slot) { return texelFetch(u_places, ivec2(slot, 0), 0).xyz + u_shift; }
// particle_trail.Trail.matrix_at
void find_emitter(int start, int count, float lerp) {
    g_model = u_model;
    g_size = u_size;
    if (u_born == 0) return;
    float turned = texelFetch(u_places, ivec2(start, 0), 0).w;
    g_size = u_size * texelFetch(u_places, ivec2(start, 1), 0).x;
    float c = cos(turned) * g_size, s = sin(turned) * g_size;
    g_model = mat4(vec4(u_side * c, 0.0, s, 0.0), vec4(0.0, g_size, 0.0, 0.0),
                   vec4(-u_side * s, 0.0, c, 0.0),
                   vec4(mix(place_at(start), place_at((start - 1 + count) % count), lerp), 1.0));
}
"""


def upload(gl, unit, values, width, height, texture=None):
    """*values* as an RGBA32F texture, bound to *unit*; its name."""
    name = ctypes.c_uint(texture or 0)
    if texture is None:
        gl.glGenTextures(1, ctypes.byref(name))
    gl.glActiveTexture(GL_TEXTURE0 + unit)
    gl.glBindTexture(GL_TEXTURE_2D, name.value)
    for setting in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
        gl.glTexParameteri(GL_TEXTURE_2D, setting, GL_NEAREST)
    data = array("f", values)
    gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA32F, width, height, 0, GL_RGBA, GL_FLOAT,
                    ctypes.c_void_p(data.buffer_info()[0]))
    return name.value


class PlaceTextures:
    """The trails' textures; each is filled again when its trail went on."""

    def __init__(self, gl):
        self.gl = gl
        self.kept = {}          # id(Trail) -> [texture, the changes it holds]

    def forget(self):
        for texture, _changes in self.kept.values():
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(texture)))
        self.kept = {}

    def bind(self, batch):
        """Bind the places of *batch*'s emitter, if it leaves its particles behind."""
        gl, trail = self.gl, batch.trail
        if trail is None:
            return
        kept = self.kept.get(id(trail))
        if kept is None or kept[1] != trail.changes:
            values = [value for place in trail.places for value in place]
            values.extend(value for alive in trail.alive for value in (alive, 0.0, 0.0, 0.0))
            texture = upload(gl, UNIT, values, trail.frames, 2, kept[0] if kept else None)
            self.kept[id(trail)] = kept = [texture, trail.changes]
        gl.glActiveTexture(GL_TEXTURE0 + UNIT)
        gl.glBindTexture(GL_TEXTURE_2D, kept[0])
        gl.glActiveTexture(GL_TEXTURE0)
