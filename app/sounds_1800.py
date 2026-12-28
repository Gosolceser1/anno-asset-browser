"""Anno 1800 object sounds: which Wwise events an asset plays, and their audio.

Two things start sounds (PROVEN on the shipped data, docs/shared/engine/game-data-scan.md):

* A CFG sequence's sound elements (``TrackElement`` Type 3, an Audio asset
  GUID at a time; sequence_sounds.py), 5,342 of them in 510 CFGs.
* The asset in ``data/config/export/main/asset/assets.xml``: each list of
  ``Values/SoundEmitter`` (``ActiveSounds``, ``DestroySounds``, ...) names
  Audio asset GUIDs. A list an asset lacks comes from its ``BaseAssetGUID``,
  then its template, then properties.xml. Which lists play with the shown
  sequence is the engine's rule in emitter_sounds.py.

From an Audio asset on:

2. Its ``WwiseStandard/WwiseID`` is the Wwise event id; ``IsLooping`` 1 says
   the event runs until something stops it.
3. ``data/sound/generatedsoundbanks/windows/soundbanksinfo.json`` names the
   bank (``SoundBanks[].Path``) whose ``IncludedEvents`` hold that id.
4. The bank's HIRC object graph says what the event plays
   (``wwise_bank.event_playback``); in-bank media sit in its ``DATA`` chunk,
   streamed media are the loose ``<source id>.wem`` beside the banks
   (``CAkIOHookBlockingImpl::Open`` formats ``%u.wem``).

Anno 117 is sounds_117.py.
"""
from __future__ import annotations

import collections
import io
import json
import os
import pickle
import threading
import time
import xml.etree.ElementTree as ET

import cfg_text
import emitter_sounds as emitter_rules
from emitter_index import emitter_lists, emitter_sounds, lineage, template_of
from emitter_player import EmitterPlayer
import sequence_models
import sequence_sounds
import sound_common
import sound_output
import sound_random_1800
import wwise_bank
from sound_common import SoundUnavailable

GAME = "1800"
ASSETS_PATH = "data/config/export/main/asset/assets.xml"
TEMPLATES_PATH = "data/config/export/main/asset/templates.xml"
PROPERTIES_PATH = "data/config/export/main/asset/properties.xml"
SOUND_ROOT = "data/sound/generatedsoundbanks/windows/"
BANKS_INFO_PATH = SOUND_ROOT + "soundbanksinfo.json"
EXE_RELATIVE = os.path.join("Bin", "Win64", "Anno1800.exe")
INDEX_VERSION = 4
EMITTER_KIND = emitter_rules.ACTIVE
BANK_CACHE_LIMIT = 3
# The Init bank (soundbanksinfo.json "Init", id = FNV-1 of "init"; v0x87)
# holds the 216 mixing buses: every voice's output bus chain adds its
# Volume + BusVolume (wwise_bank.bus_chain_db). The loose init.bnk beside it
# is a stale v0x84 build the manifest does not list.
BUS_BANK = "1355168291.bnk"
# Listening gain. With the buses, building mixes measure -41..-17 dBFS RMS
# and -18..+5.5 dBFS peak at 0 dB (18 sampled .cfg, 30 s each; their bus
# chains add +33..+36 dB); -6 dB keeps typical peaks near half scale, as for
# 117. Without the bus bank voices sit ~36 dB lower, so the gain makes up.
SUGGESTED_GAIN_DB = -6.0
NODE_LEVEL_GAIN_DB = SUGGESTED_GAIN_DB + 36.0

_dbg = sound_common.dbg


# ------------------------------------------------------------------ index
def _int(text):
    try:
        return int((text or "").strip())
    except ValueError:
        return None


def _float(text):
    try:
        return float((text or "").strip())
    except ValueError:
        return None


def _walking(values):
    """The WalkSequence and ForwardSpeed a Values block sets, as a dict."""
    found = {}
    walking = values.find("Walking")
    if walking is not None:
        sequence = (walking.findtext("WalkSequence") or "").strip().lower()
        speed = _float(walking.findtext("ForwardSpeed"))
        if sequence:
            found["sequence"] = sequence
        if speed is not None:
            found["speed"] = speed
    return found


def build_template_index(templates_xml, properties_xml):
    """What an asset takes from its template and from properties.xml:
    ``{"templates": {name: {"emitters", "walking", "walks"}}, "defaults":
    {"emitters", "walking"}}``. *walks* says the template has a Walking part."""
    templates = {}
    for template in ET.fromstring(templates_xml).iter("Template"):
        name, values = template.findtext("Name"), template.find("Properties")
        if name and values is not None:
            templates[name] = {"emitters": emitter_lists(values), "walking": _walking(values),
                               "walks": values.find("Walking") is not None}
    defaults = {"emitters": {}, "walking": {}}
    properties = ET.fromstring(properties_xml)
    for block in ("DefaultContainerValues", "DefaultValues"):
        for values in properties.iter(block):
            defaults["emitters"].update(emitter_lists(values))
            defaults["walking"].update(_walking(values))
    return {"templates": templates, "defaults": defaults}


def _sequence_ids(assets_xml):
    begin, end = assets_xml.find(b"<SequenceIDs>"), assets_xml.find(b"</SequenceIDs>")
    block = assets_xml[begin:end + len(b"</SequenceIDs>")] if begin >= 0 else b""
    return cfg_text.parse_sequence_ids(block.decode("utf-8", "replace"))


def build_asset_index(assets_xml):
    """Sound-relevant fields of every asset in one assets.xml (bytes).

    Returns ``{"audio": {guid: (name, wwise id)}, "looping": {audio guids
    with IsLooping 1}, "emitters": {guid: {kind: [audio guids]}}, "base":
    {guid: base guid}, "template_of": {guid: template name}, "walking":
    {guid: {"sequence", "speed"}}, "names": {guid: name}, "cfg_assets":
    {cfg path: [guids]}, "sequence_ids": <SequenceIDs>}``.
    """
    audio, emitters, base, names = {}, {}, {}, {}
    template_of, walking = {}, {}
    looping = set()
    cfg_assets = collections.defaultdict(list)
    for _event, node in ET.iterparse(io.BytesIO(assets_xml), events=("end",)):
        if node.tag != "Asset":
            continue
        values = node.find("Values")
        guid = _int(values.findtext("Standard/GUID")) if values is not None else None
        if guid is None:
            node.clear()
            continue
        name = values.findtext("Standard/Name") or ""
        base_guid = _int(node.findtext("BaseAssetGUID"))
        if base_guid is not None:
            base[guid] = base_guid
        template = node.findtext("Template")
        if template:
            template_of[guid] = template
        if _walking(values):
            walking[guid] = _walking(values)
        wwise_id = _int(values.findtext("WwiseStandard/WwiseID"))
        if wwise_id is not None:
            audio[guid] = (name, wwise_id)
            if (values.findtext("Audio/IsLooping") or "").strip() == "1":
                looping.add(guid)
        if values.find("SoundEmitter") is not None:
            emitters[guid] = emitter_lists(values)
        obj = values.find("Object")
        if obj is not None:
            for filename in obj.iter("Filename"):
                path = (filename.text or "").strip().replace("\\", "/").lower()
                if path.endswith(".cfg") and guid not in cfg_assets[path]:
                    cfg_assets[path].append(guid)
                    names[guid] = name
        node.clear()
    return {"audio": audio, "looping": looping, "emitters": emitters, "base": base,
            "template_of": template_of, "walking": walking, "names": names,
            "cfg_assets": dict(cfg_assets), "sequence_ids": _sequence_ids(assets_xml)}


def build_event_banks(banks_info_json):
    """``{event id: [bank path, ...]}`` from soundbanksinfo.json (bytes)."""
    info = json.loads(banks_info_json)["SoundBanksInfo"]
    events = collections.defaultdict(list)
    for bank in info.get("SoundBanks", ()):
        language = bank.get("Language", "")
        path = bank.get("Path", "").replace("\\", "/").lower()
        if language not in ("SFX", "") or not path:
            continue                         # localized voice banks: not object sounds
        for event in bank.get("IncludedEvents", ()):
            event_id = _int(event.get("Id"))
            if event_id is not None and path not in events[event_id]:
                events[event_id].append(path)
    return dict(events)


def asset_walking(index, guid):
    """``{"sequence", "speed"}`` of a moving asset, or None when its template
    has no Walking part."""
    template = template_of(index, guid)
    if not template.get("walks"):
        return None
    values = {**index.get("defaults", {}).get("walking", {}), **template["walking"]}
    for one in reversed(lineage(index, guid)):
        values.update(index["walking"].get(one, {}))
    return values if len(values) == 2 else None


def cfg_events(index, cfg_path, kind=EMITTER_KIND):
    """The events assets.xml attaches to the asset(s) built from *cfg_path*.

    Returns ``[{"asset", "asset_name", "from_asset", "audio", "name",
    "event", "banks"}]`` in assets.xml order, one row per Audio GUID.
    """
    rows = []
    seen = set()
    for guid in index["cfg_assets"].get(cfg_path.replace("\\", "/").lower(), ()):
        sounds, owner = emitter_sounds(index, guid, kind)
        for audio_guid in sounds:
            if audio_guid in seen:
                continue
            seen.add(audio_guid)
            name, event = index["audio"].get(audio_guid, ("", None))
            rows.append({"asset": guid, "asset_name": index["names"].get(guid, ""),
                         "from_asset": owner, "audio": audio_guid, "name": name,
                         "event": event,
                         "banks": list(index["events"].get(event, ())) if event else []})
    return rows


# ---------------------------------------------------------------- library
class SoundLibrary(EmitterPlayer):
    """Per-install sound data: index, banks, codebooks and decoded clips.

    *entries* maps archive paths to ``(archive, entry)``; *read* returns a
    path's bytes or None. Everything is loaded lazily and thread-safely.
    """

    GAME = GAME
    WARM_SECONDS = 0.05
    ENGINE_LISTS = (emitter_rules.ACTIVE, emitter_rules.MOVING, emitter_rules.DESTROYED)

    def __init__(self, entries, read, install_root, cache_dir=""):
        self.entries = entries
        self.read = read
        self.install_root = install_root or ""
        self.cache_dir = cache_dir
        self._lock = threading.RLock()
        self._index = None
        self._library = None
        self._banks = collections.OrderedDict()
        self._bus_bank = None
        self.clips = sound_common.ClipCache(self.codebooks)

    # -- source identity
    def _entry_key(self, path):
        return sound_common.entry_key(self.entries, path)

    def _bytes(self, path):
        data = self.read(path)
        if data is None:
            raise SoundUnavailable(f"{path} could not be read from the archives")
        return data

    # -- index
    def index(self):
        with self._lock:
            if self._index is not None:
                return self._index
            sources = [ASSETS_PATH, BANKS_INFO_PATH]
            inherited = all(path in self.entries for path in (TEMPLATES_PATH, PROPERTIES_PATH))
            if inherited:
                sources += [TEMPLATES_PATH, PROPERTIES_PATH]
            key = "|".join([f"sounds-{GAME}-v{INDEX_VERSION}", *map(self._entry_key, sources)])
            path = sound_common.cache_file(
                self.cache_dir, f"sound-index-{GAME}-v{INDEX_VERSION}", key, ".pkl")
            if path and os.path.isfile(path):
                try:
                    with open(path, "rb") as fh:
                        payload = pickle.load(fh)
                    if payload.get("key") == key:
                        self._index = payload["index"]
                        _dbg("sound", "sound index cache hit", path=path)
                        return self._index
                except (OSError, pickle.UnpicklingError, EOFError, AttributeError,
                        KeyError, TypeError, ValueError) as exc:
                    _dbg("sound", "sound index cache rejected", path=path, error=str(exc))
            started = time.perf_counter()
            index = build_asset_index(self._bytes(ASSETS_PATH))
            index["events"] = build_event_banks(self._bytes(BANKS_INFO_PATH))
            if inherited:
                index.update(build_template_index(self._bytes(TEMPLATES_PATH),
                                                  self._bytes(PROPERTIES_PATH)))
            _dbg("sound", "sound index built", game=GAME, audio=len(index["audio"]),
                 emitters=len(index["emitters"]), cfgs=len(index["cfg_assets"]),
                 events=len(index["events"]),
                 ms=round((time.perf_counter() - started) * 1000))
            if path:
                sound_common.write_atomic(
                    path, pickle.dumps({"key": key, "index": index}, protocol=5))
            self._index = index
            return index

    # -- codebooks
    def codebooks(self):
        with self._lock:
            if self._library is None:
                self._library = sound_common.load_codebooks(
                    os.path.join(self.install_root, EXE_RELATIVE), self.cache_dir, GAME)
            return self._library

    # -- banks and media
    def bank(self, bank_path):
        full = SOUND_ROOT + bank_path
        with self._lock:
            bank = self._banks.get(full)
            if bank is not None:
                self._banks.move_to_end(full)
                return bank
        started = time.perf_counter()
        bank = wwise_bank.Bank(self._bytes(full), full)
        _dbg("sound", "bank read", path=full, version=hex(bank.version or 0),
             objects=len(bank.objects), media=len(bank.media),
             hirc_error=bank.hirc_error, ms=round((time.perf_counter() - started) * 1000))
        with self._lock:
            self._banks[full] = bank
            while len(self._banks) > BANK_CACHE_LIMIT:
                self._banks.popitem(last=False)
        return bank

    def bus_bank(self):
        """The bank of mixing buses, read once; None when it cannot be read
        (voices then play at their node levels and the log says why)."""
        with self._lock:
            if self._bus_bank is None:
                try:
                    self._bus_bank = self.bank(BUS_BANK)
                except (SoundUnavailable, wwise_bank.BankError) as exc:
                    _dbg("sound", "bus bank unreadable", path=BUS_BANK, error=str(exc))
                    self._bus_bank = False
            return self._bus_bank or None

    def media(self, voice, bank):
        """The ``.wem`` bytes behind *voice* and where they came from."""
        if voice.stream_type == wwise_bank.STREAM_IN_BANK:
            data = bank.media_bytes(voice.source_id)
            if data is None:
                raise SoundUnavailable(
                    f"media {voice.source_id} is not in {bank.name}'s DATA chunk")
            return data, f"{bank.name}#{voice.source_id}"
        path = f"{SOUND_ROOT}{voice.source_id}.wem"
        return self._bytes(path), path

    def clip(self, voice, bank):
        if voice.plugin == wwise_bank.PLUGIN_SILENCE:
            return sound_output.Clip.silence(voice.silence or 0.0)
        data, where = self.media(voice, bank)
        return self.clips.clip((voice.source_id, voice.stream_type), data, where)

    # -- what plays
    def prepare(self, audio_guid, notes, values=None):
        """The PreparedEvent of Audio asset *audio_guid* on an object with the
        game parameters *values*, or None (why in *notes*). Its media are
        decoded on first use."""
        index = self.index()
        name, event = index["audio"].get(audio_guid, ("", None))
        if event is None:
            notes.append(f"Audio {audio_guid} is not an Audio asset with a WwiseID")
            return None
        banks = index["events"].get(event, ())
        if not banks:
            notes.append(f"event {event} ({name}) is in no SFX bank")
            return None
        bank = self.bank(banks[0])
        if bank.hirc_error:
            notes.append(f"{name}: {bank.hirc_error}")
            return None
        buses = self.bus_bank()
        items, event_notes = wwise_bank.event_playback(
            [bank] + ([buses] if buses else []), event, values=values)
        notes.extend(f"{name}: {n}" for n in event_notes)
        session = sound_random_1800.session(self.install_root or None)
        if session is None and wwise_bank.draws(items):
            notes.append(f"{name}: random picks NOT FOUND in {EXE_RELATIVE}, not played")
            return None
        return sound_common.PreparedEvent(
            guid=audio_guid, name=name, event=event, looping=audio_guid in index["looping"],
            items=items, clips={}, session=session,
            clip_for=sound_common.lazy_clips(lambda voice: self.clip(voice, bank), name, notes))

    def playing(self, cfg_path, text, picked_sequence=None):
        """What the emitter of the asset shown by *cfg_path* plays with the
        sequence it shows (emitter_sounds.Playing)."""
        index = self.index()
        guids = index["cfg_assets"].get(cfg_path.replace("\\", "/").lower(), ())
        walking = next((found for found in (asset_walking(index, guid) for guid in guids)
                        if found), None)
        return emitter_rules.playing(
            emitter_rules.rules(self.install_root or None), index.get("sequence_ids"),
            sequence_models.package_state(cfg_text.normalize_cfg(text or ""), picked_sequence),
            walking)

    def event_rows(self, cfg_path, kind):
        return cfg_events(self.index(), cfg_path, kind)

    def listening_gain(self, notes):
        if self.bus_bank():
            return SUGGESTED_GAIN_DB
        notes.append(f"mixing buses ({BUS_BANK}) not read: node levels only")
        return NODE_LEVEL_GAIN_DB


# ----------------------------------------------------------------- viewer
_LIBRARIES = {}
_LIBRARIES_LOCK = threading.Lock()


def library_for(browser):
    """The SoundLibrary of the browser's current 1800 archive set."""
    entries = browser.entries
    root = getattr(getattr(browser, "app", None), "install_path", "") or ""
    fingerprint = getattr(browser, "_asset_cache_fingerprint", "") or str(id(entries))
    key = (fingerprint, os.path.normcase(str(root)))
    with _LIBRARIES_LOCK:
        library = _LIBRARIES.get(key)
        if library is None or library.entries is not entries:
            library = SoundLibrary(entries, browser._entry_bytes, str(root),
                                   sound_common.browser_cache_dir())
            _LIBRARIES.clear()
            _LIBRARIES[key] = library
        return library


def attach_viewer(browser, viewer, path):
    """Give *viewer* a loader for the previewed package's 1800 sounds."""
    loader, reason = sequence_sounds.viewer_loader(
        browser, viewer, path, library_for(browser))
    viewer.set_sound_source(loader, reason if loader is None else f"1800 object sounds, {reason}")

