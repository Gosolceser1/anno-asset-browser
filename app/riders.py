"""Who goes with which piece while an effect of the Show menu plays.

People stay on what they stand on: on the ground they stay where they are, on a floor that
flies they fly with it. The crowd of a large building is told that by standing_on; here it
is for the few people of a small one, who are pieces of their own (model_parts.Split).
"""
from __future__ import annotations

NEAR = 0.02             # of the model's size: so far may the floor be from somebody's feet


def carriers(boxes, people, size):
    """{the number of each of *people*: that of the piece it goes with}, of the *boxes* of all
    pieces; without those that stand on nothing. *size*: of the whole model."""
    others = [number for number in range(len(boxes)) if number not in people]
    found = {}
    for person in people:
        if person >= len(boxes):
            continue                    # one of a crowd: goes with its host as it is
        x, _middle, z = boxes[person].middle
        feet, near = boxes[person].low[1], NEAR * size
        around = [number for number in others
                  if boxes[number].low[0] <= x <= boxes[number].high[0]
                  and boxes[number].low[2] <= z <= boxes[number].high[2]
                  and boxes[number].low[1] <= feet + near]
        floors = [number for number in around if abs(boxes[number].high[1] - feet) <= near]
        inside = [number for number in around if boxes[number].high[1] > feet + near]
        if floors:
            found[person] = max(floors, key=lambda number: boxes[number].high[1])
        elif inside:                    # on a floor within a piece: the smallest around it
            found[person] = min(inside, key=lambda number: boxes[number].diagonal)
    return found


def take_along(found, offsets, faded, turns):
    """Put the people of *found* (``carriers``) where their pieces have gone."""
    for person, piece in found.items():
        offsets[person], faded[person] = offsets[piece], faded[piece]
        if piece in turns:
            turns[person] = turns[piece]
