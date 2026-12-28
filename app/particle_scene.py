"""What the scene around a particle does to it: soft edges, the wind, the pull
toward the camera and the fading with distance.

particle.fx (Anno 1800) and particle_bindless.fx (Anno 117) hold the same code
for the first three; the fading is Anno 117's alone. Every number is read from
the loaded game's own shader source, the wind's upper limit from its exe
(weather_1800, weather_117). A number that is NOT FOUND leaves its part out.

PROVEN, addresses of the analysed exes:

* soft edges (GetSoftParticleFactor): the alpha falls to 0 where the scene lies
  less than ``share`` x the particle's width behind it, ``most`` metres at the
  most. A CFG asks for it with SoftParticlesEnabled. Only the main list draws
  so: Anno 1800 0x141d994ab-0x141d994fe, list 3; Anno 117 0x1425a3380, passes 5
  and 6. An effect with EarlyPass is drawn in another list (117 0x1425a1ac0; that
  1800's list 3 is the one without them is INFERRED), and in 117 so is one with an
  OpaqueWithDepth material (bit 6, 0x14262e540).
* wind: 1800 0x141d99188-0x141d991dd, 117 0x1425a31c9-0x1425a3221: milliseconds
  of one baked frame x TimeScale x WindImpact x min(wind strength, limit).
  The vertex shader moves a particle by (age / life) ^ 2 x life x that x a step.
* pull (UseDepthBias, 1800 also UseVeryHighDepthBias): the depth is the one of a
  place some metres nearer to the camera.
"""
from __future__ import annotations

import math
from dataclasses import dataclass

import shader_sources
import weather_1800
import weather_117

EFFECTS = {"1800": "data/shaders/fx/particle.fx",
           "117": "data/shaders/fx/particle_bindless.fx"}
FUNCTIONS = {"1800": "data/shaders/include/functions_particle.fxh",
             "117": EFFECTS["117"]}
WIND_LIMITS = {"1800": weather_1800.particle_wind_limit,
               "117": weather_117.particle_wind_limit}
_NUMBER = r"([0-9]*\.?[0-9]+)f?"
_PULL = {"1800": (rf"BIAS_AMOUNT_WS\s*=\s*UseVeryHighDepthBias\(\)\s*\?\s*[0-9.]+f?\s*:\s*{_NUMBER}",
                  rf"BIAS_AMOUNT_WS\s*=\s*UseVeryHighDepthBias\(\)\s*\?\s*{_NUMBER}"),
         "117": (rf"BIAS_AMOUNT_WS\s*=\s*{_NUMBER}", None)}
_FADE = r"distanceFade\s*=\s*RemapClamp\(\s*camDist\s*,\s*([^)]*)\)"


@dataclass(frozen=True)
class Rules:
    """One game's numbers; None: NOT FOUND, or not in this game."""
    soft_share: float | None    # SOFT_DELTA_THRESHOLD, of the particle's width
    soft_most: float | None     # metres
    wind_step: float | None
    wind_limit: float | None
    pull: float | None          # metres, UseDepthBias
    strong_pull: float | None   # metres, UseVeryHighDepthBias (1800)
    fade: tuple | None          # near, far, share there, share here (117)

    @property
    def softens(self):
        return self.soft_share is not None and self.soft_most is not None


def rules(game, read=None):
    """*game*'s :class:`Rules`."""
    game = str(game)
    if game not in EFFECTS:
        return None

    def number(path, pattern, name):
        return shader_sources.source_number(game, path, pattern, name, read=read)

    effect = EFFECTS[game]
    plain, strong = _PULL[game]
    fade = shader_sources.source_constant(
        game, effect, _FADE, "particle distanceFade", read=read, group=1,
        parse=_four) if game == "117" else None
    return Rules(
        number(effect, rf"#define\s+SOFT_DELTA_THRESHOLD\s+{_NUMBER}", "SOFT_DELTA_THRESHOLD"),
        number(FUNCTIONS[game], rf"softThresholdVS\s*=\s*min\(\s*{_NUMBER}\s*,",
               "softThresholdVS"),
        number(effect, rf"windOffsetPerFrame\s*=[^;]*\*\s*{_NUMBER}\s*;", "windOffsetPerFrame"),
        WIND_LIMITS[game](),
        number(effect, plain, "BIAS_AMOUNT_WS"),
        number(effect, strong, "BIAS_AMOUNT_WS strong") if strong else None, fade)


def _four(raw):
    numbers = tuple(float(part.strip().rstrip("fF")) for part in raw.split(","))
    if len(numbers) != 4:
        raise ValueError("wrong number of values")
    return numbers


def softens(found, effect, record):
    """True when the particles of the entry *record* fade out near the scene."""
    return bool(found and found.softens and record.get("soft") and not record.get("early")
                and not any(material.opaque for material in effect.materials))


def pull_of(found, record):
    """Metres the entry *record* is drawn nearer to the camera."""
    if not found or not record.get("depthBias"):
        return 0.0
    strong = record.get("strongDepthBias") and found.strong_pull
    return strong or found.pull or 0.0


def soft_edge(found, gap, width):
    """What is left of the alpha of a particle *width* metres wide with the
    scene *gap* metres behind it. The fragment shaders follow this."""
    return min(max(gap / min(found.soft_most, found.soft_share * width), 0.0), 1.0)


def wind_reach(found, effect, record, wind):
    """World offset, for each frame of its life, of a particle at its end:
    *wind* is ``((x, z), strength)`` in the viewer's space, or None."""
    impact = record.get("windImpact", 0.0)
    if (not impact or not wind or wind[1] is None or not found
            or found.wind_step is None or found.wind_limit is None):
        return (0.0, 0.0)
    (x, z), strength = wind
    amount = (effect.frame_time * record.get("timeScale", 1.0) * impact
              * min(strength, found.wind_limit) * found.wind_step)
    return x * amount, z * amount


def wind_share(age, life):
    """How many times wind_reach a particle *age* of its *life* frames old has gone."""
    return (age / life) ** 2 * life if life else 0.0


def distance_share(found, matrix, centre, eye):
    """Anno 117's DistanceFade: what is left of the alpha of an effect whose
    *centre* (object space) lies so far from the camera at *eye*."""
    if found is None or found.fade is None or eye is None:
        return 1.0
    near, far, here, there = found.fade
    share = min(max((math.dist(_placed(matrix, centre), eye) - near) / (far - near), 0.0), 1.0)
    return here + (there - here) * share


def camera_place(view):
    """The camera's world place, from a column-major view matrix."""
    return tuple(-sum(view[r * 4 + c] * view[12 + c] for c in range(3)) for r in range(3))


_SAID = ("soft", "early", "depthBias", "strongDepthBias", "windImpact", "timeScale", "shadows")


class Scene:
    """What stands around the effects of one frame. *found*: the game's Rules;
    *wind*: ``((x, z), strength)`` in the viewer's space or None; *lamps*: callable
    ``(place) -> lamps`` for Anno 117's smoke (particle_lamps_117) or None; *eye*:
    the camera's place. ``depth``: gl_particles' copy of this frame's depth."""

    def __init__(self, found, wind=None, lamps=None, eye=None):
        self.depth = None
        self.found, self.wind, self.lamps, self.eye = found, wind, lamps, eye

    def around(self, emitter, matrix):
        """What *emitter*, standing at *matrix*, draws with."""
        record, effect, found = emitter.record, emitter.effect, self.found
        # What only the entry and the wind decide is worked out again when they change.
        says = (id(found), id(effect), self.wind, *map(record.get, _SAID))
        kept = emitter.__dict__.get("stands_around")
        if kept is None or kept[0] != says:
            kept = emitter.__dict__["stands_around"] = says, {
                "soft": softens(found, effect, record), "pull": pull_of(found, record),
                "wind": wind_reach(found, effect, record, self.wind),
                "frameSeconds": 0.001 * effect.frame_time * record.get("timeScale", 1.0),
                "shadows": record.get("shadows", False), "distanceShare": 1.0}, any(
                    material.distance_fade for material in effect.materials)
        given = dict(kept[1])
        if kept[2]:
            given["distanceShare"] = distance_share(found, matrix, effect.center, self.eye)
        if self.lamps is not None and any("rtbk" in maps for maps in emitter.maps.values()):
            given["lamps"] = self.lamps(_placed(matrix, effect.center))
        return given


def _placed(matrix, point):
    x, y, z = point
    return tuple(matrix[r] * x + matrix[4 + r] * y + matrix[8 + r] * z + matrix[12 + r]
                 for r in range(3))
