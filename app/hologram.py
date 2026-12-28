"""The hologram build-ups: the model goes, a glowing scan of it appears and becomes the real one.

Looks of the viewer, not something the games have: their colours (hologram_looks), their
times and their fronts are made up here, and they are only there while the user plays one.
A front runs *along* a way: up, down, to one side, or outwards as a ball. The numbers of
Scan are places along it: past ``top`` nothing is drawn yet, between ``real`` and ``top``
is the scan, before ``real`` the model as the game has it. In a style with *cells* whole
cubes appear at once, some sooner and some later. While the scan stands, one thing happens
to it in each style: ``beat`` runs from 0 to 1 then.
"""
from __future__ import annotations

import math
from itertools import product
from typing import NamedTuple

import burn_edge
import hologram_looks

LEAVE = 0.8             # seconds: the front runs back over the real model, and it is gone
RISE, HOLD, TURN = 1.6, 1.2, 2.6        # seconds: the scan rises, stands, becomes real
BAND = 0.022            # of the model's height or width: how wide the line of light is
LINES = 90.0            # scan lines from the ground to the top
PULSE_WAY, PULSE_SECONDS = 30.0, 1.3    # widths of that line from pulse to pulse, and the time
MARGIN = 0.03           # of the height, past both ends
CELL_SHIFT = 64.37      # cells: no wall of a model that stands at 0 lies between two
BALL_FOOT = 0.3         # of the height: where the ball grows from
UP, DOWN, ASIDE, BALL = "up", "down", "aside", "ball"


class Style(NamedTuple):
    """One build-up: the *way* its front runs, its *cells* (their size, and how much sooner
    or later they come, both of the length of that way), and its seconds."""
    way: str = UP
    cells: tuple = (0.0, 0.0)
    rise: float = RISE
    hold: float = HOLD
    turn: float = TURN

    @property
    def seconds(self):
        return LEAVE + self.rise + self.hold + self.turn


# Their place here is the number of their look: LOOK_GLSL and hologram_looks.LIGHTS.
BLUE = "Hologram build-up"
STYLES = {
    BLUE: Style(),
    "Blueprint from side to side": Style(ASIDE),
    "Glass cubes": Style(UP, (0.05, 0.45), 1.8, 1.3, 2.8),
    "Energy shield from the middle": Style(BALL, rise=1.3, hold=1.3, turn=2.4),
    "Falling code from the top down": Style(DOWN),
    "Faulty signal": Style(UP, rise=1.2, hold=1.4, turn=2.2),
    "Forged from glowing metal": Style(UP, rise=1.8, hold=1.3, turn=3.2),
    "Beamed in as golden dust": Style(UP, (0.007, 0.6), 1.9, 1.2, 2.4),
}


class Scan(NamedTuple):
    real: float
    top: float
    band: float         # above 0 while it plays
    clock: float
    way: tuple = (0.0, 1.0, 0.0, 0.0)   # the way of the front, or (its middle, 1) of a ball
    look: tuple = (0.0, 0.0, 0.0, 0.0)  # its number, how large and how uneven
                                        # cells are, and the beat

    @property
    def front(self):
        """The first four, as the graphics card has them."""
        return self.real, self.top, self.band, self.clock

    def along(self, point):
        """How far along the way *point* is: scan_along of SHAPE_GLSL."""
        _number, cell, uneven, _beat = self.look
        later = 0.0
        if cell:
            own = [math.floor(value / cell + CELL_SHIFT) for value in point]
            later = (burn_edge.hash_of(*own) - 0.5) * uneven
            point = [(value + 0.5 - CELL_SHIFT) * cell for value in own]
        return later + _along(self.way, point)

    def left(self, point):
        """Above 0 where the model is real already: there are smoke and lamps too
        (asked like slice_plane.Plane.left)."""
        return self.real - self.along(point)


NONE = Scan(0.0, 0.0, 0.0, 0.0)


def _along(way, point):
    if way[3]:
        return math.dist(point[:3], way[:3])
    return sum(a * b for a, b in zip(way, point))


def _ease(share):
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


def _way(kind, low, high):
    if kind == BALL:
        return ((low[0] + high[0]) * 0.5, low[1] + BALL_FOOT * (high[1] - low[1]),
                (low[2] + high[2]) * 0.5, 1.0)
    if kind == ASIDE:
        return ((1.0, 0.0, 0.0, 0.0) if high[0] - low[0] >= high[2] - low[2]
                else (0.0, 0.0, 1.0, 0.0))
    return 0.0, 1.0 if kind == UP else -1.0, 0.0, 0.0


def scan(seconds, low, high, name=BLUE):
    """The Scan *seconds* after the build-up *name* of STYLES began, of a model between
    the corners *low* and *high*; None once the model is all real."""
    style = STYLES[name]
    if not 0.0 <= seconds < style.seconds:
        return None
    way = _way(style.way, low, high)
    ends = [_along(way, corner) for corner in product(*zip(low, high))]
    first, last = 0.0 if style.way == BALL else min(ends), max(ends)
    length = max(last - first, 1e-6)
    size = max(length, 0.4 * max(high[0] - low[0], high[2] - low[2]))
    cell, uneven = (share * size for share in style.cells)
    past = MARGIN * size + 0.5 * uneven + cell
    foot, whole = first - past, length + 2.0 * past
    stands = seconds - LEAVE - style.rise
    real, top = _ease((stands - style.hold) / style.turn), _ease((seconds - LEAVE) / style.rise)
    if seconds < LEAVE:
        real = top = 1.0 - _ease(seconds / LEAVE)
    beat = min(1.0, max(0.0, stands / style.hold))
    return Scan(foot + whole * real, foot + whole * top, BAND * size, seconds, way,
                (float(list(STYLES).index(name)), cell, uneven, beat))


# Asked for by every program that draws meshes: what is not there yet has no shadow
# and takes no click. Stands after burn_edge.SHAPE_GLSL, whose burn_hash it uses.
SHAPE_GLSL = f"""
const float SCAN_SHIFT = {CELL_SHIFT!r};
""" + """
uniform vec4 u_scan;            // hologram.Scan.front (the third: 0 without one)
uniform vec4 u_scan_way;        // and its way
uniform vec4 u_scan_look;       // and look
float scan_along(vec3 at) {
    float later = 0.0;
    if (u_scan_look.y > 0.0) {
        vec3 cell = floor(at / u_scan_look.y + SCAN_SHIFT);
        later = (burn_hash(ivec3(cell)) - 0.5) * u_scan_look.z;
        at = (cell + 0.5 - SCAN_SHIFT) * u_scan_look.y;
    }
    return later + (u_scan_way.w > 0.0 ? distance(at, u_scan_way.xyz) : dot(at, u_scan_way.xyz));
}
bool not_yet(vec3 at) { return u_scan.z > 0.0 && scan_along(at) > u_scan.y; }
bool still_scan(vec3 at) { return u_scan.z > 0.0 && scan_along(at) > u_scan.x; }
"""

# Laid over the picture like the char (alpha already multiplied in, colours as seen).
LOOK_GLSL = f"""
const float SCAN_LINES = {LINES!r} * {BAND!r};
const float PULSE_WAY = {PULSE_WAY!r}, PULSE_SECONDS = {PULSE_SECONDS!r};
""" + hologram_looks.GLSL + """
float flash_from_middle(float place) {      // of the way, 0 to 1; once in the beat
    float off = (2.0 * abs(place - 0.5) - 1.3 * u_scan_look.w + 0.15) * 7.0;
    return exp(-off * off) * step(0.001, u_scan_look.w) * step(u_scan_look.w, 0.999);
}
vec3 scan_blue(vec3 at, vec3 wall, float rim, float below, float place) {
    // Lines that run up through it, no finer than the pixels can show.
    float turn = at.y / u_scan.z * SCAN_LINES;
    float seen = 1.0 - smoothstep(0.25, 0.7, fwidth(turn));
    float lines = mix(0.5, smoothstep(0.35, 0.5, abs(fract(turn - u_scan.w * 1.5) - 0.5)), seen);
    // The walls' own pattern stays: windows and tiles can be told.
    float drawn = clamp(dot(wall, vec3(0.3, 0.6, 0.1)), 0.0, 1.0);
    // And a pulse runs up through it again and again, so it never stands still.
    float ahead = fract(at.y / u_scan.z / PULSE_WAY - u_scan.w / PULSE_SECONDS);
    float pulse = exp(-14.0 * (1.0 - ahead)) * smoothstep(0.0, 0.1, ahead);
    // Each height flickers until it is locked; then a flash runs from the middle to both ends.
    float locked = burn_hash(ivec3(int(at.y / u_scan.z / 2.0) + 512, int(u_scan.w * 24.0), 9));
    pulse += (locked - 0.4) * exp(-0.16 * below) + 1.6 * flash_from_middle(place);
    return vec3(0.01, 0.05, 0.1)
        + vec3(0.1, 0.56, 0.9) * drawn * (0.4 + 0.6 * lines + 0.7 * pulse)
        + vec3(0.03, 0.17, 0.27) * lines + vec3(0.06, 0.26, 0.38) * pulse
        + vec3(0.18, 0.62, 0.95) * rim;
}
vec4 hologram(vec3 at, vec3 wall, vec3 normal, vec3 to_eye) {
    int look = int(u_scan_look.x + 0.5);
    float along = scan_along(at);
    float above = (along - u_scan.x) / u_scan.z;        // in widths of the line of light
    float line = exp(-above * above * (above > 0.0 ? 0.9 : 3.0));
    vec3 light = SCAN_LIGHTS[look] * line;
    float rim = pow(1.0 - abs(dot(normal, to_eye)), 2.2);
    vec3 facing = abs(normal), units = at / u_scan.z;
    vec2 flat_at = facing.y > max(facing.x, facing.z) ? units.xz
        : facing.x > facing.z ? units.zy : units.xy;
    float drawn = clamp(dot(wall, vec3(0.3, 0.6, 0.1)), 0.0, 1.0);
    vec3 fine = fwidth(units);          // of the point: flat_at jumps from wall to wall
    vec2 flat_fine = facing.y > max(facing.x, facing.z) ? fine.xz
        : facing.x > facing.z ? fine.zy : fine.xy;
    float edge = (u_scan.y - along) / u_scan.z;
    Scanned p = Scanned(units, flat_at, flat_fine, drawn, smoothstep(0.03, 0.2, fwidth(drawn)),
                        rim, above, edge, above / max(above + edge, 1e-3),
                        smoothstep(0.6, 0.8, facing.y), u_scan.w, u_scan_look.w);
    if (above <= 0.0) return vec4(light, 0.0);          // it shines on what is real
    vec3 found = look == 1 ? scan_blueprint(p) : look == 2 ? scan_blocks(p, facing)
        : look == 3 ? scan_shield(p) : look == 4 ? scan_code(p) : look == 5 ? scan_faulty(p)
        : look == 6 ? scan_forged(p) : look == 7 ? scan_dust(p)
        : scan_blue(at, wall, rim, edge, p.place);
    found *= scan_form(normal);
    // The top of the scan glows while it rises.
    found += 0.85 * SCAN_LIGHTS[look] * exp(-edge * edge * 1.5);
    return vec4(found + light, 1.0);
}
"""
