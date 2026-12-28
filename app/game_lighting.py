"""Game lighting from the games' own ambient files, kept separate per game.

Which document an asset is shown in: region_ambients (its region's map template).

Anno 117 (data/base/config/engine/ambientsettings/<ambient>.xml):
  * sun radiance  <Info><LightColor>  (about 4.2/3.6/3.2; diffuse uses it in full)
  * fill          <GroundColorAmbient> x <AmbientLightFactor>
  * sun height    <MaxSunElevation> (the engine sweeps the sun; the viewer uses
                  the noon height - the sweep itself is session state)
  * tone          colour x <Exposure> -> ApproxACES (tonemap.fxh / functions.fxh)
  The sky half of the fill is GPU state (AmbientRadianceSH from the physical
  atmosphere) and is approximated, said so in the log.

Anno 1800 (data/config/engine/ambientsettings/local/<ambient>.xml + the
<GlobalName> file in ambientsettings/global):
  * sun / fill    DiffuseGraph / AmbientGraph at the document <Time>,
                  key = rgb * a, x <DiffuseVariance>/<AmbientVariance>, ^2.2
  * sun direction -<LightDirection>
  * tone          gamma 1/2.2 -> x <Exposure> -> "Tone Mapping Lite"
                  (<ToneMappingMaxLinear>, <ToneMappingWhite>) - posteffect_aa_bloom.fx
Values: IslandEditor-Old AmbientSettings.cs and the shipped shader sources.
"""
import json
import math
import os
import re
import struct

import daytime_117
import daytime_1800
import bloom_117
import bloom_1800
import cloud_shadow_1800
import glow_strength
import model_water_1800
import shader_sources

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics
    debug_tools = None

AMBIENT_DIRS = {"117": "data/base/config/engine/ambientsettings/",
                "1800": "data/config/engine/ambientsettings/local/"}
AMBIENT_1800_GLOBAL_DIR = "data/config/engine/ambientsettings/global/"

SKY_117 = os.path.join(os.path.dirname(os.path.abspath(__file__)), "sky_117.json")
# The specular cube's mip the viewer averages for its environment term: read
# from the shipped DDS mip chain in apply_cubes_1800 (no fixed mip number).
_GAMMA_SHADER = "data/shaders/include/functions.fxh"
_PBR_LIGHTING_SHADER = "data/shaders/include/functions_pbr_lighting.fxh"
_GAMMA_PATTERN = r"GammaToLinear\(float\s+x\)\s*\{\s*return\s+AbsPow\(x,\s*([-+]?[0-9]*\.?[0-9]+)\)"
_ENV_IRRADIANCE_PATTERN = (
    r"float3\s+EnvIrradiance\s*\([^)]*\)\s*\{(?:(?!\})[\s\S])*?"
    r"return\s+float3\(\s*([-+]?[0-9]*\.?[0-9]+)\s*,\s*"
    r"([-+]?[0-9]*\.?[0-9]+)\s*,\s*([-+]?[0-9]*\.?[0-9]+)\s*\)")


# What the 1800 shaders write their day and night numbers in.
_PARTICLE_SHADER = "data/shaders/fx/particle.fx"
_CUBE_BLEND_PATTERN = (
    r"saturate\(\(cDayNight\.z - ([0-9.]+)\) \* ([0-9.]+)\)"
    r" \+ saturate\(\(cDayNight\.y - ([0-9.]+)\) \* ([0-9.]+)\)")
_NIGHT_SPRITE_PATTERNS = {
    "lit": r"timeOfDayFactor = 1\.0 - \(cDayNight\.y \* ([0-9.]+) \* DarkenAtNight\(\)\)",
    "additive": r"timeOfDayFactor = lerp\(1\.0, ([0-9.]+), cDayNight\.y \* DarkenAtNight\(\)\)"}


def _missing(name, **fields):
    if debug_tools is not None:
        debug_tools.log("lighting", f"{name} NOT FOUND in game data/shader; no value substituted",
                        level="WARN", code="NF-LIGHTING", name=name, **fields)


def gamma_value(game, read_text=None):
    """The engine gamma curve exponent from the shipped functions.fxh
    (GammaToLinear -> AbsPow(x, 2.2) in both games), or None (NF)."""
    return shader_sources.source_number(
        game, _GAMMA_SHADER, _GAMMA_PATTERN, "GammaToLinear exponent",
        read=read_text)


def env_irradiance_constant(game, read_text=None):
    """EnvIrradiance's shipped constant float3 when no diffuse cube is used
    (functions_pbr_lighting.fxh), or None (NF)."""
    return shader_sources.source_numbers(
        game, _PBR_LIGHTING_SHADER, _ENV_IRRADIANCE_PATTERN,
        "EnvIrradiance constant", read=read_text, count=3)


def _clean(text):
    return (text or "").replace("\r", "")


def _number(text, tag):
    m = re.search(r"<%s>\s*([-+0-9.eE]+)\s*<" % re.escape(tag), text)
    return float(m.group(1)) if m else None


def _path(text, tag):
    """Archive path in a tag, lower case with forward slashes, or ""."""
    match = re.search(rf"<{tag}>([^<]*)</{tag}>", text)
    return match.group(1).strip().replace("\\", "/").lower() if match else ""


def _number_or(text, tag, default):
    value = _number(text, tag)
    return default if value is None else value


def _block(text, tag):
    """The text inside <tag> ... up to the matching FileDB '</>' close."""
    start = text.find("<%s>" % tag)
    if start < 0:
        return ""
    i = start + len(tag) + 2
    depth = 1
    for m in re.finditer(r"<(/?)([A-Za-z0-9_.]*)>", text[i:]):
        if m.group(1) == "/":
            depth -= 1
        elif not text[i + m.end():].startswith("</") or True:
            # every open tag is closed by "</>" in FileDB text
            depth += 1
        if depth == 0:
            return text[i:i + m.start()]
    return text[i:]


def _vector(text, tag, keys=("x", "y", "z")):
    body = _block(text, tag)
    if not body:
        return None
    values = [_number(body, key) for key in keys]
    return tuple(values) if all(v is not None for v in values) else None


def _graph(text, tag):
    body = _block(text, tag)
    keys = []
    for item in re.finditer(r"<t>\s*([-0-9.eE]+)\s*<.*?<c\.r>\s*([-0-9.eE]+)\s*<.*?<c\.g>\s*([-0-9.eE]+)"
                            r"\s*<.*?<c\.b>\s*([-0-9.eE]+)\s*<.*?<c\.a>\s*([-0-9.eE]+)\s*<", body, re.S):
        t, r, g, b, a = (float(v) for v in item.groups())
        keys.append((t, (r * a, g * a, b * a)))
    return keys


def evaluate_graph(keys, t):
    """The engine interpolates rgb * a linearly between keys."""
    if not keys:
        return None
    if t <= keys[0][0]:
        return keys[0][1]
    if t >= keys[-1][0]:
        return keys[-1][1]
    for (t0, c0), (t1, c1) in zip(keys, keys[1:]):
        if t <= t1:
            f = (t - t0) / (t1 - t0) if t1 > t0 else 0.0
            return tuple(c0[i] + (c1[i] - c0[i]) * f for i in range(3))
    return keys[-1][1]


def _normalize(v):
    length = math.sqrt(sum(c * c for c in v)) or 1.0
    return tuple(c / length for c in v)


def viewer_sun(elevation):
    """Toward-sun vector at *elevation* (radians) from the viewer's lit side
    (fallback only when a document ships neither sun path)."""
    horizontal = _normalize((-0.55, 0.0, -0.8))
    return _normalize((horizontal[0] * math.cos(elevation), math.sin(elevation),
                       horizontal[2] * math.cos(elevation)))


def sun_direction_117(text):
    """Toward-sun vector at noon from Anno 117's DayPath (sky.rs, Anno117.exe
    0x1422AF8F0): elevation asin(MaxSunElevation); azimuth turns to
    pi + CamYRotOffset2 + 3*pi/4 about up (0x1422AFFA0)."""
    sine = _number(text, "MaxSunElevation")
    turn = _number(text, "CamYRotOffset2")
    if sine is None or turn is None:
        _missing("MaxSunElevation/CamYRotOffset2", game="117")
        return None
    elevation = math.asin(max(-1.0, min(1.0, sine)))
    azimuth = math.pi + turn + 3.0 * math.pi / 4.0
    return (math.cos(elevation) * math.cos(azimuth), math.sin(elevation),
            math.cos(elevation) * math.sin(azimuth))


def _day_1800(t):
    """Anno 1800 Day::at(t) (sky.rs, 0x141c719f0): is_day, progress,
    night_progress for day fraction t."""
    sat = lambda value: max(0.0, min(1.0, value))
    is_day = 1.0 if 0.2 <= t <= 0.8 else 0.0
    progress = sat((t - 0.2) / 0.6)
    if t > 0.2:
        night_progress = max(0.0, min(0.5, (t - 0.8) / 0.4))
    else:
        night_progress = max(0.5, min(1.0, t / 0.4 + 0.5))
    return is_day, progress, night_progress


def sun_direction_1800(light_direction, t, capped=True):
    """Toward-light direction at day fraction *t* from <LightDirection>
    (sky.rs Preset::sun_at, functions 0x141c719f0 / 0x141e44442): at noon it
    stands where -LightDirection points, rising/setting a quarter turn to
    either side, 9 degrees below the horizon, minute-quantised, capped to
    at least 22.5 degrees above the horizon. Not *capped*: cLgtDirectionUncapped
    (0x141c71fa9), neither quantised nor capped."""
    ld = _normalize(tuple(float(value) for value in light_direction))
    phi = math.atan2(ld[2], ld[0])
    theta = math.asin(max(-1.0, min(1.0, ld[1])))
    is_day, progress, night_progress = _day_1800((t % 1.0 + 1.0) % 1.0)
    value, sign = ((progress, 1.0) if is_day > 0.5
                   else (night_progress, -1.0))
    # sky.rs sun_at: point(minute, true) is the lighting direction
    # (capped to at least 22.5 degrees above the horizon).
    angle = math.pi * (math.floor(value * 1440.0 + 0.5) / 1440.0 if capped else value)
    az = phi + sign * math.pi / 2.0 * math.cos(angle)
    elevation = math.sin(angle) * (theta - math.pi / 20.0) + math.pi / 20.0
    if capped:
        elevation = min(elevation, -math.pi / 8.0)
    return (-(math.cos(az) * math.cos(elevation)),
            -math.sin(elevation),
            -(math.sin(az) * math.cos(elevation)))


def ambient_path(game, name):
    """The document of the ambient *name* (region_ambients), "" without one."""
    folder = AMBIENT_DIRS.get(str(game))        # 117 / 1800 never share one
    return f"{folder}{name}.xml" if folder and name else ""


def moment_117(text, name, fraction):
    """The daytime.Moment *name* at *fraction* of the day under this ambient
    document's sun, or None."""
    low, high = _number(text, "MinSunElevation"), _number(text, "MaxSunElevation")
    numbers = daytime_117.constants()
    if numbers is None or low is None or high is None:
        _missing("time of day", game="117")
        return None
    return daytime_117.moment(name, fraction, low, high, numbers.edge)


def lighting_117(text, path, at=None):
    """*at*: ``(name, fraction of the day)`` of a time of day (daytime), None
    for the highest sun."""
    text = _clean(text)
    baked = _baked_sky_117(path)
    moment = None
    if at is not None:
        moment = moment_117(text, *at)
        baked = ((baked or {}).get("times") or {}).get(at[0])
        if moment is None or baked is None:
            _missing("baked sky of the time of day", game="117", path=path, time=at[0])
            return None
        if abs(baked["fraction"] - at[1]) > 1e-3:
            _missing("baked sky at the game's present hour (an older one is shown)",
                     game="117", path=path, time=at[0])
    factor = _number(text, "AmbientLightFactor")
    if factor is None:
        _missing("AmbientLightFactor", game="117", path=path)
        return None
    sun = sun_direction_117(text) if at is None else tuple(baked["sun_dir"])
    exposure = _number(text, "Exposure")
    sun_ao = _number(text, "SunAO")
    spec_occlusion = _number(text, "SpecOcclusionIntensity")
    ao_intensity = _number(text, "AOIntensity")
    tm_max = _number(text, "ToneMappingMaxLinear")
    tm_white = _number(text, "ToneMappingWhite")
    glow = _number(text, "GlowBrightness")
    night_glow = _number(text, "NightGlowBrightness")
    wind_strength = _number(text, "WindStrength")
    radiance = _vector(text, "LightColor")
    ground = _vector(text, "GroundColorAmbient")
    if baked:
        # The engine's sun and ambient come from its physical atmosphere
        # (sky.fx): sky_117.json has them baked from the region's
        # PhysicalAtmosphere document parameters and the exe's sky.rs model.
        sun_col = tuple(baked["sun_col"])
        spec_col = sun_col
        sky = tuple(factor * c for c in baked["ambient_up"])
        ground_fill = tuple(factor * c for c in baked["ambient_down"])
        sh = [tuple(row) for row in baked["ambient_sh"]]
        env = env_from_hemisphere(
            *(tuple(factor * c for c in baked[key])
              for key in ("sky_zenith", "sky_horizon", "sky_nadir")))
        sky_source = SKY_117
        notes = ("sun, ambient SH and reflections baked from the region's PhysicalAtmosphere "
                 "(sky_117.json, sky.rs port); azimuth = pi + CamYRotOffset2 + 3pi/4")
    else:
        if radiance is None or ground is None or sun is None:
            _missing("LightColor/GroundColorAmbient/DayPath", game="117", path=path)
            return None
        sun_col = tuple(radiance)
        spec_col = sun_col
        sky = None
        ground_fill = tuple(c * factor for c in ground)
        sh = None
        env = None
        sky_source = path
        notes = ("LightColor/GroundColorAmbient from the ambient document; PhysicalAtmosphere "
                 "bake not available")
    if None in (exposure, sun_ao, spec_occlusion, ao_intensity, tm_max, tm_white):
        _missing("ambient tone/exposure tags", game="117", path=path)
        return None
    light = {
        "game": "117", "path": path, "model": 1,
        "sun_dir": sun, "sun_col": sun_col, "spec_col": spec_col,
        "sky": sky if sky is not None else ground_fill,
        "ground": ground_fill,
        "sun_ao": sun_ao,
        "ao_intensity": ao_intensity,
        "spec_occlusion": spec_occlusion,
        "ambient_factor": factor,
        "exposure": exposure,
        "tm_max_linear": tm_max,
        "tm_white": tm_white,
        "glow": glow,
        "night_glow": night_glow,
        "wind_strength": wind_strength,
        "wind_direction": _vector(text, "WindDirection", ("x", "y")),
        "sky_source": sky_source,
        "color_table": _path(text, "LUTTexturePath"),
        "notes": notes,
    }
    if moment is not None:
        light["moment"] = moment
    if sh is not None:
        light["sh"] = sh
        light["env"] = env
        light["spec_cube"] = baked.get("spec_cube")
    return light


def _baked_sky_117(ambient_path):
    """The ambient document's entry of sky_117.json, or None."""
    try:
        with open(SKY_117, encoding="utf-8") as handle:
            ambients = json.load(handle)["ambients"]
    except (OSError, ValueError, KeyError):
        return None
    for entry in ambients.values():
        if entry.get("path") == ambient_path:
            return entry
    return None


def env_from_hemisphere(up, horizon, down):
    """Viewer SH terms (c0, c1 y, c6 (3y^2 - 1)) through three radiances."""
    c1 = tuple((u - d) * 0.5 for u, d in zip(up, down))
    c6 = tuple(((u + d) * 0.5 - h) / 3.0 for u, h, d in zip(up, horizon, down))
    c0 = tuple(h + c for h, c in zip(horizon, c6))
    return (c0, c1, c6)


def sh_from_env(env):
    """9 viewer SH vec3s from env_from_hemisphere's three terms."""
    zero = (0.0, 0.0, 0.0)
    c0, c1, c6 = env
    return [c0, c1, zero, zero, zero, zero, c6, zero, zero]


def cube_faces_rgba16f(data, mip=0):
    """Mean colour of each face (+X, -X, +Y, -Y, +Z, -Z) of an RGBA16F DDS cube."""
    if len(data) < 128 or data[:4] != b"DDS ":
        return None
    height, width, mips = struct.unpack_from("<3I", data, 12)[0], struct.unpack_from(
        "<I", data, 16)[0], max(struct.unpack_from("<I", data, 28)[0], 1)
    offset = 128
    if data[84:88] == b"DX10":
        offset += 20
    elif struct.unpack_from("<I", data, 84)[0] != 113:   # D3DFMT_A16B16G16R16F
        return None
    sizes = [max(width >> level, 1) for level in range(mips)]
    mip = min(mip, mips - 1)
    face_length = sum(size * size * 8 for size in sizes)
    faces = []
    for face in range(6):
        start = offset + face * face_length + sum(size * size * 8 for size in sizes[:mip])
        count = sizes[mip] * sizes[mip]
        if start + count * 8 > len(data):
            return None
        values = struct.unpack_from("<%de" % (count * 4), data, start)
        faces.append(tuple(sum(values[k::4]) / count for k in range(3)))
    return faces


def _cube_hemisphere(faces):
    """Up, horizon (mean of the four sides) and down of a cube's faces."""
    sides = [faces[i] for i in (0, 1, 4, 5)]
    horizon = tuple(sum(face[k] for face in sides) / 4.0 for k in range(3))
    return faces[2], horizon, faces[3]


def lighting_1800(local_text, local_path, global_text, global_path, read_text=None, at=None):
    """*at*: ``(name, fraction of the day)`` of a time of day (daytime), None
    for the document's own <Time>."""
    local_text = _clean(local_text)
    global_text = _clean(global_text)
    game = "1800"
    gamma = gamma_value(game, read_text=read_text)
    if gamma is None:
        return None
    time_of_day = _number(local_text, "Time")
    if time_of_day is None:
        _missing("Time", game=game, path=local_path)
        return None
    moment, variance_share = None, 1.0
    if at is not None:
        numbers = daytime_1800.constants()
        if numbers is None:
            _missing("time of day", game=game, path=local_path)
            return None
        moment = daytime_1800.moment(*at, numbers)
        if _number(local_text, "TimeEnabled"):
            # The variances fade out over 1/12 of a day around <Time>
            # (sky.rs variance_weight).
            variance_share = max(0.0, 1.0 - 12.0 * abs(time_of_day - at[1]))
        time_of_day = at[1]
    diffuse_var = _vector(local_text, "DiffuseVariance", ("r", "g", "b"))
    ambient_var = _vector(local_text, "AmbientVariance", ("r", "g", "b"))
    if diffuse_var is None or ambient_var is None:
        _missing("DiffuseVariance/AmbientVariance", game=game, path=local_path)
        return None

    def shade(graph_tag, variance, required=True):
        value = evaluate_graph(_graph(global_text, graph_tag), time_of_day)
        if value is None:
            if required:
                _missing(graph_tag, game=game, path=global_path)
            return None
        return tuple(max(value[i] * (1.0 + (variance[i] - 1.0) * variance_share), 0.0)
                     ** gamma for i in range(3))

    diffuse = shade("DiffuseGraph", diffuse_var)
    ambient = shade("AmbientGraph", ambient_var)
    if diffuse is None or ambient is None:
        return None
    light_dir = _vector(local_text, "LightDirection")
    if light_dir is None:
        _missing("LightDirection", game=game, path=local_path)
        return None
    # Engine sun path at the document's day fraction <Time> (sky.rs sun_at).
    sun = sun_direction_1800(light_dir, time_of_day)
    uncapped = sun_direction_1800(light_dir, time_of_day, capped=False)
    # The sun colour has no variance tag: the cbScattering fill 0x141da2ef0
    # raises the three channels (+0x858..+0x860) straight to the gamma power.
    scattering_sun = shade("SunColorGraph", (1.0, 1.0, 1.0), required=False)
    if scattering_sun is None:
        scattering_sun = diffuse
    sun_ao = _number(local_text, "SunAO")
    spec_occlusion = _number(local_text, "SpecOcclusionIntensity")
    ao_intensity = _number(local_text, "AOIntensity")
    exposure = _number(local_text, "Exposure")
    tm_max = _number(local_text, "ToneMappingMaxLinear")
    tm_white = _number(local_text, "ToneMappingWhite")
    if None in (sun_ao, spec_occlusion, ao_intensity, exposure, tm_max, tm_white):
        _missing("ambient tone/exposure tags", game=game, path=local_path)
        return None
    return {
        **({} if moment is None else {"moment": moment}),
        "game": game, "path": local_path, "global_path": global_path, "model": 2,
        "sun_ao": sun_ao,
        "ao_intensity": ao_intensity,
        "spec_occlusion": spec_occlusion,
        **_cubes_1800(local_text, moment, read_text),
        "night_sprites": _night_sprites_1800(moment, read_text),
        "time": time_of_day,
        "sun_dir": sun, "sun_col": diffuse, "spec_col": diffuse,
        "uncapped_sun": uncapped,
        "water_sun_dir": model_water_1800.sun_direction(sun, uncapped),
        "scattering_sun": scattering_sun,
        "sky": ambient,
        "ground": None,
        "exposure": exposure,
        "tm_max_linear": tm_max,
        "tm_white": tm_white,
        "glow": _number(local_text, "GlowBrightness"),
        "night_glow": _number(local_text, "NightGlowBrightness"),
        "wind_strength": _number(local_text, "WindStrength"),
        "wind_direction": _vector(local_text, "WindDirection", ("x", "y")),
        "color_table": _path(local_text, "LUTTexturePath"),
        "notes": "graphs, sun path and ambient cubes at document <Time>; gamma from shipped functions.fxh",
    }


def _cubes_1800(text, moment, read_text):
    """Which sky cubes light *moment*: the first, the one it is blended with
    and how far. Without a moment the noon cube alone.

    PROVEN 0x141e79a2c: noon (0) when cDayNight.z is over one half, else night
    (2); the second is always dawn (1). How far is worked out in the exe; its
    formula is quoted in functions_pbr_lighting.fxh, GetPrefilteredCubeMapLerpFac
    (INFERRED to be the same one)."""
    def paths(index):
        return (_path(text, f"DiffuseCubePath{index}"), _path(text, f"SpecularCubePath{index}"))

    def numbers(quoted):
        return tuple(float(value) for value in re.search(_CUBE_BLEND_PATTERN, quoted).groups())
    rule = None if moment is None else shader_sources.source_constant(
        "1800", _PBR_LIGHTING_SHADER, _CUBE_BLEND_PATTERN, "sky cube blend",
        read=read_text, group=0, parse=numbers, raw=True)
    first, second, share = paths(0), ("", ""), 0.0
    if rule:
        half, day_rate, dusk, night_rate = rule
        first, second = paths(0 if moment.day_value > half else 2), paths(1)
        share = 1.0 - (_saturate((moment.day_value - half) * day_rate)
                       + _saturate((moment.night_ratio - dusk) * night_rate))
    return {"diffuse_cube": first[0], "specular_cube": first[1],
            "diffuse_cube_2": second[0], "specular_cube_2": second[1],
            "cube_share": max(share, 0.0)}


def _saturate(value):
    return min(max(value, 0.0), 1.0)


def _night_sprites_1800(moment, read_text):
    """What is left of a sprite's light at *moment* (particle.fx psMain) unless
    its DarkenAtNight is off: ``{"lit", "additive"}``, or None by day."""
    if moment is None:
        return None
    lit, additive = (shader_sources.source_number(
        "1800", _PARTICLE_SHADER, pattern, f"night brightness of {name} sprites",
        read=read_text) for name, pattern in _NIGHT_SPRITE_PATTERNS.items())
    if lit is None or additive is None:
        return None
    return {"lit": 1.0 - moment.night_ratio * lit,
            "additive": 1.0 + (additive - 1.0) * moment.night_ratio}


def _path(text, tag):
    m = re.search(r"<%s>\s*([^<]+?)\s*<" % re.escape(tag), text)
    return m.group(1).strip().replace("\\", "/").lower() if m else ""


def apply_cubes_1800(light, read_bytes, read_text=None):
    """Ambient and reflections from the document's prefiltered sky cubes.

    functions_pbr_lighting.fxh: diffuse = EnvIrradiance(N) x cLgtAmbient x ao
    (DiffuseCubePath); reflections = specular cube(R) x (F0 x cLgtAmbient x
    SO x A + B) (SpecularCubePath).  Without the diffuse cube the engine's
    shipped EnvIrradiance constant is read from functions_pbr_lighting.fxh.
    """
    ambient = light["sky"]
    diffuse = _sky_faces(light, "diffuse_cube", read_bytes)
    constant = env_irradiance_constant("1800", read_text=read_text)
    if diffuse:
        up, horizon, down = _cube_hemisphere(diffuse)
    elif constant:
        up = horizon = down = constant
    else:
        _missing("EnvIrradiance constant and diffuse cube", game="1800")
        return None
    light["sh"] = sh_from_env(env_from_hemisphere(
        *(tuple(ambient[k] * value[k] for k in range(3)) for value in (up, horizon, down))))
    light["ground"] = tuple(ambient[k] * down[k] for k in range(3))
    # Reflections average one mip of the specular cube: the highest mip that
    # still has real data (the cube's own shipped mip chain), never a typed
    # level.  Falls back to the diffuse hemisphere when no cube loads.
    specular = _sky_faces(light, "specular_cube", read_bytes)
    light["env"] = env_from_hemisphere(*(_cube_hemisphere(specular) if specular
                                         else (up, horizon, down)))
    light["sky_source"] = light["diffuse_cube"] if diffuse else "EnvIrradiance constant"
    return light


def _sky_faces(light, name, read_bytes):
    """Mean face colours of *light*'s cube *name* at its last mip, blended with
    the second cube, or None."""
    def faces(path):
        data = (read_bytes(path) if read_bytes and path else None) or b""
        mips = struct.unpack_from("<I", data, 28)[0] if data[:4] == b"DDS " else 1
        return cube_faces_rgba16f(data, max(mips, 1) - 1)
    first, share = faces(light[name]), light.get("cube_share", 0.0)
    second = faces(light[name + "_2"]) if first and share else None
    if not second:
        return first
    return [tuple(a + (b - a) * share for a, b in zip(*pair)) for pair in zip(first, second)]


def global_path_1800(local_text):
    name = re.search(r"<GlobalName>\s*([^<]+?)\s*<", _clean(local_text) or "")
    if not name:
        _missing("GlobalName", game="1800")
        return ""
    return AMBIENT_1800_GLOBAL_DIR + name.group(1).strip().lower() + ".xml"


def load(game, read_text, path, read_bytes=None, at=None):
    """Lighting of the ambient document *path* (ambient_path) of *game*;
    *read_text(path)* returns a document or '', *read_bytes(path)* a binary file
    (1800's sky cubes) or None.
    *at*: ``(name, fraction of the day)`` of one of the game's times of day."""
    game = str(game)
    text = read_text(path) if path else ""
    if not text:
        return None
    if game == "117":
        light = _with_shader_glow(lighting_117(text, path, at), read_text)
        if light is not None:
            light["bloom"] = bloom_117.of_ambient(text)
        return light
    if game == "1800":
        gpath = global_path_1800(text)
        if not gpath:
            return None
        light = lighting_1800(text, path, read_text(gpath), gpath, read_text=read_text, at=at)
        if light is None:
            return None
        light = _with_shader_glow(
            apply_cubes_1800(light, read_bytes, read_text=read_text), read_text)
        if light is not None:
            light["bloom"] = bloom_1800.of_ambient(text)
            light["clouds"] = cloud_shadow_1800.of_ambient(
                _number(text, "InvertCloudShadows"),
                _vector(text, "CloudShadowParams", ("x", "y", "z", "w")), read_text)
        return light
    return None


def _with_shader_glow(light, read_text):
    """*light* with the glow strengths its game's shaders get."""
    if light is not None:
        light["glow"], light["night_glow"] = glow_strength.for_shader(
            light["game"], light["glow"], light["night_glow"], read_text)
    return light


def sh_from_hemisphere(sky, ground):
    """9 SH vec3s (viewer order) for a sky/ground gradient along +Y."""
    zero = (0.0, 0.0, 0.0)
    l0 = tuple((sky[i] + ground[i]) * 0.5 for i in range(3))
    l1 = tuple((sky[i] - ground[i]) * 0.5 for i in range(3))
    return (l0, l1, zero, zero, zero, zero, zero, zero, zero)
