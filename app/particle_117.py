"""Anno 117 particle effects: where 117's shader draws a baked effect
differently from 1800's.

117 draws scene particles with the ``ParticleCombined`` technique
(vsParticleCombined: texture v runs down the quad as in 1800; the
``ParticleDefault`` entry's ``mad(pos, (1, 1), 0.5)`` is not the scene path,
and the shipped fire flipbooks store their flames base-down, so only
vsParticleCombined draws them upright). The ``.rdp`` data, its sampling and the emitter plumbing are shared with
1800 (particle_rdp, particle_playback, particle_assets). The drawing differs,
following ``data/shaders/fx/particle_bindless.fx`` and
``include/functions_particles.fxh`` of Anno 117:

* ``ParticleCenterOffset`` is added after the particle's turn, to x and y
  (GetPositionOffsetWS), not before it;
* ViewAligned 2 (PMVA_XZ) keeps the quad upright: x follows the camera,
  height follows the world up axis;
* a vertex is dropped under alpha 0.01, not 0.02;
* a flipbook mixes its two frames in premultiplied alpha (SampleMovieTexture);
* an albedo ramp replaces the colour by the texture's red channel, and an
  emissive ramp adds glow by its green channel, weighted by the ramp's alpha
  past 0.05 and the cfg's ``EmissiveIntensity`` (ParticleShadingDefault);
* light (ParticleShading): additive sprites take NightGlowBrightness; lit
  ones ambient x 0.7 + the full sun x nDotL (1800 keeps 40 % of the sun),
  or for a flipbook with 6-way light maps the maps' response to the sun;
  an unlit sprite whose cfg sets BypassExposure cancels the eye-adapted
  exposure (GetUnshadedExposureFactorInstant: 1 / exposure).

* a flipbook with a motion map (MovieMotionPath) moves its two frames along it
  (ApplyMotionVectors) before it mixes them;
* of the lamps around it, 6-way lit smoke takes two (particle_lamps_117);
  what the scene does to every particle is in particle_scene.

Not ported: ComplexLighting (all lamps and spot lights, 3 materials), the shadow
map, the distance LoD, normal maps and blend textures.
"""
from __future__ import annotations

import math

# particle_bindless.fx:185.
MIN_ALPHA = 0.01
# particle_bindless.fx:18-20 PMVA_NONE / PMVA_FULL / PMVA_XZ.
VIEW_NONE, VIEW_FULL, VIEW_XZ = 0, 1, 2
# ParticleShadingDefault: LinearStep(0.05, 1.0, emissive.a) and the ramps'
# SAMPLE_..._LOD(..., 2).
EMISSIVE_FLOOR = 0.05
RAMP_LOD = 2.0
# functions_particles.fxh:18-19.
AMBIENT_FACTOR = 0.7
DIFFUSE_FACTOR = 1.0
# Every shipped amb_<region>_01.xml NightGlowBrightness (cNightGlowBrightness).
NIGHT_GLOW_BRIGHTNESS = 1.5
GAMMA = 2.2


def material_maps(material):
    """``{role: source path}`` of a material's ramps and 6-way light maps
    (the light maps only for a flipbook with both of them)."""
    maps = {"albedo": material.albedo_ramp_path, "emissive": material.emissive_ramp_path}
    if material.movie_tex_path and material.lightmap_rtbk_path and material.lightmap_lbtf_path:
        maps["rtbk"] = material.lightmap_rtbk_path
        maps["lbtf"] = material.lightmap_lbtf_path
    # At -1 frames a second nothing plays (0x1425a2795-0x1425a27a6).
    if (material.movie_tex_path and material.movie_fps != -1.0
            and material.motion_path and material.motion_multiplier > 0.0):
        maps["motion"] = material.motion_path
    return {role: path for role, path in maps.items() if path}


def play_lit_sheets(effect):
    """Let *effect*'s sheets with both 6-way light maps but no speed play once over
    each particle's life, as Anno 117 does when it makes a material: MovieFPS -1
    becomes 0 there (0x142631357-0x14263138e of the analysed Anno117.exe)."""
    for material in effect.materials:
        if (material.movie_fps == -1.0 and material.lightmap_rtbk_path
                and material.lightmap_lbtf_path):
            material.movie_fps = 0.0


def view_mode(material):
    """VIEW_NONE / VIEW_FULL / VIEW_XZ of a material (unknown: full)."""
    mode = int(material.view_aligned)
    return mode if mode in (VIEW_NONE, VIEW_FULL, VIEW_XZ) else VIEW_FULL


def corner_offset(q, corner, scale, center_offset, mode, right, up, size, turn):
    """GetPositionOffsetWS: a corner's world offset from the particle centre.

    *q* the particle's unit quaternion (x, y, z, w), *corner* the quad
    corner (x, z), *scale* its xyz size, *mode* a view mode, *right* / *up*
    the camera axes, *size* the emitter scale facing quads keep and *turn*
    a function applying the emitter's linear part (for VIEW_NONE)."""
    local = _rotate(q, (corner[0], 0.0, corner[1]))
    local = ((local[0] + center_offset[0]) * scale[0],
             (local[1] + center_offset[1]) * scale[1], local[2] * scale[2])
    if mode == VIEW_FULL:
        return tuple((right[c] * local[0] + up[c] * local[2]) * size for c in range(3))
    if mode == VIEW_XZ:
        return tuple((right[c] * local[0] + (local[2] if c == 1 else 0.0)) * size
                     for c in range(3))
    return tuple(turn(local))


def linear_step(low, high, x):
    return min(max((x - low) / (high - low), 0.0), 1.0)


def premultiplied_mix(first, second, k):
    """SampleMovieTexture: two linear RGBA frames mixed in premultiplied
    alpha, so clear texels' colour does not bleed into covered ones."""
    a = first[3] + (second[3] - first[3]) * k
    rgb = [first[c] * first[3] + (second[c] * second[3] - first[c] * first[3]) * k
           for c in range(3)]
    if a > 0.0:
        rgb = [c / a for c in rgb]
    return (*rgb, a)


def flowed(now, after, motion_now, motion_after, grid, k, multiplier):
    """ApplyMotionVectors: where the current and the next frame are read, *k* of
    the way between them. *motion_now* / *motion_after*: the motion map's red and
    green at the two places; *grid*: the flipbook's columns and rows."""
    first, second = [], []
    for axis, flip in ((0, 1.0), (1, -1.0)):
        tiles = grid[axis]
        for out, at, motion, share in ((first, now, motion_now, -k),
                                       (second, after, motion_after, 1.0 - k)):
            low = math.floor(at[axis] * tiles) / tiles
            high = math.ceil(at[axis] * tiles) / tiles
            moved = at[axis] + (motion[axis] * 2.0 - 1.0) * flip * multiplier / tiles * share
            out.append(min(max(moved, low), high))
    return tuple(first), tuple(second)


def emissive_sample(ramp_rgba, intensity):
    """A linear emissive ramp texel's glow ``(r, g, b, weight)``."""
    a = ramp_rgba[3]
    return (*ramp_rgba[:3], a * linear_step(EMISSIVE_FLOOR, 1.0, a) * intensity)


def six_way_factor(light_view, q, rtbk, lbtf):
    """Particle6WayLightingFactor for a light direction in D3D view space
    (x right, y up, z into the screen): how much of it the particle's light
    maps reflect, *rtbk* / *lbtf* their linear right-top-back and
    left-bottom-front channels."""
    if math.sqrt(sum(c * c for c in light_view)) < 0.1:
        return 0.0
    d = _unit(light_view)
    d = (d[0], d[2], d[1])
    d = _unit(_rotate((-q[0], -q[1], -q[2], q[3]), d))
    d = (d[0], d[2], d[1])
    weights = [rtbk[c] if d[c] >= 0.0 else lbtf[c] for c in range(3)]
    return sum(d[c] * d[c] * weights[c] for c in range(3))


def brightness(additive, lit, light, normal=None, six_way=None, occlusion=0.0,
               night_glow=NIGHT_GLOW_BRIGHTNESS):
    """ParticleShading's light multiplier ``(r, g, b)``.

    *light* is ``{"ambient", "diffuse", "sun_dir"}`` or None (no sun: unlit);
    *six_way* ``(factor, rtbk + lbtf channel sum)`` for a light-mapped
    flipbook, else the lit sprite's *normal* takes the modified nDotL."""
    if additive:
        return (night_glow,) * 3
    ambient, diffuse = [1.0] * 3, [1.0] * 3
    if lit and light is not None:
        ambient, diffuse = list(light["ambient"]), list(light["diffuse"])
        if six_way is not None:
            factor, total = six_way
            diffuse = [d * factor for d in diffuse]
            ambient = [a * total for a in ambient]
        else:
            ndl = sum(normal[c] * light["sun_dir"][c] for c in range(3)) * 0.5 + 0.5
            diffuse = [d * abs(ndl) ** 2.5 for d in diffuse]
    shade = min(max(1.0 - occlusion, 0.0), 1.0)
    return tuple(a * AMBIENT_FACTOR + d * shade * DIFFUSE_FACTOR
                 for a, d in zip(ambient, diffuse))


def exposure_bypass(bypass, lit, exposure):
    """The colour factor of ParticleShading's BypassExposure: 1 / the
    exposure for an unlit sprite whose cfg sets it, else 1."""
    if not bypass or lit or not exposure or exposure <= 0.0:
        return 1.0
    return 1.0 / exposure


def shade(texel, color, light, albedo=None, emissive=None, intensity=1.0):
    """One fragment, non-premultiplied linear ``(r, g, b, a)``.

    *texel* is the colour texture's stored (gamma) RGBA, *color* the
    vertex colour, *light* a brightness() result, *albedo* / *emissive*
    functions from a ramp coordinate to its stored RGBA (None: no ramp)."""
    linear = tuple(texel[c] ** GAMMA for c in range(3))
    glow = (0.0, 0.0, 0.0, 0.0)
    if emissive is not None:
        ramp = emissive(texel[1])
        glow = emissive_sample(tuple(ramp[c] ** GAMMA for c in range(3)) + (ramp[3],),
                               intensity)
    if albedo is not None:
        linear = tuple(albedo(texel[0])[c] ** GAMMA for c in range(3))
    rgb = [color[c] * linear[c] * light[c] + glow[c] * glow[3] for c in range(3)]
    return (*rgb, color[3] * texel[3])


def _rotate(q, v):
    x, y, z, w = q
    tx = 2.0 * (y * v[2] - z * v[1])
    ty = 2.0 * (z * v[0] - x * v[2])
    tz = 2.0 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + (y * tz - z * ty),
            v[1] + w * ty + (z * tx - x * tz),
            v[2] + w * tz + (x * ty - y * tx))


def _unit(v):
    n = math.sqrt(sum(c * c for c in v))
    return tuple(c / n for c in v) if n > 1e-9 else (0.0, 0.0, 0.0)
