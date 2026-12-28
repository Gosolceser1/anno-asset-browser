"""The game data behind an Anno 117 feedback plan, asked from the browser."""
from __future__ import annotations

import xml.etree.ElementTree as ET

import building_floor_117
import cfg_twins
import feedback_constants_117
import feedback_random
import feedback_sources_1800
import feedback_spawn_117
import sequence_events

GAME = "117"
_PROPERTIES_PATH = "data/base/config/export/properties.xml"
# Movement field -> the browser's movement table (_MOVEMENT_FIELDS).
_MOVEMENT = {
    "BaseSpeed": "speed", "Acceleration": "acceleration", "Deceleration": "deceleration",
    "RotationSpeed": "turn_speed", "SpotTurnRotationSpeed": "turn_in_place",
    "TurnCornerRadius": "turn_radius", "TurnDecelerationFactor": "turn_slowdown",
    "RotateWhileMovingFactor": "turn_movement",
}


def plan(browser, document, state, owner_cfg, by_guid, ground=0.0):
    """The Result for *owner_cfg*'s .fc, or None when a number of the installed
    exe or the game's sequence events are NOT FOUND."""
    constants = feedback_constants_117.constants()
    if constants is None:
        return None
    states = browser._feedback_states()
    events = _events(browser, states, constants)
    if not events:
        return None

    def movement(guid):
        values = {name: browser._movement_numbers_cached(kind).get(guid)
                  for name, kind in _MOVEMENT.items()}
        if guid is None or None in values.values():
            return None
        return {**values, "primitive": states.has(guid, constants.movement_feedback)}

    sources = feedback_sources_1800.sources(browser, by_guid, owner_cfg, movement, events.get)
    # The same object under both of its file names.
    key = cfg_twins.engine_name(owner_cfg.lower(), GAME)
    floor = (feedback_sources_1800.ifo_floor(
                 browser, owner_cfg, lambda text: building_floor_117.read(text, constants.no_floor))
             if feedback_spawn_117.needs_floor(document) else None)
    with feedback_random.session(browser, GAME, constants).source(key) as source:
        return feedback_spawn_117.plan(document, state, sources, constants, source, floor, ground)


def _events(browser, states, constants):
    """``{SequenceEventID: sequence_events.Event}`` of the open game; {} when
    the settings are NOT FOUND. The ids are the data set's (the exe's own
    table at 0x144572a5b lists the same ones)."""
    if "_feedback_events_117" not in browser.__dict__:
        datasets = browser._asset_xml_text(sequence_events.DATASETS_PATH)
        properties = browser._small_game_xml(GAME, _PROPERTIES_PATH)
        found = {}
        if datasets and properties and states.config:
            tables = sequence_events.parse_datasets(datasets)
            named = sequence_events.parse_events(
                ET.fromstring(states.config), ET.fromstring(properties), tables, constants.legacy)
            found = {number: named[name] for name, number in
                     tables.get("SequenceEvent", {}).items() if name in named}
        browser.__dict__["_feedback_events_117"] = found
    return browser.__dict__["_feedback_events_117"]
