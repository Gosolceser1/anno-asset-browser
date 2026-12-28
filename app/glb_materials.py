"""Anno materials on converted GLBs: shader tables and the CFG material patch.

``patch_glb_materials`` rewrites the materials rdm4 wrote into a GLB from the
CFG's material records (textures, shader, alpha, colours). The ShaderID tables
map the engine's shader ids to names and .fx sources per game. Moved out of
``AssetBrowser``; holds no Tk or browser state.
"""
from __future__ import annotations

import functools
import hashlib
import io
import threading
from collections import OrderedDict
import posixpath
import struct

import cloth_sharing_117
import glb_io
import glb_pieces
import material_colour
import package_glb
import prop_colors_1800
import prp_fields
from model_water_1800 import DETAIL_TEXTURES
from water_waves import engine_water_file
import plant_wind_1800
import plant_wind_117
import effect_lookup
import model_random
import null_texture_117
import null_texture_1800
import rust_png
import rust_textures
import shader_sources
import shipped_picture
import terrain_adapt
import terrain_stone_1800
import uv_transform
import vertex_animation_117
import window_interior_117

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics, mirrors anno_asset_browser
    debug_tools = None



# USE_ALPHA_REF and the alpha-test threshold are read from the shipped effect
# sources (shader_sources): 117 model_grass/icon/pbr/plant/terrain/tree/
# tree_experimental/vat2/vat3 define USE_ALPHA_REF; 1800 model_icon/model_pbr/
# model_vertex_anim (and prop_impostor/prop_simple_pbr) define it, with
# ALPHA_REF 0.3 from model_materials.fxh.  117's MATERIAL_ALPHA_REF is a
# compiler define found in the compiled .fxo LocalDefines ("0.3").


def cloth_alpha_ref(game, alpha_ref):
    """Alpha-test threshold of a cloth (ShaderID 0) material, or None.

    1800 cloth.fx always calls AlphaTest(diffuse.a, cAlphaRef); 1,233 of
    1,263 shipped cloth materials set cAlphaRef (898 at 0.1). Without it the
    test cuts nothing. 117 cloth.fx tests at MATERIAL_ALPHA_REF in its Pre-Z,
    transparent and reflection passes. Drawn opaque, the cut-out parts of
    flags and clothlines (60 % of their texels) were solid.
    """
    if str(game) == "117":
        return shader_sources.alpha_ref_value("117")
    try:
        value = float(alpha_ref)
    except (TypeError, ValueError):
        return None
    return value if value > 0.0 else None


def _clip_volume(material, pbr):
    """Make a cutout volume invisible in any glTF importer.

    A manual Blender import does not run the app's cutout-face filter, and an
    opaque white volume showed as white patches over the building. Alpha 0
    under an alpha mask clips every pixel; the "anno_cutout" name still lets
    the app's viewer and Blender previews drop the faces outright.
    """
    material["alphaMode"] = "MASK"
    material["alphaCutoff"] = 0.5
    pbr["baseColorFactor"] = [1.0, 1.0, 1.0, 0.0]

def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


def _dbg_exception(tag, exc, **fields):
    if debug_tools is not None:
        debug_tools.exception(tag, (type(exc), exc, exc.__traceback__), **fields)
    else:
        _dbg(tag, "exception", error=f"{type(exc).__name__}: {exc}", **fields)


_UNUSED_TEXTURE_FIELDS_LOGGED = set()  # (shader, field) pairs already reported once


def prop_shader(game, prop_type, install_root=None):
    """``(viewer name, engine .fx, full effect path)`` for a PRP <Type>, or None.

    The 1800 executable's PRP type table (0x1451f17f0) and effect table
    (0x1451fd340) map the type name to its shipped effect; no typed table.
    """
    path = effect_lookup.prop_effect(game, prop_type,
                                     install_root=install_root)
    if not path:
        return None
    fx = posixpath.basename(path.replace("\\", "/").lower())
    name = fx[:-3] if fx.endswith(".fx") else fx
    return name, fx, path


# Effect path basename -> viewer shader semantic name.  The ShaderID -> effect
# path mapping itself is read from the installed executable (effect_lookup);
# this table only names the viewer path for each shipped effect.
_EFFECT_SEMANTIC_NAMES = {
    "cloth.fx": "cloth",
    "billboard.fx": "billboard",
    "decal_pbr.fx": "decal",
    "decal_terrain.fx": "decal",
    "model_decal.fx": "decal",
    "model_street.fx": "decal",
    "model_ocean_decal.fx": "decal",
    "model_volume_cutout.fx": "mine_cutout",
    "model_cutout.fx": "cutout",
    "model_glass.fx": "glass",
    "model_water.fx": "liquid",
    "model_pbr.fx": "default",
    "model_frame_cycle.fx": "flipbook",
    "model_skin.fx": "skin",
    "model_hair.fx": "hair",
    "model_icon.fx": "icon",
    "model_lowpoly.fx": "lowpoly",
    "model_vat2.fx": "vertex_anim",
    "model_vat3.fx": "vertex_anim",
    "model_vertex_anim.fx": "vertex_anim",
    "model_grass.fx": "grass",
    "model_plant.fx": "plant",
    "model_tree.fx": "tree",
    "model_tree_experimental.fx": "tree",
    "model_terrain.fx": "terrain",
    "model_planet.fx": "planet",
    "model_planet_water.fx": "planet_water",
    "model_video.fx": "video",
    "model_impostor.fx": "impostor",
}


def shader_effect(game, shader_id, effect_class=None, install_root=None):
    """Engine EffectEntry for a CFG ShaderID, or None (NOT FOUND)."""
    try:
        sid = int(shader_id)
    except (TypeError, ValueError):
        return None
    return effect_lookup.resolve(game, sid, effect_class,
                                 install_root=install_root)


def semantic_shader_name(effect):
    """Viewer shader name for a shipped effect path basename."""
    fx = posixpath.basename(str(effect or "").replace("\\", "/").lower())
    if fx in _EFFECT_SEMANTIC_NAMES:
        return _EFFECT_SEMANTIC_NAMES[fx]
    if fx.endswith(".fx"):
        return fx[:-3]
    return ""


def anno_shader(game, shader_id, effect_class=None, install_root=None):
    """``(name, fx)`` for the engine-mapped effect of *game*'s ShaderID.

    The ShaderID -> effect path comes from the installed executable's effect
    table (effect_lookup); ``("", "")`` means NOT FOUND (not mapped).
    """
    entry = shader_effect(game, shader_id, effect_class,
                          install_root=install_root)
    if entry is None:
        return "", ""
    return semantic_shader_name(entry.effect), entry.effect


def anno_shader_name(game, shader_id, effect_class=None):
    return anno_shader(game, shader_id, effect_class)[0]


def is_engine_placeholder(path):
    """Engine fallback textures: real files, but not meaningful previews."""
    low = path.lower().replace("\\", "/")
    name = posixpath.basename(low)
    if name.startswith(("default_model", "default_height", "default_mask",
                        "default_normal", "default_diffuse")):
        return True
    if "/engine/default_" in low or "/engine/defaults/" in low:
        return True
    return name in {"white.dds", "black.dds", "grey.dds", "gray.dds",
                    "placeholder.dds", "dummy.dds"}


# Engine-exact material factors for the standard glTF ORM texture exported in
# the GLB (for Blender's glTF fallback and other tools) are read from the
# shipped shaders at run time: functions_pbr.fxh InitPbr assigns
# aoFactor = metallicSample.a (no scale -> strength 1), and
# functions_pbr_lighting.fxh D_GGX clamps roughness = max(<floor>, roughness).
_PBR_LIGHTING = "data/shaders/include/functions_pbr_lighting.fxh"
_PBR_FUNCTIONS = "data/shaders/include/functions_pbr.fxh"
_FX_FUNCTIONS = "data/shaders/include/functions.fxh"


def min_roughness():
    """D_GGX roughness floor from the shipped functions_pbr_lighting.fxh."""
    game = shader_sources.current_game()
    if not game:
        _dbg("materials", "shader sources not installed; D_GGX roughness floor NOT FOUND",
             level="WARN", code="NF-SHADER-CONSTANT", name="D_GGX roughness floor")
        return None
    return shader_sources.source_number(
        game, _PBR_LIGHTING,
        r"roughness\s*=\s*max\(\s*([-+]?[0-9]*\.?[0-9]+)\s*,\s*roughness\s*\)",
        "D_GGX roughness floor")


def metal_ao_strength():
    """glTF occlusion strength the engine's InitPbr implies: 1 when the
    shipped source assigns aoFactor = metallicSample.a without a multiplier,
    else None (NF)."""
    game = shader_sources.current_game()
    if not game:
        _dbg("materials", "shader sources not installed; InitPbr AO strength NOT FOUND",
             level="WARN", code="NF-SHADER-CONSTANT", name="InitPbr AO")
        return None
    source = shader_sources.source_text(game, _PBR_FUNCTIONS)
    if source is not None:
        import re as _re
        cleaned = shader_sources.strip_comments(source)
        if _re.search(r"aoFactor\s*=\s*metallicSample\.a\s*;", cleaned):
            return 1.0
    _dbg("materials", "InitPbr aoFactor assignment not found in shipped source",
         level="WARN", code="NF-SHADER-CONSTANT", name="InitPbr AO")
    return None


# Derived maps (glTF normal / ORM, glow mask) by input bytes: a package's
# parts share their Anno maps and each part rebuilt them (the dam package:
# 57 normal and 51 ORM builds, 15 s of work across the converter threads).
DERIVED_PNG_LIMIT = 256 * 1024 * 1024
_derived = OrderedDict()
_derived_size = [0]
_derived_pending = {}
_derived_lock = threading.Lock()


# SHA-1 of an immutable PNG by object: a package passes the same cached
# bytes object to every derived map of every part (Processing 08: 119 keys,
# about 6 s of hashing per build, the second build too).
_digests = OrderedDict()  # id(bytes) -> (the bytes, hex digest)
_digests_size = [0]
# Decoded RGBA of an input PNG by digest: one Anno normal map feeds the glTF
# normal, the glow mask and the ORM gloss, and each decoded it again.
_decoded = OrderedDict()  # digest -> RGBA PIL image
_decoded_size = [0]


def _bytes_digest(value):
    if isinstance(value, bytes):
        with _derived_lock:
            hit = _digests.get(id(value))
            if hit is not None and hit[0] is value:
                _digests.move_to_end(id(value))
                return hit[1]
    digest = hashlib.sha1(value).hexdigest()
    if isinstance(value, bytes):  # a bytearray may change: never remembered
        with _derived_lock:
            if id(value) not in _digests:
                _digests[id(value)] = (value, digest)
                _digests_size[0] += len(value)
                while _digests_size[0] > DERIVED_PNG_LIMIT and len(_digests) > 1:
                    _old, (dropped, _d) = _digests.popitem(last=False)
                    _digests_size[0] -= len(dropped)
    return digest


def _decoded_rgba(png):
    """*png* (or shipped DDS) decoded to RGBA, shared by the derived-map
    builders (read only: callers take channels or copies, never change it)."""
    digest = _bytes_digest(png)
    with _derived_lock:
        image = _decoded.get(digest)
        if image is not None:
            _decoded.move_to_end(digest)
            return image
    image = rust_textures.opened(png).convert("RGBA")
    size = image.size[0] * image.size[1] * 4
    with _derived_lock:
        if digest not in _decoded and _decoded_fits(size):
            _decoded[digest] = image
            _decoded_size[0] += size
            while _decoded_size[0] > DERIVED_PNG_LIMIT:
                _old, dropped = _decoded.popitem(last=False)
                _decoded_size[0] -= dropped.size[0] * dropped.size[1] * 4
    return image


def _decoded_fits(size):
    """One decoded map may take at most half the cache: an 8192 map alone
    (256 MiB RGBA) would flush every other entry before its users read it."""
    return size * 2 <= DERIVED_PNG_LIMIT


def clear_derived_caches():
    """Forget derived PNGs, digests and decodes (game switch, archive change).
    Threads waiting on a build in progress still get its result event."""
    with _derived_lock:
        _derived.clear()
        _derived_size[0] = 0
        _digests.clear()
        _digests_size[0] = 0
        _decoded.clear()
        _decoded_size[0] = 0


def remember_decoded(png, image):
    """Seed the shared decode of *png* with *image*, the picture it was just
    encoded from (PNG is lossless: decoding *png* gives the same pixels), so
    the derived maps skip decoding it again. Only plain RGBA/RGB/L sources;
    an RGBA *image* is kept as it is (the caller no longer changes it)."""
    if not isinstance(png, bytes) or getattr(image, "mode", None) not in ("RGBA", "RGB", "L"):
        return
    size = image.size[0] * image.size[1] * 4
    if not _decoded_fits(size):
        return
    digest = _bytes_digest(png)
    with _derived_lock:
        if digest in _decoded:
            return
    rgba = image if image.mode == "RGBA" else image.convert("RGBA")
    with _derived_lock:
        if digest in _decoded:
            return
        _decoded[digest] = rgba
        _decoded_size[0] += size
        while _decoded_size[0] > DERIVED_PNG_LIMIT:
            _old, dropped = _decoded.popitem(last=False)
            _decoded_size[0] -= dropped.size[0] * dropped.size[1] * 4


def _derived_key(name, args, kwargs):
    def token(value):
        if isinstance(value, (bytes, bytearray)):
            return _bytes_digest(value)
        return repr(value)
    # The builders read shipped shader constants of the current game
    # (roughness floor, glow threshold): the same map in another game is
    # another result.
    parts = [name, repr(shader_sources.current_game()), *(token(value) for value in args)]
    parts.extend(f"{key}={token(value)}" for key, value in sorted(kwargs.items()))
    return "\0".join(parts)


def _memo_png(fn):
    """Cache *fn*'s PNG by its arguments; concurrent callers with the same
    inputs wait for the first one's result instead of computing it again."""
    @functools.wraps(fn)
    def cached(*args, **kwargs):
        key = _derived_key(fn.__name__, args, kwargs)
        with _derived_lock:
            if key in _derived:
                _derived.move_to_end(key)
                return _derived[key]
            waiting = _derived_pending.get(key)
            if waiting is None:
                _derived_pending[key] = threading.Event()
        if waiting is not None:
            waiting.wait(120.0)
            with _derived_lock:
                if key in _derived:
                    return _derived[key]
            return fn(*args, **kwargs)
        try:
            png = fn(*args, **kwargs)
            with _derived_lock:
                if png and len(png) <= DERIVED_PNG_LIMIT and key not in _derived:
                    _derived[key] = png
                    _derived_size[0] += len(png)
                    while _derived_size[0] > DERIVED_PNG_LIMIT:
                        _old, dropped = _derived.popitem(last=False)
                        _derived_size[0] -= len(dropped)
            return png
        finally:
            with _derived_lock:
                event = _derived_pending.pop(key, None)
            if event is not None:
                event.set()
    return cached


@_memo_png
def gltf_orm_png(metal_png, normal_png=b"", gloss=None):
    """A glTF-standard occlusion/roughness/metallic texture built from Anno's maps.

    Anno packs metallic as the metal map's luma and AO in its alpha; gloss is
    the normal map's alpha (when it varies), else the material's glossiness.
    glTF reads R = occlusion, G = roughness, B = metallic. Binding the Anno
    map unchanged made its dark green channel read as roughness 0: a mirror.
    Returns PNG bytes, or b"" when Pillow is not installed.
    """
    try:
        from PIL import Image, ImageStat
    except ImportError:
        return b""
    metal = _decoded_rgba(metal_png)
    occlusion = metal.getchannel("A")
    # functions_pbr.fxh InitPbr: metallic = metallicSample.r (not a luma mix).
    metallic = metal.getchannel("R")
    roughness_floor = min_roughness()
    if roughness_floor is None:
        return b""
    floor = round(255 * roughness_floor)
    gloss_alpha = None
    if normal_png:
        alpha = _decoded_rgba(normal_png).getchannel("A")
        lo, hi = alpha.getextrema()
        if hi > lo:
            gloss_alpha = alpha.resize(metal.size, Image.BILINEAR)
    if gloss_alpha is not None:
        roughness = gloss_alpha.point(lambda value: max(floor, 255 - value))
    else:
        level = round(255 * (1.0 - max(0.0, min(1.0, float(gloss or 0.0)))))
        roughness = Image.new("L", metal.size, max(floor, level))
    return rust_png.written(Image.merge("RGB", (occlusion, roughness, metallic)))


# FixBC7GlowArtifacts (1800 and 117 functions.fxh): a glow below the shipped
# threshold is squared toward 0, so BC7 block noise in a black glow channel
# stays dark.  The threshold is read from the shipped shader; no typed value.
def bc7_glow_threshold():
    game = shader_sources.current_game()
    if not game:
        _dbg("materials", "shader sources not installed; FixBC7GlowArtifacts threshold NOT FOUND",
             level="WARN", code="NF-SHADER-CONSTANT", name="FixBC7GlowArtifacts threshold")
        return None
    return shader_sources.source_number(
        game, _FX_FUNCTIONS,
        r"FixBC7GlowArtifacts[\s\S]{0,200}?threshold\s*=\s*([-+]?[0-9]*\.?[0-9]+)",
        "FixBC7GlowArtifacts threshold")


@functools.lru_cache(maxsize=8)
def _bc7_glow_curve(threshold):
    return [
        value if value / 255.0 >= threshold else
        round(((value / 255.0 / threshold) ** 2) * threshold * 255.0)
        for value in range(256)]


def bc7_glow_curve():
    threshold = bc7_glow_threshold()
    if threshold is None or threshold <= 0.0:
        return None
    return _bc7_glow_curve(threshold)


@_memo_png
def normal_glow_png(normal_png):
    """The day glow mask of an Anno normal map: its blue channel, as a grey PNG.

    Anno normal maps are "Normal XY, Glow in B": under GLOW_ENABLED the
    engine lights a texel by that blue channel (cNightGlowMap only adds the
    night lights), after FixBC7GlowArtifacts. Returns PNG bytes, or b""
    when Pillow is not installed.
    """
    try:
        from PIL import Image
    except ImportError:
        return b""
    curve = bc7_glow_curve()
    if curve is None:
        return b""
    blue = _decoded_rgba(normal_png).getchannel("B")
    blue = blue.point(curve)
    return rust_png.written(Image.merge("RGB", (blue, blue, blue)))


@_memo_png
def gltf_normal_png(normal_png):
    """A glTF-standard tangent-space normal texture from Anno's normal map.

    Anno stores only the normal's X/Y (R/G); B holds glow and alpha the
    gloss. glTF reads RGB as XYZ, so B = 0 pointed every normal into the
    surface. Z is rebuilt from X/Y. Returns PNG bytes, or b"" without Pillow.
    """
    try:
        from PIL import Image, ImageMath
    except ImportError:
        return b""
    source = _decoded_rgba(normal_png)
    red, green = source.getchannel("R"), source.getchannel("G")
    # Z of every texel through a table of all 65,536 (R, G) pairs, built by
    # the same expression: the same bytes as evaluating it per texel, ~10x
    # faster (a 4096 map: 0.68 s -> 0.07 s).
    index = ImageMath.lambda_eval(lambda a: a["r"] * 256 + a["g"],
                                  r=red.convert("I"), g=green.convert("I"))
    blue = index.point(_normal_z_table(), "L")
    return rust_png.written(Image.merge("RGB", (red, green, blue)))


def _normal_z(red, green):
    """Z of a unit normal from its 8-bit X (*red*) and Y (*green*), as an 8-bit
    channel: sqrt(max(1 - x^2 - y^2, 0)) * 127.5 + 127.5."""
    from PIL import ImageMath
    return ImageMath.lambda_eval(
        lambda a: a["convert"](
            a["max"](1.0 - (a["r"] * (2 / 255.0) - 1) ** 2
                     - (a["g"] * (2 / 255.0) - 1) ** 2, 0.0) ** 0.5 * 127.5 + 127.5,
            "L"),
        r=red, g=green)


@functools.lru_cache(maxsize=1)
def _normal_z_table():
    """_normal_z of every (R, G) pair, indexed R * 256 + G."""
    from PIL import Image
    red = Image.frombytes("L", (256, 256), bytes(value for value in range(256) for _ in range(256)))
    green = Image.frombytes("L", (256, 256), bytes(range(256)) * 256)
    return list(_normal_z(red, green).tobytes())


def _bind_uv_transform(doc, material, info, record, *, trace_id, model_path):
    """Store the material's UV transform for the viewer and, as the standard
    KHR_texture_transform, on every glTF texture slot (Blender, other tools)."""
    info["uvTransform"] = record
    transform = uv_transform.to_gltf(record)
    if transform is None:
        _dbg("materials", "UV transform skews; glTF cannot store it, only the viewer applies it",
             level="WARN", trace_id=trace_id, model=model_path, **record)
        return
    pbr = material.get("pbrMetallicRoughness") or {}
    slots = [pbr.get("baseColorTexture"), pbr.get("metallicRoughnessTexture"),
             material.get("normalTexture"), material.get("occlusionTexture"),
             material.get("emissiveTexture")]
    slots = [slot for slot in slots if slot]
    for slot in slots:
        slot.setdefault("extensions", {})[uv_transform.GLTF_EXTENSION] = transform
    if slots and uv_transform.GLTF_EXTENSION not in doc.setdefault("extensionsUsed", []):
        doc["extensionsUsed"].append(uv_transform.GLTF_EXTENSION)


def _standard_normal(material, info, texture_png, normal_key, normal_cache, add_texture,
                     standard_maps=True):
    """Bind a standard glTF normal texture; keep the Anno map for the viewer."""
    info["annoNormalTexture"] = material["normalTexture"]["index"]
    if not standard_maps:
        return      # only the viewer reads this GLB, and it reads Anno's map
    if normal_key not in normal_cache:
        try:
            png = gltf_normal_png(texture_png.get(normal_key, b""))
        except (OSError, ValueError):
            png = b""
        normal_cache[normal_key] = add_texture(png) if png else None
    if normal_cache[normal_key] is None:
        # A raw Anno normal reads as inverted normals in glTF tools.
        del material["normalTexture"]
        return
    material["normalTexture"] = {"index": normal_cache[normal_key]}


def _standard_metal_roughness(material, info, rec, bound, bound_keys, texture_png, orm_cache,
                              add_texture, *, trace_id, model_path, standard_maps=True):
    """Replace the raw Anno metal map in the glTF slot by a standard ORM texture.

    The Anno map stays in the GLB as ``extras.annoRda.annoMetalTexture`` for
    the viewer, which reads Anno's own packing.
    """
    pbr = material["pbrMetallicRoughness"]
    info["annoMetalTexture"] = pbr["metallicRoughnessTexture"]["index"]
    if not standard_maps:
        # Only the viewer reads this GLB: Anno's map stays in the slot.
        pbr["roughnessFactor"] = 1.0
        if "occlusion" not in bound and metal_ao_strength() is not None:
            info["occlusionFromMetal"] = True
        return
    metal_key = bound_keys["metal"]
    normal_key = bound_keys.get("normal")
    cache_key = (metal_key, normal_key, rec.get("glossiness"))
    if cache_key not in orm_cache:
        try:
            png = gltf_orm_png(texture_png.get(metal_key, b""),
                               texture_png.get(normal_key, b"") if normal_key else b"",
                               rec.get("glossiness"))
        except (OSError, ValueError) as exc:
            png = b""
            _dbg_exception("materials", exc, trace_id=trace_id, model=model_path,
                           action="build glTF metallic-roughness texture", texture=metal_key[1])
        orm_cache[cache_key] = add_texture(png) if png else None
    orm_index = orm_cache[cache_key]
    if orm_index is None:
        # No standard texture: keep only the factors rather than a map that reads as a mirror.
        del pbr["metallicRoughnessTexture"]
        _dbg("materials", "metal map kept for the viewer only (no glTF ORM texture)",
             trace_id=trace_id, model=model_path, texture=metal_key[1])
        return
    pbr["metallicRoughnessTexture"] = {"index": orm_index}
    pbr["roughnessFactor"] = 1.0
    if "occlusion" not in bound:
        ao_strength = metal_ao_strength()
        if ao_strength is not None:
            material["occlusionTexture"] = {"index": orm_index, "strength": ao_strength}
            info["occlusionFromMetal"] = True


def patch_glb_materials(glb_path, records, model_path="", cfg_path="",
                         trace_id="", mirror_x=False, texture_loader=None,
                         game="", install_root=None, standard_maps=True):
    """``patch_glb_document`` on a GLB file, rewritten in place."""
    if not records and not model_path:
        return
    glb = glb_io.read_glb_file(glb_path)
    if glb.doc is None:
        return
    doc, binary = patch_glb_document(
        glb.doc, glb.binary, records, model_path=model_path, cfg_path=cfg_path,
        trace_id=trace_id, mirror_x=mirror_x, texture_loader=texture_loader,
        game=game, install_root=install_root,
        standard_maps=standard_maps)
    glb_io.write_glb_file(glb_path, doc, binary)


def patch_glb_document(doc, binary, records, model_path="", cfg_path="",
                       trace_id="", mirror_x=False, texture_loader=None,
                       game="", install_root=None, standard_maps=True):
    """Rewrite a converted part's materials from its CFG ``records``.

    Works on the parsed GLB (``doc`` is changed in place); returns
    ``(doc, glb_pieces.Pieces)`` with the bound textures behind ``binary``.
    Without *standard_maps* no normal and metallic-roughness maps are built
    for other glTF readers: the viewer reads Anno's own. *texture_loader*
    gives a texture's PNG, or its shipped DDS for the viewer.
    """
    if not records and not model_path:
        return doc, binary
    if mirror_x and package_glb.apply_anno_1800_mesh_mirror(doc):
        _dbg("orientation", "RDM X-mirror applied", game=game,
             trace_id=trace_id, model=model_path, cfg=cfg_path,
             axis="X", stage="converted GLB scene")
    glb_materials = doc.get("materials", [])
    pieces = binary if isinstance(binary, glb_pieces.Pieces) else glb_pieces.Pieces(binary)
    texture_cache = {}
    texture_png = {}  # same keys as texture_cache: the picture bytes behind each bound map
    orm_cache = {}  # (metal key, normal key, gloss) -> glTF ORM texture index
    normal_cache = {}  # Anno normal key -> glTF normal texture index
    null_texture = None  # glTF index of null_texture_117.picture()
    if texture_loader is not None:
        doc.setdefault("images", [])
        doc.setdefault("textures", [])
        doc.setdefault("samplers", [])
        doc.setdefault("bufferViews", [])
        if not doc["samplers"]:
            doc["samplers"].append({"magFilter": 9729, "minFilter": 9987,
                                    "wrapS": 10497, "wrapT": 10497})

    def add_texture(picture):
        doc["bufferViews"].append({
            "buffer": 0, "byteOffset": pieces.put(picture), "byteLength": len(picture)})
        doc["images"].append({"bufferView": len(doc["bufferViews"]) - 1,
                              "mimeType": shipped_picture.mime_type(picture)})
        doc["textures"].append({"source": len(doc["images"]) - 1,
                                "sampler": 0})
        return len(doc["textures"]) - 1

    primitives = [
        primitive
        for mesh in doc.get("meshes", [])
        for primitive in mesh.get("primitives", [])
    ]
    primitive_attributes = [
        primitive.get("attributes", {}) for primitive in primitives
    ]
    attributes_by_material = {}
    for primitive in primitives:
        material_index = primitive.get("material", 0)
        attributes_by_material.setdefault(material_index, []).append(
            primitive.get("attributes", {}))
    c4b_metadata = {}
    for mesh in doc.get("meshes", []):
        mesh_metadata = (mesh.get("extras") or {}).get("annoRdaC4bStreams")
        if mesh_metadata:
            c4b_metadata = mesh_metadata
            break
    if not c4b_metadata:
        c4b_metadata = (
            (doc.get("asset", {}).get("extras") or {}).get(
                "annoRdaC4bStreams") or {})
    c4b_interpretations = dict(zip(
        c4b_metadata.get("attributes", ()),
        c4b_metadata.get("interpretations", ())))
    if records and len(records) != len(glb_materials):
        _dbg("materials", "CFG/RDM/GLB material count mismatch",
             trace_id=trace_id, model=model_path, cfg=cfg_path,
             material_records=len(records),
             glb_materials=len(glb_materials),
             # Names make a stale CFG (written for another mesh) obvious;
             # slots still pair by position, as the engine does.
             cfg_names=[rec.get("name", "") for rec in records],
             glb_names=[material.get("name", "") for material in glb_materials])
    _prefetch_textures(records, texture_loader, cfg_path, standard_maps)
    for index, material in enumerate(glb_materials):
        has_record = index < len(records)
        rec = records[index] if has_record else {
            "name": "", "shader": -1, "enabled": None, "diffuse": "",
            "color": None, "cutout": False}
        alpha_mode = rec.get("alpha_mode")
        alpha_cutoff = rec.get("alpha_cutoff")
        double_sided = rec.get("double_sided")
        vertex_format = rec.get("vertex_format", "")
        expected_c4b_count = vertex_format.split("_").count("C4b")
        material_attributes = attributes_by_material.get(
            index, primitive_attributes)
        custom_c4b_attributes = sorted({
            attribute
            for attrs in material_attributes
            for attribute in attrs
            if attribute.startswith("_ANNO_C4B_")
        })
        preserved_c4b_attributes = [
            attribute for attribute in custom_c4b_attributes
            if material_attributes
            and all(attribute in attrs for attrs in material_attributes)
        ]
        missing_c4b_streams = [
            stream_index for stream_index in range(expected_c4b_count)
            if material_attributes
            and f"_ANNO_C4B_{stream_index}" not in preserved_c4b_attributes
        ]
        preserved_interpretations = [
            c4b_interpretations[attribute]
            for attribute in preserved_c4b_attributes
            if attribute in c4b_interpretations
        ]
        try:
            blend_modifier = float(rec.get("material_blend_modifier", 0.0) or 0.0)
        except (TypeError, ValueError):
            blend_modifier = 0.0
        effect_entry = (shader_effect(
            game, rec.get("shader", -1), rec.get("effect_class"),
            install_root=install_root) if game else None)
        if effect_entry is not None:
            shader_name = semantic_shader_name(effect_entry.effect)
            shader_fx = effect_entry.effect
            shader_mapped = True
        else:
            shader_name, shader_fx, shader_mapped = "", "", False
        info = {
            "materialName": rec.get("name", ""),
            "shaderId": rec.get("shader", -1),
            "shaderName": shader_name,
            "shaderFx": shader_fx,
            "shaderMapped": shader_mapped,
            "shaderEffectClass": (effect_entry.effect_class
                                  if effect_entry is not None
                                  else str(rec.get("effect_class") or "")),
            "shaderEffectPath": (effect_entry.path
                                 if effect_entry is not None else ""),
            "shaderEffectName": (effect_entry.label
                                 if effect_entry is not None else ""),
            "modelPath": model_path,
            "cfgPath": cfg_path,
            "diffusePath": (rec.get("diffuse", "")
                             if rec.get("enabled") != "0"
                             and rec.get("shader") != 7
                             and not rec.get("cutout") else ""),
            "diffuseEnabled": rec.get("enabled"),
            "cutout": rec.get("cutout", False),
            # CUT_OUT_TERRAIN: the volume's footprint has no terrain, so no
            # terrain decal either (the viewer masks those decals there).
            "cutoutTerrain": bool(rec.get("cutout_terrain", False)),
            "cutoutWater": bool(rec.get("cutout_water", False)),
            terrain_adapt.MATERIAL_KEY: rec.get("terrain_adapt", ""),
            "materialSource": rec.get(
                "material_source", "CFG" if has_record else "RDM4"),
            "materialSourceCfg": rec.get("material_source_cfg", cfg_path),
            "propType": rec.get("prop_type", ""),
            "alphaMode": alpha_mode or material.get("alphaMode", "OPAQUE"),
            "alphaCutoff": alpha_cutoff,
            "doubleSided": double_sided,
            "forceAlphaBlend": bool(rec.get("force_alpha_blend", False)),
            "emissive": list(rec.get("emissive") or ()),
            "metallic": rec.get("metallic"),
            "glossiness": rec.get("glossiness"),
            "glossFactor": rec.get("gloss_factor"),
            "glassReflectivity": rec.get("glass_reflectivity"),
            "vertexFormat": vertex_format,
            "preservedVertexColorAttributes": preserved_c4b_attributes,
            "missingVertexColorStreams": missing_c4b_streams,
            "vertexColorInterpretations": preserved_interpretations,
            "vertexColorMapping": (
                "unknown" if expected_c4b_count or preserved_c4b_attributes else ""),
            "prpSettings": dict(rec.get("prp_settings", ())),
            "uninterpretedPrpFields": list(
                rec.get("uninterpreted_prp_fields", ())),
            "ignoredPrpFields": list(rec.get("ignored_prp_fields", ())),
            "disableReviveDistance": bool(rec.get("disable_revive_distance")),
            "scenePrpFields": list(rec.get("scene_prp_fields", ())),
            "forceZPrePass": bool(rec.get("force_z_pre_pass")),
            "camDependentAlpha": bool(rec.get("cam_dep_alpha")),
            "plantVertexAO": bool(rec.get("plant_vertex_ao")),
            "materialBlend": bool(rec.get("material_blend")),
            "materialBlendNormal": bool(rec.get("material_blend_normal")),
            "materialBlendModifier": round(blend_modifier, 6),
            "materialBlendHeight": bool(
                rec.get("material_blend") and rec.get("height_map_enabled")
                and rec.get("height_map")),
            "windRipplesVertexColor": bool(rec.get("wind_ripples_vertex_color")),
            "localPivots": bool(rec.get("local_pivots")),
            "vertexDataRole": (prp_fields.vertex_data_role(
                rec.get("prop_type", ""),
                {**dict(rec.get("prp_settings", ())),
                 "VERTEX_COLORED_TERRAIN_ADAPTION": rec.get(
                     "terrain_adaption", ""),
                 "VERTEX_COLORED_LOCAL_PIVOTS": ("1" if rec.get("local_pivots") else ""),
                 "ENABLE_CAM_DEPEND_ALPHA": ("1" if rec.get("cam_dep_alpha") else ""),
                 "PLANT_VERTEX_AO_ENABLED": ("1" if rec.get("plant_vertex_ao") else ""),
                 "MATERIAL_BLEND_ENABLED": ("1" if rec.get("material_blend") else ""),
                 "WIND_RIPPLES_ENABLED": ("1" if rec.get("wind_ripple") else "0"),
                 "VERTEX_COLOR_WIND_RIPPLES_ENABLED": (
                     "1" if rec.get("wind_ripples_vertex_color") else ""),
                 "ENABLE_RIVER_PLANT": (
                     "1" if str((rec.get("model_plant") or {}).get(
                         "ENABLE_RIVER_PLANT", "")).strip() == "1" else "")},
                cloth=bool(rec.get("cloth") or rec.get("cloth_sim")),
                shader=rec.get("shader"))
                if expected_c4b_count or preserved_c4b_attributes else ""),
            "prpTextureReferences": [
                list(reference)
                for reference in rec.get("texture_references", ())
            ],
            "boundMaterialTextures": [],
            "unboundMaterialTextures": [],
        }
        if rec.get("rdm_material_index") is not None:
            info["rdmMaterialIndex"] = rec["rdm_material_index"]
            info["cfgMaterialIndex"] = rec["cfg_material_index"]
            info["materialLod"] = rec["material_lod"]
        if missing_c4b_streams:
            _dbg("materials", "RDM4 omitted declared C4b vertex streams",
                 trace_id=trace_id, model=model_path, cfg=cfg_path,
                 vertex_format=vertex_format, missing=missing_c4b_streams)
        material.setdefault("extras", {})["annoRda"] = info
        if rec.get(null_texture_117.KEY) or rec.get(null_texture_1800.KEY):
            info["colourNotShipped"] = True
        if not has_record:
            continue
        shader = rec["shader"]
        water_sheet = None
        shader_fx_name = posixpath.basename(
            str(info.get("shaderFx") or "").replace("\\", "/").lower())
        pbr = material.setdefault("pbrMetallicRoughness", {})
        if texture_loader is not None and (null_texture_117.samples_nothing(game, rec)
                                           or null_texture_1800.samples_nothing(game, rec)):
            if null_texture is None:
                null_texture = add_texture(null_texture_117.picture())
            pbr["baseColorTexture"] = {"index": null_texture, "texCoord": 0}
            _dbg("materials", "CFG names no shipped colour texture; the game samples zeros",
                 trace_id=trace_id, model=model_path, cfg=cfg_path, material=rec.get("name", ""))
        if rec.get("cloth_ripple"):
            info["clothRipple"] = rec["cloth_ripple"]
            if texture_loader is not None and (
                    null_texture_117.cloth_ripples_on_nothing(game, rec)
                    or null_texture_1800.cloth_ripples_on_nothing(game, rec)):
                if null_texture is None:
                    null_texture = add_texture(null_texture_117.picture())
                info["windRippleTexture"] = null_texture
        if rec.get("emissive"):
            material["emissiveFactor"] = [
                round(min(1.0, value), 6)
                for value in material_colour.linear(game, rec["emissive"][:3])]
        if rec.get("metallic") is not None:
            pbr["metallicFactor"] = max(0.0, min(1.0, float(rec["metallic"])))
        if rec.get("glossiness") is not None:
            pbr["roughnessFactor"] = max(
                0.0, min(1.0, 1.0 - float(rec["glossiness"])))
        if rec["cutout"]:
            # CUT_OUT_TERRAIN / CUT_OUT_WATER volumes erase terrain or water; the engine
            # draws them with a colour-masked pass, so they are not surfaces.
            material["name"] = "anno_cutout"
            pbr.pop("baseColorTexture", None)
            _clip_volume(material, pbr)
            info["alphaMode"], info["alphaCutoff"] = "MASK", 0.5
            continue
        if shader_fx_name == "model_water.fx":
            material["name"] = "anno_liquid"
            material["alphaMode"] = "BLEND"
            material["doubleSided"] = True
            # model_water.fx: cDiffuseColor is the underwater scattering
            # colour the refraction fades into (GetWaterRefraction).
            color = rec.get("color")
            if color:
                pbr["baseColorFactor"] = [
                    round(value, 6) for value in material_colour.linear(game, color[:3])] + [1.0]
            else:
                _dbg("materials", "water material has no cDiffuseColor in CFG or shipped template; base colour NOT FOUND",
                     trace_id=trace_id, model=model_path, cfg=cfg_path,
                     level="WARN", code="NF-MATERIAL-DEFAULT")
            # Kept out of the glTF slot: other tools would show the map (often
            # a flipbook of 80 frames) as the whole surface.
            water_sheet = pbr.pop("baseColorTexture", None)
        elif shader_fx_name == "decal_terrain.fx":
            # Terrain decal (terrain_baking.fx:881-925): colour
            # saturate(diffuse.rgb * cDiffuseColor), alpha diffuse.a *
            # cDiffuseOpacity, blended into the ground. 73 of the 146 have
            # opacity 0: height-only stamps that show no colour. Drawn as
            # glass they lost their texture and showed at up to 55 %.
            material["name"] = "anno_decal"
            material["alphaMode"] = "BLEND"
            material["doubleSided"] = True
            try:
                opacity = float(rec.get("diffuse_opacity"))
            except (TypeError, ValueError):
                opacity = 1.0
            color = [min(1.0, c) for c in material_colour.linear(
                game, (rec.get("color") or (1.0, 1.0, 1.0))[:3])]
            pbr["baseColorFactor"] = [round(c, 6) for c in color] + [round(min(1.0, max(0.0, opacity)), 6)]
            info["opacity"] = opacity
            info["terrainDecal"] = True
        elif shader_fx_name == "model_glass.fx":
            material["name"] = "anno_glass"
            material["alphaMode"] = "BLEND"
            material["doubleSided"] = True
            # model_glass.fx: opacity = diffuseSample.a (DISABLE_MODEL_OPACITY,
            # no 0.55 cap); the diffuse-alpha factor stays 1.0 like the engine.
        elif shader_fx_name in ("model_volume_cutout.fx", "model_cutout.fx"):
            # Cutout shaders draw engine volumes too (the viewer and the
            # Blender previews drop "anno_cutout" faces by name).
            material["name"] = "anno_cutout"
            _clip_volume(material, pbr)
        elif shader_fx_name == "model_decal.fx":
            # ShaderID 6 is model_decal.fx in both games, which defines
            # FORCE_ALPHA_BLEND (ground decals, mosaic plazas, moss, burn
            # marks). 1800 too: 609 of its 619 ShaderID 6 materials set
            # TEXTURE_ATLAS_ENABLED and cOpacity, which only model_decal.fx
            # reads (model_pbr.fx disables opacity); the other 10 are harbor
            # and carpet decals. Drawn opaque ("destruct"), 27 of 30 sampled
            # 1800 textures (dirt, ice cracks) were solid squares.
            material["name"] = "anno_decal"
            material["alphaMode"] = "BLEND"
            material["doubleSided"] = True
        elif shader_fx_name == "model_frame_cycle.fx":
            material["name"] = "anno_flipbook"
            material["alphaMode"] = "BLEND"
            material["doubleSided"] = True
        elif shader_fx_name == "cloth.fx":
            material["name"] = "anno_cloth"
            cutoff = cloth_alpha_ref(game, rec.get("alpha_ref"))
            if cutoff is not None:
                material["alphaMode"] = "MASK"
                material["alphaCutoff"] = cutoff
        elif shader_fx_name in ("decal_pbr.fx", "model_street.fx",
                                "model_ocean_decal.fx"):
            material["name"] = "anno_decal"
            material["alphaMode"] = "BLEND"
            material["doubleSided"] = True
        elif shader_fx_name in ("model_grass.fx", "model_plant.fx",
                                "model_tree.fx", "model_tree_experimental.fx"):
            material["name"] = "anno_plant"
            material["alphaMode"] = "MASK"
            # model_grass / plant / tree.fx test at MATERIAL_ALPHA_REF
            # (shipped 117 compiled LocalDefines).
            cutoff = shader_sources.alpha_ref_value(game)
            if cutoff is not None:
                material["alphaCutoff"] = cutoff
        elif shader_fx_name in ("model_vat2.fx", "model_vat3.fx",
                                "model_vertex_anim.fx", "model_terrain.fx"):
            material["name"] = "anno_pbr"
        elif shader_fx_name == "model_lowpoly.fx":
            material["name"] = "anno_pbr"
        elif shader_fx_name == "model_pbr.fx":
            material["name"] = "anno_default"
        else:
            material["name"] = f"anno_shader_{shader}" if shader >= 0 else "anno_material"
        effect_path = info.get("shaderEffectPath") or ""
        uses_alpha_ref = (shader_sources.effect_uses_alpha_ref(game, effect_path)
                          if game and effect_path else None)
        if uses_alpha_ref and alpha_mode is None and rec.get("enabled") != "0":
            # USE_ALPHA_REF: texels with diffuse alpha below the alpha ref are
            # discarded, with no CFG flag.  The switch and threshold come from
            # the shipped effect sources (shader_sources).  A CFG alpha mode
            # still wins below; DIFFUSE_ENABLED=0 samples opaque.
            alpha_ref = shader_sources.alpha_ref_value(game)
            if alpha_ref is not None:
                material["alphaMode"] = "MASK"
                material["alphaCutoff"] = alpha_ref
        if alpha_mode in ("OPAQUE", "MASK", "BLEND"):
            material["alphaMode"] = alpha_mode
        if alpha_mode == "MASK":
            material["alphaCutoff"] = (
                float(alpha_cutoff) if alpha_cutoff is not None else 0.5)
        elif alpha_mode == "BLEND":
            material.pop("alphaCutoff", None)
        if double_sided is not None:
            material["doubleSided"] = bool(double_sided)
        if rec.get("prop_type"):
            material["name"] = f"anno_prop_{str(rec['prop_type']).lower()}"
        if rec.get("dye_mask_enabled"):
            # The mask texture index is added by the texture-binding pass
            # below; keep the path here so an unbound mask is diagnosable.
            info["dyeMaskEnabled"] = True
            info["dyeMaskPath"] = rec.get("dye_mask", "")
        wind_ripple = rec.get("wind_ripple")
        if wind_ripple:
            info["windRipple"] = {
                "tiling": round(float(wind_ripple.get("tiling", 0.2)), 6),
                "speed": round(float(wind_ripple.get("speed", 1.0)), 6),
                "normalIntensity": round(
                    float(wind_ripple.get("normal_intensity", 0.2)), 6),
                "meshIntensity": round(
                    float(wind_ripple.get("mesh_intensity", 0.2)), 6),
                "texture": wind_ripple.get("texture", ""),
            }
        if (not info["shaderMapped"] and rec.get("material_source") == "PRP"
                and rec.get("prop_type")):
            # PRP props carry no ShaderID: <Type> picks the .fx
            # (prop_plant.fx, prop_decal.fx, ...). The names deliberately
            # differ from the viewer's liquid/glass/decal kinds.
            prop = prop_shader(game, rec["prop_type"], install_root=install_root)
            if prop:
                info["shaderName"], info["shaderFx"], info["shaderMapped"] = prop
                info["shaderEffectPath"] = prop[2]
                info["shaderEffectName"] = str(rec["prop_type"])
        _dbg("shader", "material shader" if info["shaderMapped"]
             else "material shader UNMAPPED: drawn as default PBR",
             trace_id=trace_id, game=game, model=model_path, material=index,
             name=info["materialName"], shader_id=info["shaderId"],
             shader=info["shaderName"] or "?", fx=info["shaderFx"] or "?",
             source=info["materialSource"],
             textures=[str(f) for f, _r, _x in rec.get("texture_references", ())])
        info["alphaMode"] = material.get("alphaMode", "OPAQUE")
        info["alphaCutoff"] = material.get("alphaCutoff")
        info["doubleSided"] = material.get("doubleSided", False)
        if shader != 7 and material["name"] != "anno_cutout" and not info.get("terrainDecal"):
            # albedo = diffuse x cDiffuseColor; DIFFUSE_ENABLED=0 samples a constant 0.5 instead of the texture
            color = material_colour.linear(game, rec["color"] or (1.0, 1.0, 1.0))
            scale = 0.5 if rec["enabled"] == "0" else 1.0
            pbr["baseColorFactor"] = [round(c * scale, 6) for c in color] + [1.0]
        # cOpacity is the material's transparency; it used to be dropped.
        try:
            opacity = float(rec.get("opacity"))
        except (TypeError, ValueError):
            opacity = None
        if opacity is not None and 0.0 <= opacity < 1.0:
            factor = list(pbr.get("baseColorFactor") or [1.0, 1.0, 1.0, 1.0])
            factor[3] = round(max(0.0, min(1.0, float(factor[3]) * opacity)), 6)
            pbr["baseColorFactor"] = factor
            if material.get("alphaMode", "OPAQUE") == "OPAQUE":
                material["alphaMode"] = "BLEND"
            info["opacity"] = opacity
        cloth_fields = [str(field) for field, _raw, _res in rec.get("texture_references", ())
                        if str(field).lower().startswith("ccloth")]
        if cloth_fields or rec.get("cloth_sim"):
            # Cloth (sails, banners, awnings) draws both faces in the
            # engine: a single sheet with no back side. A <Clothes> entry
            # is cloth even when its material names only a diffuse.
            info["cloth"] = True
            _dbg("materials", "cloth material: drawn two-sided",
                 trace_id=trace_id, model=model_path, fields=cloth_fields,
                 clothes_entry=bool(rec.get("cloth_sim")))
            if str(game) in ("117", "1800") and rec.get("cloth_sim"):
                # The viewer runs the game's CPU cloth step on this mesh
                # (viewer_cloth: cloth_117, cloth_1800).
                info["clothSim"] = dict(rec["cloth_sim"], game=str(game))
                if cloth_sharing_117.ENTRY in rec["cloth_sim"]:
                    info["clothSim"][cloth_sharing_117.CFG] = cfg_path
        plant_wind = (plant_wind_1800.material_settings(
                          rec.get("prop_type"),
                          rec.get("engine_settings") or rec.get("prp_settings", ()))
                      if str(game) == "1800"
                      else plant_wind_117.material_settings(game, rec.get("shader"),
                                                            rec.get("model_plant")))
        if plant_wind and plant_wind.get("game") == "117":
            # model_grass/plant/tree.fx ComputeWind: gusts read cNoiseTex2 and cWindTex.
            if texture_loader is not None and not plant_wind["river"]:
                for key, role, path in (
                        ("noiseTexture", "water_noise", engine_water_file(game, "noise")),
                        ("gustTexture", "plant_wind_gust", plant_wind_117.GUST_TEXTURE)):
                    texture = _extra_texture_index(
                        role, path, texture_loader, cfg_path, add_texture, texture_cache,
                        trace_id, model_path)
                    if texture is not None:
                        plant_wind[key] = texture
            info["plantWind"] = plant_wind
            _dbg("materials", "117 plant wind material", trace_id=trace_id, model=model_path,
                 **plant_wind)
        elif plant_wind:
            # The viewer sways the mesh like prop_plant.fx / prop_grass.fx;
            # FARM_FIELD_WIND gusts read the engine noise (cNoiseTex2).
            if plant_wind["farmField"] and texture_loader is not None:
                noise = _extra_texture_index(
                    "water_noise", engine_water_file(game, "noise"), texture_loader, cfg_path,
                    add_texture, texture_cache, trace_id, model_path)
                if noise is not None:
                    plant_wind["noiseTexture"] = noise
            tint = (plant_wind_1800.prop_tint_source(
                        rec.get("engine_settings") or rec.get("prp_settings", ()))
                    if plant_wind["diffuseTint"] and texture_loader is not None else None)
            if tint:
                index = _extra_texture_index(
                    "prop_tint", tint["path"], texture_loader, cfg_path, add_texture,
                    texture_cache, trace_id, model_path)
                size = _png_source_size(texture_loader(tint["path"], cfg_path))
                if index is not None and size:
                    plant_wind["propTint"] = {"texture": index, "size": size,
                                              "tiling": tint["tiling"],
                                              "intensity": tint["intensity"]}
            info["plantWind"] = plant_wind
            factor = (material.get("pbrMetallicRoughness") or {}).get("baseColorFactor")
            if not plant_wind["diffuseTint"] and factor:
                # Grass and decal-detail albedo ignore cDiffuseColor.
                factor[:3] = [1.0, 1.0, 1.0]
            _dbg("materials", "plant wind material", trace_id=trace_id, model=model_path,
                 material=index, **{key: value for key, value in plant_wind.items()})
        if str(game) == prop_colors_1800.GAME and rec.get("prop_colors"):
            prop_colors_1800.note(material, info, rec["prop_colors"])
        if texture_loader is not None and rec.get("multi_dye_palette"):
            columns = multi_dye_columns(
                texture_loader, rec["multi_dye_palette"], cfg_path,
                channels=rec.get("multi_dye_channels") or 1, trace_id=trace_id)
            if columns:
                info["multiDyeColumns"] = columns
                info["multiDyePalette"] = rec["multi_dye_palette"]
        if texture_loader is not None and rec.get("splat"):
            splat = splat_textures(rec["splat"], texture_loader, cfg_path,
                                   add_texture, texture_cache,
                                   trace_id=trace_id, model_path=model_path)
            if splat:
                info["splat"] = splat
        if texture_loader is not None and rec.get("alpha_fade"):
            fade = alpha_fade_textures(rec["alpha_fade"], texture_loader, cfg_path,
                                       add_texture, texture_cache,
                                       trace_id=trace_id, model_path=model_path)
            if fade:
                info["alphaFade"] = fade
        if rec.get("water"):
            info["water"] = water_settings(rec["water"], texture_loader, cfg_path,
                                           add_texture, texture_cache, game=game,
                                           trace_id=trace_id, model_path=model_path)
            if water_sheet and rec["water"].get("DIFFUSE_ENABLED"):
                info["water"]["diffuseTexture"] = water_sheet["index"]
        # 1800 model_water.fx:202 DISABLE_TEXTURE_SCROLL_SPEED.
        if rec.get("tex_scroll") and not (rec.get("water") and game == "1800"):
            info["texScroll"] = rec["tex_scroll"]
        if rec.get("flip_back_normal"):
            info["flipBackNormal"] = rec["flip_back_normal"] in ("1", "true")
        if rec.get("parallax") and not rec.get("water") and (
                rec.get("shader") in (1, 8, 24, 26)
                or (str(game) == "117" and rec.get("shader") == 19)):
            # Only shaders compiled with USE_HEIGHT_MAP run parallax mapping:
            # model_pbr.fx (8/24/26), decal_pbr.fx (1), 117 model_street.fx (19).
            # cLinearWrapSampler in 117's functions_parallax.fxh, clamp in 1800's.
            info["parallax"] = dict(rec["parallax"], wrap=str(game) == "117")
        room = window_interior_117.drawn(game, rec)
        if room and texture_loader is not None:
            # The mask is the night glow map, under the key it is bound with below.
            wall, mask = (path and _extra_texture_index(
                kind, path, texture_loader, cfg_path, add_texture, texture_cache,
                trace_id, model_path) for kind, path in (
                    ("window_wall", window_interior_117.wall_picture()),
                    ("night_glow", room["mask"])))
            if isinstance(wall, int) and isinstance(mask, int):
                info["windowInterior"] = {
                    "distance": room["distance"], "scale": room["scale"],
                    "offset": room["offset"], "wallTexture": wall, "maskTexture": mask}
        stone = terrain_stone_1800.drawn(game, rec)
        if stone and texture_loader is not None:
            stone = terrain_stone_1800.extras(
                stone, lambda role, path: _extra_texture_index(
                    role, path, texture_loader, cfg_path, add_texture, texture_cache,
                    trace_id, model_path))
            if stone:
                info["terrainStone"] = stone
        # An export has no use for the movement's pictures: it keeps the pieces whole.
        piece = None if standard_maps else vertex_animation_117.drawn(game, rec)
        if piece and texture_loader is not None:
            slots = {slot: _extra_texture_index(
                "pieces", piece[kind], texture_loader, cfg_path, add_texture, texture_cache,
                trace_id, model_path) for kind, slot in (
                    ("position", "positionTexture"), ("rotation", "rotationTexture"))}
            if None not in slots.values():
                info["vertexAnimation"] = {
                    **{key: value for key, value in piece.items()
                       if key not in ("position", "rotation")}, **slots}
        if texture_loader is not None:
            bound = set()
            bound_keys = {}
            unbound = []
            for field, raw, resolved in rec.get("texture_references", ()):
                low_field = str(field).lower()
                if "splat" in low_field:
                    # Splat layers tile in world space (splat_textures); bound
                    # as the model's own normal they would follow its UVs.
                    continue
                if low_field == "calphatex":
                    continue  # bound by alpha_fade_textures
                if low_field == "cwindrippletex":
                    if not rec.get("wind_ripple"):
                        continue  # default ripple map authored but effect off
                    role = "wind_ripple"
                elif low_field == "cclothrippletex":
                    if not rec.get("cloth_ripple"):
                        continue
                    role = "wind_ripple"
                elif low_field == "cheightmap" and "heightTexture" in info.get("alphaFade", {}):
                    if info.get("parallax") or info.get("materialBlendHeight"):
                        # The alpha fade already added cHeightMap; reuse it
                        # for the parallax / material-blend sampler.
                        info["heightMapTexture"] = info["alphaFade"]["heightTexture"]
                    continue
                elif low_field == "cheightmap":
                    if not (info.get("parallax") or info.get("materialBlendHeight")):
                        continue
                    role = "height_map"
                elif "normal" in low_field:
                    role = "normal"
                elif "metallic" in low_field or "rough" in low_field:
                    role = "metal"
                elif "dye" in low_field:
                    if not (rec.get("dye_mask_enabled") or info.get("multiDyeColumns")):
                        # A MULTI_DYE mask whose palette did not load is
                        # left unbound: tinting by the owner colour made
                        # every character's skin player-blue.
                        continue
                    role = "dye"
                elif "nightglow" in low_field:
                    if not rec.get("emissive"):
                        continue
                    # NIGHT_GLOW_ENABLED map: engine adds it only at night
                    # (model_common.fxh:474-511); it must not replace the
                    # day glow derived from the normal map's blue channel.
                    role = "night_glow"
                elif "glow" in low_field:
                    if not rec.get("emissive"):
                        continue
                    role = "glow"
                elif "ao" in low_field or "occlusion" in low_field:
                    role = "occlusion"
                else:
                    # Some maps (cHeightMap without parallax) have
                    # no viewer equivalent: say so once per field, as INFO.
                    seen_fields = _UNUSED_TEXTURE_FIELDS_LOGGED
                    if field not in seen_fields:
                        seen_fields.add(field)
                        _dbg("shader", "texture field has no viewer equivalent (logged once)",
                             trace_id=trace_id, model=model_path, material=index,
                             shader_id=info.get("shaderId"), field=field,
                             texture=resolved or raw, level="INFO")
                    continue
                if role in bound:
                    continue
                if is_engine_placeholder(resolved or raw) and not (
                        role == "height_map" and info.get("materialBlendHeight")):
                    # default_model_mask.png and friends are engine
                    # fallbacks, not the model's maps. The mask is flat
                    # 50% grey: bound as a metal map it made eyelash
                    # cards and trims half-metallic, i.e. dark spots.
                    # Material blending is the exception: its height factor
                    # samples cHeightMap even when the CFG uses the shipped
                    # default_height.png (GetMaterialBlendFactor).
                    continue
                key = (role, resolved or raw)
                if key not in texture_cache:
                    try:
                        png = texture_loader(resolved or raw, cfg_path)
                    except Exception as exc:  # noqa: BLE001
                        png = b""
                        _dbg_exception(
                            "materials", exc, trace_id=trace_id,
                            action="bind material texture", cfg=cfg_path,
                            model=model_path, texture=raw)
                    texture_cache[key] = add_texture(png) if png else None
                    texture_png[key] = png
                texture_index = texture_cache[key]
                if texture_index is None:
                    unbound.append(field)
                    continue
                bound.add(role)
                bound_keys[role] = key
                if role == "normal":
                    material["normalTexture"] = {"index": texture_index}
                elif role == "dye":
                    # No glTF slot for a dye mask: the viewer reads this
                    # custom index and multiplies the albedo by the dye.
                    info["dyeMaskTexture"] = texture_index
                elif role == "night_glow":
                    # cNightGlowMap: night-only emissive map (kept on the
                    # material extras for the night pass; glTF has no slot).
                    info["nightGlowTexture"] = texture_index
                elif role == "height_map":
                    # cHeightMap parallax / material-blend height sampler.
                    info["heightMapTexture"] = texture_index
                elif role == "wind_ripple":
                    # cWindRippleTex: ApplyWindRipplesVS/PS normal + mesh offset;
                    # cClothRippleTex: cloth_ripples.
                    info["windRippleTexture"] = texture_index
                elif role == "glow":
                    # Day glow mask (lit windows, lamps); glTF has no slot.
                    info["glowMaskTexture"] = texture_index
                elif role == "occlusion":
                    # SEPARATE_AO_TEXTURE / SPEC_OCCLUSION_TEX_ENABLED: glTF's
                    # own occlusion slot (R channel), not the metal alpha.
                    material["occlusionTexture"] = {"index": texture_index}
                else:
                    pbr["metallicRoughnessTexture"] = {
                        "index": texture_index}
                _dbg("materials", "bound material texture", trace_id=trace_id,
                     model=model_path, field=field, role=role,
                     texture=resolved or raw)
            if rec.get("material_blend"):
                # model_common.fxh:670-681/762-808: second diffuse and normal
                # layers (c2ndModelDiffTex / c2ndModelNormalTex).
                for key, field, path in (
                        ("secondDiffuseTexture", "second_diffuse",
                         rec.get("second_diffuse")),
                        ("secondNormalTexture", "second_normal",
                         rec.get("second_normal"))):
                    if not path:
                        continue
                    texture_index = _extra_texture_index(
                        field, path, texture_loader, cfg_path, add_texture,
                        texture_cache, trace_id, model_path)
                    if texture_index is not None:
                        info[key] = texture_index
            if "metal" in bound:
                _standard_metal_roughness(
                    material, info, rec, bound, bound_keys, texture_png, orm_cache,
                    add_texture, trace_id=trace_id, model_path=model_path,
                    standard_maps=standard_maps)
            if rec.get("emissive") and "normal" in bound:
                # Engine day glow is always the normal map's blue channel,
                # after FixBC7GlowArtifacts (model_common.fxh:428-438), even
                # when a night-glow map is also bound.
                glow_key = ("glow-from-normal", bound_keys["normal"])
                if glow_key not in texture_cache:
                    png = normal_glow_png(texture_png.get(bound_keys["normal"]) or b"")
                    texture_cache[glow_key] = add_texture(png) if png else None
                if texture_cache[glow_key] is not None:
                    info["glowMaskTexture"] = texture_cache[glow_key]
                    info["glowMaskSource"] = "normal blue"
            if "normal" in bound:
                _standard_normal(material, info, texture_png, bound_keys["normal"],
                                 normal_cache, add_texture, standard_maps)
            info["boundMaterialTextures"] = sorted(bound)
            info["unboundMaterialTextures"] = unbound
        if "metallicRoughnessTexture" not in pbr and rec.get("metallic") is None:
            # glTF's metallicFactor defaults to 1 (RDM4 writes 1 too): with no
            # metal map, plants and untextured parts imported as full metal.
            pbr["metallicFactor"] = 0.0
        # GLOW_ENABLED lights only where a glow mask says. A bare glTF
        # emissiveFactor glows the whole surface: Blender drew every prop
        # (barrels, fences, tables) flat white, the viewer washed it out.
        if "emissiveFactor" in material:
            if isinstance(info.get("glowMaskTexture"), int):
                material["emissiveTexture"] = {"index": info["glowMaskTexture"]}
            else:
                material.pop("emissiveFactor")
                _dbg("materials", "emissive dropped: no glow mask", trace_id=trace_id,
                     model=model_path, material=index)
        if rec.get("uv_transform"):
            _bind_uv_transform(doc, material, info, rec["uv_transform"],
                               trace_id=trace_id, model_path=model_path)
    # A model shown on its own; a package gives each placed one its own number.
    model_random.choose(glb_materials, model_random.for_model(
        game or shader_sources.current_game(), cfg_path or "", model_path))
    prop_colors_1800.choose(glb_materials, cfg_path or "", model_path)
    if doc.get("buffers"):
        doc["buffers"][0]["byteLength"] = len(pieces)
    return doc, pieces


def _png_source_size(png):
    """[width, height] of the game texture a decoded PNG came from: its
    ``annoSourceSize`` text (anno_asset_browser fits textures to 1024), else
    the PNG's own size; None for no image."""
    if not png:
        return None
    try:
        from PIL import Image
        image = Image.open(io.BytesIO(png))
    except Exception:  # noqa: BLE001 - a broken payload simply has no size
        return None
    text = str(getattr(image, "text", {}).get("annoSourceSize", ""))
    try:
        width, height = (int(part) for part in text.split("x"))
        return [width, height]
    except ValueError:
        return [image.width, image.height]


PREFETCH_WORKERS = 6
_PREFETCH_ROLES = ("normal", "metallic", "rough", "dye", "glow", "ao", "occlusion",
                   "ripple")


def _prefetch_textures(records, texture_loader, cfg_path, standard_maps=True):
    """Decode the material maps of *records* in parallel before binding.

    The binding loop below asks for them one at a time, and for an export each
    is a DDS decode plus a PNG encode (117 residence_tier03_estate01: 53 maps,
    8.5 s in series). Pillow releases the GIL for both, and the loader keeps
    what it made per file, so the loop then finds them ready. A map that fails here fails again there and is logged
    by the loop.
    """
    if texture_loader is None or not records:
        return
    paths = []
    for rec in records:
        for field, raw, resolved in rec.get("texture_references", ()) or ():
            low = str(field).lower()
            if "splat" in low or not any(role in low for role in _PREFETCH_ROLES):
                continue
            path = resolved or raw
            if path and not is_engine_placeholder(path):
                paths.append(path)
        if rec.get("material_blend"):
            for name in ("second_diffuse", "second_normal"):
                path = rec.get(name)
                if path and not is_engine_placeholder(path):
                    paths.append(path)
    paths = list(dict.fromkeys(paths))
    if len(paths) < 2:
        return

    def load(path):
        try:
            return texture_loader(path, cfg_path) or b""
        except Exception:  # noqa: BLE001 - the binding loop reports it
            return b""

    def derive(job):
        # The standard maps the loop builds from these PNGs (memoized by
        # their bytes, so the loop then finds them made): ~100 ms per
        # 1024 px normal and ~80 ms per ORM, otherwise one after another.
        try:
            job[0](*job[1:])
        except Exception:  # noqa: BLE001 - the binding loop reports it
            pass

    import concurrent.futures
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=min(PREFETCH_WORKERS, len(paths)),
            thread_name_prefix="texture-prefetch") as pool:
        pngs = dict(zip(paths, pool.map(load, paths)))
        jobs = []
        for rec in records:
            normal = metal = b""
            for field, raw, resolved in rec.get("texture_references", ()) or ():
                low = str(field).lower()
                png = pngs.get(resolved or raw, b"")
                if not png or "splat" in low:
                    continue
                if "normal" in low and not normal:
                    normal = png
                elif ("metallic" in low or "rough" in low) and not metal:
                    metal = png
            if normal:
                if standard_maps:
                    jobs.append((gltf_normal_png, normal))
                if rec.get("emissive"):
                    jobs.append((normal_glow_png, normal))
            if metal and standard_maps:
                jobs.append((gltf_orm_png, metal, normal, rec.get("glossiness")))
        list(pool.map(derive, list(dict.fromkeys(jobs))))


def _extra_texture_index(kind, raw, texture_loader, cfg_path, add_texture, texture_cache,
                         trace_id, model_path):
    """GLB texture index of a *kind* texture outside the glTF slots, or None.

    Cached per (kind, path) so a texture shared by several materials of the
    model is added once; a failed load is logged and cached as None.
    """
    key = (kind, raw)
    if key not in texture_cache:
        try:
            png = texture_loader(raw, cfg_path)
        except Exception as exc:  # noqa: BLE001 - one texture must not stop the model
            png = b""
            _dbg_exception("materials", exc, trace_id=trace_id,
                           action=f"load {kind} texture", cfg=cfg_path,
                           model=model_path, texture=raw)
        texture_cache[key] = add_texture(png) if png else None
    return texture_cache[key]


def splat_textures(splat, texture_loader, cfg_path, add_texture, texture_cache,
                   trace_id="", model_path=""):
    """GLB texture indices for a splat-map ground (cfg_text.splat_record).

    Returns ``{"mapTexture", "layers": [{"channel", "texture", "tiling"}],
    "worldTiling", "mixAlbedo"}``, or None when the splat map itself does not
    load (the ground then keeps its plain diffuse).  A layer whose texture is
    missing is left out, so its mask channel takes no weight.
    """
    def index_of(raw):
        return _extra_texture_index("splat", raw, texture_loader, cfg_path, add_texture,
                                    texture_cache, trace_id, model_path)

    map_index = index_of(splat["map"])
    if map_index is None:
        _dbg("materials", "splat map not loaded: ground keeps its plain diffuse",
             trace_id=trace_id, model=model_path, texture=splat["map"])
        return None
    layers, missing = [], []
    for layer in splat["layers"]:
        texture = index_of(layer["diffuse"])
        if texture is None:
            missing.append(layer["diffuse"])
            continue
        entry = {"channel": layer["channel"], "texture": texture,
                 "tiling": round(float(layer["tiling"]), 6)}
        # SPLAT_MAP_ENABLED: the layer's normal map carries its normal XY and
        # gloss in alpha (model_common.fxh GetSplatMapShading :1302-1324).
        normal_raw = (layer.get("normal") or "").strip()
        if normal_raw:
            normal_index = index_of(normal_raw)
            if normal_index is not None:
                entry["normalTexture"] = normal_index
        layers.append(entry)
    _dbg("materials", "splat ground bound", trace_id=trace_id, model=model_path,
         layers=len(layers), missing=missing, world_tiling=splat["world_tiling"],
         mix_albedo=splat["mix_albedo"],
         normal_layers=sum(1 for layer in layers if "normalTexture" in layer),
         mix_normal=splat.get("mix_normal", False),
         level="WARN" if missing or not layers else "INFO")
    if not layers:
        return None
    return {"mapTexture": map_index, "layers": layers,
            "worldTiling": bool(splat["world_tiling"]),
            "mixAlbedo": bool(splat["mix_albedo"]),
            "mixNormal": bool(splat.get("mix_normal"))}


def alpha_fade_textures(fade, texture_loader, cfg_path, add_texture, texture_cache,
                        trace_id="", model_path=""):
    """GLB texture indices for a decal edge fade (cfg_text.alpha_fade_record).

    Returns ``{"alphaTexture", "heightTexture"?, "low", "high"}`` or None when
    the alpha texture does not load (the decal then keeps its plain alpha).
    A height map that does not load falls back to the plain smoothstep fade.
    """
    def index_of(raw):
        return _extra_texture_index("alpha_fade", raw, texture_loader, cfg_path, add_texture,
                                    texture_cache, trace_id, model_path)

    alpha_index = index_of(fade["alpha"])
    height_index = index_of(fade["height"]) if fade.get("height") else None
    missing = [raw for raw, index in ((fade["alpha"], alpha_index),
                                      (fade.get("height"), height_index))
               if raw and index is None]
    _dbg("materials", "decal alpha fade bound", trace_id=trace_id, model=model_path,
         alpha=fade["alpha"], height=fade.get("height"), missing=missing,
         mode="height" if height_index is not None else "smoothstep",
         level="WARN" if missing else "INFO")
    if alpha_index is None:
        return None
    result = {"alphaTexture": alpha_index,
              "low": round(float(fade["low"]), 6), "high": round(float(fade["high"]), 6)}
    if height_index is not None:
        result["heightTexture"] = height_index
    return result


def water_settings(water, texture_loader, cfg_path, add_texture, texture_cache,
                   game="1800", trace_id="", model_path=""):
    """model_water.fx settings for the viewer (cfg_text.water_record) plus
    GLB texture indices of its flow map (``flowTexture``, FLOW_MAP_ENABLED)
    and the engine's foam and noise maps (``foamTexture``, ``noiseTexture``:
    cWaterFoamMap, cNoiseTex2 of *game*, water_waves.engine_water_file) and an
    1800 material's detail maps (model_water_1800); a texture that does not
    load is left out and the shader runs without it."""
    settings = {name: round(float(value), 6) if isinstance(value, float) else value
                for name, value in water.items() if name != "flow" and name not in DETAIL_TEXTURES}
    if texture_loader is None:
        return settings

    def index_of(kind, raw):
        return _extra_texture_index(kind, raw, texture_loader, cfg_path, add_texture,
                                    texture_cache, trace_id, model_path)

    wanted = (("flowTexture", "water_flow", water.get("flow") or ""),
              ("foamTexture", "water_foam", engine_water_file(game, "foam")),
              ("noiseTexture", "water_noise", engine_water_file(game, "noise")),
              *((slot, role, water.get(name) or "")
                for name, (slot, role) in DETAIL_TEXTURES.items()))
    missing = []
    for slot, kind, raw in wanted:
        index = index_of(kind, raw) if raw else None
        if index is not None:
            settings[slot] = index
        elif raw:
            missing.append(raw)
    _dbg("materials", "water material bound", trace_id=trace_id, model=model_path, game=game,
         flow=water.get("flow") or None, foam="foamTexture" in settings,
         noise="noiseTexture" in settings, missing=missing,
         reflectivity=settings.get("cBaseReflectivity"), depth=settings.get("cWaterDepth"),
         level="WARN" if missing else "INFO")
    return settings


def multi_dye_columns(texture_loader, palette_path, cfg_path, channels=1, trace_id=""):
    """The colour variations of a palette: per variation one colour per mask channel.

    The palette (cMultiDyeColorVariationTex) is a tiny image: row N is the
    colours of mask channel N (117 skin: row 0 skin tones, row 1 hair), each
    column one variation.  Which one a placed model takes is model_random's.
    Returns raw 0..1 triples (the engine texel-fetches them unconverted and multiplies
    the linear albedo) for the first *channels* rows (MULTI_DYE_CHANNEL_COUNT,
    at most 2), or [] when the palette cannot be read.
    """
    try:
        png = texture_loader(palette_path, cfg_path)
        if not png:
            return []
        from PIL import Image
        image = Image.open(io.BytesIO(png)).convert("RGB")
    except Exception as exc:  # noqa: BLE001 - the mask stays unbound, logged
        _dbg_exception("materials", exc, trace_id=trace_id, action="read multi-dye palette",
                       palette=palette_path, cfg=cfg_path)
        return []
    width, height = image.size
    _dbg("materials", "multi-dye palette read", trace_id=trace_id, palette=palette_path,
         size=f"{width}x{height}")
    return [[[round(channel / 255.0, 4) for channel in image.getpixel((column, row))]
             for row in range(min(channels, 2, height))] for column in range(width)]


def rdm_material_names(data):
    """Material names from an RDM tail, in material-slot order.

    Each record starts with a little-endian name length and a ``1`` marker;
    Anno material names can be as short as four characters (Wall, Roof,
    Wood, Props), so no printable-run length heuristic is used.
    """
    if len(data) < 40 or data[:3] != b"RDM":
        return []
    header = struct.unpack_from("<10I", data, 0)
    tail_start = header[9]
    if not 0 < tail_start < len(data):
        return []
    tail = data[tail_start:]
    names = []
    position = 0
    while position + 8 <= len(tail):
        length = struct.unpack_from("<I", tail, position)[0]
        if (3 <= length <= 128
                and struct.unpack_from("<I", tail, position + 4)[0] == 1):
            raw = tail[position + 8:position + 8 + length]
            if len(raw) == length and all(32 <= char < 127 for char in raw):
                text = raw.decode("ascii").strip()
                if text and text not in names:
                    names.append(text)
                    position += 8 + length
                    continue
        position += 1
    return names
