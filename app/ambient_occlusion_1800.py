"""Anno 1800's ambient occlusion numbers, and which materials take part in it.

The darkening itself is the game's ``ambient_ssao.fx`` (ssao_shader_1800).
This module reads what Anno1800.exe feeds it: the settings constructor
0x141c34cd0, the constant buffer writer 0x141dc4120 and the jitter generator
0x141dc3db0. Every number is read from the installed executable or from the
game's files; one that is NOT FOUND is reported and turns the effect off.
"""
from __future__ import annotations

import re
import struct
from dataclasses import dataclass
from xml.etree import ElementTree

import clip_pose
import engine_runtime
import occlusion_numbers
import shader_sources

GAME = "1800"
_SETTINGS_FILE = "data/config/engine/enginesettings/default.xml"
_PROP_NORMALS = "data/shaders/fx/prop_simple_pbr.fx"

# CEngineSettings constructor: field -> (instruction, bytes before the float).
_SETTINGS = {
    "radius": (0x141C34E8D, "c78728010000"),
    "bias": (0x141C34E97, "c7872c010000"),
    "power": (0x141C34EA1, "c78730010000"),
    "sharpness": (0x141C34EAB, "c78734010000"),
    "near_sharpness": (0x141C34EB5, "48c78738010000"),
    "far_depth": (0x141C34EC0, "c78740010000"),
    "small_scale": (0x141C34ECA, "c78744010000"),
    "large_scale": (0x141C34ED4, "c78748010000"),
    "foreground": (0x141C34EDE, "c7874c010000"),
    "background": (0x141C34EE8, "c78750010000"),
    "camera_near": (0x140B50F7D, "c74350"),
}
# Literals of the constant buffer writer: name -> (load, bytes before the address).
_LITERALS = {
    "one": (0x141DC4142, "f30f1035"),
    "four": (0x141DC4253, "f30f102d"),
    "minus_one": (0x141DC425E, "f30f1025"),
    "epsilon": (0x141DC4269, "f3440f100d"),
    "half": (0x141DC4276, "f30f103d"),
    "minus_two": (0x141DC4318, "f30f590d"),
    "radius_scale": (0x141DC4347, "f30f5905"),
    "fifth": (0x141DC4375, "f3440f1005"),
    "two_fifths": (0x141DC43DF, "f30f5905"),
    "power_max": (0x141DC440D, "f30f100d"),
    "near_depth_scale": (0x141DC4494, "f30f5915"),
    "large_factor": (0x141DC4529, "f30f1015"),
    "two_pi": (0x141DC3E04, "f3440f1015"),
}
# Quality function 0x14f8db900 for Lighting 2 and 3, the menu's best.
_COUNTS = {
    "directions": (0x14F8DB975, "c78754010000", 4),
    "steps": (0x14F8DB97F, "c78758010000", 4),
    "kernel": (0x14F8DB989, "c7875c010000", 4),
    "adaptive": (0x14F8DB993, "c68760010000", 1),
    # Rows of the jitter table, and the C runtime's srand/rand.
    "rows": (0x141DC3DFF, "bf", 4),
    "seed": (0x141DC3DCF, "b9", 4),
    "multiplier": (0x1443F7AB5, "694828", 4),
    "increment": (0x1443F7ABC, "81c1", 4),
    "shift": (0x1443F7AC5, "c1e9", 1),
    "mask": (0x1443F7AC8, "81e1", 4),
    # View distance level of the "ultra high" preset 0x140a6ee10.
    "view_distance": (0x140A6F0A5, "c6400b", 1),
}
_RANDOM_RANGE = (0x141DC3DF6, "f2440f100d")   # movsd: a double

# Model category function 0x141cab7b0: the ShaderIDs of the depth pre-pass.
_MODEL_IDS = {
    "single": (0x141CAB926, "83f9", 1),
    "from": (0x141CAB92B, "83c1", 1),      # add ecx, -18
    "more": (0x141CAB92E, "83f9", 1),      # cmp ecx, 1: 18 and 19
}
_SKIP_BIT = (0x141CAB920, "0fbae2", 1)     # RenderPropertyFlags bit of 0x141cab7b0
_KEPT_FLAGS = (0x141CC5E80, "816338", 4)
# Prop category function 0x141d82b70: two ranges of types and a single one.
_PROP_TYPES = {
    "low": (0x141D82C1B, "8d41", 1),       # lea eax, [rcx-1]
    "low_more": (0x141D82C1E, "83f8", 1),
    "high": (0x141D82C23, "8d41", 1),
    "high_more": (0x141D82C26, "83f8", 1),
    "last": (0x141D82C2E, "83f9", 1),
}
_PROP_TYPE_NAMES = 0x1451F17F0
_PROP_TYPE_COUNT = 9


@dataclass(frozen=True)
class OcclusionRules(occlusion_numbers.OcclusionNumbers):
    """The numbers of 0x141dc4120, and the materials that take part."""
    model_ids: frozenset
    prop_types: frozenset     # lower-case names
    skip_flag: int
    prop_cutoff: float

    def casts(self, info):
        """Whether a material is in the depth the occlusion is computed from.

        The ground is: in the game it is the terrain, here the ground decals
        lie where that terrain would be and stand in for it.
        """
        info = info or {}
        prop = str(info.get("prop_type") or "").strip().lower()
        if prop:
            return prop in self.prop_types or bool(info.get("force_z_pre_pass"))
        if info.get("terrain_decal"):
            return True
        return (info.get("shader_id") in self.model_ids
                and not _flags(info.get("cfg_path")) & self.skip_flag)

    def receives(self, info):
        """Whether a material's shader samples the occlusion."""
        info = info or {}
        effect = info.get("shader_effect")
        defines = shader_sources.effect_defines(GAME, effect) if effect else None
        if defines is None or "DISABLE_SSAO_SAMPLING" in defines:
            return False
        return bool(info.get("prop_type")) or not (
            _flags(info.get("cfg_path")) & self.skip_flag)

    def cutoff(self, info, cutoff):
        """Alpha limit in the depth pass: the forced SimplePBR props have their own."""
        prop = str((info or {}).get("prop_type") or "").strip().lower()
        return self.prop_cutoff if prop and prop not in self.prop_types else cutoff


_CACHE = {}


def rules(install_root=None):
    """The :class:`OcclusionRules`, or None when a number is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        _CACHE[root] = _read_rules(engine_runtime.open_reader(GAME, root))
    return _CACHE[root]


def _read_rules(reader):
    def label(name):
        return "Occlusion" + name.title().replace("_", "")

    def integers(table):
        return {name: reader.immediate(at, form, size, label(name))
                for name, (at, form, size) in table.items()}

    settings = {name: reader.immediate_float(at, form, label(name))
                for name, (at, form) in _SETTINGS.items()}
    literals = {name: reader.rip_float(at, form, label(name))
                for name, (at, form) in _LITERALS.items()}
    counts, models, props = (integers(table) for table in (_COUNTS, _MODEL_IDS, _PROP_TYPES))
    skip_bit = reader.immediate(*_SKIP_BIT, "OcclusionSkipBit")
    kept = reader.immediate(*_KEPT_FLAGS, "RenderPropertyFlagsMask")
    # The near sharpness store is 64 bits wide: its upper half is near_depth.
    settings["near_depth"] = 0.0 if settings["near_sharpness"] is not None else None
    random_range = _double(reader, *_RANDOM_RANGE)
    names = _prop_type_names(reader)
    cutoff = shader_sources.source_number(
        GAME, _PROP_NORMALS, r"psPropNormalsDepth\(.*?clip\(\s*alphaSample\s*-\s*([0-9.]+)\s*\)",
        "OcclusionPropAlpha", flags=re.S)
    found = [*settings.values(), *literals.values(), *counts.values(), *models.values(),
             *props.values(), skip_bit, kept, random_range, names, cutoff]
    if None in found:
        return None
    far = _view_distance(counts["view_distance"])
    if far is None:
        return None
    low, high = -props["low"], -props["high"]
    types = {*range(low, low + props["low_more"] + 1),
             *range(high, high + props["high_more"] + 1), props["last"]}
    first = -models["from"]
    return OcclusionRules(
        settings=settings, literals=literals,
        directions=counts["directions"], steps=counts["steps"], kernel=counts["kernel"],
        adaptive=bool(counts["adaptive"]),
        jitter=occlusion_numbers.jitter(counts, literals["two_pi"], random_range),
        camera_far=far,
        model_ids=frozenset({models["single"], *range(first, first + models["more"] + 1)}),
        prop_types=frozenset(names[index] for index in types if index < len(names)),
        skip_flag=(1 << skip_bit) & kept, prop_cutoff=cutoff)


def _bytes(reader, address, length):
    executable = reader.executable
    return executable.read(address, length)[0] if executable is not None else None


def _double(reader, instruction, form_hex):
    """Double a RIP-relative ``movsd`` reads, or None."""
    form = bytes.fromhex(form_hex)
    code = _bytes(reader, instruction, len(form) + 4)
    if code is None or not code.startswith(form):
        return None
    target = instruction + len(code) + struct.unpack("<i", code[len(form):])[0]
    raw = _bytes(reader, target, 8)
    return struct.unpack("<d", raw)[0] if raw else None


def _prop_type_names(reader):
    """Lower-case names of the prop types, by number, or None."""
    names = []
    for index in range(_PROP_TYPE_COUNT):
        raw = _bytes(reader, _PROP_TYPE_NAMES + 8 * index, 8)
        text = _bytes(reader, struct.unpack("<Q", raw)[0], 32) if raw else None
        if text is None:
            return None
        names.append(text.split(b"\0")[0].decode("latin-1").lower())
    return names


def _view_distance(level):
    """Camera far distance of a view distance level, or None."""
    text = shader_sources.source_text(GAME, _SETTINGS_FILE)
    try:
        found = ElementTree.fromstring(text or "").findtext(
            f"ViewDistance/QualityLevel{level}/ViewDistance")
        return float(found)
    except (ElementTree.ParseError, TypeError, ValueError):
        return None


def _flags(cfg_path):
    """RenderPropertyFlags of a model's CFG (0 without a CFG)."""
    text = shader_sources.source_text(GAME, cfg_path) if cfg_path else None
    return clip_pose.render_flags(text) or 0
