"""The rocks of Anno 1800 for Blender: prop_terrain.fx as node programs.

One program for each setting of the rocks' two switches (terrain_stone_1800), up to
the point where the game lights the surface; Blender lights it itself. The add-on
picks the program whose switches a material has on.

Left out, by name, on top of what terrain_stone_1800 leaves out:
GetArcticTerrainSubSurfaceScattering, the light that shines through ice and snow. It
belongs to the game's own lighting and measures the ice's thickness in the game's
shadow map; Blender has neither.
"""
from __future__ import annotations

import re

import debug_tools
import hlsl_glsl
import hlsl_nodes
import material_params
import shader_sources
import terrain_stone_1800 as stone

_WHERE = ("PositionWS", "NormalWS", "TangentWS", "BitangentWS")
_FIELD = re.compile(r"^\s*(\w+)\s+(\w+)\s*;", re.M)
_SETTING = re.compile(r"<(\w+)>([^<>]*)</")
_made = {}      # the source's text -> programs()


def programs():
    """``[{"switches", "settings", "textures", "defaults", "steps", "outputs"}]``; []
    when the shipped source is not found (reported once). *defaults*: what the effect
    itself gives a material that leaves a setting or a texture out."""
    texts = [shader_sources.source_text(stone.GAME, path)
             for path in (stone.EFFECT, stone.TERRAIN, stone.BASICS)]
    key = tuple(map(hash, texts))
    if key not in _made:
        try:
            if None in texts:
                raise hlsl_glsl.NotFound("shader source")
            made = [_program(*texts, variant) for variant in stone.VARIANTS]
            template = material_params.load_fx_schema(
                [stone.EFFECT], lambda path: shader_sources.source_text(stone.GAME, path),
                stone.GAME).effect_template(stone.EFFECT)
            for program in made:
                program["defaults"] = {
                    name: template[name] for name in program["settings"] + program["textures"]
                    if template.get(name) is not None}
            _made[key] = made
        except (hlsl_glsl.NotFound, LookupError, TypeError, ValueError) as exc:
            debug_tools.log("materials", f"NOT FOUND: {exc!r} in {stone.EFFECT}; rocks keep "
                            "their own plain texture in Blender",
                            level="WARN", code="NF-TERRAIN-STONE-NODES")
            _made[key] = []
    return _made[key]


def _program(effect, terrain, basics, variant):
    effect = hlsl_glsl.Source(material_params.preprocessed(effect, stone.VARIANTS[variant]))
    terrain, basics = (hlsl_glsl.Source(material_params.preprocessed(text))
                       for text in (terrain, basics))
    functions = [
        *(basics.function(name) for name in ("ToFloat3", "AbsPow", "GammaToLinear",
                                             "LinearStep")),
        *(terrain.function(name) for name in (
            "GetTriPlanarWeights", "TransformTriPlanarNormalMapsToWS",
            "GetArcticTerrainGloss", "AddArcticTerrainIceEffect"))]
    structs = {}
    if variant & stone.STONE:
        functions.append(effect.function("SampleTerrainTextures"))
        structs["TerrainTexSamples"] = {
            name: kind for kind, name in _FIELD.findall(effect.struct("TerrainTexSamples"))}
    settings = [name for name, needed in stone.NUMBERS if variant & needed]
    shader = hlsl_nodes.Shader("\n".join(functions), structs, {
        "simpleShader": hlsl_nodes.Value(1, 0.0)})
    read = shader.program.step
    for name in settings:
        shader.names[name] = hlsl_nodes.Value(1, read("setting", name))
    shader.names["cCamPosition"] = hlsl_nodes.Value(3, read("place", "cCamPosition"))
    place = {name: hlsl_nodes.Value(3, read("place", name)) for name in _WHERE}
    place["TexCoord"] = hlsl_nodes.Value(2, read("place", "TexCoord"))
    body = effect.function("psProp")
    end = body.find("DitheredClip(")
    if end < 0:
        raise hlsl_glsl.NotFound("DitheredClip in psProp")
    found = shader.run(body[body.index("{"):end] + "}", {"in_": place})
    made = shader.program.finished({name: found[name].v
                                    for name in ("albedo", "normalWS", "gloss")})
    return {"switches": list(stone.VARIANTS[variant]), "settings": settings,
            "textures": sorted({step[1] for step in made["steps"]
                                if step[0].startswith("texture")}), **made}


def default_textures(prp_text):
    """Paths of the effect's own textures that the rock in *prp_text* falls back on."""
    fields = {name: value.strip() for name, value in _SETTING.findall(prp_text)}
    if fields.get("Type", "").lower() != stone.PROP_TYPE:
        return []
    on = {name for names in stone.VARIANTS.values() for name in names if fields.get(name) == "1"}
    return [program["defaults"][name] for program in (programs() if on else ())
            if set(program["switches"]) == on
            for name in program["textures"]
            if not fields.get(name) and name in program["defaults"]]


def extras_names():
    """Where a material's extras (terrain_stone_1800.extras) keep what a program asks
    for: the settings in order, and each texture's slot."""
    slots = stone.TEXTURES
    return {"variants": {str(variant): list(on) for variant, on in stone.VARIANTS.items()},
            "numbers": [name for name, _needed in stone.NUMBERS],
            "textures": {name: slots[role][0] for variant in stone.VARIANTS
                         for role, name in stone.texture_names(variant)}}
