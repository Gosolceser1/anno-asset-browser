"""Draws light_volumes' lists with the game's own light.fx.

The shader is the shipped source of the running game (hlsl_glsl takes its
functions as they are): vsPointLight / psPointLight, vsSpotLight / psSpotLight
and, for Anno 1800, vsLensFlare / gsLensFlare / psLensFlare. This module gives
them what the engine gives them: the camera, a copy of the scene's depth, the
lamps' rows and the meshes. States as in the effect: light is added, depth is
tested but not written, back faces are left out; a lens flare skips the depth
test. Two functions have nothing to work on here and leave the light alone:
GetUndiscoveredCoverage (the unexplored part of a map) and, only in Anno 1800's
shader, ComputeScattering (the map's fog).

Clip space and the rows of the depth copy are Direct3D's in the shaders and
turned at their edges.
"""
from __future__ import annotations

import ctypes
import re

import hlsl_glsl
import light_volumes
import shader_sources
from gl_targets import GL_FRAMEBUFFER, GL_RGBA8, GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, \
    GL_TEXTURE_MIN_FILTER, RenderTarget

EFFECT = "data/shaders/fx/light.fx"
FUNCTIONS = "data/shaders/include/functions.fxh"
DEFINES = "data/shaders/include/defines.fxh"
INSTANCES = 48              # lamps in one draw call
_ROWS = {"point": 3, "spot": 4, "flare": 3}     # vec4s per lamp
_NAMES = {"point": ("PointLight", ("PointVolumeIntensity",)),
          "spot": ("SpotLight", ("SpotVolumeIntensity",)),
          "flare": ("LensFlare", ())}
_HELPERS = ("ToFloat3", "AbsPow", "LinearStep", "RayIntersectPlane")

GL_ARRAY_BUFFER, GL_STATIC_DRAW = 0x8892, 0x88E4
GL_FLOAT, GL_FALSE = 0x1406, 0
GL_TRIANGLES, GL_TRIANGLE_STRIP = 0x0004, 0x0005
GL_TEXTURE0 = 0x84C0
GL_BLEND, GL_DEPTH_TEST, GL_CULL_FACE = 0x0BE2, 0x0B71, 0x0B44
GL_ZERO, GL_ONE = 0, 1
GL_CW, GL_CCW = 0x0900, 0x0901
GL_LINEAR = 0x2601
GL_TEXTURE_WRAP_S, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE = 0x2802, 0x2803, 0x812F
GL_RED, GL_R8, GL_UNSIGNED_BYTE = 0x1903, 0x8229, 0x1401

_SAMPLING = """
uniform sampler2D u_picture;
uniform sampler2D u_depth;      // 0 near, 1 far, rows upwards
uniform vec2 u_planes;          // the camera's near and far plane
#define SAMPLETEXTURE2D_UPSCALED(name, sampler_, uv) texture(u_picture, uv)
#define RENDERTARGETCOORDS2D(uv, cropped) (uv)
float copied_depth(vec2 uv) { return textureLod(u_depth, vec2(uv.x, 1.0 - uv.y), 0.0).r; }
uniform vec4 cLightConstants[%d];
float GetUndiscoveredCoverage(vec3 at) { return 0.0; }
uniform float cLightSettings;   // 1 for squares, 0 for meshes
""" % (INSTANCES * max(_ROWS.values()))

# Anno 1800's camera: depth 0 near and 1 far, as the copy has it.
_CAMERA = {"1800": """
#define SAMPLEDEPTH(name, sampler_, uv) copied_depth(uv)
uniform vec4 cCamPosition, cCamDirection, cProjDesc;
uniform mat4 cMtxViewProj, cMtxViewProjInv, cMtxViewProjTex;
void ComputeScattering(vec3 at, out vec3 kept, out vec3 added) { kept = vec3(1.0); added = vec3(0.0); }
vec4 on_screen(vec4 p) { return vec4(p.xy, 2.0 * p.z - p.w, p.w); }
""", "117": """
struct Camera { vec4 CamPosition, CamDirection, ProjDesc; mat4 MtxView, MtxProj, MtxProjInv, MtxViewProjTex; };
uniform Camera cCameraBuffer[1];
#define CAMERA_JITTERED 0
#define RTMatrixInverse(m) inverse(m)
// near / distance: 1 near and 0 endlessly far.
float SampleDepthBufferCopy(vec2 uv) {
    return 1.0 - copied_depth(uv) * (1.0 - u_planes.x / u_planes.y);
}
vec4 on_screen(vec4 p) {
    return vec4(p.xy, 2.0 * (p.w - p.z) / (1.0 - u_planes.x / u_planes.y) - p.w, p.w);
}
"""}

_MESH_VERTEX = """
layout(location = 0) in vec3 a_corner;
out VSOut%(name)s v_lamp;
void main() {
    VSIn%(name)s corner;
    corner.Position = a_corner;
    VSOut%(name)s lamp;
    vs%(name)s(corner, gl_InstanceID, lamp);
    v_lamp = lamp;
    gl_Position = on_screen(lamp.PositionPS0);
}
"""
_FLARE_VERTEX = """
out GSOutLensFlare v_lamp;
void main() {
    VSOutLensFlare lamp[1];
    vsLensFlare(gl_InstanceID, lamp[0]);
    GSOutLensFlare corner;
    gsLensFlare(lamp, corner);
    v_lamp = corner;
    gl_Position = on_screen(corner.Position);
}
"""
_FRAGMENT = """
in %(into)s v_lamp;
out vec4 frag;
void main() {
    PSOut%(name)s light;
    ps%(name)s(v_lamp, light);
    frag = light.Color;
}
"""
# The strip the geometry shader sends: here each vertex picks its own corner.
_STRIP = """
GSOutLensFlare g_strip[4];
int g_sent = 0;
#define APPEND_VERTEX(stream, corner) g_strip[g_sent++] = corner
#define END_PRIMITIVE(stream) stream = g_strip[gl_VertexID]
"""


def shader_texts(game, kind, read=None):
    """``(vertex, fragment)`` GLSL of *kind* from *game*'s shipped shader.
    Raises hlsl_glsl.NotFound when a part of it is not there."""
    effect, functions, defines = (
        hlsl_glsl.Source(_source(game, path, read)) for path in (EFFECT, FUNCTIONS, DEFINES))
    name, own = _NAMES[kind]
    shared = ("#version 330 core\n" + defines.define("PI") + hlsl_glsl.HEAD
              + "".join(functions.function(helper) for helper in _HELPERS)
              + _SAMPLING + _CAMERA[game])
    places = {"name": name, "into": "VSOut" + name}
    if kind != "flare":
        shared += "".join(effect.struct(part + name) for part in ("VSIn", "VSOut", "PSOut"))
        stride = "#define CONSTANTS_PER_%s_LIGHT %d\n" % (kind.upper(), _ROWS[kind])
        # Anno 117 names the squares' and the meshes' number apart.
        stride += "#define CONSTANTS_PER_%s_SPRITE %d\n" % (kind.upper(), _ROWS[kind])
        return (shared + stride + effect.function("vs" + name) + _MESH_VERTEX % places,
                shared + "".join(map(effect.function, own)) + effect.function("ps" + name)
                + _FRAGMENT % places)
    places["into"] = "GSOut" + name
    shared += "".join(effect.struct(part + name) for part in ("VSOut", "GSOut", "PSOut"))
    shared += "".join(map(effect.define, ("PIQUARTER", "LENSFLARE_FALLOFF", "LENSFLARE_VOLUME")))
    corner = effect.function("vsLensFlare")
    # A number is a truth value there.
    corner = re.sub(r"&&\s*step\(0,", "* step(0.0,", corner)
    strip = effect.function("gsLensFlare").replace("VSOutLensFlare in_", "VSOutLensFlare in_[1]")
    pixel = effect.function("psLensFlare")
    pixel = re.sub(r"dot\((in_\.Color), ([0-9.]+)\)", r"dot(\1, vec3(\2))", pixel)
    stride = "#define CONSTANTS_PER_POINT_LIGHT_LENSFLARE %d\n" % _ROWS[kind]
    return (shared + stride + corner + _STRIP + strip + _FLARE_VERTEX,
            shared + pixel + _FRAGMENT % places)


def _source(game, path, read):
    text = shader_sources.source_text(game, path, read=read)
    if not text:
        raise hlsl_glsl.NotFound(path)
    return text


class LightVolumePass:
    """The meshes, pictures and programs of one renderer and game."""

    def __init__(self, renderer, game, rules, read, log):
        self.renderer, self.gl = renderer, renderer.gl
        self.game, self.rules, self.read, self.log = game, rules, read, log
        self.depth = RenderTarget(self.gl, GL_RGBA8)
        self.programs = {}          # kind -> (program, uniforms) or None
        self.meshes = {}            # name -> (vertex array, buffer, corners)
        self.pictures = {}          # path -> texture
        self.flares = ()            # draw's (rows, camera) for draw_flares

    def draw(self, lights, seconds, proj, view, hdr):
        """Add the glows and beams of the shining *lights*. How many lamps leave
        light in the air, those whose flares draw_flares adds later included."""
        camera = Camera(proj, view)
        shown = light_volumes.gather(lights, self.game, seconds, camera.eye,
                                     2.0 * hdr.frame.shape[1] * proj[5], self.rules)
        self.flares = ()
        if self.game == "117" and camera.parallel:
            return 0    # this game's shaders only know perspective
        if not shown or not self._copy_depth(hdr):
            return 0
        self.flares = (shown.flares, camera) if shown.flares else ()
        self._begin(hdr)
        # The engine's order: squares, half spheres, cones by picture.
        drawn = self._draw("point", "square", shown.sprites, camera, settings=1.0)
        drawn += self._draw("point", "sphere", shown.spheres, camera)
        for path, rows in shown.cones.items():
            drawn += self._draw("spot", "cone", rows, camera, picture=path)
        self._end(hdr)
        return drawn + len(shown.flares)

    def draw_flares(self, hdr):
        """Add the lens flares of the last draw. Their pass (0x141e496a0) comes
        after the particles', so smoke does not cover them."""
        if self.flares:
            rows, camera = self.flares
            self._begin(hdr)
            self.gl.glDisable(GL_DEPTH_TEST)
            self.gl.glDisable(GL_CULL_FACE)
            self._draw("flare", "square", rows, camera, picture=self.rules.flares.picture)
            self._end(hdr)

    def _begin(self, hdr):
        gl = self.gl
        gl.glEnable(GL_BLEND)
        # The glow's alpha is the scene's water mark (gl_hdr): left as it is.
        gl.glBlendFuncSeparate(GL_ONE, GL_ONE, GL_ZERO, GL_ONE)
        gl.glDepthMask(GL_FALSE)
        gl.glEnable(GL_CULL_FACE)
        gl.glFrontFace(GL_CW)
        hdr.draw_to_glow()

    def _end(self, hdr):
        gl = self.gl
        gl.glDisable(GL_CULL_FACE)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glFrontFace(GL_CCW)
        hdr.draw_to_scene()
        gl.glActiveTexture(GL_TEXTURE0)
        self.renderer._particle_pass().restore_scene_state()

    def destroy(self):
        gl = self.gl
        self.depth.release()
        for made in filter(None, self.programs.values()):
            gl.glDeleteProgram(made[0])
        for array, buffer, _count in self.meshes.values():
            gl.glDeleteVertexArrays(1, ctypes.byref(array))
            gl.glDeleteBuffers(1, ctypes.byref(buffer))
        for texture in filter(None, self.pictures.values()):
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(texture)))
        self.programs, self.meshes, self.pictures = {}, {}, {}

    # -- internals ------------------------------------------------------
    def _draw(self, kind, mesh, rows, camera, settings=0.0, picture=""):
        made = self._program(kind) if rows else None
        if made is None:
            return 0
        gl, (program, loc) = self.gl, made
        gl.glUseProgram(program)
        camera.set(gl, loc, self.game)
        gl.glUniform1f(loc("cLightSettings"), settings)
        for unit, name, texture in ((0, "u_picture", self._picture(picture)),
                                    (1, "u_depth", self.depth.depth)):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(loc(name), unit)
        array, _buffer, corners = self._mesh(mesh)
        gl.glBindVertexArray(array)
        for first in range(0, len(rows), INSTANCES):
            batch = rows[first:first + INSTANCES]
            values = [value for row in batch for value in row]
            gl.glUniform4fv(loc("cLightConstants"), len(values) // 4,
                            (ctypes.c_float * len(values))(*values))
            if kind == "flare":
                gl.glDrawArraysInstanced(GL_TRIANGLE_STRIP, 0, 4, len(batch))
            else:
                gl.glDrawArraysInstanced(GL_TRIANGLES, 0, corners, len(batch))
        return len(rows)

    def _program(self, kind):
        """``(program, uniform finder)`` of *kind*, or None (reported once)."""
        if kind not in self.programs:
            self.programs[kind] = None
            try:
                vertex, fragment = shader_texts(self.game, kind, self.read)
                program = self.renderer._build_program(vertex, fragment,
                                                       f"light volumes {self.game} {kind}")
            except Exception as exc:  # noqa: BLE001 - the scene still draws without them
                self.log("light volumes NOT FOUND; they are not drawn", level="WARN",
                         game=self.game, kind=kind, error=str(exc)[:400])
                return None
            places = {}

            def find(name):
                if name not in places:
                    places[name] = self.gl.glGetUniformLocation(program, name.encode("ascii"))
                return places[name]
            self.programs[kind] = program, find
        return self.programs[kind]

    def _mesh(self, name):
        if name not in self.meshes:
            corners = {"sphere": self.rules.sphere, "cone": self.rules.cone,
                       "square": tuple((x, y, 0.0) for x, y in (
                           (-1, 1), (1, 1), (-1, -1), (-1, -1), (1, 1), (1, -1)))}[name]
            gl, array, buffer = self.gl, ctypes.c_uint(), ctypes.c_uint()
            values = [value for corner in corners for value in corner]
            data = (ctypes.c_float * len(values))(*values)
            gl.glGenVertexArrays(1, ctypes.byref(array))
            gl.glGenBuffers(1, ctypes.byref(buffer))
            gl.glBindVertexArray(array)
            gl.glBindBuffer(GL_ARRAY_BUFFER, buffer)
            gl.glBufferData(GL_ARRAY_BUFFER, ctypes.sizeof(data), data, GL_STATIC_DRAW)
            gl.glEnableVertexAttribArray(0)
            gl.glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, 12, ctypes.c_void_p(0))
            self.meshes[name] = array, buffer, len(corners)
        return self.meshes[name]

    def _picture(self, path):
        """The texture of *path*. A beam whose CFG names none, or one that is
        not there, reads black: the engine binds no texture then."""
        if path not in self.pictures:
            texture = self._load(path) if path else 0
            if path and not texture:
                self.log("light picture NOT FOUND; read as black", level="WARN", path=path)
            self.pictures[path] = texture or self._black()
        return self.pictures[path]

    def _load(self, path):
        import dds_mips
        data = self.read(path.rsplit(".", 1)[0].replace("\\", "/").lower() + "_0.dds")
        parsed = dds_mips.parse_compressed_dds(data or b"")
        if parsed is None or not self.renderer._supports_compressed_dds(parsed):
            return 0
        texture = self.renderer._upload_compressed_dds(parsed)
        for name in (GL_TEXTURE_WRAP_S, GL_TEXTURE_WRAP_T):
            self.gl.glTexParameteri(GL_TEXTURE_2D, name, GL_CLAMP_TO_EDGE)
        return texture

    def _black(self):
        gl, texture = self.gl, ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(texture))
        gl.glBindTexture(GL_TEXTURE_2D, texture)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_R8, 1, 1, 0, GL_RED, GL_UNSIGNED_BYTE, bytes(1))
        for name in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
            gl.glTexParameteri(GL_TEXTURE_2D, name, GL_LINEAR)
        return texture.value

    def _copy_depth(self, hdr):
        """Keep the scene's depth in a texture; the frame stays bound."""
        gl = self.gl
        width, height, _samples = hdr.frame.shape
        fresh = self.depth.shape != (width, height, 0)
        gl.glActiveTexture(GL_TEXTURE0)
        refused = self.depth.ensure(width, height)
        if not refused:
            if fresh:
                gl.glBindTexture(GL_TEXTURE_2D, self.depth.depth)
                for name in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
                    gl.glTexParameteri(GL_TEXTURE_2D, name, GL_LINEAR)
            hdr.frame.resolve_depth(self.depth.fbo)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo)
        return not refused


class Camera:
    """The viewer's camera as the games' shaders see it: in the game's own
    space (the scene is mirrored along X) and with Direct3D's clip space."""

    def __init__(self, proj, view):
        from gl_viewer import _mat_inv, _mat_mul
        self.eye = tuple(-sum(view[axis * 4 + row] * view[12 + row] for row in range(3))
                         for axis in range(3))
        self.parallel = proj[15] != 0.0
        self.near = proj[14] / (proj[10] - 1.0)
        self.far = proj[14] / (proj[10] + 1.0)
        self.planes = (self.near, self.far)
        self.forward = (view[2], -view[6], -view[10])       # -Z of the view, X mirrored
        self.position = (-self.eye[0], self.eye[1], self.eye[2])
        self.view = [-value for value in view[:4]] + list(view[4:])
        depth = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0.5, 0, 0, 0, 0.5, 1]
        picture = [0.5, 0, 0, 0, 0, -0.5, 0, 0, 0, 0, 1, 0, 0.5, 0.5, 0, 1]
        self.aspect = proj[5] / proj[0]
        # Anno 1800: one matrix, 0 near and 1 far.
        self.both = _mat_mul(depth, _mat_mul(proj, self.view))
        self.both_back = _mat_inv(self.both)
        self.both_picture = _mat_mul(picture, self.both)
        # Anno 117: 1 near and 0 endlessly far.
        self.endless = [*proj[:8], 0, 0, 0, -1, 0, 0, self.near, 0]
        self.endless_back = _mat_inv(self.endless)

    def set(self, gl, loc, game):
        gl.glUniform2f(loc("u_planes"), *self.planes)
        front = "cCameraBuffer[0]." if game == "117" else "c"
        for name, value in (("CamPosition", (*self.position, 1.0)),
                            ("CamDirection", (*self.forward, 0.0)),
                            ("ProjDesc", (*self.planes, 0.0, self.aspect))):
            gl.glUniform4f(loc(front + name), *value)
        matrices = ((("MtxView", self.view), ("MtxProj", self.endless),
                     ("MtxProjInv", self.endless_back), ("MtxViewProjTex", self.both_picture))
                    if game == "117" else
                    (("MtxViewProj", self.both), ("MtxViewProjInv", self.both_back),
                     ("MtxViewProjTex", self.both_picture)))
        for name, matrix in matrices:
            gl.glUniformMatrix4fv(loc(front + name), 1, GL_FALSE, (ctypes.c_float * 16)(*matrix))
