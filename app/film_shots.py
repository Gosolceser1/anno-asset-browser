"""The shots of the film camera: where the camera is and how it moves in each effect of the
exploded view, and those that the Show menu plays alone.

They follow what people who make films say about size and weight: stand low, where a person
could stand; move slowly, with a beginning and an end, and stand still when it hits; go round
a thing, so that one sees how deep it is; and rise with what rises. The numbers are the
viewer's own, the games have none for this.
"""
from __future__ import annotations

import math
from typing import NamedTuple


class Rig(NamedTuple):
    """Where the camera is, seen from the front of the model, or from the view that the user has if
    that is not known: so many radians *around* the
    model; how *low*, from 0, as high as it was, to 1, the eyes of somebody on the ground, or to
    -1, high above it; how much *nearer*, a share of the way; where it *looks*, from -1, the
    foot of the model, to 1, its top; and how far *beside* it, a share of the picture's width."""
    around: float = 0.0
    low: float = 0.0
    nearer: float = 0.0
    looks: float = 0.0
    beside: float = 0.0


class Shot(NamedTuple):
    """The camera goes to where it *begins*, and from there slowly to where it *ends*. *sways*:
    how much one feels that somebody holds it, 0 to 1; *square*: it stands straight before the
    side of the model that is nearest; *seconds*: how long that takes when it plays alone;
    *through*: it goes between the pieces that hang in the air and not around them; *rides*: it
    stands beside a gun far away and flies behind its first shell (shell_ride); *inside*: it
    flies into a building that is open from above (inside_flight); *comes*: the
    seconds until it is where it begins."""
    begins: Rig
    ends: Rig
    sways: float = 0.0
    square: bool = False
    seconds: float = 15.0
    through: bool = False
    rides: bool = False
    inside: bool = False
    comes: float = 2.0


# Before the first effect: once around it, higher than somebody on the ground stands.
ROUND = Shot(Rig(0.0, 0.45), Rig(math.tau, 0.45), comes=2.5)
INSIDE = "Into it and through it"
# Into what is open from above, over the end opposite the front, and out before that.
INTO = Shot(Rig(0.0, 0.45), Rig(0.0, 0.45), inside=True)

EFFECTS = {
    # Slowly closer, while the house fills.
    "From the middle outwards": Shot(Rig(-0.2, 0.55, 0.0, -0.1), Rig(0.2, 0.8, 0.1)),
    "From the outside in": Shot(Rig(0.2, 0.55, 0.0, -0.1), Rig(-0.2, 0.8, 0.1)),
    # One stands in the street and looks up to what falls.
    "Floor by floor from the sky": Shot(Rig(-0.12, 1.0, 0.0, 0.2), Rig(0.12, 1.0, 0.1)),
    "Raining down, tumbling": Shot(Rig(0.2, 0.8, 0.0, 0.15), Rig(-0.2, 0.85, 0.08)),
    # Close to the ground first; the camera rises and goes back with what grows.
    "Growing out of the ground": Shot(Rig(-0.2, 1.0, 0.3, -0.85), Rig(0.2, 0.85)),
    "Clockwork, screwed out of the ground": Shot(Rig(-0.5, 0.9, 0.25, -0.75), Rig(0.3, 0.8)),
    "Rebuilt from its ruin": Shot(Rig(-0.2, 0.7, 0.15, -0.7), Rig(0.2, 0.8)),
    "Folding up like a pop-up card": Shot(Rig(0.2, -0.1, 0.05, -0.4), Rig(-0.15, 0.85, 0.05)),
    # Around it, against the way that the pieces go round.
    "Wave from one end to the other": Shot(Rig(-0.3, 0.6), Rig(0.3, 0.7, 0.08)),
    "Whirlwind": Shot(Rig(0.4, 0.7, -0.05), Rig(-0.3, 0.85, 0.08)),
    "Orbit, docking one by one": Shot(Rig(-0.35, 0.4, -0.05), Rig(0.35, 0.6, 0.08)),
    "Magnet, floating pieces snap in": Shot(Rig(0.15, 0.6, -0.05), Rig(-0.15, 0.75, 0.12)),
    "Explosion running backwards": Shot(Rig(0.35, 0.85, -0.08), Rig(-0.2, 0.9, 0.08)),
    # Still and low, and further away: one waits for it. Then somebody has to hold on, and the
    # camera rises: from low down a heap is but a line.
    "Blown up": Shot(Rig(0.0, 0.9, -0.06), Rig(0.0, 0.3, 0.0, -0.2), 0.5),
    "Blown up in slow motion": Shot(Rig(-0.45, 0.9, -0.05), Rig(0.45, 0.4, 0.05)),
    # "The Matrix": a full circle while time stands. The other one turns round once it is out.
    "Blown up, bullet time: once around it": Shot(Rig(0.0, 0.9, 0.0, -0.1),
                                                  Rig(math.tau, 0.45, 0.05)),
    "Blown up, bullet time: flown through": Shot(Rig(0.0, 0.9), Rig(math.pi, 0.4),
                                                 through=True),
    # They come from the left: the camera goes round until it is behind them.
    "Blown up, bullet time: under fire": Shot(Rig(0.3, 0.95, 0.15), Rig(-1.45, 0.8, 0.0)),
    # It looks at the house all the time, so it does not have to turn: one quick pull back to
    # behind the guns. Slower than that one looks at an empty picture for seconds.
    "Shelled from far away": Shot(Rig(0.0, 1.0), Rig(0.0, 0.75, 0.0, -0.1), 0.3, rides=True,
                                  comes=2.4),
    "Shaken down by an earthquake": Shot(Rig(-0.05, 0.85), Rig(0.05, 0.35, 0.05, -0.25), 1.0),
    "Lifted and slammed by gravity": Shot(Rig(0.0, 1.0, -0.08, 0.2), Rig(0.0, 0.35, -0.04, -0.2),
                                          0.3),
    "Collapsing into a heap": Shot(Rig(0.0, 0.95, -0.04), Rig(0.0, 0.3, 0.0, -0.25), 0.3),
    "Felled like a tree": Shot(Rig(0.0, 1.0, -0.1), Rig(0.0, 0.35, -0.06, -0.2), 0.3),
    "Torn away by a storm": Shot(Rig(-0.1, 0.8, -0.05), Rig(0.1, 0.4, 0.0, -0.1), 0.8),
    "Carried off by a whirlwind": Shot(Rig(-0.3, 0.8, -0.05), Rig(0.4, 0.95, -0.05, 0.2), 0.4),
    "Losing its weight, then crashing down": Shot(
        Rig(-0.25, 0.9, -0.05), Rig(0.25, 0.35, 0.0, -0.1)),
    # Towards the hole.
    "Into a black hole": Shot(Rig(-0.35, 0.5, -0.05), Rig(0.35, 0.7, 0.2)),
    "Swallowed by the ground": Shot(Rig(0.0, 0.5), Rig(0.15, 0.35, 0.15, -0.8), 0.3),
    # The look goes up with what leaves.
    "Lifted off piece by piece": Shot(Rig(-0.2, 0.9, 0.05, -0.1), Rig(0.2, 1.0, 0.0, 0.35)),
}

# These take as long as their build-up (hologram.STYLES). One goes round what is made of light,
# as slowly as round a statue, and up or down with its front.
HOLOGRAMS = {
    "Hologram build-up": Shot(Rig(-0.3, 0.75, 0.0, -0.3), Rig(0.3, 0.8, 0.05)),
    # A drawing is seen straight from the front.
    "Blueprint from side to side": Shot(Rig(0.0, 0.6, 0.0, 0.0, -0.06),
                                        Rig(0.0, 0.6, 0.0, 0.0, 0.06), square=True),
    "Glass cubes": Shot(Rig(0.3, 0.7, 0.0, -0.3), Rig(-0.2, 0.8, 0.05)),
    "Energy shield from the middle": Shot(Rig(-0.1, 0.8, 0.2, -0.3), Rig(0.1, 0.85, -0.05)),
    "Falling code from the top down": Shot(Rig(0.2, -0.1, 0.0, 0.4), Rig(-0.1, 0.9, 0.0, -0.1)),
    "Faulty signal": Shot(Rig(0.0, 0.8), Rig(0.0, 0.8, 0.1), 0.6),
    "Forged from glowing metal": Shot(Rig(-0.2, 1.0, 0.1, -0.35), Rig(0.2, 0.9)),
    "Beamed in as golden dust": Shot(Rig(0.35, 0.8, 0.0, -0.1), Rig(-0.25, 0.85, 0.05)),
}

ALONE = {
    INSIDE: INTO,
    "Once around it, low": Shot(Rig(0.0, 1.0, 0.05), Rig(math.tau, 1.0, 0.05), seconds=40.0),
    "Up from the street to the roof": Shot(Rig(-0.3, 1.0, 0.4, -0.9), Rig(0.3, -0.35, 0.0, 0.1)),
    "Slowly closer, from below": Shot(Rig(-0.1, 1.0, -0.2, -0.1), Rig(0.1, 1.0, 0.08, 0.1)),
    "From high above down to the street": Shot(Rig(-0.6, -1.0, -0.25), Rig(0.1, 1.0, 0.1)),
    "Away from close by": Shot(Rig(-0.1, 0.9, 0.35, -0.4), Rig(0.35, -0.4, -0.35)),
    "Straight from the front": Shot(Rig(0.0, 0.8, -0.25), Rig(0.0, 0.8, 0.0), square=True),
    "Past it, sideways": Shot(Rig(-0.1, 0.9, -0.15, 0.0, -0.16), Rig(0.1, 0.9, -0.15, 0.0, 0.16)),
}
