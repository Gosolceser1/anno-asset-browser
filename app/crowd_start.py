"""From which second of its loop a building with people is shown.

The games let every person fade in at a moment of its own after the building was
placed, and most are there about ten seconds later. A new person is visible at first
(1800 0x140ed45f0, 117 0x143c299d0) and fades out when its loop says so: in the first
second the people of the 1800 carousel stand there twice as large. In a game that is
long over by the time somebody looks. Opening after it is the viewer's choice, not a
game rule; the people and their times are the game's.
"""
from __future__ import annotations

LOOKED_AT = 60      # seconds of the loop
MOST = 0.95         # of the largest number of people seen at once in that time


def seconds(timelines):
    """The first whole second at which most of *timelines* show their person, and
    still do a second later."""
    timelines = [timeline for timeline in timelines if timeline is not None]
    seen = [sum(timeline.moment(at)[0] >= 1.0 for timeline in timelines)
            for at in range(LOOKED_AT + 1)]
    stay = list(map(min, seen, seen[1:]))
    enough = max(stay) * MOST
    return float(next(at for at, count in enumerate(stay) if count >= enough))


def of(model):
    """The second *model* (a GlbModel) opens at; found once."""
    if getattr(model, "opens_at", None) is None:
        actors = (*(getattr(model, "_feedback_parts", None) or ()),
                  *(getattr(model, "_feedback_walkers", None) or ()))
        model.opens_at = seconds([timeline for _number, timeline, *_rest in actors])
    return model.opens_at
