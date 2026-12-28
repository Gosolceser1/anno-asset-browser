import bpy
import copy
import logging
import re
import xml.etree.ElementTree as ET
from collections import defaultdict
from .shader_components import (
    AbstractShaderComponent, AbstractLink, convert_textures_ahead, texture_quality_suffix)
from ..utils import xml_smart
from .. import uv_transform

log = logging.getLogger("AnnoShaderBase")

# Custom properties on an imported blender material. The source <Config> is
# kept verbatim so export only rewrites what the user changed; the baseline is
# what the shader links produced right after import (the "unedited" state).
SOURCE_XML_KEY = "anno_material_source_xml"
BASELINE_XML_KEY = "anno_material_baseline_xml"
SHADER_ID_KEY = "anno_material_shader_id"

_SHADER_CLASSES_BY_ID = None


def shader_class_by_id(shader_id):
    """The shader class whose node group is called *shader_id* (or None)."""
    global _SHADER_CLASSES_BY_ID
    if _SHADER_CLASSES_BY_ID is None:
        from . import (default_shader, a8_default_shader, cloth_shader, cutout_shader, decal_shader,
                       destruct_shader, glass_shader, mine_cutout_shader, mockup_shader, prop_decal_shader,
                       prop_decaldetail_shader, prop_grass_shader, prop_pbr_shader, prop_plant_shader,
                       prop_terrain_shader, water_shader)
        classes = [default_shader.AnnoDefaultShader, a8_default_shader.A8_DefaultShader,
                   cloth_shader.ClothShader, cutout_shader.CutoutShader, decal_shader.DecalShader,
                   destruct_shader.DestructShader, glass_shader.GlassShader,
                   mine_cutout_shader.MineCutoutShader, mockup_shader.MockupShader,
                   prop_decal_shader.DecalPropShader, prop_decaldetail_shader.DecalDetailPropShader,
                   prop_grass_shader.GrassPropShader, prop_pbr_shader.SimplePBRPropShader,
                   prop_plant_shader.PlantPropShader, prop_terrain_shader.TerrainPropShader,
                   water_shader.LiquidShader]
        _SHADER_CLASSES_BY_ID = {cls().shader_id: cls for cls in classes}
    return _SHADER_CLASSES_BY_ID.get(shader_id)


def _group_shader_id(blender_material):
    """Shader id of the material's Anno node group ("A8_DefaultShader.001" -> "A8_DefaultShader")."""
    if blender_material.node_tree is None:
        return None
    for node in blender_material.node_tree.nodes:
        if node.bl_idname == "ShaderNodeGroup" and node.node_tree is not None:
            return re.sub(r"\.\d{3,}$", "", node.node_tree.name)
    return None


def _parse_stored_xml(blender_material, key):
    text = blender_material.get(key)
    if not text:
        return None
    try:
        return ET.fromstring(text)
    except ET.ParseError as exc:
        log.warning("Stored %s of material %s is not valid XML: %s", key, blender_material.name, exc)
        return None


def _occurrences(root):
    """{(tag, n): element} where n counts repeated tags in document order."""
    seen = defaultdict(int)
    result = {}
    for element in root:
        result[(element.tag, seen[element.tag])] = element
        seen[element.tag] += 1
    return result


def merge_material_xml(source, baseline, generated):
    """Copy of *source* with the shader-owned fields the user changed applied.

    A generated field that equals the baseline (what import produced) is left
    exactly as in the source, so an unedited material exports unchanged and a
    define absent from the source stays absent. Changed fields overwrite the
    source element in place (same position) or are appended when missing.
    Without a baseline every generated field is applied.
    """
    merged = copy.deepcopy(source)
    source_elements = _occurrences(merged)
    baseline_elements = _occurrences(baseline) if baseline is not None else {}
    for key, element in _occurrences(generated).items():
        before = baseline_elements.get(key)
        if before is not None and (before.text or "") == (element.text or ""):
            continue
        target = source_elements.get(key)
        if target is None:
            target = ET.SubElement(merged, element.tag)
            source_elements[key] = target
        target.text = element.text
    return merged


class AnnoBasicShader:
    # EEVEE surface render method of imported materials; None keeps Blender's
    # default (DITHERED). Shaders the engine alpha-blends set "BLENDED".
    render_method = None

    def __init__(self):

        self.links = []

        self.shader_id = "AnnoAbstractShader"

        self.material_properties = {
            "ConfigType" : "MATERIAL",
            "Name" : "",
            "ShaderID" : "8"
        }
        self.__link_by_key = { }

    def compose(self, shaderComponent : AbstractShaderComponent):
        self.links = self.links + shaderComponent.links

        for link in shaderComponent.links:
            self.__link_by_key[link.link_key] = link

    def add_link(self, link : AbstractLink):
        self.links.append(link)
        self.__link_by_key[link.link_key] = link

    def has_link(self, link_key):
        return link_key in self.__link_by_key

    def get_link(self, link_key):
        return self.__link_by_key[link_key]

    def links_to_xml(self, blender_material) -> ET.Element:
        """The material <Config> as the shader links describe it (no source fields)."""
        root = ET.Element("Config")
        for key, value in self.material_properties.items():
            sub = ET.SubElement(root, key)
            sub.text = blender_material.name if key == "Name" else str(value)
        for link in self.links:
            if link.is_invalid:
                continue
            link.to_xml(root, blender_material)
        return root

    def export_shader_for(self, blender_material):
        """The shader that built this material: the one recorded at import, else
        the one named by its node group, else self."""
        shader_id = _group_shader_id(blender_material) or blender_material.get(SHADER_ID_KEY)
        if shader_id and shader_id != self.shader_id:
            cls = shader_class_by_id(shader_id)
            if cls is not None:
                return cls()
        return self

    # exports all links we have, on top of the imported source fields
    def to_xml_node(self, parent : ET.Element, blender_material) -> ET.Element:
        shader = self.export_shader_for(blender_material)
        generated = shader.links_to_xml(blender_material)
        source = _parse_stored_xml(blender_material, SOURCE_XML_KEY)
        group_id = _group_shader_id(blender_material)
        if source is None:
            root = generated
        elif blender_material.get(SHADER_ID_KEY) == "" and group_id is None:
            # Imported without a usable shader group: nothing editable, keep the source.
            root = source
        else:
            baseline = None
            if (blender_material.get(SHADER_ID_KEY) == shader.shader_id
                    and group_id in (None, shader.shader_id)):
                baseline = _parse_stored_xml(blender_material, BASELINE_XML_KEY)
            root = merge_material_xml(source, baseline, generated)
        parent.append(root)
        return root

    def remember_source(self, material, material_node : ET.Element, with_baseline = True):
        """Store the imported <Config> (and the unedited link state) on *material*."""
        try:
            material[SOURCE_XML_KEY] = ET.tostring(material_node, encoding="unicode")
            material[SHADER_ID_KEY] = self.shader_id if with_baseline else ""
            material[BASELINE_XML_KEY] = (ET.tostring(self.links_to_xml(material), encoding="unicode")
                                          if with_baseline else "")
        except Exception as exc:  # never fail an import over the round-trip snapshot
            log.warning("Could not store source XML of material %s: %s", material.name, exc)

    def to_blender_material(self, material_node : ET.Element):

        name_node = material_node.find("Name")
        name = "Unnamed Material"

        if name_node is not None and name_node.text is not None:
            name = name_node.text

        material = bpy.data.materials.new(name=name)
        material.use_nodes = True

        node_tree = material.node_tree
        links = node_tree.links
        nodes = node_tree.nodes

        shader = self.add_anno_shader(nodes)
        shader_output = shader.outputs.get("Shader") if shader is not None else None
        if shader_output is None:
            # A group without a "Shader" output (base shader, or a stale group
            # of that name) used to raise KeyError and abort the whole cfg
            # import; keep the default Principled material instead.
            print(f"io_annocfg: shader group {self.shader_id!r} has no Shader output; "
                  f"material {name!r} keeps the default surface")
            if shader is not None:
                nodes.remove(shader)
            self.remember_source(material, material_node, with_baseline = False)
            return material
        principled = nodes.get("Principled BSDF")
        if principled is not None:
            nodes.remove(principled)
        output = nodes.get("Material Output")
        if output is not None:
            links.new(output.inputs["Surface"], shader_output)

        convert_textures_ahead(self.links, material_node)
        for link in self.links:
            link.to_blender(shader, material_node, material)
        self.apply_uv_transform(material, material_node)
        self.apply_render_method(material)

        self.remember_source(material, material_node)
        return material

    def apply_uv_transform(self, material, material_node):
        """117 ENABLE_UV_TRANSFORM: every texture samples through one Mapping node."""
        def number(tag):
            return float(material_node.find(tag).text)

        def switch(tag):
            return (material_node.findtext(tag) or "").strip() == "1"

        if not switch("ENABLE_UV_TRANSFORM"):
            return
        try:
            mapping_values = uv_transform.to_blender({
                "tiling": (number("cTexTiling.x"), number("cTexTiling.y")),
                "flip": (switch("cTexFlipU"), switch("cTexFlipV")),
                "offset": (number("cTexOffset.x"), number("cTexOffset.y")),
                "rotation": number("cTexRotation"),
                "about_center": switch("cTexRotateAboutCenter")})
        except (AttributeError, TypeError, ValueError) as exc:
            log.warning("Material %s: unreadable UV transform (%s)", material.name, exc)
            return
        if mapping_values is None:
            log.warning("Material %s: a Mapping node cannot skew; UV transform not shown", material.name)
            return
        tree = material.node_tree
        images = [node for node in tree.nodes if node.bl_idname == "ShaderNodeTexImage"]
        if not images:
            return
        (u, v), angle, (scale_u, scale_v) = mapping_values
        mapping = tree.nodes.new("ShaderNodeMapping")
        mapping.label = "Anno UV transform"
        mapping.inputs["Location"].default_value = (u, v, 0.0)
        mapping.inputs["Rotation"].default_value = (0.0, 0.0, angle)
        mapping.inputs["Scale"].default_value = (scale_u, scale_v, 1.0)
        coordinates = tree.nodes.new("ShaderNodeTexCoord")
        tree.links.new(mapping.inputs["Vector"], coordinates.outputs["UV"])
        for node in images:
            tree.links.new(node.inputs["Vector"], mapping.outputs["Vector"])

    def apply_render_method(self, material):
        """Blend like the engine: dithered alpha speckles soft decal edges."""
        if self.render_method is None:
            return
        if hasattr(material, "surface_render_method"):  # Blender 4.2+
            material.surface_render_method = self.render_method
        elif hasattr(material, "blend_method"):
            material.blend_method = "BLEND" if self.render_method == "BLENDED" else "HASHED"

    def add_anno_shader(self, nodes):
        group = nodes.new(type='ShaderNodeGroup')
        group.label = self.shader_id
        group.name = self.shader_id
        existing = bpy.data.node_groups.get(self.shader_id)
        if existing is not None and "Shader" not in [
                item.name for item in existing.interface.items_tree
                if getattr(item, "in_out", "") == "OUTPUT"]:
            # Same-named group from elsewhere (an older add-on, a GLB import):
            # move it aside so this shader builds its own.
            existing.name = self.shader_id + ".foreign"
            existing = None
        if existing is None:
            self.create_anno_shader()
        tree = bpy.data.node_groups.get(self.shader_id)
        if tree is None:
            nodes.remove(group)
            return None
        group.node_tree = tree
        print(self.shader_id)
        print(group.name)
        return group

    def setup_empty_shader(self):
        anno_shader = bpy.data.node_groups.new(self.shader_id, 'ShaderNodeTree')

        for l in self.links:
            if not l.has_socket():
                continue

            socket = anno_shader.interface.new_socket(socket_type = l.socket_type, name = l.link_key, in_out = 'INPUT')
            if l.has_default_value():
                socket.default_value = l.default_value
        anno_shader.interface.new_socket(socket_type = "NodeSocketShader", name = "Shader", in_out='OUTPUT')
        return anno_shader

    def create_anno_shader(self):
        return None

    def texture_quality_suffix(self):
        return texture_quality_suffix()
