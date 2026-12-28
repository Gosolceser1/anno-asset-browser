import json
import os
import struct
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import glb_animation
import rdm_animation


def _block(data, payload, stride):
    """Append a count/stride header plus payload; return payload offset."""
    data.extend(struct.pack("<II", len(payload) // stride, stride))
    at = len(data)
    data.extend(payload)
    return at


def _string(data, text):
    raw = text.encode("utf-8")
    return _block(data, raw, 1)


def synthetic_animation(duration_ms=1000, rate=15):
    data = bytearray(b"RDM\x01")
    data.extend(b"\x00" * (0x1C - len(data)))
    struct.pack_into("<I", data, 4, 0x14)
    name_at = _string(data, "root")

    keys = bytearray()
    for i, (time, translation) in enumerate(((0.0, (0.0, 0.0, 0.0)),
                                             (1.0, (1.0, 2.0, 3.0)))):
        keys.extend(struct.pack("<4f", 0.0, 0.0, 0.0, 1.0))
        keys.extend(struct.pack("<3f", *translation))
        keys.extend(struct.pack("<f", time))
    keys_at = _block(data, bytes(keys), 32)

    track = bytearray(struct.pack("<II", name_at, keys_at))
    track.extend(b"\x00" * 16)
    tracks_at = _block(data, bytes(track), 24)

    anim = bytearray(struct.pack("<IIII", 0, tracks_at, duration_ms, rate))
    anim.extend(b"\x00" * 32)
    anim_at = _block(data, bytes(anim), 48)

    root = bytearray(48)
    struct.pack_into("<I", root, 16, anim_at)
    root_at = _block(data, bytes(root), 48)
    struct.pack_into("<I", data, 0x10, root_at)
    return bytes(data)


class RdmAnimationTests(unittest.TestCase):
    def test_parses_tracks_and_samples(self):
        animation = rdm_animation.parse_animation(synthetic_animation())
        self.assertAlmostEqual(animation.duration, 1.0)
        self.assertEqual(animation.sample_rate, 15)
        self.assertEqual(len(animation.tracks), 1)
        track = animation.tracks[0]
        self.assertEqual(track.name, "root")
        rotation, translation = animation.sample_track(track, 0.5)
        # The sampler negates w (0x142399210); q and -q are one rotation.
        self.assertEqual(tuple(map(abs, rotation)), (0.0, 0.0, 0.0, 1.0))
        self.assertEqual(translation, (0.5, 1.0, 1.5))

    @staticmethod
    def _keys(*times, turn=0.0, room=0):
        return b"".join(struct.pack("<8f", turn, 0.0, 0.0, 1.0, at, 0.0, 0.0, at) + bytes(room)
                        for at in times)

    def test_a_track_skips_what_lies_between_its_keys(self):
        for room in (0, 8):
            keys = self._keys(0.0, 0.5, 0.5, room=room)
            track = rdm_animation._track("hip", "<", keys, 32 + room)
            self.assertEqual(track.times, [0.0, 0.5, 0.5])
            self.assertEqual(track.rotations, [(0.0, 0.0, 0.0, 1.0)] * 3)
            self.assertEqual(track.translations, [(at, 0.0, 0.0) for at in track.times])
        self.assertEqual(rdm_animation._track("hip", "<", b"", 32).times, [])

    def test_a_damaged_key_is_named(self):
        for keys, fault in ((self._keys(0.0, 1.0, 0.5), "hip: key 2 at 0.5 s goes back"),
                            (self._keys(0.0) + self._keys(1.0, turn=float("nan")),
                             "hip: key 1 is not finite"),
                            (self._keys(0.0, float("inf")), "hip: key 1 is not finite")):
            with self.assertRaises(rdm_animation.RdmAnimationError) as refused:
                rdm_animation._track("hip", "<", keys, 32)
            self.assertEqual(str(refused.exception), fault)

    def test_rejects_a_model_rdm(self):
        with self.assertRaises(rdm_animation.RdmAnimationError):
            rdm_animation.parse_animation(b"RDM\x01" + b"\x00" * 40)


class GlbAnimationTests(unittest.TestCase):
    def _static_glb(self):
        doc = {
            "asset": {"version": "2.0"},
            "buffers": [{"byteLength": 0}],
            "nodes": [{"name": "root"}],
            "skins": [{"joints": [0]}],
            "scenes": [{"nodes": [0]}],
            "scene": 0,
        }
        payload = json.dumps(doc).encode("utf-8")
        payload += b" " * ((4 - len(payload) % 4) % 4)
        body = struct.pack("<II", len(payload), 0x4E4F534A) + payload
        return struct.pack("<III", 0x46546C67, 2, 12 + len(body)) + body

    def test_merges_tracks_onto_skin_joints(self):
        glb, animation = glb_animation.animated_glb(
            self._static_glb(), synthetic_animation())
        doc, _binary, _chunks = glb_animation.read_glb(glb)
        self.assertEqual(len(doc["animations"]), 1)
        self.assertEqual(len(doc["animations"][0]["channels"]), 2)
        self.assertEqual(len(doc["animations"][0]["samplers"]), 2)
        self.assertEqual(animation.tracks[0].name, "root")


if __name__ == "__main__":
    unittest.main()

def multi_record_animation():
    """Two animation records: body (1 s, 15 Hz) then prop (2 s, 30 Hz)."""
    data = bytearray(b"RDM\x01")
    data.extend(b"\x00" * (0x1C - len(data)))
    struct.pack_into("<I", data, 4, 0x14)
    records = []
    for name, duration_ms, rate, track_name, translation in (
            ("body", 1000, 15, "root", (1.0, 0.0, 0.0)),
            ("prop", 2000, 30, "pen", (0.0, 2.0, 0.0))):
        name_at = _string(data, track_name)
        keys = bytearray()
        for time, xyz in ((0.0, (0.0, 0.0, 0.0)), (duration_ms / 1000.0, translation)):
            keys.extend(struct.pack("<4f", 0.0, 0.0, 0.0, 1.0))
            keys.extend(struct.pack("<3f", *xyz))
            keys.extend(struct.pack("<f", time))
        keys_at = _block(data, bytes(keys), 32)
        track = bytearray(struct.pack("<II", name_at, keys_at))
        track.extend(b"\x00" * 16)
        tracks_at = _block(data, bytes(track), 24)
        mesh_at = _string(data, name)
        anim = bytearray(struct.pack("<IIII", mesh_at, tracks_at, duration_ms, rate))
        anim.extend(b"\x00" * 32)
        records.append(bytes(anim))
    anim_at = _block(data, b"".join(records), 48)
    root = bytearray(48)
    struct.pack_into("<I", root, 16, anim_at)
    root_at = _block(data, bytes(root), 48)
    struct.pack_into("<I", data, 0x10, root_at)
    return bytes(data)


class MultiRecordTests(unittest.TestCase):
    def test_tracks_are_the_union_with_the_first_record_winning(self):
        animation = rdm_animation.parse_animation(multi_record_animation())
        # The viewer binds by joint name, so a later record's distinct track
        # is kept; a repeated name stays record 0's.
        self.assertEqual([track.name for track in animation.tracks], ["root", "pen"])
        self.assertEqual(animation.record_name, "body")
        self.assertEqual(animation.sample_rate, 15)
        # The file's duration is its longest record's (the cfg's EndTime base).
        self.assertAlmostEqual(animation.duration, 2.0)

    def test_other_records_are_kept_separately(self):
        animation = rdm_animation.parse_animation(multi_record_animation())
        self.assertEqual([(record.name, record.duration, record.sample_rate,
                           [track.name for track in record.tracks])
                          for record in animation.records],
                         [("body", 1.0, 15, ["root"]), ("prop", 2.0, 30, ["pen"])])

    def test_a_later_part_takes_its_mesh_record(self):
        animation = rdm_animation.parse_animation(multi_record_animation())
        self.assertEqual(animation.record_for("prop").name, "prop")
        self.assertEqual(animation.record_for("missing").name, "body")
        self.assertEqual(animation.record_for("").name, "body")

class ClipResolutionTests(unittest.TestCase):
    """A CFG that names a clip the build moved (117 lean/combat etc.)."""

    def browser(self, shipped, blobs, game="117"):
        import anno_asset_browser
        from types import SimpleNamespace

        class Fake(anno_asset_browser.AssetBrowser):
            def __init__(self):
                self.app = SimpleNamespace(game=game)
                self.entries = {path: ("a.rda", path) for path in shipped}
                self._blobs = blobs

            def _read_bytes(self, archive, entry):
                return self._blobs[entry]

        return Fake()

    def test_a_relocated_rdm_is_resolved_by_file_name(self):
        shipped = "data/base/graphics/library/wildlife/birds/swan/anim/swan_walk_01.rdm"
        browser = self.browser([shipped], {shipped: synthetic_animation()})
        clip, path = browser._load_cfg_clip(
            "data/base/graphics/celtic/water/swan.cfg",
            "data\\base\\graphics\\roman\\units\\wildlife\\swan\\anim\\swan_walk_01.rdm")
        self.assertEqual(path, shipped)
        self.assertIsNotNone(clip)

    def test_a_clip_many_people_play_is_read_once(self):
        shipped = "data/graphics/anim/walk_01.rdm"
        for game in ("1800", "117"):
            with self.subTest(game=game):
                browser = self.browser([shipped], {shipped: synthetic_animation()}, game)
                clips = [browser._load_cfg_clip(f"data/graphics/units/{n}.cfg", shipped)[0]
                         for n in range(3)]
                self.assertIs(clips[0], clips[1])
                self.assertIs(clips[0], clips[2])

    def test_an_fbx_reference_finds_the_shipped_rdm(self):
        shipped = "data/base/graphics/library/animations/normal/free/idle_01.rdm"
        browser = self.browser([shipped], {shipped: synthetic_animation()})
        clip, path = browser._load_cfg_clip(
            "data/base/graphics/units/a.cfg",
            "data/base/graphics/library/animations/lean/free/idle_01.fbx")
        self.assertEqual(path, shipped)
        self.assertIsNotNone(clip)

    def test_an_ambiguous_relocation_stays_unresolved(self):
        muscular = "data/base/graphics/library/animations/muscular/story/x_01.rdm"
        plus = "data/base/graphics/library/animations/plus/story/x_01.rdm"
        browser = self.browser([muscular, plus],
                               {muscular: synthetic_animation(),
                                plus: synthetic_animation()})
        clip, path = browser._load_cfg_clip(
            "data/base/graphics/units/a.cfg",
            "data/base/graphics/library/animations/lean/story/x_01.rdm")
        self.assertEqual((clip, path), (None, ""))

    def test_a_literal_path_still_wins(self):
        literal = "data/base/graphics/anim/idle_01.rdm"
        other = "data/base/graphics/other/idle_01.rdm"
        browser = self.browser([literal, other],
                               {literal: synthetic_animation(),
                                other: synthetic_animation()})
        _clip, path = browser._load_cfg_clip(
            "data/base/graphics/units/a.cfg", "data/base/graphics/anim/idle_01.rdm")
        self.assertEqual(path, literal)

INSTALL_117 = r"C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana"


@unittest.skipUnless(os.path.isfile(os.path.join(INSTALL_117, "Bin", "Win64", "Anno117.exe")),
                     "Anno 117 is not installed here")
class RealAnimationTest(unittest.TestCase):
    """The reader against two shipped multi-record clips."""

    @classmethod
    def setUpClass(cls):
        import anno_rda_extract as core
        cls.core = core
        install = core.Install.detect("117", INSTALL_117)
        refs = core.load_order(install, "index", lambda _m: None)
        cls.readers = {}
        archives = {}
        for ref in refs:
            cls.readers[ref.name] = core.Reader(path=ref.path, name=ref.name)
            archives[ref.name] = core.parse_rda(cls.readers[ref.name], ref.name)
        cls.entries, _w, _r = core.merged_view(refs, lambda ref: archives[ref.name])

    @classmethod
    def tearDownClass(cls):
        for reader in cls.readers.values():
            reader.close()

    def clip(self, path):
        archive, entry = self.entries[path]
        return rdm_animation.parse_animation(
            self.core.entry_bytes(self.readers[archive], entry))

    def test_a_bear_animation_keeps_its_body_record(self):
        clip = self.clip("data/base/graphics/library/wildlife/_old/bear_brown/"
                         "anim/bear_brown_dead_loop_01.rdm")
        # 31 records: the body first, then one 1-track record per footstep
        # marker. The game binds the first record to the model.
        self.assertEqual(len(clip.records), 31)
        self.assertEqual(clip.record_name, "brown_bear_LOD2")
        self.assertEqual(len(clip.records[0].tracks), 30)
        # The union adds the one helper name the body record lacks (the
        # footstep marker); a name both repeat stays the body's.
        self.assertEqual(len(clip.tracks), 31)

    def test_a_wolf_animation_does_not_merge_its_second_record(self):
        clip = self.clip("data/base/graphics/library/wildlife/_old/husky/"
                         "animations/husky_wolf_sitting_01.rdm")
        self.assertEqual([record.name for record in clip.records],
                         ["wolf_LOD_2", "Bip01"])
        self.assertEqual(len(clip.tracks), 34)
        self.assertEqual(len(clip.records[1].tracks), 1)

