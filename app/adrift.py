"""The pieces of a building that has burst never stand still: they hang in the air as in
water, all moved by the same slow waves, and the light ones turn on and on.

As the explosions of films do: a bang at full speed, then slow motion that does not end.
Every size and time here is the viewer's.
"""
from __future__ import annotations

import math

WAVES = (0.5, 0.9, 0.7)         # how many of them there are along the building, each way
SECONDS = 9.0, 6.5, 11.0        # one wave needs to pass: across, up and down, deep
FAR = 0.008, 0.016, 0.008       # of the building's diagonal, for the lightest
HEAVY = 0.45                    # of that is left for the heaviest
SWAYS, SWAY_SECONDS = 0.3, 8.0  # radians, of the lightest, and how long there and back
BEGINS = 2.5                    # seconds until all this has begun
TURNS = 0.32                    # radians a second, of the lightest,
TOO_HEAVY = 0.45                # and what is not lighter than that (Spin.light) only sways


def now(spin, seconds):
    """``(its way, its angle)`` of what has the tumbling.Spin *spin*, *seconds* after the
    building burst."""
    begun = min(1.0, seconds / BEGINS)
    x, y, z = spin.pivot
    place = math.tau * (x * WAVES[0] + y * WAVES[1] + z * WAVES[2]) / spin.whole
    far = begun * spin.whole * (HEAVY + (1.0 - HEAVY) * spin.light)
    # Written out: hundreds of pieces ask for it in every frame.
    way = (far * FAR[0] * math.sin(place - math.tau * seconds / SECONDS[0]),
           far * FAR[1] * math.sin(place * 1.3 - math.tau * seconds / SECONDS[1]),
           far * FAR[2] * math.sin(place * 1.6 - math.tau * seconds / SECONDS[2]))
    angle = begun * SWAYS * spin.light * math.sin(place - math.tau * seconds / SWAY_SECONDS)
    lighter = max(0.0, spin.light - TOO_HEAVY) / (1.0 - TOO_HEAVY)
    turned = TURNS * lighter * seconds
    # The shorter way round, for when it closes: nobody sees that jump at the end of its way.
    return way, angle + (turned + math.pi) % math.tau - math.pi
