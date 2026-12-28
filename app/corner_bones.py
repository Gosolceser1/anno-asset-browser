"""Which joints move the vertices of a mesh, and how much each.

1800's portraits and kraken have more than four influences, in further JOINTS and
WEIGHTS sets. The game skins with all of them, so a vertex's record holds four or
more, the heaviest first.
"""
from __future__ import annotations

MOST_SETS = 4       # of four joints each: the games skin with up to 16


def of_vertices(attributes, accessor, vertices, offset):
    """vertex -> ``(joints, weights)`` for each of *vertices* of a primitive with
    *attributes*, its joints' numbers *offset* higher. Equal ones are one record."""
    sets = [(accessor(attributes[f"JOINTS_{number}"]), accessor(attributes[f"WEIGHTS_{number}"]))
            for number in range(MOST_SETS)
            if f"JOINTS_{number}" in attributes and f"WEIGHTS_{number}" in attributes]
    made, found = {}, {}
    for vertex in vertices:
        stored = tuple([(joints[vertex], weights[vertex]) for joints, weights in sets
                        if vertex < len(joints) and vertex < len(weights)])
        record = made.get(stored)
        if record is None:
            record = made[stored] = _record(stored, offset)
        found[vertex] = record
    return found


def _record(stored, offset):
    """``(joints, weights)`` of the (joints, weights) sets a vertex has in its file."""
    shares = {}
    for joints, weights in stored:
        for joint, weight in zip(joints, weights):
            if weight > 0.0:
                shares[int(joint)] = shares.get(int(joint), 0.0) + float(weight)
    if not shares:
        return (offset,) * 4, (1.0, 0.0, 0.0, 0.0)
    top = sorted(shares.items(), key=lambda share: -share[1])
    total = sum(weight for _joint, weight in top)
    empty = 4 - len(top)
    return (tuple([joint + offset for joint, _weight in top] + [offset] * empty),
            tuple([weight / total for _joint, weight in top] + [0.0] * empty))
