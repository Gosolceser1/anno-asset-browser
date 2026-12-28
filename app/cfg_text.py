"""Reading Anno CFG text: model blocks, material records, animations and sequences.

Moved out of ``AssetBrowser``: these functions take CFG text (or a block of
it) and return plain data. They hold no Tk or browser state, so the package
builder, the preview and the tests call them directly.
"""
from __future__ import annotations

import functools
import posixpath
import re

import anno_rda_extract as core
import clip_pose
import day_fade
import model_water_1800
import package_glb
import cloth_ripples
import plant_wind_117
import prp_fields
import shader_sources
import state_clock
import terrain_adapt
import vertex_animation_117
import window_interior_117
from state_clock import raised_at, toggled_bits  # noqa: F401 - part of this module's API

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics, mirrors anno_asset_browser
    debug_tools = None


def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


# CFG texts whose split tables are kept: a crowd's actors share a few files
# (1800 stadium: 232 actors), and each asks for the same tables many times.
_KEPT_TEXTS = 256
# The same for the pieces of a text (its blocks, their fields).
_KEPT_BLOCKS = 4096
_KEPT_FIELDS = 65536

IMAGE_EXTS = {".dds", ".png", ".tga", ".bmp", ".jpg", ".jpeg", ".tif", ".tiff", ".webp"}

# Sequence ids an engine plays when nothing else is picked (idle / default).
IDLE_SEQUENCES = (100_691_457, 1000)
# The viewer opens a building working rather than idle (the user's choice:
# Heavy 06's idle runs 0.33 s clips and barely moves). 1800 work is 3000
# (agriculture_03_work01, heavy_06_part*_work01; beside idle in 529 CFGs);
# 117 encodes the action in the id's top byte and 15 is Work
# (sequence_action.lua). Residents' walk/talk sequences stay out.
WORK_SEQUENCE_1800 = 3000
WORK_ACTION_117 = 15


def is_work_sequence(sequence_id):
    return sequence_id == WORK_SEQUENCE_1800 or (int(sequence_id) >> 24) == WORK_ACTION_117


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def model_block_filename(block):
    """A MODEL/CLOTH block's own FileName, or "" when it has no mesh.

    An empty ``<FileName></FileName>`` must not fall through to the next
    FileName in the block, which belongs to an <Animations> clip.
    """
    own = re.sub(r"<Animations>.*?</Animations>", "", block, flags=re.S | re.I)
    match = re.search(r"<FileName>([^<]*)</FileName>", own, re.I)
    return match.group(1).strip() if match else ""


@functools.lru_cache(maxsize=_KEPT_TEXTS)
def normalize_cfg(text):
    # Anno 2070 serializes every element with an m_ prefix.
    if re.search(r"<m_[A-Za-z_]", text):
        text = re.sub(r"<(/?)(m_)(?=[A-Za-z_])", r"<\1", text)
    return text


_OPENING_TAG = re.compile(r"<([^<>/][^<>]*)>")
_PLAIN_NAME = re.compile(r"[A-Za-z0-9_.]+")


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def _tags(chunk):
    """The names of all opening tags in *chunk*, in lower case."""
    return frozenset(name.lower() for name in _OPENING_TAG.findall(chunk))


@functools.lru_cache(maxsize=_KEPT_FIELDS)
def cfg_field(chunk, name):
    # A material is asked for some 60 fields and has few of them: a search through the
    # whole text for each absent one was the slowest part of reading a building.
    if _PLAIN_NAME.fullmatch(name) and name.lower() not in _tags(chunk):
        return None
    found = re.search(rf"<{name}>\s*(.*?)\s*</{name}>", chunk, re.S | re.I)
    return found.group(1) if found else None


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def cfg_section(text, name):
    """What stands between the first ``<name>`` and its ``</name>``, or None."""
    found = re.search(rf"<{name}>(.*?)</{name}>", text, re.S | re.I)
    return found.group(1) if found else None


_CONFIG_TOKEN = re.compile(r"<(/?)Config\b[^>]*>", re.I)


def config_blocks(section_text, cfg_type=""):
    """Top-level ``<Config>...</Config>`` blocks in *section_text*.

    Unlike splitting on ``<Config>\\s*<ConfigType>``, this handles CFGs where
    ``<ConfigType>`` sits at the end of the ``<Config>`` block (e.g. Anno 1800
    ``underwater_grasspatch01.cfg`` / ``underwater_stone01..03.cfg`` and
    ``fancy_fence.cfg``) while keeping nested ``<Transformer>`` / ``<Materials>``
    / ``<Props>`` ``<Config>`` blocks inside their parent.
    """
    return list(_config_blocks(section_text or "", cfg_type))


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def _config_blocks(section_text, cfg_type):
    """config_blocks as a tuple, shared by every caller."""
    blocks = []
    depth = 0
    start = -1
    for match in _CONFIG_TOKEN.finditer(section_text):
        closing = bool(match.group(1))
        if not closing:
            if depth == 0:
                start = match.start()
            depth += 1
        elif depth > 0:
            depth -= 1
            if depth == 0 and start >= 0:
                blocks.append(section_text[start:match.end()])
                start = -1
    if depth > 0 and start >= 0:
        blocks.append(section_text[start:])
    if not cfg_type:
        return tuple(blocks)
    wanted = re.compile(rf"<ConfigType>\s*{re.escape(cfg_type)}\s*</ConfigType>", re.I)
    out = []
    for block in blocks:
        # Check the block's own ConfigType (outside nested sub-sections) so a
        # PROPCONTAINER's nested <Props><Config><ConfigType>PROP... does not
        # masquerade as a top-level PROP.
        shallow = re.sub(
            r"<(Transformer|Materials|Animations|Props)\b[^>]*>.*?</\1>",
            "", block, flags=re.S | re.I)
        if wanted.search(shallow):
            out.append(block)
    return tuple(out)


def model_chunk(text, rdm_path=""):
    """The <MODEL>/<CLOTH> block that carries rdm_path, or the whole cfg when none does."""
    if not rdm_path:
        return text
    leaf = posixpath.basename(rdm_path).lower()
    stem = leaf.rsplit(".", 1)[0]
    stem_nolod = re.sub(r"_lod\d+$", "", stem)
    blocks = []
    for sec_tag, cfg_type in (("Models", "MODEL"), ("Clothes", "CLOTH")):
        for sec_match in re.finditer(rf"<{sec_tag}>(.*?)</{sec_tag}>", text, re.S | re.I):
            blocks.extend(config_blocks(sec_match.group(1), cfg_type))
    named = []
    for blk in blocks:
        fn = model_block_filename(blk)
        if fn:
            named.append((blk, posixpath.basename(fn.replace("\\", "/")).lower()))
    for blk, fn_leaf in named:
        if fn_leaf == leaf:
            return blk
    for blk, fn_leaf in named:
        if fn_leaf.rsplit(".", 1)[0] == stem:
            return blk
    for blk, fn_leaf in named:
        if re.sub(r"_lod\d+$", "", fn_leaf.rsplit(".", 1)[0]) == stem_nolod:
            return blk
    return text


def material_lod_indices(model_chunk, rdm_path):
    """Return (LOD, CFG material indices per RDM group), when the CFG has that map."""
    lod_block = re.search(
        r"<MaterialLODInfos>(.*?)</MaterialLODInfos>",
        model_chunk, re.I | re.S)
    if not lod_block:
        return None
    leaf = posixpath.basename(str(rdm_path).replace("\\", "/"))
    lod_match = re.search(r"_lod(\d+)(?:\.[^.]+)?$", leaf, re.I)
    level = int(lod_match.group(1)) if lod_match else 0
    levels = re.findall(
        r"<i>\s*<Indices>(.*?)</Indices>\s*</i>",
        lod_block.group(1), re.I | re.S)
    if level >= len(levels):
        return level, None
    values = []
    for value in re.findall(r"<i>\s*([^<>]*?)\s*</i>", levels[level], re.I):
        value = value.strip()
        if not value:
            continue
        try:
            values.append(int(value))
        except ValueError:
            return level, None
    return level, values


def _entry_mesh(cfg_path, block):
    """The archive path of a MODEL/CLOTH block's mesh, or "" when it has none."""
    filename = model_block_filename(block)
    if not filename:
        return ""
    path = core._resolve_blender_ref(cfg_path, filename)
    if path.rsplit(".", 1)[-1] in ("fbx", "max"):
        path = path.rsplit(".", 1)[0] + ".rdm"
    return path


def cfg_model_meshes(cfg_path, text):
    """The mesh of every MODEL entry, "" for an entry without one: the place
    in this list is the number a sequence's ModelID names."""
    return [_entry_mesh(cfg_path, block)
            for block in config_blocks(cfg_section(text, "Models"), "MODEL")]


def cfg_model_rows(cfg_path, text):
    """Model paths and authored transforms, in CFG order."""
    rows = []
    for sec_tag, cfg_type in (("Models", "MODEL"), ("Clothes", "CLOTH")):
        section = re.search(
            rf"<{sec_tag}>(.*?)</{sec_tag}>", text, re.S | re.I)
        if not section:
            continue
        blocks = config_blocks(section.group(1), cfg_type)
        for block in blocks:
            path = _entry_mesh(cfg_path, block)
            if not path:
                continue
            transform = package_glb.orient_components(block)
            signature = tuple(
                (name, tuple(round(value, 6) for value in transform[name]))
                for name in ("position", "rotation", "scale")
            )
            rows.append((cfg_type.lower(), path, signature))
    return rows


def cfg_references_rdm(cfg_path, text, rdm_path):
    target = posixpath.normpath(rdm_path.replace("\\", "/")).lower()
    return any(path == target for _kind, path, _transform
               in cfg_model_rows(cfg_path, text))


def _channel_count(raw):
    """MULTI_DYE_CHANNEL_COUNT as 1..2: model_common.fxh only has those two modes
    (absent or bad: 1, the engine minimum)."""
    try:
        return max(1, min(2, int(str(raw).strip())))
    except (TypeError, ValueError):
        return 1


# SPLAT_MAP_ENABLED layers: (enable flag, diffuse field, normal field,
# cSplatTiling component).
_SPLAT_LAYERS = (
    ("SPLAT_RED_ENABLED", "cModelSplatDiffTexR", "cModelSplatNormalTexR", "x"),
    ("SPLAT_GREEN_ENABLED", "cModelSplatDiffTexG", "cModelSplatNormalTexG", "y"),
    ("SPLAT_BLUE_ENABLED", "cModelSplatDiffTexB", "cModelSplatNormalTexB", "z"),
    ("SPLAT_ALPHA_ENABLED", "cModelSplatDiffTexA", "cModelSplatNormalTexA", "w"),
)


def _schema_vector(schema, material, name):
    if schema is not None:
        value = schema.default(material, name)
        if isinstance(value, tuple):
            return tuple(float(v) for v in value)
        args = getattr(value, "args", None)
        if args:
            return tuple(float(v) for v in args)
    _missing_default(schema, material, name)
    return ()


def splat_record(chunk, schema=None):
    """The splat-map ground of one material, or None.

    SPLAT_MAP_ENABLED (117 grounds: hippodrome, temples, horizon islands)
    blends up to four tiled diffuse textures by the RGBA of cModelSplatMap
    (model_common.fxh GetSplatMapShading); with cSplatMixAlbedo the model's
    own diffuse is only a grey tint on top.  Each layer keeps its mask
    channel (0..3), so a disabled channel never takes weight.  Defaults come
    from the shipped material schema (ModelCommon cSplatTiling and flags).
    """
    if (cfg_field(chunk, "SPLAT_MAP_ENABLED") or "").strip() != "1":
        return None
    splat_map = (cfg_field(chunk, "cModelSplatMap") or "").strip()
    if not splat_map:
        return None
    tiling_defaults = _schema_vector(schema, "ModelCommon", "cSplatTiling")
    if len(tiling_defaults) == 1:
        tiling_defaults = tiling_defaults * 4

    def number(name, default):
        try:
            return float(cfg_field(chunk, name))
        except (TypeError, ValueError):
            return default

    def flag(name):
        raw = (cfg_field(chunk, name) or "").strip()
        if raw:
            return raw == "1"
        return _schema_bool(schema, "ModelCommon", name)

    layers = []
    for channel, (flag_name, field, normal_field, axis) in enumerate(_SPLAT_LAYERS):
        diffuse = (cfg_field(chunk, field) or "").strip()
        raw_flag = (cfg_field(chunk, flag_name) or "").strip()
        enabled = (raw_flag == "1") if raw_flag else bool(flag(flag_name))
        if enabled and diffuse:
            normal = (cfg_field(chunk, normal_field) or "").strip()
            fallback = tiling_defaults[channel] if channel < len(tiling_defaults) else None
            tiling = number(f"cSplatTiling.{axis}", fallback)
            if tiling is None:
                _dbg("materials", f"cSplatTiling.{axis} not declared; layer omitted",
                     level="WARN", code="NF-MATERIAL-DEFAULT", layer=channel)
                continue
            layers.append({"channel": channel, "diffuse": diffuse,
                           "normal": normal, "tiling": tiling})
    if not layers:
        return None
    return {
        "map": splat_map,
        "layers": layers,
        "world_tiling": flag("cSplatWorldTiling"),
        "mix_albedo": flag("cSplatMixAlbedo"),
        "mix_normal": flag("cSplatMixNormal"),
    }


# Parameter names the viewer's model_water.fx port reads.  Their values and
# switches come from the CFG material or from the shipped material schema
# (117 .fxm classes / 1800 effect templates); a missing declaration is NF.
WATER_PARAMETERS = (
    "cFlowNormalIntensity", "cWaterTexScale", "cWaterDistortion",
    "cWaterDepthFade", "cWaterDepth", "cBaseReflectivity", "cWaterFoam",
    "cFlowSpeed", "cSmallWaveTexScale", "cGlossinessFactor",
    "cAbsorption", "cScattering",       # Anno 117 only
)
WATER_FLAGS = ("FLOW_MAP_ENABLED", "USE_SMALL_WAVE_TEXTURE", "VERTEX_COLOR_FOAM",
               "DETAIL_MAP_ENABLED")
# flipbook.fxm: columns, rows, frames, seconds per frame, tiling.
FLIPBOOK_PARAMETERS = ("cNumSubImagesX", "cNumSubImagesY", "cNumFrames", "cFrameDuration",
                       "cFlipbookTiling.x", "cFlipbookTiling.y")


def _missing_default(schema, material, name, level="WARN"):
    """Report a default the shipped *schema* does not declare. Without a schema
    the caller reads only what the CFG states, so nothing was looked up."""
    if schema is None:
        return
    _dbg("materials",
         f"shipped material default {material}.{name} not declared; no value substituted",
         level=level, code="NF-MATERIAL-DEFAULT", material=material, parameter=name)


def _schema_number(schema, material, name):
    """Shipped declaration default for *name*, else None (NF reported)."""
    if schema is not None:
        value = schema.float_default(material, name)
        if value is not None:
            return value
    _missing_default(schema, material, name)
    return None


def _schema_bool(schema, material, name):
    if schema is not None:
        value = schema.bool_default(material, name)
        if value is not None:
            return value
    _missing_default(schema, material, name)
    return None


def _schema_texture(schema, material, name):
    if schema is not None:
        value = schema.texture_default(material, name)
        if value is not None:
            return value
    _missing_default(schema, material, name)
    return None


def _schema_text_number(schema, material, name):
    """A declared numeric default as text (CFG record field shape), else None."""
    if schema is None:
        return None
    value = schema.float_default(material, name)
    return None if value is None else str(value)


def _default_text(value):
    if value is None:
        return None
    if isinstance(value, bool):
        return "1" if value else "0"
    if isinstance(value, (int, float, str)):
        return str(value)
    return None


_VECTOR_SUFFIXES = {2: ("x", "y"), 3: ("x", "y", "z"),
                    4: ("x", "y", "z", "w")}


def _add_material_defaults(definition, defaults):
    """Add one shipped material class's defaults to a flat key map."""
    if definition is None:
        return
    for name, parameter in definition.parameters.items():
        kind = str(parameter.kind)
        value = parameter.default
        if value is None:
            continue
        if kind == "color" and isinstance(value, tuple) and value:
            channels = list(value)
            if len(channels) == 1:
                channels *= 3
            for suffix, channel in zip("rgb", channels):
                text = _default_text(channel)
                if text is not None:
                    defaults.setdefault(f"{name}.{suffix}", text)
            continue
        if kind.startswith("float") or kind.startswith("int"):
            width = int(kind[-1]) if kind[-1:] in "234" else 0
            if width in _VECTOR_SUFFIXES and value is not None:
                args = getattr(value, "args", None)
                if args is None and isinstance(value, tuple):
                    args = value
                if args:
                    for suffix, component in zip(_VECTOR_SUFFIXES[width], args):
                        text = _default_text(component)
                        if text is not None:
                            defaults.setdefault(f"{name}.{suffix}", text)
                    continue
        text = _default_text(value)
        if text is not None:
            defaults.setdefault(name, text)


def engine_material_defaults(chunk, schema, game="", install_root=None,
                             shader=-1, effect_class="model"):
    """Engine material template defaults for one CFG MATERIAL chunk.

    Anno 117 declares material classes in .fxm files; a CFG chunk names the
    classes its groups belong to in ``[ClassName]`` tags, so their declared
    defaults form the template.  Anno 1800 declares the template in the effect
    source: the effect path comes from the class's effect table and the
    template keys are the schema's effect_template(effect_path) entries.
    """
    defaults = {}
    if schema is None:
        return defaults
    if str(game) == "1800":
        try:
            import effect_lookup
            path = effect_lookup.effect_path(
                "1800", shader, effect_class, install_root=install_root)
            template = schema.effect_template(path) if path else {}
        except Exception:  # noqa: BLE001 - unreadable table leaves defaults empty
            template = {}
        for key, value in (template or {}).items():
            if value is not None:
                defaults.setdefault(key, str(value))
        return defaults
    # 117 (and any .fxm schema): classes named in the chunk's group tags.
    classes = set(re.findall(r"\[\s*([A-Za-z_][A-Za-z0-9_]*)\s*\]", chunk))
    for class_name in sorted(classes):
        definition = (schema.material(class_name)
                      if hasattr(schema, "material") else None)
        if definition is not None:
            _add_material_defaults(definition, defaults)
    return defaults


def _schema_color(schema, material, name):
    if schema is not None:
        value = schema.default(material, name)
        if isinstance(value, tuple) and value:
            channels = tuple(float(v) for v in value)
            if len(channels) == 1:
                return channels * 3
            if len(channels) >= 3:
                return channels[:3]
    _missing_default(schema, material, name)
    return None


def water_record(chunk, schema=None):
    """The model_water.fx (ShaderID 7) settings of one material, or None.

    Numbers and switches come from the CFG material or the shipped material
    schema (117 ModelWater/ModelCommon .fxm defaults, 1800 model_water.fx
    template defaults); keys the game does not declare are omitted and
    reported NF-MATERIAL-DEFAULT, never filled with a typed value.  ``flow``
    is the cWaterFlowTex path, read only with FLOW_MAP_ENABLED.
    """
    if (cfg_field(chunk, "ShaderID") or "").strip() != "7":
        return None
    record = {}

    def water_default(name):
        if schema is not None:
            for material in ("ModelWater", "ModelCommon"):
                value = schema.float_default(material, name)
                if value is not None:
                    return value
        # Each game leaves some out (117 cWaterDepth and cBaseReflectivity, 1800
        # cAbsorption and cScattering). The viewer asks for its own game's only
        # and warns when one of those is nowhere (GlbModel._water_surface). No
        # water material at all means the shipped shaders were not read.
        read = schema is not None and schema.material("ModelWater") is not None
        _missing_default(schema, "ModelWater", name, "INFO" if read else "WARN")
        return None

    for name in WATER_PARAMETERS:
        raw = cfg_field(chunk, name)
        if raw not in (None, ""):
            try:
                record[name] = float(raw)
                continue
            except (TypeError, ValueError):
                _dbg("materials", f"{name} in CFG is not a number; reading shipped default",
                     level="WARN", field=name, raw=raw)
        default = water_default(name)
        if default is not None:
            record[name] = default
    for name in WATER_FLAGS:
        raw_flag = (cfg_field(chunk, name) or "").strip()
        if raw_flag:
            record[name] = raw_flag == "1"
        else:
            default = _schema_bool(schema, "ModelWater", name)
            if default is not None:
                record[name] = default
    record.update(_water_sheet(chunk, schema))
    # model_water.fx:18-20: a flipbook switches the flow map off.
    if record.get("flipbook"):
        record["FLOW_MAP_ENABLED"] = False
    record["flow"] = ((cfg_field(chunk, "cWaterFlowTex") or "").strip()
                      if record.get("FLOW_MAP_ENABLED") else "")
    record.update(model_water_1800.record(chunk, schema, cfg_field))
    return record


def _water_sheet(chunk, schema):
    """What a water material's diffuse map does: ``DIFFUSE_ENABLED`` and, where
    the game's model_water.fxm declares them (Anno 117), ``cAlphaBlendsOpaque``,
    ``cOpaqueAlpha`` and ``flipbook`` (FLIPBOOK_PARAMETERS). Anno 1800 has none
    of the three: its diffuse alpha always blends the solid parts."""
    record = {"DIFFUSE_ENABLED": (cfg_field(chunk, "DIFFUSE_ENABLED") or "").strip() == "1"}
    blends = schema.bool_default("ModelWater", "cAlphaBlendsOpaque") if schema is not None else None
    if blends is None:
        return record
    raw = (cfg_field(chunk, "cAlphaBlendsOpaque") or "").strip()
    record["cAlphaBlendsOpaque"] = raw == "1" if raw else blends
    raw = (cfg_field(chunk, "cOpaqueAlpha") or "").strip()
    opaque = float(raw) if raw else _schema_number(schema, "ModelWater", "cOpaqueAlpha")
    if opaque is not None:
        record["cOpaqueAlpha"] = opaque
    if (cfg_field(chunk, "FLIPBOOK_ENABLED") or "").strip() == "1":
        defaults = {}
        _add_material_defaults(schema.material("Flipbook"), defaults)
        values = [(cfg_field(chunk, name) or "").strip() or defaults.get(name)
                  for name in FLIPBOOK_PARAMETERS]
        if None in values:
            _missing_default(schema, "Flipbook", FLIPBOOK_PARAMETERS[values.index(None)])
        else:
            record["flipbook"] = [float(value) for value in values]
    return record


def alpha_fade_record(chunk, schema=None):
    """The ALPHA_TEXTURE_ENABLED edge fade of one material, or None.

    117 ground decals (mosaic and stone plazas) fade their edges by a separate
    texture (functions_pbr.fxh): ``alpha *= smoothstep(cAlphaTex.g)``, or with
    HEIGHTMAP_BASED_ALPHA_BLENDING (and HEIGHT_MAP_ENABLED) the height map
    decides where the fade bites, so worn stones stay longest.  ``height`` is
    None for the plain smoothstep fade; low/high default from the shipped
    model_common.fxm (cHeightmapLowestPoint / cHeightmapHighestPoint).
    """
    if (cfg_field(chunk, "ALPHA_TEXTURE_ENABLED") or "").strip() != "1":
        return None
    alpha = (cfg_field(chunk, "cAlphaTex") or "").strip()
    if not alpha:
        return None

    def flag(name):
        return (cfg_field(chunk, name) or "").strip() == "1"

    def number(name, default):
        try:
            return float(cfg_field(chunk, name))
        except (TypeError, ValueError):
            return default

    height = None
    if flag("HEIGHT_MAP_ENABLED") and flag("HEIGHTMAP_BASED_ALPHA_BLENDING"):
        height = (cfg_field(chunk, "cHeightMap") or "").strip() or None
    # The shipped default is asked for only where the CFG leaves the value out.
    low, high = (
        _schema_number(schema, "ModelCommon", name) if value is None else value
        for name, value in ((name, number(name, None)) for name in
                            ("cHeightmapLowestPoint", "cHeightmapHighestPoint")))
    if low is None or high is None:
        return None
    return {"alpha": alpha, "height": height, "low": low, "high": high}


def tex_scroll_speed(value):
    """``cTexScrollSpeed`` as a number: U pages per second a running sequence
    moves the texture (conveyor belts; 1800 model_footer.fxh:99)."""
    try:
        return float(value or 0.0)
    except (TypeError, ValueError):
        _dbg("materials", "cTexScrollSpeed in CFG is not a number", level="WARN", raw=value)
        return 0.0


def parallax_record(chunk, schema=None):
    """model_pbr.fx / functions_parallax.fxh parallax mapping of one material.

    Requires HEIGHT_MAP_ENABLED=1 with a cHeightMap; PARALLAX_MAPPING_ENABLED
    and cParallaxScale default from the shipped model_common.fxm (117) or the
    legacy model_materials.fxh values when no schema is configured.
    SELF_SHADOWING_ENABLED only matters with parallax.
    """
    if (cfg_field(chunk, "HEIGHT_MAP_ENABLED") or "").strip() != "1":
        return None
    height = (cfg_field(chunk, "cHeightMap") or "").strip()
    if not height:
        return None
    raw_parallax = (cfg_field(chunk, "PARALLAX_MAPPING_ENABLED") or "").strip()
    if raw_parallax:
        parallax_enabled = raw_parallax == "1"
    else:
        parallax_enabled = _schema_bool(schema, "ModelCommon",
                                        "PARALLAX_MAPPING_ENABLED")
        if parallax_enabled is None:
            return None
    if not parallax_enabled:
        return None
    raw_scale = (cfg_field(chunk, "cParallaxScale") or "").strip()
    if raw_scale:
        try:
            scale = float(raw_scale)
        except (TypeError, ValueError):
            _dbg("materials", "cParallaxScale in CFG is not a number",
                 level="WARN", raw=raw_scale)
            return None
    else:
        scale = _schema_number(schema, "ModelCommon", "cParallaxScale")
        if scale is None:
            return None
    if scale <= 0.0:
        return None
    raw_self_shadow = (cfg_field(chunk, "SELF_SHADOWING_ENABLED") or "").strip()
    if raw_self_shadow:
        self_shadow = raw_self_shadow == "1"
    else:
        self_shadow = _schema_bool(schema, "ModelCommon",
                                   "SELF_SHADOWING_ENABLED")
        if self_shadow is None:
            return None
    return {
        "height": height,
        "scale": scale,
        "self_shadow": self_shadow,
    }


def uv_transform_record(field):
    """117 ENABLE_UV_TRANSFORM settings (model_common.fxm UVMappingTransform).

    *field* reads a material field with its engine default. None when the
    switch is off, a value is missing or unreadable, or nothing would change.
    """
    if field("ENABLE_UV_TRANSFORM").strip() != "1":
        return None
    try:
        record = {
            "tiling": [float(field("cTexTiling.x")), float(field("cTexTiling.y"))],
            "flip": [field("cTexFlipU").strip() == "1", field("cTexFlipV").strip() == "1"],
            "offset": [float(field("cTexOffset.x")), float(field("cTexOffset.y"))],
            "rotation": float(field("cTexRotation")),
            "about_center": field("cTexRotateAboutCenter").strip() == "1",
        }
    except (TypeError, ValueError):
        _dbg("materials", "ENABLE_UV_TRANSFORM without readable values; UVs unchanged",
             level="WARN")
        return None
    if (record["tiling"] == [1.0, 1.0] and not any(record["flip"])
            and not any(record["offset"]) and not record["rotation"]):
        return None
    return record


def cloth_record(block):
    """Simulation fields of a <Clothes> CLOTH block, or None for a MODEL block.

    The fields the cloth step reads (anno-editor formats/src/cloth.rs
    defaults): Gravity per frame-second, WindStrength, LocalWindDirection
    (radians about the cloth's Y) and AllowLocalWind.
    """
    own = re.sub(r"<Materials>.*?</Materials>", "", block, flags=re.S | re.I)
    if not re.search(r"<ConfigType>\s*CLOTH\s*</ConfigType>", own, re.I):
        return None

    def number(name, default):
        try:
            return float(cfg_field(own, name))
        except (TypeError, ValueError):
            return default

    return {
        "gravity": number("Gravity", 0.0),
        "wind_strength": number("WindStrength", 1.0),
        "local_wind_direction": number("LocalWindDirection", 0.0),
        "allow_local_wind": number("AllowLocalWind", 0.0) == 1.0,
    }


def glow_color(chunk, schema=None, defaults=None):
    """``cEmissiveColor`` of a GLOW_ENABLED material, or None without glow.

    The default colour is the shipped ModelCommon declaration's cEmissiveColor
    (117 .fxm / 1800 effect template), never a typed value; when the shipped
    source declares none the field is None and NF-MATERIAL-DEFAULT is logged.
    model_common.fxh psBasePrepare lights it by day where the normal map's
    blue channel says (glb_materials.normal_glow_png) and by night where
    cNightGlowMap says. PRP props read the same field (prop_assets)."""
    defaults = defaults or {}
    glow = cfg_field(chunk, "GLOW_ENABLED")
    if (glow if glow not in (None, "") else defaults.get("GLOW_ENABLED", "")).strip() != "1":
        return None
    channels = []
    for channel in "rgb":
        raw = cfg_field(chunk, f"cEmissiveColor.{channel}")
        if raw in (None, ""):
            raw = defaults.get(f"cEmissiveColor.{channel}")
        if raw in (None, ""):
            return _schema_color(schema, "ModelCommon", "cEmissiveColor")
        try:
            channels.append(float(raw))
        except (TypeError, ValueError):
            return _schema_color(schema, "ModelCommon", "cEmissiveColor")
    return tuple(channels)


def effect_class_at(text, position):
    """Enclosing CFG config class (model/decal/cloth) of *position*, or ""."""
    for section, effect_class in (("Models", "model"), ("Decals", "decal"),
                                  ("Clothes", "cloth"),
                                  ("Billboards", "billboard")):
        for match in re.finditer(
                rf"<{section}>(.*?)</{section}>", text or "", re.S | re.I):
            if match.start(1) <= position < match.end(1):
                return effect_class
    return ""


def _materials_effect_class(text, chunk_text, chunk_selected, block_start):
    """CFG owner class of a MATERIAL block: model, decal or cloth.

    The executable picks the effect table function from the config class that
    owns the MATERIAL children (1800 MATERIAL setup 0x141ca86b0 calls the
    owner's vtable slot; 117 has separate MODEL/DECAL/CLOTH lookup functions).
    In the CFG the owner is the enclosing <Models>/<Decals>/<Clothes> section
    (or the selected MODEL/CLOTH block from model_chunk).
    """
    if chunk_selected:
        match = re.search(r"<ConfigType>\s*([A-Za-z_]+)\s*</ConfigType>",
                          chunk_text, re.I)
        if match:
            kind = match.group(1).upper()
            if kind == "CLOTH":
                return "cloth"
            if kind == "DECAL":
                return "decal"
            if kind == "MODEL":
                return "model"
            if kind == "BILLBOARD":
                return "billboard"
    enclosing = effect_class_at(text, block_start)
    if enclosing:
        return enclosing
    match = re.search(r"<ConfigType>\s*([A-Za-z_]+)\s*</ConfigType>",
                      chunk_text, re.I)
    if match:
        kind = match.group(1).upper()
        if kind in ("MODEL", "DECAL", "CLOTH", "BILLBOARD"):
            return kind.lower()
    return "model"


def material_records(text, rdm_path="", schema=None, game="", install_root=None, chunk=None):
    """CFG material records ordered by the selected RDM LOD's MaterialLODInfos map.

    *schema* is the shipped material schema (117 .fxm / 1800 effect sources);
    with *game* the material's engine template defaults (117 classes from the
    chunk's [Class] groups, 1800 effect template from the class effect table)
    fill fields the CFG omits, as the engine's material reader does.
    *chunk* is the MODEL/CLOTH block to read when the mesh alone does not name
    it (model_twins).
    """
    chunk_text = model_chunk(text, rdm_path) if chunk is None else chunk
    block = re.search(r"<Materials>(.*?)</Materials>", chunk_text, re.S | re.I)
    if not block and chunk_text is not text:
        # Some cfgs keep the shared material list at the root while each
        # Model block only carries its transform.
        block = re.search(r"<Materials>(.*?)</Materials>", text, re.S | re.I)
        if block:
            _dbg("materials", "using root Materials", rdm=rdm_path)
    if not block:
        _dbg("materials", "no Materials block for model",
             rdm=rdm_path, cfg_bytes=len(text))
        return []
    cloth_sim = cloth_record(chunk_text) if chunk_text is not text else None
    if cloth_sim:
        import cloth_colliders          # it reads CFG texts with this module
        cloth_sim["colliders"] = cloth_colliders.records(text, chunk_text)
    if cloth_sim and str(game) == "117":
        import cloth_sharing_117
        cloth_sim.update(cloth_sharing_117.entry(text, chunk_text))
    effect_class = _materials_effect_class(
        text, chunk_text, chunk_text is not text,
        block.start() if chunk_text is text else -1)
    records = []
    for material in re.finditer(r"<Config>(.*?)</Config>", block.group(1), re.S | re.I):
        chunk = material.group(1)
        shader = cfg_field(chunk, "ShaderID")
        try:
            shader_number = int(shader) if shader and shader.isdigit() else -1
        except (TypeError, ValueError):
            shader_number = -1
        defaults = engine_material_defaults(
            chunk, schema, game=game, install_root=install_root,
            shader=shader_number, effect_class=effect_class)

        def field(name):
            raw = cfg_field(chunk, name)
            if raw is not None and raw.strip() != "":
                return raw
            return defaults.get(name, "")
        diff = re.search(r"<c(?:Model|Cloth)Diff(?:use)?Tex>(.*?)</c(?:Model|Cloth)Diff(?:use)?Tex>", chunk, re.S | re.I)
        try:
            color = tuple(float(field(f"cDiffuseColor.{c}")) for c in "rgb")
        except (TypeError, ValueError):
            color = None
        # DYE_MASK_ENABLED: the mask's red channel blends the albedo toward
        # the owner's colour.  MULTI_DYE_ENABLED materials take palette
        # colours per instance instead of one owner colour (anno-editor
        # formats/src/model.rs), so they are not a single-colour preview.
        dye_enabled = (
            field("DYE_MASK_ENABLED").strip() == "1"
            and field("MULTI_DYE_ENABLED").strip() != "1")
        # MULTI_DYE_ENABLED: the same mask's channels pick colours from a
        # small palette (cMultiDyeColorVariationTex: one row per channel, one
        # column per variation), so a crowd gets varied skin and hair.
        multi_dye_palette = ""
        if (field("DYE_MASK_ENABLED").strip() == "1"
                and field("MULTI_DYE_ENABLED").strip() == "1"):
            multi_dye_palette = field("cMultiDyeColorVariationTex").strip()
        dye_mask = ""
        if dye_enabled or multi_dye_palette:
            for dye_tag in ("cDyeMask", "cClothDyeMask", "cModelDyeMask"):
                value = field(dye_tag)
                if value:
                    dye_mask = value
                    break
        cloth_ripple = cloth_ripples.record(game, field, schema)
        wind_ripple = None
        if field("WIND_RIPPLES_ENABLED").strip() == "1":
            def wind_number(name):
                raw = field(name)
                if raw not in (None, ""):
                    try:
                        return float(raw)
                    except (TypeError, ValueError):
                        _dbg("materials", f"{name} in CFG is not a number",
                             level="WARN", field=name, raw=raw)
                return _schema_number(schema, "ModelCommon", name)
            wind_ripple = {
                "enabled": 1,
                "tiling": wind_number("cWindRippleTiling"),
                "speed": wind_number("cWindRippleSpeed"),
                "normal_intensity": wind_number("cWindRippleNormalIntensity"),
                "mesh_intensity": wind_number("cWindRippleMeshIntensity"),
                "texture": (field("cWindRippleTex") or _schema_texture(
                    schema, "ModelCommon", "cWindRippleTex")),
            }
        material_blend_enabled = field("MATERIAL_BLEND_ENABLED").strip() == "1"
        raw_blend_modifier = field("cMaterialBlendModifier")
        if raw_blend_modifier not in (None, ""):
            try:
                material_blend_modifier = float(raw_blend_modifier)
            except (TypeError, ValueError):
                material_blend_modifier = _schema_number(
                    schema, "ModelCommon", "cMaterialBlendModifier")
        elif material_blend_enabled:
            material_blend_modifier = _schema_number(
                schema, "ModelCommon", "cMaterialBlendModifier")
        else:
            # Only MATERIAL_BLEND_ENABLED shaders read it; 1800 declares none.
            material_blend_modifier = None
        # functions_pbr.fxh GetMaterialBlendFactor / model_common.fxh:670:
        # c2ndModelDiffTex / c2ndModelNormalTex, MATERIAL_BLEND_NORMAL_MAP_ENABLED
        # and (under HEIGHT_MAP_ENABLED) the cHeightMap red channel.
        height_map_enabled = field("HEIGHT_MAP_ENABLED").strip() == "1"
        texture_refs = []
        for texture in re.finditer(
                r"<(c[A-Za-z]*(?:Normal|Metallic|Roughness|Height|AO|"
                r"Occlusion|DyeMask|RippleTex|NightGlow)[A-Za-z]*)>"
                r"\s*([^<]+?)\s*</\1>", chunk, re.I):
            raw = texture.group(2).strip()
            if posixpath.splitext(raw.replace("\\", "/"))[1].lower() in (
                    IMAGE_EXTS | {".psd"}) and not prp_fields.texture_switched_off(
                        texture.group(1), field):
                texture_refs.append((texture.group(1), raw, ""))
        records.append({
            "name": cfg_field(chunk, "Name") or "",
            "shader": shader_number,
            "effect_class": effect_class,
            "enabled": field("DIFFUSE_ENABLED") or None,
            "diffuse": diff.group(1).strip() if diff else "",
            "color": color,
            "emissive": glow_color(chunk, schema, defaults),
            "dye_mask_enabled": dye_enabled,
            "dye_mask": dye_mask,
            "multi_dye_palette": multi_dye_palette,
            # MULTI_DYE_CHANNEL_COUNT: how many mask channels (palette rows)
            # take colour; a 1-channel skin left its G channel undyed, and
            # reading row 2 there painted a body in the hair colour.
            "multi_dye_channels": _channel_count(cfg_field(chunk, "MULTI_DYE_CHANNEL_COUNT")),
            "splat": splat_record(chunk, schema),
            "alpha_fade": alpha_fade_record(chunk, schema),
            "parallax": parallax_record(chunk, schema),
            "window_interior": window_interior_117.record(field),
            "vertex_animation": vertex_animation_117.record(field),
            "uv_transform": uv_transform_record(field),
            "tex_scroll": tex_scroll_speed(field("cTexScrollSpeed")),
            # 117 model_pbr.fxh:197: a double-sided part turns its normal
            # on the back face only when this is set.
            "flip_back_normal": field("cFlipBackFaceNormal").strip().lower(),
            "water": water_record(chunk, schema),
            "wind_ripple": wind_ripple,
            "cloth_ripple": cloth_ripple,
            # Wind [ModelPlant] / RiverPlant: 117 vegetation sway (plant_wind_117).
            "model_plant": plant_wind_117.cfg_record(
                chunk, cfg_field, schema=schema),
            "opacity": field("cOpacity") or None,
            # model_glass.fx cGlassReflectivity (F0 of GlassFresnel; declared
            # in the shipped material schema).
            "glass_reflectivity": (field("cGlassReflectivity") or None),
            # model_common.fxh:532 / cloth.fx:644,659: gloss is scaled by
            # cGlossinessFactor for shaders that do not define
            # DISABLE_GLOSS_FACTOR (cloth/cutout/glass/...); model_pbr ignores it.
            "gloss_factor": (field("cGlossinessFactor") or None),
            # Material reader 0x141ec99b0 flag (material+0x70 bit 5).
            "disable_revive_distance": (
                field("DisableReviveDistance").strip() == "1"),
            # [TerrainDecal]: alpha = diffuse.a * this (schema default when
            # the CFG omits it).
            "diffuse_opacity": (field("cDiffuseOpacity") or None),
            "alpha_ref": (field("cAlphaRef") or None),
            "terrain_adaption": field("VERTEX_COLORED_TERRAIN_ADAPTION").strip(),
            "terrain_adapt": terrain_adapt.material_mode(field),
            # 117 ModelCommon.fxm / ModelPlant.fxm vertex-colour flags:
            # model_base.fxh:29-38 enables VSInModel.Color only under these.
            "local_pivots": field("VERTEX_COLORED_LOCAL_PIVOTS").strip() == "1",
            "cam_dep_alpha": field("ENABLE_CAM_DEPEND_ALPHA").strip() == "1",
            "plant_vertex_ao": field("PLANT_VERTEX_AO_ENABLED").strip() == "1",
            "material_blend": material_blend_enabled,
            "material_blend_normal": field("MATERIAL_BLEND_NORMAL_MAP_ENABLED").strip() == "1",
            "material_blend_modifier": material_blend_modifier,
            "second_diffuse": field("c2ndModelDiffTex").strip(),
            "second_normal": field("c2ndModelNormalTex").strip(),
            "height_map_enabled": height_map_enabled,
            "height_map": (field("cHeightMap").strip()
                           if height_map_enabled else ""),
            "wind_ripples_vertex_color": field("VERTEX_COLOR_WIND_RIPPLES_ENABLED").strip() == "1",
            # Portrait eyelashes/brows (ShaderID 12) set ALPHA_BLEND_ENABLED;
            # drawn opaque, their cards were dark sheets over the face.
            **({"alpha_mode": "BLEND"}
               if "1" in (field("ALPHA_BLEND_ENABLED").strip(),
                          field("FORCE_ALPHA_BLEND").strip())
               else {}),
            # DOUBLE_SIDED cloth/hair cards were back-face culled, so a
            # skirt or cape looked see-through from behind.
            **({"double_sided": True}
               if field("DOUBLE_SIDED").strip() == "1"
               else {}),
            "cutout": "1" in (field("CUT_OUT_TERRAIN"), field("CUT_OUT_WATER")),
            "cutout_terrain": field("CUT_OUT_TERRAIN").strip() == "1",
            "cutout_water": field("CUT_OUT_WATER").strip() == "1",
            "vertex_format": cfg_field(chunk, "VertexFormat") or "",
            "texture_references": tuple(texture_refs),
            "cloth_sim": cloth_sim,
        })

    lod_mapping = (
        material_lod_indices(chunk_text, rdm_path)
        if chunk_text is not text else None)
    if lod_mapping is not None:
        level, cfg_indices = lod_mapping
        if cfg_indices is None:
            _dbg("materials", "MaterialLODInfos map unavailable",
                 rdm=rdm_path, lod=level,
                 cfg_materials=len(records))
        elif cfg_indices:
            invalid = [
                index for index in cfg_indices
                if index < 0 or index >= len(records)
            ]
            if invalid:
                _dbg("materials", "MaterialLODInfos map rejected",
                     rdm=rdm_path, lod=level,
                     cfg_materials=len(records), invalid_indices=invalid)
            else:
                source_records = records
                records = []
                for rdm_index, cfg_index in enumerate(cfg_indices):
                    record = dict(source_records[cfg_index])
                    record["rdm_material_index"] = rdm_index
                    record["cfg_material_index"] = cfg_index
                    record["material_lod"] = level
                    records.append(record)
                if cfg_indices != list(range(len(source_records))):
                    _dbg(
                        "materials", "MaterialLODInfos applied",
                        rdm=rdm_path, lod=level,
                        rdm_to_cfg=cfg_indices,
                        cfg_materials=len(source_records),
                        rdm_materials=len(records))
    return records


def diffuses_from_cfg(text, rdm_path=""):
    """Diffuse texture per <MATERIAL> in order; "" where the material samples none."""
    return ["" if rec["enabled"] == "0" else rec["diffuse"]
            for rec in material_records(text, rdm_path)]


def cfg_mentions_rdm(cfg_key, text, rdm_path):
    """True when a CFG names this RDM, its FBX twin, or another LOD of it."""
    leaf = posixpath.basename(rdm_path).lower()
    stem = leaf.rsplit(".", 1)[0]
    nolod = re.sub(r"_lod\d+$", "", stem)
    low = text.lower()
    return (leaf in low
            or (stem + ".fbx") in low
            or (nolod + ".fbx") in low
            or (nolod + ".rdm") in low
            or (nolod + "_lod0") in low
            or re.search(re.escape(nolod) + r"_lod\d+\.rdm", low) is not None)


def expand_anno_xml_closers(text):
    """Expand Anno's shorthand </> closers so PRP material fields can be parsed."""
    token_pattern = re.compile(r"</>|<(/?)([A-Za-z_][\w.:-]*)([^>]*)>")
    stack = []
    output = []
    cursor = 0
    for match in token_pattern.finditer(text):
        output.append(text[cursor:match.start()])
        token = match.group(0)
        if token == "</>":
            if not stack:
                return text
            output.append(f"</{stack.pop()}>")
        else:
            output.append(token)
            name = match.group(2)
            suffix = match.group(3) or ""
            if match.group(1):
                if stack and stack[-1].lower() == name.lower():
                    stack.pop()
            elif not suffix.rstrip().endswith("/"):
                stack.append(name)
        cursor = match.end()
    output.append(text[cursor:])
    return "".join(output)


_ANIMATION_DEFAULT_CACHE = {}


def _animation_defaults():
    """ANIMATION reset defaults read from the running game's exe.

    The engine reset (Anno 1800 0x141c8ba20, Anno 117 0x14f321df0) sets
    LoopCount 0 and Scale 1.0; the values are read through engine_runtime and
    are None when the executable cannot be read (NF-ENGINE-CONSTANT), never a
    typed fallback.
    """
    try:
        import engine_runtime
        import shader_sources
        game = shader_sources.current_game() or "1800"
        key = game
        if key not in _ANIMATION_DEFAULT_CACHE:
            _ANIMATION_DEFAULT_CACHE[key] = engine_runtime.animation_reset_defaults(game)
        return _ANIMATION_DEFAULT_CACHE[key]
    except Exception as exc:  # noqa: BLE001 - report, do not substitute
        _dbg("anim", "ANIMATION reset defaults unavailable", level="WARN",
             code="NF-ENGINE-CONSTANT", error=str(exc))
        return {}


def animation_entries(section_text):
    """``(leaf, raw path, scale, loop count)`` for every ANIMATION config."""
    defaults = _animation_defaults()
    return list(_animation_entries(section_text, defaults.get("scale"),
                                   defaults.get("loop_count")))


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def _animation_entries(section_text, default_scale, default_loops):
    """animation_entries as a tuple, with the engine's reset values for what an
    entry leaves out (None: NOT FOUND in the exe)."""
    entries = []
    for entry in config_blocks(section_text, "ANIMATION"):
        # An empty <FileName></FileName> still holds its slot: AnimationID
        # indexes this list, so dropping it would make every later id play
        # its neighbour's clip (117 tiger.cfg: id 7 played sit_down).
        filename = re.search(r"<FileName>([^<]*)</FileName>", entry, re.I)
        raw = filename.group(1).strip() if filename else ""
        scale_match = re.search(r"<Scale>\s*([-0-9.eE]+)\s*</Scale>", entry, re.I)
        loops_match = re.search(r"<LoopCount>\s*(\d+)\s*</LoopCount>", entry, re.I)
        scale = loops = None
        if scale_match:
            try:
                scale = float(scale_match.group(1))
            except ValueError:
                scale = None
        if loops_match:
            loops = int(loops_match.group(1))
        if scale is None:
            scale = default_scale
            if scale is None:
                _dbg("anim", "ANIMATION Scale default not found; clip disabled",
                     level="WARN", code="NF-ANIMATION-DEFAULT", field="Scale", clip=raw)
        if loops is None:
            loops = default_loops
            if loops is None:
                _dbg("anim", "ANIMATION LoopCount default not found; clip disabled",
                     level="WARN", code="NF-ANIMATION-DEFAULT", field="LoopCount", clip=raw)
        # Engine clip_start 0x141dbc702 aborts only when Scale == 0; negative
        # values are valid clip speeds (117 ships 22 negative Scales).
        entries.append((posixpath.basename(raw.replace("\\", "/")).lower(),
                        raw, scale, loops))
    return tuple(entries)


@functools.lru_cache(maxsize=_KEPT_TEXTS)
def _animation_sections(text):
    """``(<Animations> text per MODEL or None, any MODEL has one, the first
    <Animations> of the whole CFG or None)``."""
    def of(block):
        found = re.search(r"<Animations>(.*?)</Animations>", block, re.S | re.I)
        return found.group(1) if found else None

    section = re.search(r"<Models>(.*?)</Models>", text, re.S | re.I)
    blocks = config_blocks(section.group(1), "MODEL") if section else []
    owned = any(re.search(r"<Animations>", block, re.I) for block in blocks)
    return tuple(of(block) for block in blocks), owned, of(text)


def cfg_model_animation_entries(text, model_index):
    """A model's own <Animations>, else the CFG-wide list (legacy layout)."""
    models, owned, shared = _animation_sections(text)
    if model_index is not None and 0 <= model_index < len(models):
        entries = animation_entries(models[model_index] or "")
        if entries:
            return entries
    # Clips belong to specific models (a worker's body); a tool or prop model
    # beside it (the hammer in its hand) has none and must not borrow the
    # body's clips.
    return [] if owned or shared is None else animation_entries(shared)


def cfg_sequences(text):
    """Every SEQUENCE of a CFG: id, speed, looping, length and clips.

    Clip times are seconds on the sequence's clock (the CFG stores ms);
    the length is the end of its last track element, as the engine's.
    """
    return list(map(_sequence_copy, _parsed_sequences(text)))


def sequence_of(text, sequence_id):
    """The SEQUENCE *sequence_id* of a CFG as cfg_sequences has it, None without one."""
    return next((_sequence_copy(sequence) for sequence in _parsed_sequences(text)
                 if sequence["id"] == sequence_id), None)


@functools.lru_cache(maxsize=_KEPT_TEXTS)
def started_particles(text):
    """The numbers of the ``<Particles>`` entries that some SEQUENCE of a CFG starts."""
    return frozenset(clip["particle"] for sequence in _parsed_sequences(text)
                     for clip in sequence["particles"])


def _sequence_copy(sequence):
    return {key: [dict(item) for item in value] if isinstance(value, list) else value
            for key, value in sequence.items()}


@functools.lru_cache(maxsize=_KEPT_TEXTS)
def _parsed_sequences(text):
    """cfg_sequences, shared by every caller: never hand it out uncopied."""
    section = re.search(r"<Sequences>(.*?)</Sequences>", text, re.S | re.I)
    if not section:
        return []

    def number(node, tag, default=0.0):
        match = re.search(rf"<{tag}>\s*([-0-9.eE]+)\s*</{tag}>", node, re.I)
        try:
            return float(match.group(1)) if match else default
        except ValueError:
            return default

    def flag(node, tag, default=False):
        match = re.search(rf"<{tag}>\s*(\w+)\s*</{tag}>", node, re.I)
        if not match:
            return default
        return match.group(1).strip().lower() in ("1", "true", "yes")

    sequences = []
    for node in config_blocks(section.group(1), "SEQUENCE"):
        clips = []
        particles = []
        sounds = []
        ends = []
        conditions = 0
        windows = []
        for element in re.finditer(r"<TrackElement>(.*?)</TrackElement>",
                                   node, re.S | re.I):
            body = element.group(1)
            ends.append(number(body, "EndTime", 0.0) / 1000.0)
            if re.search(r"<Type>\s*1\s*</Type>", body):
                # A particle element runs the CFG's <Particles> entry
                # ParticleID while it lasts (anno-editor Play::Particle).
                particle = re.search(r"<ParticleID>\s*(\d+)\s*</ParticleID>", body, re.I)
                particles.append({"particle": int(particle.group(1)) if particle else 0,
                                  "start": number(body, "StartTime", 0.0) / 1000.0,
                                  "end": number(body, "EndTime", 0.0) / 1000.0})
                continue
            if re.search(r"<Type>\s*3\s*</Type>", body):
                # A sound element starts the Audio asset GUID at StartTime
                # (anno-editor formats/src/model.rs Play::Sound); Looped
                # keeps it running until the sequence stops.
                guid = re.search(r"<GUID>\s*(\d+)\s*</GUID>", body, re.I)
                looped = re.search(r"<Looped>\s*(\d+)\s*</Looped>", body, re.I)
                if guid:
                    sounds.append({"guid": int(guid.group(1)),
                                   "looped": bool(looped) and looped.group(1) != "0",
                                   "start": number(body, "StartTime", 0.0) / 1000.0,
                                   "end": number(body, "EndTime", 0.0) / 1000.0})
                continue
            if re.search(r"<Type>\s*2\s*</Type>", body):
                # A condition element raises bits while it runs; part
                # visibility (VISIBILITY_/COLOR_TRANSFORM) listens to them.
                raised = re.search(r"<Condition>\s*(\d+)\s*</Condition>", body, re.I)
                if raised:
                    conditions |= int(raised.group(1))
                    windows.append({"bits": int(raised.group(1)),
                                    "start": number(body, "StartTime", 0.0) / 1000.0,
                                    "end": number(body, "EndTime", 0.0) / 1000.0})
            model = re.search(r"<ModelID>\s*(\d+)\s*</ModelID>", body, re.I)
            animation = re.search(r"<AnimationID>\s*(\d+)\s*</AnimationID>", body, re.I)
            if not model or not animation:
                continue
            clips.append({"model": int(model.group(1)),
                          "animation": int(animation.group(1)),
                          "start": number(body, "StartTime", 0.0) / 1000.0,
                          "end": number(body, "EndTime", 0.0) / 1000.0})
        # Engine finalize 0x141cc9800: events ordered by StartTime; type-0
        # clips chain +0x18 = max(own StartTime, previous EndTime) per ModelID.
        clips.sort(key=lambda clip: clip["start"])
        previous_clip = {}
        for clip in clips:
            previous = previous_clip.get(clip["model"])
            clip["blend_end"] = (max(clip["start"], previous["end"])
                                 if previous is not None else clip["start"])
            previous_clip[clip["model"]] = clip
        # Ids and hashes pass a float's 24 bits: parse them as integers.
        ident = re.search(r"<SequenceID>\s*(-?\d+)", node, re.I)
        speed = number(node, "Speed", 1.0)
        sequences.append({"id": int(ident.group(1)) if ident else 0,
                          "speed": speed if speed > 0.0 else 1.0,
                          # Reset 0x141cc8210 default Looped = 1.
                          "looped": flag(node, "Looped", True),
                          "length": max(ends, default=0.0),
                          "clips": clips,
                          "particles": particles,
                          "sounds": sounds,
                          "disable_effects": flag(node, "DisableEffects"),
                          "conditions": conditions,
                          "condition_windows": windows})
    return sequences


def drives_something(sequence, animated):
    """True when *sequence* moves one of the *animated* models or runs an
    effect, a sound or a state: what a viewer pick of it can change."""
    return (any(clip["model"] in animated for clip in sequence["clips"])
            or bool(sequence["particles"] or sequence["sounds"] or sequence["conditions"]))


def condition_changes(sequence):
    """True when *sequence* raises different bits at different times."""
    return bool(toggled_bits(sequence))


@functools.lru_cache(maxsize=_KEPT_TEXTS)
def cfg_model_count(text):
    section = cfg_section(text, "Models")
    if section is None:
        return 0
    return len(re.findall(r"<ConfigType>\s*MODEL\s*</ConfigType>", section, re.I))


def cfg_default_plays(text: str, sequence_id: int | None = None, *, log: bool = True):
    """What a CFG plays by default, as the game shows it on the island.

    ``sequence_id`` (the viewer's sequence picker) plays that sequence
    instead, when this CFG has it and it moves one of its models; a CFG
    without it keeps its default, as a child object without that state.

    One sequence drives every model: a looped work sequence that moves an
    animated model (``is_work_sequence``; the viewer shows buildings
    working), else such an idle (``IDLE_SEQUENCES``), else the first such
    looped sequence. With none, the first animated model plays its first
    animation alone, looped (``island/motion.rs`` ``default_plays``).
    Returns ``(sequence or None, {model_index: entries})``.
    """
    chosen, entries, said = _default_plays(text, sequence_id)
    if log and said:
        _dbg("anim", *said[0], **said[1])
    return (chosen and _sequence_copy(chosen),
            {index: list(found) for index, found in entries.items()})


@functools.lru_cache(maxsize=_KEPT_TEXTS)
def _default_plays(text, sequence_id):
    """cfg_default_plays, and what to log of it. A crowd asks for each of its few
    CFGs thousands of times; every caller shares the answer: never hand it out
    uncopied."""
    count = max(cfg_model_count(text), 1)
    entries = {index: cfg_model_animation_entries(text, index)
               for index in range(count)}
    animated = {index for index, found in entries.items() if found}
    if not animated:
        return None, entries, None

    def plays(sequence):
        return any(clip["model"] in animated
                   and clip["animation"] < len(entries[clip["model"]])
                   for clip in sequence["clips"])

    if sequence_id is not None:
        picked = next((sequence for sequence in _parsed_sequences(text)
                       if sequence["id"] == sequence_id and plays(sequence)), None)
        if picked is not None:
            return picked, entries, (("picked sequence",), {
                "models": count, "sequence": sequence_id,
                "length": round(picked["length"], 3), "looped": picked["looped"]})
    looped = [sequence for sequence in _parsed_sequences(text)
              if sequence["looped"] and plays(sequence)]
    chosen = next((sequence for sequence in looped if is_work_sequence(sequence["id"])), None)
    for ident in () if chosen else IDLE_SEQUENCES:
        chosen = next((sequence for sequence in looped if sequence["id"] == ident), None)
        if chosen is not None:
            break
    if chosen is None and looped:
        chosen = looped[0]
    return chosen, entries, (("default play",), {
        "models": count, "animated": sorted(animated), "sequences": len(looped),
        "chosen": chosen and chosen["id"],
        "reason": ("work" if chosen and is_work_sequence(chosen["id"])
                   else "idle" if chosen and chosen["id"] in IDLE_SEQUENCES
                   else "first looped" if chosen else "alone: first animated model"),
        "length": chosen and round(chosen["length"], 3),
        "speed": chosen and chosen["speed"]})


def playing_conditions(text: str, sequence_id: int | None = None):
    """``(sequence id, raised condition bits)`` of what the CFG plays.

    The sequence is the one ``cfg_default_plays`` picks; its bits are every
    condition it raises during its loop, so a part shown at any point of the
    default play is kept. ``(None, None)`` when no sequence plays: the
    engine then applies no VISIBILITY_TRANSFORM (anno-editor
    ``src/model/playback.rs``: conditions stay ``None`` for a still).
    """
    sequence = playing_sequence(text, sequence_id)
    if sequence is None:
        return None, None
    return sequence["id"], sequence.get("conditions", 0)


def playing_sequence(text: str, sequence_id: int | None = None):
    """The sequence dict playing_conditions reads (None when none plays),
    with the placed object's state (placed_state) in its conditions."""
    sequence, _entries = cfg_default_plays(text, sequence_id, log=False)
    if sequence is None:
        sequence = condition_sequence(text, sequence_id)
    return placed_state(sequence, text)


# The state bit every placed 1800 object carries: island placements store
# Mesh/Conditions 134217728 on all 29,124 that have it (docs
# ANNO1800-07-ISLAND-DOCUMENTS.md, IslandEditor ParticleGate state =
# Mesh/Conditions | the playing sequence's bits). Parts gated on it are the
# intact look; their twins on 0x10000000 / 0x2000000 (burned decals, rubble)
# are the ruin (autumn bonfire: smoke and decal 0x8000000, decal 0x10000000).
#
# Anno 1800 only. In 117 the same bits are ordinary sequence conditions: 0 of
# its building CFGs gate on 0x8000000 and 166 people do, each on an item its
# own sequence raises (residents: hand_broom_01 while they scrub a floor).
PLACED_CONDITIONS = 0x8000000


def placed_conditions():
    """The state bits a placed object carries in the current game."""
    return 0 if shader_sources.current_game() == "117" else PLACED_CONDITIONS


_STATE_GATED = re.compile(r"<Conditions?>\s*(\d+)\s*</Conditions?>", re.I)


def placed_state(sequence, text):
    """*sequence* with placed_conditions() raised for its whole loop.

    A CFG that plays nothing but gates a part on the placed state (or on its
    ruin twins 0x10000000 / 0x2000000) gets a still "placed state" sequence:
    the intact parts show and the ruin parts stay hidden, where before every
    variant was drawn at once ("always shows destroyed or burning": 233 1800
    CFGs). Others that play nothing stay None: every part is kept, as for a
    child CFG whose parent drives it.
    """
    if sequence is None:
        gated = {int(value) for value in _STATE_GATED.findall(text or "")}
        if not any(bits & (PLACED_CONDITIONS | 0x10000000 | 0x2000000) for bits in gated):
            return None
        sequence = {"id": -1, "speed": 1.0, "looped": True, "length": 0.0, "clips": [],
                    "particles": [], "disable_effects": False, "conditions": 0,
                    "condition_windows": [], "placed_only": True}
    placed = placed_conditions()
    if not placed:
        return sequence
    length = sequence.get("length", 0.0)
    return dict(sequence,
                conditions=sequence.get("conditions", 0) | placed,
                condition_windows=list(sequence.get("condition_windows", ()))
                + [{"bits": placed, "start": 0.0, "end": max(length, 0.0)}])


# The keys of a gate link that reach the viewer (package extras, lights, effects).
GATE_FIELDS = ("need", "color", "clock", "fade", "slice", "dayFade")


def gate_record(gate):
    """A gate as the plain data GateRun reads."""
    return {key: gate.get(key) for key in GATE_FIELDS}


def visibility_fade(config):
    """``{"mode", "time"}`` of a VISIBILITY_TRANSFORM that does not switch at
    once, else None (AnimationMode 0; see ShareRun)."""
    mode = condition_bits(cfg_field(config, "AnimationMode"))
    try:
        seconds = float(cfg_field(config, "AnimationTime") or 0.0)
    except ValueError:
        seconds = 0.0
    return {"mode": mode, "time": seconds} if mode and seconds > 0.0 else None


def day_slice(block):
    """TimeSlice of a block's DAYNIGHT_TRANSFORM, or None without one."""
    for config in transform_configs(block or ""):
        if (cfg_field(config, "ConfigType") or "").upper() == "DAYNIGHT_TRANSFORM":
            try:
                return int(cfg_field(config, "TimeSlice"))
            except (TypeError, ValueError):
                return None
    return None


def day_fade_time(block):
    """FadeTime of a block's DAYNIGHT_TRANSFORM in seconds. Every shipped one
    names it (both games); without one the part switches at once."""
    for config in transform_configs(block or ""):
        if (cfg_field(config, "ConfigType") or "").upper() == "DAYNIGHT_TRANSFORM":
            try:
                return max(0.0, float(cfg_field(config, "FadeTime")))
            except (TypeError, ValueError):
                return 0.0
    return 0.0


def day_slice_shown(time_slice, night):
    """Whether a DAYNIGHT_TRANSFORM slice shows: 0-2 hold the night, 3-5 the
    day, any other value always (Anno1800.exe 0x141c9c400, its switch on the
    config's byte +0x25; Anno117.exe 0x142325770). A daytime.Moment for
    *night* knows each slice's own hours, dawn and dusk too."""
    if hasattr(night, "shown"):
        return night.shown(time_slice)
    if time_slice is None or not 0 <= time_slice <= 5:
        return True
    return (time_slice <= 2) == bool(night)


def day_night_gate(block):
    """A gate link for an entry that shows by day or by night only, or None.

    1800 and 117 ship some models twice, one for each half of the day (the
    priests of 117 priest_group_vulcan_01, 1800 fountain water), and most 117
    fires with their smoke for the night alone."""
    time_slice = day_slice(block)
    if time_slice is None:
        return None
    return {"kind": "gate", "need": 0, "color": None, "clock": None,
            "fade": None, "slice": time_slice, "dayFade": day_fade_time(block)}


def condition_gate(block, sequence):
    """A ``{"kind": "gate"}`` rig link for an entry (MODEL, FILE, PROP,
    LIGHT) whose VISIBILITY_ or COLOR_TRANSFORM listens to bits *sequence*
    toggles, or None. ``need``: the VISIBILITY bits (0 for none);
    ``color``: ColorStates.as_dict() or None; ``clock``: what
    state_clock.state_at needs. Gates on bits the sequence never toggles stay with the static
    rules (model_hidden_reason): gameplay raises those (117 wall pieces)."""
    toggled = toggled_bits(sequence) if sequence else 0
    heard = _heard(block, toggled) if toggled else None
    if heard is None:
        return None
    need, states, fade = heard
    return {"kind": "gate", "need": need, "color": states and states.as_dict(),
            "fade": fade and dict(fade), "slice": None, "clock": state_clock.record(sequence)}


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def _heard(block, toggled):
    """``(need, ColorStates or None, visibility_fade)`` of the steps of *block* that
    listen to one of the bits *toggled*, None without one. Shared by every caller."""
    need, color, fade = 0, None, None
    for config in transform_configs(block):
        kind = (cfg_field(config, "ConfigType") or "").upper()
        if kind == "VISIBILITY_TRANSFORM":
            bits = condition_bits(cfg_field(config, "Conditions"))
            if bits & toggled:
                need, fade = bits, visibility_fade(config)
        elif kind == "COLOR_TRANSFORM":
            states = color_states(config)
            if states.listens & toggled:
                color = states
    return None if not need and color is None else (need, color, fade)


class ShareRun:
    """How much of an entry its VISIBILITY_TRANSFORM shows, 0 to 1.

    Anno1800.exe 0x141ccb080: the share moves to 1 while a needed bit is up and
    to 0 while none is, over AnimationTime. AnimationMode 1 multiplies the
    alpha by it, 2 the scale by its square (at least 0.01, 0x14550d4bc). An
    entry not drawn the frame before starts at its end, so nothing fades in
    when an object appears. 117 also has mode 4, only on bits gameplay raises
    (fashion_tunics), which no viewer sequence does: not decoded."""

    MODE_ALPHA, MODE_SCALE = 1, 2

    def __init__(self, fade):
        self.mode, self.time = fade["mode"], fade["time"]
        self.share = self.last = None

    def step(self, raised, seconds):
        target = 1.0 if raised else 0.0
        if self.share is None or seconds < self.last:
            self.share = target
        else:
            move = (seconds - self.last) / self.time
            self.share = (min(1.0, self.share + move) if raised
                          else max(0.0, self.share - move))
        self.last = seconds
        return self.share

    @property
    def alpha(self):
        return self.share if self.mode == self.MODE_ALPHA else float(self.share > 0.0)

    @property
    def scale(self):
        return max(self.share ** 2, 0.01) if self.mode == self.MODE_SCALE else 1.0


class GateRun:
    """Whether a gated entry shows, *seconds* of the viewer into its clock.

    VISIBILITY needs one of its bits up and can fade (ShareRun);
    COLOR_TRANSFORM steps a ColorRun; DAYNIGHT shows by day or by night and
    fades between them (day_fade). Lights, effects, decals and 117's meshes
    fade by ``alpha`` (CompositeRig.fading_slots). An 1800 mesh is not half
    drawn: it shows while that is above 0.5. Toggled
    colour gates on meshes, props, files and lights step alpha between 0 and 1,
    all but 4 in 1800 factory_04 that change colour (scan 2026-12-10,
    game-data-scan.md)."""

    def __init__(self, gate):
        self.gate = gate
        self.states = ColorStates.from_dict(gate["color"]) if gate.get("color") else None
        self.run = None
        self.last = 0.0
        self.share = ShareRun(gate["fade"]) if gate.get("fade") else None
        self.day = (None if gate.get("slice") is None
                    else day_fade.DayRun(gate.get("dayFade")))

    def alpha(self, seconds, night=False):
        """0..1: how far the entry shows now."""
        gate = self.gate
        day = (1.0 if self.day is None
               else self.day.step(day_slice_shown(gate["slice"], night)))
        if day <= 0.0 or not gate.get("clock"):
            return day
        raised = state_clock.state_at(gate["clock"], seconds)
        need = gate.get("need")
        share = day
        if self.share is not None:
            self.share.step(raised & need, seconds)
            share *= self.share.alpha
        elif need and not raised & need:
            share = 0.0
        if share <= 0.0 or self.states is None:
            return share
        if self.run is None or seconds < self.last:
            self.run, self.last = ColorRun(self.states, raised), seconds
        alpha = self.run.step(self.states, raised, seconds - self.last)[3]
        self.last = seconds
        return alpha * share

    def shown(self, seconds, night=False):
        return self.alpha(seconds, night) > 0.5


def condition_sequence(text, sequence_id=None):
    """The sequence the game runs when none moves a model, for its condition
    tracks (they gate VISIBILITY_/COLOR_TRANSFORMs), or None for a still.

    Among sequences that raise bits: the picked one, else the work sequence
    (the viewer shows buildings working, as cfg_default_plays does for one
    that moves a model; 1800 oil well heavy_10_module_01: 3000 raises 65536
    for its drill, dust and sparks; factory_01: 3000 raises 64 and fades its
    chimney smoke in, its idle 1000 raises 32 and keeps it clear), else an
    idle, else sequence 0, the default an object plays (1800 gas pump
    production_colony03_06_module_01: 0 raises 32, which fades its flame in;
    ANNO1800-ANIMATION-SELECTION.md 3.3, fishing boat
    CurrentSequenceId 0). Pearls Coast Building (coastal_colony01_01): 1000
    raises 32, 3000 raises 64; its burned rubble decals need 0x2000000.

    With none of those raising anything, the same pick among the rest: it
    plays and raises 0, so a part gated on a bit stays hidden (anno-editor
    playback.rs: conditions are None only for a still). 1800 Harbor main 01
    plays 0, which raises nothing; its burned rubble decals (0x2000000, the
    ruin state) were drawn over the intact harbor. Not any other looped one:
    117 ship modules have only state sequences (16804353 raises 32768) that
    fade the whole hull out.
    """
    every = cfg_sequences(text)
    raising = [sequence for sequence in every if sequence.get("conditions")]
    by_id = {sequence["id"]: sequence for sequence in every}
    if sequence_id in by_id:
        return by_id[sequence_id]
    return _default_state(raising) or _default_state(every)


def _default_state(sequences):
    """The work, else idle, else 0 sequence among *sequences*, or None."""
    work = next((sequence for sequence in sequences if is_work_sequence(sequence["id"])), None)
    if work is not None:
        return work
    by_id = {sequence["id"]: sequence for sequence in sequences}
    idle = next((by_id[ident] for ident in IDLE_SEQUENCES if ident in by_id), None)
    return idle if idle is not None else by_id.get(0)


def condition_bits(value):
    """Condition bits from a CFG field; 0 when absent or not an integer."""
    try:
        return int(value or 0)
    except ValueError:
        return 0


def transform_configs(block):
    """The ``*_TRANSFORM`` configs of one MODEL block's ``<Transformer>``."""
    return list(_transform_configs(block))


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def _transform_configs(block):
    """transform_configs as a tuple, shared by every caller."""
    transformer = re.search(r"<Transformer>(.*?)</Transformer>", block, re.S | re.I)
    if not transformer:
        return ()
    return tuple(part for part in config_blocks(transformer.group(1))
                 if re.search(r"<ConfigType>\s*\w+_TRANSFORM\s*</ConfigType>", part, re.I))


def sequence_models(text, sequence_ids):
    """MODEL indexes the CFG's sequences *sequence_ids* put a clip on.

    An inhabitant CFG lists every prop its person can hold (protest sign,
    fishing rod, buckets, rolling pin) as MODELs; a prop shows only in the
    sequences that animate it (residence_tier03_normal_f_01: protest_sign_01
    is clipped by the protest sequences alone). Empty when none of the ids
    is a sequence of this CFG.
    """
    wanted = set(sequence_ids)
    return {clip["model"] for sequence in _parsed_sequences(text)
            if sequence["id"] in wanted for clip in sequence["clips"]}


SEQUENCE_IDS = "<SequenceIDs>"


def parse_sequence_ids(assets_xml_text):
    """``{name: CFG SequenceID}`` from 1800 assets.xml ``<SequenceIDs>``.

    The engine keeps a SequenceType enum (Anno1800.exe name table
    0x1452c4020) and turns it into a CFG SequenceID through a runtime table
    (``[0x1462da328] + 0xea0 + type * 4``, read by
    CActionStartObjectSequence::OnExecute 0x141543ee4) that this
    assets.xml block fills: ``<idle01>1000</idle01>`` ... (idle05 is 1003,
    riotspecial01 5350, work11 3020). Names are lower-cased.
    """
    block = re.search(SEQUENCE_IDS + r"(.*?)</SequenceIDs>", assets_xml_text or "", re.S)
    if not block:
        return {}
    return {name.lower(): int(value) for name, value in
            re.findall(r"<(\w+)>\s*(-?\d+)\s*</\1>", block.group(1))}


def sequence_type_id(name, table):
    """CFG SequenceID of a SequenceType name (asset Mesh/DefaultSequence)
    in *table* (parse_sequence_ids), or None for "default" (0), empty or
    unknown names."""
    wanted = (table or {}).get((name or "").strip().lower())
    return wanted if wanted else None


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def visibility_need(block):
    """The condition bits a block's VISIBILITY_TRANSFORM waits for (0 for none)."""
    for config in transform_configs(block or ""):
        if (cfg_field(config, "ConfigType") or "").upper() == "VISIBILITY_TRANSFORM":
            return condition_bits(cfg_field(config, "Conditions"))
    return 0


def fallback_state(needs):
    """The one condition bit to raise when every part of a package waits on
    gameplay bits: the lowest bit any part needs, or 0 for none.

    117 wall towers gate their state that way (roman_tower_02: intact tower,
    flag and crane platform need 32; torches 32|64 or 32|64|128; the three
    die_02 wreck stages 64, 128 and 256 alone), so the lowest bit is the
    intact look and the wrecks stay hidden.
    """
    return min((bits & -bits for bits in needs if bits > 0), default=0)


def idle_state(text, game):
    """The state a CFG that plays no sequence is shown in: fallback_state over
    all its entries, 0 for none.

    Anno 117 only: its walls and ornaments play nothing but gate their intact
    look (32) and their wreck stages (64, 128, 256) on gameplay bits. In 1800
    such a CFG is a still whose entries all show (placed_state has its rule).
    """
    if str(game) != "117":
        return 0
    return fallback_state(visibility_need(entry) for entry in
                          re.findall(r"<Transformer>.*?</Transformer>", text, re.S))


def standing_state(text, sequence, game):
    """The state a CFG stands in beside what *sequence* raises, 0 for none.

    Anno 117 only. A CFG that plays nothing: idle_state. One whose sequence
    shows none of its MODELs waits on gameplay as well: the governor's villas
    (governors_villa_02.cfg and its Hall of Fame skins) loop 100691457, which
    raises nothing, while every model needs 32 or a wreck stage (64, 128, 256).
    Judged on the models alone: the villa's ground decal needs no bit.
    """
    if sequence is None:
        return idle_state(text, game)
    if str(game) != "117":
        return 0
    needs = [visibility_need(block)
             for block in config_blocks(cfg_section(text, "Models") or "", "MODEL")]
    raised = sequence.get("conditions", 0)
    if not needs or any(not need or need & raised for need in needs):
        return 0
    return fallback_state(needs)


def static_hidden_reason(block, sequence):
    """Why *sequence* (None: none plays) keeps an entry off for good, or "".
    An entry its timeline shows and hides has a condition_gate instead."""
    if condition_gate(block, sequence) is not None:
        return ""
    return model_hidden_reason(block, sequence and sequence["id"],
                               sequence and sequence.get("conditions", 0))


def _color_alpha(config, raised):
    """Steady alpha a COLOR_TRANSFORM gives under *raised* bits."""
    return color_state(config, raised)[3]


def color_state(config, raised):
    """Steady RGBA a COLOR_TRANSFORM gives under *raised* bits.

    Mirrors anno-editor ``ColorStates::pick``: bits the transform does not
    listen to count as none; the first state sharing a raised bit wins,
    with none raised the first state needing none; with no state fitting,
    ``StartInvisible`` keeps the entry clear.
    """
    states = color_states(config)
    return states.target(states.pick(raised))[0] if states.states else (
        (1.0, 1.0, 1.0, 0.0 if states.start_invisible else 1.0))


class ColorStates:
    """A parsed COLOR_TRANSFORM: the bits it listens to, whether it starts
    clear, and its states ``(rgba, blend seconds, condition)``
    (anno-editor formats/src/model.rs ``ColorStates``)."""

    def __init__(self, listens, start_invisible, states):
        self.listens = listens
        self.start_invisible = start_invisible
        self.states = states

    def pick(self, raised):
        """Index of the state *raised* picks, or None (see color_state)."""
        bits = raised or 0
        if not bits & self.listens:
            bits = 0
        for index, (_color, _time, need) in enumerate(self.states):
            if (bits & need) or (bits == 0 and need == 0):
                return index
        return None

    def target(self, index):
        """``(rgba, blend seconds)`` toward state *index*; with none picked
        a start-invisible entry stays clear, another heads to white in 1 s."""
        if index is not None:
            color, seconds, _need = self.states[index]
            return color, seconds
        if self.start_invisible:
            return (1.0, 1.0, 1.0, 0.0), 0.0
        return (1.0, 1.0, 1.0, 1.0), 1.0

    def as_dict(self):
        """Plain data for a package record (JSON); from_dict reads it back."""
        return {"listens": self.listens, "startInvisible": self.start_invisible,
                "states": [[list(color), seconds, need] for color, seconds, need in self.states]}

    @classmethod
    def from_dict(cls, data):
        return cls(int(data.get("listens", 0)), bool(data.get("startInvisible")),
                   [(tuple(color), float(seconds), int(need))
                    for color, seconds, need in data.get("states", ())])


def color_states(config):
    """ColorStates of one COLOR_TRANSFORM config."""
    states = []
    for state in re.findall(r"<State>(.*?)</State>", config, re.S | re.I):
        color = tuple(_float_or_one(cfg_field(state, f"Color.{channel}")) for channel in "rgba")
        try:
            seconds = max(float(cfg_field(state, "Time") or 0.0), 0.0)
        except ValueError:
            seconds = 0.0
        states.append((color, seconds, condition_bits(cfg_field(state, "Condition"))))
    return ColorStates(condition_bits(cfg_field(config, "Conditions")),
                       cfg_field(config, "StartInvisible") == "1", states)


class ColorRun:
    """A running COLOR_TRANSFORM (anno-editor ``ColorRun``): the colour now,
    the picked state and time spent blending toward it. The game blends in
    a straight line and arrives after the state's Time."""

    def __init__(self, states, raised):
        self.state = states.pick(raised)
        self.color = ((1.0, 1.0, 1.0, 0.0) if states.start_invisible
                      else states.target(self.state)[0])
        self.elapsed = 0.0

    def step(self, states, raised, dt, snap=False):
        """Blend *dt* seconds toward the state *raised* picks; a new pick
        restarts the blend; *snap* jumps there (paused or scrubbed)."""
        pick = states.pick(raised)
        if pick != self.state:
            self.state, self.elapsed = pick, 0.0
        target, seconds = states.target(pick)
        if snap or seconds <= self.elapsed + dt:
            self.color = tuple(target)
            self.elapsed = max(self.elapsed, seconds)
        else:
            share = dt / (seconds - self.elapsed)
            self.color = tuple(a + (b - a) * share for a, b in zip(self.color, target))
            self.elapsed += dt
        return self.color


def _float_or_one(value):
    try:
        return float(value) if value else 1.0
    except ValueError:
        return 1.0


def model_hidden_reason(block, sequence_id, raised):
    """Why the engine does not draw this MODEL block under the playing
    sequence, or "" when it is drawn.

    A VISIBILITY_TRANSFORM shows its part only while the playing sequence
    raises one of its bits; a COLOR_TRANSFORM state with alpha 0 fades it
    out (the 1800 airship's two destruction hulls, shown only by its
    destruction sequence). ``raised`` None means no sequence plays.
    """
    for config in transform_configs(block):
        kind = (cfg_field(config, "ConfigType") or "").upper()
        if kind == "VISIBILITY_TRANSFORM" and raised is not None:
            need = condition_bits(cfg_field(config, "Conditions"))
            if need and not raised & need:
                return (f"VISIBILITY_TRANSFORM needs conditions {need}; "
                        f"sequence {sequence_id} raises {raised}")
        elif kind == "COLOR_TRANSFORM" and _color_alpha(config, raised) <= 0.0:
            return (f"COLOR_TRANSFORM alpha 0 under "
                    + (f"sequence {sequence_id} (conditions {raised})"
                       if raised is not None else "no playing sequence"))
    return ""


# The damage the viewer shows objects at: none, as the game builds them
# (anno-editor src/model/playback.rs DAMAGE). The engine's scale is 0..255.
UNDAMAGED = 0.0
UNDAMAGED_HIDES = "DAMAGE_TRANSFORM does not show it on an undamaged object"


def damage_scale(block, damage=UNDAMAGED):
    """The scale an entry's DAMAGE_TRANSFORM gives it at *damage*, or None
    without one. Below ``StartDamage`` the step fails and the entry is not
    drawn, whatever its ``StartScale`` (0.0 here); from there the scale moves
    from ``StartScale`` to ``EndScale`` at ``EndDamage``.

    PROVEN in each game: Anno1800.exe 0x141c9bfe0 (switch-off 0x141cca4a0),
    installed Anno117.exe 0x1423272a0 (analysed copy 0x142326170, switch-off
    0x1424d8420). A damaged object also fades the entry out when it is
    repaired; the viewer's objects never change their damage."""
    for config in transform_configs(block):
        if (cfg_field(config, "ConfigType") or "").upper() != "DAMAGE_TRANSFORM":
            continue

        def number(name, default):
            try:
                return float(cfg_field(config, name))
            except (TypeError, ValueError):
                return default

        start, end = number("StartDamage", 0.0), number("EndDamage", 255.0)
        low, high = number("StartScale", 1.0), number("EndScale", 1.0)
        if damage < start:
            return 0.0
        progress = min((damage - start) / (end - start), 1.0) if end > start else 1.0
        return low + (high - low) * progress
    return None


def damage_hidden_reason(block):
    """Why an undamaged object does not show this entry ("" when it does)."""
    scale = damage_scale(block)
    if scale is None or scale > 0.0:
        return ""
    return UNDAMAGED_HIDES


_DEATH_CLIP_RE = re.compile(
    r"(?:^|[_\W])(die|death|sink|sunk|wreck|collapse|ruin)(?:[_\W]|$)", re.I)


def cfg_default_animation(text: str, model_index: int, sequence_id: int | None = None):
    """Clip path and engine timing the CFG's default play gives one model.

    Returns ``(raw_path, timing)``; ``timing["clips"]`` lists every clip
    the sequence plays on this model, in seconds on the sequence clock,
    with the animation's ``scale`` (it plays that many times slower) and
    ``loops`` (``LoopCount``: plays before it holds; 0 is forever in a
    looped sequence, once otherwise). ``("", {})`` when the default play
    leaves this model still, as the game does.
    """
    sequence, entries = cfg_default_plays(text, sequence_id)
    own = entries.get(model_index) or []
    if not own:
        return "", {}
    if sequence is None:
        first = min(index for index, found in entries.items() if found)
        if first != model_index:
            return "", {}
        leaf, raw, scale, loops = own[0]
        stem = posixpath.splitext(posixpath.basename(str(raw).replace("\\", "/")))[0]
        if _DEATH_CLIP_RE.search(stem):
            # Expected: the default play shows nothing, so the viewer should
            # too. Explicitly picking the sequence still plays the clip.
            _dbg("anim", "alone fallback skipped death/sink clip",
                 model=model_index, clip=raw, level="INFO")
            return "", {}
        clip = {"raw": raw, "start": 0.0, "end": 0.0, "scale": scale, "loops": 0}
        return raw, {"alone": True, "looped": True, "speed": 1.0, "length": 0.0,
                     "scale": scale, "clips": [clip],
                     "live_pose": clip_pose.uses_live_pose(text)}
    clips = []
    for clip in sequence["clips"]:
        if clip["model"] != model_index or clip["animation"] >= len(own):
            continue
        _leaf, raw, scale, loops = own[clip["animation"]]
        clips.append({"raw": raw, "start": clip["start"], "end": clip["end"],
                      "blend_end": clip.get("blend_end", clip["start"]),
                      "scale": scale, "loops": loops})
    if not clips:
        return "", {}
    first = clips[0]
    return first["raw"], {
        "sequence": sequence["id"],
        "speed": sequence["speed"],
        "looped": sequence["looped"],
        "length": sequence["length"],
        "start": first["start"],
        "end": first["end"],
        "scale": first["scale"],
        "clips": clips,
        "live_pose": clip_pose.uses_live_pose(text),
    }
