"""The games' sun shadow numbers and the light-space box their map covers.

Everything is read from the loaded game: ``functions_shadow.fxh`` (depth bias
and the caster's normal offset, the same code in both games), ``shadow.fx``
(depth margin) and the shaders that cast. The soft-shadow sample table is
written by Anno1800.exe sub_141ea0830 and Anno117.exe 0x1425e41e0.
"""
from __future__ import annotations

import math
from dataclasses import dataclass

import engine_runtime
import lamp_shadow_rules_117
import shader_sources

_SHADOW_CODE = "data/shaders/include/functions_shadow.fxh"
_FLOAT = r"([0-9]*\.?[0-9]+)f?"
# The shader line that casts a model: its last-but-one argument is the offset.
_MODEL_CASTER = {
    "1800": ("data/shaders/include/model_footer.fxh", r"vsObj2ShadowNormalOffsetBias\("),
    "117": ("data/shaders/include/model_base.fxh", r"vsObj2ShadowNormalOffsetBiasEx\("),
}
_PLANT_CASTER = ("data/shaders/fx/prop_plant.fx", r"vsObj2ShadowNormalOffsetBias\(")
# Only prop_plant.fx offsets its props; the other prop shaders and the cloth
# call vsObj2Shadow, which moves nothing.
_PLAIN_CASTERS = frozenset({"cloth", "cloth.fx"})

# Anno1800.exe .rdata floats sub_141ea0830 stores as (x, y) rows. Its 16th row
# is left out: its address is not settled and no shader takes that many samples.
_SAMPLE_ADDRESSES = (
    (0x14550E0F8, 0x14550E118), (0x14550E17C, 0x14550E0A0), (0x14550E158, 0x14550D6D4),
    (0x14550E0D0, 0x14550D758), (0x14550D830, 0x14550E0C8), (0x14550D6EC, 0x14550E130),
    (0x14550D71C, 0x14550D7B0), (0x14550D5F4, 0x14550E188), (0x14550D714, 0x14550D550),
    (0x14550D7F8, 0x14550D69C), (0x14550E0F4, 0x14550E190), (0x14550E170, 0x14550E14C),
    (0x14550E148, 0x14550E110), (0x14550E164, 0x14550D748), (0x14550D5D0, 0x14550D628))


@dataclass(frozen=True)
class ShadowRules:
    """One game's numbers; every field was read, none is a default."""
    bias_scale: float        # zBias = scale * averageLength ^ power
    bias_power: float
    slope_scale: float       # maxScaling of the caster's normal offset
    slope_power: float
    model_offset: float      # normalOffsetScale of the model shaders
    plant_offset: float
    depth_margin: float      # zOffset around the scene's depth range
    samples: tuple           # soft-shadow rows after the centre tap; () unread

    def depth_bias(self, box):
        """The receiver bias of a map covering *box*, in its 0..1 depth."""
        average = (box.width + box.height) * 0.5
        return self.bias_scale * average ** self.bias_power

    def caster_offset(self, info):
        """How far a material's grazing faces are pushed along the light."""
        info = info or {}
        prop = str(info.get("prop_type") or "").strip().lower()
        if prop:
            scale = self.plant_offset if prop == "plant" else 0.0
        elif str(info.get("shader_name") or "").strip().lower() in _PLAIN_CASTERS:
            scale = 0.0
        else:
            scale = self.model_offset
        return scale * self.slope_scale


@dataclass(frozen=True)
class LightBox:
    """Bounds of the shadow map in the light's view space (depth = -z)."""
    left: float
    right: float
    bottom: float
    top: float
    near: float
    far: float

    @property
    def width(self):
        return self.right - self.left

    @property
    def height(self):
        return self.top - self.bottom


def rules(game, read=None, install_root=None):
    """*game*'s :class:`ShadowRules`, or None when a number is NOT FOUND."""
    game = str(game)
    if game not in _MODEL_CASTER:
        return None

    def number(path, pattern, name, group=1):
        return shader_sources.source_number(game, path, pattern, name,
                                            read=read, group=group)

    bias = rf"zBias\s*=\s*{_FLOAT}\s*\*\s*AbsPow\(\s*avgLength\s*,\s*{_FLOAT}\s*/\s*{_FLOAT}\s*\)"
    # 1800 writes pow(slopeScale, 3), 117 Pow3(slopeScale).
    slope = (rf"pow\(\s*slopeScale\s*,\s*{_FLOAT}\s*\)\s*\*\s*maxScaling"
             if game == "1800" else r"Pow(\d)\(\s*slopeScale\s*\)\s*\*\s*maxScaling")
    # normalWS, <offset>[, partition]); of the last argument list.
    offset = rf"[^;]*?normalWS\s*,\s*{_FLOAT}\s*[,)]"
    model_path, model_call = _MODEL_CASTER[game]
    found = {
        "bias_scale": number(_SHADOW_CODE, bias, "ShadowBiasScale"),
        "power_top": number(_SHADOW_CODE, bias, "ShadowBiasPower", 2),
        "power_bottom": number(_SHADOW_CODE, bias, "ShadowBiasRoot", 3),
        "slope_scale": number(_SHADOW_CODE, rf"maxScaling\s*=\s*{_FLOAT}", "ShadowSlopeScale"),
        "slope_power": number(_SHADOW_CODE, slope, "ShadowSlopePower"),
        "model_offset": number(model_path, model_call + offset, "ShadowModelOffset"),
        "depth_margin": number("data/shaders/fx/shadow.fx",
                               rf"float\s+zOffset\s*=\s*{_FLOAT}", "ShadowDepthMargin"),
        # Anno 117 has no prop shader of its own: its plants are models.
        "plant_offset": (number(_PLANT_CASTER[0], _PLANT_CASTER[1] + offset,
                                "ShadowPlantOffset") if game == "1800" else 0.0),
    }
    if None in found.values():
        return None
    return ShadowRules(
        bias_scale=found["bias_scale"],
        bias_power=found["power_top"] / found["power_bottom"],
        slope_scale=found["slope_scale"], slope_power=found["slope_power"],
        model_offset=found["model_offset"], plant_offset=found["plant_offset"],
        depth_margin=found["depth_margin"],
        samples=(_sample_rows if game == "1800" else
                 lamp_shadow_rules_117.sun_samples)(install_root))


def _sample_rows(install_root=None):
    root = install_root or engine_runtime.installed_root("1800")
    reader = engine_runtime.open_reader("1800", root)
    rows = tuple((reader.float(x, f"ShadowSampleX{index}"),
                  reader.float(y, f"ShadowSampleY{index}"))
                 for index, (x, y) in enumerate(_SAMPLE_ADDRESSES))
    return () if any(None in row for row in rows) else rows


def _transform(matrix, point):
    x, y, z = point
    return [matrix[i] * x + matrix[4 + i] * y + matrix[8 + i] * z + matrix[12 + i]
            for i in range(4)]


def fit_box(light_view, low, high, camera_corners, margin):
    """The part of the scene box *low*..*high* that the camera sees.

    shadow.fx csCalculateShadowMatrices: X and Y are the visible bounds rounded
    out to whole units, the depth has *margin* on both sides. The depth covers
    the whole scene, so something behind the camera still casts. This one box is
    an approximation for the studio worlds and the parallel view; the games' own
    light uses their parts (shadow_partitions).
    """
    corners = [_transform(light_view, (x, y, z))
               for x in (low[0], high[0]) for y in (low[1], high[1])
               for z in (low[2], high[2])]
    seen = [_transform(light_view, point) for point in camera_corners]

    def bounds(axis):
        start, end = (f(p[axis] for p in corners) for f in (min, max))
        if seen:
            cut_start = max(start, min(p[axis] for p in seen))
            cut_end = min(end, max(p[axis] for p in seen))
            if cut_start < cut_end:  # else the camera looks past the scene
                start, end = cut_start, cut_end
        start, end = math.floor(start), math.ceil(end)
        return start, max(end, start + 1)

    left, right = bounds(0)
    bottom, top = bounds(1)
    depths = [-p[2] for p in corners]
    return LightBox(left, right, bottom, top,
                    min(depths) - margin, max(depths) + margin)


def camera_corners(inverse_view_projection):
    """The eight world corners of a camera's view volume."""
    corners = []
    for z in (-1.0, 1.0):
        for y in (-1.0, 1.0):
            for x in (-1.0, 1.0):
                px, py, pz, pw = _transform(inverse_view_projection, (x, y, z))
                if abs(pw) < 1e-12:
                    return []
                corners.append((px / pw, py / pw, pz / pw))
    return corners
