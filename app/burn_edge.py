"""The burning edge of the slicing tool's round hole: ragged, charred, glowing.

A look of the viewer, not something the games have: its shape, its colours and its
speed are made up here, and it is only there while the user asks for it.
"""
from __future__ import annotations

import math
from typing import NamedTuple

SCORCH = 0.8            # seconds in which the wall only darkens, before it opens
SECONDS = 4.4           # until the hole has burned open
FIRST_SHARE = 0.01      # of its size: how it starts
COOLING = 2.5           # seconds from the last flame until the embers are dull
DULL = 0.3              # how hot they stay: the edge can still be told from the wall
# Of the model's diagonal.
RAGGED, CELL, CHARRED, LIT = 0.036, 0.05, 0.07, 0.22
SOOT_RISES = 2.2        # how much further the wall is scorched above the hole
RAGGED_OF_HOLE = 0.3    # at most: a small hole keeps its shape
# The waves of the edge, large to small: how much finer each is, and its share.
WAVES = (0.45, 0.42), (1.1, 0.30), (2.9, 0.18), (7.7, 0.10)


class Burn(NamedTuple):
    """In the model's units: how far the edge goes in and out, how large its
    bays are, and how far from the edge the walls are charred."""
    ragged: float
    cell: float
    charred: float

    @classmethod
    def of(cls, diagonal, radius, opened=1.0):
        """*radius*: of the open hole; *opened*: the share it has now. The char runs
        ahead of the hole, so it is there before the wall opens."""
        ahead = min(1.0, 0.35 + opened)
        return cls(min(RAGGED * diagonal, RAGGED_OF_HOLE * radius * opened), CELL * diagonal,
                   min(CHARRED * diagonal, radius) * ahead)


class Glow(NamedTuple):
    """How the fire shines: *heat* of the embers and *light* on the walls around,
    0 to 1, how far the *light* reaches, and the seconds the fire has played."""
    heat: float = DULL
    light: float = 0.0
    reach: float = 1.0
    clock: float = 0.0


def opened(seconds):
    """The share of its size that a hole has *seconds* after it was lit: it catches
    slowly, spreads, and dies away at its edge."""
    way = min(max((seconds - SCORCH) / (SECONDS - SCORCH), 0.0), 1.0)
    return FIRST_SHARE + (1.0 - FIRST_SHARE) * way * way * (3.0 - 2.0 * way)


def reaches(share):
    """The seconds after which a hole has *share* of its size (opened, backwards)."""
    share = min(max((share - FIRST_SHARE) / (1.0 - FIRST_SHARE), 0.0), 1.0)
    way = 0.5 - math.sin(math.asin(1.0 - 2.0 * share) / 3.0)
    return SCORCH + (SECONDS - SCORCH) * way


def radius_at(away, wave, burn):
    """How large the hole is when its edge comes to a point *away* from its centre
    where the edge is ragged by *wave* (-1 to 1); *burn*: of the open hole."""
    small = away / (1.0 - RAGGED_OF_HOLE * wave)
    return small if small * RAGGED_OF_HOLE <= burn.ragged else away + wave * burn.ragged


def glow(seconds, out, diagonal, clock):
    """The Glow *seconds* after the hole was lit; *out*: when its last flame is."""
    starts = min(1.0, max(seconds, 0.0) / SCORCH)
    cooled = min(1.0, max(seconds - SECONDS, 0.0) / (out + COOLING - SECONDS))
    light = starts * min(1.0, max(out - seconds, 0.0) / (out - SECONDS))
    return Glow(starts * (1.0 - (1.0 - DULL) * cooled), light, LIT * diagonal, clock)


# The same noise as in SHAPE_GLSL, for what is found without the graphics card.
def hash_of(x, y, z):
    h = ((x * 73856093) ^ (y * 19349663) ^ (z * 83492791)) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1540483477) & 0xFFFFFFFF
    return ((h ^ (h >> 15)) & 0xFFFFFF) / 16777216.0


def noise(x, y, z):
    i, j, k = math.floor(x), math.floor(y), math.floor(z)
    u, v, w = (part * part * (3.0 - 2.0 * part) for part in (x - i, y - j, z - k))
    found = 0.0
    for dz, share_z in ((0, 1.0 - w), (1, w)):
        for dy, share_y in ((0, 1.0 - v), (1, v)):
            near, far = hash_of(i, j + dy, k + dz), hash_of(i + 1, j + dy, k + dz)
            found += share_z * share_y * (near + (far - near) * u)
    return found


def ragged(point, cell):
    """-1 to 1: burn_ragged of SHAPE_GLSL."""
    x, y, z = (value / cell + 64.0 for value in point)
    return sum(noise(x * fine, y * fine, z * fine) * share for fine, share in WAVES) * 2.0 - 1.0


# The shape is asked for by every program that draws meshes, so the shadows and the
# clicks have the same ragged edge as the picture. The noise lies in the world: walls,
# beams and roof tiles share one edge, however their textures are cut up.
SHAPE_GLSL = f"""
const float SOOT_RISES = {SOOT_RISES!r};
""" + """
uniform vec4 u_burn;            // burn_edge.Burn (the third: 0 without a fire), exposure
float burn_hash(ivec3 at) {     // whole numbers: hash_of finds the same
    uvec3 n = uvec3(at);
    uint h = (n.x * 73856093u) ^ (n.y * 19349663u) ^ (n.z * 83492791u);
    h = (h ^ (h >> 13)) * 1540483477u;
    return float((h ^ (h >> 15)) & 0xFFFFFFu) / 16777216.0;
}
float burn_noise(vec3 at) {     // 0 to 1, smooth between whole numbers
    ivec3 cell = ivec3(floor(at));
    vec3 part = fract(at);
    part = part * part * (3.0 - 2.0 * part);
    vec4 low = vec4(burn_hash(cell), burn_hash(cell + ivec3(1, 0, 0)),
                    burn_hash(cell + ivec3(0, 1, 0)), burn_hash(cell + ivec3(1, 1, 0)));
    cell.z += 1;
    vec4 high = vec4(burn_hash(cell), burn_hash(cell + ivec3(1, 0, 0)),
                     burn_hash(cell + ivec3(0, 1, 0)), burn_hash(cell + ivec3(1, 1, 0)));
    vec4 both = mix(low, high, part.z);
    vec2 row = mix(both.xz, both.yw, part.x);
    return mix(row.x, row.y, part.y);
}
float burn_ragged(vec3 at) {    // -1 to 1
    vec3 where = at / u_burn.y + 64.0;
    return (@WAVES@) * 2.0 - 1.0;
}
""".replace("@WAVES@", " + ".join(f"burn_noise(where * {fine}) * {share}"
                                  for fine, share in WAVES))

# Laid over the picture (alpha already multiplied in): char hides, embers add. Colours
# as they are seen; scene_light makes them light for a picture still to be tone mapped.
# From the edge outwards: a broken line of embers, ash, black cracked char with fire in
# its cracks, brown scorched wall; and over all of it the light of the flames.
LOOK_GLSL = """
uniform vec4 u_glow;            // burn_edge.Glow
vec3 fire_light(vec3 at, vec3 wall, float inside) {
    float near = 1.0 - clamp(inside / u_glow.z, 0.0, 1.0);
    if (u_glow.y <= 0.0 || near <= 0.0) return vec3(0.0);
    // No two places flicker alike, but neighbours nearly do.
    vec3 place = at / u_burn.y * 0.35 + 31.0;
    float flicker = 0.45 + 1.1 * burn_noise(vec3(place.xz, place.y - u_glow.w * 5.0));
    vec3 to_fire = normalize(u_hole.xyz - at + vec3(0.0001));
    vec3 face = cross(dFdx(at), dFdy(at));
    float turned = 0.45 + 0.55 * abs(dot(face / max(length(face), 1e-20), to_fire));
    return (wall + 0.03) * vec3(1.0, 0.66, 0.34) * near * near * flicker * turned * u_glow.y * 1.5;
}
vec4 burning(vec3 at, vec3 wall, float inside, float pixel) {
    vec3 light = fire_light(at, wall, inside);
    float way = inside / u_burn.z;                  // 0 at the edge, 1 where the scorch ends
    // Heat and soot go up: much above the hole, little beside and less below it.
    float above = clamp((at.y - u_hole.y) / abs(u_hole.w), -1.0, 1.0);
    float rises = above > 0.0 ? mix(1.0, SOOT_RISES, above * above) : 1.0 + 0.35 * above;
    if (way >= rises) return vec4(light, 0.0);
    vec3 place = at / u_burn.y;
    float coarse = burn_noise(place * 1.7 + 17.0);
    float middle = burn_noise(place * 5.3 + 5.0);
    float fine = burn_noise(place * 17.0 + 9.0);
    // Tongues of soot, not a band: the scorch ends sooner here and later there.
    float tongue = burn_noise(vec3(place.xz * 2.6, place.y * 0.7).xzy + 23.0);
    float reach = way / (rises * (0.35 + 0.65 * smoothstep(
        0.15, 0.85, mix(coarse, tongue, max(above, 0.0)) * 0.7 + middle * 0.3)));
    float brown = 1.0 - smoothstep(0.35, 1.0, reach);
    float black = 1.0 - smoothstep(0.18, 0.62, reach + (middle - 0.5) * 0.25);
    vec3 soot = mix(vec3(0.085, 0.040, 0.016), vec3(0.014, 0.012, 0.011) * (0.5 + fine), black);
    vec4 found = vec4(soot, 1.0) * max(brown * 0.72, black * 0.97);
    // Heat wanders along the edge, so it never glows evenly.
    float wander = burn_noise(place * 1.3 + vec3(0.0, -u_glow.w * 0.55, u_glow.w * 0.2) + 40.0);
    float heat = clamp(u_glow.x * (0.25 + 1.35 * wander), 0.0, 1.0);
    // The char breaks into scales; the fire shows between them, near the edge.
    float crack = 1.0 - smoothstep(0.0, 0.10, abs(middle - 0.5) + abs(fine - 0.5) * 0.25);
    float cracked = crack * (1.0 - smoothstep(0.10, 0.45, reach)) * heat * heat;
    float ash = smoothstep(0.52, 0.80, fine) * (1.0 - smoothstep(0.04, 0.22, way)) * (1.0 - heat);
    found.rgb = mix(found.rgb, vec3(0.30, 0.28, 0.26) * found.a, ash * 0.7);
    found.rgb += vec3(1.0, 0.40, 0.08) * cracked * 0.9;
    float thick = max(0.10 * (0.15 + 1.3 * middle * heat), 1.2 * pixel / u_burn.z);
    float ember = (1.0 - smoothstep(thick * 0.35, thick, way)) * smoothstep(0.08, 0.35, heat);
    // Colder is darker and redder, as with anything that glows.
    vec3 hot = mix(vec3(0.40, 0.12, 0.03), vec3(1.0, 0.42, 0.08), smoothstep(0.1, 0.55, heat));
    hot = mix(hot, vec3(1.0, 0.80, 0.38), smoothstep(0.55, 1.0, heat)
              * (1.0 - smoothstep(0.0, thick * 0.6, way)));
    found = mix(found, vec4(hot, 1.0), ember);
    found.rgb += vec3(1.0, 0.42, 0.09) * exp(-way * 9.0) * 0.5 * heat * heat * (1.0 - ember);
    found.rgb += light * (1.0 - found.a * 0.8);
    return found;
}
vec4 scene_light(vec4 seen) {
    return vec4(pow(seen.rgb, vec3(2.2)) / max(u_burn.w, 0.0001), seen.a);
}
"""
