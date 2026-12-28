"""Draws figures.Figure models into the HDR picture: the archers and their arrows."""
from __future__ import annotations

import ctypes

import gl_figure_ground
import gl_figure_shadows
import gl_figure_surface
import gl_programs
import scene_light
from figures import FLOATS

GL_ARRAY_BUFFER, GL_STATIC_DRAW, GL_FLOAT, GL_TRIANGLES = 0x8892, 0x88E4, 0x1406, 4
GL_TEXTURE0, GL_TEXTURE_2D, GL_CULL_FACE = 0x84C0, 0x0DE1, 0x0B44
ATTRIBUTES = (3, 2, 3, 4, 4)
GL_BLEND, GL_ONE, GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA = 0x0BE2, 1, 0x0302, 0x0303
MOST_JOINTS = 128       # with MOST_STANDS: OpenGL 3.3 has room for 256 matrices at least
MOST_STANDS = 64        # drawn at once, all in one pose
FIGURE = ("u_stands", "u_joints", "u_tex", "u_factor", "u_cutoff")
UNIFORMS = ("u_proj", "u_view", "u_shown", "u_solid", *FIGURE, *scene_light.UNIFORMS,
            *gl_figure_surface.UNIFORMS)

_VERTEX_SHADER = f"""
#version 330 core
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec2 a_uv;
layout(location = 2) in vec3 a_normal;
layout(location = 3) in vec4 a_joints;
layout(location = 4) in vec4 a_weights;
uniform mat4 u_proj, u_view, u_stands[{MOST_STANDS}];
uniform vec3 u_lies, u_field;       // gl_figure_shadows.lies and the ground; field
uniform mat4 u_joints[{MOST_JOINTS}];
out vec2 v_uv;
out vec3 v_normal, v_world;
void main() {{
    mat4 pose = u_joints[int(a_joints.x)] * a_weights.x
              + u_joints[int(a_joints.y)] * a_weights.y
              + u_joints[int(a_joints.z)] * a_weights.z
              + u_joints[int(a_joints.w)] * a_weights.w;
    mat4 whole = u_stands[gl_InstanceID] * pose;
    v_uv = a_uv;
    v_normal = mat3(whole) * a_normal;
    v_world = (whole * vec4(a_at, 1.0)).xyz;
    @PLACE@
}}
"""
VERTEX_SHADER = _VERTEX_SHADER.replace(
    "@PLACE@", "gl_Position = u_proj * u_view * vec4(v_world, 1.0);")
FLAT_VERTEX_SHADER = _VERTEX_SHADER.replace("@PLACE@", """
    vec2 flat_at = v_world.xz + u_lies.xy * max(v_world.y - u_lies.z, 0.0);
    gl_Position = vec4((flat_at - u_field.xy) / u_field.z, 0.0, 1.0);""")

FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
in vec3 v_normal, v_world;
uniform sampler2D u_tex;
uniform vec4 u_factor;
uniform float u_cutoff, u_shown, u_solid;
out vec4 frag;
""" + scene_light.GLSL + gl_figure_surface.GLSL + """
void main() {
    vec4 seen = texture(u_tex, v_uv);
    seen = vec4(pow(seen.rgb, vec3(2.2)) * u_factor.rgb, seen.a * u_factor.a);
    if (seen.a < u_cutoff) discard;
    // They come and go dot by dot: half drawn figures would show their insides.
    float grain = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    if (grain >= u_shown) discard;
    frag = vec4(surface_light(seen.rgb, v_world, v_normal, v_uv), max(seen.a, u_solid));
}
"""


class FiguresPass:
    """The figures of one renderer; what it drew once stays on the card."""

    def __init__(self, renderer):
        self.renderer, self.gl = renderer, renderer.gl
        self.program = None         # 0: it could not be built
        self.loc = {}
        self.ready_ones = {}        # id(figure) -> (figure, vao, {role: {material: texture}})
        self._begun, self._shared = None, {}
        self._shadows = gl_figure_shadows.FigureShadows(
            renderer, FLAT_VERTEX_SHADER, (*FIGURE, "u_lies", "u_field"))
        self._ground = gl_figure_ground.FigureGround(renderer, gl_figure_shadows.VERTEX_SHADER)

    def ready(self):
        """Build the program, once; False when it cannot be."""
        if self.program is None:
            from gl_viewer import GLUnavailable
            try:
                self.program = self.renderer._build_program(
                    VERTEX_SHADER, FRAGMENT_SHADER, label="archers", begun=self._begun)
            except GLUnavailable:       # _build_program has told the log
                self.program = 0
                return False
            self.loc = {name: self.gl.glGetUniformLocation(self.program, name.encode("ascii"))
                        for name in UNIFORMS}
        return bool(self.program)

    def programs(self):
        """What builds one after the other the programs that ``draw``, ``draw_shadow_of`` and
        ``draw_earth`` need."""
        return self._made, self._shadows.ready, self._ground.ready

    def _made(self):
        """The largest one, which the driver makes beside the drawing if it can: None while it
        is still at it."""
        if self.program is None and gl_programs.can(self.gl):
            if self._begun is None:
                self._begun = gl_programs.begin(self.gl, VERTEX_SHADER, FRAGMENT_SHADER)
                return None
            if not gl_programs.is_made(self.gl, self._begun):
                return None
        return self.ready()

    def prepare(self, figures):
        """Bring one more thing of *figures* to the card, before they are first drawn."""
        if self.program is None:
            self.ready()
        else:
            any(self._waits(figure) for figure in figures)
        self._put_back()

    def _waits(self, figure):
        """Bring one thing of *figure* to the card; False when it is all there. All at
        once would hold the picture up."""
        if id(figure) not in self.ready_ones:
            self._upload(figure)
            return True
        textures = self.ready_ones[id(figure)][2]
        for role, images in ((None, figure.images), *figure.maps.items()):
            there = textures.setdefault(role, {})
            for material, image in images.items():
                if image is not None and material not in there:
                    there[material] = self.renderer._upload_shared(self._shared, image)
                    return True
        return False

    def _upload(self, figure):
        gl, vao, buffer = self.gl, ctypes.c_uint(), ctypes.c_uint()
        gl.glGenVertexArrays(1, ctypes.byref(vao))
        gl.glGenBuffers(1, ctypes.byref(buffer))
        gl.glBindVertexArray(vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, buffer)
        size = len(figure.corners) * 4
        gl.glBufferData(GL_ARRAY_BUFFER, size,
                        (ctypes.c_char * size).from_buffer(figure.corners), GL_STATIC_DRAW)
        before = 0
        for place, floats in enumerate(ATTRIBUTES):
            gl.glEnableVertexAttribArray(place)
            gl.glVertexAttribPointer(place, floats, GL_FLOAT, 0, FLOATS * 4,
                                     ctypes.c_void_p(before * 4))
            before += floats
        self.ready_ones[id(figure)] = figure, vao, {}

    def draw_earth(self, proj, view, light, earth, tall, shown, places, tile):
        """Lay the picture *earth* under what stands at *places* (gl_figure_ground)."""
        self._ground.draw(proj, view, light, self.renderer._upload_shared(self._shared, earth),
                          tall, shown, places, tile)
        self._put_back()

    def draw_shadow_of(self, proj, view, drawn, hdr, light, tall, shown, place):
        """Darken the ground beside all of *drawn* together: one thing, *tall*, at *place*."""
        if any(self._waits(item[0]) for item in drawn):
            return self._put_back()

        def paint(loc):
            for figure, stands, _shown in drawn:
                self._paint(loc, figure, stands)
        self._shadows.draw(proj, view, hdr, light, tall, shown, [place], paint)
        return self._put_back()

    def draw(self, proj, view, drawn, hdr, light, troop=None, see_through=False):
        """Draw *drawn*: ``(Figure, [(matrix, pose)], how much of it shows)`` each, once
        all of them are on the card, in the scene_light.SceneLight *light*; under those
        of the volley.Troop *troop* the earth they stand on. *see_through*: they are painted on
        the ground, and what lies under them shows where their picture is not solid."""
        if self.ready() and not any(self._waits(item[0]) for item in drawn):
            self._draw(proj, view, drawn, hdr, light, see_through)
            if troop is not None and troop.earth is not None and drawn:
                hdr.draw_to_scene()
                _archer, stands, shown = drawn[0]
                self._ground.draw(
                    proj, view, light, self.renderer._upload_shared(self._shared, troop.earth),
                    troop.tall, shown, [tuple(matrix[12:15]) for matrix, _pose in stands])
                hdr.resume_scene()
        self._put_back()

    def draw_shadows(self, proj, view, drawn, hdr, light, tall):
        """Darken the ground beside those of *drawn* that stand on it, *tall* high."""
        for figure, stands, shown in drawn:
            if (figure.joints > 1 and stands and shown > 0.0
                    and not self._waits(figure)):
                self._shadows.draw(
                    proj, view, hdr, light, tall, shown, [tuple(at[12:15]) for at, _p in stands],
                    lambda loc, own=figure, at=stands: self._paint(loc, own, at))
        self._put_back()

    def _put_back(self):
        gl, renderer = self.gl, self.renderer
        gl.glUseProgram(renderer.program)
        gl.glBindVertexArray(renderer.vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, renderer.vbo)

    def _draw(self, proj, view, drawn, hdr, light, see_through):
        gl, loc = self.gl, self.loc
        gl.glUseProgram(self.program)
        gl.glUniformMatrix4fv(loc["u_proj"], 1, 0, (ctypes.c_float * 16)(*proj))
        gl.glUniformMatrix4fv(loc["u_view"], 1, 0, (ctypes.c_float * 16)(*view))
        light.bind(gl, loc)
        gl_figure_surface.bind_scene(gl, loc, light.shine, gl_figure_surface.eye_of(view))
        hdr.draw_to_scene()
        gl.glDisable(GL_CULL_FACE)
        gl.glUniform1f(loc["u_solid"], 0.0 if see_through else 1.0)
        if see_through:
            gl.glEnable(GL_BLEND)
            gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA,
                                   GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
            gl.glDepthMask(0)
        for figure, stands, shown in drawn:
            gl.glUniform1f(loc["u_shown"], shown)
            self._paint(loc, figure, stands)
        if see_through:
            gl.glDepthMask(1)
            gl.glDisable(GL_BLEND)
        hdr.resume_scene()

    def _paint(self, loc, figure, stands):
        """Draw *figure* at all of *stands* with the program in use."""
        if not stands or figure.joints > MOST_JOINTS:
            return
        gl, (_figure, vao, textures) = self.gl, self.ready_ones[id(figure)]
        gl.glBindVertexArray(vao)
        gl.glUniform1i(loc["u_tex"], 0)
        gl.glActiveTexture(GL_TEXTURE0)
        for material, first, count in figure.runs:
            gl.glUniform4f(loc["u_factor"], *figure.factors.get(material, (1.0, 1.0, 1.0, 1.0)))
            gl.glUniform1f(loc["u_cutoff"], 0.5 if material in figure.masked else -1.0)
            gl.glBindTexture(GL_TEXTURE_2D, textures.get(None, {}).get(
                material, self.renderer._white))
            if "u_has" in loc:          # not for a shadow
                gl_figure_surface.bind_material(
                    gl, loc, figure.surfaces.get(material) or {},
                    {role: there[material] for role, there in textures.items()
                     if role is not None and material in there}, self.renderer._white)
            if hasattr(stands, "buffer"):
                self._paint_at_once(loc, figure, stands, first, count)
                continue
            for matrix, pose in stands:
                gl.glUniformMatrix4fv(loc["u_stands"], 1, 0, (ctypes.c_float * 16)(*matrix))
                gl.glUniformMatrix4fv(loc["u_joints"], figure.joints, 0,
                                      (ctypes.c_float * len(pose)).from_buffer(pose))
                gl.glDrawArrays(GL_TRIANGLES, first, count)

    def _paint_at_once(self, loc, figure, stands, first, count):
        """Draw *count* corners of *figure* at all of the rust_debris.Stands *stands*."""
        gl = self.gl
        _matrix, pose = next(iter(stands))      # the same for all of them
        gl.glUniformMatrix4fv(loc["u_joints"], figure.joints, 0,
                              (ctypes.c_float * len(pose)).from_buffer(pose))
        begins = stands.buffer.buffer_info()[0]
        for done in range(0, stands.count, MOST_STANDS):
            now = min(MOST_STANDS, stands.count - done)
            gl.glUniformMatrix4fv(loc["u_stands"], now, 0, ctypes.cast(
                begins + 64 * done, ctypes.POINTER(ctypes.c_float)))
            gl.glDrawArraysInstanced(GL_TRIANGLES, first, count, now)
