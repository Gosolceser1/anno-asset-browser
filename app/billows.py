"""How the dust of something heavy moves, in stages as films build it: wisps at the seams where it
breaks, a burst from under it where it hits, puffs out of every opening of the
walls, a wave that rolls out over the ground, and a haze that hangs over the ruin.

Each game has its own: how dust shoots out, is braked, rises, grows and thins out, and in what
time, is measured in that game's own effects (``course``): the dust of an impact for the first
three, that of its collapsing building for the haze. How many clouds, how large for the building,
how dense, and that no two are alike, or one sees the pattern, are the viewer's.
"""
from __future__ import annotations

import math
from typing import NamedTuple

IMPACT, COLLAPSE = "impact", "collapse"
MOMENTS = 32            # of an effect that are looked at
EVENED = 4              # times each moment is evened out with the ones beside it
SEEN = 0.03             # of its thickest: with less of it, what is left is no measure
LEAST = 0.6             # of its size: no cloud begins smaller, many small ones are a row of dots
COMES = 0.3             # seconds in which a cloud comes at least: none is there in one picture
GOES = 0.35             # share of its time in which it goes
# What real clouds of falling buildings do besides (photographs, gravity currents): they mix with
# the air until they take about five times the room, sink from a high head to a low bank, go
# with the wind the more the slower they are, and settle at last.
# The dust of a collapse is one closed mound (two moments of one demolition, four seconds apart,
# measured on the film): first a bank along the foot, half as wide again as the building, then
# twice as wide, and over the middle a hump almost as high as the building was.
FOLLOWS = 0.7           # seconds that the middle comes later than the bank at the foot
LONGER = 0.9, 1.2       # times as long as others lasts what is in the middle, and at the edge:
#                         going first at the outside, the dust would look sucked back
PEAK, BANK = 0.5, 0.3     # of the building's height: so high the mound is there, and at its edge
# It stands on the ground until the last of it: most clouds stay low, those last longest, and what
# has gone up comes down again so far. When all went up, a cloud hung in the air over the ruin.
LOWER, HIGHER = 1.2, 0.75   # times as long lasts what stays on the ground, and what is on top
HUGS = 0.2              # of the way that the game's small puff climbs, times the size of a cloud: a
#                         bank that rolls over the ground stays there, or it is a lid in the air
FLAT = 0.42             # of the building's height: no cloud of its wave is larger when it begins
COMES_DOWN = 0.45       # of the height that it has climbed to
CLIMBS = 0.4            # of its time a cloud needs to get up there
SPREADS = 0.7           # so much wider a cloud is at its end
HIGH, LOW = 0.85, 0.5   # as high as it is wide, when it begins and at its end
SETTLES = 0.4           # of its size it comes down again in the second half of its time
DRIFTS = 1.6            # of its size the wind has taken it by its end
SPINS = 0.5             # radians that a cloud turns in its time, at most, slower and slower
ASKEW = 0.6             # radians that its way differs from straight out of the wall, at most
UNEVEN = 0.65, 1.35     # times as large, far and long as the others
ROUND = 0.9             # of half its width: there dust comes out of a joint
ALL_OVER = 0.05, 1.3    # times as far as others go those in the middle, and those at the edge
GOLDEN = 0.618034       # of the way from one to the next: neighbours never stand equally far out
APART = 1.7             # of their size: so far apart along the edge stand the clouds of a kind


class Course(NamedTuple):
    """How the dust of an effect goes, at MOMENTS evenly spread over the seconds that it *lasts*:
    how far *out* from where it began and how far *up*, both in widths of its particles at the
    end, how large those are, *size*, and how *thick* it all is, both 1 at the most."""
    lasts: float
    out: tuple
    up: tuple
    size: tuple
    thick: tuple

    def at(self, share):
        """``(out, up, size, thick)`` after that *share* of its time."""
        last = len(self.out) - 1
        place = min(1.0, max(0.0, share)) * last
        one = min(int(place), last - 1)
        # A cubic B-spline: neither the speed nor the pull on it changes from one picture to
        # the next. With straight lines from moment to moment the dust went in jerks.
        rest = place - one
        left = 1.0 - rest
        shares = (left * left * left, 4.0 - 6.0 * rest * rest + 3.0 * rest ** 3,
                  4.0 - 6.0 * left * left + 3.0 * left ** 3, rest * rest * rest)
        near = range(one - 1, one + 3)
        return tuple(sum(part * _beyond(own, at) for part, at in zip(shares, near)) / 6.0
                     for own in (self.out, self.up, self.size, self.thick))


def _beyond(values, at):
    """The one with the number *at* of *values*, which go straight on before the first and
    after the last: so these two stay what they are."""
    if at < 0:
        return 2.0 * values[0] - values[-at]
    last = len(values) - 1
    return 2.0 * values[last] - values[2 * last - at] if at > last else values[at]


def _even(values):
    """*values* without the steps that come from particles which are born and die."""
    for _ in range(EVENED):
        values = [0.25 * _beyond(values, at - 1) + 0.5 * value + 0.25 * _beyond(values, at + 1)
                  for at, value in enumerate(values)]
    return tuple(values)


def _braked(values):
    """*values*, which never fall, as those of something that is only braked, never pushed
    again: the line drawn tight over them. So goes the front of a cloud."""
    kept = []
    for at, value in enumerate(values):
        while len(kept) > 1 and ((kept[-1][1] - kept[-2][1]) * (at - kept[-2][0])
                                 <= (value - kept[-2][1]) * (kept[-1][0] - kept[-2][0])):
            kept.pop()
        kept.append((at, value))
    found = []
    for (a, low), (b, high) in zip(kept, kept[1:]):
        found += [low + (high - low) * (at - a) / (b - a) for at in range(a, b)]
    return [*found, kept[-1][1]]


def course(effect, slower=1.0):
    """The Course of the particle_rdp.Rdp *effect*, which plays so many times *slower* than its
    file says; None without particles."""
    rows, (mid_x, _y, mid_z) = [], effect.center
    for moment in range(MOMENTS):
        there = effect.frame(effect.duration * moment / MOMENTS)
        weights = [own.color[3] * own.scale[0] * own.scale[1] for own in there]
        whole = sum(weights)
        if whole <= 0.0:
            rows.append((0.0, 0.0, 0.0, 0.0))
            continue
        rows.append(tuple(sum(weight * value(own) for own, weight in zip(there, weights)) / whole
                          for value in (
            lambda own: math.hypot(own.position[0] - mid_x, own.position[2] - mid_z),
            lambda own: own.position[1], lambda own: own.scale[0])) + (
                sum(own.color[3] for own in there),))
    most = max(row[3] for row in rows)
    if most <= 0.0:
        return None
    seen = [number for number, row in enumerate(rows) if row[3] > SEEN * most]
    first = rows[seen[0]]
    width = max(row[2] for row in rows)
    kept, out, up, size = first, [], [], []
    for number, row in enumerate(rows):
        kept = row if number in seen else kept if number > seen[0] else first
        out.append(max(out[-1] if out else 0.0, (kept[0] - first[0]) / width))
        up.append((kept[1] - first[1]) / width)
        size.append(kept[2] / width)
    return Course(effect.duration * slower, _even(_braked([*out, out[-1]])),
                  *(_even([*own, last]) for own, last in (
                      (up, up[-1]), (size, size[-1]), ([row[3] / most for row in rows], 0.0))))


class Kind(NamedTuple):
    """Clouds of a kind, *few* to *most* at once, all for the hardest hit; *size*: half the width of
    one, of the model's diagonal; how *far* it goes at the most, in its own widths, how many times
    as *long* as in the game's effect *like*, how *thick*, and within how many seconds they all
    begin."""
    like: str
    few: int
    most: int
    size: float
    far: float
    lasts: float
    thick: float
    late: float


BREAKS = Kind(IMPACT, 4, 12, 0.055, 0.6, 0.8, 0.6, 0.45)    # out of the floor that gives way
LANDS = Kind(IMPACT, 5, 12, 0.085, 0.6, 0.9, 0.9, 0.2)
FEEDS = Kind(COLLAPSE, 2, 6, 0.09, 0.35, 0.8, 0.5, 0.9)  # what falls into dust that is there
JOINTS = Kind(COLLAPSE, 2, 6, 0.05, 0.4, 0.3, 0.42, 0.1)   # what is put in its place
ROLLS = Kind(IMPACT, 16, 40, 0.115, 1.1, 1.1, 1.0, 0.3)
BURSTS = Kind(IMPACT, 4, 12, 0.07, 1.0, 0.8, 0.8, 0.3)     # out of doors, windows and cracks
HANGS = Kind(COLLAPSE, 2, 6, 0.18, 0.6, 1.2, 0.2, 0.4)


CLEARS = 0.5            # seconds until it is gone when something else begins


class Billow(NamedTuple):
    """One cloud: it begins at *place* and goes *out* so far, x and z, and *up* as its *course*
    says; *size*: half of its width; *pieces*: what raised it, *carried*: how high that was then,
    None: it stays there."""
    place: tuple
    out: tuple
    size: float
    course: Course
    starts: float
    lasts: float
    thick: float
    turn: float
    number: int         # always the same for the same one
    pieces: tuple
    carried: float | None = None
    wave: bool = False      # it rolls out along the foot of the whole building
    sinks: float = 0.0      # so far towards the ground until its end
    mounts: float = 0.0     # so far it climbs
    climbs: float = 1.0     # times as far as in the game's effect it goes up besides
    goes: float = math.inf  # from then on it is blown away, whatever its course says

    def over(self, clock):
        """Whether nothing of it is seen any more."""
        return clock - self.starts >= self.lasts or clock - self.goes >= CLEARS


def _smooth(share):
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


def now(billow, clock, wind=(0.0, 0.0)):
    """``(where it is, half of its width, how thick it is, its turn, how high as a share of its
    width)``, None before it begins and after it is over; *wind*: the way it blows, x and z."""
    since = clock - billow.starts
    share = since / billow.lasts
    if not 0.0 <= share < 1.0:
        return None
    out, up, size, thick = billow.course.at(share)
    thick *= 1.0 - _smooth((clock - billow.goes) / CLEARS)
    x, y, z = billow.place
    # It goes round the building with the wind, never back to it.
    way = math.hypot(*billow.out)
    if way > 0.0:
        against = min(0.0, (wind[0] * billow.out[0] + wind[1] * billow.out[1]) / (way * way))
        wind = wind[0] - against * billow.out[0], wind[1] - against * billow.out[1]
    drifts = DRIFTS * billow.size * share * share
    rises = 2.0 * up * billow.climbs - SETTLES * _smooth(2.0 * share - 1.0)
    return ((x + out * billow.out[0] + drifts * wind[0],
             y + rises * billow.size - billow.sinks * _smooth(share)
             + billow.mounts * _smooth(share / CLIMBS)
             * (1.0 - COMES_DOWN * _smooth((share - CLIMBS) / (1.0 - CLIMBS))),
             z + out * billow.out[1] + drifts * wind[1]),
            billow.size * (LEAST + (1.0 - LEAST) * size) * (1.0 + SPREADS * share),
            billow.thick * thick * _smooth(since / COMES) * _smooth((1.0 - share) / GOES),
            billow.turn + SPINS * share * (2.0 - share) * math.sin(billow.turn),
            HIGH + (LOW - HIGH) * _smooth(share))


def _on_edge(half, share):
    """``(a place on the edge of what has that *half*, which way is out there)``, both x and z,
    after that *share* of the way once round it."""
    wide, deep = half
    way = share * 4.0 * (wide + deep)
    for long, place, out in ((2.0 * wide, lambda at: (at - wide, -deep), -0.5 * math.pi),
                             (2.0 * deep, lambda at: (wide, at - deep), 0.0),
                             (2.0 * wide, lambda at: (wide - at, deep), 0.5 * math.pi)):
        if way < long:
            return place(way), out
        way -= long
    return (-wide, deep - min(way, 2.0 * deep)), math.pi


def raised(kind, like, place, half, hard, diagonal, clock, chance, tall=0.0, mound=0.0):
    """The Billows of the *kind*, which go *like* that Course, from under something in the middle
    *place* with that *half* of its width and depth, *hard*: 0 to 1; without what raised them.
    *tall*: so high above that at most they come out of it; *mound*: how high the building is
    whose fall raises them."""
    size = kind.size * diagonal * (0.6 + 0.4 * hard)
    if mound > 0.0:             # of a long low house they were higher than the house
        size = min(size, FLAT * mound)
    many = round(4.0 * sum(half) / (APART * size) * (0.3 + 0.7 * hard))
    found = []
    many = min(kind.most, max(round(kind.few * (0.4 + 0.6 * hard)), many))
    first = chance.random()
    for number in range(many):          # evenly round it, or there are heaps and gaps
        (x, z), out = _on_edge(half, (first + (number + chance.random()) / many) % 1.0)
        out += chance.uniform(-ASKEW, ASKEW)
        own, far, long = (chance.uniform(*UNEVEN) for _ in range(3))
        inside, late, mounts = 1.0, chance.uniform(0.0, kind.late), 0.0
        climbs = HUGS if kind in (ROLLS, HANGS) else 0.5 if kind in (BREAKS, FEEDS) else 1.0
        if kind is ROLLS:           # evenly all over the ground under it
            inside = math.sqrt((number * GOLDEN + 0.15 * chance.random()) % 1.0)
            far = ALL_OVER[0] + (ALL_OVER[1] - ALL_OVER[0]) * inside
            late += FOLLOWS * (1.0 - inside)
            long = LONGER[0] + (LONGER[1] - LONGER[0]) * inside
            up = chance.random() ** 2
            long *= LOWER + (HIGHER - LOWER) * up
            mounts = max(0.0, mound * hard * (PEAK + (BANK - PEAK) * inside) - 2.0 * size) * up
        elif kind is HANGS:
            inside = math.sqrt(chance.random())
        elif kind is JOINTS and min(half) > 0.0:
            # Of a round building the corners of its box are in the empty air.
            inside = ROUND / math.hypot(x / half[0], z / half[1])
        x, z = x * inside, z * inside
        # How it is braked is the game's, how far it gets is not: the brick dust of Anno 1800 flies
        # so many widths that nothing was left where it hit.
        goes = 2.0 * size * kind.far * (0.4 + 0.6 * hard) * far / max(like.out[-1], 1e-6)
        found.append(Billow(
            (place[0] + x, place[1] + chance.uniform(0.0, tall), place[2] + z),
            (math.cos(out) * goes, math.sin(out) * goes),
            size * own, like, clock + late,
            like.lasts * kind.lasts * (0.65 + 0.35 * hard) * long,
            kind.thick * (0.2 + 0.8 * hard), chance.uniform(0.0, math.tau),
            chance.randrange(1 << 20), (), mounts=mounts, climbs=climbs))
    return found
