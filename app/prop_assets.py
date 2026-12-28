"""Props (.prp): which meshes a prop places and the material each one uses.

Moved out of ``AssetBrowser``. The reader works on a ``PropSource``: the
entries plus the read / reference-resolution callables of whoever owns the
archive (the browser passes its own methods, so its caches and test doubles
apply unchanged).
"""
from __future__ import annotations

import os
import posixpath
import re
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from dataclasses import dataclass
from typing import Callable

import anno_rda_extract as core
import cfg_text
import prop_colors_1800
import prp_fields
import shader_sources
from external_tools import no_window_flags

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics, mirrors anno_asset_browser
    debug_tools = None


# PRP <Type>s always drawn with PREMULT_ALPHA_BLEND_STATES (prop_decal.fx).
# prop_decal_detail.fx is not one: it cuts out at cAlphaRef and only blends an
# instance that is fading.
ALPHA_BLENDED_PROP_TYPES = frozenset({"decal"})
# prop_simple_pbr.fx defines USE_ALPHA_REF unless FORCE_ALPHA_BLEND and calls
# AlphaTest(diffuse.a, ALPHA_REF); ALPHA_REF is read from the shipped 1800
# model_materials.fxh by shader_sources.alpha_ref_value (no typed value).
# anno-editor model.rs parse_prop: Plant and Grass default to Cutout(0.5)
# when the material has no explicit cAlphaRef (leaf/detail cards).
ALPHA_CUTOUT_DEFAULT_PROP_TYPES = frozenset({"plant", "grass"})

def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


def _dbg_exception(tag, exc, **fields):
    if debug_tools is not None:
        debug_tools.exception(tag, (type(exc), exc, exc.__traceback__), **fields)
    else:
        _dbg(tag, "exception", error=f"{type(exc).__name__}: {exc}", **fields)


DIFFUSE_FIELDS = ("cPropDiffuseTex", "cModelDiffTex", "cClothDiffTex")
DYE_MASK_FIELDS = ("cDyeMask", "cClothDyeMask", "cModelDyeMask")
FILEDB_TIMEOUT = 60  # seconds for one FileDBReader fctohex run
_OFF = ("0", "false", "no")


@dataclass
class PropSource:
    """What reading a prop needs from the archive's owner."""

    entries: dict
    read_bytes: Callable  # (archive, entry) -> bytes
    pick_ref: Callable  # (target, ext, with_confidence=False) -> path or (path, reason)
    resolve_refs: Callable  # (cfg path, raw references) -> resolved paths ("" when missing)
    filedb: str = ""  # FileDBReader executable, "" when not installed
    trace_id: str = ""
    schema: object = None          # 1800 MaterialSchema (effect templates)
    effect_for: object = None      # prop_type -> shipped effect path callable


# --- material fields ---

def _text_value(node, name):
    value = node.findtext(name)
    return value.strip() if value is not None else ""


def _number_value(node, name):
    raw_value = _text_value(node, name)
    if not raw_value:
        return None
    try:
        return float(raw_value)
    except ValueError:
        return None


def _color(node, field, default):
    """``(r, g, b)`` of ``<field>.r/g/b``; missing channels get *default*; None when none is set."""
    values = tuple(_number_value(node, f"{field}.{channel}") for channel in "rgb")
    if not any(value is not None for value in values):
        return None
    return tuple(value if value is not None else default for value in values)


def _first_number(node, *names):
    for name in names:
        value = _number_value(node, name)
        if value is not None:
            return value
    return None


def _emissive_enabled(node, emissive):
    glow = _text_value(node, "GLOW_ENABLED").lower()
    if glow:
        return glow not in _OFF
    night_glow = _text_value(node, "NIGHT_GLOW_ENABLED").lower()
    if night_glow:
        return night_glow not in _OFF
    return emissive is not None and any(value > 0 for value in emissive)


def _is_blended_prop(prop_type):
    """True for PRP <Type>s whose shipped shader always alpha-blends."""
    return str(prop_type or "").strip().lower() in ALPHA_BLENDED_PROP_TYPES


def _alpha_settings(node):
    """``(alpha_cutoff, force_alpha_blend)`` of a PRP material."""
    alpha_cutoff = _number_value(node, "cAlphaRef")
    if alpha_cutoff is not None and not 0.0 <= alpha_cutoff <= 1.0:
        alpha_cutoff = None
    force_text = _text_value(node, "FORCE_ALPHA_BLEND")
    force_alpha_blend = force_text.lower() not in _OFF if force_text else False
    # Portrait eyelashes/brows (ShaderID 12) say ALPHA_BLEND_ENABLED=1;
    # drawn opaque their cards were dark sheets over the face.
    if _text_value(node, "ALPHA_BLEND_ENABLED") == "1":
        force_alpha_blend = True
    return alpha_cutoff, force_alpha_blend


def _dye_mask(node):
    """``(enabled, mask path)``; multi-dye materials do not use the single mask."""
    enabled = (_text_value(node, "DYE_MASK_ENABLED") == "1"
               and _text_value(node, "MULTI_DYE_ENABLED") != "1")
    if not enabled:
        return False, ""
    for name in DYE_MASK_FIELDS:
        value = _text_value(node, name)
        if value:
            return True, value
    return True, ""


def _wind_ripple(node):
    if _text_value(node, "WIND_RIPPLES_ENABLED") != "1":
        return None

    def wind_number(name, default):
        value = _number_value(node, name)
        return default if value is None else value

    return {
        "enabled": 1,
        "tiling": wind_number("cWindRippleTiling", 0.2),
        "speed": wind_number("cWindRippleSpeed", 1.0),
        "normal_intensity": wind_number("cWindRippleNormalIntensity", 0.2),
        "mesh_intensity": wind_number("cWindRippleMeshIntensity", 0.2),
        "texture": _text_value(node, "cWindRippleTex"),
    }


class _MergedMaterial:
    """Mapping-backed stand-in for a material node after the engine's merge."""

    def __init__(self, values):
        self.values = values

    def findtext(self, name):
        return self.values.get(name)


def _merge_engine_material(node, schema, effect_path):
    """Document material merged over its shipped effect template, or node."""
    if schema is None or not effect_path:
        return node
    template = (schema.effect_template(effect_path)
                if hasattr(schema, "effect_template") else None)
    if not template:
        return node
    document = {}
    for child in node:
        if len(child) == 0 and child.text and child.text.strip():
            document.setdefault(child.tag, child.text.strip())
    merged = {}
    for key, default in template.items():
        if key in document:
            merged[key] = document[key]
        elif default is not None:
            merged[key] = default
    for key, value in document.items():
        if key not in template and key not in merged:
            merged[key] = value
    return _MergedMaterial(merged)


def prop_material_records(prp_path, material_nodes, prop_type, vertex_format="", *,
                          resolve_refs, schema=None, effect_path=""):
    """Material records (the CFG record shape) for a prop's ``<Material>`` nodes.

    Returns ``(records, diffuse paths)``; *resolve_refs* turns the raw texture
    references into shipped paths.
    """
    records = []
    texture_suffixes = cfg_text.IMAGE_EXTS | {".psd"}
    for index, node in enumerate(material_nodes):
        source_fields = tuple(
            (child.tag, child.text.strip())
            for child in node
            if len(child) == 0 and child.text and child.text.strip())
        template = (schema.effect_template(effect_path)
                    if schema is not None and effect_path
                    and hasattr(schema, "effect_template") else None)
        node = _merge_engine_material(node, schema, effect_path)
        engine_settings = (tuple(sorted((str(k), str(v)) for k, v in node.values.items()))
                           if isinstance(node, _MergedMaterial) else source_fields)
        raw_diffuse = next((_text_value(node, name) for name in DIFFUSE_FIELDS
                            if _text_value(node, name)), "")
        emissive = _color(node, "cEmissiveColor", 0.0)
        alpha_cutoff, force_alpha_blend = _alpha_settings(node)
        prop_key = str(prop_type or "").strip().lower()
        if prop_key == "simplepbr" and not force_alpha_blend:
            # The shader tests against its shipped ALPHA_REF, not cAlphaRef.
            shader_alpha_ref = shader_sources.alpha_ref_value("1800")
            if shader_alpha_ref is not None:
                alpha_cutoff = shader_alpha_ref
            else:
                _dbg("props", "simplepbr ALPHA_REF NOT FOUND in shipped source",
                     code="NF-SHADER-DEFINE", prop=prp_path)
        elif prop_key in ALPHA_CUTOUT_DEFAULT_PROP_TYPES and alpha_cutoff is None:
            alpha_cutoff = 0.5
        double_sided_text = _text_value(node, "DOUBLE_SIDED")
        dye_enabled, dye_mask = _dye_mask(node)
        texture_sources = [
            (name, value) for name, value in source_fields
            if posixpath.splitext(value.replace("\\", "/"))[1].lower() in texture_suffixes
            and not prp_fields.texture_switched_off(
                name, lambda tag, source=node: _text_value(source, tag))]
        resolved_textures = resolve_refs(prp_path, [value for _name, value in texture_sources])
        texture_references = tuple(
            (name, value, resolved)
            for (name, value), resolved in zip(texture_sources, resolved_textures))
        diffuse_path = next((resolved for name, raw, resolved in texture_references
                             if name in DIFFUSE_FIELDS and raw == raw_diffuse), "")
        field_kinds = prp_fields.classify_fields(source_fields, template)
        records.append({
            "name": _text_value(node, "Name") or f"{prop_type or 'Prop'} material {index + 1}",
            "shader": -1,
            "enabled": _text_value(node, "DIFFUSE_ENABLED") or None,
            "diffuse_requested": raw_diffuse,
            "diffuse": diffuse_path,
            "color": _color(node, "cDiffuseColor", 1.0),
            "opacity": _number_value(node, "cOpacity"),
            "emissive": emissive if _emissive_enabled(node, emissive) else None,
            "metallic": _first_number(node, "cMetallic", "METALLIC"),
            "glossiness": _first_number(node, "cGlossiness", "Glossiness"),
            "dye_mask_enabled": dye_enabled,
            "dye_mask": dye_mask,
            "wind_ripple": _wind_ripple(node),
            "cutout": False,
            # prop_decal.fx sets PREMULT_ALPHA_BLEND_STATES for every decal
            # prop: drawn opaque, 1800 floating-boards water decals (99 %
            # transparent textures) were solid brown squares.
            "alpha_mode": ("BLEND" if force_alpha_blend or _is_blended_prop(prop_type) else
                           "MASK" if alpha_cutoff is not None else ""),
            "alpha_cutoff": alpha_cutoff,
            "double_sided": (double_sided_text.strip().lower() not in _OFF
                             if double_sided_text else None),
            # Material reader 0x141ec99b0: bit 5 of material+0x70.
            "disable_revive_distance": (
                _text_value(node, "DisableReviveDistance").strip().lower()
                not in ("", "0", "false")),
            "force_alpha_blend": force_alpha_blend,
            "material_source": "PRP",
            "prop_type": prop_type or "",
            "vertex_format": vertex_format or "",
            "prp_settings": source_fields,
            "engine_settings": engine_settings,
            "uninterpreted_prp_fields": field_kinds["unmapped"],
            "ignored_prp_fields": field_kinds["ignored"],
            "scene_prp_fields": field_kinds["scene"],
            "texture_references": texture_references,
        })
    return records, tuple(record["diffuse"] for record in records)


# --- meshes ---

def prop_mesh_pick(prp_path, mesh, status, *, pick_ref):
    """Resolve one prop MeshFileName to an .rdm; record misses and .bfg picks in *status*."""
    target = core._resolve_blender_ref(prp_path, mesh.strip())
    picked, confidence = pick_ref(target, "rdm", with_confidence=True)
    if picked and picked.lower().endswith(".rdm"):
        if confidence:
            status.append((target, f"UNVERIFIED {confidence}: {picked}"))
        return picked
    is_bfg = bool(picked) and picked.lower().endswith(".bfg")
    status.append((target, "UNSUPPORTED BFG" if is_bfg else "MISSING"))
    return None


def prop_assets_from_root(prp_path, root, status, *, pick_ref, resolve_refs,
                          schema=None, effect_for=None):
    """``(mesh, diffuse paths, material records)`` for every ``<Prop>`` under *root*."""
    props = ([root] if root.tag.lower() == "prop"
             else [node for node in root.iter() if node.tag.lower() == "prop"])
    assets = []
    for prop in props:
        prop_type = (prop.findtext("Type") or "").strip()
        vertex_format = (prop.findtext("VertexFormat") or "").strip()
        materials_node = prop.find("Materials")
        # Older PRPs put one bare <Material> under <Prop> (1800
        # bush_jungle_high_02.prp): read it as the only material.
        material_nodes = (list(materials_node) if materials_node is not None
                          else prop.findall("Material"))
        if material_nodes:
            effect_path = effect_for(prop_type) if callable(effect_for) else ""
            records, diffuse_paths = prop_material_records(
                prp_path, material_nodes, prop_type, vertex_format,
                resolve_refs=resolve_refs, schema=schema,
                effect_path=effect_path or "")
            if (prop.findtext("ForceZPrePass") or "0").strip().lower() not in _OFF:
                records = [{**record, "force_z_pre_pass": True} for record in records]
            colors = prop_colors_1800.palette(prop)
            if colors:
                records = [{**record, "prop_colors": colors} for record in records]
        else:
            raw_diffuses = [
                node.text.strip() for node in prop.iter()
                if node.tag.lower() in {name.lower() for name in DIFFUSE_FIELDS}
                and node.text and node.text.strip()]
            records = []
            diffuse_paths = tuple(resolve_refs(prp_path, raw_diffuses))
        for mesh in prop.findall("MeshFileName"):
            picked = prop_mesh_pick(prp_path, mesh.text or "", status, pick_ref=pick_ref)
            if picked:
                assets.append((picked, diffuse_paths, tuple(records)))
    return assets


def _assets_from_text(prp_path, text, status, source):
    """A text .prp: parsed as XML; a regex scan of the meshes when the XML is broken."""
    try:
        root = ET.fromstring(cfg_text.expand_anno_xml_closers(text))
        return prop_assets_from_root(
            prp_path, root, status, pick_ref=source.pick_ref,
            resolve_refs=source.resolve_refs,
            schema=getattr(source, "schema", None),
            effect_for=getattr(source, "effect_for", None))
    except ET.ParseError as exc:
        _dbg_exception("props", exc, trace_id=source.trace_id, prp=prp_path,
                       stage="parse text PRP material metadata")
    raw_meshes = re.findall(r"<MeshFileName>([^<]+)</(?:MeshFileName|)>", text, re.I)
    raw_diffuses = re.findall(r"<c(?:Prop|Model|Cloth)Diff(?:use)?Tex>([^<]+)</", text, re.I)
    diffs = tuple(source.resolve_refs(prp_path, raw_diffuses))
    assets = []
    for mesh in dict.fromkeys(raw_meshes):
        picked = prop_mesh_pick(prp_path, mesh, status, pick_ref=source.pick_ref)
        if picked:
            assets.append((picked, diffs, ()))
    return assets


def _assets_from_binary(prp_path, raw, status, source):
    """A binary .prp, decoded to XML by FileDBReader; [] (logged) when decoding fails."""
    try:
        with tempfile.TemporaryDirectory(prefix="anno-prop-pkg-") as folder:
            prp_file = os.path.join(folder, "prop.prp")
            with open(prp_file, "wb") as fh:
                fh.write(raw)
            result = subprocess.run(
                [source.filedb, "fctohex", "-y", "-f", prp_file],
                capture_output=True, text=True, errors="replace", timeout=FILEDB_TIMEOUT,
                creationflags=no_window_flags())
            xml_path = os.path.join(folder, "prop.xml")
            if result.returncode != 0:
                detail = (result.stderr or result.stdout or "").strip()[-300:]
                raise ValueError(
                    f"FileDBReader fctohex failed (exit {result.returncode}): "
                    f"{detail or 'no diagnostic output'}")
            if not os.path.isfile(xml_path) or os.path.getsize(xml_path) <= 0:
                raise ValueError("FileDBReader fctohex produced no prop.xml")
            root = ET.parse(xml_path).getroot()
            return prop_assets_from_root(
                prp_path, root, status, pick_ref=source.pick_ref,
                resolve_refs=source.resolve_refs,
                schema=getattr(source, "schema", None),
                effect_for=getattr(source, "effect_for", None))
    except Exception as exc:  # noqa: BLE001 - one undecodable prop must not stop the package
        _dbg_exception("props", exc, trace_id=source.trace_id, prp=prp_path,
                       stage="binary prop decode")
        return []


def read_prop_assets(prp_path, source, asset_cache, mesh_status):
    """Resolve a .prp to ``(mesh, diffuse paths, source material records)`` tuples.

    Results are memoised in *asset_cache*; *mesh_status* gets the per-mesh
    misses and unverified picks for the dependency report.
    """
    key = prp_path.lower()
    if key in asset_cache:
        return asset_cache[key]
    pair = source.entries.get(key)
    if not pair:
        asset_cache[key] = []
        return []
    status = []
    raw = source.read_bytes(pair[0], pair[1])
    text = raw.decode("utf-8", "replace").lstrip()
    if text.startswith("<"):
        assets = _assets_from_text(prp_path, text, status, source)
    elif source.filedb:
        assets = _assets_from_binary(prp_path, raw, status, source)
    else:
        assets = []
    mesh_status[key] = status
    asset_cache[key] = assets
    if assets:
        _dbg("props", "prp assets resolved", prp=prp_path, meshes=len(assets),
             source_texture_slots=len(assets[0][1]))
    return assets
