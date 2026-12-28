"""The game data behind an Anno 1800 feedback plan, asked from the browser.

``feedback_spawn_1800`` decides; this module answers what it asks: how long an
actor's sequences last, how fast its asset moves, which state the object is in.
"""
from __future__ import annotations

import posixpath
import re
import xml.etree.ElementTree as ET

import building_floor_1800
import feedback_constants_1800
import feedback_random
import feedback_spawn_1800
from feedback_actors import _dbg

GAME = "1800"
# Walking field -> the browser's movement table (_MOVEMENT_FIELDS).
_MOVEMENT = {
    "ForwardSpeed": "speed", "Acceleration": "acceleration",
    "Deceleration": "deceleration", "TurnSpeed": "turn_speed",
    "TurnSpeedInPlace": "turn_in_place", "TurnRadius": "turn_radius",
    "TurnDeceleration": "turn_slowdown", "TurnMovement": "turn_movement",
}
_SEQUENCE = re.compile(r"<Sequence>(.*?)</Sequence>", re.S)
_FIELD = re.compile(r"<(Id|Duration|Speed)>\s*([^<\s]+)")


def plan(browser, document, state, owner_cfg, by_guid, trace_id="", ground=0.0):
    """The feedback_spawn_1800.Result for *owner_cfg*'s .fc, or None when a
    constant of the installed exe is NOT FOUND."""
    constants = feedback_constants_1800.constants()
    if constants is None:
        return None
    forced = browser._feedback_states().forced_actor(browser._cfg_guids(owner_cfg, trace_id))
    floor = (ifo_floor(browser, owner_cfg, building_floor_1800.read)
             if feedback_spawn_1800.needs_floor(document) else None)
    asked = sources(browser, by_guid, owner_cfg, _movement(browser))
    with feedback_random.session(browser, GAME, constants).source(owner_cfg.lower()) as source:
        return feedback_spawn_1800.plan(document, state, asked, constants, source, forced,
                                        floor=floor, ground=ground)


def ifo_floor(browser, owner_cfg, read):
    """The Floor that the game's own *read* finds in the .ifo beside
    *owner_cfg*, or None."""
    path = posixpath.splitext(owner_cfg.lower())[0] + ".ifo"
    pair = browser.entries.get(path)
    if not pair:
        return None
    text = browser._read_bytes(*pair).decode("utf-8", "replace")
    try:
        return read(browser._expand_anno_xml_closers(text))
    except (ET.ParseError, TypeError, ValueError) as error:
        _dbg("feedback", "floor unreadable", path=path, error=str(error))
        return None


def _movement(browser):
    """``guid -> Walking values by field name``, or None."""
    def movement(guid):
        values = {name: browser._movement_numbers_cached(kind).get(guid)
                  for name, kind in _MOVEMENT.items()}
        if guid is None or None in values.values():
            return None
        values["CurveSegmentDensity"] = browser._asset_movement_values("curve_density").get(guid)
        # Absent everywhere but in the Inhabitant template: the reader's 0.
        values["ForcePrimitiveMovement"] = (
            browser._asset_movement_values("force_primitive").get(guid) == "1")
        return values
    return movement


def sources(browser, by_guid, owner_cfg, movement, event=None):
    """What both games ask alike: variations and the sequence table beside a
    CFG (read by 0x143393170 in Anno117.exe). *movement* and *event* are the
    game's own."""
    def cfg_of(guid, variation):
        if guid is None:
            return owner_cfg
        variations = by_guid.get(str(guid)) or ()
        return variations[variation][1] if variation < len(variations) else ""

    def sequence(guid, variation, number):
        return sequence_table(browser, cfg_of(guid, variation)).get(number, (0, None))

    return feedback_spawn_1800.Sources(
        variations=lambda guid: len(by_guid.get(str(guid)) or ()),
        length=lambda guid, variation, number: sequence(guid, variation, number)[0],
        speed=lambda guid, variation, number: sequence(guid, variation, number)[1],
        movement=movement, event=event)


def sequence_table(browser, cfg):
    """``{sequence id: (milliseconds, speed)}`` of a CFG, from the .ifo beside
    it (0x140ca9660: Info/Sequence, the length already divided by Speed)."""
    cache = browser.__dict__.setdefault("_ifo_sequence_tables", {})
    key = (browser._game_id(), cfg.lower())
    if key not in cache:
        cache[key] = _read_table(browser, posixpath.splitext(cfg.lower())[0] + ".ifo")
    return cache[key]


def _read_table(browser, path):
    pair = browser.entries.get(path)
    if not pair:
        return {}
    text = browser._expand_anno_xml_closers(
        browser._read_bytes(*pair).decode("utf-8", "replace"))
    table = {}
    for block in _SEQUENCE.findall(text):
        fields = dict(_FIELD.findall(block))
        if "Id" in fields:
            table[int(fields["Id"])] = (int(float(fields.get("Duration", 0))),
                                        float(fields.get("Speed", 1.0)))
    return table
