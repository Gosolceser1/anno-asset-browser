"""The wind that an effect of the Show menu makes: plants, flags, cloth and smoke feel the
storm, the whirlwind and the pull of the black hole that take the house away.

It is put over the wind of the game's session (weather.Session.gale), which all of those ask.
A look of the viewer, not something the games do: so are how strong it is and how it turns.
"""
from __future__ import annotations

import math
from typing import NamedTuple

STORM, WHIRLWIND, HOLE = ("Torn away by a storm", "Carried off by a whirlwind",
                          "Into a black hole")
STRONGER = {STORM: 6.0, WHIRLWIND: 5.0, HOLE: 3.5}      # times the wind of the session
TURNS = {WHIRLWIND: 0.55, HOLE: 0.35}   # rounds a second: it comes from all sides in turn
RISES, DIES = 1.4, 0.8                  # seconds until it blows fully, and until it is over


class Gale(NamedTuple):
    """*way*: the unit direction (x, z) it blows to, in the game's space; *times*: how much
    stronger than the session's wind; *share*: 0 to 1, how much of it blows by now."""
    way: tuple
    times: float
    share: float

    def over(self, found):
        """``((x, z), strength)`` of the session's wind with this over it."""
        (x, z), strength = found
        if strength is None:
            return found
        mixed = [a + (b - a) * self.share for a, b in zip((x, z), self.way)]
        long = math.hypot(*mixed)
        way = tuple(value / long for value in mixed) if long > 1e-6 else self.way
        return way, strength * (1.0 + (self.times - 1.0) * self.share)


def _smooth(share):
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


def gale(name, seconds, calm, toward, mirrored=False):
    """The Gale of the effect *name* when it has played so many *seconds*, None for none;
    *calm*: when all lies still; *toward*: the level way (x, z) to the camera; *mirrored*:
    the model's x is the other way round than in the game."""
    if name not in STRONGER:
        return None
    share = _smooth(seconds / RISES) * _smooth((calm + DIES - seconds) / DIES)
    if share <= 0.0:
        return None
    x, z = toward[1], -toward[0]        # from the left to the right of the picture
    if name in TURNS:
        angle = math.tau * TURNS[name] * seconds
        x, z = (x * math.cos(angle) - z * math.sin(angle),
                x * math.sin(angle) + z * math.cos(angle))
    return Gale((-x if mirrored else x, z), STRONGER[name], share)
