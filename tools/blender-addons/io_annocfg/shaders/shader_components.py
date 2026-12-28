import xml.etree.ElementTree as ET
import mathutils
from ..utils import to_data_path, data_path_to_absolute_path, remember_data_path, image_data_path
import os
from pathlib import Path
from ..prefs import IO_AnnocfgPreferences
from ..texture_conversion import (
    cached_png_path, convert_ahead, convert_dds_to_png, pack_cached_image)
from . import game_rules
import bpy
import logging 

import random

log = logging.getLogger("ShaderComponents")

def texture_quality_suffix():
    return "_"+IO_AnnocfgPreferences.get_texture_quality()

# Input fed by the metal map's alpha, the game's ambient occlusion map.
OCCLUSION_KEY = "Ambient Occlusion"
# Input holding the alpha below which the game drops a pixel; 0 = no cut.
ALPHA_TEST_KEY = "Alpha Test"

class AbstractLink: 
    def __init__(self, default_value = None, is_invalid = False):
        self.socket_type = ""
        self.link_key = ""
        self.is_invalid = is_invalid 
        self.default_value = default_value

    def has_socket(self):
        return self.socket_type != "NoSocket"

    def has_default_value(self):
        return self.default_value is not None

    # todo pass in only the shader node to the material.
    def to_xml(self, parent, blender_material):
        return None

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        return 

    def get_input(self, blender_material):
        group = [n for n in blender_material.node_tree.nodes if n.bl_idname == "ShaderNodeGroup"]
        if not group:
            log.warning("Missing shader group while resolving input %s", self.link_key)
            return None
        socket = group[0].inputs.get(self.link_key)
        if socket is None:
            log.warning("Missing shader input %s", self.link_key)
        return socket

class StaticFakeLink(AbstractLink):
    def __init__(self, link_key, flag_key, static_value : str, is_invalid = False):
        super().__init__(static_value, is_invalid)
        self.socket_type = "NoSocket"
        self.link_key = link_key
        self.flag_key = flag_key

    def to_xml(self, parent : ET.Element, blender_material):
        flag = ET.SubElement(parent, self.flag_key)
        flag.text = self.default_value

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        return 

class FlaglessTextureLink(AbstractLink):
    def __init__(self, link_key, texture_key, is_invalid = False, default_value = None, alpha_link = None):
        super().__init__(default_value, is_invalid)
        self.socket_type = "NodeSocketColor"
        self.texture_key = texture_key
        self.link_key = link_key
        self.alpha_link = alpha_link
    
    def has_alpha_link(self):
        return self.alpha_link is not None

    # to_xml results: no texture linked / texture written / linked but unreadable
    NOT_LINKED = "not_linked"
    WRITTEN = "written"
    UNRESOLVED = "unresolved"

    def to_xml(self, parent : ET.Element, blender_material):
        # get links
        links = blender_material.node_tree.links 
        # there should only ever be one link where the key is equal to the socketname.
        link = [l for l in links if self.link_key == l.to_socket.name]

        if len(link) == 0:
            # Optional maps (metallic, dye, height, night glow, ...) are absent
            # from most materials; that is not a problem worth a warning per
            # material on every export.
            log.debug("No texture linked at %s (%s); not exported",
                      self.texture_key, self.link_key)
            return self.NOT_LINKED
        
        texture_node = link[0].from_node
        image = getattr(texture_node, "image", None)
        if texture_node.bl_idname != "ShaderNodeTexImage" or image is None:
            # A Mix/other node or an image node without an image: no path to
            # export. Write nothing so an imported value is kept as it was.
            log.warning("Texture input %s of %s is fed by %s without an image; %s not exported",
                        self.link_key, blender_material.name, texture_node.bl_idname, self.texture_key)
            return self.UNRESOLVED
        try:
            texture_path = image_data_path(image)
        except (ValueError, OSError) as exc:
            log.warning("Texture %s of %s has no game path (%s); not exported",
                        self.texture_key, blender_material.name, exc)
            return self.UNRESOLVED
        #Rename "data/.../some_diff_0.png" to "data/.../some_diff.psd"
        extension = ".psd"
        texture_path = Path(texture_path.as_posix().replace(texture_quality_suffix()+".", ".")).with_suffix(extension)

        tex = ET.SubElement(parent, self.texture_key)
        tex.text = texture_path.as_posix()
        return self.WRITTEN

    def to_blender(self, shader, material_node : ET.Element, blender_material):      
        texture_xmlnode = material_node.find(self.texture_key)
        if texture_xmlnode is None or not texture_xmlnode.text:
            return

        texture_node = blender_material.node_tree.nodes.new('ShaderNodeTexImage')

        texture_path = Path(texture_xmlnode.text)
        texture = self.get_texture(texture_path)

        if texture is not None: 
            texture_node.image = texture
            if ("Norm" in self.texture_key or "Metal" in self.texture_key
                    or "Height" in self.texture_key or "DyeMask" in self.texture_key):
                    texture_node.image.colorspace_settings.name = 'Non-Color'

        texture_node.name = self.texture_key
        texture_node.label = self.texture_key

        # create link: 
        color_input = shader.inputs.get(self.link_key)
        if color_input is None:
            log.warning("Missing shader input %s for texture %s", self.link_key, self.texture_key)
            return
        blender_material.node_tree.links.new(color_input, texture_node.outputs["Color"])

        if self.has_alpha_link():
            alpha_input = shader.inputs.get(self.alpha_link)
            if alpha_input is not None:
                blender_material.node_tree.links.new(alpha_input, texture_node.outputs["Alpha"])

    def get_texture(self, texture_path: Path):
        """Tries to find the texture texture_path with ending "_0.png" (quality setting can be changed) in the list of loaded textures.
        Otherwise loads it. If it is not existing but the corresponding .dds exists, converts it first.

        Args:
            texture_path (str): f.e. "data/.../texture_diffuse.psd"

        Returns:
            [type]: The texture or None.
        """
        if texture_path == Path(""):
            return None
        texture_path, fullpath, image_path = self.texture_files(texture_path)
        converted_to_cache = False
        if not image_path.is_file():
            image = self.packed_image(fullpath)
            if image is not None:
                remember_data_path(image, texture_path)
                return image
            image_path = self.convert_to_png(fullpath)
            if image_path is None:
                log.warning("Failed to convert texture %s", fullpath)
                return None
            converted_to_cache = True
        image = bpy.data.images.get(str(image_path.name), None)
        if image is not None:
            image_path_full = os.path.normpath(bpy.path.abspath(image.filepath, library=image.library))
            if os.path.normcase(str(image_path_full)) == os.path.normcase(str(image_path)):
                if converted_to_cache:
                    pack_cached_image(image, image_path)
                remember_data_path(image, texture_path)
                return image
        image = bpy.data.images.load(str(image_path))
        if converted_to_cache:
            pack_cached_image(image, image_path)
        remember_data_path(image, texture_path)
        return image

    @staticmethod
    def texture_files(texture_path):
        """The game path of the texture to show, its file, and a ready PNG's place."""
        texture_path = Path(texture_path)
        texture_path = Path(texture_path.parent, texture_path.stem + texture_quality_suffix()+".dds")
        return (texture_path, data_path_to_absolute_path(texture_path),
                data_path_to_absolute_path(texture_path.with_suffix(".png")))

    @staticmethod
    def packed_image(fullpath: Path):
        """The image an earlier material packed from this very file, or None."""
        cached = cached_png_path(fullpath, IO_AnnocfgPreferences.get_path_to_texconv())
        image = bpy.data.images.get(cached.name) if cached is not None else None
        if (image is None or image.packed_file is None or image.library is not None
                or os.path.normcase(os.path.normpath(image.filepath)) != os.path.normcase(str(cached))):
            return None
        return image

    def wanted_texture(self, material_node):
        """The texture ``to_blender`` will ask for, or None."""
        return (material_node.findtext(self.texture_key) or "").strip() or None

    def convert_to_png(self, fullpath: Path):
        """Convert a DDS into the per-user texture cache, never beside the source."""
        texconv = IO_AnnocfgPreferences.get_path_to_texconv()
        try:
            return convert_dds_to_png(fullpath, texconv)
        except (OSError, RuntimeError) as exc:
            log.warning("Could not run texconv for %s: %s", fullpath, exc)
            return None
      

def convert_textures_ahead(links, material_node):
    """Converts the material's textures side by side instead of one after another."""
    files = []
    for link in links:
        wanted = link.wanted_texture(material_node) if isinstance(link, FlaglessTextureLink) else None
        if wanted:
            _data_path, source, png = link.texture_files(wanted)
            if not png.is_file():
                files.append(source)
    convert_ahead(files, IO_AnnocfgPreferences.get_path_to_texconv())


class TextureLink(FlaglessTextureLink): 
    def __init__(self, link_key, flag_key, texture_key, is_invalid = False, default_value = None, alpha_link = None):
        super().__init__(link_key, texture_key, is_invalid, default_value, alpha_link)
        self.flag_key = flag_key 

    def to_xml(self, parent : ET.Element, blender_material):
        state = super().to_xml(parent, blender_material)
        if state == self.UNRESOLVED:
            # unknown texture: leave the define as the source had it
            return state

        flag = ET.SubElement(parent, self.flag_key)
        # export a flag that states whether the material is connected
        flag.text = "1" if state == self.WRITTEN else "0"
        return state

    def wanted_texture(self, material_node):
        if material_node.findtext(self.flag_key) != "1":
            return None
        return super().wanted_texture(material_node)

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        flag = material_node.find(self.flag_key)
        if flag is None:
            return
        if (flag.text == "1"):
            super().to_blender(shader, material_node, blender_material)

class FlagLink(AbstractLink): 
    def __init__(self, link_key, flag_key, is_invalid = False, default_value = None):
        super().__init__(default_value, is_invalid)
        self.socket_type = "NodeSocketBool"
        self.flag_key = flag_key
        self.link_key = link_key
        
    def to_xml(self, parent : ET.Element, blender_material):
        input = self.get_input(blender_material)
        value = False 
        if(input is not None):
            value = input.default_value

        flag = ET.SubElement(parent, self.flag_key)
        flag.text = "1" if value else "0"

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        input = self.get_input(blender_material)
        if input is None:
            return
        subnode = material_node.find(self.flag_key)
        input.default_value = True if subnode is not None and subnode.text == "1" else False

class FloatLink(AbstractLink): 
    def __init__(self, link_key, flag_key, is_invalid = False, default_value = None):
        super().__init__(default_value, is_invalid)
        self.socket_type = "NodeSocketFloat"
        self.flag_key = flag_key
        self.link_key = link_key

    def to_xml(self, parent : ET.Element, blender_material):
        input = self.get_input(blender_material)
        value = 0.0
        if(input is not None):
            value = input.default_value

        flag = ET.SubElement(parent, self.flag_key)
        flag.text = str(round(value, 6))

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        input = self.get_input(blender_material)
        if input is None:
            return
        subnode = material_node.find(self.flag_key)
        if subnode is None:
            input.default_value = self.default_value if self.has_default_value() else 0.0
            return
        try:
            input.default_value = float(subnode.text)
        except (TypeError, ValueError) as exc:
            log.warning("Invalid float for %s: %r (%s)", self.flag_key, subnode.text, exc)
            input.default_value = self.default_value if self.has_default_value() else 0.0

class IntegerLink(AbstractLink): 
    def __init__(self, link_key, flag_key, is_invalid = False, default_value = None):
        super().__init__(default_value, is_invalid)
        self.socket_type = "NodeSocketInt"
        self.flag_key = flag_key
        self.link_key = link_key

    def to_xml(self, parent : ET.Element, blender_material):
        input = self.get_input(blender_material)
        value = 0
        if(input is not None):
            value = input.default_value

        flag = ET.SubElement(parent, self.flag_key)
        flag.text = str(round(value, 6))

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        input = self.get_input(blender_material)
        if input is None: 
            return 
        subnode = material_node.find(self.flag_key)
        if subnode is None:
            input.default_value = self.default_value if self.has_default_value() else 0
            return
        try:
            input.default_value = int(subnode.text)
        except (TypeError, ValueError) as exc:
            log.warning("Invalid integer for %s: %r (%s)", self.flag_key, subnode.text, exc)
            input.default_value = self.default_value if self.has_default_value() else 0

class StringLink(AbstractLink): 
    def __init__(self, link_key, flag_key, is_invalid = False, default_value = None):
        super().__init__(default_value, is_invalid)
        self.socket_type = "NodeSocketString"
        self.flag_key = flag_key
        self.link_key = link_key

    def to_xml(self, parent : ET.Element, blender_material):
        input = self.get_input(blender_material)
        value = ""
        if(input is not None):
            value = input.default_value

        flag = ET.SubElement(parent, self.flag_key)
        flag.text = str(value)

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        input = self.get_input(blender_material)
        if input is None:
            return
        subnode = material_node.find(self.flag_key)
        if subnode is None or subnode.text is None:
            input.default_value = self.default_value if self.has_default_value() else ""
            return
        input.default_value = subnode.text

class ColorLink(AbstractLink): 
    def __init__(self, link_key, flag_key, is_invalid = False, default_value = None,
                 default_if_missing = False):
        super().__init__(default_value, is_invalid)
        self.socket_type = "NodeSocketColor"
        self.flag_key = flag_key
        self.link_key = link_key
        self.default_if_missing = default_if_missing

        self.color_keys = ["r", "g", "b"]
    
    def to_xml(self, parent : ET.Element, blender_material):
        input = self.get_input(blender_material)
        value = (0.0, 0.0, 0.0, 0.0)
        if(input is not None):
            value = input.default_value

        for i, val in enumerate(self.color_keys):
            r = ET.SubElement(parent, self.flag_key + "." + val)
            r.text = str(round(value[i], 6))

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        input = self.get_input(blender_material)
        if input is None:
            return

        color_arr = list(self.default_value) if self.default_if_missing else [0.0, 0.0, 0.0, 1.0]

        for i, val in enumerate(self.color_keys):
            subnode = material_node.find(self.flag_key + "." + val)
            if subnode is None or subnode.text is None:
                continue
            try:
                color_arr[i] = float(subnode.text)
            except (TypeError, ValueError) as exc:
                log.warning("Invalid color channel %s.%s: %r (%s)",
                            self.flag_key, val, subnode.text, exc)
                color_arr = (list(self.default_value) if self.has_default_value()
                             else [0.0, 0.0, 0.0, 1.0])
                break

        input.default_value = tuple(color_arr)
        
class AlphaTestLink(AbstractLink):
    """The game's hard alpha cut for the material's ShaderID; never exported."""

    def __init__(self):
        super().__init__(0.0, is_invalid=True)
        self.socket_type = "NodeSocketFloat"
        self.link_key = ALPHA_TEST_KEY

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        input = self.get_input(blender_material)
        if input is None:
            return
        input.default_value = game_rules.alpha_limit(
            (material_node.findtext("ShaderID") or "").strip())


class AbstractShaderComponent:
    def __init__(self):
        self.component_properties = {}
        self.links = []

class DefaultPropComponent(AbstractShaderComponent): 
    def __init__(self):
        self.links = [
            TextureLink("cMetallic", "METALLIC_TEX_ENABLED", "cModelMetallicTex"),
            FloatLink("Metalness Factor", "cMetallic"),
            FloatLink("AO Factor", "cAmbientOcclusion"),
            FlagLink("TerrainTint", "cUseTerrainTinting"),
            FlagLink("TerrainGrit", "cUseTerrainGrit"),
            TextureLink("cSeperateAO", "SEPARATE_AO_TEXTURE", "cSeparateAOTex"),
            TextureLink("Specular Occlusion", "SPEC_OCCLUSION_TEX_ENABLED", "cModelSpecOcclusionTex"),
            FlagLink("Specular uses 2nd UV set", "SPEC_OCCLUSION_USE_2ND_UV")
        ]

class DefaultShaderFakeComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            TextureLink("cMetallic", "METALLIC_TEX_ENABLED", "cModelMetallicTex",
                        alpha_link=OCCLUSION_KEY),
            FloatLink(OCCLUSION_KEY, "", is_invalid=True, default_value=1.0),
            TextureLink("cSeperateAO", "SEPARATE_AO_TEXTURE", "cSeparateAOTex"),
            FlagLink("TerrainTint", "cUseTerrainTinting")
        ]

class CommonShaderComponent(AbstractShaderComponent): 
    def __init__(self):
        self.links = [
            StaticFakeLink("Common", "Common", "Common"),
            TextureLink("cDiffuse", "DIFFUSE_ENABLED", "cModelDiffTex", alpha_link="Alpha"),  
            FloatLink("Alpha", "", is_invalid=True, default_value=1.0),
            TextureLink("cNormal", "NORMAL_ENABLED", "cModelNormalTex", alpha_link="Glossiness"),
            FloatLink("Glossiness", "", is_invalid=True),
            ColorLink("cDiffuseMultiplier", "cDiffuseColor", default_value=(1.0, 1.0, 1.0, 1.0),
                      default_if_missing=True),
            FloatLink("Gloss Factor", "cGlossinessFactor", default_value=1.0),
            FloatLink("Opacity", "cOpacity", default_value=1.0)
        ]

class DyeMaskTexScrollShaderComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            FloatLink("Texture Scroll Speed", "cTexScrollSpeed", default_value=0.0),
            TextureLink("cDyeMask", "DYE_MASK_ENABLED", "cDyeMask"),
            # 117 ShaderID 8 materials import through this component too.
            *(PreviewColorLink(key) for key in MULTI_DYE_TINT_KEYS),
            MultiDyePaletteLink(),
        ]

class AdditionalPBRShaderComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            TextureLink("cHeight", "HEIGHT_MAP_ENABLED", "cHeightMap"),
            FloatLink("Parallax Scale", "cParallaxScale", default_value=1.0),
            FlagLink("Parallax Mapping", "PARALLAX_MAPPING_ENABLED", default_value=True),
            FlagLink("Self Shadowing", "SELF_SHADOWING_ENABLED"),
            FlagLink("Cutout Water", "WATER_CUTOUT_ENABLED")
        ]

class TerrainAdaptionShaderComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [            
            StaticFakeLink("TerrainAdaption", "TerrainAdaption", "TerrainAdaption"),
            FlagLink("Adapt to Terrain", "ADJUST_TO_TERRAIN_HEIGHT"),
            FlagLink("Use Vertex Colors", "VERTEX_COLORED_TERRAIN_ADAPTION"),
            FlagLink("Absolute TerrainAdaption", "ABSOLUTE_TERRAIN_ADAPTION")
        ]

class EnvironmentShaderComponent(AbstractShaderComponent): 
    def __init__(self): 
        self.links = [
            StaticFakeLink("Environment", "Environment", "Environment"),
            FlagLink("Use Local Environment Box", "cUseLocalEnvironmentBox", default_value=True),
            FloatLink("BBox Min X", "cEnvironmentBoundingBox.x", default_value=0.0),
            FloatLink("BBox Min Y", "cEnvironmentBoundingBox.y", default_value=0.0),          
            FloatLink("BBox Max X", "cEnvironmentBoundingBox.z", default_value=0.0),
            FloatLink("BBox Max Y", "cEnvironmentBoundingBox.w", default_value=4.0),        
        ]

class GlowShaderComponent(AbstractShaderComponent): 
    def __init__(self):
        self.links = [
            StaticFakeLink("Glow", "Glow", "Glow"),
            FlagLink("Enable Glow", "GLOW_ENABLED"),
            ColorLink("cEmissiveColor", "cEmissiveColor", default_value=(2.0, 2.0, 2.0, 1.0)),
            TextureLink("cNightGlow", "NIGHT_GLOW_ENABLED", "cNightGlowMap")
        ]
class PropShadowsComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            FlagLink("Linear Shadow Interpolation", "LINEAR_SHADOW_INTERPOLATION_ENABLED"),
            FloatLink("Shadow Bias", "cModelShadowBias", default_value=0.0),            
            FlagLink("Exclude from SSR", "EXCLUDE_FROM_SSR_ENABLED"),
            FlagLink("Late Pre-Depth", "LATE_PRE_DEPTH")
        ]

class PropBasicDiffuseComponent(AbstractShaderComponent): 
    def __init__(self):
        self.links = [
            FlaglessTextureLink("cDiffuse", "cPropDiffuseTex", alpha_link="Alpha"),
            FloatLink("Alpha", "", is_invalid=True, default_value=1.0),
            ColorLink("cDiffuseMultiplier", "cDiffuseColor", default_value=(1.0, 1.0, 1.0, 1.0),
                      default_if_missing=True),            
            FloatLink("AlphaRef", "cAlphaRef"),
        ]

class PropBasicDiffNormComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            FlaglessTextureLink("cDiffuse", "cPropDiffuseTex", alpha_link="Alpha"),
            FloatLink("Alpha", "", is_invalid=True, default_value=1.0),
            FlaglessTextureLink("cNormal", "cPropNormalTex", alpha_link="Glossiness"),
            FloatLink("Glossiness", "", is_invalid=True),
            ColorLink("cDiffuseMultiplier", "cDiffuseColor", default_value=(1.0, 1.0, 1.0, 1.0),
                      default_if_missing=True),
        ]

class PropPlantDiffNormComponent(AbstractShaderComponent): 
    def __init__(self):
        self.links = [
            StaticFakeLink("Common", "Common", "Common"),
            TextureLink("cDiffuse", "DIFFUSE_ENABLED", "cPropDiffuseTex", alpha_link="Alpha"),  
            FloatLink("Alpha", "", is_invalid=True, default_value=1.0),
            TextureLink("cNormal", "NORMAL_ENABLED", "cPropNormalTex", alpha_link="Glossiness"),
            FloatLink("Glossiness", "", is_invalid=True),
            ColorLink("cDiffuseMultiplier", "cDiffuseColor", default_value=(1.0, 1.0, 1.0, 1.0),
                      default_if_missing=True),
        ]

class PropDecalComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [          
            ColorLink("cSpecular", "cSpecularColor", default_value=(1.0, 1.0, 1.0, 1.0)),
            FloatLink("cOpacity", "cOpacity", default_value=1.0),
            FloatLink("Glossiness Factor", "cGlossinessFactor", default_value=1.0),
            FlagLink("Terrain Tint", "cUseTerrainTinting"),
            FlagLink("Terrain Grit", "cUseTerrainGrit"),
            IntegerLink("Align on Water", "cAlignOnWater", default_value=2),  # 0=off, 1=Y, 2=XYZ
            FloatLink("Depth Bias", "cDepthBias", default_value=1.0)
        ]

class TerrainMaterialComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("TerrainMaterial", "TerrainMaterial", "TerrainMaterial"),
            FlagLink("Enable Terrain Material", "ENABLE_TERRAIN_MATERIAL"),
            FlaglessTextureLink("cTerrainDiff", "cPropTerrainDiffuseTex"),
            FlaglessTextureLink("cTerrainNorm", "cPropTerrainNormalTex"),
            FloatLink("TerrainTex Repeat", "cTerrainTexRepetition", default_value=4.0),
            FlagLink("Mix Terrain With Diff", "cMixTerrainTexWithDiffuse"),
            FloatLink("Mix Contrast", "cDiffuseTerrainMixContrast"),
            FlagLink("Grit Effect", "cGritEffect"),
            FloatLink("Grit Slope Threshold", "cGritEffectSlopeThreshold", default_value=0.2),
        ]

class TerrainIntegrationComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("TerrainIntegration", "TerrainIntegration", "TerrainIntegration"),
            FlagLink("Aligh to Terrain Normal", "cAlignToTerrainNormal"),
            FlagLink("Terrain Tint", "cUseTerrainTinting"),
            FlagLink("Terrain Grit", "cUseTerrainGrit"),
            FloatLink("Grit Skirt Height", "cGritSkirtHeight"),
            FlagLink("Adapt to Terrain Normal", "cAdaptToTerrainNormal"),
            FloatLink("Normal Skirt Height", "cNormalSkirtHeight"),
        ]

class GrassAdditionalComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            FlagLink("Disable Alpha TO Coverage", "DISABLE_ALPHA_TO_COVERAGE"),
            FloatLink("Trunk Wind Deflection", "cTrunkWindDeflection"),
            FloatLink("Leaf Wind Deflection", "cLeafWindDeflection"),
            StaticFakeLink("TerrainAdaption", "TerrainIntegration", ""),
            FlagLink("Aligh to Terrain Normal", "cAlignToTerrainNormal"),
            FlagLink("Terrain Tint", "cUseTerrainTinting"),
            FloatLink("Terrain Tint Intensity", "cTerrainTintIntensity"),
            FlagLink("Use Terrain Grit", "cUseTerrainGrit"),
            FlagLink("Scale by Vertex Luminance", "SCALE_BY_VERTEX_LUMINANCE"),
        ]

class PropTerrainAdaptionComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("TerrainAdaption", "TerrainIntegration", ""),
            FlagLink("Aligh to Terrain Normal", "cAlignToTerrainNormal"),
        ]

class PropBackfaceComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("BackFace", "BackFace", "BackFace"),
            FlagLink("Double Sided", "DOUBLE_SIDED"),
            FlagLink("Flip Backface Normal", "cFlipBackfaceNormal"),  # 1800 .prp spelling
        ]

class PropTransparencyComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("Transparency", "Transparency", "Transparency"),
            FloatLink("Alpha Ref", "cAlphaRef"),
            FloatLink("Shadow Alpha Ref", "cShadowAlphaRef"),
        ]

class PropWindComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("Wind", "Wind", "Wind"),
            FlagLink("Enable Wind", "FARM_FIELD_WIND"),
            FloatLink("Wind Color Boost", "cWindColorBoost")
        ]

class PropTiledTintComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("TiledTint", "TiledTint", "TiledTint"),
            FlagLink("Enable Tiled Tint", "PROP_TINT_ENABLED"),
            FloatLink("TiledTint Tiling", "cPropTintTiling", default_value=1.0),
            FloatLink("TiledTint Intensity", "cPropTintIntensity", default_value=1.0)
        ]

class PropShadowNoiseComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("ShadowNoise", "ShadowNoise", "ShadowNoise"),
            FlagLink("Enable Shadownoise", "ENABLE_SHADOW_NOISE"),
            FloatLink("Noise", "cShadowNoise"),            
            FloatLink("NearNoise", "cShadowNoiseNear"),
            FloatLink("NearDistanceNoise", "cShadowNoiseNearDistance", default_value=10.0),
            FloatLink("Noise Size", "cShadowNoiseSize", default_value=1.0),
            FloatLink("Density", "cShadowDensity", default_value=1.0),
        ]

class PropShinySpotsComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("ShinySpots", "ShinySpots", "ShinySpots"),
            FloatLink("Sunlit Spot", "cSunLitSpot"),            
            FloatLink("Sunlit Spot Size", "cSunLitSpotSize", default_value=4.0),
            FloatLink("Sunreflect Spot", "cSunReflectSpot"),
            FloatLink("Sunreflect Spot Size", "cSunReflectSpotSize", default_value=4.0)
        ]

class PropYetAnotherTerrainTintComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            FlagLink("Use Terrain Tint", "cUseTerrainTinting"),
            FlagLink("Boost Terrain Tint", "cBoostTerrainTinting"),
            FloatLink("Tint Intensity", "cTerrainTintIntensity", default_value=1.0)
        ]

class RimEffectComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("RimEffect", "RimEffect", "RimEffect"),
            ColorLink("Rim Color", "cRimColor"),
            FloatLink("Rim Intensity", "cRimIntensity")
        ]

class RipplesComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("Ripples", "Ripples", "Ripples"),
            TextureLink("RipplesTex", "RIPPLES_ENABLED", "cClothRippleTex"),
            FloatLink("Tiling", "cRippleTiling"),
            FloatLink("Speed", "cRippleSpeed"),
            FloatLink("Normal Intensity", "cRippleNormalIntensity")
        ]

class MiniTerrainAdapion(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("TerrainAdaption", "TerrainAdaption", "TerrainAdaption"),
            FlagLink("Adapt to Terrain", "ADJUST_TO_TERRAIN_HEIGHT")
        ]

class AtlasComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("Atlas", "Atlas", "Atlas"),
            FlagLink("Enable Logo Atlas", "LOGO_ATLAS_ENABLED"),
            FlagLink("Invert Logo Color", "INVERSE_LOGO_COLORING"),
        ]

class ClothShaderComponent(AbstractShaderComponent): 
    def __init__(self):
        self.links = [
            TextureLink("cDiffuse", "DIFFUSE_ENABLED", "cClothDiffuseTex", alpha_link="Alpha"),  
            FloatLink("Alpha", "", is_invalid=True, default_value=1.0),
            TextureLink("cNormal", "NORMAL_ENABLED", "cClothNormalTex", alpha_link="Glossiness"),
            FloatLink("Glossiness", "", is_invalid=True),
            ColorLink("cDiffuseMultiplier", "cDiffuseColor", default_value=(1.0, 1.0, 1.0, 1.0),
                      default_if_missing=True),
            ColorLink("cSpecular", "cSpecularColor", default_value=(1.0, 1.0, 1.0, 1.0)),
            FloatLink("Gloss Factor", "cGlossinessFactor", default_value=1.0),
            FloatLink("Opacity", "cOpacity", default_value=1.0),
            FloatLink("AlphaRef", "cAlphaRef"),
            TextureLink("cDyeMask", "DYE_MASK_ENABLED", "cClothDyeMask"),
        ]

class CutoutComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            FlagLink("Cutout Terrain", "CUT_OUT_TERRAIN"),
            FlagLink("Cutout Water", "CUT_OUT_WATER")
        ]

class SimpleColorComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            ColorLink("Color", "cDiffuseColor"),
            FloatLink("Glossiness", "cGlossinessFactor"),
            FloatLink("Metallic", "cMetallicLowPoly"),
            FloatLink("Glow", "cGlow"),
            FlagLink("Adjust to Terrain Height", "ADJUST_TO_TERRAIN_HEIGHT"),
            FlagLink("Disable Revive Distance", "DisableReviveDistance"),
        ]

class LiquidStandardComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            FloatLink("Normal Intensity", "cFlowNormalIntensity"),
            FloatLink("Scaling", "cWaterTexScale"),
            FloatLink("Distortion", "cWaterDistortion"),
            FloatLink("Depth Fade", "cWaterDepthFade"),
            FloatLink("Depth", "cWaterDepth"),
            FloatLink("Reflectivity", "cBaseReflectivity"),
            FloatLink("Foam", "cWaterFoam"),
            FlagLink("Vertex Colored Foam", "VERTEX_COLOR_FOAM")
        ]

class FlowMapComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("FlowMap", "FlowMap", "FlowMap"),
            TextureLink("Flow Tex", "FLOW_MAP_ENABLED", "cWaterFlowTex"),
            FloatLink("Flow Speed", "cFlowSpeed")
        ]

class OceanWaveComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("OceanWaveTexture", "OceanWaveTexture", "OceanWaveTexture"),
            FlagLink("Use Small Waves", "USE_SMALL_WAVE_TEXTURE"),
            FloatLink("Small Waves Scale", "cSmallWaveTexScale")
        ]

class DetailMapComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("DetailMap", "DetailMap", "DetailMap"),
            FlagLink("Enable Detail Map", "DETAIL_MAP_ENABLED"),
            FlaglessTextureLink("Water Detail", "cWaterDetailTex"),
            FlaglessTextureLink("Water Detail Normals", "cWaterDetailNormTex"),
        ]

class A8_MetallicComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [            
            StaticFakeLink("Common", "Common", "Common"),
            TextureLink("cMetallic", "METALLIC_TEX_ENABLED", "cModelMetallicTex",
                        alpha_link=OCCLUSION_KEY),
            FloatLink(OCCLUSION_KEY, "", is_invalid=True, default_value=1.0),
        ]

class A8_DiffuseComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [            
            StaticFakeLink("Common", "Common", "Common"),
            TextureLink("cDiffuse", "DIFFUSE_ENABLED", "cModelDiffTex", alpha_link="Alpha"),
            FloatLink("Alpha", "", is_invalid=True, default_value=1.0),
            ColorLink("cDiffuseMultiplier", "cDiffuseColor", default_value=(1.0, 1.0, 1.0, 1.0),
                      default_if_missing=True),
        ]

class A8_NormalComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [            
            StaticFakeLink("Normal", "Normal", "Normal"),
            TextureLink("cNormal", "NORMAL_ENABLED", "cModelNormalTex", alpha_link="Glossiness"),
            FloatLink("Glossiness", "", is_invalid=True),
        ]

class A8_GlossFactorComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [            
            StaticFakeLink("GlossFactor", "GlossFactor", "GlossFactor"),
            FloatLink("Gloss Factor", "cGlossinessFactor", default_value=1.0),
        ]

class A8_OpacityComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [            
            StaticFakeLink("Opacity", "Opacity", "Opacity"),
            FloatLink("Opacity", "cOpacity", default_value=1.0),
        ]

class A8_HeightComponent(AbstractShaderComponent):    
    def __init__(self):
        self.links = [            
            StaticFakeLink("HeightMap", "HeightMap", "HeightMap"),
            TextureLink("cHeight", "HEIGHT_MAP_ENABLED", "cHeightMap"),
            FloatLink("Parallax Scale", "cParallaxScale", default_value=1.0),
            FlagLink("Enable Parallax Mapping", "PARALLAX_MAPPING_ENABLED"),
            FlagLink("Enable Self Shadowing", "SELF_SHADOWING_ENABLED"),
            FlagLink("Enable Height based Wetness", "HEIGHT_MAP_BASED_WETNESS_ENABLED"),
            FloatLink("Max Water Level", "cMaxWaterLevel"),
            FloatLink("Height Map Lowpoint", "cHeightmapLowestPoint")
        ]

class A8_TerrainAdaptionComponent(AbstractShaderComponent):    
    def __init__(self):
        self.links = [            
            StaticFakeLink("TerrainAdaption", "TerrainAdaption", "TerrainAdaption"),
            FlagLink("Adjust to Terrain", "ADJUST_TO_TERRAIN_HEIGHT"),
            FlagLink("Vertex Colored Adaption", "VERTEX_COLORED_TERRAIN_ADAPTION"),
            FlagLink("Vertex Colored Local Pivots", "VERTEX_COLORED_LOCAL_PIVOTS"),
            FlagLink("Absolute Adaption", "ABSOLUTE_TERRAIN_ADAPTION"),
            FlagLink("Respect Displacement", "RESPECT_DISPL_MAPPING_FOR_TERRAIN_ADAPTION"),
        ]

class A8_TerrainTintingComponent(AbstractShaderComponent):    
    def __init__(self):
        self.links = [            
            StaticFakeLink("TerrainTinting", "TerrainTinting", "TerrainTinting"),
            FlagLink("Use Terrain Tinting", "cUseTerrainTinting"),
            FloatLink("Terrain Tint Intensity", "cTerrainTintIntensity"),
            FlagLink("cBoostTerrainTinting", "cBoostTerrainTinting"),            
        ]

class A8_UvMappingComponent(AbstractShaderComponent):    
    def __init__(self):
        self.links = [            
            StaticFakeLink("UVMappingTransform", "UVMappingTransform", "UVMappingTransform"),
            FlagLink("Enable Transformed UVs", "ENABLE_UV_TRANSFORM"),
            FloatLink("Tiling.x", "cTexTiling.x", default_value=1.0),
            FloatLink("Tiling.y", "cTexTiling.y", default_value=1.0),
            FlagLink("Flip U", "cTexFlipU"),        
            FlagLink("Flip V", "cTexFlipV"),         
            FloatLink("Offset.x", "cTexOffset.x"),
            FloatLink("Offset.y", "cTexOffset.y"),
            FloatLink("Rotation (rad)", "cTexRotation"),
            FlagLink("Rotate around Center", "cTexRotateAboutCenter")
        ]

class A8_SheenComponent(AbstractShaderComponent):    
    def __init__(self):
        self.links = [            
            StaticFakeLink("Sheen", "Sheen", "Sheen"),
            FlagLink("Enable Sheen", "SHEEN_ENABLED"),
            FloatLink("Sheen Intensity", "cSheenIntensity", default_value=0.5),
            FloatLink("Sheen Falloff", "cSheenFalloff", default_value=8),
            ColorLink("Sheen Color", "cSheenColor", default_value=(0.5, 0.5, 0.5, 1.0))     
        ]

class A8_MaterialBlendingComponent(AbstractShaderComponent):    
    def __init__(self):
        self.links = [            
            StaticFakeLink("MaterialBlending", "MaterialBlending", "MaterialBlending"),
            FlagLink("Enable Material Blending", "MATERIAL_BLEND_ENABLED"),
            FlaglessTextureLink("Diffuse2", "c2ndModelDiffTex"),
            TextureLink("Normal2", "MATERIAL_BLEND_NORMAL_MAP_ENABLED", "c2ndModelNormalTex"),  
            FloatLink("cMaterialBlendModifier", "cMaterialBlendModifier")
        ]

# MULTI_DYE (Anno 117 skin, hair, cloth; the game's model_common.fxh): where
# a cDyeMask channel is set, the linear albedo is multiplied by one raw colour
# of a small palette (cMultiDyeColorVariationTex: a row per mask channel, a
# column per variation), at most two channels.  Their default 1.0 changes
# nothing for every other material.
MULTI_DYE_TINT_KEYS = ("Multi Dye Tint R", "Multi Dye Tint G")

# Which palette column the next imported material takes: anno_objects draws a
# new one for each model, so each person of a crowd looks different.
model_number = None


def new_model_number():
    """The random number the next object's materials share. The game takes it
    from the model object's memory address (app/model_random.py), so any one is
    as good; the app says how many there are. Without the app: as many as fit
    any palette."""
    global model_number
    numbers = os.environ.get("ANNO_RDA_MODEL_NUMBERS", "")
    source = random.SystemRandom()
    model_number = (source.randrange(int(numbers)) if numbers.isdigit() and int(numbers)
                    else source.getrandbits(32))


class PreviewColorLink(AbstractLink):
    """A colour input the importer sets for display only; never exported."""
    def __init__(self, link_key, default_value = (1.0, 1.0, 1.0, 1.0)):
        super().__init__(default_value)
        self.socket_type = "NodeSocketColor"
        self.link_key = link_key


class MultiDyePaletteLink(AbstractLink):
    """Sets the Multi Dye Tint inputs from the material's palette at import.

    Writes no XML: the MULTI_DYE fields round-trip from the stored source.
    """
    def __init__(self):
        super().__init__(None)
        self.socket_type = "NoSocket"
        self.link_key = "MultiDyePalette"

    def to_blender(self, shader, material_node : ET.Element, blender_material):
        def text(key):
            node = material_node.find(key)
            return (node.text or "").strip() if node is not None else ""

        if text("DYE_MASK_ENABLED") != "1" or text("MULTI_DYE_ENABLED") != "1":
            return
        palette_path = text("cMultiDyeColorVariationTex")
        if not palette_path:
            return
        try:
            channels = max(1, min(2, int(text("MULTI_DYE_CHANNEL_COUNT") or "1")))
        except ValueError:
            channels = 1
        image = FlaglessTextureLink("MultiDyePalette", "cMultiDyeColorVariationTex") \
            .get_texture(Path(palette_path))
        if image is None or not image.size[0] or not image.size[1]:
            log.warning("MULTI_DYE palette %s not loaded: material %s keeps its grey maps",
                        palette_path, blender_material.name)
            return
        width, height = image.size
        pixels = list(image.pixels)
        if image.users == 0:
            # Read once for its colours: an unused image would be dropped on
            # save anyway and change the scene between save and reopen.
            bpy.data.images.remove(image)
        if model_number is None:
            new_model_number()
        column = model_number % width
        tints = []
        for row in range(min(channels, len(MULTI_DYE_TINT_KEYS), height)):
            # bpy stores rows bottom-up; palette row 0 is the top of the file.
            start = ((height - 1 - row) * width + column) * 4
            color = pixels[start:start + 3]
            # The engine multiplies the linear albedo by the raw palette value.
            tint = [min(1.0, max(0.0, value)) for value in color] + [1.0]
            socket = shader.inputs.get(MULTI_DYE_TINT_KEYS[row])
            if socket is None:
                log.warning("Shader group of %s has no %s input (older group)",
                            blender_material.name, MULTI_DYE_TINT_KEYS[row])
                return
            socket.default_value = tint
            tints.append([round(value, 4) for value in color])
        blender_material["anno_multi_dye"] = f"{palette_path} column {column}: {tints}"
        log.info("MULTI_DYE %s: palette %s %dx%d column %d colours %s",
                 blender_material.name, palette_path, width, height, column, tints)


class A8_DyeMaskComponent(AbstractShaderComponent):
    def __init__(self):
        self.links = [
            StaticFakeLink("DyeMask", "DyeMask", "DyeMask"),
            TextureLink("cDyeMask", "DYE_MASK_ENABLED", "cDyeMask"),
            *(PreviewColorLink(key) for key in MULTI_DYE_TINT_KEYS),
            MultiDyePaletteLink(),
        ]

class A8_GlowComponent(AbstractShaderComponent): 
    def __init__(self):
        self.links = [
            StaticFakeLink("Glow", "Glow", "Glow"),
            FlagLink("Enable Glow", "GLOW_ENABLED"),
            ColorLink("cEmissiveColor", "cEmissiveColor", default_value=(2.0, 2.0, 2.0, 1.0))
        ]

class A8_NightGlowComponent(AbstractShaderComponent): 
    def __init__(self):
        self.links = [
            StaticFakeLink("NightGlow", "NightGlow", "NightGlow"),
            TextureLink("cNightGlow", "NIGHT_GLOW_ENABLED", "cNightGlowMap")
        ]
