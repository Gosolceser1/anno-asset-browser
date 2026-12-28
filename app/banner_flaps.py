"""Banners that both games draw as stiff shapes with a small ripple (WIND_RIPPLES_ENABLED) flap when
the blast of a Show effect hits them or its storm blows, and calm down again.

A look of the viewer, not something the games do: without such an effect nothing here moves
anything. Real cloth has its own solver (viewer_cloth) and is not in here. What flaps is what the
game itself lets ripple and what hangs: thin, upright and in one piece. It hangs by its upper edge.
"""
from __future__ import annotations

import ctypes
import math
from typing import NamedTuple

THIN = 0.3              # of its height: thicker than that is no sheet that hangs
MOST = 8                # blows that are felt at once, the strongest ones
FAST, REACH = 2.2, 0.6  # diagonals: how far a wave runs in a second; where it is half as strong
ANGLE = 1.15            # radians that the strongest blow throws the lower edge up
FURTHEST = 1.35         # and what many of them together do at most
SWINGS, FLUTTERS = 1.5, 4.7     # times a second: the whole sheet, and the waves that run down it
LAGS = 0.16             # seconds that the lower edge is behind the upper one
CALMS = 0.85            # seconds in which it swings a third as far
OVER = 3.6              # and after so many it hangs still
BEGINS = 0.08           # seconds until a blow has its full strength
STORM = 0.75            # radians that a storm holds it out, once it blows fully
ONE_SIDE = 0.9          # so much of it looks the same way: it hangs against a wall


class Sheet(NamedTuple):
    """How something hangs, in the game's space: the *place* (x, z) of its middle, the unit *way*
    (x, z) across it, away from the wall if there is one (*walled*), its *top* and how *long*."""
    place: tuple
    way: tuple
    walled: bool
    top: float
    long: float

    def share(self, y):
        """How far down the height *y* is, 0 to 1."""
        return min(1.0, max(0.0, (self.top - y) / self.long))


class Flap(NamedTuple):
    """A blow at (*x*, *z*), *gone* seconds ago; *strong*: 1 for the hardest, and less by now."""
    x: float
    z: float
    gone: float
    strong: float


def flaps(blows, seconds):
    """The Flaps of the moved_air.Blows *blows* then. The weakest that has no room any more is
    taken off all others, so that none ends with a jerk."""
    found = []
    for blow in blows:
        gone = seconds - blow.at
        if 0.0 < gone < OVER - 1e-9:
            left = math.exp(-gone / CALMS) * (1.0 - gone / OVER) * min(1.0, gone / BEGINS)
            found.append(Flap(*blow.place, gone, blow.hard * left))
    found.sort(key=lambda flap: -flap.strong)
    least = found[MOST].strong if len(found) > MOST else 0.0
    return tuple(flap._replace(strong=flap.strong - least) for flap in found[:MOST])


def mirrored(found):
    return tuple(flap._replace(x=-flap.x) for flap in found)


def sheets(corners, positions, normals):
    """``vertex -> Sheet`` of what hangs in a mesh: the *positions* and *normals* of its vertices in
    the game's space, *corners*: three of them for each triangle."""
    found = {}
    for part in _parts(corners, positions):
        sheet = _sheet([positions[vertex] for vertex in part],
                       [normals[vertex] for vertex in part])
        if sheet is not None:
            found.update(dict.fromkeys(part, sheet))
    return found


def _parts(corners, positions):
    """The lists of vertices that hang together: joined by triangles, at one place, or with boxes
    that reach into each other (a fringe, the back of a sheet)."""
    above = {}

    def root(one):
        while above[one] != one:
            above[one] = above[above[one]]
            one = above[one]
        return one

    at = {}
    own = {vertex: at.setdefault(tuple(round(value, 4) for value in positions[vertex]), vertex)
           for vertex in dict.fromkeys(corners)}
    above.update((vertex, vertex) for vertex in at.values())
    for slot in range(0, len(corners) - 2, 3):
        a, b, c = (root(own[vertex]) for vertex in corners[slot:slot + 3])
        above[b] = a
        above[root(c)] = root(a)
    groups = {}
    for vertex, first in own.items():
        groups.setdefault(root(first), []).append(vertex)
    boxes = []
    for part in groups.values():
        axes = list(zip(*(positions[vertex] for vertex in part)))
        boxes.append(([min(axis) for axis in axes], [max(axis) for axis in axes], part))
    return _touching(boxes)


def _touching(boxes):
    boxes.sort(key=lambda box: box[0][0])
    done, still = [], []
    for low, high, part in boxes:
        apart = []
        for other in still:
            if other[1][0] < low[0]:
                done.append(other[2])
            elif all(other[0][axis] <= high[axis] and low[axis] <= other[1][axis]
                     for axis in (1, 2)):
                low = [min(pair) for pair in zip(low, other[0])]
                high = [max(pair) for pair in zip(high, other[1])]
                part = other[2] + part
            else:
                apart.append(other)
        still = [*apart, (low, high, part)]
    return done + [box[2] for box in still]


def _sheet(points, normals):
    """The Sheet of the *points*, None for what is no sheet or does not hang."""
    heights = [point[1] for point in points]
    top, long = max(heights), max(heights) - min(heights)
    if long <= 0.0:
        return None
    middle = [sum(point[axis] for point in points) / len(points) for axis in (0, 2)]
    away = [(point[0] - middle[0], point[2] - middle[1]) for point in points]
    xx, zz = (sum(one[axis] ** 2 for one in away) for axis in (0, 1))
    xz = sum(x * z for x, z in away)
    along = 0.5 * math.atan2(2.0 * xz, xx - zz)     # its width; across that it is thin
    x, z = -math.sin(along), math.cos(along)
    across = [one[0] * x + one[1] * z for one in away]
    if max(across) - min(across) > THIN * long:
        return None
    looks = [normal[0] * x + normal[2] * z for normal in normals]
    seen = sum(abs(look) for look in looks)
    side = sum(looks) / seen if seen > 1e-6 else 0.0
    walled = abs(side) > ONE_SIDE
    # Two sides of one banner must agree which way is which.
    if (side < 0.0) if walled else (0.8 * x + 0.6 * z < 0.0):
        x, z = -x, -z
    return Sheet(tuple(middle), (x, z), walled, top, long)


UNIFORMS = ("u_flaps", "u_flap_count", "u_flap_size", "u_flap_storm")
# *sheet*: its place, x and z, how long it is, 1 if it hangs against a wall; *way*: across it, x
# and z; *down*: 0 at its upper edge, 1 at the lower one.
GLSL = f"""
uniform vec4 u_flaps[{MOST}];           // Flap: x, z, gone, strong
uniform int u_flap_count;
uniform float u_flap_size;              // the model's diagonal
uniform vec3 u_flap_storm;              // which way it blows, x and z, and how fully
vec3 banner_flaps(vec4 sheet, vec2 way, float down) {{
    if (down <= 0.0 || (u_flap_count == 0 && u_flap_storm.z <= 0.0)) return vec3(0.0);
    float angle = 0.0;
    for (int number = 0; number < u_flap_count; number++) {{
        vec4 blow = u_flaps[number];
        vec2 away = sheet.xy - blow.xy;
        float far = length(away) / u_flap_size;
        float since = blow.z - far / {FAST} - {LAGS} * down;
        if (since <= 0.0) continue;
        float reach = far / {REACH};
        float side = dot(away, way) < 0.0 ? -1.0 : 1.0;
        angle += side * {ANGLE} * blow.w / (1.0 + reach * reach)
            * (sin({2 * math.pi * SWINGS:.4f} * since)
               + 0.3 * down * sin({2 * math.pi * FLUTTERS:.4f} * since));
    }}
    if (u_flap_storm.z > 0.0) {{
        float seconds = u_wind_time - {LAGS} * down + dot(sheet.xy, vec2(0.37, 0.61));
        float across = dot(u_flap_storm.xy, way);
        angle += {STORM} * u_flap_storm.z * ((across < 0.0 ? -1.0 : 1.0)
            * (0.35 + 0.65 * abs(across)) * (0.7 + 0.3 * sin(5.3 * seconds))
            + 0.3 * down * sin(17.0 * seconds));
    }}
    angle = {FURTHEST} * angle / (abs(angle) + {FURTHEST});     // never a kink at a limit
    if (sheet.w > 0.5) angle = abs(angle);      // it slaps against the wall
    angle *= 0.4 + 0.6 * down;
    float out_of_it = sheet.z * down * sin(angle);
    return vec3(way.x * out_of_it, sheet.z * down * (1.0 - cos(angle)), way.y * out_of_it);
}}
"""


def bind(gl, location, found, size, gale):
    """Set the UNIFORMS of the program in use to the Flaps *found* for a model so large and to the
    effect_wind.Gale *gale* or None."""
    gl.glUniform1i(location("u_flap_count"), len(found))
    if found:
        values = [value for flap in found for value in flap]
        gl.glUniform4fv(location("u_flaps"), len(found), (ctypes.c_float * len(values))(*values))
        gl.glUniform1f(location("u_flap_size"), size)
    way, share = (gale.way, gale.share) if gale is not None else ((0.0, 0.0), 0.0)
    gl.glUniform3f(location("u_flap_storm"), *way, share)
