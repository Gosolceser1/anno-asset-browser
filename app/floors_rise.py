"""How the floors of a building lift off when it is opened, in the order of a firework: the
roof shoots up first, then one floor after another; at the top each hangs for a moment,
bursts into its pieces with a bang, and these fly on in slow motion. And how they fall on
each other when it is closed: the lowest first, faster and faster, with a hard stop, as
heavy things do.

Only when it moves by itself, not while the slider is drawn. All times are the viewer's.
"""
from __future__ import annotations

HANGS = 0.14            # seconds a floor hangs still at the top before it bursts
BURST = 4.2             # seconds its pieces fly: off with a bang at full speed, that the air
BRAKED = 15.0           # brakes by this power; then slow motion, as in films: this share
DRIFTS = 0.36           # of their way they are still on for the rest of the time
ONE = 0.62              # seconds one floor shoots up
NEXT = 0.22             # seconds after which the next one below follows
LONGEST_WAIT = 0.9      # seconds after which the last one follows, however many there are
PARTS_FIRST = 0.55      # seconds the parts of a place need to make room
LAUNCH = 0.12           # of its way up: it gets going, then only slows down
SLOWS = 2.6             # the power by which it does

DOWN = 0.85             # seconds one floor falls
HITS = 0.76             # of that: when it hits; then it jumps up once
FASTER = 2.3            # the power of the time by which it falls
STAYS = 0.035           # of it: it lies dead still for a moment, as heavy things do
BACK = 0.85             # of the time until it hits: its fronts are on its walls again
JUMPS = 0.01             # of its way: heavy things hardly jump


def falls(share):
    """1 to 0 for a *share* of the time something heavy falls: faster and faster, a hard
    stop, and one small jump."""
    share = min(1.0, max(0.0, share))
    if share <= HITS:
        return 1.0 - (share / HITS) ** FASTER
    after = max(0.0, share - HITS - STAYS) / (1.0 - HITS - STAYS)
    return JUMPS * 4.0 * after * (1.0 - after)


def shoots(share):
    """0 to 1 for a floor's *share* of its time: off like a rocket, slower and slower."""
    share = min(1.0, max(0.0, share))
    going = min(1.0, share / LAUNCH)
    return (1.0 - (1.0 - share) ** SLOWS) * going * (2.0 - going)


def bursts(share):
    """0 to 1 for the pieces' *share* of their flight: a bang, then slow motion."""
    share = min(1.0, max(0.0, share))
    drift = share * (2.0 - share)
    return (1.0 - DRIFTS) * (1.0 - (1.0 - share) ** BRAKED) + DRIFTS * drift


class Rise:
    """The opening of an exploded_motion.Plan with *floors* in its highest building;
    *parts_move*: its parts go apart first."""

    opens = True

    def __init__(self, floors, parts_move):
        self._last = min(LONGEST_WAIT, NEXT * max(0, floors - 1))
        self._starts = PARTS_FIRST if parts_move else 0.0
        self.seconds = self._starts + self._last + ONE + HANGS + BURST
        self.now = 0.0

    @property
    def share(self):
        """0 to 1: how much of it has played."""
        return min(1.0, self.now / self.seconds)

    @property
    def shown(self):
        """How far the building is open."""
        return self.share

    def step(self, seconds):
        """Go on by *seconds*; True until it has ended."""
        self.now += seconds
        return self.now < self.seconds

    def part(self):
        """The share of their way of the parts."""
        share = min(1.0, self.now / (PARTS_FIRST + ONE))
        return share * share * (3.0 - 2.0 * share)

    def floor(self, wait):
        """The share of its way of a floor that waits *wait*, 0 for the roof, 1 for the
        lowest."""
        return shoots((self.now - self._starts - wait * self._last) / ONE)

    def front(self, wait):
        """The share of their way of the pieces that burst off that floor."""
        return bursts((self.now - self._starts - wait * self._last - ONE - HANGS) / BURST)


class Fall(Rise):
    """The closing of the same: the floors fall on each other, then the parts come back."""

    opens = False

    def __init__(self, floors, parts_move):
        super().__init__(floors, parts_move)
        self._fallen = self._last + DOWN
        self.seconds = self._fallen + (PARTS_FIRST if parts_move else 0.0)

    @property
    def shown(self):
        return 1.0 - self.share

    def part(self):
        share = min(1.0, max(0.0, (self.now - self._fallen) / PARTS_FIRST))
        return 1.0 - share * share * (3.0 - 2.0 * share)

    def floor(self, wait):
        return falls((self.now - (1.0 - wait) * self._last) / DOWN)

    def front(self, wait):
        """They are back before their floor hits."""
        share = min(1.0, max(0.0, (self.now - (1.0 - wait) * self._last) / (DOWN * BACK * HITS)))
        return 1.0 - share * share * (3.0 - 2.0 * share)
