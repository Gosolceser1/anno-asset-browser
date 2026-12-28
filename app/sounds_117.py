"""Anno 117 object sounds: what a building plays, and its audio.

The chain (PROVEN on the shipped data, docs/shared/engine/game-data-scan.md; it follows
anno-editor ``formats/src/audio.rs``):

1. A CFG is built from an asset in
   ``data/base/config/export/assets.xml``: ``Template``, ``Standard/GUID`` and
   the ``Object``/``Variations``/``Filename`` links. 117 spells the loop that
   plays while an object is active ``SoundEmitter/OBJ_Active/Item/Sound``;
   573 assets carry one (Production, OrnamentalBuilding, Warehouse, animals,
   units, monuments, ...), 1,084 CFGs reach one. There is no ``ActiveSounds``
   in 117 (that is 1800's name), and no CFG/.fc/.ifo/.prp file mentions sound.
2. Those ``Sound`` values are Audio asset GUIDs from
   ``data/base/config/export/audio_generated.xml``: ``Standard/GUID``,
   ``Standard/Name``, ``Audio/IsLooping``, ``WwiseStandard/WwiseID`` (the
   Wwise event id). The other lists of a SoundEmitter, and where a missing
   one comes from, are emitter_index.py; which list plays with the shown
   sequence is the engine's rule in emitter_sounds_117.py.
3. Every bank is generator version 0xAC (172, Wwise 2025.1.3). The root banks
   and the chosen language's banks are all loaded; a language bank's copy of
   an object wins. ``wwise_bank.link_v172`` ties containers to their children
   across banks.
4. Media: a bank's DIDX/DATA for stream type 0 when it has it, else the loose
   ``media/<id>.wem`` (``media/<language>/<id>.wem`` for language media). The
   prepared-events bank (3951764496) has no DATA at all: its media are loose.

A building's ``OBJ_Active`` event is a layered ambience: the warehouse's is
375 voices (8 layers, 62 random/sequence containers) and only some of them
play in any stretch of time. Their media are therefore decoded on first use
(``PreparedEvent.clip_for``) instead of up front, and the first picks are
decoded before playback starts (``PreparedEvent.warm``), so a two-minute loop
does not pay for a minute of decoding first.

A CFG's own sequences can start sounds too (``sequence_sounds.py``); 117
keeps that for animated props (doors), 2,977 elements in 338 CFGs.
"""
from __future__ import annotations

import collections
import io
import os
import pickle
import threading
import time
import xml.etree.ElementTree as ET

import cfg_text
import emitter_sounds_117 as emitter_rules
import sequence_events
import sequence_models
import sequence_sounds
import sound_common
import sound_output
import sound_random_117
import wwise_bank
from emitter_index import emitter_lists, emitter_sounds
from emitter_player import EmitterPlayer
from sound_common import SoundUnavailable

GAME = "117"
AUDIO_PATH = "data/base/config/export/audio_generated.xml"
ASSETS_PATH = "data/base/config/export/assets.xml"
TEMPLATES_PATH = "data/base/config/export/templates.xml"
PROPERTIES_PATH = "data/base/config/export/properties.xml"
SOUND_ROOT = "data/sound/generatedsoundbanks/windows/"
MEDIA_ROOT = SOUND_ROOT + "media/"
EXE_RELATIVE = os.path.join("Bin", "Win64", "Anno117.exe")
LANGUAGE = "en_us"
EMITTER_KIND = emitter_rules.ACTIVE
# The settings asset naming the game parameters of objects (template
# SoundEmitterConfig), and the ones the rule sets.
PARAMETER_TAGS = {"productivity": "BLD_ProductivityRTPC", "speed": "UNT_MoveSpeedRTPC"}
# A layered building loop is quiet on average but has loud transients: at
# +6 dB the warehouse peaks at 29403, the granary at 23509 and the forum at
# 15827 of 32767 (measured on the rendered mix, 2026-12-23).
SUGGESTED_GAIN_DB = 6.0
INDEX_VERSION = 3
# Decoded clips kept in memory: a building loop reaches ~85 distinct media in
# two minutes (~0.7 MB each at 48 kHz stereo).
CLIP_LIMIT = 128
_dbg = sound_common.dbg


def _int(text):
    try:
        return int((text or "").strip())
    except ValueError:
        return None


def _local(tag):
    """An asset XML tag name without its namespace, lower case."""
    return tag.rsplit("}", 1)[-1].lower() if isinstance(tag, str) else ""


def _cfg_aliases(path):
    """*path* and the other spelling the game uses for it.

    assets.xml names the authored ``data/`` file while the engine (and the
    browser) reads the baked ``shared/`` twin for the same CFG.
    """
    if path.startswith("data/"):
        return (path, "shared/" + path[len("data/"):])
    if path.startswith("shared/"):
        return (path, "data/" + path[len("shared/"):])
    return (path,)


def build_audio_index(audio_xml):
    """``{guid: (name, wwise id, is looping)}`` of every Audio asset and
    ``{guid: wwise id}`` of every GameParameter (bytes in)."""
    audio, parameters = {}, {}
    for _event, node in ET.iterparse(io.BytesIO(audio_xml), events=("end",)):
        if node.tag != "Asset":
            continue
        template = (node.findtext("Template") or "").strip()
        if template in ("Audio", "GameParameter"):
            values = node.find("Values")
            guid = _int(values.findtext("Standard/GUID")) if values is not None else None
            event = _int(values.findtext("WwiseStandard/WwiseID")) if values is not None else None
            if guid is None or event is None:
                pass
            elif template == "GameParameter":
                parameters[guid] = event
            else:
                audio[guid] = (values.findtext("Standard/Name") or "", event,
                               (values.findtext("Audio/IsLooping") or "").strip() == "1")
        node.clear()
    return audio, parameters


def build_template_index(templates_xml, properties_xml):
    """``{"templates": {name: {"emitters"}}, "defaults": {"emitters"}}``:
    the sound lists an asset takes from its template and properties.xml."""
    templates = {}
    for template in ET.fromstring(templates_xml).iter("Template"):
        name, values = template.findtext("Name"), template.find("Properties")
        if name and values is not None:
            templates[name] = {"emitters": emitter_lists(values)}
    defaults = {}
    for values in ET.fromstring(properties_xml).iter("DefaultValues"):
        defaults.update(emitter_lists(values))
    return {"templates": templates, "defaults": {"emitters": defaults}}


def build_asset_index(assets_xml):
    """Sound-relevant fields of every asset in one 117 assets.xml (bytes).

    Returns ``{"base": {guid: base guid}, "emitters": {guid: {kind: [audio
    guids]}}, "names": {guid: name}, "template_of": {guid: template},
    "cfg_assets": {cfg path: [guid]}, "parameter_guids": {name in
    PARAMETER_TAGS: GameParameter guid}, "config": the SequenceEvents settings
    as XML text}``. The cfg paths are stored under both the ``data/`` and
    ``shared/`` spelling.
    """
    base, emitters, names, templates = {}, {}, {}, {}
    parameter_guids, config = {}, ""
    cfg_assets = collections.defaultdict(list)
    for _event, node in ET.iterparse(io.BytesIO(assets_xml), events=("end",)):
        if node.tag != "Asset":
            continue
        values = node.find("Values")
        if values is None:
            node.clear()
            continue
        guid = _int(values.findtext("Standard/GUID"))
        if guid is None:
            node.clear()
            continue
        names[guid] = values.findtext("Standard/Name") or ""
        templates[guid] = (node.findtext("Template") or "").strip()
        base_guid = _int(node.findtext("BaseAssetGUID"))
        if base_guid is not None:
            base[guid] = base_guid
        if values.find("SoundEmitter") is not None:
            emitters[guid] = emitter_lists(values)
        for name, tag in PARAMETER_TAGS.items():
            found = _int(values.findtext("SoundEmitterConfig/" + tag))
            if found is not None:
                parameter_guids[name] = found
        if values.find("GlobalConfig/SequenceEvents") is not None:
            config = ET.tostring(values.find("GlobalConfig"), "unicode")
        linked = set()
        for child in values.iter():
            if _local(child.tag) not in ("filename", "cfg") or not child.text:
                continue
            path = child.text.strip().replace("\\", "/")
            path = path.lstrip("/").lower()
            if not path.endswith(".cfg"):
                continue
            for alias in _cfg_aliases(path):
                if (alias, guid) in linked:
                    continue
                linked.add((alias, guid))
                cfg_assets[alias].append(guid)
        node.clear()
    return {"base": base, "emitters": emitters, "names": names,
            "template_of": templates, "cfg_assets": dict(cfg_assets),
            "parameter_guids": parameter_guids, "config": config}


def cfg_events(index, audio, cfg_path, kind=EMITTER_KIND):
    """Rows for the Audio assets the CFG's asset plays while active.

    One row per Audio GUID in assets.xml order: ``{"asset", "asset_name",
    "template", "from_asset", "audio", "name", "event", "looping"}``.
    """
    rows = []
    seen = set()
    for guid in index["cfg_assets"].get(cfg_path.replace("\\", "/").lower(), ()):
        sounds, owner = emitter_sounds(index, guid, kind)
        for audio_guid in sounds:
            if audio_guid in seen:
                continue
            seen.add(audio_guid)
            name, event, looping = audio.get(audio_guid, ("", None, False))
            rows.append({"asset": guid, "asset_name": index["names"].get(guid, ""),
                         "template": index["template_of"].get(guid, ""),
                         "from_asset": owner, "audio": audio_guid, "name": name,
                         "event": event, "looping": looping})
    return rows


def bank_paths(paths, language=LANGUAGE):
    """The banks to load from archive *paths*: the root ones, then
    *language*'s, which replace a root bank of the same file name."""
    local = [p for p in paths if p.startswith(f"{SOUND_ROOT}{language}/") and p.endswith(".bnk")]
    names = {p.rsplit("/", 1)[1] for p in local}
    root = [p for p in paths if p.startswith(SOUND_ROOT) and p.endswith(".bnk")
            and "/" not in p[len(SOUND_ROOT):] and p.rsplit("/", 1)[1] not in names]
    return sorted(root) + sorted(local)


class SoundLibrary(EmitterPlayer):
    """Per-install 117 sound data: Audio assets, linked banks, decoded clips.

    *entries* maps archive paths to ``(archive, entry)``; *read* returns a
    path's bytes or None. Loaded lazily, once, thread-safely.
    """

    GAME = GAME
    # The first pick of every layer (about two output blocks), so the audio
    # thread never waits for the opening bar.
    WARM_SECONDS = 0.1
    ENGINE_LISTS = (emitter_rules.ACTIVE, emitter_rules.MOVING, emitter_rules.DESTROYED)

    def __init__(self, entries, read, install_root, cache_dir="", language=LANGUAGE):
        self.entries = entries
        self.read = read
        self.install_root = install_root or ""
        self.cache_dir = cache_dir
        self.language = language
        self._lock = threading.RLock()
        self._audio = None
        self._assets = None
        self._banks = None
        self._library = None
        self._events = None          # emitter_sounds_117.named_events, False: NOT FOUND
        self._prepared = {}          # (audio, values) -> (event, bank notes)
        self.clips = sound_common.ClipCache(self.codebooks, limit=CLIP_LIMIT)

    def _entry_key(self, path):
        return sound_common.entry_key(self.entries, path)

    def _bytes(self, path):
        data = self.read(path)
        if data is None:
            raise SoundUnavailable(f"{path} could not be read from the archives")
        return data

    # -- index
    def _load_index(self):
        sources = (AUDIO_PATH, ASSETS_PATH, TEMPLATES_PATH, PROPERTIES_PATH)
        key = "|".join([f"sounds-{GAME}-v{INDEX_VERSION}", *map(self._entry_key, sources)])
        path = sound_common.cache_file(
            self.cache_dir, f"sound-index-{GAME}-v{INDEX_VERSION}", key, ".pkl")
        if path and os.path.isfile(path):
            try:
                with open(path, "rb") as fh:
                    payload = pickle.load(fh)
                if payload.get("key") == key:
                    _dbg("sound", "sound index cache hit", path=path)
                    return payload["index"]
            except (OSError, ValueError, EOFError, AttributeError, KeyError,
                    TypeError) as exc:  # a bad cache is rebuilt, never trusted
                _dbg("sound", "sound index cache rejected", path=path, error=str(exc))
        started = time.perf_counter()
        index = build_asset_index(self._bytes(ASSETS_PATH))
        index["audio"], parameters = build_audio_index(self._bytes(AUDIO_PATH))
        index["parameters"] = {name: parameters.get(guid)
                               for name, guid in index.pop("parameter_guids").items()}
        index.update(build_template_index(self._bytes(TEMPLATES_PATH),
                                          self._bytes(PROPERTIES_PATH)))
        _dbg("sound", "sound index built", game=GAME, audio=len(index["audio"]),
             emitters=len(index["emitters"]), cfgs=len(index["cfg_assets"]),
             ms=round((time.perf_counter() - started) * 1000))
        if path:
            sound_common.write_atomic(
                path, pickle.dumps({"key": key, "index": index}, protocol=5))
        return index

    def index(self):
        with self._lock:
            if self._assets is None:
                self._assets = self._load_index()
            return self._assets

    def audio(self):
        return self.index()["audio"]

    def banks(self):
        with self._lock:
            if self._banks is None:
                started = time.perf_counter()
                banks = [wwise_bank.Bank(self._bytes(path), path)
                         for path in bank_paths(self.entries, self.language)]
                if not banks:
                    raise SoundUnavailable(f"no sound banks under {SOUND_ROOT}")
                linked = wwise_bank.link_v172(banks)
                _dbg("sound", "banks read", game=GAME, banks=len(banks),
                     objects=sum(len(b.objects) for b in banks),
                     media=sum(len(b.media) for b in banks), linked=linked["linked"],
                     unlinked=len(linked["unlinked"]),
                     errors=[b.hirc_error for b in banks if b.hirc_error],
                     ms=round((time.perf_counter() - started) * 1000))
                self._banks = banks
            return self._banks

    def codebooks(self):
        with self._lock:
            if self._library is None:
                self._library = sound_common.load_codebooks(
                    os.path.join(self.install_root, EXE_RELATIVE), self.cache_dir, GAME)
            return self._library

    # -- media
    def media(self, voice):
        """The ``.wem`` bytes behind *voice* and where they came from."""
        if voice.stream_type == wwise_bank.STREAM_IN_BANK:
            for bank in reversed(self.banks()):
                data = bank.media_bytes(voice.source_id)
                if data is not None:
                    return data, f"{bank.name}#{voice.source_id}"
        folder = f"{MEDIA_ROOT}{self.language}/" if voice.language else MEDIA_ROOT
        path = f"{folder}{voice.source_id}.wem"
        return self._bytes(path), path

    def clip(self, voice):
        if voice.plugin == wwise_bank.PLUGIN_SILENCE:
            return sound_output.Clip.silence(voice.silence or 0.0)
        data, where = self.media(voice)
        return self.clips.clip((voice.source_id, voice.stream_type), data, where)

    # -- what plays
    def prepare(self, audio_guid, notes, values=None):
        """The PreparedEvent of Audio asset *audio_guid* on an object with the
        game parameters *values*, or None (why in *notes*).

        Its media are decoded on first use (a building loop holds hundreds of
        variants); ``warm`` decodes the opening of the tree. Resolved events
        are kept, so reopening the same building does not rebuild the tree.
        """
        key = (audio_guid, tuple(sorted((values or {}).items())))
        with self._lock:
            cached = self._prepared.get(key)
        if cached is not None:
            prepared, event_notes = cached
            notes.extend(f"{prepared.name}: {note}" for note in event_notes)
            return prepared
        found = self.audio().get(audio_guid)
        if found is None:
            notes.append(f"Audio {audio_guid} is not in {AUDIO_PATH}")
            return None
        name, event, looping = found
        items, event_notes = wwise_bank.event_playback(
            self.banks(), event, values=values)
        notes.extend(f"{name}: {note}" for note in event_notes)
        session = sound_random_117.session(self.install_root or None)
        if session is None and wwise_bank.draws(items):
            notes.append(f"{name}: random picks NOT FOUND in {EXE_RELATIVE}, not played")
            return None
        prepared = sound_common.PreparedEvent(
            guid=audio_guid, name=name, event=event, looping=looping, items=items,
            clips={}, clip_for=sound_common.lazy_clips(self.clip, name, notes), session=session)
        with self._lock:
            self._prepared[key] = (prepared, event_notes)
        return prepared

    def events(self):
        """The sequence events the rule asks for (emitter_sounds_117), or None
        when the program or the settings do not give them."""
        with self._lock:
            if self._events is None:
                self._events = self._read_events() or False
            return self._events or None

    def _read_events(self):
        config = self.index().get("config")
        numbers = emitter_rules.rules(self.install_root or None)
        if not config or numbers is None:
            _dbg("sound", "sequence events NOT FOUND", config=bool(config),
                 numbers=numbers is not None)
            return None
        datasets = sequence_events.parse_datasets(self._bytes(sequence_events.DATASETS_PATH))
        table = sequence_events.parse_events(
            ET.fromstring(config), ET.fromstring(self._bytes(PROPERTIES_PATH)),
            datasets, numbers.legacy)
        return emitter_rules.named_events(
            numbers, sequence_events.event_names(datasets), table)

    def playing(self, cfg_path, text, picked_sequence=None):
        """What the emitter of the asset shown by *cfg_path* plays with the
        sequence it shows (emitter_sounds.Playing)."""
        text = cfg_text.normalize_cfg(text or "")
        return emitter_rules.playing(
            self.events(), self.index().get("parameters", {}),
            sequence_models.package_state(text, picked_sequence),
            {sequence["id"] for sequence in cfg_text.cfg_sequences(text)})

    def event_rows(self, cfg_path, kind):
        return cfg_events(self.index(), self.audio(), cfg_path, kind)

    def listening_gain(self, _notes):
        return SUGGESTED_GAIN_DB


_LIBRARIES = {}
_LIBRARIES_LOCK = threading.Lock()


def library_for(browser):
    """The SoundLibrary of the browser's current 117 archive set."""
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
    """Give *viewer* a loader for the previewed package's 117 sounds."""
    loader, reason = sequence_sounds.viewer_loader(
        browser, viewer, path, library_for(browser))
    viewer.set_sound_source(loader, reason if loader is None else f"Building sounds, {reason}")
