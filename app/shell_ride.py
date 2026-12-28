"""The camera that rides with a shell, as in "Sniper Elite": it stands close to the gun until that
fires, is pulled along behind the shell, swings to its side while time nearly stands, sees it go
into the wall, and goes back until the whole building is in the picture.

A look of the viewer, not something the games do. Times are seconds of the effect, before it is
slowed down (effect_pace); the lengths are named.
"""
from __future__ import annotations

import math

import rust_camera

BEHIND, BESIDE, OVER = 1.15, 0.62, -0.1     # sizes of the gun from its middle to the camera
FROM_MUZZLE = 0.35      # it looks between the middle of the gun and its muzzle, so far along
CREEPS = 0.12           # of the way to the gun it comes nearer until that fires
LEAST = 0.12            # sizes of the gun over the ground
NO_GUN = 0.25           # of the building's diagonal: so large a gun counts that is not there
PULLED = 1.5            # seconds until it is right behind the shell
ROUND = 1.05            # sizes of the gun: so far out it swings meanwhile, past the smoke of the
                        # shot (gun_smoke.REACHES) and not through it
BACK, ASIDE, ABOVE = 13.0, 2.6, 3.4     # so far behind it, in halves of the shell's thickness
SEES = 0.5              # it looks so much at the building and else along the way of the shell
SWINGS = 0.68, 0.06     # seconds before the hit in which it swings to the side,
SIDE = math.radians(60.0)       # so far round,
WALL = 0.36             # and of the building's diagonal it is away then
LOOKS_ON = 0.35         # so far between the shell and the wall it looks
LETS_GO = 0.03          # seconds: about four times that long, around the hit, it brakes, and the
                        # shell goes ahead of it into the wall
STAYS, GOES_BACK = 0.09, 3.9    # seconds after the hit: until then it stays, and then it is back
NEARER = 0.05           # so much nearer it comes until all has come down
HIGH = 0.03             # of the building's diagonal: it is never lower over the ground


def _ease(share):
    share = min(1.0, max(0.0, share))
    return share * share * share * (share * (6.0 * share - 15.0) + 10.0)


def _softly(share):
    """Like ``_ease``, but it goes more evenly: for what turns the picture."""
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


def _mix(a, b, share):
    return tuple(p + (q - p) * share for p, q in zip(a, b))


def _less(a, b):
    return tuple(p - q for p, q in zip(a, b))


def _unit(way):
    long = math.sqrt(sum(value * value for value in way)) or 1.0
    return tuple(value / long for value in way)


def _turned(first, second, share):
    """The unit way between two unit ways."""
    return _unit(_mix(first, second, share))


def at_gun(place, muzzle, middle, size, away):
    """``(eye, what it looks at)`` close to the gun at *place* that fires in the level way *away*
    (x, z)."""
    side = -away[1], away[0]
    eye = (middle[0] + size * (BESIDE * side[0] - BEHIND * away[0]),
           max(place[1] + LEAST * size, middle[1] + OVER * size),
           middle[2] + size * (BESIDE * side[1] - BEHIND * away[1]))
    return eye, _mix(middle, muzzle, FROM_MUZZLE)


def begins(whole, ground, toward, place, gun):
    """The same before the effect has begun, at the first gun at *place*, an artillery.Artillery
    or None."""
    away = tuple(-value for value in toward)
    size, middle, muzzle = _gun_at(whole, ground, place, gun, away)
    return at_gun(place, muzzle, middle, size, away)


def _gun_at(whole, ground, place, gun, away):
    """``(its size, its middle, its muzzle)``, also for a *gun* that is None."""
    if gun is None:
        size = NO_GUN * whole.diagonal
        middle = place[0], ground + 0.5 * size, place[2]
        return size, middle, middle
    return gun.size, gun.middle_at(place, away), gun.muzzle_at(place, away)


class Ride:
    """The camera that rides with the first shell of the shelling.Barrage *barrage* at the
    building in the box *whole*; *gun*: the artillery.Artillery that fires it, or None."""

    def __init__(self, barrage, whole, ground, toward, gun=None):
        self._barrage, self._whole, self._ground = barrage, whole, ground
        self._fires, self._hits = barrage.fires[0], barrage.hits[0]
        self._thick, self._gun = barrage.thick(0), gun
        self._toward, self._place = toward, barrage.gun.places[0]
        away = tuple(-value for value in toward)
        size, middle, muzzle = _gun_at(whole, ground, self._place, gun, away)
        self._rust = rust_camera.Ride((
            *whole.middle, whole.diagonal, ground, *toward, *self._place, *middle, *muzzle, size,
            self._fires, self._hits, self._thick, *barrage.path(0)))

    def _shell(self, seconds):
        """Where the shell is, and its unit way. After the hit it stays where it went in."""
        share = min(1.0, max(0.0, (seconds - self._fires) / (self._hits - self._fires)))
        here = self._barrage.along(0, share)
        return here, _unit(_less(self._barrage.along(0, share + 1e-3), here))

    def _follows(self, seconds):
        """The second at which the shell was where the camera goes with it: always the same one
        until it nears the wall, and never later than the hit."""
        left = (self._hits - seconds) / LETS_GO
        if left > 30.0:
            return seconds
        return self._hits - LETS_GO * math.log1p(math.exp(left))

    def _behind(self, seconds):
        """``(eye, unit way it looks, how far from the shell it is)`` with the shell."""
        shell, way = self._shell(self._follows(seconds))
        flat = _unit((way[0], 0.0, way[2]))
        side = -flat[2], 0.0, flat[0]
        swings = _softly((seconds - self._hits + SWINGS[0]) / (SWINGS[0] - SWINGS[1]))
        near = tuple(-BACK * a + ASIDE * b + ABOVE * (axis == 1)
                     for axis, (a, b) in enumerate(zip(way, side)))
        close = self._thick * math.sqrt(sum(value * value for value in near))
        turn = SIDE * swings
        behind = [-a * math.cos(turn) + b * math.sin(turn) for a, b in zip(flat, side)]
        behind[1] += 0.25
        out = _turned(_unit(near), _unit(behind), swings)
        far = math.exp(math.log(close) + swings * math.log(
            max(1.0, WALL * self._whole.diagonal / close)))
        eye = tuple(a + b * far for a, b in zip(shell, out))
        eye = eye[0], max(eye[1], self._ground + HIGH * self._whole.diagonal), eye[2]
        ahead = _turned(way, _unit(_less(self._whole.middle, eye)), SEES)
        end = self._barrage.along(0, 1.0)
        looks = _turned(ahead, _unit(_less(_mix(shell, end, LOOKS_ON), eye)), swings)
        return eye, looks, math.dist(eye, shell)

    def _at_gun(self, creeps):
        """``(eye, what it looks at)``, so much of the way nearer to the gun that it comes."""
        eye, at = begins(self._whole, self._ground, self._toward, self._place, self._gun)
        near = _mix(eye, at, CREEPS * creeps)
        return (near[0], eye[1], near[2]), at

    def _past_the_smoke(self, eye, pulled):
        x, z = self._toward                     # the gun's side, as in at_gun
        size = self._gun.size if self._gun else NO_GUN * self._whole.diagonal
        out = ROUND * size * math.sin(math.pi * pulled)
        return eye[0] + z * out, eye[1], eye[2] - x * out

    def at(self, seconds, last, ends):
        """``(eye, what it looks at)`` at that second of an effect that *ends* then; *last*: the
        same for the picture of the whole building."""
        return self._rust.at(seconds, last, ends) or self._by_hand(seconds, last, ends)

    def _by_hand(self, seconds, last, ends):
        """``at`` without the library."""
        if seconds <= self._fires:
            return self._at_gun(_ease(seconds / self._fires))
        eye, at = self._at_gun(1.0)
        pulled = _ease((seconds - self._fires) / PULLED)
        there, looks, far = self._behind(seconds)
        if pulled < 1.0:
            shell, _way = self._shell(seconds)
            # It turns to the shell at once, and follows it then.
            turns = _ease((seconds - self._fires) / (0.6 * PULLED))
            here = self._past_the_smoke(_mix(eye, there, pulled), pulled)
            first = _turned(_unit(_less(at, eye)), _unit(_less(shell, here)), turns)
            looks = _turned(first, looks, pulled)
            far = math.exp((1.0 - pulled) * math.log(math.dist(at, eye))
                           + pulled * math.log(far))
            there = here
        back = _softly((seconds - self._hits - STAYS) / (GOES_BACK - STAYS))
        if back:
            rest = _ease((seconds - self._hits) / max(1e-6, ends - self._hits))
            end, whole = _mix(*last, NEARER * rest), last[1]
            looks = _turned(looks, _unit(_less(whole, end)), back)
            far = math.exp((1.0 - back) * math.log(far) + back * math.log(math.dist(end, whole)))
            there = _mix(there, end, back)
        return there, tuple(a + b * far for a, b in zip(there, looks))
