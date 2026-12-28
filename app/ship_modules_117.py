"""How Anno 117 puts a modular ship together from its asset.

The CFG such a ship or ship skin names (``ship_hull_slots_04.cfg``) is an
invisible hull. What is seen comes from assets.xml:

* ``ShipModuleOwner`` of the ship: its hull places, front to back, each with a
  dummy of the hull's ``.ifo`` (CfgDummyName) and the module kinds it takes;
  per module kind the dummy of the hull piece it stands on (CfgSlotDummy) and
  its crew or weapon (UnitElementPlacement): the unit element and its dummies.
  ship_placement_117 says which place each module stands on.
* ``ShipRenderConfiguration`` of the ship or of its skin: the CFG of every hull
  piece (Nose, Deck, Rear) and module, with other ones for some neighbours
  (ModuleTypeOverwrites) or places (HullTypeOverwrites).

PROVEN in Anno117.exe (analysed copy), sub_142e37270: the first place is the Nose,
the last the Rear, the rest Deck (0x142e37ac1). The first overwrite that names one
of the place's modules, or the place, wins (sub_142e486e0, sub_142e48830). Of
several CfgVariations the game draws one at random in a session; its caller without
a random source (0x140b58dc5) gets the first, as does the viewer. A unit element
stands on the dummy of that name of the hull piece, else of the module's own CFG
(0x142e381ec, 0x142e3828f), both measured from the module when it has a CFG.
AlwaysHide keeps it out of sight; AllowDynamicPlacement lets the dummy be missing.
INFERRED from its name: a ship starts with DefaultModuleCount modules of a kind.
NOT FOUND, noted: how the game draws one of a unit element's several Models
(RelativeWeight); the first is shown.

Each hull place names a bone of the hull (ShipBoneLink), which its pieces follow:
it breaks the ship in two when it sinks. In the hull's default clip these bones
stand still at its origin. That modules follow the bone of the place they stand
on is INFERRED.
"""
from __future__ import annotations

import xml.etree.ElementTree as ET
from typing import NamedTuple

import ifo_markers
import package_glb
import ship_placement_117
from turret_mounts import placement_block

GAME = "117"
NOSE, DECK, REAR = "Nose", "Deck", "Rear"
PLACES = "HullConfig/HullPlacements/Item"
_PARTS = {"render": "ShipRenderConfiguration", "owner": "ShipModuleOwner"}


class Piece(NamedTuple):
    cfg: str
    world: list
    place: str      # what it is and where it hangs, for the report
    bone: str = ""  # the hull's joint it follows
    steps: tuple = ()   # (world, placement block) of each dummy, hull to piece


def record(asset):
    """What an asset says of its ship (plain text), or None when it is neither a
    ship nor a skin of one. ``inherit`` adds what it takes from its base asset."""
    kept = {}
    for name, tag in _PARTS.items():
        node = asset.find(f"Values/{tag}")
        if node is not None:
            kept[name] = ET.tostring(node, encoding="unicode").strip()
    if not kept:
        return None
    kept["skins"] = tuple(node.text.strip() for node in asset.iter("SkinAssetGuid") if node.text)
    return kept


def element_models(asset):
    """The Visual/Models text of a unit element ("" when it leaves them to its
    base asset), None when *asset* is none."""
    if asset.find("Values/LinkedElement") is None:
        return None
    node = asset.find("Values/BaseElement/Visual/Models")
    return "" if node is None else ET.tostring(node, encoding="unicode").strip()


def element_cfgs(models, parents):
    """``{guid: (its CFGs)}`` of the unit elements *models* (``element_models`` by
    GUID), each with what it inherits along *parents*."""
    def whole(guid, below=()):
        if guid not in models or guid in below:
            return None
        text = models[guid]
        return _merged(whole(parents.get(guid), (*below, guid)),
                       ET.fromstring(text) if text else None)

    found = {}
    for guid in models:
        listed = whole(guid)
        found[guid] = () if listed is None else tuple(
            node.text.strip().replace("\\", "/") for node in listed.iter("ModelPath") if node.text)
    return found


def _is_list(node):
    return len(node) > 0 and all(child.tag == "Item" for child in node)


def _merged(base, own):
    """*own* completed by the values it leaves to *base*.

    A list replaces the base's: its items are new, or the base's item number
    InheritedIndex with changes (0x1428681d0, analysed exe).
    """
    if base is None or own is None:
        return base if own is None else own
    if not len(own):
        return own if (own.text or "").strip() or _is_list(base) else base
    found = ET.Element(own.tag)
    if _is_list(own):
        kept = base.findall("Item")
        for item in own:
            number = int(item.findtext("VectorElement/InheritedIndex") or -1)
            changes = ET.Element("Item")
            changes.extend(child for child in item if child.tag != "VectorElement")
            found.append(_merged(kept[number], changes) if 0 <= number < len(kept) else changes)
        return found
    own_parts = {child.tag: child for child in own}
    for child in base:
        found.append(_merged(child, own_parts.pop(child.tag, None)))
    found.extend(own_parts.values())
    return found


def inherit(records, parents):
    """``{guid: record}`` of *records* (``record`` by GUID), each with what it
    inherits along *parents* (GUID -> BaseAssetGUID). A ship without hull places
    (a prebuilt one, whole in its own CFG) is None."""
    found = {}

    def whole(guid, below=()):
        if guid not in records or guid in below:
            return None
        if guid not in found:
            own, base = records[guid], whole(parents.get(guid), (*below, guid)) or {}
            kept = {"skins": own["skins"] or base.get("skins", ())}
            for name in _PARTS:
                texts = (base.get(name), own.get(name))
                node = _merged(*(ET.fromstring(text) if text else None for text in texts))
                if node is not None and len(node):
                    kept[name] = ET.tostring(node, encoding="unicode")
            found[guid] = kept
        return found[guid]

    return {guid: kept if _can_be_built(kept) else None
            for guid, kept in ((guid, whole(guid)) for guid in records)}


def _can_be_built(kept):
    if "render" not in kept:
        return False
    return "owner" not in kept or ET.fromstring(kept["owner"]).find(PLACES) is not None


def ships(records):
    """The asset records among *records* that are ships, each once."""
    found = {}
    for entry in records or ():
        if entry.get("ship") and entry.get("guid"):
            found.setdefault(entry["guid"], entry)
    return list(found.values())


def owner_of(ship, among):
    """The record whose ShipModuleOwner *ship* is built by: its own, else that
    of the ship it is a skin of, else (a skin no ship lists) the first."""
    if ship["ship"].get("owner"):
        return ship
    owners = [entry for entry in among if entry["ship"].get("owner")]
    return next((entry for entry in owners if ship["guid"] in entry["ship"]["skins"]),
                owners[0] if owners else None)


def _words(node, tag):
    return {word for word in (node.findtext(tag) or "").split(";") if word}


def _first_cfg(node):
    found = node.findtext("CfgVariations/Item/CfgFile") if node is not None else None
    return found.strip().replace("\\", "/") if found and found.strip() else ""


def _chosen_cfg(node, overwrites, tag, wanted):
    """The CFG of *node*, or of its first overwrite whose *tag* names one of *wanted*."""
    if node is None:
        return ""
    for item in node.findall(f"{overwrites}/Item"):
        if _words(item, tag) & wanted:
            return _first_cfg(item)
    return _first_cfg(node)


def _hull_type(index, count):
    return NOSE if index == 0 else REAR if index == count - 1 else DECK


class _Module(NamedTuple):
    kind: str
    dummy: str
    places: tuple
    default: int
    element: str        # GUID of the unit element that mans it
    stands: tuple       # (dummy, may be missing) of each one in sight


def _is_on(node, tag):
    return (node.findtext(tag) or "0") != "0"


def _modules(owner):
    found = []
    for node in owner.findall("ShipModulesConfig/*"):
        places = tuple(int(item.findtext("AtHullIndex") or 0)
                       for item in node.findall("PreplacedVisualModules/Item"))
        units = "UnitElementPlacement/LinkedUnit"
        found.append(_Module(
            node.tag, (node.findtext("CfgPlacement/CfgSlotDummy") or "").strip(),
            places, int(node.findtext("DefaultModuleCount") or 0),
            (node.findtext(f"{units}Element") or "").strip(),
            tuple((item.findtext("UnitDummy").strip(), _is_on(item, "AllowDynamicPlacement"))
                  for item in node.findall(f"{units}Dummies/Item")
                  if item.findtext("UnitDummy") and not _is_on(item, "AlwaysHide"))))
    return found


class _Dummies:
    """The dummies of the ``.ifo`` files beside the CFGs, by name."""

    def __init__(self, read_ifo):
        self._read, self._kept = read_ifo, {}

    def block(self, cfg, name):
        """The placement block of the dummy *name* of *cfg*, or None."""
        if cfg not in self._kept:
            text = self._read(cfg)
            boxes = ifo_markers.parse_ifo(text)["boxes"] if text else ()
            self._kept[cfg] = {box["name"]: box for box in boxes if box["kind"] == "Dummy"}
        box = self._kept[cfg].get(name)
        return placement_block(box) if box else None


class _Builder:
    """Puts the pieces of one ship together, noting what is left out."""

    def __init__(self, elements, read_ifo):
        self.elements, self.dummies = elements, _Dummies(read_ifo)
        self.pieces, self.notes = [], []

    def _add(self, cfg, base, block, label):
        """Hang *cfg* on *base* (a Piece) by the placement *block* of its dummy."""
        world = package_glb.mul_mat4(base.world, package_glb.orient_matrix(block))
        self.pieces.append(Piece(cfg, world, label, base.bone, (*base.steps, (world, block))))
        return self.pieces[-1]

    def hull(self, cfg, hull_cfg, name, hull_type, bone):
        block = self.dummies.block(hull_cfg, name)
        if not cfg or block is None:
            self.notes.append(f"{hull_type} at {name}: " + ("no dummy" if cfg else "no CFG"))
            return None
        return self._add(cfg, Piece(hull_cfg, package_glb.IDENTITY, "", bone), block,
                         f"{hull_type} at {name}")

    def module(self, module, cfg, hull, name):
        """*module* on the piece *hull* at the place *name*, with its crew. Some
        have a CFG of their own, some are only the unit element."""
        base = hull
        if cfg:
            slot = self.dummies.block(hull.cfg, module.dummy)
            if slot is None:
                self.notes.append(f"{module.kind} at {name}: no dummy {module.dummy}")
                return
            base = self._add(cfg, hull, slot, f"{module.kind} at {name}, {module.dummy}")
        before_crew = len(self.pieces)
        self._crew(module, hull, base, name)
        if not cfg and len(self.pieces) == before_crew:
            self.notes.append(f"{module.kind} at {name}: no CFG")

    def _crew(self, module, hull, base, name):
        if module.element in ("", "0"):
            return
        cfgs = self.elements.get(module.element)
        if not cfgs:
            self.notes.append(f"{module.kind} at {name}: no model for unit {module.element}")
            return
        if len(cfgs) > 1:
            self.notes.append(f"{module.kind} at {name}: the first of {len(cfgs)} unit models")
        for dummy, may_miss in module.stands:
            block = self.dummies.block(hull.cfg, dummy) or self.dummies.block(base.cfg, dummy)
            if block:
                self._add(cfgs[0], base, block, f"{module.kind} unit at {name}, {dummy}")
            elif not may_miss:
                self.notes.append(f"{module.kind} unit at {name}: no dummy {dummy}")


def assemble(hull_cfg, ship, among, read_ifo, properties_xml):
    """``(pieces, notes)`` of *ship*, one of the ship records *among* those of
    *hull_cfg*. ``read_ifo(cfg)`` gives the text of the .ifo beside a CFG,
    *properties_xml* is the game's; a note names each part left out and why."""
    built_by = owner_of(ship, among)
    if built_by is None:
        return [], ["no ship of this hull has a ShipModuleOwner"]
    kept = built_by["ship"]
    owner = ET.fromstring(kept["owner"])
    look = ET.fromstring(ship["ship"]["render"]).find("Variations/Item")
    if look is None:
        return [], ["its ShipRenderConfiguration is empty"]
    places, modules = owner.findall(PLACES), _modules(owner)
    standing, notes = [()] * len(places), ["modules: the game's placement rules are NOT FOUND"]
    if kept.get("rules") and properties_xml:
        standing, notes = ship_placement_117.place(
            [_words(place, "SupportsModuleSlots") for place in places],
            [(module.kind, module.places, module.default) for module in modules],
            ship_placement_117.rules(kept["rules"], properties_xml))
    by_kind = {module.kind: module for module in modules}
    build = _Builder(kept.get("elements", {}), read_ifo)
    for index, (place, kinds) in enumerate(zip(places, standing)):
        name = (place.findtext("CfgDummyName") or "").strip()
        hull_type = _hull_type(index, len(places))
        hull = build.hull(
            _chosen_cfg(look.find(f"HullConfig/HullPlacements/{hull_type}"),
                        "ModuleTypeOverwrites", "RequiredModuleType", set(kinds)),
            hull_cfg, name, hull_type, (place.findtext("ShipBoneLink") or "").strip())
        for kind in kinds if hull else ():
            cfg = _chosen_cfg(look.find(f"ModuleConfig/ModulesPlacement/{kind}"),
                              "HullTypeOverwrites", "ForHullTypes", {hull_type})
            build.module(by_kind[kind], cfg, hull, name)
    return build.pieces, build.notes + notes


def bone_chain(piece, hosts, joint_names):
    """The rig links (package_glb.apply_package_rig) that hang *piece* on its
    bone, () when none of *hosts* has it. *hosts* are the ``(ModelID, placement)``
    of the hull's models, ``joint_names(placement)`` their joints."""
    for model, placement in hosts if piece.bone else ():
        if piece.bone in joint_names(placement):
            link = package_glb.BoneLink(model=model, hash=package_glb.bone_hash(piece.bone))
            return ({"kind": "bone", "host_model": model, "host": placement, "link": link,
                     "parent": list(package_glb.IDENTITY)},
                    *({"kind": "steps", "world": world, "configs": [block]}
                      for world, block in piece.steps))
    return ()


def carrier(chain, bone):
    """The joint a piece's lights and effects move with (scene_markers), or None:
    "carrier" keeps them in place while the hull has no moving joints."""
    return {"placement": chain[0]["host"], "name": bone, "carrier": True} if chain else None
