"""The film camera: while an effect of the exploded view plays, or alone, the camera moves as it
does in films (film_shots), and then goes back to where the user had it. It lets go at once
when somebody else moves the camera.

A look of the viewer, not something the games do.
"""
from __future__ import annotations

import math
import threading
import time
from itertools import product
from typing import NamedTuple

import effect_pace
import film_shots
import flown_through
import inside_flight
import shell_ride
import shelling
from exploded_layout import Box

LEAVES = 2.6            # seconds back to the user's view,
TURNS_HOME = 2.6                # and at least so many for each radian that it has to go round
ROUND = 16.0            # seconds once around the model before an effect: one looks at it,
GOES_OVER = 2.0         # and so long before that is over it already goes on to the shot
COASTS = 0.45           # seconds in which it loses the speed it had when it sets off for a new
                        # place: one movement goes over into the next
TURNS_TO = 3.3          # seconds to a shot for each radian that it has to go round, at least
NEAR = 0.4              # of the way that takes the time of a shot: what is nearer takes less,
SHORT = 0.35            # down to that share of it
EARLY = 0.6             # seconds before it is there an effect may begin: its first ones are still
RESTS = 0.6             # seconds it still stands there when all is over
FILLS = 0.88            # the share of the picture that the model takes, wherever the camera is
VIEWS = 9               # so many places on its way are looked at for that
DEEP = 0.15             # of the model's height: so much of what is under the ground is filmed
EYES = 0.14             # of the model's height over the ground: from there somebody looks at it
FLAT = 0.36             # radians: from so high at least one looks at what is flat,
MOST_UP = 0.35          # so steeply it looks up at a tower,
ABOVE = 1.05            # from so high at a model from high above,
MOST_DOWN = 0.65        # and so far it goes down from where the user looks at it
SWAYS = 0.006           # of the picture's height: how far a hand that holds it moves,
BEATS = ((0.23, 1.0), (0.61, 0.5)), ((0.31, 0.7), (0.47, 0.6))      # (a second, how much) of
                        # that to the side, and up and down
PICTURE_EDGE = math.tan(math.radians(22.5))     # half of gl_viewer.perspective_camera's 45 degrees
AHEAD = 0.06            # of the time of a way through it: so far ahead it looks,
TURNS_BACK = -0.12, 0.26        # and so long after the middle it turns to look back
LOOKS = 180             # so many looks along it are found before,
EVENS = 0.11            # each the mean of those so far around it: it never turns at once
LOOKS_DOWN = 0.45       # radians, in the middle of that turn
HEEDS = 0.6             # how much it looks at the most of the pieces while it comes, not ahead
CLOSE = 0.35            # of the way to the model: how far away it is from what it looks at inside,
GETS_CLOSE = 0.2        # after that share of the time
RAMPS = 0.25            # of the time of a shot it sets off, and as long it brakes
SEEKS, FINDS, LETS_GO = 0.12, 0.42, 0.66     # of the time of a shot: from the first on the camera
                        # turns to something worth seeing, is there, and goes back to the whole model
HEEDED, CLOSER = 0.7, 0.28      # so much it turns there, and so much nearer it goes
LONGEST_STEP = 0.05     # seconds: a slow frame does not make it jump
OUTWARDS = [way for way in product((-1.0, 0.0, 1.0), repeat=3) if any(way)]


class Stage(NamedTuple):
    """What is filmed: the *box* (exploded_layout.Box) of all that is seen of it, with what is
    under the ground; how high that *ground* is; the *boxes* of an open model, whose large
    box is empty at its corners; the artillery.Artillery *gun* that fires at it, if one does; and
    the open_middle.Room inside, if there is one; the box of the *whole* model with all that is
    small or deep, None when that is the *box*."""
    box: object
    ground: float
    boxes: tuple = ()
    gun: object = None
    room: object = None
    whole: object = None

    @property
    def high(self):
        """How high it is over the ground."""
        return max(self.box.high[1] - self.ground, 1e-6)

    @property
    def flat(self):
        """0 for a tower, up to 1 for what has no height."""
        wide = max(self.box.high[axis] - self.box.low[axis] for axis in (0, 2))
        return max(0.0, 1.0 - self.high / max(wide, 1e-6))

    @property
    def shelled(self):
        """``(the box, how high the ground is)`` from which it is reckoned where the guns stand:
        the same as in shelling.Barrage, or the camera and the guns would be apart."""
        whole = self.whole or self.box
        return whole, shelling.level(whole, self.ground)

    def over_ground(self):
        """The same without what reaches further into the ground than DEEP: a foundation that the
        games hide there would fill half of the picture."""
        least = self.ground - DEEP * self.high

        def raised(box):
            return Box((box.low[0], max(box.low[1], least), box.low[2]), box.high)
        boxes = tuple(raised(box) for box in self.boxes if box.high[1] > least)
        return self._replace(box=raised(self.box), boxes=boxes)

    def point(self, looks):
        """What a film_shots.Rig looks at: in the middle of the box, and so high."""
        (x, middle, z), end = self.box.middle, self.ground if looks < 0.0 else self.box.high[1]
        return x, middle + abs(looks) * (end - middle), z

    def corners(self):
        """Those of all that reaches out the furthest, as ways from the middle of the box."""
        found = {corner for way in OUTWARDS for corner in product(*zip(*max(
            ((box.low, box.high) for box in self.boxes or (self.box,)),
            key=lambda ends: sum(max(side * low, side * high)
                                 for side, low, high in zip(way, *ends)))))}
        return [tuple(a - b for a, b in zip(corner, self.box.middle)) for corner in found]


class Adds(NamedTuple):
    """What the camera has in addition to the user's view: radians, the logarithm of the zoom,
    the pixels that the picture is moved, how much the camera *sways*, and how far the point that it
    goes round is moved (*x*, *y*, *z*): inside of the model it is not the middle of that."""
    yaw: float = 0.0
    pitch: float = 0.0
    zoom: float = 0.0
    right: float = 0.0
    down: float = 0.0
    sways: float = 0.0
    x: float = 0.0
    y: float = 0.0
    z: float = 0.0


NOTHING = Adds()


def _ease(share):
    share = min(1.0, max(0.0, share))
    return share * share * share * (share * (6.0 * share - 15.0) + 10.0)


def _glide(share):
    """The way of a shot after that *share* of its time: a quarter of that it sets off, a quarter
    it brakes, and between those it goes evenly. ``_ease`` is nearly twice as fast there."""
    share = min(1.0, max(0.0, share))
    if share > 0.5:
        return 1.0 - _glide(1.0 - share)
    part = min(1.0, share / RAMPS)
    return (RAMPS * part ** 3 * (1.0 - 0.5 * part) + max(0.0, share - RAMPS)) / (1.0 - RAMPS)


def _between(first, last, share):
    return type(first)(*(a + (b - a) * share for a, b in zip(first, last)))


def _axes(yaw, pitch):
    """The unit ways to the right, up and towards the camera in a picture that is seen so."""
    spin, turn, tilt, lean = math.sin(yaw), math.cos(yaw), math.sin(pitch), math.cos(pitch)
    return ((turn, 0.0, -spin), (-spin * tilt, lean, -turn * tilt),
            (spin * lean, tilt, turn * lean))


def _along(way, axes):
    return [sum(a * b for a, b in zip(way, axis)) for axis in axes]


class FilmCamera:
    """The film camera of one MeshViewer, asked before each frame."""

    def __init__(self, viewer):
        self.viewer = viewer
        self._home = None       # the (yaw, pitch, zoom) of the user, None while it rests,
        self._left = None       # and as it left them
        self._faces = 0.0       # the yaw before the front of the model: a Rig is around that
        self._stops = 0.0       # the yaw at which it has been around the model,
        self._next = ()         # the shots that come when it has been around the model,
        self._round = 0.0       # and so many radians it goes for that
        self._touched = None    # the user's last key or click before that
        self._down = 0.0        # the pixels that the user had moved the picture down
        self._adds = self._from = NOTHING       # now, and when it set off for what it does now
        self._speed = NOTHING   # of its Adds, a second; and what it had when it set off
        self._had = NOTHING
        self._moved = 0.0, 0.0  # the pixels it has moved the picture
        self._shot = self._stage = None         # no shot: it goes home
        self._comes = 0.0       # seconds until it is where that begins
        self._placed = False    # whether the viewer's own centre is moved, not the picture: so it
                                # comes out of a model, and a mixture of both would swing
        self._away = 0.0        # how far it is from the model where a Rig is not nearer
        self._alone = None      # the seconds of a shot that plays alone, None with an effect
        self._flies = False     # whether the pieces of that effect have begun to fly
        self._share, self._stood = 0.0, 0.0     # of the shot, and seconds since that is over
        self._gone, self._clock, self._last = 0.0, 0.0, 0.0
        self._inside = None     # inside_flight.Inside, while it is there
        self._way = None        # flown_through.Way, once that is found
        self._at_gun = None     # (eye, what it looks at) beside the gun of a shot that rides
        self._subject = None    # the point of a subjects.Subject

    @property
    def plays(self):
        """Whether it has the camera, or is on its way home."""
        return self._home is not None

    @property
    def side(self):
        """The yaw from which it films, on the whole."""
        if self._home is None or self._shot is None:
            return self.viewer.yaw
        shot = self._next[-1] if self._next else self._shot
        begins, ends = shot.begins.around, shot.ends.around
        # What sees it from all sides sees it burst from the first one.
        return self._faces + (begins if abs(ends - begins) > 0.5 * math.pi
                              else 0.5 * (begins + ends))

    @property
    def away(self):
        """How far it is from the model where it is the nearest to it at the end, None without
        a shot."""
        shot = self._next[-1] if self._next else self._shot
        return None if shot is None else self._far_enough(shot) * (
            1.0 - max(0.0, shot.ends.nearer))

    @property
    def there(self):
        """Whether an effect that has to wait for the camera may begin."""
        return self._shot is None or (
            not self._next and self._gone >= self._comes - EARLY)

    @property
    def shows_round(self):
        """Whether it goes around the model first: no effect begins before that is over."""
        return bool(self._next)

    def play(self, shot, stage, alone=False, now=None, front=None, around=False):
        """Film what is on the *stage* with the film_shots.Shot *shot*: *alone*, or else along
        with the effect that begins next. *front*: the yaw before the front of the model, None
        for the one that the user has; *around*: it first goes once around it, and through it if
        it is open from above."""
        viewer, now = self.viewer, time.perf_counter() if now is None else now
        if viewer.exploded.turntable.on:
            return
        if self._home is None or self._taken():
            self._back_to_middle()
            self._home = self._left = viewer.yaw, viewer.pitch, viewer.zoom
            self._down = viewer.pan[1]
            self._adds, self._moved, self._last = NOTHING, (0.0, 0.0), now
            self._speed = NOTHING
        self._faces = self._home[0] + (
            0.0 if front is None else math.remainder(front - self._home[0], math.tau))
        if shot.square:
            quarter = 0.5 * math.pi
            turns = quarter * round(self._faces / quarter) - self._faces
            shot = shot._replace(begins=shot.begins._replace(around=shot.begins.around + turns),
                                 ends=shot.ends._replace(around=shot.ends.around + turns))
        self._stage, self._next = stage.over_ground(), ()
        self._alone = 0.0 if alone else None
        if shot.inside and stage.room is None:
            shot = shot._replace(inside=False)
        if shot.inside:
            self._goes_round((shot,))
        elif around:
            self._goes_round((film_shots.INTO, shot) if stage.room else (shot,))
        else:
            self._begin(shot)

    def _begin(self, shot):
        """Go from here to where that film_shots.Shot begins."""
        self._sets_off()
        starts = (self._stops if shot.inside else self._faces + shot.begins.around
                  ) - self._home[0]
        self._from = self._from._replace(        # the shorter way round to there
            yaw=starts + math.remainder(self._from.yaw - starts, math.tau))
        self._shot, self._flies = shot, False
        self._placed = any(self._from[-3:])
        self._away = self._far_enough(shot)
        self._comes = self._takes(shot)
        self._share = self._stood = 0.0
        self._way = self._subject = None
        self._inside = self._goes_inside() if shot.inside else None
        self._at_gun = self._beside_the_gun() if shot.rides else None

    def _takes(self, shot):
        """The seconds until it is from here where that Shot begins: a short way is no pause, and
        a long one round the model is calm."""
        if shot.rides or shot.inside or self._alone is not None:
            return shot.comes
        turns = abs(self._faces - self._home[0] + shot.begins.around - self._from.yaw)
        if any(self._had) and not self._placed:         # it has to lose its speed
            return max(shot.comes, TURNS_TO * turns)
        there = self._adds_of(shot.begins)
        near = (turns + abs(self._from.zoom - there.zoom)
                + math.dist(self._from[-3:], there[-3:]) / self._away)
        return max(TURNS_TO * turns, shot.comes * min(1.0, max(SHORT, near / NEAR)))

    def _goes_round(self, shots):
        """Around the model, from where it is now to before its front; then those Shots. When it
        goes inside then, it is less than once around, to the other end."""
        self._begin(film_shots.ROUND)
        self._next, self._touched = shots, self._last_touch()
        self._stops = self._faces
        if shots[0].inside:
            self._stops += math.remainder(inside_flight.entry(
                self._stage.room, self._faces) - self._faces, math.tau)
        goes = math.remainder(self._stops - self._home[0] - self._from.yaw, math.tau)
        self._round = goes + math.copysign(math.tau, -goes if shots[0].inside else goes)

    def _goes_inside(self):
        """The inside_flight.Inside from here to where the next shot begins."""
        ends = self._next[0] if self._next else film_shots.INTO
        away = self._far_enough(ends)
        return inside_flight.flight(
            self._stage.room, self._eye(self._shot.begins._replace(
                around=self._stops - self._faces)),
            self._eye(ends.begins, away),
            tuple(self._stage.point(rig.looks) for rig in (self._shot.begins, ends.begins)))

    def _last_touch(self):
        return getattr(self.viewer, "_last_input", None)

    def _goes_over(self):
        """Go on to the next shot if it is time for that: a key or a click ends all that is
        only to look at the model. Whether it did."""
        if self._last_touch() != self._touched:
            self._next = self._next[-1:]
        elif self._gone < (self._inside.seconds if self._inside else
                           ROUND * abs(self._round) / math.tau) - GOES_OVER:
            return False
        shot, self._next = self._next[0], self._next[1:]
        self._begin(shot)
        return True

    def _step_inside(self):
        """One step on the way through the model."""
        eye, yaw, pitch, away = self._inside.at(_glide(self._gone / self._inside.seconds))
        # As many whole turns on as the viewer is.
        first = self._home[0] + self._from.yaw
        yaw += math.tau * round((first - self._inside.at(0.0)[1]) / math.tau)
        self._set(_between(self._leaving, self._adds_from(eye, yaw, pitch, away),
                           _ease(self._gone / self._comes)))

    def _step_round(self):
        """One step around the model."""
        left = self._round * (1.0 - _glide(self._gone / ROUND * math.tau / abs(self._round)))
        adds = self._adds_of(self._shot.begins._replace(
            around=self._stops - self._faces - left))
        # Only how high and how far away it is changes meanwhile: the turn itself is even.
        leaving = self._leaving
        leaving = leaving._replace(yaw=adds.yaw + leaving.yaw - self._from.yaw)
        self._set(_between(leaving, adds, _ease(self._gone / self._shot.comes)))

    def _beside_the_gun(self):
        """See shell_ride.begins: the first of the guns that are far away on this side."""
        stage = self._stage
        toward = math.sin(self.side), math.cos(self.side)
        whole, ground = stage.shelled
        place = shelling.gun_place(whole, ground, toward)
        return shell_ride.begins(whole, ground, toward, place, stage.gun)

    @property
    def wants_way(self):
        """Whether the shot goes through what flies: then ``look_for_way`` has to be called."""
        return self._shot is not None and self._shot.through

    def look_for_way(self, triangles):
        """Find the way through the pieces beside the picture. *triangles*: what gives those (three
        points each) as they hang there. Until it is found, or without one, it goes around."""
        shot, first, last = self._shot, *(self._eye(rig) for rig in self._shot[:2])
        ground = self._stage.ground + EYES * self._stage.high

        def look():
            way = flown_through.find(triangles(), ground, first, last)
            if way is not None:
                way.looks = self._looks_along(way, shot)
            if self._shot is shot:
                self._way = way
        threading.Thread(target=look, name="film camera", daemon=True).start()

    def look_for_subject(self, subjects):
        """Look beside the picture for something that is worth seeing: *subjects* gives the
        subjects.Subjects of the model, the best first. A shot that goes round it looks at all."""
        shot = self._shot
        if shot is None or abs(shot.ends.around - shot.begins.around) > 0.5 * math.pi:
            return

        def look():
            found = subjects()
            if found and self._shot is shot and self._share < SEEKS:
                self._subject = found[0].point
        threading.Thread(target=look, name="film camera", daemon=True).start()

    def _heeds(self):
        """0 to 1: how much it looks at its subject by now."""
        if self._subject is None:
            return 0.0
        return (_ease((self._share - SEEKS) / (FINDS - SEEKS))
                * (1.0 - _ease((self._share - LETS_GO) / (1.0 - LETS_GO))))

    def go_home(self):
        """Go back to the user's view."""
        if self._shot is not None:
            self._sets_off()
            self._shot, self._next, self._inside = None, (), None

    def leave(self):
        """Give the user's view back at once: somebody wants to know it."""
        if self._home is not None:
            if self._taken():
                self._back_to_middle()
            else:
                self._set(NOTHING)
        self._home = self._shot = self._inside = None
        self._next = ()

    def step(self, flight=None, flown=0.0, now=None):
        """Go on to the moment *now* (seconds); *flight*: the assembly.Assembly or
        disassembly.Disassembly that plays, *flown* so many seconds. True while it moves."""
        if self._home is None:
            return False
        if self._taken():
            self._back_to_middle()
            self._home = self._shot = self._inside = None
            self._next = ()
            return False
        now = time.perf_counter() if now is None else now
        seconds, self._last = min(LONGEST_STEP, now - self._last), now
        self._gone += seconds
        self._clock += seconds
        before = self._adds
        moves = self._moves(flight, flown, seconds)
        if seconds > 0.0:
            went = Adds(*(b - a for a, b in zip(before, self._adds)))
            went = went._replace(yaw=math.remainder(went.yaw, math.tau))
            self._speed = Adds(*(way / seconds for way in went))
        return moves

    def _moves(self, flight, flown, seconds):
        """See ``step``."""
        if self._next and self._goes_over():
            self._gone = seconds        # no frame without movement in between
        if self._inside is not None and self._gone < self._inside.seconds:
            self._step_inside()
            return True
        if self._next:
            self._step_round()
            return True
        if self._shot is None or not self._goes_on(flight, flown, seconds):
            if self._shot is not None:
                self.go_home()
                self._gone = seconds
            share = _glide(self._gone / max(LEAVES, TURNS_HOME * abs(self._from.yaw)))
            self._set(_between(self._leaving, NOTHING, share))
            if share == 1.0:
                self._home = None
            return True
        share = self._share if self._shot.rides else _glide(self._share)
        if self._shot.rides:
            adds = self._adds_riding(flight, flown)
        elif self._way and self._share:
            adds = self._adds_inside(share)
        else:
            adds = self._adds_of(_between(self._shot.begins, self._shot.ends, share),
                                 self._heeds())
        self._set(_between(self._leaving, adds, _ease(self._gone / self._comes)))
        return True

    def _back_to_middle(self):
        """Somebody has taken the camera while it was inside: they go round the model again."""
        adds = self._adds
        self._shift((-adds.x, -adds.y, -adds.z))
        self._adds = adds._replace(x=0.0, y=0.0, z=0.0)

    def _shift(self, way):
        """Move the point that the viewer's camera goes round."""
        if any(way):
            self.viewer.center = [a + b for a, b in zip(self.viewer.center, way)]

    def _sets_off(self):
        """From where it is now it goes to something else, the shorter way round."""
        yaw = math.remainder(self._adds.yaw, math.tau)
        self._from, self._gone, self._had = self._adds._replace(yaw=yaw), 0.0, self._speed

    @property
    def _leaving(self):
        """Where it would be now if it only lost the speed that it had when it set off."""
        on = COASTS * (1.0 - math.exp(-self._gone / COASTS))
        return Adds(*(a + on * b for a, b in zip(self._from, self._had)))

    def _goes_on(self, flight, flown, seconds):
        """Move on in the shot by *seconds*, or with the *flight*; False when it is over."""
        if self._shot.inside:
            return False                # that was all
        if self._alone is not None:
            self._alone += seconds
            # Round what is large one goes more slowly.
            self._share = min(1.0, self._alone / self._shot.seconds / effect_pace.longer(
                self._stage.box.diagonal))
            over = self._share == 1.0
        elif flight is not None:
            self._flies, self._share = True, flight.told(flown)
            return flown < flight.calm
        else:
            over = self._flies          # else it has not begun yet
        self._stood += seconds * over
        return self._stood < RESTS

    def _taken(self):
        """Whether somebody else has moved the camera. A window of another size is no such
        thing: the viewer has only framed the model anew."""
        viewer, (yaw, pitch, zoom) = self.viewer, self._left
        if (viewer.zoom != zoom and viewer.zoom == viewer._base_zoom
                and not viewer._has_interacted):
            zoom = viewer.zoom
            self._home = *self._home[:2], zoom
        return (bool(viewer.drag and getattr(viewer, "_dragging", False))
                or (viewer.yaw, viewer.pitch, viewer.zoom) != (yaw, pitch, zoom))

    def _set(self, adds):
        """Let the viewer have the user's view and *adds*."""
        viewer, (yaw, pitch, zoom) = self.viewer, self._home
        viewer.yaw, viewer.pitch = yaw + adds.yaw, pitch + adds.pitch
        viewer.zoom = zoom * math.exp(adds.zoom)
        hand = SWAYS * adds.sways * viewer.canvas.winfo_height()
        moved = tuple(way + hand * sum(much * math.sin(math.tau * beat * self._clock)
                                       for beat, much in beats)
                      for way, beats in zip((adds.right, adds.down), BEATS))
        for axis in (0, 1):             # others move the picture too: the thud, the card
            viewer.pan[axis] += moved[axis] - self._moved[axis]
        self._shift([now - was for now, was in zip(adds[-3:], self._adds[-3:])])
        self._adds, self._moved = adds, moved
        self._left = viewer.yaw, viewer.pitch, viewer.zoom

    def _far_enough(self, shot):
        """From how far away the model takes its share of the picture all the time in *shot*."""
        canvas, corners, far = self.viewer.canvas, self._stage.corners(), 0.0
        up = FILLS * PICTURE_EDGE
        across = up * canvas.winfo_width() / max(1, canvas.winfo_height())
        for _turn in range(2):          # how low it is depends a bit on how far away it is
            seen = [_between(shot.begins, shot.ends, view / (VIEWS - 1))
                    for view in range(VIEWS)]
            far = max(max(abs(x) / across, abs(y) / up) + near
                      for rig in seen for x, y, near in (
                          _along(corner, _axes(self._faces + rig.around, self._pitch(
                              rig, far or 2.0 * self._stage.box.diagonal)))
                          for corner in corners))
        return far

    def _pitch(self, rig, away):
        """How high over what it looks at the camera is at *rig*, *away* from that."""
        stage, own = self._stage, self._home[1]
        over = stage.ground + EYES * stage.high - stage.point(rig.looks)[1]
        eyes = math.asin(max(-1.0, min(1.0, over / away)))
        lowest = max(eyes, own - MOST_DOWN, FLAT * stage.flat - MOST_UP * (1.0 - stage.flat))
        goes = min(0.0, lowest - own) if rig.low > 0.0 else -max(0.0, ABOVE - own)
        return max(eyes, own + rig.low * goes)

    def _eye(self, rig, away=None):
        """Where the camera is at the film_shots.Rig *rig*, from so far *away* if not from where it
        is in this shot."""
        away = (away or self._away) * (1.0 - rig.nearer)
        near = _axes(self._faces + rig.around, self._pitch(rig, away))[2]
        return tuple(a + away * b for a, b in zip(self._stage.point(rig.looks), near))

    def _looks_along(self, way, shot):
        """``[(yaw, pitch)]`` at evenly spread moments of the flown_through.Way *way*: it looks where
        it goes and at the most of the pieces, and back to them once it is by the middle."""
        begins, ends = shot[:2]
        yaws, pitches = zip(*((self._faces + rig.around, self._pitch(rig, self._away * (
            1.0 - rig.nearer))) for rig in (begins, ends)))
        found = []
        for number in range(LOOKS + 1):
            share = number / LOOKS
            eye, goes_on = way.at(share), way.at(min(1.0, share + AHEAD))
            heeds = HEEDS * _ease(math.dist(eye, way.heart) / way.near - 0.3)
            goes = [a - b - (c - b) * heeds for a, b, c in zip(eye, goes_on, way.heart)]
            far = math.sqrt(sum(value * value for value in goes)) or 1.0
            there = yaws[0] + math.remainder(math.atan2(goes[0], goes[2]) - yaws[0], math.tau)
            looks = _ease(share / GETS_CLOSE)
            yaw = yaws[0] + (there - yaws[0]) * looks
            pitch = pitches[0] + (math.asin(goes[1] / far) - pitches[0]) * looks
            turns = _ease((share - way.inside - TURNS_BACK[0]) / (TURNS_BACK[1] - TURNS_BACK[0]))
            # While it turns it looks down: beside the pieces there is only air.
            down = 4.0 * LOOKS_DOWN * turns * (1.0 - turns)
            found.append((yaw + (yaws[1] - yaw) * turns,
                          pitch + (pitches[1] - pitch) * turns + down))
        # Two times the mean of its neighbours; it begins and ends as it did.
        wide = round(EVENS * LOOKS)
        for _time in range(2):
            found = [tuple(sum(axis) / len(axis) for axis in zip(*(
                found[min(LOOKS, max(0, at + by))] for by in range(-wide, wide + 1))))
                for at in range(LOOKS + 1)]
        return found

    def _adds_riding(self, flight, flown):
        """The Adds beside the gun, and behind its first shell once the *flight* plays; it stays
        where that has left it."""
        if flight is None and self._flies:
            return self._adds
        eye, heart = self._at_gun if flight is None else flight.ride(flown, (
            self._eye(self._shot.ends), self._stage.point(self._shot.ends.looks)))
        x, y, z = (a - b for a, b in zip(eye, heart))
        away = math.sqrt(x * x + y * y + z * z)
        yaw = self._faces + math.remainder(math.atan2(x, z) - self._faces, math.tau)
        return self._adds_from(eye, yaw, math.asin(y / away), away)

    def _adds_inside(self, share):
        """The Adds after that *share* of the time of the way through the model."""
        way = self._way
        eye = way.at(share)
        at = min(LOOKS - 1, int(share * LOOKS))
        yaw, pitch = (a + (b - a) * (share * LOOKS - at)
                      for a, b in zip(way.looks[at], way.looks[at + 1]))
        looks = _ease(share / GETS_CLOSE)
        out = _ease((share - 1.0 + GETS_CLOSE) / GETS_CLOSE)
        focus = [self._away * (1.0 - rig.nearer) for rig in self._shot[:2]]
        close = CLOSE * self._away
        away = focus[0] + (close - focus[0]) * looks + (focus[1] - close) * out
        return self._adds_from(eye, yaw, pitch, away)

    def _adds_from(self, eye, yaw, pitch, away):
        """The Adds for the camera to be at *eye*, and to go round a point so far *away*."""
        viewer, (own_yaw, own_pitch, zoom) = self.viewer, self._home
        height = viewer.canvas.winfo_height()
        centre = [a - away * b for a, b in zip(eye, _axes(yaw, pitch)[2])]
        projection, _view, pixel = viewer._gl._camera(viewer)
        own_away = 0.5 * height / PICTURE_EDGE * viewer.zoom / zoom * (
            pixel if projection[11] else 1.0 / pixel)
        home = [a - b for a, b in zip(viewer.center, self._adds[-3:])]
        return Adds(yaw - own_yaw, pitch - own_pitch, math.log(own_away / away),
                    self._moved[0] - viewer.pan[0], -self._down, self._shot.sways,
                    *(a - b for a, b in zip(centre, home)))

    def _adds_of(self, rig, heeds=0.0):
        """The Adds for the camera to be at the film_shots.Rig *rig*; *heeds*: see ``_heeds``."""
        looks = self._stage.point(rig.looks)
        if heeds:
            looks = tuple(a + HEEDED * heeds * (b - a) for a, b in zip(looks, self._subject))
            rig = rig._replace(nearer=1.0 - (1.0 - rig.nearer) * (1.0 - CLOSER * heeds),
                               beside=rig.beside * (1.0 - heeds))
        viewer, (own_yaw, own_pitch, zoom) = self.viewer, self._home
        height, away = viewer.canvas.winfo_height(), self._away * (1.0 - rig.nearer)
        pitch = self._pitch(rig, away)
        if self._placed:
            yaw = self._faces + rig.around
            eye = [a + away * b for a, b in zip(looks, _axes(yaw, pitch)[2])]
            adds = self._adds_from(eye, yaw, pitch, away)
            return adds._replace(right=adds.right - rig.beside * viewer.canvas.winfo_width())
        right, up, near = _along(
            [a - b + c for a, b, c in zip(
                looks, viewer.center, self._adds[-3:])],
            _axes(self._faces + rig.around, pitch))
        # The viewer measures how far away the camera is from its own centre. Without
        # perspective it gives the pixels of a unit, not how large a pixel is.
        projection, _view, pixel = viewer._gl._camera(viewer)
        own_away = 0.5 * height / PICTURE_EDGE * viewer.zoom / zoom * (
            pixel if projection[11] else 1.0 / pixel)
        pixel = 2.0 * (away + near) * PICTURE_EDGE / height
        # To the side the card of an open model moves the picture too, up and down the thud.
        aside = viewer.pan[0] - self._moved[0]
        return Adds(self._faces - own_yaw + rig.around, pitch - own_pitch,
                    math.log(own_away / (away + near)),
                    -right / pixel - rig.beside * viewer.canvas.winfo_width() - aside,
                    up / pixel - self._down, self._shot.sways)
