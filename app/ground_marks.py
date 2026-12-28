"""What a building that comes down leaves on the ground: cracks where the hardest pieces hit, in
Anno 1800 a dent under the hardest, and the pale dust that comes to rest on all that lies there.

The pictures of the cracks and of the dent are the open game's own decals. Anno 117 has no crater,
only burnt ones of its volcano, so there the earth only cracks. When a mark comes, where and how
large is the viewer's choice, and so is the dust that lies: the games have none.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import figure_loading
import way_home

CRACK, DENT = "crack", "dent"
SOURCES = {
    "1800": {CRACK: "data/graphics/landscape/terrain/decals/cracks/crack_decal_01.cfg",
             DENT: "data/graphics/effects/decals/damage_decals/crater_01_terrain.cfg"},
    "117": {CRACK: "data/base/graphics/library/environment/props/decals/cracks/crack_decal_01.cfg"},
}


class Rule(NamedTuple):
    """A hit from so *hard* on, as a share of the show's hardest, leaves at most so *many* of
    these, none within *near* of another. Each *reaches* so many times as wide as what hit, at
    most *large*; both of the model's diagonal."""
    kind: str
    hard: float
    many: int
    near: float
    reaches: float
    large: float


RULES = (Rule(DENT, 0.9, 1, 1.0, 0.7, 0.16), Rule(CRACK, 0.45, 5, 0.2, 1.5, 0.24))
MOST = sum(rule.many for rule in RULES)
OPENS, FROM = 0.3, 0.55         # seconds in which a mark opens, from this share of its width on
GOES = 0.6                      # of the way home, or seconds when something else begins
# The dust that lies: so many seconds after the first push it begins to settle, so long it takes,
# this much of it covers what looks up, and it reaches so many times as far as the building.
SETTLES, TAKES, COVERS, WIDE = 1.2, 5.0, 0.5, 1.45
BRIGHT = 0.42                   # how much light it gives back


class Mark(NamedTuple):
    kind: str
    place: tuple                # x and z
    room: float                 # to each side
    turn: float
    starts: float


class Lies(NamedTuple):
    """What gl_ground_marks draws in one frame: *marks* ``(kind, x, z, room, turn, shown)`` on
    the height *ground*; *dust* ``(x, z, half its width, half its depth, height, shown)`` of the
    colour *rgb*."""
    marks: list
    ground: float
    dust: tuple
    rgb: tuple


def load(browser, game, log):
    """Kind of mark -> its picture in the open *game*; the log says what is NOT FOUND."""
    found = {}
    for kind, path in SOURCES.get(game, {}).items():
        try:
            images = figure_loading.model(browser, path)[1].embedded_textures
            found[kind] = next(image for image in images.values() if image is not None)
        except Exception as exc:  # noqa: BLE001 - the building comes down without it
            log("ground marks", level="WARN", reason=f"NOT FOUND: {exc!r}", path=path)
    return found


class Marks:
    """The marks of one show, and the dust that lies there after it."""

    def __init__(self):
        self.marks = []
        self._settles = math.inf        # the clock when dust begins to come to rest
        self._ends = math.inf           # and when something else began
        self._gone = 0.0                # the most of the way home that was over

    def hit(self, hit, strongest, diagonal, clock, chance, kinds):
        """*hit* (falling.Landing) reached the ground; *kinds*: those with a picture."""
        self._settles = min(self._settles, clock + SETTLES)
        hard = hit.hard / strongest if strongest else 0.0
        for rule in RULES:
            before = [mark for mark in self.marks if mark.kind == rule.kind]
            place = hit.place[0], hit.place[2]
            if (rule.kind in kinds and hard >= rule.hard and len(before) < rule.many
                    and all(math.dist(mark.place, place) >= rule.near * diagonal
                            for mark in before)):
                self.marks.append(Mark(
                    rule.kind, place, min(rule.large * diagonal, rule.reaches * max(hit.half)),
                    chance.uniform(0.0, 2.0 * math.pi), clock))

    def end(self, clock):
        """Something else begins: all this fades."""
        self._ends = min(self._ends, clock)

    def now(self, clock, gone, box, rgb):
        """The Lies at *clock*, after the share *gone* of the way home, of a building in the
        exploded_layout.Box *box* whose dust has the colour *rgb*; None for nothing. What went
        away stays away: once the building is home nothing tells any more how far it is."""
        self._gone = max(self._gone, gone)
        left = 1.0 - way_home.soft(max(self._gone, clock - self._ends) / GOES)
        if left <= 0.0:
            return None
        marks = [(mark.kind, *mark.place, mark.room * (FROM + (1.0 - FROM) * opens), mark.turn,
                  opens * left)
                 for mark in self.marks
                 if (opens := way_home.soft((clock - mark.starts) / OPENS)) > 0.0]
        lies = COVERS * left * way_home.soft((clock - self._settles) / TAKES)
        if not (marks or lies > 0.0):
            return None
        x, _y, z = box.middle
        most = max(rgb) or 1.0
        return Lies(marks, box.low[1],
                    (x, z, *(0.5 * WIDE * (box.high[axis] - box.low[axis]) for axis in (0, 2)),
                     box.high[1] - box.low[1], lies),
                    tuple(BRIGHT * part / most for part in rgb))
