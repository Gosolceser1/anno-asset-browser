"""The air that a blast or a heavy blow of the Show effects pushes away: a wave that runs out from
the place, throws back whatever is light and then sucks it in again, as real ones do. Plants
(``GLSL``), cloth (cloth_rides), smoke, dust and fire (``SMOKE_GLSL``) feel it.

A look of the viewer, not something the games do: so are the numbers below. Lengths are shares
of the model's diagonal, times are seconds of the effect, before it is slowed down.
"""
from __future__ import annotations

import ctypes
import math
from typing import NamedTuple

import banner_flaps

MOST = 4                # so many waves are felt at once, the strongest ones
FAST = 2.2              # diagonals a second that a wave runs,
FRONT = 0.05            # seconds until it blows fully where it has come to,
LASTS = 0.4             # and until it turns round and sucks
BLOWS = 16.0            # the strongest one, in the strength of the games' winds
REACH = 0.45            # so far away it is half as strong
SOFT = 0.12             # what lands softer than that moves no air
AT_ONCE = 0.12          # seconds: what hits within that is one blow
TOGETHER = 1.4          # the hardest that many blows at once can be
RUNS, RING, STEEP = 0.16, 0.022, 0.35    # diagonals: how fast rings go, how wide one is; how steep
CARRIES = 0.11          # diagonals a second that it carries smoke, for each strength of a wind
STAYS = 0.4             # of that way is left when it is over
OVER = 8.0 * LASTS      # seconds after which nothing is left of one


class Blow(NamedTuple):
    """At the second *at* something hits *place* (x, z), so *hard* (1: the heaviest piece)."""
    at: float
    place: tuple
    hard: float


class Wave(NamedTuple):
    """A Blow on its way now: from (*x*, *z*), its *gone* seconds, and how *strong* it began."""
    x: float
    z: float
    gone: float
    strong: float


def blows(strikes):
    """The Blows of the falling.Landings *strikes*; those that are at once are one."""
    found, own = [], []
    for strike in sorted((one for one in strikes if one.hard > SOFT), key=lambda one: one.at):
        if own and strike.at - own[0].at > AT_ONCE:
            found.append(_as_one(own))
            own = []
        own.append(strike)
    return found + [_as_one(own)] if own else found


def _as_one(strikes):
    whole = sum(one.hard for one in strikes)
    return Blow(strikes[0].at,
                tuple(sum(one.place[axis] * one.hard for one in strikes) / whole
                      for axis in (0, 2)),
                min(TOGETHER, math.sqrt(sum(one.hard ** 2 for one in strikes))))


def of(ways):
    """The Blows of an effect: of the *ways* (piece -> its Way), those of a stack once."""
    return blows(strike for way in {id(way): way for way in ways.values()}.values()
                 for strike in way.strikes)


def waves(found, seconds):
    """The Waves of the Blows *found* that are on their way then, at most MOST."""
    under_way = [Wave(*blow.place, seconds - blow.at, BLOWS * blow.hard)
                 for blow in found if 0.0 < seconds - blow.at < OVER]
    return sorted(under_way, key=lambda wave: -wave.strong * math.exp(-wave.gone / LASTS))[:MOST]


def push(under_way, size, x, z):
    """The wind (x, z) of the Waves *under_way* at that place, for a model so large."""
    pushed_x = pushed_z = 0.0
    for wave in under_way:
        away_x, away_z = x - wave.x, z - wave.z
        far = math.hypot(away_x, away_z)
        blown = wave.strong * _blown(wave.gone - far / (FAST * size), far / (REACH * size))
        if far > 1e-6:
            pushed_x += blown * away_x / far
            pushed_z += blown * away_z / far
    return pushed_x, pushed_z


def _blown(since, far):
    """The share of its strength *since* it came to a place that is so *far* away."""
    if since <= 0.0:
        return 0.0
    return (min(1.0, since / FRONT) * (1.0 - since / LASTS) * math.exp(-since / LASTS)
            / (1.0 + far * far))


def drift(under_way, size, x, z, age):
    """How far (x, z) those Waves have carried smoke there that is *age* seconds old: what is born
    after a wave has passed knows nothing of it, so a flame leans over and stays on its fire."""
    moved_x = moved_z = 0.0
    for wave in under_way:
        away_x, away_z = x - wave.x, z - wave.z
        far = math.hypot(away_x, away_z)
        since = wave.gone - far / (FAST * size)
        if since <= 0.0 or far <= 1e-6:
            continue
        reach = far / (REACH * size)
        way = (wave.strong * CARRIES * size * (_carried(since) - _carried(max(0.0, since - age)))
               / (1.0 + reach * reach))
        moved_x += way * away_x / far
        moved_z += way * away_z / far
    return moved_x, moved_z


def _carried(since):
    """Seconds of its first speed that a wave has carried smoke, *since* it came: there, and most
    of the way back."""
    u = since / LASTS
    return LASTS * (u * math.exp(-u) + STAYS * (1.0 - math.exp(-u)))


UNIFORMS = ("u_waves", "u_wave_count", "u_wave_size")
_WAVES = f"""
uniform vec4 u_waves[{MOST}];           // Wave: x, z, gone, strong
uniform int u_wave_count;
uniform float u_wave_size;              // the model's diagonal
"""
# ``drift`` for a particle.
DRIFT_GLSL = f"""
float wave_carried(float since) {{
    float u = max(since, 0.0) / {LASTS};
    return {LASTS} * (u * exp(-u) + {STAYS} * (1.0 - exp(-u)));
}}
vec2 wave_drift(vec2 place, float age) {{
    vec2 moved = vec2(0.0);
    for (int number = 0; number < u_wave_count; number++) {{
        vec4 wave = u_waves[number];
        vec2 away = place - wave.xy;
        float far = length(away);
        float since = wave.z - far / ({FAST} * u_wave_size);
        if (since <= 0.0 || far <= 1e-6) continue;
        float reach = far / ({REACH} * u_wave_size);
        moved += away / far * wave.w * {CARRIES} * u_wave_size
            * (wave_carried(since) - wave_carried(since - age)) / (1.0 + reach * reach);
    }}
    return moved;
}}
"""
SMOKE_GLSL = _WAVES + DRIFT_GLSL
# The rings on water, that go out much slower than the air: how its surface leans.
RINGS_GLSL = _WAVES + f"""
uniform float u_wave_side;              // -1: the model is mirrored, the waves are not
vec2 water_rings(vec2 place) {{
    vec2 leans = vec2(0.0);
    for (int number = 0; number < u_wave_count; number++) {{
        vec4 wave = u_waves[number];
        vec2 away = place - wave.xy;
        float far = length(away);
        if (far <= 1e-6) continue;
        float behind = ({RUNS} * u_wave_size * wave.z - far) / ({RING} * u_wave_size);
        leans += away / far * wave.w / {BLOWS} * {STEEP} * sin(6.2832 * behind)
            * exp(-0.5 * (behind - 1.0) * (behind - 1.0)) * min(1.0, wave.z / 0.15)
            * max(0.0, 1.0 - wave.z / {OVER});
    }}
    return leans;
}}
"""
# ``g_wind``: cWindDirection and cWindStrength with the waves; the game's own without any.
GLSL = _WAVES + f"""
vec3 g_wind = vec3(0.0);
void feel_waves(vec2 place) {{
    g_wind = u_wind;
    if (u_wave_count == 0) return;
    vec2 blows = u_wind.xy * u_wind.z;
    for (int number = 0; number < u_wave_count; number++) {{
        vec4 wave = u_waves[number];
        vec2 away = place - wave.xy;
        float far = length(away);
        float since = wave.z - far / ({FAST} * u_wave_size);
        if (since <= 0.0 || far <= 1e-6) continue;
        float reach = far / ({REACH} * u_wave_size);
        blows += away / far * wave.w * min(1.0, since / {FRONT}) * (1.0 - since / {LASTS})
            * exp(-since / {LASTS}) / (1.0 + reach * reach);
    }}
    float strong = length(blows);
    g_wind = strong > 1e-6 ? vec3(blows / strong, strong) : vec3(u_wind.xy, 0.0);
}}
"""


class Air(NamedTuple):
    """The Waves *under_way* in the space of the view around a model so large (*size*), and the
    banner_flaps.Flaps of the same Blows, which last longer."""
    under_way: tuple = ()
    size: float = 1.0
    flaps: tuple = ()

    @classmethod
    def at(cls, found, seconds, size):
        """That of the Blows *found* at that second."""
        return cls(tuple(waves(found, seconds)), size, banner_flaps.flaps(found, seconds))

    def push(self, x, z):
        return push(self.under_way, self.size, x, z) if self.under_way else (0.0, 0.0)

    def drift(self, x, z, age):
        return drift(self.under_way, self.size, x, z, age)

    def bind(self, gl, location):
        """Set the UNIFORMS of the program in use; *location(name)*: of each."""
        gl.glUniform1i(location("u_wave_count"), len(self.under_way))
        if self.under_way:
            values = [value for wave in self.under_way for value in wave]
            gl.glUniform4fv(location("u_waves"), len(self.under_way),
                            (ctypes.c_float * len(values))(*values))
            gl.glUniform1f(location("u_wave_size"), self.size)

    def mirrored(self):
        """The same where the model's x is the other way round."""
        return Air(tuple(wave._replace(x=-wave.x) for wave in self.under_way), self.size,
                   banner_flaps.mirrored(self.flaps))


STILL = Air()
