"""Lamps of what moves: a scooter's headlight, a photographer's flash.

A LIGHT entry of a feedback actor's CFG is read by the same reader as a building's
(scene_markers). Its record carries the actor's script like an effect of the actor
does (actor_effects): when the lamp exists, how far into its sequence it is and
where the actor has walked. ``posed`` answers that for every lamp of a frame.
"""
from __future__ import annotations

import math
from types import SimpleNamespace

import owner_steps
from rdm_skin import mat_inverse, mat_mul

ON_JOINT = "_jointPlace"        # where the pose has put a lamp that hangs on a joint
_MOVES = ("actor", "unitScale", "moves")    # record fields that place a lamp anew each frame


def any_move(lights):
    """Whether one of *lights* belongs to something that moves or is sized."""
    return any(field in light for light in lights for field in _MOVES)


class ActorLamps:
    """The moving lamps of one viewer."""

    def __init__(self):
        self._holders = {}      # lamp key -> (its actor's or object's record, script holder)

    def posed(self, lights, elapsed, eye=None, context=None):
        """*lights* where their owners are *elapsed* viewer seconds in. The list
        keeps its length and order: a lamp out of sight is marked ``off``."""
        found = list(lights)
        moving = [at for at, light in enumerate(found)
                  if "moves" in light or "actor" in light or "unitScale" in light]
        holders = [self._holder(found[at]) for at in moving]
        for at, seen in zip(moving, owner_steps.seen(holders, elapsed, eye, context)):
            found[at] = self._posed(found[at], seen)
        return found

    def _holder(self, light):
        key = light.get("_gate_key", id(light))
        record = light.get("actor") or light.get("unitScale") or light["moves"]
        held = self._holders.get(key)
        if held is None or held[0] is not record:
            held = self._holders[key] = (record, SimpleNamespace(record=light))
        return held[1]

    @staticmethod
    def _posed(light, seen):
        found = {**light, "_gate_key": light.get("_gate_key", id(light))}
        if seen is None:
            found["off"] = True
            return found
        if "actor" in light:
            found["_seconds"] = seen.local
        if seen.opacity < 1.0:
            found["opacity"] = seen.opacity
        if seen.move is not None:
            _grow(found, seen.move)
            if not light.get("follow"):         # its joint has carried it already
                _move(found, seen.move)
        if seen.turn is not None and ON_JOINT in light:
            _grow(found, seen.turn)
            place = light[ON_JOINT]
            _move(found, mat_mul(place, mat_mul(seen.turn, mat_inverse(place))))
        return found


def _grow(light, matrix):
    """Make *light* reach as far as *matrix* makes its owner larger."""
    light["scale"] = float(light.get("scale", 1.0)) * math.hypot(*matrix[0:3])


def _move(light, matrix):
    """Carry *light* along with *matrix*."""
    placed = mat_mul(matrix, [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
                              0.0, 0.0, 1.0, 0.0, *light["pos"], 1.0])
    light["pos"] = placed[12:15]
    if "aim" in light:
        x, y, z = light["aim"]
        aim = [matrix[i] * x + matrix[4 + i] * y + matrix[8 + i] * z for i in range(3)]
        length = math.hypot(*aim)
        if length:
            light["aim"] = [value / length for value in aim]
