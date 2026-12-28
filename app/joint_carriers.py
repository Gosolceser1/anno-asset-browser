"""What hangs on a joint - a flame, a lamp - goes with the part that this joint moves.

Beside it another part may be nearer: the flames of the fire pots of heavy_06 stand over the
pots, and next to them lies the floor. The package says which joint a flame hangs on
(rdm_skin.JointSeat), and its corners say which part that joint moves.
"""
from __future__ import annotations

from collections import Counter

import shared_geometry

MOST = 0.5      # a joint moves a corner that follows it by more than this


def of(model, split, records):
    """key -> (the piece, the small thing on it or None) of each of *records*, ``(key, the
    record, its JointSeat)``, whose joint moves a part of *split*."""
    seats = {}
    for key, record, seat in records:
        joint = record.get("joint")
        if seat is not None and isinstance(joint, dict):
            seats.setdefault(joint.get("placement"), []).append((key, seat.slot))
    skins = getattr(model, "vertex_skin", None)
    if not seats or not skins:
        return {}
    wanted = {slot for hung in seats.values() for _key, slot in hung}
    moved = {}
    for start, count, placement in getattr(model, "part_runs", None) or ():
        if placement in seats:
            _count(skins, start, count, _numbers(split), wanted, moved)
    found = {}
    for hung in seats.values():
        for key, slot in hung:
            if slot in moved:
                number = moved[slot].most_common(1)[0][0]
                piece = split.piece_with(number)
                found[key] = piece, None if number == piece else number
    return found


def _numbers(split):
    return split.piece_of if split.things is None else split.things.numbers


def _count(skins, start, count, numbers, wanted, moved):
    """Add to *moved*, slot -> Counter of parts, the triangles that each of *wanted* moves."""
    corners = shared_geometry.corner_skins(skins, start * 3, (start + count) * 3)
    for triangle, (joints, weights) in enumerate(list(corners)[::3], start):
        for slot, weight in zip(joints, weights):
            if weight > MOST and slot in wanted:
                moved.setdefault(slot, Counter())[numbers[triangle]] += 1
