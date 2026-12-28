"""Which clips a feedback actor shows at one moment, and how much of each.

A sequence that replaces another fades in while the old one fades out
(Anno1800.exe 0x141dbc810, weights 0x142399c10): a clip rises from the floor
weight to 1 over the span; once replaced it falls from the weight it had
then. The pose is the normalised sum. The ``timing`` read here is
``AssetBrowser._feedback_step_timing``'s: windows on one record that is seen
up to ``length`` and then repeats from ``lead``.
"""
from __future__ import annotations

import bisect

from feedback_timeline import loop_clock

_SAME_MS = 0.0005        # half a millisecond: the engine compares whole ones


def layers(timing, elapsed):
    """``[(clip, seconds into it, share)]``, the newest first; shares sum
    to 1."""
    span = timing.get("blend") or 0.0
    recent = []
    for play in _plays(timing, elapsed):
        recent.append(play)
        if elapsed - play[1] >= span:
            break
    weights = [_weight(recent, place, elapsed, timing) for place in range(len(recent))]
    total = sum(weights)
    shown = [(play, weight / total) for play, weight in zip(recent, weights)
             if weight > 0.0] if total > 0.0 else [(recent[0], 1.0)]
    return [(*_pose(window, local), share) for (window, _began, local), share in shown]


def _pose(window, local):
    from rdm_skin import sequence_pose
    return sequence_pose(window["clip"], window["timing"], max(local, 0.0))


def _weight(recent, place, elapsed, timing):
    """The weight of ``recent[place]``; ``recent[place - 1]`` replaced it."""
    span = timing.get("blend") or 0.0
    if span <= 0.0:
        return 0.0 if place else 1.0
    floor = timing.get("blend_floor") or 0.0
    window, began, _local = recent[place]

    def risen(until):
        return min(1.0, floor + (1.0 - floor) * (until - began) / span)

    if place == 0:
        return risen(elapsed)
    replaced = recent[place - 1][1]
    gone = (elapsed - replaced) / span
    if gone >= 1.0 or _played_out(window, replaced - began):
        return 0.0
    had = risen(replaced)
    return had + (floor - had) * gone


def _played_out(window, seconds):
    """A sequence that does not loop and was replaced exactly at its end is
    cut, not faded (0x141dbc967)."""
    timing = window["timing"] or {}
    if timing.get("looped", True):
        return False
    length = float(timing.get("length") or 0.0) / (float(timing.get("speed") or 0.0) or 1.0)
    return abs(seconds - length) <= _SAME_MS


def _plays(timing, elapsed):
    """``(window, when it began, seconds it has played)`` backwards in
    playback time, across the repeats of the record."""
    windows, starts = timing["clips"], timing["starts"]
    length, lead = timing["length"], timing.get("lead", 0.0)
    at = loop_clock(elapsed, length, lead)
    period = length - lead
    passes = round((elapsed - at) / period) if period > 0.0 else 0
    index = max(bisect.bisect_right(starts, at) - 1, 0)
    while True:
        window = windows[index]
        offset = passes * period
        if passes and window["since"] < lead:
            # The record's repeated part opens in the middle of this one.
            last = windows[-1]
            if last["sequence"] == window["sequence"]:
                # Set again without a restart: it simply plays on.
                index = len(windows) - 1
                passes = passes - 1 if last["since"] >= lead else 0
                continue
            yield window, offset + lead, elapsed - offset - window["since"]
            index = len(windows) - 1
            passes -= 1
            continue
        yield window, offset + window["since"], elapsed - offset - window["since"]
        while index and windows[index - 1]["since"] == window["since"]:
            index -= 1                      # one play, cut where it was hidden
        index -= 1
        if passes and (index < 0 or window["since"] <= lead):
            index = len(windows) - 1
            passes -= 1
        elif index < 0:
            return
