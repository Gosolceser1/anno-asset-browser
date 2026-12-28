"""The flight of the film camera into a building that is open from above, like the Hippodrome or
the Colosseum: over the rim, low along the floor, a slow look back at the stands, and out again.

A look of the viewer, not something the games do. Lengths are shares of what is named there.
"""
from __future__ import annotations

import bisect
import math

import rust_camera

FAST = 0.27             # of how far it is from the middle it flies a second: slowly inside, and
NEAR = 0.45             # there as if it were at least so many times the height of the stands off
LEAST, MOST = 17.0, 26.0        # seconds it takes
STEPS = 240             # places on it that are worked out before
LOW = 0.16              # of the depth over the floor: about as high as who sits in the front
OVER = 0.22             # of the depth over the rim
CLEAR = 0.07            # of the depth: at least so far over whatever is below it
RUNS = 0.62             # of the half length of the floor: so far from the middle it is down
SMOOTH = 9              # places on both sides over which that way is evened
AHEAD = 0.07            # of the whole time: so far ahead it looks
ENTERS = 0.02, 0.9      # of the time until it is down: until the first it looks at the whole, from
                        # the second on ahead
TURNS = 0.0, 1.05       # of the time from there to the rim: from the first on it turns, and at the
                        # second it looks back
OUTWARDS = 1.0, 1.2, 1.5, 1.8, 2.2      # of the way to the rim: there it looks how high that is
ROOM = 0.12             # of the half width of the floor: so far around it nothing is in the way
STEEPEST = 0.62         # radians: it looks down no more than that
SETTLED = 0.9           # of the time: from then on it looks at what the next shot looks at
EVENS = 12              # its looks are the mean of so many on both sides
DOWN = 0.22             # of the depth: so far over the floor is what it looks at then


def _evenly(share):
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


def entry(room, yaw):
    """The yaw of the camera before the end of the open_middle.Room *room* where it goes in, to
    come out at the side of that *yaw*."""
    east, north = room.axis
    out = math.copysign(1.0, east * math.sin(yaw) + north * math.cos(yaw))
    return math.atan2(-out * east, -out * north)


def _stands(room):
    """How high it is around the floor of the *room*: its rim is the lowest place of that."""
    (x, z), (east, north) = room.middle, room.axis
    tops = []
    for along, aside in ((room.rim_long, 0.0), (-room.rim_long, 0.0),
                         (0.0, room.rim_wide), (0.0, -room.rim_wide)):
        tops.append(max(room.top(x + out * (along * east - aside * north),
                                 z + out * (along * north + aside * east)) for out in OUTWARDS))
    return max(room.rim, 0.5 * sum(sorted(tops)[1:3]))


def _through(points, share):
    """The place after that *share* of a smooth way through the *points* (Catmull-Rom)."""
    last = len(points) - 1
    number = min(last - 1, int(share * last))
    part = share * last - number
    a, b, c, d = (points[min(last, max(0, number + by))] for by in (-1, 0, 1, 2))
    return tuple(0.5 * (2 * q + (r - p) * part + (2 * p - 5 * q + 4 * r - s) * part ** 2
                        + (3 * q - p - 3 * r + s) * part ** 3) for p, q, r, s in zip(a, b, c, d))


def flight(room, first, last, sees=None):
    """The Inside for this, worked out by the compiled library if that is there."""
    return rust_camera.inside(room, first, last, sees) or Inside(room, first, last, sees)


class Inside:
    """The way through the open_middle.Room *room*: it comes from *first*, the place of the camera
    outside, and goes to *last*. *sees*: what it looks at there, at both; the room without it.
    ``seconds``: how long it takes, slowly at both ends."""

    def __init__(self, room, first, last, sees=None):
        self._room = room
        depth = self._depth = _stands(room) - room.floor
        east, north = room.axis
        out = (last[0] - room.middle[0]) * east + (last[2] - room.middle[1]) * north
        side = room.lane
        if out < 0.0:                   # it leaves at the end where it has to go
            east, north, side = -east, -north, -side

        self._along = math.atan2(-east, -north)         # its yaw when it looks along the floor

        def place(along, high, by=1.0):
            return (room.middle[0] + along * east - side * by * north, high,
                    room.middle[1] + along * north + side * by * east)
        over, low = room.floor + (1.0 + OVER) * depth, room.floor + LOW * depth
        down = RUNS * room.floor_long
        points = [first, place(-room.rim_long, over, 0.6), place(-down, low), place(0.0, low),
                  place(down, low), place(room.rim_long, over, 0.6), last]
        way = [_through(points, number / STEPS) for number in range(STEPS + 1)]
        self._way = self._lifted(way, CLEAR * depth)
        self._heart = room.middle[0], room.floor + DOWN * depth, room.middle[1]
        self._sees = sees or (self._heart, self._heart)
        self._gone = gone = [0.0]       # the seconds after which it is at each place
        for a, b in zip(self._way, self._way[1:]):
            far = max(NEAR * depth, math.dist(a, self._heart))
            gone.append(gone[-1] + math.dist(a, b) / (FAST * far))
        self.seconds = min(MOST, max(LEAST, gone[-1]))
        down, out = (gone[STEPS * number // (len(points) - 1)] / gone[-1] for number in (2, 5))
        self._looks = self._all_looks(1.0 if side > 0.0 else -1.0, down, out)

    def _lifted(self, way, clear):
        """The *way* so high that nothing is in it, and even again."""
        room = ROOM * self._room.floor_wide
        needs = [max(0.0, max(self._room.top(x + i * room, z + j * room)
                              for i in (-1.0, 0.0, 1.0) for j in (-1.0, 0.0, 1.0)) + clear - y)
                 for x, y, z in way]
        # As much as the most around, so that evening it does not cut a corner.
        lifts = [max(needs[max(0, at - SMOOTH):at + SMOOTH + 1]) for at in range(len(way))]
        even = [sum(own := lifts[max(0, at - SMOOTH):at + SMOOTH + 1]) / len(own)
                for at in range(len(way))]
        for at in range(SMOOTH):        # it begins and ends where it has to
            even[at] *= at / SMOOTH
            even[-1 - at] *= at / SMOOTH
        return [(x, y + lift, z) for (x, y, z), lift in zip(way, even)]

    def _at(self, share):
        """The place after that *share* of its time."""
        far = min(1.0, max(0.0, share)) * self._gone[-1]
        at = min(STEPS - 1, max(0, bisect.bisect_right(self._gone, far) - 1))
        part = (far - self._gone[at]) / ((self._gone[at + 1] - self._gone[at]) or 1.0)
        return tuple(a + (b - a) * part for a, b in zip(self._way[at], self._way[at + 1]))

    def _all_looks(self, side, down, out):
        """``[(yaw, pitch)]`` at evenly spread moments of the way, as the viewer has them: from what
        it looks at to the camera. It turns over the *side* where the middle is, after it is
        *down* and until it goes *out* over the rim, both shares of the time."""
        found = []
        # Only one turn: neither what is right below nor the way it goes past the middle counts.
        comes, ends = (math.atan2(*(self._at(at)[axis] - seen[axis] for axis in (0, 2)))
                       for at, seen in zip((0.0, 1.0), self._sees))
        along = comes + math.remainder(self._along - comes, math.tau)
        back = math.remainder(ends - along, math.tau)
        if back * side < 0.0 and abs(back) > 0.3:       # over that side, whatever is shorter
            back += side * math.tau
        for number in range(STEPS + 1):
            share = number / STEPS
            eye = self._at(share)
            pitches = []
            for seen in (self._whole(share, down, out), self._at(min(1.0, share + AHEAD))):
                pitches.append(min(STEEPEST, math.atan2(eye[1] - seen[1], math.hypot(
                    eye[0] - seen[0], eye[2] - seen[2]))))
            goes = _evenly((share / down - ENTERS[0]) / (ENTERS[1] - ENTERS[0]))
            turns = _evenly(((share - down) / (out - down) - TURNS[0]) / (TURNS[1] - TURNS[0]))
            yaw = comes + (along - comes) * goes + back * turns
            goes *= 1.0 - turns
            found.append((yaw, pitches[0] + (pitches[1] - pitches[0]) * goes))
        for _time in range(2):
            found = [tuple(sum(axis) / len(axis) for axis in zip(*(
                found[min(STEPS, max(0, at + by))] for by in range(-EVENS, EVENS + 1))))
                for at in range(STEPS + 1)]
        return found

    def _whole(self, share, down, out):
        """What it looks at when not ahead, after that *share* of the time: the middle of the room
        between *down* and *out*, and at both ends what the shots before and after look at."""
        first, last = self._sees
        begins = 1.0 - _evenly(share / down)
        ends = _evenly((share - out) / (SETTLED - out))
        return tuple(heart + (a - heart) * begins + (b - heart) * ends
                     for heart, a, b in zip(self._heart, first, last))

    def at(self, share):
        """``(the camera's place, its yaw, its pitch, how far away what it looks at is)`` after
        that *share* of its way."""
        eye, at = self._at(share), min(STEPS - 1, int(share * STEPS))
        yaw, pitch = (a + (b - a) * (share * STEPS - at)
                      for a, b in zip(self._looks[at], self._looks[at + 1]))
        return eye, yaw, pitch, max(math.dist(eye, self._heart),
                                    0.5 * self._depth)
