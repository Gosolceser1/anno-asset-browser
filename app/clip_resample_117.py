"""The keys Anno 117 really plays: its loader makes new ones from a clip's own.

Installed Anno117.exe, PROVEN (docs/shared/fixes/animation-and-feedback.md, "Clip keys"):

- the .rdm reader turns each key of a track to the side of the one before it;
- the loader (0x1422fbf40) samples every track at a fixed step and packs the
  result (translations as half floats). Its step doubles for long clips only
  up to a limit, and the limit it is given is 0;
- a clip rarely ends on a step. The last new key then lies beyond the end,
  placed so that the way to it passes the clip's own last key in time;
- data/shaders/fx/animation.fx mixes two neighbours as they are, without
  looking for the shorter way round (``AnimationTrack.aligned``).

Not reproduced: rotations are packed in 20 bits a component.
"""
from __future__ import annotations

import math
import struct
from dataclasses import replace

import engine_runtime
from rdm_animation import AnimationTrack, one_hemisphere

GAME = "117"
_STEP = (0x1422FC02A, "6bc8", 1)            # imul ecx, eax, step
_DOUBLINGS = (0x14A5B4EAB, "c6442438", 1)   # mov byte [rsp+0x38], limit
_MILLISECONDS = 1000.0                      # of the times rdm_animation gives in seconds

_CACHE = {}


def step_ms(install_root=None):
    """Milliseconds between two keys, or None when NOT FOUND in the exe."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        reader = engine_runtime.open_reader(GAME, root)
        step = reader.immediate(*_STEP, "ClipKeyStep")
        doublings = reader.immediate(*_DOUBLINGS, "ClipKeyStepDoublings")
        # With another limit the step would follow the clip's length by a rule not read here.
        _CACHE[root] = step if step and doublings == 0 else None
    return _CACHE[root]


def resampled(clip, step):
    """*clip* with the keys the game makes of it at *step* milliseconds."""
    if not step or clip.duration <= 0.0:
        return clip
    made = {}
    records = []
    for record in clip.records:
        tracks, known = [], {}      # known: most tracks of a record have their keys at the same times
        for track in record.tracks:
            made[id(track)] = _resampled_track(
                track, round(record.duration * _MILLISECONDS), step, known)
            tracks.append(made[id(track)])
        records.append(replace(record, tracks=tracks))
    return replace(clip, records=records, tracks=[made[id(track)] for track in clip.tracks])


def _places(times, length, step):
    """``(times, places, beyond)`` of the new keys of a track with keys at *times*:
    each lies on the way from a key to the next one, by a share of it. *beyond* is
    the share of the last way that the last key is at, None when that one ends there."""
    ends = [time * _MILLISECONDS for time in times]
    last, place, places = len(ends) - 1, 0, []
    ats = [number * step for number in range(math.ceil(length / step) + 1)]
    inside = [at for at in ats if at <= length]
    for at in inside:
        while place < last and ends[place + 1] <= at:
            place += 1
        following = min(place + 1, last)
        span = ends[following] - ends[place]
        places.append((place, following, (at - ends[place]) / span if span > 0.0 else 0.0))
    beyond = None
    if len(inside) < len(ats):
        beyond = (ends[last] - (ats[-1] - step)) / step
        if beyond <= 0.0:                   # the track ended before: it holds
            beyond = 1.0
    return [at / _MILLISECONDS for at in ats], places, beyond


def _resampled_track(track, length, step, known):
    if len(track.times) < 2:
        return track                        # one key: the same at every step
    key = tuple(track.times)
    if key not in known:
        known[key] = _places(key, length, step)
    times, places, beyond = known[key]
    rotations, translations = list(one_hemisphere(track.rotations)), track.translations
    turns, moves = [], []                   # moves: all numbers in a row
    for place, following, share in places:
        ax, ay, az, aw = rotations[place]
        bx, by, bz, bw = rotations[following]
        turns.append(_unit(ax + (bx - ax) * share, ay + (by - ay) * share,
                           az + (bz - az) * share, aw + (bw - aw) * share))
        ax, ay, az = translations[place]
        bx, by, bz = translations[following]
        moves += (ax + (bx - ax) * share, ay + (by - ay) * share, az + (bz - az) * share)
    if beyond is not None:
        turns.append(_unit(*_beyond(turns[-1], rotations[-1], beyond)))
        moves += _beyond(moves[-3:], translations[-1], beyond)
    halves = struct.Struct(f"<{len(moves)}e")
    moves = iter(halves.unpack(halves.pack(*moves)))
    return AnimationTrack(track.name, list(times), turns, list(zip(moves, moves, moves)),
                          aligned=True)


def _beyond(first, passed, share):
    """The end of a way from *first* that is at *passed* after *share* of it."""
    return tuple((b - (1.0 - share) * a) / share for a, b in zip(first, passed))


def _unit(x, y, z, w):
    size = math.sqrt(sum((x * x, y * y, z * z, w * w)))
    return (x / size, y / size, z / size, w / size) if size > 0.0 else (0.0, 0.0, 0.0, 0.0)
