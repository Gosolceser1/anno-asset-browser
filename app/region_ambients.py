"""The ambient of an asset's region, read from the open game's own files.

* An asset names its regions in ``AssociatedRegions`` (assets.xml, else the asset
  it inherits from, else its template, else the default of the Building property
  in properties.xml).
* A MapTemplate names its ``TemplateRegion`` and its ``.a7t`` file, whose
  ``gamedata.data`` holds ``GlobalAmbientName``: the ambient that map starts with.
  A region's ambient is the one of its first map template in assets.xml.

An asset stands in one light, so two choices are the viewer's (the reason says so):
of several regions it takes the one the asset's path names, else the first
MapTemplate region; an asset without a region is placed by its path alone.
The names are the folders of the regions' own first map templates (``celtic``,
``dlc06``) and, in 117, their pieces on the world map (``token_albion``). The region named
most often wins, then the first; the file name counts only when no folder does.

Both games fill their own table; nothing here holds a region or ambient name.
"""
from __future__ import annotations

import re
import struct
from typing import NamedTuple

import anno_rda_extract as core

_GAMEDATA = "gamedata.data"
_AMBIENT = "GlobalAmbientName"
_VALUE_IDS = 0x8000             # record ids from here on are values, not nodes
_MAX_PARENTS = 32
_PIECE_GAME = "117"             # 1800's pieces are not named after their region
_REGIONS = re.compile(r"<AssociatedRegions>\s*([^<]*?)\s*</AssociatedRegions>")
_BUILDING = re.compile(r"<Building\s*/?>")
_TEMPLATE_REGION = re.compile(r"<TemplateRegion>\s*([^<]+?)\s*<")
_REGION_ID = re.compile(r"<RegionID>\s*([^<]+?)\s*<")
_SESSION_REGION = re.compile(r"<Session>\s*<Region>\s*(\d+)\s*<")
_MAP_PIECE = re.compile(r"<WorldMapAsset>[^<]*?([^<>/\\]+)\.cfg\s*<")
_TEMPLATE_FILE = re.compile(r"<TemplateFilename>\s*([^<]+?)\s*<")


class _Entry(NamedTuple):
    template: str
    base: int | None
    regions: str
    is_building: bool


class Regions:
    """Filled asset by asset in the pass over one game's assets.xml."""

    # All that add looks for (a session needs its map piece): without any it says nothing.
    tags = ("<AssociatedRegions>", "<Building", "<TemplateRegion>", "<RegionID>",
            "<WorldMapAsset>")

    def __init__(self, game):
        self._has_pieces = game == _PIECE_GAME
        self._assets, self._templates = {}, {}
        self._default = ""
        self._maps = {}         # region -> its map template files, in file order
        self._ids = {}          # GUID of a Region asset -> its RegionID
        self._pieces = []       # (GUID of a session's region, words of its map piece)
        self._ambients = {}     # region -> ambient name, "" when NOT FOUND

    def add(self, guid, template, base, block):
        self._assets[guid] = _entry(template, base, block)
        if template == "MapTemplate":
            region, path = _TEMPLATE_REGION.search(block), _TEMPLATE_FILE.search(block)
            if region and path:
                self._maps.setdefault(region.group(1), []).append(
                    path.group(1).replace("\\", "/").lower())
        elif template == "Region":
            name = _REGION_ID.search(block)
            if name:
                self._ids[guid] = name.group(1)
        elif self._has_pieces and template.startswith("Session"):
            region, piece = _SESSION_REGION.search(block), _MAP_PIECE.search(block)
            if region and piece:
                self._pieces.append((int(region.group(1)), {
                    word for word in piece.group(1).lower().split("_") if word.isalpha()}))

    def add_templates(self, blocks, properties):
        """*blocks*: ``(name, text)`` of templates.xml; *properties*: the text
        of properties.xml."""
        for name, block in blocks:
            self._templates[name] = _entry(name, None, block)
        default = _REGIONS.search(properties)
        self._default = default.group(1) if default else ""

    def of_asset(self, guid):
        """The regions asset *guid* belongs to, those with a map only."""
        template, is_building = "", False
        for _step in range(_MAX_PARENTS):
            asset = self._assets.get(guid)
            if asset is None:
                break
            if asset.regions:
                return self._split(asset.regions)
            template = template or asset.template
            is_building = is_building or asset.is_building
            guid = asset.base
        shared = self._templates.get(template)
        if shared and shared.regions:
            return self._split(shared.regions)
        return self._split(self._default) if is_building or shared and shared.is_building else []

    def choose(self, guids, path):
        """``(region, why)`` for the model *path* of the assets *guids*;
        region is "" when the game has no map template."""
        named = {region for guid in guids for region in self.of_asset(guid)}
        if len(named) == 1:
            return named.pop(), "the asset's only region"
        path_names = self._named_in(path)
        order = list(self._maps)
        among = [region for region in order if region in (named or path_names)] or order
        if not among:
            return "", "no map template with a region"
        region = max(among, key=lambda name: (path_names.get(name, (0, 0)), -order.index(name)))
        if named:
            return region, "one of the asset's regions (viewer's choice)"
        return region, ("no region in the data: by its path (INFERRED)" if path_names
                        else "no region in the data: the first map's (viewer's choice)")

    def ambient(self, region, read_bytes):
        """Name of the ambient the first readable map template of *region*
        starts with, "" when NOT FOUND."""
        if region not in self._ambients:
            names = (template_ambient(read_bytes(path), path) for path in self._maps.get(region, ()))
            self._ambients[region] = next((name for name in names if name), "")
        return self._ambients[region]

    def ambients(self, read_bytes):
        """``{region: ambient name}`` of every region with a map template."""
        return {region: self.ambient(region, read_bytes) for region in self._maps}

    def _split(self, text):
        return [name for part in text.split(";") if (name := part.strip()) in self._maps]

    def _named_in(self, path):
        """``{region: (how often the folders of *path* name it, -where first)}``;
        when none does, the same for the file name."""
        folders, _slash, name = path.lower().rpartition("/")
        owners = self._names()
        for parts in (folders.split("/"), [name.partition(".")[0]]):
            found = {}
            for depth, part in enumerate(parts):
                for word in {part, *part.split("_")} & owners.keys():
                    count, first = found.get(owners[word], (0, -depth))
                    found[owners[word]] = (count + 1, first)
            if found:
                return found
        return {}

    def _names(self):
        """``{name: region}``: the folders of a region's first map, unless a map
        of another region lies in one of that name, and the words of its
        session's world map piece that no other region's has."""
        folders = {region: {name for file in files for name in file.split("/")[:-1]}
                   for region, files in self._maps.items()}
        first = {region: set(files[0].split("/")[:-1]) for region, files in self._maps.items()}
        pieces = {}
        for guid, words in self._pieces:        # a region without an id keeps its GUID
            pieces.setdefault(self._ids.get(guid, guid), set()).update(words)
        return {name: region for own, everywhere in ((pieces, pieces), (first, folders))
                for region, names in own.items() if region in self._maps for name in names
                if sum(name in others for others in everywhere.values()) == 1}


def _entry(template, base, block):
    regions = _REGIONS.search(block)
    return _Entry(template, base, regions.group(1) if regions else "",
                  bool(_BUILDING.search(block)))


def template_ambient(data, path):
    """GlobalAmbientName of the map template archive *data*, "" when NOT FOUND."""
    if not data:
        return ""
    archive = core.Reader(data=data, name=path)
    entry = next((entry for entry in core.parse_rda(archive, path).entries.values()
                  if entry.path.lower().endswith(_GAMEDATA)), None)
    if entry is None:
        return ""
    document = core.entry_bytes(archive, entry)
    value = _first_value(document, _AMBIENT)
    return value.decode("utf-16-le", "replace").strip("\0").strip().lower()


def _first_value(document, name):
    """The first value *name* of a binary tag document, b"" without one.

    Version 3 (117): records ``u32 size, u32 id``, values padded to 8, the
    offset of the value names third from the end. Version 1 (1800): ``u16 id``,
    values with a 7-bit size, names as ``text 0, u16 id``. Id 0 closes a node.
    """
    newer = struct.unpack_from("<i", document, len(document) - 4)[0] == -3
    wanted = (_value_id_3 if newer else _value_id_1)(document, name.encode("ascii"))
    at = 0
    while wanted is not None and at + 8 <= len(document):
        if newer:
            size, number = struct.unpack_from("<II", document, at)
            at += 8
        else:
            number, = struct.unpack_from("<H", document, at)
            at += 2
            size = 0
            if number >= _VALUE_IDS:
                size, at = _seven_bit(document, at)
        if number == wanted:
            return document[at:at + size]
        at += (size + 7) & ~7 if newer else size
    return b""


def _seven_bit(document, at):
    size = shift = 0
    while True:
        byte = document[at]
        at += 1
        size |= (byte & 0x7F) << shift
        if byte < 0x80:
            return size, at
        shift += 7


def _value_id_1(document, name):
    names_at, = struct.unpack_from("<i", document, len(document) - 4)
    found = document.find(name + b"\0", names_at)
    return None if found < 0 else struct.unpack_from("<H", document, found + len(name) + 1)[0]


def _value_id_3(document, name):
    names_at, = struct.unpack_from("<i", document, len(document) - 12)
    count, = struct.unpack_from("<I", document, names_at)
    ids = struct.unpack_from(f"<{count}H", document, names_at + 4)
    names = document[names_at + 4 + 2 * count:-24].split(b"\0")[:count]
    return ids[names.index(name)] if name in names else None
