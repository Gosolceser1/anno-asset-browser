"""Read Wwise sound banks (``.bnk``) and resolve what an event plays.

Two bank generator versions are read; field lists follow the wwiser parser
(``wwiser/parser/wparser.py`` and ``wdefs.py``, read 2026-12-12):

* 0x87 (135, Wwise 2019.2), every media-carrying Anno 1800 bank. Each
  object is read whole and must consume exactly its declared size, so a
  wrong field width shows up as a size mismatch instead of a silent misread.
* 0xAC (172, Wwise 2025.1.3), every Anno 117 bank. Only the head of a node
  is read forward (source, FX list, metadata count, bus, parent, the
  property bundles); the container fields are read backward from the child
  list, which is found by matching the children that name the container as
  their parent (anno-editor ``formats/src/audio.rs``). ``link_v172`` does
  that once every bank is loaded, because parents and children can sit in
  different banks.

Property ids differ per version (wwiser ``AkPropID_128`` for 135,
``AkPropID_168`` for 172); ``PROP_IDS`` maps them to the names used here.

Bank layout: flat ``tag[4] + u32 size + payload`` chunks; ``BKHD`` (u32
version, u32 bank id), ``DIDX`` (12-byte records: media id, offset into the
``DATA`` payload, size), ``DATA``, ``HIRC`` (u32 count, then per object u8
type, u32 size, payload starting with u32 id).
"""
from __future__ import annotations

import math
import struct

from dataclasses import replace

import wwise_curves

BANK_V135 = 0x87
BANK_V172 = 0xAC
SUPPORTED_BANK_VERSIONS = (BANK_V135, BANK_V172)

HIRC_SOUND = 0x02
HIRC_ACTION = 0x03
HIRC_EVENT = 0x04
HIRC_RANSEQ = 0x05
HIRC_SWITCH = 0x06
HIRC_ACTOR_MIXER = 0x07
HIRC_BUS = 0x08
HIRC_LAYER = 0x09

ACTION_PLAY = 0x0400
# v135 raw ids (AkPropID_128), kept for building test banks.
PROP_LOOP = 0x3A                # "Loop": 0 infinite, 1 once, N times (int)
PROP_INITIAL_DELAY = 0x3B       # seconds (float)
PROP_VOLUME = 0x00              # dB (float)
PROP_DELAY_TIME = 0x0F          # a Play action's delay, ms (int)

# Raw property id -> name, per bank version. Integer-valued ids are listed
# in INT_PROPS: their 4 bytes are a count, ms or an object id, not a float.
PROP_IDS = {
    BANK_V135: {0x00: "volume", 0x3A: "loop", 0x3B: "initial_delay",
                0x0F: "delay_ms", 0x10: "transition_ms", 0x11: "probability",
                0x02: "pitch", 0x05: "bus_volume", 0x06: "makeup_gain",
                0x18: "output_bus_volume"},
    BANK_V172: {0x00: "volume", 0x4A: "loop", 0x24: "initial_delay",
                0x3A: "delay_ms", 0x3B: "transition_ms", 0x3C: "probability",
                0x01: "pitch", 0x05: "makeup_gain", 0x0D: "output_bus_volume"},
}
INT_PROPS = {
    BANK_V135: frozenset({0x3A, 0x0F, 0x10, 0x38, 0x39, 0x46}),
    BANK_V172: frozenset({0x4A, 0x3A, 0x3B, 0x35, 0x49, 0x4B}),
}

PLUGIN_SILENCE = 0x00650002    # Wwise Silence source: no media, a duration

STREAM_IN_BANK = 0
STREAM_PREFETCH = 1
STREAM_FILE = 2


class BankError(Exception):
    """A bank that cannot be read with its version's layout."""


class Reader:
    __slots__ = ("data", "pos", "end")

    def __init__(self, data, pos=0, end=None):
        self.data = data
        self.pos = pos
        self.end = len(data) if end is None else end

    def take(self, fmt):
        fmt = "<" + fmt
        size = struct.calcsize(fmt)
        if self.pos + size > self.end:
            raise BankError(f"read past object end at 0x{self.pos:X}")
        values = struct.unpack_from(fmt, self.data, self.pos)
        self.pos += size
        return values if len(values) > 1 else values[0]

    def var(self):
        """wwiser ``var``: big-endian groups of 7 bits, 0x80 = more."""
        value = 0
        for _ in range(10):
            byte = self.take("B")
            value = (value << 7) | (byte & 0x7F)
            if not byte & 0x80:
                return value
        raise BankError("var-int longer than 10 bytes")

    def skip(self, count):
        if count < 0 or self.pos + count > self.end:
            raise BankError(f"skip of {count} past object end at 0x{self.pos:X}")
        self.pos += count


class Bank:
    """One parsed bank: media index and the HIRC objects we interpret."""

    def __init__(self, data, name=""):
        self.name = name
        self.data = data
        self.version = None
        self.bank_id = None
        self.media = {}          # media id -> (absolute offset, size)
        self.objects = {}        # object id -> parsed dict
        self.object_types = {}   # object id -> HIRC type
        self.skipped_types = {}  # HIRC type -> count, types we do not interpret
        self.hirc_error = ""     # why the object graph was not read (media still is)
        data_start = None
        didx = []
        hirc = None
        offset = 0
        while offset + 8 <= len(data):
            tag = data[offset:offset + 4]
            size = struct.unpack_from("<I", data, offset + 4)[0]
            body = offset + 8
            if body + size > len(data):
                raise BankError(f"{name}: chunk {tag!r} runs past the file")
            if tag == b"BKHD":
                self.version, self.bank_id = struct.unpack_from("<II", data, body)
            elif tag == b"DIDX":
                didx = [struct.unpack_from("<III", data, body + i)
                        for i in range(0, size - size % 12, 12)]
            elif tag == b"DATA":
                data_start = body
            elif tag == b"HIRC":
                hirc = (body, size)
            offset = body + size
        if data_start is not None:
            self.media = {mid: (data_start + off, length) for mid, off, length in didx}
        if hirc is not None:
            if self.version == BANK_V135:
                self._read_hirc(*hirc)
            elif self.version == BANK_V172:
                self._read_hirc_v172(*hirc)
            else:
                self.hirc_error = f"bank version 0x{self.version:X} has no HIRC layout here"

    def media_bytes(self, media_id):
        found = self.media.get(media_id)
        if found is None:
            return None
        start, size = found
        return self.data[start:start + size]

    def _read_hirc(self, body, size):
        count = struct.unpack_from("<I", self.data, body)[0]
        offset = body + 4
        stop = body + size
        for _ in range(count):
            if offset + 5 > stop:
                raise BankError(f"{self.name}: HIRC ends early")
            kind, length = struct.unpack_from("<BI", self.data, offset)
            start = offset + 5
            end = start + length
            reader = Reader(self.data, start, end)
            object_id = reader.take("I")
            parser = _PARSERS.get(kind)
            self.object_types[object_id] = kind
            if parser is None:
                self.skipped_types[kind] = self.skipped_types.get(kind, 0) + 1
            else:
                parsed = parser(reader)
                if reader.pos != end:
                    raise BankError(
                        f"{self.name}: HIRC type {kind} object {object_id} read "
                        f"{reader.pos - start} of {length} bytes")
                parsed["type"] = kind
                parsed["id"] = object_id
                _name_props(parsed, BANK_V135)
                self.objects[object_id] = parsed
            offset = end

    def _read_hirc_v172(self, body, size):
        """Object heads only; link_v172 fills in the container fields."""
        count = struct.unpack_from("<I", self.data, body)[0]
        offset = body + 4
        stop = body + size
        for _ in range(count):
            if offset + 5 > stop:
                raise BankError(f"{self.name}: HIRC ends early")
            kind, length = struct.unpack_from("<BI", self.data, offset)
            start = offset + 5
            end = start + length
            reader = Reader(self.data, start, end)
            object_id = reader.take("I")
            parser = _PARSERS_V172.get(kind)
            self.object_types[object_id] = kind
            if parser is None:
                self.skipped_types[kind] = self.skipped_types.get(kind, 0) + 1
            else:
                parsed = parser(reader)
                parsed["type"] = kind
                parsed["id"] = object_id
                parsed["body"] = (start, end)
                _name_props(parsed, BANK_V172)
                self.objects[object_id] = parsed
            offset = end


# ------------------------------------------------------------- HIRC objects
def _prop_bundle(reader):
    """Raw ids -> raw u32 values; _name_props decodes them per version."""
    count = reader.take("B")
    ids = [reader.take("B") for _ in range(count)]
    return dict(zip(ids, (reader.take("I") for _ in range(count))))


def _name_props(node, version):
    """Replace the raw property bundles with named, decoded values.

    Ids this module does not use keep their raw id as the key.
    """
    names = PROP_IDS[version]
    ints = INT_PROPS[version]
    props = {}
    for prop, raw in node.get("props", {}).items():
        value = raw if prop in ints else struct.unpack("<f", struct.pack("<I", raw))[0]
        props[names.get(prop, prop)] = value
    node["props"] = props
    ranged = {}
    for prop, raw in node.get("ranged", {}).items():
        ranged[names.get(prop, prop)] = struct.unpack("<ii" if prop in ints else "<ff", raw)
    if "ranged" in node:
        node["ranged"] = ranged


def _ranged_bundle(reader):
    """Raw ids -> the 8 raw bytes of (low, high); _name_props decodes them."""
    count = reader.take("B")
    ids = [reader.take("B") for _ in range(count)]
    return {prop: struct.pack("<II", *reader.take("II")) for prop in ids}


def _rtpc_list(reader):
    """InitialRTPC: the node's game parameter curves (wwise_curves.Curve)."""
    curves = []
    for _ in range(reader.take("H")):
        parameter, _type, _accumulate = reader.take("IBB")
        prop = reader.var()
        _curve_id, scaling = reader.take("IB")
        points = tuple(reader.take("ffI") for _ in range(reader.take("H")))
        curves.append(wwise_curves.Curve(parameter, prop, scaling, points))
    return curves


def _node_base(reader):
    """NodeBaseParams (v135); returns the props and the parent id."""
    reader.take("B")                         # bIsOverrideParentFX
    fx_count = reader.take("B")
    if fx_count:
        reader.take("B")                     # bitsFXBypass
        reader.skip(7 * fx_count)            # index u8, fx id u32, shareset u8, rendered u8
    reader.take("B")                         # bOverrideAttachmentParams
    bus, parent = reader.take("II")          # OverrideBusId, DirectParentID
    reader.take("B")                         # priority / MIDI bits
    props = _prop_bundle(reader)
    ranged = _ranged_bundle(reader)
    _skip_positioning(reader)
    for _ in range(reader.var()):            # state props
        reader.var()
        reader.take("BB")
    for _ in range(reader.var()):            # state groups
        reader.take("IB")
        reader.skip(8 * reader.var())
    return {"props": props, "ranged": ranged, "parent": parent, "bus": bus,
            "curves": _rtpc_list(reader)}


def _skip_positioning(reader):
    """PositioningParams, AuxParams and AdvSettingsParams (v135 and v172)."""
    positioning = reader.take("B")
    if positioning & 1 and positioning & 2:
        reader.take("B")                     # uBits3d
        if (positioning >> 5) & 3:
            reader.take("Bi")                # path mode, transition time
            reader.skip(16 * reader.take("I"))
            items = reader.take("I")
            reader.skip(8 * items)
            reader.skip(12 * items)
    aux = reader.take("B")
    if aux & 8:
        reader.skip(16)
    reader.take("I")                         # reflections aux bus (v > 134)
    reader.skip(6)                           # AdvSettingsParams


def _children(reader):
    return [reader.take("I") for _ in range(reader.take("I"))]


def _parse_sound(reader):
    plugin, stream_type, source_id, media_size, _bits = reader.take("IBIIB")
    silence = None
    if plugin and plugin & 0x0F == 2:
        size = reader.take("I")
        start = reader.pos
        if plugin == PLUGIN_SILENCE and size >= 4:
            silence = reader.take("f")       # fDuration (s); wwiser wparser_plg
        reader.pos = start
        reader.skip(size)
    node = _node_base(reader)
    node.update(plugin=plugin, stream_type=stream_type, source_id=source_id,
                media_size=media_size, silence=silence)
    return node


def _parse_bus(reader):
    """A mixing bus (v135): its parent bus and property bundle.

    CAkBus: u32 OverrideBusId (the parent bus), a u32 device shareset only
    on a root bus (parent 0), then the AkPropID_128 bundle (wwiser
    CAkBus; holds for all 216 buses of the 1800 Init bank). The rest
    (positioning, effects, ducking, HDR) is not needed.
    """
    parent_bus = reader.take("I")
    if parent_bus == 0:
        reader.take("I")                     # idDeviceShareset
    props = _prop_bundle(reader)
    reader.pos = reader.end
    return {"parent_bus": parent_bus, "props": props}


def _parse_action(reader):
    action_type, target, _is_bus = reader.take("HIB")
    props = _prop_bundle(reader)
    ranged = _ranged_bundle(reader)
    reader.pos = reader.end                  # class-specific tail: not needed
    return {"action_type": action_type, "target": target, "props": props,
            "ranged": ranged}


def _parse_event(reader):
    return {"actions": [reader.take("I") for _ in range(reader.var())]}


def _parse_ranseq(reader):
    node = _node_base(reader)
    loop, loop_min, loop_max = reader.take("Hhh")
    transition, trans_min, trans_max = reader.take("fff")
    avoid_repeat, transition_mode, random_mode, mode, bits = reader.take("HBBBB")
    children = _children(reader)
    playlist = [reader.take("Ii") for _ in range(reader.take("H"))]
    node.update(loop=loop, loop_mod=(loop_min, loop_max), transition=transition,
                transition_mod=(trans_min, trans_max), avoid_repeat=avoid_repeat,
                transition_mode=transition_mode, random_mode=random_mode, mode=mode,
                flags=bits, continuous=bool(bits & 8), children=children, playlist=playlist)
    return node


def _parse_switch(reader):
    node = _node_base(reader)
    _group_type, group, default_switch, _validation = reader.take("BIIB")
    children = _children(reader)
    switches = {}
    for _ in range(reader.take("I")):
        switch_id = reader.take("I")
        switches[switch_id] = [reader.take("I") for _ in range(reader.take("I"))]
    reader.skip(14 * reader.take("I"))
    node.update(group=group, default_switch=default_switch, children=children,
                switches=switches)
    return node


def _parse_actor_mixer(reader):
    node = _node_base(reader)
    node.update(children=_children(reader))
    return node


def _parse_layer(reader):
    return _layers(reader, _node_base(reader), _rtpc_list)


def _layers(reader, node, rtpc_list):
    """The body of a blend container. A layer's curves act on the children it
    lists; its crossfade too."""
    children = _children(reader)
    child_curves = {}
    for _ in range(reader.take("I")):
        reader.take("I")
        curves = rtpc_list(reader)
        fade_parameter, _type = reader.take("IB")
        for _ in range(reader.take("I")):
            child = reader.take("I")
            points = tuple(reader.take("ffI") for _ in range(reader.take("I")))
            own = child_curves.setdefault(child, [])
            own.extend(curves)
            if points:
                own.append(wwise_curves.Curve(fade_parameter, LAYER_FADE, 0, points))
    reader.take("B")
    node.update(children=children, child_curves=child_curves)
    return node


LAYER_FADE = -1          # Curve.prop of a layer's crossfade: a linear gain


# ---------------------------------------------------- v172 (Anno 117) heads
V172_SOURCE_BYTES = 18   # plugin u32, stream u8, media u32, cache u32, size u32, bits u8


def _node_head_v172(reader):
    """NodeBaseParams (wwiser, v > 136); returns the props, the parent id and
    the game parameter curves.

    PROVEN by length: with this layout all 111,722 sounds and containers of
    117's six banks end on their last byte.
    """
    reader.take("B")                         # bIsOverrideParentFX
    fx_count = reader.take("B")
    if fx_count:
        reader.take("B")                     # bitsFXBypass
        reader.skip(6 * fx_count)            # index u8, fx id u32, shareset u8
    reader.take("B")                         # bOverrideParentMetadata
    if reader.take("B"):                     # metadata count: 0 in every 117 node
        raise BankError("node with metadata entries: their size is not known")
    _bus, parent = reader.take("II")
    reader.take("B")                         # priority / MIDI bits
    props = _prop_bundle(reader)
    ranged = _ranged_bundle(reader)
    _skip_positioning(reader)
    for _ in range(reader.var()):            # state props
        reader.var()
        reader.take("BB")
    for _ in range(reader.var()):            # state groups: two ids, the sync type
        reader.take("IIB")
        for _ in range(reader.var()):
            reader.take("I")
            reader.skip(6 * reader.take("H"))   # property u16, value f32
    return {"props": props, "ranged": ranged, "parent": parent,
            "curves": _rtpc_list_v172(reader)}


# Curve property ids of v172 as the ones wwise_curves follows. Volume and pitch
# (in cents) keep their ids from the property bundles; 0x37 is the
# transition time: 0x1450070e0 (Anno117.exe) adds its curve in seconds * 1000.
_CURVES_V172 = {0x00: wwise_curves.VOLUME, 0x01: wwise_curves.PITCH,
                0x37: wwise_curves.TRANSITION}


def _rtpc_list_v172(reader):
    return [replace(curve, prop=_CURVES_V172.get(curve.prop, wwise_curves.NOT_FOLLOWED))
            for curve in _rtpc_list(reader)]


def _parse_layer_v172(reader):
    return _layers(reader, _node_head_v172(reader), _rtpc_list_v172)


def _parse_sound_v172(reader):
    plugin, stream_type, source_id, _cache_id, media_size, bits = reader.take("IBIIIB")
    silence = None
    if plugin and plugin & 0x0F == 2:
        size = reader.take("I")
        start = reader.pos
        if plugin == PLUGIN_SILENCE and size >= 4:
            silence = reader.take("f")
        reader.pos = start
        reader.skip(size)
    node = _node_head_v172(reader)
    node.update(plugin=plugin, stream_type=stream_type, source_id=source_id,
                media_size=media_size, silence=silence, language=bool(bits & 1))
    return node


def _parse_container_v172(reader):
    return _node_head_v172(reader)


def _parse_action_v172(reader):
    action_type, target, _is_bus = reader.take("HIB")
    props = _prop_bundle(reader)
    ranged = _ranged_bundle(reader)
    return {"action_type": action_type, "target": target, "props": props,
            "ranged": ranged}


def _parse_event_v172(reader):
    reader.skip(7)        # zero in all but 21 of 117's 16,446 events (anno-editor)
    return {"actions": [reader.take("I") for _ in range(reader.var())]}


_PARSERS_V172 = {
    HIRC_SOUND: _parse_sound_v172,
    HIRC_ACTION: _parse_action_v172,
    HIRC_EVENT: _parse_event_v172,
    HIRC_RANSEQ: _parse_container_v172,
    HIRC_SWITCH: _parse_container_v172,
    HIRC_ACTOR_MIXER: _parse_container_v172,
    HIRC_LAYER: _parse_layer_v172,
}


def link_v172(banks):
    """Give the v172 containers of *banks* their children and fields.

    A container's children are the objects whose DirectParentID names it,
    across all *banks* (a later bank's copy of an id wins, as in
    event_playback). The child list in the container's body must hold
    exactly those ids; that fixes where it starts, and the fields before
    and after it are read from there (wwiser CAkRanSeqCntr / CAkSwitchCntr
    order). Returns ``{"linked": n, "unlinked": [container ids]}``; an
    unlinked random/sequence container plays its children at random, an
    unlinked switch picks none (event_playback notes it).
    """
    objects, owner = {}, {}
    for bank in banks:
        if bank.version != BANK_V172:
            continue
        for object_id, node in bank.objects.items():
            objects[object_id] = node
            owner[object_id] = bank
    children = {}
    for object_id, node in objects.items():
        parent = node.get("parent")
        if parent in objects:
            children.setdefault(parent, []).append(object_id)
    linked, unlinked = 0, []
    for object_id, node in objects.items():
        kind = node["type"]
        if kind not in (HIRC_RANSEQ, HIRC_SWITCH, HIRC_LAYER, HIRC_ACTOR_MIXER):
            continue
        own = children.get(object_id, [])
        start, end = node["body"]
        body = owner[object_id].data[start:end]
        if kind == HIRC_RANSEQ:
            fields = _ranseq_tail(body, own)
        elif kind == HIRC_SWITCH:
            fields = _switch_tail(body, own)
        else:
            fields = {"children": list(own)}
        if fields is None:
            unlinked.append(object_id)
            fields = _unlinked_fields(kind, own)
        else:
            linked += 1
        node.update(fields)
    return {"linked": linked, "unlinked": unlinked}


def _list_at(body, at, count):
    return list(struct.unpack_from(f"<{count}I", body, at + 4))


def _ranseq_tail(body, own):
    """Fields of a random/sequence container, read back from its playlist:
    ..., u16 loop x3, f32 transition x3, u16 avoid repeat, u8 transition
    mode, u8 random mode, u8 mode, u8 flags, u32 child count + ids, u16
    playlist count + (u32 id, s32 weight)."""
    wanted = sorted(own)
    count = len(own)
    for items in range(0, (len(body) - 2) // 8 + 1):
        playlist_at = len(body) - 2 - 8 * items
        if struct.unpack_from("<H", body, playlist_at)[0] != items:
            continue
        list_at = playlist_at - 4 - 4 * count
        if list_at < 28 or struct.unpack_from("<I", body, list_at)[0] != count:
            continue
        if sorted(_list_at(body, list_at, count)) != wanted:
            continue
        loop, loop_min, loop_max = struct.unpack_from("<Hhh", body, list_at - 24)
        transition, trans_min, trans_max = struct.unpack_from("<fff", body, list_at - 18)
        avoid_repeat, transition_mode, random_mode, mode, bits = struct.unpack_from(
            "<HBBBB", body, list_at - 6)
        playlist = [struct.unpack_from("<Ii", body, playlist_at + 2 + 8 * k)
                    for k in range(items)]
        return {"loop": loop, "loop_mod": (loop_min, loop_max), "transition": transition,
                "transition_mod": (trans_min, trans_max), "avoid_repeat": avoid_repeat,
                "transition_mode": transition_mode, "random_mode": random_mode,
                "mode": mode, "flags": bits, "continuous": bool(bits & 8),
                "children": _list_at(body, list_at, count), "playlist": playlist}
    return None


def _switch_tail(body, own):
    """Fields of a switch container: u8 group type, u32 group, u32 default
    switch, u8 validation, u32 child count + ids, u32 switch count + per
    switch (u32 id, u32 count, ids); the switch params after are not read."""
    wanted = sorted(own)
    count = len(own)
    for list_at in range(10, len(body) - 4 - 4 * count + 1):
        if struct.unpack_from("<I", body, list_at)[0] != count:
            continue
        if sorted(_list_at(body, list_at, count)) != wanted:
            continue
        _group_type, group, default_switch, _valid = struct.unpack_from(
            "<BIIB", body, list_at - 10)
        at = list_at + 4 + 4 * count
        switches = {}
        try:
            for _ in range(struct.unpack_from("<I", body, at)[0]):
                switch_id, size = struct.unpack_from("<II", body, at + 4)
                if size > count:
                    raise ValueError("switch lists more nodes than the container has")
                switches[switch_id] = list(struct.unpack_from(f"<{size}I", body, at + 12))
                at += 8 + 4 * size
        except (struct.error, ValueError):
            continue
        return {"group": group, "default_switch": default_switch,
                "children": _list_at(body, list_at, count), "switches": switches}
    return None


def _unlinked_fields(kind, own):
    if kind == HIRC_RANSEQ:
        return {"loop": 1, "loop_mod": (0, 0), "transition": 0.0,
                "transition_mod": (0.0, 0.0), "avoid_repeat": 0, "transition_mode": 0,
                "random_mode": 0, "mode": 0, "flags": 0, "continuous": False,
                "children": list(own), "playlist": []}
    if kind == HIRC_SWITCH:
        return {"group": 0, "default_switch": None, "children": list(own), "switches": {}}
    return {"children": list(own)}


_PARSERS = {
    HIRC_SOUND: _parse_sound,
    HIRC_ACTION: _parse_action,
    HIRC_EVENT: _parse_event,
    HIRC_RANSEQ: _parse_ranseq,
    HIRC_SWITCH: _parse_switch,
    HIRC_ACTOR_MIXER: _parse_actor_mixer,
    HIRC_LAYER: _parse_layer,
    HIRC_BUS: _parse_bus,
}


# ---------------------------------------------------------- event playback
class Voice:
    """One sound the event plays: where its media is and how it repeats.

    The ``*_ranges`` are what each start of it draws anew: one (low, high)
    for every node of its parent chain that has one, each drawn on its own.
    """

    def __init__(self, sound, delay=0.0, loop=1, volume_db=0.0, volume_ranges=(),
                 pitch_cents=0.0, pitch_ranges=(), delay_range=(0.0, 0.0),
                 loop_range=(0, 0)):
        self.sound_id = sound["id"]
        self.source_id = sound["source_id"]
        self.stream_type = sound["stream_type"]
        self.plugin = sound["plugin"]
        self.delay = delay                  # seconds
        self.delay_range = delay_range
        self.loop = loop                    # 0 = forever
        self.loop_range = loop_range
        self.volume_db = volume_db
        self.volume_ranges = volume_ranges  # dB
        self.pitch_cents = pitch_cents      # cents, summed down the node chain
        self.pitch_ranges = pitch_ranges    # cents
        self.silence = sound.get("silence")  # seconds, for the Silence plugin
        self.language = sound.get("language", False)  # v172: media in a language folder

    def __repr__(self):
        return (f"Voice(sound={self.sound_id}, source={self.source_id}, "
                f"stream={self.stream_type}, delay={self.delay:.3f}, "
                f"loop={self.loop}, volume_db={self.volume_db:.2f})")


class Sequence:
    """A random/sequence container: children played one after another."""

    def __init__(self, node, choices):
        self.node_id = node["id"]
        self.choices = choices              # [(weight, item)]; None: cannot play
        self.delay, self.delay_range = _start_delay(node)
        self.random = node["mode"] == 0     # eMode 0 random, 1 sequence
        self.continuous = node["continuous"]
        self.loop = node["loop"]            # 0 = forever (sLoopCount)
        self.transition = node["transition"] + node.get("transition_offset", 0.0)
        self.transition_mod = node["transition_mod"]
        self.transition_mode = node["transition_mode"]
        self.avoid_repeat = node["avoid_repeat"]
        self.loop_mod = node["loop_mod"]
        self.random_mode = node["random_mode"]          # 1: shuffle
        self.resets = bool(node["flags"] & 2)           # starts over at each play
        self.turns_back = bool(node["flags"] & 4)       # plays back from its end
        self.is_global = bool(node["flags"] & 16)       # one memory for all objects

    def __repr__(self):
        return (f"Sequence({self.node_id}, items={len(self.choices)}, "
                f"random={self.random}, continuous={self.continuous}, loop={self.loop}, "
                f"transition={self.transition}/{self.transition_mode})")


def event_playback(banks, event_id, values=None):
    """What ``event_id`` plays, as a list of Voice / Sequence / layer lists.

    Only Play actions are followed; a switch container plays its default
    switch (the viewer sets no switches). *values* are the game parameters
    the engine sets on the object ({parameter id: value}); sounds their
    curves silence are left out. Returns ``(items, notes)`` where notes name
    what was not followed.
    """
    notes = []
    objects = {}
    for bank in banks:
        objects.update(bank.objects)
    event = objects.get(event_id)
    if event is None or event["type"] != HIRC_EVENT:
        return [], [f"event {event_id} not in the loaded banks"]
    items = []
    for action_id in event["actions"]:
        action = objects.get(action_id)
        if action is None:
            notes.append(f"action {action_id} missing")
            continue
        if action["action_type"] & 0xFF00 != ACTION_PLAY:
            notes.append(f"action type 0x{action['action_type']:04X} not played")
            continue
        # DelayTime, ms (wwiser AkPropID_128 0x0F / AkPropID_168 0x3A).
        delay = int(action["props"].get("delay_ms", 0) or 0) / 1000.0
        node = _node_item(objects, action["target"], notes, set(), values or {})
        if node is None:
            continue
        # Probability, percent (AkPropID_128 0x11 / AkPropID_168 0x3C): the
        # action fires on that share of the event's plays.
        probability = float(action["props"].get("probability", 100.0))
        if probability < 100.0:
            node = Chance([node], probability)
        low, high = action["ranged"].get("delay_ms", (0, 0))
        if low or high:
            node = Late([node], low, high)
        items.append((delay, node))
    return items, notes


class Layer(list):
    """Nodes that start together, after the start delay of their container."""

    def __init__(self, items, delay=0.0, delay_range=(0.0, 0.0)):
        super().__init__(items)
        self.delay = delay
        self.delay_range = delay_range


class Chance(list):
    """A layer that plays on *probability* percent of plays (rolled once
    per play by sound_output.EventTimeline); otherwise nothing."""

    def __init__(self, items, probability):
        super().__init__(items)
        self.probability = probability


class Late(list):
    """What an action starts after a delay it draws, in whole ms."""

    def __init__(self, items, low, high):
        super().__init__(items)
        self.low = low
        self.high = high


def _start_delay(node):
    """(seconds, (low, high) seconds) a node waits before it starts."""
    return (float(node["props"].get("initial_delay", 0.0)),
            node.get("ranged", {}).get("initial_delay", (0.0, 0.0)))


def draws(items):
    """True when the playback tree *items* leaves anything to chance."""
    stack = [node for _delay, node in items]
    while stack:
        node = stack.pop()
        if isinstance(node, (Sequence, Chance, Late)):
            return True
        if node.delay_range[0] != node.delay_range[1]:
            return True
        if isinstance(node, Layer):
            stack.extend(node)
        elif node.volume_ranges or node.pitch_ranges or any(node.loop_range):
            return True
    return False


def nodes(items):
    """Every node of the playback tree *items*."""
    stack = [node for _delay, node in items]
    while stack:
        node = stack.pop()
        yield node
        if isinstance(node, Sequence):
            stack.extend(item for _weight, item in node.choices if item is not None)
        elif not isinstance(node, Voice):
            stack.extend(node)


# A voice's level also takes these node props (dB) up its parent chain.
_VOICE_GAINS = ("makeup_gain", "output_bus_volume")


def _curve_volume(curves, values):
    """dB the volume curves and layer crossfades of *curves* add."""
    total = wwise_curves.offset(curves, wwise_curves.VOLUME, values)
    for curve in curves:
        if curve.prop == LAYER_FADE and curve.parameter in values:
            gain = curve.at(values[curve.parameter])
            total += 20.0 * math.log10(gain) if gain > 0.0 else wwise_curves.SILENT_DB
    return total


def _curve_offset(objects, node, prop, values):
    """What the game parameters add to *node*'s "volume" (dB) or "pitch"
    (cents), summed up the parent chain like the properties themselves."""
    total, seen, child = 0.0, set(), None
    while values and node is not None and node["id"] not in seen:
        seen.add(node["id"])
        curves = [*node.get("curves", ()), *node.get("child_curves", {}).get(child, ())]
        total += (_curve_volume(curves, values) if prop == "volume"
                  else wwise_curves.offset(curves, wwise_curves.PITCH, values))
        child = node["id"]
        node = objects.get(node.get("parent"))
    return total


def _inherited_volume(objects, node, prop="volume"):
    """(value, [(low, high), ...]) of *prop* up the DirectParentID chain: the
    sum in dB or cents, and the range of each node that has one (the engine
    draws each on its own and adds them; a make-up gain's range is a level's).

    For volume, each node's MakeUpGain and OutputBusVolume add too, and so
    does the output bus: the first OverrideBusId met going up, then its
    Volume + BusVolume and its parents' up to the master bus, when the bank
    holding the buses is loaded (1800: the Init bank).
    """
    volume, spans = 0.0, []
    ranged = (prop, "makeup_gain") if prop == "volume" else (prop,)
    seen = set()
    output_bus = 0
    while node is not None and node["id"] not in seen:
        seen.add(node["id"])
        volume += float(node["props"].get(prop, 0.0))
        if prop == "volume":
            volume += sum(float(node["props"].get(name, 0.0)) for name in _VOICE_GAINS)
            output_bus = output_bus or int(node.get("bus") or 0)
        spans += [node["ranged"][name] for name in ranged if name in node["ranged"]]
        node = objects.get(node.get("parent"))
    if prop == "volume" and output_bus:
        volume += bus_chain_db(objects, output_bus)
    return volume, spans


def bus_chain_db(objects, bus_id):
    """dB a bus and its parents add (Volume + BusVolume each, AkPropID_128
    0x00 and 0x05), 0 for buses not in *objects*."""
    total, seen = 0.0, set()
    bus = objects.get(bus_id)
    while bus is not None and bus.get("type") == HIRC_BUS and bus["id"] not in seen:
        seen.add(bus["id"])
        total += (float(bus["props"].get("volume", 0.0))
                  + float(bus["props"].get("bus_volume", 0.0)))
        bus = objects.get(bus.get("parent_bus"))
    return total


def _silent(item):
    """True when all of *item* is faded out."""
    return all(node.volume_db <= wwise_curves.SILENT_DB / 2.0
               for node in nodes([(0.0, item)]) if isinstance(node, Voice))


def _node_item(objects, node_id, notes, seen, values, faded=False):
    """The playback node of *node_id*, or None when nothing of it plays.

    A sound its curves fade out is left out, except with *faded*: a random
    or sequence container picks such a child like any other."""
    node = objects.get(node_id)
    if node is None:
        notes.append(f"node {node_id} not in the loaded banks")
        return None
    if node_id in seen:
        notes.append(f"node {node_id} loops back on itself")
        return None
    seen = seen | {node_id}
    kind = node["type"]
    if kind == HIRC_SOUND:
        loop = int(node["props"].get("loop", 1))
        delay, delay_range = _start_delay(node)
        volume, volume_ranges = _inherited_volume(objects, node)
        volume += _curve_offset(objects, node, "volume", values)
        if not faded and volume <= wwise_curves.SILENT_DB / 2.0:
            return None                      # its layer is faded out: never heard
        pitch, pitch_ranges = _inherited_volume(objects, node, "pitch")
        pitch += _curve_offset(objects, node, "pitch", values)
        return Voice(node, delay=delay, loop=loop, volume_db=volume,
                     volume_ranges=volume_ranges, pitch_cents=pitch,
                     pitch_ranges=pitch_ranges, delay_range=delay_range,
                     loop_range=node["ranged"].get("loop", (0, 0)))
    if kind == HIRC_RANSEQ:
        # The playlist holds the play order and weights; sequence mode plays
        # it in order, random mode draws from it.
        choices = [(weight, _node_item(objects, child, notes, seen, values, faded=True))
                   for child, weight in node["playlist"]]
        if all(item is None or _silent(item) for _weight, item in choices) and not faded:
            return None
        seconds = wwise_curves.offset(node.get("curves", ()), wwise_curves.TRANSITION, values)
        return Sequence(dict(node, transition_offset=seconds * 1000.0), choices)
    if kind == HIRC_LAYER:
        return Layer([item for item in (_node_item(objects, c, notes, seen, values)
                                        for c in node["children"]) if item is not None],
                     *_start_delay(node))
    if kind == HIRC_SWITCH:
        picked = node.get("switches", {}).get(node.get("default_switch"), [])
        if not picked:
            notes.append(f"switch {node_id}: default switch plays nothing")
        return Layer([item for item in (_node_item(objects, c, notes, seen, values)
                                        for c in picked) if item is not None],
                     *_start_delay(node))
    notes.append(f"node {node_id} type {kind} not played")
    return None
