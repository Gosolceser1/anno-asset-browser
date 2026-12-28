"""Anno 117's ambient occlusion pass (gl_ambient_occlusion).

This game lights its scene after all surfaces are drawn, so ambient_ssao.fx reads
the normals the light uses: with normal maps, and with the decals blended in.
Here the scene shader itself draws them (gl_viewer.draw_surface_normals), in a
version that writes them instead of the light (normals_source).
"""
from __future__ import annotations

import ambient_occlusion_117
import gl_ambient_occlusion as common
import ssao_shader_117

GL_RGB10_A2 = 0x8059    # gbuffer.fxh Dst0: "R10G10B10A2"

# (end of the scene shader, what it writes in the normals' version): gbuffer.fxh
# PackGBufferInternal, alpha for the decals' blending.
_SCENE_END = """    if (u_linear_out == 1) {
        frag = vec4(linear_lit, alpha);"""
_NORMALS_END = """    frag = vec4(wn * 0.5 + 0.5, u_mode == 2 ? alpha : 1.0);
    return;
"""


def normals_source(text):
    """The scene's fragment shader *text*, writing its surface normal."""
    if text.count(_SCENE_END) != 1:
        raise ValueError("the scene shader's end is not where it was")
    return text.replace(_SCENE_END, _NORMALS_END + _SCENE_END)


class AmbientOcclusionPass117(common.AmbientOcclusionPass):
    GAME = "117"
    RULES = ambient_occlusion_117
    SHADER = ssao_shader_117
    SCENE_FORMAT = GL_RGB10_A2
    # Upwards: under a ground decal that fades out lies the game's terrain, which
    # is not drawn here (draw_surface_normals gives it the decal's depth).
    EMPTY = (0.5, 1.0, 0.5, 0.0)
    # constants_ssao.fxh RWTEX_FORMAT
    TARGETS = {"depth": common.GL_RGBA16F, "raw": common.GL_R8,
               "first": common.GL_R8, "second": common.GL_R8}
    SMOOTH = ("first", "second")    # the blur's outer samples lie between two pixels
    STEPS = (
        ("csLinearizeDepth", "depth", {"cDepthBuffer": "scene depth",
                                       "cSceneNormalsBuffer": "normals"}),
        ("csAOCompute", "raw", {"cViewDepthNormalTex": "depth"}),
        ("csAOReInterleave", "second", {"cDeInterleavedAOTex": "raw"}),
        ("csAOBlurX", "first", {"cAOTex": "second", "cViewDepthNormalTex": "depth"}),
        ("csAOBlurY", "second", {"cAOTex": "first", "cViewDepthNormalTex": "depth"}),
    )

    def prepare(self):
        self.renderer.prepare_surface_normals()

    def draw_scene(self, proj, view):
        self.renderer.draw_surface_normals(self, view)

    def part_of(self, material, info, model):
        alpha = (getattr(model, "material_alpha", None) or {}).get(material)
        return self.rules.way(info, alpha), self.rules.receives(info, alpha), None

    def depth_numbers(self, near, far):
        # The far distance only tells the shader where the sky begins.
        return {"camera_ProjDesc": (self.rules.settings["camera_near"], self.rules.camera_far),
                "u_depth_range": (near, far)}
