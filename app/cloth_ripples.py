"""The small wind ripples in the surface of cloth (RIPPLES_ENABLED).

cloth.fx samples one picture twice, laid on the ground plane and sliding against
itself, and adds the product to the normal. Read in each game's own cloth.fx, the
same in both: vsClothBase / vsDefault make the two coordinates, ClothShading /
psDefault the normal. The ripples follow the shader's clock, not the wind, and
start at the cloth's own place, so they do not slide when the object moves.

``record`` says what a material asks for, ``note`` tells the renderer where each
cloth stands; gl_viewer adds the ripples to the normal (u_ripple_on 2).
"""
from __future__ import annotations

import shader_sources

EFFECT = "data/shaders/fx/cloth.fx"
TEXTURE = "cClothRippleTex"
_SCROLL = r"RippleCoord\.{}\s*=[^;]*cRippleSpeed\)?\s*\*\s*(-?[\d.]+)\s*;"
MODE = 6.0      # plant_wind_1800.MODE_C4B: carries values, does not sway


def record(game, field, schema):
    """The ripples of a CFG material whose tags *field* returns, or None."""
    if (field("RIPPLES_ENABLED") or "").strip() != "1":
        return None
    values = {"tiling": _number(field, schema, "cRippleTiling"),
              "speed": _number(field, schema, "cRippleSpeed"),
              "normalIntensity": _number(field, schema, "cRippleNormalIntensity")}
    scroll = [shader_sources.source_number(game, EFFECT, _SCROLL.format(pair),
                                           f"cloth ripple scroll {pair}")
              for pair in ("xy", "zw")]
    if None in scroll or None in values.values():
        return None         # logged where it was not found
    return {**values, "scroll": scroll, "texture": (field(TEXTURE) or "").strip()}


def _number(field, schema, name):
    """The CFG's number, or the default the shipped Cloth material declares."""
    try:
        return float(field(name))
    except (TypeError, ValueError):
        return schema.float_default("Cloth", name) if schema is not None else None


def note(model, *, triangle_start, count, matrix):
    """Give *count* triangles from *triangle_start* the place of their cloth, in
    the wind attributes the renderer uploads (plant_wind_1800.vertex_data)."""
    mirror = -1.0 if getattr(model, "mirror_x", False) else 1.0
    corner = (float(matrix[12]) * mirror, float(matrix[14]), 0.0, 0.0,
              1.0, MODE, mirror, 0.0,
              1.0, 1.0, 1.0, 0.0,
              0.0, 0.0, 0.0, 1.0)
    table = model.__dict__.setdefault("plant_wind", {})
    table.update(dict.fromkeys(range(triangle_start, triangle_start + count), corner * 3))
