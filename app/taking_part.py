"""Which movement of the ground (moving_ground) and which one of the people on it (swept_away)
belongs to which effect that takes a building apart."""
from __future__ import annotations

import disassembly_ways as ways
import moving_ground
import shaken_ways
import swept_away

QUAKING = 0.3           # the second at which people begin to stumble in an earthquake,
WINDY = 1.0             # and those at which the storm, the whirlwind or the hole takes them
_SLAMS = shaken_ways.LIFTS, shaken_ways.RISES, shaken_ways.SLAMS, shaken_ways.SLAMMED


def _hardest(strikes):
    """The falling.Landing that is felt most, None without any."""
    return max(strikes, key=lambda hit: hit.hard, default=None)


def _wind_of(scene, strikes):
    """What crashes down blows the people around it over."""
    hit = _hardest(strikes)
    if hit is None:
        return swept_away.Sweep(scene, 0.0)
    return swept_away.Throws(scene, hit.at, swept_away.SHOVED, swept_away.SHOVED_UP,
                             (hit.place[0], hit.place[2]))


def of(name, scene, flying, ends):
    """``(the moving_ground.Ground, the swept_away.Sweep)`` of the effect *name*; *flying*: the
    disassembly_ways.Leaving of all that goes, which is over when it *ends*."""
    strikes = [hit for way in flying for hit in way.strikes]
    begins = min((way.starts for way in flying), default=0.0)
    ground = scene, strikes, ends
    if name.startswith("Blown up"):
        return moving_ground.Ground(*ground), swept_away.Throws(scene, begins)
    if name == "Shelled from far away":
        return moving_ground.Ground(*ground), swept_away.Throws(
            scene, max(way.starts for way in flying))
    if name == "Shaken down by an earthquake":
        return (moving_ground.Quaking(*ground),
                swept_away.Stumbles(scene, QUAKING, ends + moving_ground.CALMS))
    if name == "Lifted and slammed by gravity":
        return moving_ground.Hauled(*ground, *_SLAMS), swept_away.Slammed(scene, *_SLAMS)
    if name == "Torn away by a storm":
        return moving_ground.Stormy(*ground), swept_away.Swept(scene, WINDY)
    if name == "Carried off by a whirlwind":
        return moving_ground.Whirled(*ground), swept_away.Whirled(scene, WINDY)
    if name == "Losing its weight, then crashing down":
        falls = ways.fall_time(moving_ground.FLOATS)
        return (moving_ground.Weightless(*ground, begins, ways.CRASH, falls),
                swept_away.Lifted(scene, begins, ways.CRASH))
    if name == "Into a black hole":
        return moving_ground.Sucked(*ground), swept_away.Sucked(scene, WINDY)
    if name == "Swallowed by the ground":
        largest = max(flying, key=lambda way: way.weight, default=None)
        return (moving_ground.Sagging(*ground, largest.sunk if largest else lambda _at: 0.0),
                swept_away.Slides(scene, begins))
    if name == "Lifted off piece by piece":
        return moving_ground.Lifted(*ground), swept_away.Sweep(scene, 0.0)
    return moving_ground.Ground(*ground), _wind_of(scene, strikes)
