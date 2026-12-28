"""The rooms that Anno 117 fakes behind windows (WINDOW_INTERIOR_ENABLED).

``ApplyWindowInterior`` (functions_pbr.fxh) draws one wall picture a set
distance behind the glass, wherever the night glow map says "window". A blurred
step of that map lights a spot on the wall and darkens the rest.

PROVEN (Anno117.exe): all materials share the picture that 0x142594be0 loads
and binds as cWindowInteriorTex; no material file names one. Anno 1800 has
neither the switch nor the shader function.
"""
from __future__ import annotations

import functools
import math
from collections import namedtuple

import debug_tools
import engine_runtime
import exe_instructions
import shader_sources

GAME = "117"
SHADER = "data/shaders/include/functions_pbr.fxh"
SHADER_IDS = (8,)       # model_pbr.fx, the one effect with ENABLE_WINDOW_INTERIOR_PARAMETERS
SWITCHES = ("WINDOW_INTERIOR_ENABLED", "NIGHT_GLOW_ENABLED")
_NUMBER = r"([0-9]*\.?[0-9]+)"
_SLOT = b"cWindowInteriorTex\0"
_PICTURE_BYTES = 0x40 * 2       # the length stored beside the path, in UTF-16
# lea rax, path; mov [name], rax; mov [length], 40h; ... lea rax, slot name; length 12h
_WALL = exe_instructions.Instruction(
    "488d05????????" "488945e7" "48c745ef40000000" "c745f700000000" "c745fb00000100"
    "bb01000000" "c745ffffff0702" "c7450300110000" "c6450700" "0fb64508" "24de" "0c5e"
    "884508" "c645091e" "80650af0" "c5f81045e7" "c5f97f45e7" "4533c9" "4c8d45f7" "488d55e7"
    "488b0d????????" "e8????????" "48898610180000" "488d05????????" "488945e7"
    "48c745ef12000000",
    0x142595D30, ((0x07, _PICTURE_BYTES), (0x7A, len(_SLOT))))

# mip: the blurred step of the window map; boost: of the spot; darkest: the wall
# outside the spot; top_down: added light when looking steeply down.
Numbers = namedtuple("Numbers", "mip boost darkest top_down")


def record(field):
    """A material's room: ``{distance, scale, offset, mask}``, or None without
    one. *field* reads a material field with its shipped default."""
    if any(field(name).strip() != "1" for name in SWITCHES):
        return None
    mask = field("cNightGlowMap").strip()
    try:
        distance, scale, *offset = (float(field(name)) for name in (
            "cWindowInteriorDistance", "cWindowInteriorScale",
            "cWindowInteriorOffset.x", "cWindowInteriorOffset.y"))
    except ValueError:
        _not_found("a window room's distance, size or offset")
        return None
    if not mask or not all(map(math.isfinite, (distance, scale, *offset))):
        return None
    return {"distance": distance, "scale": scale, "offset": offset, "mask": mask}


def drawn(game, material):
    """The room of a CFG material as the game draws it, or None."""
    if str(game) != GAME or material.get("shader") not in SHADER_IDS:
        return None
    return material.get("window_interior")


@functools.lru_cache(maxsize=2)
def wall_picture(install_root=None):
    """Path of the wall picture the executable loads, or None (reported)."""
    root = install_root or engine_runtime.installed_root(GAME)
    executable = engine_runtime.open_reader(GAME, root).executable
    if executable is None:
        _not_found("Anno117.exe")
        return None
    held = exe_instructions.loads(executable, "window wall picture", _WALL, _not_found)
    if held is None:
        return None
    path, slot = held
    if slot != _SLOT:
        _not_found("cWindowInteriorTex beside the wall picture")
        return None
    return path.decode("utf-16-le", "replace").split("\0")[0]


def numbers():
    """The shader's own ``Numbers``, or None when one is NOT FOUND (reported
    by shader_sources): the windows then stay as painted."""
    found = Numbers(*(
        shader_sources.source_number(
            GAME, SHADER, rf"const\s+(?:float|uint|int)\s+{name}\s*=\s*{_NUMBER}", name)
        for name in ("DARKENING_MASK_MIP", "DARKENING_MASK_BOOST",
                     "MIN_DARKENING_BRIGHTNESS", "TOPDOWN_WINDOW_SPOT_BRIGHTNESS")))
    return None if None in found else found


def _not_found(name, **fields):
    debug_tools.log("materials", f"NOT FOUND: {name}; windows keep their painted look",
                    level="WARN", code="NF-WINDOW-INTERIOR", **fields)


# Of functions_pbr.fxh:59-136. Runs before the day glow dims the colour; the
# frame, the view and the textures are those of the parallax mapping above it.
UNIFORMS_GLSL = """
uniform int u_window_room;         // WINDOW_INTERIOR_ENABLED and NIGHT_GLOW_ENABLED
uniform vec4 u_window_placing;     // distance, scale, offset
uniform vec4 u_window_numbers;     // window_interior_117.Numbers
uniform sampler2D u_window_mask;   // cNightGlowMap
uniform sampler2D u_window_wall;   // cWindowInteriorTex
"""

UNIFORMS = ("u_window_room", "u_window_placing", "u_window_numbers", "u_window_mask",
            "u_window_wall")

SURFACE_GLSL = """
    if (u_window_room == 1) {
        vec2 room_dx = dFdx(v_uv);
        vec2 room_dy = dFdy(v_uv);
        vec3 painted = textureGrad(u_window_mask, v_uv, room_dx, room_dy).rgb;
        float window = max(painted.r, max(painted.g, painted.b));
        if (window > 0.0) {
            vec3 to_eye = normalize(transpose(mat3(u_view)) * normalize(v_view_dir));
            vec3 looking = normalize(-to_eye * tbn);
            vec2 behind = v_uv + u_window_placing.x * (looking.xy / -looking.z);
            vec3 wall = pow(max(textureGrad(
                u_window_wall, u_window_placing.y * behind + u_window_placing.zw,
                u_window_placing.y * room_dx, u_window_placing.y * room_dy).rgb,
                vec3(0.0)), vec3(2.2));
            // cLinearClampSampler: no closer to the edge than half a texel.
            vec2 half_texel = 0.5 / vec2(max(
                textureSize(u_window_mask, 0) >> int(u_window_numbers.x), ivec2(1)));
            float spot = textureLod(u_window_mask, clamp(behind, half_texel, 1.0 - half_texel),
                                    u_window_numbers.x).r;
            float luma = mix(u_window_numbers.z, 1.0, clamp(spot * u_window_numbers.y, 0.0, 1.0));
            float steep = clamp(to_eye.y, 0.0, 1.0);
            luma = clamp(luma + u_window_numbers.w * steep * steep, 0.0, 1.0);
            albedo = mix(albedo, wall * luma, window);
            self_shadow = mix(self_shadow, spot, window);
            glow_amount *= luma;
            window_night = luma * luma;
        }
    }
"""


def bind(gl, locations, room, rules, textures):
    """Sets the uniforms of one material: *room* is mesh_viewer's setting or
    None, *rules* the ``Numbers``; *textures*: (unit, uniform, texture)."""
    on = room is not None and rules is not None
    gl.glUniform1i(locations["u_window_room"], int(on))
    for unit, name, texture in textures:
        gl.glActiveTexture(0x84C0 + unit)       # GL_TEXTURE0
        gl.glBindTexture(0x0DE1, texture)       # GL_TEXTURE_2D
        gl.glUniform1i(locations[name], unit)
    if on:
        gl.glUniform4f(locations["u_window_placing"], room["distance"], room["scale"],
                       *room["offset"])
        gl.glUniform4f(locations["u_window_numbers"], *rules)
