"""Where somebody who walks about by a timetable will stand, who is not there just now.

The game's people come and go: a building's parade is not seen for minutes, and until then
its joints are all in the middle of the model. Their own timetable has the places.
"""
from __future__ import annotations

from feedback_timeline import read_timeline

LOOKS = 16      # at the whole timetable, evenly spread


def stands_at(way):
    """The place on the model of who has this *way* (GlbModel.part_ways), in the middle of
    the time that they are seen; None if they never are."""
    timeline, owner = read_timeline(way[0]), way[1]
    if timeline is None:
        return None
    seen = [delta for opacity, delta in (
        timeline.moment(timeline.total_length * look / LOOKS) for look in range(LOOKS))
        if opacity > 0.0 and (delta is None or any(delta))]
    if not seen:
        return None
    place = tuple(timeline.origin)
    for matrix in filter(None, (seen[len(seen) // 2], owner)):
        place = tuple(sum(matrix[4 * column + row] * value
                          for column, value in enumerate((*place, 1.0))) for row in range(3))
    return place
