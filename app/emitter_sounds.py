"""Which of an Anno 1800 object's own sounds play with its sequence.

assets.xml gives an object several sound lists (``SoundEmitter``). The engine
picks them from what the object does, and the same code starts the sequence
the object shows, so the sequence tells which lists are heard (Anno1800.exe,
all PROVEN):

* ``ActiveSounds`` run while the object is there (per-tick update 0x140db81c0,
  start 0x140db9320, stop 0x140db9560).
* Moving (0x140ddde00) shows the ``Walking/WalkSequence`` of the asset and sets
  a flag on the emitter; the update then runs ``VehicleSounds`` until the
  object stands still again.
* Destruction (0x140c14650) plays ``DestroySounds`` once and shows ``death01``
  (0x140c156f0) on a stand-in object without sounds of its own; the object
  and its running sounds go.
* The update also tells the object's sounds how it is doing: the game
  parameter "Productivity" is 100 while the object shows ``work01`` and 0
  otherwise, "gp_cmd_ship_motion_speed" is its speed in metres per second. The
  banks fade idle against working layers, and engine loudness and pitch, by
  them (wwise_curves).

A factory's real parameter is its production rate and a ship's its momentary
speed; the preview has neither, so work01 means 100 and walking means the
asset's full ``ForwardSpeed``. The other lists (built, selected, on fire, ...)
belong to game events that show no sequence.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from types import SimpleNamespace

import engine_runtime

GAME = "1800"
ACTIVE = "ActiveSounds"
MOVING = "VehicleSounds/MovementStart"
DESTROYED = "DestroySounds"

# name -> (instruction, bytes before the immediate). The sequence entries are
# offsets into the engine's table of SequenceIDs (cfg_text.parse_sequence_ids).
_INTEGERS = {
    "table": (0x140DDDE83, "428b9c80"),
    "death": (0x140C15A81, "8b90"),
    "work": (0x140DB82FA, "3b81"),
    "productivity": (0x140DB8334, "ba"),
    "speed": (0x140DB83C7, "ba"),
}
_WORKING = (0x140DB830F, "f30f1035")        # Productivity while work01 shows
_ENTRY_BYTES = 4                            # a SequenceID: the *4 of the table read


@dataclass(frozen=True)
class Playing:
    """What an emitter plays: lists that run on, lists played once from the
    start of the sequence, and the game parameters its sounds follow."""
    loops: tuple = (ACTIVE,)
    once: tuple = ()
    values: dict = field(default_factory=dict)


_CACHE = {}


def rules(install_root=None):
    """The engine's numbers as attributes, or None when one is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        reader = engine_runtime.open_reader(GAME, root)
        numbers = {name: reader.immediate(at, form, 4, f"Emitter{name.title()}")
                   for name, (at, form) in _INTEGERS.items()}
        numbers["working"] = reader.rip_float(*_WORKING, "EmitterWorking")
        _CACHE[root] = (None if None in numbers.values() else SimpleNamespace(
            death=(numbers["death"] - numbers["table"]) // _ENTRY_BYTES,
            work=(numbers["work"] - numbers["table"]) // _ENTRY_BYTES,
            productivity=numbers["productivity"] & 0xFFFFFFFF,
            speed=numbers["speed"] & 0xFFFFFFFF, working=numbers["working"]))
    return _CACHE[root]


def playing(numbers, sequence_ids, sequence, walking=None):
    """The Playing of an object that shows *sequence* (an id or None).

    *sequence_ids* is the ``<SequenceIDs>`` table in file order, *walking*
    the asset's ``{"sequence": name, "speed": metres per second}`` or None
    when it cannot move. Without *numbers* only the active loops are known.
    """
    if numbers is None or not sequence_ids:
        return Playing()
    ids = list(sequence_ids.values())
    if sequence is not None and sequence == ids[numbers.death]:
        return Playing(loops=(), once=(DESTROYED,))
    values = {numbers.productivity: numbers.working if sequence == ids[numbers.work] else 0.0}
    if walking is None:
        return Playing(values=values)
    moving = sequence is not None and sequence == sequence_ids.get(walking["sequence"])
    values[numbers.speed] = walking["speed"] if moving else 0.0
    return Playing(loops=(ACTIVE, MOVING) if moving else (ACTIVE,), values=values)
