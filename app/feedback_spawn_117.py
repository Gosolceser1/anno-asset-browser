"""Which feedback actors an Anno 117 object gets, and their performance.

Spawner 0x143c2d470, loops 0x144576c00, barriers 0x14456f780 (Anno117.exe).
Traced on its own, the order of events, the loops, the barriers and the
DefaultState came out as in Anno 1800, so the shared player runs them. 117's
own are the script elements (feedback_compile_117), the movement values, and
a planner that still brakes its last stretch. No actor is ever forced here:
DefaultActorVariation does not exist in this game.

The engine also leaves actors out by the FeedbackQualityLevel setting; the
preview shows the highest level, which leaves out none.
"""
from __future__ import annotations

from dataclasses import replace

import feedback_spawn_1800 as shared
from feedback_compile_117 import Compiler
from feedback_motion import MOVE, Mover, Piece, Planner as SharedPlanner
from feedback_random_117 import Dice

# HeightAdaptationMode, 0x14339b8e0. 0 keeps the object's height plus y; on
# flat ground 4 is 1.
_ON_GROUND = (1, 4)     # ground, plus y
_ON_FLOOR = 2           # ground or building floor (flags 0x3bf), plus y
_ABOVE_GROUND = 3       # max(ground, y)


class Planner(SharedPlanner):
    LAST_REACH = True               # 0x1404ed6f0 is always called with it

    def plan(self, points, start_yaw, end_yaw, start_speed, end_speed, mover):
        if mover.primitive and mover.speed <= 0.0 and len(points) > 1:
            # 0x1404ec3d0 does not guard: each leg takes its least time.
            return [Piece(MOVE, self.c.event_ms, start, end, end_yaw or 0.0)
                    for start, end in zip(points, points[1:])]
        return super().plan(points, start_yaw, end_yaw, start_speed, end_speed, mover)


class Track(shared.Track):
    COMPILER = Compiler

    def event(self, number):
        return self.sources.event(number)

    def _movement(self, factor, values):
        """The descriptor 0x14456d220 builds from an asset's Movement."""
        if values is None:
            return Mover(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, self.constants.arc_step, False)
        radians = self.constants.radians
        turn = values["RotationSpeed"] * radians
        return Mover(
            speed=factor * values["BaseSpeed"], acceleration=values["Acceleration"],
            deceleration=-values["Deceleration"], turn_speed=turn,
            turn_in_place=values["SpotTurnRotationSpeed"] * radians or turn,
            turn_radius=values["TurnCornerRadius"],
            turn_slowdown=values["TurnDecelerationFactor"],
            turn_movement=values["RotateWhileMovingFactor"],
            arc_step=self.constants.arc_step, primitive=values["primitive"])


def plan(document, state, sources, constants, source, floor=None, ground=0.0):
    """The Result for an object in feedback *state*; *source*: the game's
    random generator; *floor*: its building_floor_117.Floor, or None; *ground*:
    the ground's height seen from it."""
    return shared.plan(document, state, sources, constants, source,
                       dice=Dice, track=Track, planner=Planner,
                       stand=lambda dummy: stand(dummy, floor, ground))


def stand(dummy, floor, ground=0.0):
    """*dummy* at the height its HeightAdaptationMode gives it, *ground* being
    the ground's height seen from the object."""
    x, y, z = dummy.position
    if dummy.height_mode == _ABOVE_GROUND:
        height, on_ground = max(ground, y), ground > y
    elif dummy.height_mode in _ON_GROUND:
        height, on_ground = ground + y, True
    elif dummy.height_mode == _ON_FLOOR:
        inside = floor.height(x, z) if floor is not None else None
        on_ground = inside is None or ground > inside
        height = (ground if on_ground else inside) + y
    else:
        return dummy
    return replace(dummy, position=(x, height, z), on_ground=on_ground)


def needs_floor(document):
    """Does a dummy of *document* stand on the building's floor?"""
    return shared.has_mode(document, _ON_FLOOR)
