"""Where the walls of a building can be cut between two stories.

Many buildings of the games are one mesh from the ground to the roof. For the
exploded view they are cut where architects cut them (Niederauer et al. 2003,
"Non-Invasive Interactive Visualization of Dynamic Architectural Environments"):
under a ceiling or a ledge that goes all round, over a floor, and where the roof
starts; two cuts never lie closer than a story is high. What has no upright
walls, like a tree, a rock or a statue, is not cut. A building with few such places is
cut along the longest level edges of its walls and its roof too, like sills, belts and
beams, and a high plain story in its middle, so that there is something to take apart.
The files mark no stories, so the sizes below are the viewer's choice, not game rules.
"""
from __future__ import annotations

import math

from triangle_faces import Listed

STEPS = 200             # heights that are told apart in a part
LEVEL = 0.95            # upward share of the normal of a flat face
UPRIGHT = 0.1           # and at most this of an upright one
ROUND = 0.6             # of the part's width and depth: a ledge that goes all round
LEAST_FLAT = 0.03       # of the part's ground area: what a ledge or floor has at least
LEAST_WALLS = 0.35      # of the sides of the part's box: what a building has at least
LEAST_FRAME = 0.2       # and an open frame, like a winding tower: cut at level edges only
LEAST_ROOF = 0.4        # of the part's ground area: the slopes of a roof
EAVES = 0.1             # of the roof's area lies below the height where it starts
STORY = 0.15            # of the part's height: no story is lower
MOST_CUTS = 4
WANTED = 3              # cuts: with fewer, level edges are looked for
SEAM_STORY = 0.1        # of the height above the ground: no story between those is lower,
SEAM_FLAT = 0.05        # nor lower than this share of the part's diagonal
SEAM_BAND = 10          # steps: what goes through so many has one size, since a tower may
#                         stand on a wide base
SEAM = 0.12             # of the way round that: how long level edges are at least
SEAM_ROUND = 0.35       # of its width and depth: how far they reach
SEAM_LOOKS = 40000      # triangles that are looked at for them
HIGH_STORY = 0.3        # of the height above the ground: a higher story without such edges
#                         is cut in its middle,
PLAIN = 100             # when the part has as many triangles as this
TALL = 0.5              # of the part's height: so much above its cuts may hide a roof


def heights(triangles, box, lines=(), ground=-math.inf):
    """The heights, lowest first, at which the part made of *triangles* (triangle_faces.of, or
    a list of three corners each) inside *box* can be cut; *lines*: where it comes apart anyway;
    *ground*: how high the ground is, a foundation below it is no story."""
    low, high = box.low[1], box.high[1]
    height = high - low
    wide, deep = box.high[0] - box.low[0], box.high[2] - box.low[2]
    ground = max(low, ground)
    plan = wide * deep
    if height <= 0.0 or plan <= 0.0:
        return []
    if isinstance(triangles, list):
        triangles = Listed(triangles)
    walls, flats, slopes = triangles.shapes(low, height, STEPS, LEVEL, UPRIGHT)
    least = max(SEAM_STORY * (high - ground), SEAM_FLAT * box.diagonal)
    around = 2.0 * (wide + deep)
    if walls < LEAST_WALLS * around * height:
        return ([] if walls < LEAST_FRAME * around * height else
                sorted(_seams(triangles, (ground, high), lines, least, False)))
    wanted = _ledges(flats, plan, wide, deep, low, height)
    roof = _eaves(slopes, plan)
    if roof is not None:
        wanted.append((math.inf, roof))
    cuts = []
    for _area, cut in sorted(wanted, reverse=True):
        room = min(abs(cut - other) for other in (low, high, *lines, *cuts))
        if (room >= STORY * height and cut > ground + STORY * (high - ground)
                and len(cuts) < MOST_CUTS):
            cuts.append(cut)
    if roof is not None and roof not in cuts and len(cuts) < MOST_CUTS:
        cuts += _roof_above(triangles, slopes, (ground, high), [*lines, *cuts])
    return sorted(cuts + _seams(triangles, (ground, high), [*lines, *cuts], least))


def _seams(triangles, ends, cuts, least, plain=True):
    """More cuts where fewer than WANTED of *cuts* are between the *ends*, one after the
    other in the highest story: where the level edges are long and go round, and rather in
    its middle than near its ends; without such edges in the middle of a high one, when
    *plain* walls may be cut. No story gets lower than *least*."""
    ground, high = ends
    levels = [ground, *sorted(cut for cut in cuts if ground + least <= cut <= high - least), high]
    if len(levels) - 2 >= WANTED or high - ground < 2.0 * least:
        return []
    step = (high - ground) / STEPS
    every = max(1, len(triangles) // SEAM_LOOKS)
    sizes = triangles.sizes(every, ground, step * SEAM_BAND)
    share = len(range(0, len(triangles), every)) / len(triangles)
    lengths = {}
    for number, (length, *reach) in triangles.level_edges(every, ground, step).items():
        size = sizes.get(number // SEAM_BAND)
        if (size and length >= SEAM * 2.0 * sum(size) * share
                and all(most - low >= SEAM_ROUND * full for low, most, full
                        in zip(reach[::2], reach[1::2], size))):
            lengths[number] = length
    found, whole = [], set()        # whole: the feet of the stories with nothing to cut
    while len(levels) - 2 < WANTED:
        room, low = max(((top - foot, foot) for foot, top in zip(levels, levels[1:])
                         if foot not in whole), default=(0.0, ground))
        if room < 2.0 * least:
            break
        best = (0.0, None)
        for number, length in lengths.items():
            cut = ground + number * step
            near = min(cut - low, low + room - cut)
            if near >= least:
                best = max(best, (length * near, cut))
        if best[1] is None:
            if (not plain or room <= HIGH_STORY * (high - ground)
                    or len(triangles) < PLAIN):
                whole.add(low)
                continue
            best = (0.0, low + 0.5 * room)
        found.append(best[1])
        levels = sorted([*levels, best[1]])
    return found


def _roof_above(triangles, slopes, ends, cuts):
    """The cut under a roof that slopes near the ground hid, like the seats of a
    theatre or the sheds before a hall: looked for only where most of the part is
    still whole above *cuts*. It has much roof above it and much wall below."""
    ground, high = ends
    story = STORY * (high - ground)
    under = max((cut for cut in cuts if ground < cut <= high - story), default=ground)
    if high - under <= TALL * (high - ground):
        return []
    # The hall alone, without what lies before it.
    above = triangles.above(under)
    if above is None:
        return []
    wide, _high, deep = (most - least for least, most in zip(*above))
    roof = sorted(slope for slope in slopes if slope[0] >= under + story)
    left = sum(area for _low, _top, area in roof)
    if left < LEAST_ROOF * wide * deep:
        return []
    steps, step = {}, (high - ground) / STEPS
    for low, top, area in roof:
        steps.setdefault(int((low - ground) / step), []).append((low, top, area))
    found, crossed = [], []         # crossed: (top, area) of what starts further down
    for number in sorted(steps):
        cut = min(low for low, _top, _area in steps[number])
        crossed = [(top, area) for top, area in crossed if top > cut + step]
        if high - cut >= story:
            found.append(((left - sum(area for _top, area in crossed)) * (cut - under), cut))
        left -= sum(area for _low, _top, area in steps[number])
        crossed += [(top, area) for _low, top, area in steps[number]]
    return [max(found)[1]] if found and max(found)[0] > 0.0 else []


def _ledges(flats, ground, wide, deep, low, height):
    """``(flat area, cut)`` of the heights where flat faces go all round."""
    found = []
    for step in flats:
        near = [flats[other] for other in range(step, step + 3) if other in flats]
        down, up = (sum(entry[side] for entry in near) for side in (0, 1))
        reach = [max(entry[3][axis] for entry in near) - min(entry[2][axis] for entry in near)
                 for axis in (0, 1)]
        if (down + up >= LEAST_FLAT * ground
                and reach[0] >= ROUND * wide and reach[1] >= ROUND * deep):
            # Under what looks down, over what is stood on.
            edge = step if down >= 0.5 * up else step + 3
            found.append((down + up, low + edge / STEPS * height))
    return found


def _eaves(slopes, ground):
    """The height at which the roof starts, None without a roof."""
    total = sum(area for _low, _top, area in slopes)
    if total < LEAST_ROOF * ground:
        return None
    left = EAVES * total
    for low, _top, area in sorted(slopes):
        left -= area
        if left <= 0.0:
            return low
    return None
