"""The games' own debris, thrown off the seam when a floor lands in the exploded view.

Anno 117 keeps a folder of broken pieces: bits of ruins, roof beams and planks. For Anno 1800
they come out of its models of ruins and building material (rubble_1800). Which pieces fly,
where, how fast and how large they are drawn is the viewer's; all sizes here are shares of the
building's diagonal.
"""
from __future__ import annotations

import math
from array import array
from typing import NamedTuple

import figure_loading
import figures
import rubble_117
import rubble_1800
import way_home

FOLDERS = {"117": "data/base/graphics/engine/debris/"}

LOOKS = 3000            # triangles of a piece that are looked at
KEPT = 80               # of those at the seam
LOW = 0.25              # of a piece's height: what is that low is at its seam
FLOOR, PIECE = 22, 3    # how many a whole floor throws, and a large piece that flies in
MOST = 160              # at one time
SIZE = 0.012, 0.038     # from end to end
ASIDE = 0.10            # a second
RESTS = 0.35, 0.8       # seconds they lie there
GOES = 0.25             # of them they need to vanish
# What breaks off a building that is taken apart stays there as its rubble. Some of it comes loose
# only when all is quiet again. On the way home it flies back into the wall it came from.
LATER, LATE = 0.12, (0.5, 3.0)      # the share of the bits that does, and how many seconds later
TILES = 2               # times as often as all else a roof loses its tiles,
SLIDES = 0.9            # one by one, so many seconds long
COMES = 1.3             # seconds before a piece that is put in its place hits it: from then on
#                         the bits that belong to its joint tremble on the ground and fly there
TREMBLES = 0.12         # of its size: how far such a bit does
HOME = 0.85             # of its way back: from there on it goes into its wall


class Feel(NamedTuple):
    """How the bits of a game fly: how fast *out* and *up*, a second, how fast they fall, *pull*,
    a second and second, their *spin* in radians a second, and how much of its speed one has left
    after it has hit the ground, *bounce*."""
    out: tuple
    up: tuple
    pull: float
    spin: tuple
    bounce: float


# The viewer's, after what the games show. The stones of Anno 117's collapsing building are
# heavy: they turn slowly and none jumps again. The planks, girders and bricks that a house of
# Anno 1800 breaks into are light: they fly high, tumble and jump.
FEELS = {"117": Feel((0.10, 0.30), (0.03, 0.20), 2.0, (0.8, 2.5), 0.06),
         "1800": Feel((0.10, 0.38), (0.10, 0.38), 1.45, (4.0, 12.0), 0.32)}


class Kind(NamedTuple):
    figure: figures.Figure
    middle: tuple
    long: float
    pose: array
    stuff: str | None = None    # see rubble_117; None: it breaks off everything


class Chip(NamedTuple):
    kind: int
    place: tuple
    push: tuple
    axis: tuple
    spin: float
    size: float
    starts: float
    falls: float
    rests: float
    feel: Feel
    late: float = 0.0           # 0 to 1: how late it goes home
    stays: bool = False         # until then, not for its seconds of *rests*
    back: bool = False          # it comes from the ground and is in its wall at *starts*


def paths(entries, game):
    """The debris CFGs of *game* among its *entries*."""
    folder = FOLDERS.get(game, "")
    return sorted(path for path in entries if folder and path.startswith(folder + "debris")
                  and path.endswith(".cfg") and "/" not in path[len(folder):])


def kind(figure, stuff=None):
    """The Kind of a Figure of that *stuff*, None for one without a size."""
    if not figure.corners:
        return None
    low, high = ([pick(figure.corners[axis::figures.FLOATS]) for axis in range(3)]
                 for pick in (min, max))
    long = math.dist(low, high)
    still = figures.STILL.poses[0]
    return Kind(figure, tuple(0.5 * (a + b) for a, b in zip(low, high)), long,
                array("f", list(still) * figure.joints), stuff) if long else None


def load(browser, game, log):
    """The Kinds of the open *game*; the log says what is NOT FOUND."""
    found = []
    sources = rubble_1800.SOURCES if game == "1800" else tuple(
        (None, path) for path in paths(browser.entries, game))
    if game == "117":
        sources += rubble_117.SOURCES
    if not sources:
        return found
    for stuff, path in sources:
        try:
            model = figure_loading.model(browser, path)[1]
            singles = rubble_1800.pieces if game == "1800" else rubble_117.pieces
            models = rubble_117.beams(model) if stuff is None else singles(stuff, model)
            if not models:
                raise LookupError(f"no {stuff} in it")
            made = [kind(figures.figure(own), stuff if game == "117" else None)
                    for own in models]
        except Exception as exc:  # noqa: BLE001 - the others still fly
            log("debris", level="WARN", reason=f"not loaded: {exc}", path=path)
            continue
        found += [own for own in made if own is not None]
    log("debris", level="INFO" if found else "WARN", kinds=len(found),
        reason="loaded" if found else "NOT FOUND")
    return found


def fitting(kinds, names):
    """The numbers of those *kinds* that break off a piece with textures of these *names*, the
    tiles of a roof more often."""
    found = [number for number, own in enumerate(kinds) if rubble_117.breaks_off(own.stuff, names)]
    tiles = [number for number in found if kinds[number].stuff == rubble_117.TILE]
    return found + tiles * (TILES * len(found) // len(tiles)) if tiles else found


def one_by_one(chips, kinds, chance):
    """*chips*, whose tiles do not all come loose at once."""
    return [chip._replace(starts=chip.starts + chance.uniform(0.0, SLIDES))
            if kinds[chip.kind].stuff == rubble_117.TILE else chip for chip in chips]


def seam(triangles, box):
    """``[(corners, outward)]``: some walls of *triangles* low in *box*."""
    x, _y, z = box.middle
    line = box.low[1] + LOW * (box.high[1] - box.low[1])
    found = []
    for corners, _places, _material in triangles[::max(1, len(triangles) // LOOKS)]:
        if not corners or min(corner[1] for corner in corners) > line:
            continue
        a, b, c = corners
        across = (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1])
        up = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])
        deep = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        flat = math.hypot(across, deep)
        if flat < 1e-12 or abs(up) > 0.5 * flat:
            continue
        away = across * (a[0] + b[0] + c[0] - 3 * x) + deep * (a[2] + b[2] + c[2] - 3 * z)
        if away:
            side = math.copysign(1.0 / flat, away)
            found.append((corners, (across * side, deep * side)))
    return found[::max(1, len(found) // KEPT)]


def thrown(walls, kinds, count, height, under, diagonal, starts, chance, feel, stays=False):
    """*count* Chips of the *kinds* with these numbers off *walls* (see seam) that stand on the
    *height*, moved by *under*, in a building of this *diagonal* on the ground 0; *feel*: a Feel;
    *stays*: they are the rubble of a building that is taken apart."""
    found = []
    for _number in range(count if walls and kinds else 0):
        corners, (across, deep) = chance.choice(walls)
        one = sorted((chance.random(), chance.random()))
        shares = one[0], one[1] - one[0], 1.0 - one[1]
        x, z = (sum(share * corner[axis] for share, corner in zip(shares, corners))
                for axis in (0, 2))
        out, side, up = (diagonal * chance.uniform(*span)
                         for span in (feel.out, (-ASIDE, ASIDE), feel.up))
        axis = [chance.gauss(0.0, 1.0) + 1e-6 for _ in range(3)]
        long = math.hypot(*axis)
        place = x + under[0], height + under[1], z + under[2]
        size = diagonal * (SIZE[0] + (SIZE[1] - SIZE[0]) * chance.random() ** 2)
        way = max(place[1] - min(0.0, height) - 0.2 * size, 0.0)
        pull = feel.pull * diagonal
        falls = (up + math.sqrt(up * up + 2.0 * pull * way)) / pull
        found.append(Chip(chance.choice(kinds), place,
                          (out * across - side * deep, up, out * deep + side * across),
                          tuple(value / long for value in axis), chance.uniform(*feel.spin), size,
                          starts + (chance.uniform(*LATE) if stays and chance.random() < LATER
                                    else 0.0),
                          falls, chance.uniform(*RESTS), feel, chance.random(), stays))
    return found


def left(chips, clock):
    """Those of *chips* that still are there at *clock*: with too many no more come."""
    return [chip for chip in chips
            if chip.stays or clock < chip.starts + (0.0 if chip.back else chip.falls + chip.rests)
            ][:MOST]


def coming(chips):
    """*chips* that were thrown off a joint: now they come from there and go into it."""
    return [chip._replace(back=True) for chip in chips]


def released(chips, clock):
    """*chips* of which none stays any more: they vanish as others do."""
    return [chip._replace(stays=False, rests=max(0.0, clock - chip.starts - chip.falls) + RESTS[1])
            if chip.stays else chip for chip in chips]


def stands(chip, own, clock, diagonal, gone=0.0):
    """The matrix of *chip*, of the Kind *own*, at *clock*, after the share *gone* of the way home
    (way_home) of what it broke off."""
    feel = chip.feel
    since = max(0.0, chip.starts - clock if chip.back else clock - chip.starts)
    pull = feel.pull * diagonal
    air, rest = min(since, chip.falls), max(0.0, since - chip.falls)
    back = feel.bounce * max(0.0, pull * chip.falls - chip.push[1])     # one small jump
    hop = max(0.0, back * rest - 0.5 * pull * rest * rest)
    jumps = min(rest, 2.0 * back / pull)
    along = air + feel.bounce * jumps
    place = (chip.place[0] + chip.push[0] * along,
             chip.place[1] + chip.push[1] * air - 0.5 * pull * air * air + hop,
             chip.place[2] + chip.push[2] * along)
    there = min(1.0, max(0.0, (chip.rests - rest) / (GOES * chip.rests)))
    turn = chip.spin * along
    if chip.stays:
        home = way_home.soft((gone - (1.0 - way_home.LASTS) * chip.late) / way_home.LASTS)
        way = way_home.way_of([a - b for a, b in zip(place, chip.place)], home)
        place = tuple(a + b for a, b in zip(chip.place, way))
        turn = way_home.angle_of(turn, home)
        there = 1.0 - way_home.soft((home - HOME) / (1.0 - HOME))
    if chip.back:
        there *= min(1.0, since / (GOES * chip.falls))      # it is swallowed by its joint
        shakes = TREMBLES * chip.size * rest / chip.rests
        place = tuple(at + shakes * math.sin(clock * (47.0 + 9.0 * axis) + chip.spin * 31.0)
                      for axis, at in enumerate(place))
    elif clock < chip.starts:
        there = 0.0
    scale = there * chip.size / own.long
    cos, sin, (x, y, z) = math.cos(turn), math.sin(turn), chip.axis
    turned = ((cos + x * x * (1 - cos), x * y * (1 - cos) + z * sin, x * z * (1 - cos) - y * sin),
              (x * y * (1 - cos) - z * sin, cos + y * y * (1 - cos), y * z * (1 - cos) + x * sin),
              (x * z * (1 - cos) + y * sin, y * z * (1 - cos) - x * sin, cos + z * z * (1 - cos)))
    columns = [[scale * value for value in column] for column in turned]
    shift = [place[axis] - sum(column[axis] * middle for column, middle in
                               zip(columns, own.middle)) for axis in range(3)]
    return (*columns[0], 0.0, *columns[1], 0.0, *columns[2], 0.0, *shift, 1.0)


def drawn(chips, kinds, clock, diagonal, gone=0.0, bits=None):
    """*chips*, see stands, as gl_figures.FiguresPass draws them; every kind is in it, so that
    all are on the card before the first one flies. *bits*: the rust_debris.Bits of them."""
    chips = [chip for chip in chips if chip.kind < len(kinds)]
    places = bits and bits.stands(chips, kinds, clock, diagonal, gone)
    if places:
        return [(own.figure, there, 1.0) for own, there in zip(kinds, places)]
    found = [(own.figure, [], 1.0) for own in kinds]
    for chip in chips:
        own = kinds[chip.kind]
        found[chip.kind][1].append((stands(chip, own, clock, diagonal, gone), own.pose))
    return found
