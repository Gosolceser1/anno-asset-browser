"""Anno 117 object sounds: the OBJ_Active rule, the index, lazy media and attach.

The synthetic assets are the 117 schema (``Template`` beside ``Values``, an
``OBJ_Active`` SoundEmitter). The real-game test reads the installed game and
is skipped when it is not there.
"""
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import cfg_text  # noqa: E402
import sound_common  # noqa: E402
import sound_output  # noqa: E402
import sounds_117  # noqa: E402
import wwise_bank  # noqa: E402
import wwise_vorbis  # noqa: E402

ASSETS = b"""<AssetList><Groups><Group><Assets>
<Asset><Template>Warehouse</Template><Values>
<Standard><GUID>3311</GUID><Name>Warehouse Roman 02</Name></Standard>
<Object><Variations><Item>
<Filename>data/base/graphics/roman/buildings/logistics/warehouse_tier02/warehouse_tier02.cfg</Filename>
</Item></Variations></Object>
<SoundEmitter><OBJ_Active><Item><Sound>36193</Sound></Item></OBJ_Active>
<ConstructionSounds><Item><Sound>999</Sound></Item></ConstructionSounds></SoundEmitter>
</Values></Asset>
<Asset><Template>Skin</Template><Values>
<Standard><GUID>3312</GUID><Name>Skin</Name></Standard>
<Object><Variations><Item>
<Filename>data/base/graphics/roman/buildings/logistics/warehouse_tier02/skin.cfg</Filename>
</Item></Variations></Object>
<SoundEmitter><OBJ_Active><Item><Sound>400</Sound></Item></OBJ_Active></SoundEmitter>
</Values></Asset>
<Asset><BaseAssetGUID>3312</BaseAssetGUID><Values>
<Standard><GUID>3313</GUID><Name>Skin variant</Name></Standard>
<Object><Variations><Item>
<Filename>data\\base\\graphics\\roman\\buildings\\logistics\\warehouse_tier02\\skin2.cfg</Filename>
</Item></Variations></Object>
</Values></Asset>
</Assets></Group></Groups></AssetList>"""

AUDIO = b"""<AssetList><Groups><Group><Assets>
<Asset><Template>Audio</Template><Values><Standard><GUID>36193</GUID>
<Name>evt_bld_rom_log_warehouse_lp_start</Name></Standard>
<WwiseStandard><WwiseID>3078204891</WwiseID></WwiseStandard>
<Audio><IsLooping>1</IsLooping></Audio></Values></Asset>
<Asset><Template>Audio</Template><Values><Standard><GUID>400</GUID>
<Name>evt_skin</Name></Standard>
<WwiseStandard><WwiseID>70</WwiseID></WwiseStandard></Values></Asset>
</Assets></Group></Groups></AssetList>"""

WAREHOUSE = ("shared/base/graphics/roman/buildings/logistics/warehouse_tier02/"
             "warehouse_tier02.cfg")


class IndexTest(unittest.TestCase):
    def setUp(self):
        self.index = sounds_117.build_asset_index(ASSETS)
        self.index["audio"], _parameters = sounds_117.build_audio_index(AUDIO)

    def test_sound_lists_keep_their_names(self):
        self.assertEqual(self.index["emitters"][3311],
                         {"OBJ_Active": [36193], "ConstructionSounds": [999]})

    def test_a_cfg_is_linked_under_both_spellings(self):
        for spelling in ("data/base/graphics/roman/buildings/logistics/"
                         "warehouse_tier02/warehouse_tier02.cfg",
                         WAREHOUSE):
            self.assertIn(3311, self.index["cfg_assets"][spelling])

    def test_the_emitter_is_inherited_through_the_base_asset(self):
        self.assertEqual(sounds_117.emitter_sounds(self.index, 3313, "OBJ_Active"), ([400], 3312))

    def test_only_obj_active_is_played_while_the_object_is_active(self):
        rows = sounds_117.cfg_events(self.index, self.index["audio"], WAREHOUSE)
        self.assertEqual([(row["audio"], row["event"], row["looping"]) for row in rows],
                         [(36193, 3078204891, True)])
        self.assertEqual(rows[0]["asset_name"], "Warehouse Roman 02")

    def test_an_inherited_skin_uses_its_base_assets_sound(self):
        rows = sounds_117.cfg_events(
            self.index, self.index["audio"],
            "shared/base/graphics/roman/buildings/logistics/warehouse_tier02/skin2.cfg")
        self.assertEqual([(row["audio"], row["from_asset"]) for row in rows], [(400, 3312)])

    def test_a_cfg_without_an_active_sound_has_no_rows(self):
        self.assertEqual(sounds_117.cfg_events(
            self.index, self.index["audio"], "data/other.cfg"), [])


class LazyMediaTest(unittest.TestCase):
    def setUp(self):
        self.library = sounds_117.SoundLibrary({}, lambda _path: None, "", "")
        self.library._assets = {"audio": {36193: ("evt_bld_loop", 70, True)},
                               "base": {}, "emitters": {}, "names": {},
                               "templates": {}, "cfg_assets": {}}
        self.library._banks = [object()]
        self.voice = wwise_bank.Voice(
            {"id": 5, "source_id": 9, "stream_type": 0, "plugin": 0}, loop=1)
        self.items = [(0.0, self.voice)]

    def test_prepare_decodes_nothing_until_warm(self):
        calls = []
        with mock.patch.object(sounds_117.wwise_bank, "event_playback",
                               return_value=(self.items, [])):
            self.library.clip = (lambda voice: calls.append(voice.sound_id)
                                 or sound_output.Clip.silence(0.05))
            prepared = self.library.prepare(36193, [])
        self.assertEqual(calls, [])
        prepared.warm(0.05)
        self.assertEqual(calls, [5])
        timeline = prepared.timeline(0.0)
        self.assertEqual(len(timeline.pull(0.1)), 1)

    def test_a_missing_media_is_noted_and_stays_silent(self):
        def broken(_voice):
            raise sound_common.SoundUnavailable("media 9 is not in the archives")

        notes = []
        with mock.patch.object(sounds_117.wwise_bank, "event_playback",
                               return_value=(self.items, [])):
            self.library.clip = broken
            prepared = self.library.prepare(36193, notes)
        prepared.warm(0.05)
        self.assertIn("media 9 is not in the archives", notes[0])
        self.assertEqual(prepared.timeline(0.0).pull(0.1), [])

    def test_an_audio_asset_that_is_not_there_is_reported(self):
        notes = []
        self.assertIsNone(self.library.prepare(404, notes))
        self.assertIn("not in", notes[0])


class FakeBrowser:
    entries = {}

    def __init__(self):
        self.app = type("App", (), {"install_path": ""})()
        self.current_cfg_path = "shared/build/top.cfg"

    def _entry_bytes(self, _path):
        return None

    def _read_entry(self, path):
        return "TOP" if path.endswith("top.cfg") else "PART"

    def _package_sequence(self, _cfg):
        return 1000


class FakeViewer:
    model = None

    def __init__(self):
        self.loader = None
        self.reason = ""

    def set_sound_source(self, loader, reason=""):
        self.loader, self.reason = loader, reason


class AttachTest(unittest.TestCase):
    def test_attach_hands_the_viewer_a_loader(self):
        class Library:
            def sound_set(self, texts, picked, actors=()):
                return ("SET", texts, picked)

        viewer = FakeViewer()
        with mock.patch.object(sounds_117, "library_for", return_value=Library()):
            sounds_117.attach_viewer(FakeBrowser(), viewer, "shared/build/top.cfg")
        self.assertIn("Building sounds, 1 part", viewer.reason)
        self.assertEqual(viewer.loader(),
                         ("SET", [("shared/build/top.cfg", "TOP")], 1000))

    def test_a_preview_without_a_cfg_gets_no_loader(self):
        viewer = FakeViewer()
        browser = FakeBrowser()
        browser.current_cfg_path = ""
        sounds_117.attach_viewer(browser, viewer, "data/x.rdm")
        self.assertIsNone(viewer.loader)
        self.assertIn("no cfg", viewer.reason)


INSTALL = r"C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana"


@unittest.skipUnless(os.path.isfile(os.path.join(INSTALL, sounds_117.EXE_RELATIVE)),
                     "Anno 117 is not installed here")
class RealGame117Test(unittest.TestCase):
    """The chain against the shipped game: OBJ_Active -> event -> media."""

    @classmethod
    def setUpClass(cls):
        import anno_rda_extract as core
        cls.core = core
        cls.install = core.Install.detect("117", INSTALL)
        refs = core.load_order(cls.install, "index", lambda _m: None)
        cls.readers = {}
        archives = {}
        for ref in refs:
            cls.readers[ref.name] = core.Reader(path=ref.path, name=ref.name)
            archives[ref.name] = core.parse_rda(cls.readers[ref.name], ref.name)
        cls.entries, _w, _r = core.merged_view(refs, lambda ref: archives[ref.name])
        cls.library = sounds_117.SoundLibrary(
            cls.entries, cls._read, cls.install.root, "")

    @classmethod
    def tearDownClass(cls):
        for reader in cls.readers.values():
            reader.close()

    @classmethod
    def _read(cls, path):
        pair = cls.entries.get(path.lower())
        if not pair:
            return None
        archive, entry = pair
        return cls.core.entry_bytes(cls.readers[archive], entry)

    def test_the_warehouse_active_loop_resolves(self):
        name, event, looping = self.library.audio()[36193]
        self.assertEqual(name, "evt_bld_rom_log_warehouse_lp_start")
        self.assertEqual((event, looping), (3078204891, True))
        text = self._read(WAREHOUSE).decode("utf-8", "replace")
        sound_set = self.library.sound_set([(WAREHOUSE, text)])
        self.assertEqual([row["kind"] for row in sound_set.rows], ["OBJ_Active"])
        self.assertEqual(len(sound_set.ambient), 1)
        self.assertEqual(sound_set.notes, [])

    def test_all_banks_parse(self):
        banks = self.library.banks()
        self.assertEqual(len(banks), 6)
        self.assertEqual([bank.hirc_error for bank in banks], [""] * 6)
        self.assertGreater(sum(len(bank.objects) for bank in banks), 100000)

    def test_a_117_medium_decodes_without_loss(self):
        items, notes = wwise_bank.event_playback(self.library.banks(), 3078204891)
        self.assertEqual(notes, [])
        voices = list(sound_common.voices(items))
        self.assertGreater(len(voices), 0)
        data, where = self.library.media(voices[0])
        decoder = wwise_vorbis.WwiseVorbisDecoder(data, self.library.codebooks())
        samples = decoder.decode()
        self.assertGreater(len(samples), 0)
        self.assertEqual(decoder.stats["unread_tail"], 0)
        self.assertTrue(where)

    def test_a_single_mode_medium_is_not_silent(self):
        # Harbor repair crane, 6 kHz mono, one Vorbis mode: read with a
        # 0-bit mode field it decoded to silence with every packet unread.
        data = self._read(sounds_117.MEDIA_ROOT + "990736396.wem")
        self.assertIsNotNone(data)
        decoder = wwise_vorbis.WwiseVorbisDecoder(data, self.library.codebooks())
        self.assertEqual(len(decoder.modes), 1)
        samples = decoder.decode()
        self.assertEqual(decoder.stats["unread_tail"], 0)
        self.assertGreater(max(abs(value) for value in samples), 1000)

    def test_a_sequence_sound_becomes_a_cue(self):
        path = ("shared/base/graphics/roman/buildings/harbor/kontor_01/props/"
                "large_door_single_animated_01.cfg")
        pair = self.entries.get(path)
        self.assertIsNotNone(pair, path)
        text = self._read(path).decode("utf-8", "replace")
        with_sounds = [sequence for sequence in cfg_text.cfg_sequences(text)
                       if sequence["sounds"]]
        self.assertTrue(with_sounds)
        sound_set = self.library.sound_set([(path, text)],
                                           picked_sequence=with_sounds[0]["id"])
        self.assertEqual([cue.guid for cue in sound_set.cues],
                         [sound["guid"] for sound in with_sounds[0]["sounds"]])
        self.assertEqual(len(sound_set.events), len(sound_set.cues))


if __name__ == "__main__":
    unittest.main()
