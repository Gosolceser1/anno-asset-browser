"""Anno 117 decal shader (ShaderID 1, A8 component set).

The 117 fork ships its own decal shader next to ``a8_default_shader``; the
1800 tree has ``decal_shader`` instead.  The merged add-on keeps both: 1800
materials use :class:`shaders.decal_shader.DecalShader`, 117 materials use
this one (decoded from the game's ``A8_DecalShader``).
"""
from .shader_base import AnnoBasicShader
from .shader_node_templates import ShaderTemplate
from .shader_components import (
    A8_DiffuseComponent,
    A8_DyeMaskComponent,
    A8_GlossFactorComponent,
    A8_GlowComponent,
    A8_HeightComponent,
    A8_MaterialBlendingComponent,
    A8_MetallicComponent,
    A8_NightGlowComponent,
    A8_NormalComponent,
    A8_OpacityComponent,
    A8_SheenComponent,
    A8_TerrainAdaptionComponent,
    A8_TerrainTintingComponent,
    A8_UvMappingComponent,
    OCCLUSION_KEY,
)


class A8_DecalShader(AnnoBasicShader):
    def __init__(self):
        super().__init__()
        self.shader_id = "A8_DecalShader"
        self.render_method = "BLENDED"
        self.material_properties["ShaderID"] = "1"
        self.material_properties["NumBonesPerVertex"] = "0"
        self.material_properties["VertexFormat"] = "P3f_N3f_G3f_T2f_T1f_T1f_T1f"
        self.compose(A8_MetallicComponent())
        self.compose(A8_DiffuseComponent())
        self.compose(A8_NormalComponent())
        self.compose(A8_DyeMaskComponent())
        self.compose(A8_GlossFactorComponent())
        self.compose(A8_OpacityComponent())
        self.compose(A8_HeightComponent())
        self.compose(A8_TerrainAdaptionComponent())
        self.compose(A8_TerrainTintingComponent())
        self.compose(A8_GlowComponent())
        self.compose(A8_NightGlowComponent())
        self.compose(A8_UvMappingComponent())
        self.compose(A8_SheenComponent())
        self.compose(A8_MaterialBlendingComponent())

    def create_anno_shader(self):
        anno_shader = self.setup_empty_shader()
        shader_template = ShaderTemplate(anno_shader)
        diff = shader_template.add_diffuse("cDiffuse", "cDiffuseMultiplier")
        shader_template.add_dye(diff)
        normal = shader_template.add_normal("cNormal", add_height=True, height_strength=0.0)
        shader_template.add_sheen(normal, "Enable Sheen", "Sheen Intensity", "Sheen Falloff", "Sheen Color")
        shader_template.add_gloss("Glossiness")
        metallic = shader_template.add_metallic("cMetallic")
        shader_template.add_occlusion(OCCLUSION_KEY, metallic)
        shader_template.add_emission(diff, "cEmissiveColor", "cNightGlow")
