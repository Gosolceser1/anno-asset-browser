"""Which hull place of an Anno 117 modular ship each of its modules stands on.

PROVEN in Anno117.exe (analysed copy), sub_142e36380:

* The module kinds are taken by PlacementPriority, highest first (sort
  sub_142e591e0); equal ones keep their order.
* A kind may use the places whose SupportsModuleSlots names it and that hold
  nothing yet but modules of OccupyAll kinds. An OccupyAll kind ignores what is
  there (0x142e3670b, 0x142e3678b).
* PreplacedVisualModules goes on each AtHullIndex that is such a place
  (0x142e367f0). The ship's modules follow on the same places, all or none:
  with fewer places than modules the kind is left out (0x142e368c9).
* FrontBackAlternating: first place, last, second, last but one (0x142e36d90).
  CenterDistributed: the middle, then the middle of each half (sub_142e86e80).
  OccupyAll: its one module on every place (0x142e369a4).

The priorities and types are data: ShipModuleConfig/ModulePlacement of assets.xml,
with the type properties.xml gives a kind that names none. The kinds' order is the
exe's name table (0x14566e2d0), which the lists in assets.xml follow.
"""
from __future__ import annotations

import xml.etree.ElementTree as ET
from typing import NamedTuple

PROPERTIES_PATH = "data/base/config/export/properties.xml"
_PLACEMENT = "ShipModuleConfig/ModulePlacement"


class Rule(NamedTuple):
    priority: int
    type: str


def rules_text(asset):
    """The ModulePlacement of the asset that holds the game's rules, else ""."""
    node = asset.find(f"Values/{_PLACEMENT}")
    return "" if node is None else ET.tostring(node, encoding="unicode").strip()


def rules(text, properties_xml):
    """``{module kind: Rule}`` of ``rules_text``; "" holds the default rule."""
    default = ET.fromstring(properties_xml).findtext(f".//DefaultContainerValues/{_PLACEMENT}"
                                                     "/PlacementType")
    found = {"": Rule(0, default)}
    for node in ET.fromstring(text):
        found[node.tag] = Rule(int(node.findtext("PlacementPriority") or 0),
                               node.findtext("PlacementType") or default)
    return found


def _front_back(places, count):
    return [places[turn // 2] if turn % 2 == 0 else places[-1 - turn // 2]
            for turn in range(count)]


def _centered(places, count):
    if not places or not count:
        return []
    half, odd = divmod(len(places), 2)
    if count == 1:
        return [places[half if odd or not half else half - 1]]
    middle = [places[half]] if odd and count % 2 else []
    count -= len(middle)
    return (middle + _centered(places[:half], (count + 1) // 2)
            + _centered(places[half + odd:], count // 2))


def _all(places, count):
    return places if count == 1 else []


_SPREAD = {"FrontBackAlternating": _front_back, "CenterDistributed": _centered, "OccupyAll": _all}


def place(takes, modules, rule_of):
    """``(kinds on each place, notes)``. *takes* is the set of kinds each hull
    place supports, front to back; *modules* are ``(kind, places it always shows
    at, how many the ship has)``; *rule_of* comes from ``rules``."""
    standing, notes = [[] for _place in takes], []

    def rule(kind):
        return rule_of.get(kind, rule_of[""])

    def is_free(index):
        return all(rule(kind).type == "OccupyAll" for kind in standing[index])

    for kind, shown_at, count in sorted(modules, key=lambda module: -rule(module[0]).priority):
        spread = rule(kind).type
        free = [index for index, kinds in enumerate(takes)
                if kind in kinds and (spread == "OccupyAll" or is_free(index))]
        chosen = [index for index in shown_at if index in free]
        if count > len(free):
            notes.append(f"{kind}: {count} by default, room for {len(free)}")
        elif count and spread not in _SPREAD:
            notes.append(f"{kind}: PlacementType {spread} NOT FOUND")
        elif count:
            chosen += _SPREAD[spread](free, count)
        # Shown there anyway and carried too: the same file twice in one spot.
        for index in dict.fromkeys(chosen):
            standing[index].append(kind)
    return standing, notes
