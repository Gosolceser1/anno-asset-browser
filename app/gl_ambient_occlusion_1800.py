"""Anno 1800's ambient occlusion pass (gl_ambient_occlusion): the solid parts
are drawn for their depth and the direction their faces look."""
from __future__ import annotations

import ambient_occlusion_1800
import gl_ambient_occlusion as common
import gl_slice
import shards
import ssao_shader_1800
from gl_uniforms import Locations

# model_footer.fxh psModelNormalsDepth: the face's own normal, not the bent
# one, packed into 0..1. OpenGL's screen y runs up, so the two derivatives
# give the side that looks at the camera in this order.
NORMALS_FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
in vec3 v_world;
in vec3 v_apart;
in float v_color_leaf;
flat in float v_ghost;
@SHARDS@
uniform sampler2D u_tex;
uniform vec4 u_factor;
uniform int u_mode;
uniform float u_alpha_cutoff;
uniform vec2 u_edge_alpha;      // prop_alpha_1800.Tests.edge
uniform vec4 u_to_eye;          // the eye's place, or with w = 0 the way to it
@TERRAIN_CUTOUT@
@HOLE@
layout(location = 0) out vec3 normal;
void main() {
    if (v_ghost > 0.5 || other_chunk() || in_terrain_cutout(v_world - v_apart)
        || beside_hole(v_world) < 0.0 || not_yet(v_world)) discard;
    vec3 face = cross(dFdx(v_world), dFdy(v_world));
    if (u_mode == 1) {
        float alpha = texture(u_tex, v_uv).a * u_factor.a;
        if (alpha < u_alpha_cutoff) discard;
        if (u_edge_alpha.x > 0.0 && v_color_leaf > 0.0
            && alpha * pow(abs(dot(normalize(face), normalize(u_to_eye.xyz - v_world * u_to_eye.w))),
                           u_edge_alpha.y * v_color_leaf) < u_edge_alpha.x) discard;
    }
    normal = clamp(normalize(face) * 0.5 + 0.5, 0.0, 1.0);
}
"""


class AmbientOcclusionPass1800(common.AmbientOcclusionPass):
    GAME = "1800"
    PARALLEL = True
    RULES = ambient_occlusion_1800
    SHADER = ssao_shader_1800
    # The game's formats (0x141eb0410 and 0x141e868ff).
    SCENE_FORMAT = common.GL_R11F_G11F_B10F
    TARGETS = {"depth": common.GL_R16F, "raw": common.GL_R8,
               "first": common.GL_RG16F, "second": common.GL_RG16F}
    SMOOTH = ("first", "second")    # the blur's outer samples lie between two pixels
    STEPS = (
        ("csLinearizeDepth", "depth", {"cDepthBuffer": "scene depth"}),
        ("csAOCompute", "raw", {"cLinearDepthTex": "depth", "cSceneNormalsBuffer": "normals"}),
        ("csAOReInterleave", "second", {"cQuarterSizeAO": "raw", "cLinearDepthTex": "depth"}),
        ("csAOBlurX", "first", {"cAOZTex": "second"}),
        ("csAOBlurY", "second", {"cAOZTex": "first"}),
    )

    def __init__(self, renderer, vertex_shaders, screen_vertex_shader, cutout_glsl, log):
        super().__init__(renderer, screen_vertex_shader, log)
        self.vertex_shaders = vertex_shaders    # {skinned: source}
        self.fragment_shader = NORMALS_FRAGMENT_SHADER.replace(
            "@TERRAIN_CUTOUT@", cutout_glsl).replace(
                "@HOLE@", gl_slice.HOLE_GLSL).replace("@SHARDS@", shards.GLSL)
        self.caster_programs = {}               # skinned -> (program, locations)

    def prepare(self):
        for skinned in self.vertex_shaders:
            self.caster_program(skinned)

    def draw_scene(self, proj, view):
        self.renderer.draw_occluders(self, proj, view)

    def part_of(self, material, info, model):
        return self.rules.casts(info), self.rules.receives(info), self.rules.cutoff(info, None)

    def shader_text(self, entry, defines, parallel):
        return self.SHADER.fragment_source(entry, defines, parallel)

    def depth_numbers(self, near, far):
        return {"cProjDesc": (near, far)}

    def caster_program(self, skinned):
        """Program and uniform locations that draw depth and face normals."""
        if skinned not in self.caster_programs:
            program = self.renderer._build_program(
                self.vertex_shaders[skinned], self.fragment_shader,
                "skinned face normals" if skinned else "face normals")
            self.caster_programs[skinned] = (program, Locations(self.gl, program))
        return self.caster_programs[skinned]

    def destroy(self):
        super().destroy()
        for program, _loc in self.caster_programs.values():
            self.gl.glDeleteProgram(program)
        self.caster_programs = {}
