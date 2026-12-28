"""What a game's assets.xml says about an object: its name, its description and
the lines a game's own rules make of its entry (asset_facts_117, _1800).

A value that an entry does not give comes from its BaseAssetGUID, then from its
template (templates.xml), then from the shipped defaults (properties.xml) of
the properties it has. What none of them gives is not shown.
"""
from __future__ import annotations

import html
import os
import pickle
import re
import xml.etree.ElementTree as ET
from typing import NamedTuple

import asset_entries
import asset_variations
import product_links

VERSION = 10        # of the kept file: count up when a rule or line changes
ASSET_NAME = "Asset name"
ICON = "Standard/IconFilename"
MOST_GUIDS = 3      # of the other assets with the same CFG
TEXT = re.compile(
    r"<(?:LineId|GUID)>(-?\d+)</(?:LineId|GUID)>\s*<Text>([^<]*)</Text>")
MARKUP = re.compile(r"<[^>]*>")


class Facts(NamedTuple):
    name: str
    description: str
    lines: tuple        # ((label, text), ...)
    entry: tuple = ()   # the same: how to find it in assets.xml
    variations: tuple = ()      # the CFGs it lists itself (asset_variations)
    links: tuple = ()           # the buildings its goods come from and go to (product_links)
    goods: tuple = ()   # ((label of a line, ((amount, name, icon file), ...)), ...)


PEOPLE = "people"       # in a book beside the guids: its lines are people_names.of


class Files(NamedTuple):
    """The bytes of one game's files."""
    assets: bytes
    templates: bytes
    properties: bytes
    texts: bytes


class Entry:
    """One asset with everything it inherits, the nearest first."""

    def __init__(self, guid, levels, defaults, name_of, text, template="",
                 region_names=None, entry_of=None, icon_of=None):
        self.guid = guid
        self.template = template
        self._levels = levels
        self._defaults = defaults
        self.name_of = name_of      # guid -> the name of that asset, "" without one
        self.text = text            # text id -> English text, "" without one
        self._entry_of = entry_of   # guid -> its Entry, None without one
        self._icon_of = icon_of     # guid -> the icon file of that asset, "" without one
        self._region_names = region_names or {}     # RegionID -> name

    def _all_levels(self, path):
        """With the defaults, when the object has the property *path* starts with."""
        owner = path.partition("/")[0]
        if any(level.find(owner) is not None for level in self._levels):
            return self._levels + self._defaults
        return []

    def own(self, path):
        """The text at *path* in the entry itself, "" without one."""
        return (self._levels[0].findtext(path) or "").strip() if self._levels else ""

    def own_texts(self, path, field):
        """The text of *field* in each <Item> at *path* of the entry itself."""
        node = self._levels[0].find(path) if self._levels else None
        return [(item.findtext(field) or "").strip()
                for item in (node.findall("Item") if node is not None else ())]

    def value(self, path):
        """The text at *path*, "" when no level gives one."""
        for level in self._all_levels(path):
            found = (level.findtext(path) or "").strip()
            if found:
                return found
        return ""

    def number(self, path):
        """The number at *path*, 0.0 when there is none."""
        return _number(self.value(path))

    def items(self, path):
        """``{field: value}`` of each <Item> of the list at *path*. A level that has
        the list, even an empty one, replaces what it inherits (117 0x1428681d0, 1800
        0x142051760); an item that names an InheritedIndex goes on from that item."""
        found = []
        for level in reversed(self._all_levels(path)):
            node = level.find(path)
            if node is not None:
                found = [_item(item, found) for item in node.findall("Item")]
        return found

    def linked(self, path):
        """The Entry that the number at *path* names, None without one."""
        return self._entry_of(self.value(path)) if self._entry_of else None

    def regions(self):
        """The names of the regions it belongs to."""
        found = (self._region_names.get(ident.strip(), "")
                 for ident in self.value("Building/AssociatedRegions").split(";"))
        return [name for name in dict.fromkeys(found) if name]

    def names(self, path, field):
        """The names of the assets that the list at *path* has in *field*."""
        found = (self.name_of(item.get(field, "")) for item in self.items(path))
        return ", ".join(dict.fromkeys(name for name in found if name))

    def amounts(self, path, field):
        """"20 Coins, 5 Bricks" of a list; what costs nothing is left out."""
        return in_words(self.goods(path, field))

    def goods(self, path, field):
        """``((amount, name, icon file), ...)`` of the same list."""
        found = []
        for item in self.items(path):
            guid, amount = item.get(field, ""), _number(item.get("Amount"))
            name = self.name_of(guid)
            if amount and name:
                found.append((shown(amount), name, self._icon_of(guid) if self._icon_of else ""))
        return tuple(found)


def in_words(goods):
    """"20 Coins, 5 Bricks" of what Entry.goods gives."""
    return ", ".join(f"{amount} {name}" for amount, name, _icon in goods)


def shown(number):
    return f"{number:,.10g}"


def _number(text):
    try:
        return float(text)
    except (TypeError, ValueError):
        return 0.0


def _item(item, inherited):
    index = item.findtext("VectorElement/InheritedIndex")
    known = {}
    if index is not None and int(index) < len(inherited):
        known = dict(inherited[int(index)])
    known.update((child.tag, child.text.strip()) for child in item
                 if child.text and child.text.strip())
    return known


class Reader:
    """All entries of one game. *rules* is that game's module: ``lines(entry)``
    and ``name(entry)``."""

    def __init__(self, files, rules):
        self._rules = rules
        self._assets = files.assets
        self._texts = {ident: _plain(text) for ident, text in
                       TEXT.findall(files.texts.decode("utf-8", "replace"))}
        self._places = self._places_of(files.assets)
        self._templates = {
            (node.findtext("Name") or "").strip(): node.find("Properties")
            for node in ET.fromstring(files.templates).iter("Template")
            if node.find("Properties") is not None}
        self._defaults = [node for group in ET.fromstring(files.properties).iter("Group")
                          for node in group.findall("DefaultValues")]
        self._names, self._icons, self._regions = {}, {}, {}
        self._regions = {
            entry.value("Region/RegionID"): self._name(entry.guid)
            for entry in map(self._entry, self.of_template(b"Region"))}

    @staticmethod
    def _places_of(assets):
        """guid -> (from, to) of its entry in the file."""
        return {str(guid): (start, end)
                for guid, start, end in asset_entries.places(assets)}

    def book(self):
        """``{guid: Facts}`` of every asset that names a CFG and says something.
        A skin says little itself: it has the lines of the building that lists it."""
        found, skins, works = {}, {}, {}
        for guid, (start, end) in self._places.items():
            if self._assets.find(b".cfg<", start, end) < 0:
                continue
            entry = self._entry(guid)
            facts = Facts(self._rules.name(entry),
                          self._text(entry.value("Standard/InfoDescription")),
                          _said(self._rules.lines(entry)),
                          _said((("GUID", guid), ("Template", entry.template),
                                 (ASSET_NAME, entry.own("Standard/Name")))),
                          asset_variations.files(entry), goods=self._goods(entry))
            found[guid] = facts
            if entry.items("FactoryBase/FactoryInputs") or entry.items(
                    "FactoryBase/FactoryOutputs"):
                works[guid] = product_links.works(entry, facts.name)
            for item in entry.items("Object/Skins/SkinList"):
                skins.setdefault(item.get("SkinAssetGuid"), facts)
        listed = self._listed()
        for guid in works:
            linked = product_links.of(guid, works, listed)
            for skin, building in skins.items():
                if building is found[guid]:
                    skins[skin] = building._replace(links=linked)
            found[guid] = found[guid]._replace(links=linked)
        for skin, building in skins.items():
            if skin in found and not found[skin].lines:
                own = found[skin]
                found[skin] = own._replace(
                    name=own.name or building.name,
                    description=own.description or building.description,
                    lines=_said((("Skin of", building.name),)) + building.lines,
                    links=building.links, goods=building.goods)
        return found

    def _goods(self, entry):
        """The amounts among the lines of *entry*, good by good."""
        found = ((label, entry.goods(*where)) for label, where in self._rules.GOODS.items())
        return tuple((label, goods) for label, goods in found if goods)

    def of_template(self, name):
        """The guids of the entries whose template is *name* (bytes)."""
        return self.having(b"<Template>" + name + b"</Template>")

    def _listed(self):
        """The buildings that a list of the game names (product_links.LISTS)."""
        return {found.decode() for name in product_links.LISTS
                for guid in self.of_template(name)
                for found in re.findall(rb"<Building>(\d+)</Building>", self.text_of(guid))}

    def having(self, text):
        """The guids of the entries that have *text* (bytes) in them."""
        return [guid for guid, (start, end) in self._places.items()
                if self._assets.find(text, start, end) >= 0]

    def text_of(self, guid):
        """The bytes of the entry *guid* itself, without what it inherits."""
        start, end = self._places[guid]
        return self._assets[start:end]

    def entry(self, guid):
        return self._entry(guid)

    def name_of(self, guid):
        return self._name(guid)

    def _entry(self, guid):
        first, levels, template, seen = guid, [], "", set()
        while guid in self._places and guid not in seen:
            seen.add(guid)
            start, end = self._places[guid]
            node = ET.fromstring(b"<Asset>" + self._assets[start:end] + b"</Asset>")
            values = node.find("Values")
            if values is not None:
                levels.append(values)
            template = template or (node.findtext("Template") or "").strip()
            guid = (node.findtext("BaseAssetGUID") or "").strip()
        if template in self._templates:
            levels.append(self._templates[template])
        return Entry(first, levels, self._defaults,
                     self._name, self._text, template, self._regions,
                     lambda other: self._entry(other) if other in self._places else None,
                     self._icon)

    def _text(self, ident):
        return self._texts.get(ident, "")

    def _name(self, guid):
        if guid not in self._names:
            self._names[guid] = (self._rules.name(self._entry(guid))
                                 if guid in self._places else "")
        return self._names[guid]

    def _icon(self, guid):
        if guid not in self._icons:
            self._icons[guid] = (self._entry(guid).value(ICON)
                                 if guid in self._places else "")
        return self._icons[guid]


def _said(lines):
    """The ``(label, text)`` *lines* that have a text."""
    return tuple((label, text) for label, text in lines if text)


def _plain(text):
    """*text* without its markup, on one line."""
    return " ".join(MARKUP.sub(" ", html.unescape(html.unescape(text))).split())


def kept(path, key, make):
    """The book kept at *path* for *key*, or a new one from *make*, kept there."""
    try:
        with open(path, "rb") as file:
            known, book = pickle.load(file)
        if known == (VERSION, key):
            return {guid: Facts(*facts) for guid, facts in book.items()}
    except (OSError, ValueError, TypeError, EOFError, pickle.UnpicklingError):
        pass
    book = make()
    if path:
        half = f"{path}.{os.getpid()}.part"
        try:
            with open(half, "wb") as file:
                pickle.dump(((VERSION, key), {guid: tuple(facts)
                                              for guid, facts in book.items()}), file)
            os.replace(half, path)
        except OSError:
            pass            # it is made again next time
    return book


def of_records(book, records, cfg=""):
    """The Facts of the asset that gives a CFG its name in the list: the first one
    with that CFG that says something, else the first; None without one. Its
    entry also tells which variation *cfg* is, and the GUIDs of the others."""
    known = {record["guid"]: book[record["guid"]] for record in records or ()
             if record.get("template") and record.get("guid") in book}
    if not known:
        return None
    chosen = next((guid for guid, facts in known.items() if facts.lines or facts.description),
                  next(iter(known)))
    others = [guid for guid in known if guid != chosen]
    more = len(others) - MOST_GUIDS
    text = ", ".join(others[:MOST_GUIDS]) + (f" and {more} more" if more > 0 else "")
    facts = known[chosen]
    return facts._replace(entry=facts.entry + asset_variations.lines(
        chosen, facts.variations, cfg) + (
        (("Same CFG", text, ", ".join(others)),) if others else ()))
