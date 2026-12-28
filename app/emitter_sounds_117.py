"""Which of an Anno 117 object's own sounds play with its sequence.

Anno 117 has its own rule (addresses of the analysed Anno117.exe, PROVEN);
only the shape matches 1800's (emitter_sounds):

* ``OBJ_Active`` runs while the object is there (0x14365f390).
* A moving unit shows one of the ``UnitRegular...`` / ``UnitCombat...`` events
  for moving and turning (0x1437f9450); the same update starts
  ``UNT_MoveStart`` and stops it when the unit stands (0x1437f67a0).
* Destruction (0x14337e560) plays ``OBJ_DestroyOrKill`` once and shows
  ``GenericDeath`` or ``MilitaryDeath`` (0x14337efd0) on the stand-in "Dying
  Object" (GUID 1001521); the object and its loops go.
* The productivity parameter is 100 while the object shows a sequence of the
  event ``MeshFeedbackWork`` and 0 otherwise (0x14365ef50); the speed
  parameter is the unit's speed as a percentage of its maximum. The banks
  fade, pitch and pace the sounds by them (wwise_curves).

A producing building's real parameter is its production rate; the preview has
none, so it counts as fully working while it shows what ``MeshFeedbackWork``
shows on it, the event's default included.
"""
from __future__ import annotations

from types import SimpleNamespace

import engine_runtime
import sequence_events
from emitter_sounds import Playing

GAME = "117"
ACTIVE = "OBJ_Active"
MOVING = "UnitSounds/UNT_MoveStart"
DESTROYED = "OBJ_DestroyOrKill"

# Installed Anno117.exe: the event numbers handed to the sequence picker.
_MOVE_EVENTS = (
    (0x1437FCB49, "41b8"), (0x1437FCB5E, "41b8"), (0x1437FCB77, "41b8"),
    (0x1437FCB8C, "41b8"), (0x1437FCB44, "b9"), (0x1437FCB59, "b9"),
    (0x1437FCB72, "b9"), (0x1437FCB87, "b9"))
_DEATH_EVENTS = ((0x143380C30, "41bc"), (0x143380C53, "41bc"))
# The working event is named by where its entry sits in the settings object:
# (entry - first entry) >> log2(entry size).
_WORK_ENTRY = (0x143661D0A, "488bb0")
_FIRST_ENTRY = (0x14497AB2B, "4d8bbd")
_ENTRY_SHIFT = (0x14497AB24, "49c1e5")
_FULL = (0x143661C7B, "c5fa1015")           # both parameters are percentages

_CACHE = {}


def _read_rules(root):
    reader = engine_runtime.open_reader(GAME, root)
    moves = [reader.immediate(at, form, 4, "UnitMoveEvent") for at, form in _MOVE_EVENTS]
    deaths = [reader.immediate(at, form, 4, "DeathEvent") for at, form in _DEATH_EVENTS]
    entry = reader.immediate(*_WORK_ENTRY, 4, "WorkEventEntry")
    first = reader.immediate(*_FIRST_ENTRY, 4, "FirstEventEntry")
    shift = reader.immediate(*_ENTRY_SHIFT, 1, "EventEntryShift")
    full = reader.rip_float(*_FULL, "WorkingAmount")
    legacy = sequence_events.legacy_numbers(reader)
    if None in (*moves, *deaths, entry, first, shift, full, legacy):
        return None
    return SimpleNamespace(moves=tuple(moves), deaths=tuple(deaths),
                           work=(entry - first) >> shift, full=full, legacy=legacy)


def rules(install_root=None):
    """The program's event numbers and old sequence numbers, or None when one
    is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        _CACHE[root] = _read_rules(root)
    return _CACHE[root]


def named_events(numbers, names, events):
    """The Events behind the rule (``moving``, ``dying``, ``working``) and the
    ``full`` amount. *names* and *events* are sequence_events' tables."""
    def pick(wanted):
        found = [names[number] for number in wanted if number < len(names)]
        return [events[name] for name in found if name in events]
    return SimpleNamespace(moving=pick(numbers.moves), dying=pick(numbers.deaths),
                           working=pick((numbers.work,)), full=numbers.full)


def playing(events, parameters, sequence, owned):
    """The Playing of an object that shows *sequence* and has the sequences
    *owned*.

    *events* is named_events' answer or None (then only the active loop is
    known), *parameters* ``{"productivity": rtpc id, "speed": rtpc id}``.
    """
    if events is None:
        return Playing(loops=(ACTIVE,))

    def shows(state):
        return any(sequence in event.shown_by(owned) for event in state)

    if any(sequence in event.numbers() for event in events.dying):
        return Playing(loops=(), once=(DESTROYED,))
    moving = shows(events.moving)
    amounts = {"productivity": shows(events.working), "speed": moving}
    values = {parameters[name]: events.full if on else 0.0
              for name, on in amounts.items() if parameters.get(name) is not None}
    return Playing(loops=(ACTIVE, MOVING) if moving else (ACTIVE,), values=values)
