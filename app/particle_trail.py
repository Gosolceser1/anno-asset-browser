"""Where the emitter of an effect that is not bound to it was (IsEmitterBound 0).

The game keeps one place and one turn about the upright axis for each frame of
the effect's run. A particle stays where its emitter stood when it was born, with
that turn and no tilt (GetEmitterWorldMatrix), and a trail (particle_lines) runs
along the places. gl_particle_trail hands them to the graphics card.

PROVEN, addresses of the analysed exes: Anno 1800 0x141cb52f0 (places),
0x141cb5880 (alive bits), 0x141cb5d40 (the first call), 0x141cb48f0 (the age);
Anno 117 0x1424c4d20 and 0x1424c5b60.
"""
from __future__ import annotations

import math
import struct
from dataclasses import dataclass

import exe_instructions

_FULL = 2.0 * math.pi
TRAIL = 2       # LineType, particle_lines
_Code = exe_instructions.Instruction
# How steep the first axis may stand: above it, then below it. At the addresses of
# the installed exes (particle_lines).
_STEEP = {
    "1800": _Code("f30f5905????????0f2ff076150f28cd0f28c2e8????????f30f5905????????"
                  "eb53f30f590d????????0f2fce", 0x141cb53d5, ((8, 4), (32, 4), (42, 4))),
    "117": _Code("c5aa591d????????c4c14259e1c5ba59d6c5da58eac5f82feb761ac5f828cfc5f828c6"
                 "e8????????c5fa593d????????e9????????c4c14259c9c4c14a59c0c5f258d0"
                 "c5aa590d????????", 0x1424c5f49, ((8, 4), (48, 4), (75, 4))),
}


@dataclass(frozen=True)
class Turn:
    """What the turn about the upright axis is taken with when the first axis
    stands steeply: over *above* or under *below* (half its height)."""
    above: float
    above_times: float
    below: float


def turn(game, executable, not_found):
    """*game*'s :class:`Turn`, or None."""
    found = exe_instructions.loads(executable, "emitter turn", _STEEP[game], not_found)
    return Turn(*(struct.unpack("<f", raw)[0] for raw in found)) if found else None


def mirrored(matrix):
    """-1 when *matrix* turns left into right (Anno 1800's packages), else 1."""
    a, b, c = matrix[0:3], matrix[4:7], matrix[8:11]
    return -1.0 if (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                    + a[2] * (b[0] * c[1] - b[1] * c[0])) < 0.0 else 1.0


def yaw(found, matrix):
    """The turn the game keeps of an emitter standing at *matrix* (viewer space)."""
    side = mirrored(matrix)
    axes = []
    for at in (0, 4, 8):
        x, y, z = matrix[at:at + 3]
        length = math.sqrt(x * x + y * y + z * z) or 1.0
        axes.append((x * side / length, y / length, z / length))
    (xx, xy, xz), (_yx, yy, yz), (_zx, zy, zz) = axes
    if not found.below <= xy * 0.5 <= found.above:
        about = math.atan2(yz - zy, 1.0 + xx + yy + zz)     # quaternion x and w
        angle = about * (found.above_times if xy > 0.0 else 2.0)
    else:
        angle = math.atan2(xz, xx)
    return angle % _FULL


class Trail:
    """The places of one emitter, one for each frame of its effect's run."""

    def __init__(self, found, frames, always=False):
        """*always*: it starts as if the emitter had stood there for a whole run
        (Trails.of)."""
        self.found, self.frames, self.always = found, frames, always
        self.places = [(0.0,) * 4] * frames     # x, y, z, turn
        self.alive = [0.0] * frames
        self.side = 1.0
        self.age = None
        self.changes = 0                        # for whoever keeps a copy
        self.shift = (0.0,) * 3                 # see follow

    def follow(self, age, matrix, shift=(0.0,) * 3):
        """The emitter stands at *matrix*, *age* runs into its effect. *shift*:
        how far the viewer itself moved it (exploded view, ground height); all
        its places move along, at once."""
        self.shift = shift
        here = (*(a - b for a, b in zip(matrix[12:15], shift)), yaw(self.found, matrix))
        self.side = mirrored(matrix)
        last, self.age = self.age, age
        if last is None or not 0.0 <= age - last <= 1.0:
            self.places = [here] * self.frames
            self.alive = [1.0 if self.always else 0.0] * self.frames
            self.changes += 1
            return self
        old, new = self._slot(last), self._slot(age)
        steps = (new - old) % self.frames
        was, lived = self.places[old], self.alive[old]
        for i in range(1, steps + 1):
            slot, share = (old + i) % self.frames, i / steps
            self.places[slot] = tuple(a + (b - a) * share for a, b in zip(was, here))
            self.alive[slot] = 1.0 if i == steps else lived
        self.changes += bool(steps)
        return self

    def _slot(self, age):
        return min(int((age - math.floor(age)) * self.frames), self.frames - 1)

    def standing(self, matrix):
        """An emitter that has always stood at *matrix*."""
        self.follow(0.0, matrix)
        self.alive = [1.0] * self.frames
        return self

    def at(self, slot):
        """The place of *slot* as it is seen."""
        return tuple(a + b for a, b in zip(self.places[slot][:3], self.shift))

    def beside(self, place, offset):
        """*offset* (object space, not turned) from *place*."""
        return (place[0] + self.side * offset[0], place[1] + offset[1], place[2] + offset[2])

    def matrix_at(self, start, lerp, size):
        """``(matrix, size)`` of the emitter when a particle was born: in frame
        *start*, *lerp* of a frame earlier."""
        turned = self.places[start][3]
        size *= self.alive[start]
        c, s = math.cos(turned) * size, math.sin(turned) * size
        place = (a + (b - a) * lerp for a, b in zip(self.at(start), self.at(start - 1)))
        return ((self.side * c, 0.0, s, 0.0, 0.0, size, 0.0, 0.0,
                 -self.side * s, 0.0, c, 0.0, *place, 1.0), size)


class Trails:
    """The trails of the emitters that a view draws; *found* None: the game's
    way to turn was NOT FOUND, and what depends on it is not drawn."""

    def __init__(self, found):
        self.found, self._kept = found, {}

    def of(self, emitter, age, matrix, shift=(0.0,) * 3):
        """*emitter*'s trail, brought up to now. After a start or a jump of the
        timeline its sprites look as if it had always stood there, like those of
        a bound emitter; a trail (LineType 2) has no way behind it then and
        starts empty, unless the effect says Invincible. None without *found*."""
        if self.found is None:
            return None
        trail = self._kept.get(id(emitter))
        if trail is None:
            effect = emitter.effect
            trail = Trail(self.found, effect.frame_count, effect.invincible or not any(
                material.line_type == TRAIL for material in effect.materials))
            self._kept[id(emitter)] = trail
        return trail.follow(age, matrix, shift)
