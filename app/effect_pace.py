"""When the time of an effect of the exploded view slows down or speeds up (slow_motion.Clock), as
the director of a film would have it: once, for the one large moment, before the blow and not
during it. The blow comes at full speed, and for a blink all is slower. What is heavy never
falls faster than as always; faster is only what repeats itself, or whirls.

When that is follows from the ways of the pieces, for each building is another one. The effects
that are not here keep an even beat on purpose: a wave, a machine, a card that opens.

What is large takes longer, by the square root of its size, as films of small models are slowed
down: the ways of the pieces are as long as the building is large, and in the same time a large
one would fall like a toy.
"""
from __future__ import annotations

import math

from slow_motion import Clock, Knot, slow, stop

LIGHT, HARDEST = 0.03, 0.13     # seconds all is slow after a light blow, and the hardest
HOUSE, LONGEST = 6.0, 1.5       # the diagonal of a house, whose time is as it is; a larger one
                                # takes longer, but no more than so many times as long
# Of the first shell: seconds from its hit, and how fast time runs then.
GOES_IN = (-1.05, 1.0), (-0.68, 0.2), (-0.17, 0.2), (-0.12, 0.07), (0.09, 0.07), (0.24, 1.0)
BALANCE = 0.16                  # radians: a building that falls over has passed its balance


def _starts(flying):
    return min(way.starts for way in flying)


def _ends(flying):
    return max(way.ends for way in flying)


def _heaviest(flying):
    return max(flying, key=lambda way: way.weight)


def _last(flying):
    """The one that comes to its place, or goes, as the last; of several the heaviest."""
    return max(flying, key=lambda way: (round(way.starts + way.lasts, 2), way.weight))


def _blow(at, hard):
    """All is slower after a blow, as long as that was *hard*, 0 to 1."""
    return stop(at, LIGHT + (HARDEST - LIGHT) * min(1.0, hard))


def _rhythm(paces, times):
    """Knots of these *paces*, the first at the first of the *times* and the last at the last."""
    return [Knot(*own) for own in zip(times, paces)]


def _few_many_last(times, many, last):
    """The first three as always, then faster by *many* where it repeats, and *last*."""
    times = sorted(times)
    if len(times) < 6:
        return []
    third, end = times[2], times[-1]
    way = end - third
    return _rhythm((1.0, many, many, last), (third, third + 0.3 * way, third + 0.7 * way, end))


# ---- taken apart: of the Leavings that fly

def _blown_up(flying):
    return _blow(_heaviest(flying).starts + 0.05, 0.6)


def _hangs(flying):
    """The bang as always, and it stands where the pieces are thrown up the highest."""
    tops = sorted(way.top for way in flying)
    return slow(max(_starts(flying) + 0.3, tops[len(tops) // 2]), 0.09, 2.0, 0.3, 0.4)


def _bullet_time(lasts):
    """The same, but it stands nearly still for so long: the camera goes a long way then."""
    def paces(flying):
        tops = sorted(way.top for way in flying)
        return slow(max(_starts(flying) + 0.3, tops[len(tops) // 2]), 0.015, lasts, 0.3, 0.4)
    return paces


def _under_fire(flying):
    """Time nearly stands while the shots come in, and once more, shortly, when all flies."""
    tops, begins = sorted(way.top for way in flying), _starts(flying)
    return [*slow(begins - 0.14, 0.0135, 9.0, 0.3),
            *slow(max(begins + 0.3, tops[len(tops) // 2]), 0.12, 0.9, 0.3, 0.4)]


def _shelled(flying):
    """Shortly before the first hit time is slow, while the camera swings to the side of the shell
    (shell_ride), and nearly stands while that goes into the wall; the last one stands in the air
    shortly before it is there."""
    hits = sorted({way.scene.struck.at for way in flying if way.scene.struck.place is not None})
    first, last = hits[0], hits[-1]
    goes_in = [Knot(first + at, pace) for at, pace in GOES_IN]
    if first == last:
        return goes_in
    return [*goes_in, *slow(last - 0.2, 0.05, 2.0, 0.35, 0.2), *_blow(last, 2.0)]


def _quake(flying):
    """The ground floor gives in, and the whole house drops."""
    fails = min(way.fails for way in flying)
    blows = [blow for way in flying for blow in way.strikes if blow.at > fails + 0.1]
    hard = 0.5 * max(blow.hard for blow in blows)
    hits = min(blow.at for blow in blows if blow.hard >= hard)
    return [*slow(fails + 0.25 * (hits - fails), 0.35, 0.6), *_blow(hits, 2.0 * hard)]


def _slammed(flying):
    """The second time: all hangs there in pieces."""
    way = _heaviest(flying)
    return [*slow(way.up_at[1] - 0.1, 0.2, 0.8, 0.25), *_blow(way.strikes[-2].at, 1.0)]


def _felled(flying):
    way = _heaviest(flying)
    ends = way.strikes[0].at
    passed = next((at for at in (way.starts + 0.02 * number for number in range(500))
                   if at >= ends or way.at(at).angle > BALANCE), ends)
    if passed >= ends - 0.3:        # too low to tip over: it collapses
        return []
    return [*slow(passed, 0.35, 0.7), *_blow(ends, way.strikes[0].hard)]


def _storm(flying):
    """The largest piece of the roof is torn off."""
    high = max(way.high for way in flying)
    return slow(_heaviest([way for way in flying if way.high > 0.7 * high]).starts + 0.25,
                0.3, 0.6)


def _winds_up(flying):
    begins, ends = _starts(flying), _ends(flying)
    return _rhythm((0.8, 1.25, 1.0), (begins, begins + 0.8 * (ends - begins), ends + 0.3))


def _weight_is_back(flying):
    way = _heaviest(flying)
    return [*slow(way.falls_at - 0.1, 0.15, 0.6, 0.25), *_blow(way.strikes[-1].at, 1.0)]


def _into_the_hole(flying):
    """Faster and faster; the last one hangs at its edge."""
    begins, last = _starts(flying), _last(flying)
    edge = last.starts + 0.72 * last.lasts
    return _rhythm((1.0, 1.8, 0.25, 0.25, 1.0), (
        begins, max(begins, edge - 0.5), edge, edge + 0.15, edge + 0.3))


def _goes_under(flying):
    return slow(_ends(flying) - 0.5, 0.5, 0.6)


def _lifted(flying):
    last = _last(flying)
    return [*_few_many_last([way.starts for way in flying], 1.8, 0.6),
            Knot(last.starts + 0.6 * last.lasts, 0.6), Knot(last.ends, 1.0)]


# ---- put together: of the Ways that come, without the ground

def _one_after_another(many, last_pace):
    """Faster where it repeats; the last piece hangs, and shuts as always."""
    def paces(flying):
        last = _last(flying)
        knots = [knot for knot in _few_many_last(
            [way.hits for way in flying], many, 1.0) if knot.played < last.hits - 0.75]
        return [*knots, *slow(last.hits - 0.45, last_pace, 0.4), *_blow(last.hits, last.weight)]
    return paces


def _the_roof(flying):
    """It hangs in the sky before it falls."""
    last = _last(flying)
    return [*slow(last.starts + 0.35, 0.25, 0.6), *_blow(last.hits, last.weight)]


def _rain_stands(flying):
    """In the middle of it the rain stands still, and one goes around it."""
    hits = sorted(way.hits for way in flying)
    return slow(hits[len(hits) // 2] - 0.3, 0.1, 1.2, 0.25, 0.25)


def _grows(flying):
    begins, last = _starts(flying), _last(flying)
    way = last.hits - begins
    return _rhythm((1.0, 1.4, 1.4, 0.6, 1.0), (
        begins, begins + 0.2 * way, begins + 0.65 * way, last.hits - 0.1, last.hits))


def _settles(flying):
    begins, ends = _starts(flying), _last(flying).hits
    return _rhythm((1.1, 1.1, 0.7, 1.0), (begins, begins + 0.4 * (ends - begins), ends - 0.2, ends))


def _the_last_docks(flying):
    last = _last(flying)
    return [*slow(last.hits - 0.45, 0.5, 0.5), *_blow(last.hits, last.weight)]


def _rises(flying):
    """The first stones tremble and find each other slowly."""
    begins = _starts(flying)
    return [Knot(begins, 0.6), Knot(begins + 0.5, 1.0),
            *_one_after_another(1.6, 0.35)(flying)]


def _rushes_home(flying):
    """It hangs in the air, all apart, and then all of it goes into one bang."""
    begins, hits = _starts(flying), _heaviest(flying).hits
    hangs = slow(begins + 0.5, 0.1, 1.0)
    way = hits - hangs[-1].played
    return [*hangs, Knot(hits - 0.6 * way, 1.5), Knot(hits - 0.25 * way, 1.0), *_blow(hits, 1.0)]


AROUND, THROUGH, FIRE = ("Blown up, bullet time: " + way for way in (
    "once around it", "flown through", "under fire"))
SHELLED = "Shelled from far away"
PACES = {
    "Blown up": _blown_up,
    "Blown up in slow motion": _hangs,
    AROUND: _bullet_time(16.0),
    THROUGH: _bullet_time(16.0),
    FIRE: _under_fire,
    SHELLED: _shelled,
    "Shaken down by an earthquake": _quake,
    "Lifted and slammed by gravity": _slammed,
    "Felled like a tree": _felled,
    "Torn away by a storm": _storm,
    "Carried off by a whirlwind": _winds_up,
    "Losing its weight, then crashing down": _weight_is_back,
    "Into a black hole": _into_the_hole,
    "Swallowed by the ground": _goes_under,
    "Lifted off piece by piece": _lifted,
    "From the middle outwards": _one_after_another(1.6, 0.35),
    "From the outside in": _one_after_another(1.6, 0.35),
    "Floor by floor from the sky": _the_roof,
    "Raining down, tumbling": _rain_stands,
    "Growing out of the ground": _grows,
    "Whirlwind": _settles,
    "Orbit, docking one by one": _the_last_docks,
    "Magnet, floating pieces snap in": _the_last_docks,
    "Rebuilt from its ruin": _rises,
    "Explosion running backwards": _rushes_home,
}
# Where the camera waits for the slow motion.
HANGS = {"Blown up in slow motion", AROUND, THROUGH, FIRE}


def longer(size):
    """How many times as long it all takes in a model with that diagonal as in a house."""
    return min(LONGEST, max(1.0, math.sqrt(size / HOUSE)))


def clock_of(name, flying, size=HOUSE):
    """The slow_motion.Clock of the effect *name*, whose pieces have the ways *flying*, for a
    model with the diagonal *size*."""
    paces = PACES.get(name)
    return Clock(paces(flying) if paces and flying else (), name in HANGS, longer(size))
