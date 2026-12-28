"""Anno 117: which CFG sequences a named sequence event stands for.

117 code never names a sequence number. It names an event ("UnitRegularMove-
Positive", "GenericDeath", ...) and assets.xml ``GlobalConfig/SequenceEvents``
lists the sequences of each, with a default for objects that have none of them
(resolver 0x144975b50 of the analysed Anno117.exe, PROVEN). An entry is an
action, an info and a variant; their number is ``(action << 16 | info) << 8 |
variant`` with the ids of ``datasets.xml`` (0x1544bea10), except for the action
0, "Legacy": those get the old four-digit numbers from a switch in the program
(0x144975070), read here from the installed copy.
"""
from __future__ import annotations

import struct
import xml.etree.ElementTree as ET
from dataclasses import dataclass

GAME = "117"
DATASETS_PATH = "data/base/config/game/datasets.xml"

# Installed Anno117.exe: the switch over the position of an info in its
# dataset: the highest position (cmp eax, imm8) and the table of its cases.
_LEGACY_LAST = (0x144979C6D, "83f8")
_LEGACY_TABLE = (0x144979C7D, "418b9480")
_CASE_BYTES = 1024
_VARIANT = b"\x41\x80\xf9"          # cmp r9b, variant
_STORE = b"\xc7\x01"                # mov dword [rcx], number
_SHORT_JUMP, _NEAR_JUMP = b"\x75", b"\x0f\x85"


@dataclass(frozen=True)
class Event:
    """The sequences of one event: ``((number, probability), ...)`` in file
    order, and the number played by an object that has none of them."""
    choices: tuple
    default: int | None

    def numbers(self):
        return tuple(number for number, _probability in self.choices)

    def shown_by(self, owned):
        """The numbers the event can show on an object that has *owned*."""
        found = [number for number in self.numbers() if number in owned]
        return found or [number for number in (self.default,) if number in owned]


def parse_datasets(datasets_xml):
    """``{dataset name: {item name: id}}`` in file order (bytes or text in)."""
    found = {}
    for dataset in ET.fromstring(datasets_xml).iter("DataSet"):
        items = {item.findtext("Name"): int(item.findtext("Id") or 0)
                 for item in dataset.iter("Item") if item.findtext("Name")}
        if dataset.findtext("Name"):
            found[dataset.findtext("Name")] = items
    return found


def _case_numbers(code):
    """``{variant: number}`` of one case of the switch."""
    numbers, at = {}, 0
    while code[at:at + 3] == _VARIANT:
        variant, jump = code[at + 3], at + 4
        if code[jump:jump + 1] == _SHORT_JUMP:
            body, following = jump + 2, jump + 2 + code[jump + 1]
        elif code[jump:jump + 2] == _NEAR_JUMP:
            body, following = jump + 6, None
        else:
            break
        if code[body:body + 2] != _STORE:
            break
        numbers[variant] = struct.unpack_from("<i", code, body + 2)[0]
        if following is None:
            break
        at = following
    return numbers


def legacy_numbers(reader):
    """``[{variant: number}]`` by position in the SequenceInfo dataset, from
    the exe behind *reader* (engine_runtime.open_reader); None if NOT FOUND."""
    last = reader.immediate(*_LEGACY_LAST, 1, "LegacySequenceLast")
    table = reader.immediate(*_LEGACY_TABLE, 4, "LegacySequenceTable")
    if last is None or table is None:
        return None
    base = reader.executable.image_base
    raw, _reason = reader.executable.read(base + table, 4 * (last + 1))
    if raw is None:
        return None
    cases = []
    for offset in struct.unpack(f"<{last + 1}I", raw):
        code, _reason = reader.executable.read(base + offset, _CASE_BYTES)
        cases.append(_case_numbers(code or b""))
    return cases


def sequence_number(datasets, legacy, action, info, variant):
    """The CFG SequenceID of an action, info and variant, or None."""
    actions, infos = datasets.get("SequenceAction", {}), datasets.get("SequenceInfo", {})
    if action not in actions or info not in infos or not variant:
        return None
    if not actions[action]:
        position = list(infos).index(info)
        old = (legacy or [])[position:position + 1]
        if old and variant in old[0]:
            return old[0][variant]
    return (actions[action] << 16 | infos[info]) << 8 | variant


def _defaults(properties_root):
    for block in properties_root.iter("DefaultContainerValues"):
        found = block.find("GlobalConfig/SequenceEvents/ContainerValues")
        if found is not None:
            return found
    return ET.Element("ContainerValues")


def parse_events(config, properties_root, datasets, legacy):
    """``{event name: Event}`` of *config*, an asset's GlobalConfig element.

    *properties_root* (properties.xml) gives the values an entry leaves out.
    """
    defaults = _defaults(properties_root)
    item_tags = {tag: next((node.text for node in defaults.iterfind("Sequences//" + tag)), None)
                 for tag in ("ActionTag", "InfoTag", "Variant", "Probability")}
    default_tags = {tag: defaults.findtext("Default/" + tag)
                    for tag in ("ActionTag", "InfoTag", "Variant")}

    def number(node, fallback):
        def value(tag):
            own = node.findtext(tag) if node is not None else None
            return own if own else fallback[tag]
        return sequence_number(datasets, legacy, value("ActionTag"), value("InfoTag"),
                               int(value("Variant") or 0))

    events = {}
    for event in config.find("SequenceEvents") if config.find("SequenceEvents") is not None else ():
        choices = []
        for item in event.iterfind("Sequences/Item"):
            found = number(item.find("CFG_Sequence"), item_tags)
            weight = item.findtext("Probability") or item_tags["Probability"] or 0
            if found is not None:
                choices.append((found, float(weight)))
        events[event.tag] = Event(tuple(choices), number(event.find("Default"), default_tags))
    return events


def event_names(datasets):
    """The event names in the order the program numbers them."""
    return list(datasets.get("SequenceEvent", ()))
