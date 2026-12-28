"""Object sounds: Wwise Vorbis decoding, bank graph, timeline, mixer, registry.

Synthetic data throughout; the one test that reads the installed Anno 1800
(PCM/Vorbis twins of the same source in bank 3315413841) is skipped when the
game is not installed.
"""
import array
import math
import os
import random
import struct
import sys
import unittest
from fractions import Fraction

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
import sound_output  # noqa: E402
import sound_common  # noqa: E402
import sound_random  # noqa: E402
import sounds_1800  # noqa: E402
import viewer_sound  # noqa: E402
import wwise_bank  # noqa: E402
import wwise_vorbis  # noqa: E402


# A made-up engine: the real numbers are read from each game's program.
ENGINE = sound_random.Numbers(
    factor=6364136223846793005, step=1, shift=33, scale=1.0 / 2 ** 31,
    percent_scale=100.0 / 2 ** 31, half=0.5, plain_weight=50000,
    trigger_minimum=0.001, skips_missing=True,
    picks_ahead=False)


def engine(seed=4):
    return sound_random.Session(ENGINE, seed)


class BitWriter:
    """LSB-first, the order BitReader reads."""

    def __init__(self):
        self.bits = []

    def put(self, value, count):
        for i in range(count):
            self.bits.append((value >> i) & 1)
        return self

    def tobytes(self):
        data = bytearray((len(self.bits) + 7) // 8)
        for i, bit in enumerate(self.bits):
            data[i >> 3] |= bit << (i & 7)
        return bytes(data)


def packed_book(dimensions, lengths, lookup=None):
    """A codebook in the Wwise packed layout (unordered, not sparse)."""
    w = BitWriter().put(dimensions, 4).put(len(lengths), 14).put(0, 1)
    w.put(5, 3).put(0, 1)
    for length in lengths:
        w.put(length - 1, 5)
    if lookup is None:
        w.put(0, 1)
    else:
        minimum, delta, value_bits, values = lookup
        w.put(1, 1).put(minimum, 32).put(delta, 32).put(value_bits - 1, 4).put(0, 1)
        for value in values:
            w.put(value, value_bits)
    return w.tobytes()


class BitReaderTest(unittest.TestCase):
    def test_reads_lsb_first_and_flags_end_of_packet(self):
        reader = wwise_vorbis.BitReader(bytes([0b10110101, 0xFF]))
        self.assertEqual(reader.read(3), 0b101)
        self.assertEqual(reader.read(5), 0b10110)
        self.assertEqual(reader.read(8), 0xFF)
        with self.assertRaises(wwise_vorbis.EndOfPacket):
            reader.read(1)


class CodebookTest(unittest.TestCase):
    def test_codewords_follow_the_spec_assignment(self):
        # Vorbis I spec 3.2.1 example: lengths 2 4 4 4 4 2 3 3.
        codes = wwise_vorbis._assign_codewords([2, 4, 4, 4, 4, 2, 3, 3])
        self.assertEqual([codes[i] for i in range(8)],
                         [(0b00, 2), (0b0100, 4), (0b0101, 4), (0b0110, 4),
                          (0b0111, 4), (0b10, 2), (0b110, 3), (0b111, 3)])

    def test_packed_book_round_trip_and_decode(self):
        lengths = [2, 4, 4, 4, 4, 2, 3, 3]
        blob = packed_book(1, lengths)
        book, size = wwise_vorbis.parse_packed_codebook(blob)
        self.assertEqual(book.lengths, lengths)
        # The library sizes each book bits // 8 + 1 bytes.
        self.assertEqual(size, (4 + 14 + 1 + 3 + 1 + 5 * 8 + 1) // 8 + 1)
        self.assertEqual(sum(Fraction(1, 2 ** n) for n in lengths), 1)
        # Codeword 0110 (entry 3) sent MSB-first in an LSB-first stream.
        stream = BitWriter()
        for bit in (0, 1, 1, 0):
            stream.put(bit, 1)
        stream.put(1, 1).put(0, 1)          # codeword 10 -> entry 5
        reader = wwise_vorbis.BitReader(stream.tobytes())
        self.assertEqual(book.decode_scalar(reader), 3)
        self.assertEqual(book.decode_scalar(reader), 5)

    def test_lookup1_vectors(self):
        one = 0x60000000 | (788 << 21) | 1      # float32_unpack -> 1.0
        self.assertEqual(wwise_vorbis.float32_unpack(one), 1.0)
        zero = (788 << 21)
        lengths = [2, 2, 2, 2]
        blob = packed_book(2, lengths, (zero, one, 2, [0, 3]))
        book, _size = wwise_vorbis.parse_packed_codebook(blob)
        self.assertEqual(wwise_vorbis.lookup1_values(4, 2), 2)
        self.assertEqual(book.vectors, [(0.0, 0.0), (3.0, 0.0), (0.0, 3.0), (3.0, 3.0)])

    def test_library_cache_layout_round_trips(self):
        blobs = [b"\x01\x02", b"", b"\x03\x04\x05"]
        self.assertEqual(sound_common.unpack_blobs(sound_common.pack_blobs(blobs)), blobs)
        with self.assertRaises(ValueError):
            sound_common.unpack_blobs(b"\x00\x00\x00\x00\x09\x00\x00\x00")

    def test_blob_spans_must_match_book_sizes(self):
        book = packed_book(1, [1, 1])
        image = book + book
        self.assertEqual(wwise_vorbis._blobs_from_offsets(
            image, [0, len(book), 2 * len(book)]), [book, book])
        self.assertIsNone(wwise_vorbis._blobs_from_offsets(
            image + b"\0", [0, len(book) + 1, 2 * len(book) + 1]))


class TransformTest(unittest.TestCase):
    def test_dct4_matches_direct_sum(self):
        rng = random.Random(4)
        for m in (8, 64, 256):
            x = [rng.uniform(-1, 1) for _ in range(m)]
            ref = [sum(x[k] * math.cos(math.pi / m * (n + .5) * (k + .5)) for k in range(m))
                   for n in range(m)]
            got = wwise_vorbis._dct4(x, m, {})
            self.assertLess(max(abs(a - b) for a, b in zip(ref, got)), 1e-9)

    def test_imdct_matches_libvorbis_definition(self):
        rng = random.Random(5)
        n = 64
        spectrum = [rng.uniform(-1, 1) for _ in range(n // 2)]
        ref = [sum(spectrum[k] * math.cos(2 * math.pi / n * (i + .5 + n / 4) * (k + .5))
                   for k in range(n // 2)) for i in range(n)]
        decoder = wwise_vorbis.WwiseVorbisDecoder.__new__(wwise_vorbis.WwiseVorbisDecoder)
        decoder._imdct_tables = {}
        got = decoder._imdct(spectrum, n)
        self.assertLess(max(abs(a - b) for a, b in zip(ref, got)), 1e-9)

    def test_windows_are_power_complementary(self):
        decoder = wwise_vorbis.WwiseVorbisDecoder.__new__(wwise_vorbis.WwiseVorbisDecoder)
        decoder._windows = {}
        decoder.blocksize_short, decoder.blocksize_long = 256, 2048
        long_window = decoder._window(2048, 1, 1)
        for i in range(1024):
            self.assertAlmostEqual(long_window[i] ** 2 + long_window[1024 + i] ** 2, 1.0)
        mixed = decoder._window(2048, 0, 1)
        self.assertEqual(mixed[0], 0.0)              # short neighbour: slope starts at n/4 - 64
        self.assertEqual(mixed[700], 1.0)

    def test_floor_table_ends(self):
        table = wwise_vorbis.FLOOR1_INVERSE_DB
        self.assertAlmostEqual(table[0], 1.0649863e-07, delta=1e-13)
        self.assertAlmostEqual(table[255], 1.0)

    def test_render_line_truncates_towards_zero(self):
        curve = [0] * 6
        # Spec 9.2.7: dy -7 over 5 -> base int(-7/5) = -1 (not floor's -2),
        # the remainder 2/5 adds the extra -1 steps at x = 3.
        wwise_vorbis.WwiseVorbisDecoder._render_line(0, 10, 5, 3, curve, 6)
        self.assertEqual(curve[:5], [10, 9, 8, 6, 5])


class WemHeaderTest(unittest.TestCase):
    def test_pcm_wem_decodes(self):
        samples = array.array("h", [0, 1000, -1000, 32767])
        fmt = struct.pack("<HHIIHHHHI", 0xFFFE, 2, 48000, 192000, 4, 16, 6, 0, 0x41)
        body = samples.tobytes()
        data = (b"RIFF" + struct.pack("<I", 4 + 8 + len(fmt) + 8 + len(body)) + b"WAVE"
                + b"fmt " + struct.pack("<I", len(fmt)) + fmt
                + b"data" + struct.pack("<I", len(body)) + body)
        info, pcm = wwise_vorbis.decode_wem(data, library=None)
        self.assertEqual(info.codec, "pcm")
        self.assertEqual((info.channels, info.sample_rate), (2, 48000))
        self.assertEqual(list(pcm), list(samples))


# --------------------------------------------------------------- banks
def _node_base(parent=0, props=None, ranged=None, bus=0):
    props = props or {}
    ranged = ranged or {}
    out = struct.pack("<BB", 0, 0) + b"\0" + struct.pack("<II", bus, parent) + b"\0"
    out += bytes([len(props)]) + bytes(props) + b"".join(
        struct.pack("<f", v) if isinstance(v, float) else struct.pack("<I", v)
        for v in props.values())
    out += bytes([len(ranged)]) + bytes(ranged) + b"".join(
        struct.pack("<ff", *v) for v in ranged.values())
    out += b"\0"                          # positioning
    out += b"\0" + struct.pack("<I", 0)  # aux bits, reflections bus
    out += b"\0" * 6                      # adv settings
    out += b"\0\0"                        # state props, state groups (var 0)
    out += struct.pack("<H", 0)           # rtpc
    return out


def _sound(sid, source, parent, props=None, stream=0, bus=0):
    return 2, struct.pack("<IIBIIB", sid, 0x00040001, stream, source, 0, 0) \
        + _node_base(parent, props, bus=bus)


def _bus(bid, parent_bus, props, tail=b"\0" * 9):
    """A Bus object: id, parent bus, device shareset on a root bus, the
    property bundle and a stand-in for the rest of the object."""
    out = struct.pack("<II", bid, parent_bus)
    if parent_bus == 0:
        out += struct.pack("<I", 0xABCD)
    out += bytes([len(props)]) + bytes(props) + b"".join(
        struct.pack("<f", v) for v in props.values())
    return 8, out + tail


def _bus_bank(objects):
    return wwise_bank.Bank(_bank(objects, {}), "1355168291.bnk")


def _bank(objects, media):
    hirc = struct.pack("<I", len(objects))
    for kind, body in objects:
        hirc += struct.pack("<BI", kind, len(body)) + body
    data = b""
    didx = b""
    for mid, blob in media.items():
        didx += struct.pack("<III", mid, len(data), len(blob))
        data += blob
    out = b"BKHD" + struct.pack("<III", 12, 0x87, 7) + b"\0" * 4
    out += b"DIDX" + struct.pack("<I", len(didx)) + didx
    out += b"DATA" + struct.pack("<I", len(data)) + data
    out += b"HIRC" + struct.pack("<I", len(hirc)) + hirc
    return out


def demo_bank():
    ranseq = (5, struct.pack("<I", 30) + _node_base(40, {wwise_bank.PROP_VOLUME: -6.0},
                                                    {wwise_bank.PROP_VOLUME: (-2.0, 0.0)})
              + struct.pack("<HHHfffHBBBB", 0, 0, 0, 2000.0, 0.0, 0.0, 1, 3, 0, 0, 8)
              + struct.pack("<III", 2, 21, 22)
              + struct.pack("<HIiIi", 2, 21, 50000, 22, 50000))
    mixer = (7, struct.pack("<I", 40) + _node_base(0, {wwise_bank.PROP_VOLUME: -10.0})
             + struct.pack("<II", 1, 30))
    layer = (9, struct.pack("<I", 50) + _node_base(0) + struct.pack("<III", 2, 30, 23)
             + struct.pack("<I", 0) + b"\0")
    action = (3, struct.pack("<IHIB", 60, 0x0403, 50, 0) + b"\0\0" + b"\0" + struct.pack("<I", 7))
    stop = (3, struct.pack("<IHIB", 61, 0x0103, 50, 0) + b"\0\0" + b"\0\0\0")
    event = (4, struct.pack("<I", 70) + b"\x02" + struct.pack("<II", 60, 61))
    objects = [_sound(21, 1001, 30), _sound(22, 1002, 30),
               _sound(23, 1003, 50, {wwise_bank.PROP_LOOP: 0}), ranseq, mixer, layer,
               action, stop, event]
    return wwise_bank.Bank(_bank(objects, {1001: b"aa", 1002: b"bbb", 1003: b"c"}), "demo")


class BankTest(unittest.TestCase):
    def test_objects_and_media(self):
        bank = demo_bank()
        self.assertEqual(bank.bank_id, 7)
        self.assertEqual(bank.media_bytes(1002), b"bbb")
        self.assertIsNone(bank.media_bytes(9))
        self.assertEqual(bank.objects[30]["transition_mode"], 3)
        self.assertEqual(bank.objects[70]["actions"], [60, 61])

    def test_event_playback_tree(self):
        items, notes = wwise_bank.event_playback([demo_bank()], 70)
        self.assertEqual(notes, ["action type 0x0103 not played"])
        (delay, layer), = items
        self.assertEqual(delay, 0.0)
        sequence, looped = layer
        self.assertIsInstance(sequence, wwise_bank.Sequence)
        self.assertTrue(sequence.continuous and sequence.random)
        self.assertEqual([item.source_id for _w, item in sequence.choices], [1001, 1002])
        # -6 dB on the container plus -10 dB on its actor-mixer parent.
        self.assertEqual(sequence.choices[0][1].volume_db, -16.0)
        self.assertEqual(sequence.choices[0][1].volume_ranges, [(-2.0, 0.0)])
        self.assertEqual((looped.source_id, looped.loop), (1003, 0))

    def test_size_mismatch_is_an_error(self):
        kind, body = _sound(21, 1001, 0)
        with self.assertRaises(wwise_bank.BankError):
            wwise_bank.Bank(_bank([(kind, body + b"\0")], {}), "bad")

    def test_other_bank_versions_keep_media(self):
        raw = bytearray(_bank([_sound(21, 1001, 0)], {1001: b"zz"}))
        raw[8:12] = struct.pack("<I", 0x84)
        bank = wwise_bank.Bank(bytes(raw), "old")
        self.assertIn("0x84", bank.hirc_error)
        self.assertEqual(bank.media_bytes(1001), b"zz")


class BusTest(unittest.TestCase):
    """1800 mixing buses, read from the v0x87 Init bank."""

    def _buses(self):
        return _bus_bank([
            _bus(900, 0, {0x05: 10.0}),                      # master, BusVolume +10
            _bus(901, 900, {0x05: 4.0, 0x00: -1.0}),         # BusVolume +4, Volume -1
            _bus(902, 901, {0x05: 19.0, 0x13: -16.0}),       # aux send ignored
            (1, struct.pack("<I", 950) + b"\0" * 3),        # a state: skipped
        ])

    def test_buses_are_read_with_their_parents_and_volumes(self):
        bank = self._buses()
        self.assertEqual(bank.hirc_error, "")
        self.assertEqual(sorted(bank.objects), [900, 901, 902])
        self.assertEqual(bank.objects[902]["parent_bus"], 901)
        self.assertEqual(bank.objects[901]["props"]["bus_volume"], 4.0)
        self.assertEqual(bank.skipped_types, {1: 1})

    def test_a_bus_chain_adds_volume_and_bus_volume_up_to_the_master(self):
        self.assertEqual(wwise_bank.bus_chain_db(self._buses().objects, 902), 32.0)
        self.assertEqual(wwise_bank.bus_chain_db(self._buses().objects, 12345), 0.0)

    def test_a_voice_takes_its_output_bus_chain_and_node_gains(self):
        mixer = (7, struct.pack("<I", 40)
                 + _node_base(0, {wwise_bank.PROP_VOLUME: -10.0, 0x06: 2.0}, bus=902)
                 + struct.pack("<II", 1, 21))
        action = (3, struct.pack("<IHIB", 60, 0x0403, 21, 0) + b"\0\0" + b"\0"
                  + struct.pack("<I", 7))
        event = (4, struct.pack("<I", 70) + b"\x01" + struct.pack("<I", 60))
        sound = _sound(21, 1001, 40, {wwise_bank.PROP_VOLUME: -6.0, 0x18: -3.0})
        bank = wwise_bank.Bank(_bank([sound, mixer, action, event], {1001: b"a"}), "sfx")
        (_delay, voice), = wwise_bank.event_playback([bank, self._buses()], 70)[0]
        # Node volumes -6 - 10, MakeUpGain +2, OutputBusVolume -3, then the
        # bus chain 902 -> 901 -> 900: +19 + (4 - 1) + 10.
        self.assertEqual(voice.volume_db, -17.0 + 32.0)
        (_delay, alone), = wwise_bank.event_playback([bank], 70)[0]
        self.assertEqual(alone.volume_db, -17.0)


# ------------------------------------------------------- timeline/mixer
def clip(frames, value=1000):
    return sound_output.Clip(frames, array.array("h", [value] * (2 * frames)))


class TimelineTest(unittest.TestCase):
    def test_infinite_voice_repeats_lazily(self):
        bank = demo_bank()
        voice = wwise_bank.Voice(bank.objects[23], loop=0)
        timeline = sound_output.EventTimeline([(0.0, voice)], lambda v: clip(48000))
        starts = [p.start for p in timeline.pull(3.5)]
        self.assertEqual(starts, [0.0, 1.0, 2.0, 3.0])
        self.assertEqual([p.start for p in timeline.pull(5.0)], [4.0])

    def test_delay_transition_is_in_milliseconds(self):
        items, _notes = wwise_bank.event_playback([demo_bank()], 70)
        sequence = items[0][1][0]
        timeline = sound_output.EventTimeline([(0.0, sequence)], lambda v: clip(24000),
                                              session=engine())
        starts = [round(p.start, 3) for p in timeline.pull(8.0)]
        # 0.5 s clips, 2000 ms delay between them.
        self.assertEqual(starts, [0.0, 2.5, 5.0, 7.5])

    def test_trigger_rate_starts_on_the_rate(self):
        items, _notes = wwise_bank.event_playback([demo_bank()], 70)
        sequence = items[0][1][0]
        sequence.transition_mode = sound_output.TRANSITION_TRIGGER_RATE
        timeline = sound_output.EventTimeline([(0.0, sequence)], lambda v: clip(240000),
                                              session=engine())
        self.assertEqual([round(p.start, 3) for p in timeline.pull(7.0)], [0.0, 2.0, 4.0, 6.0])

    def test_avoid_repeat_alternates_two_items(self):
        items, _notes = wwise_bank.event_playback([demo_bank()], 70)
        sequence = items[0][1][0]
        clips = {21: clip(10, 1), 22: clip(10, 2)}
        timeline = sound_output.EventTimeline([(0.0, sequence)],
                                              lambda v: clips[v.sound_id], session=engine())
        picks = [p.clip.samples[0] for p in timeline.pull(30.0)]
        self.assertTrue(all(a != b for a, b in zip(picks, picks[1:])))


class MixerTest(unittest.TestCase):
    def test_mix_applies_gain_and_offset(self):
        voice = wwise_bank.Voice({"id": 1, "source_id": 1, "stream_type": 0, "plugin": 0},
                                 delay=0.5, loop=1, volume_db=-6.0)
        timeline = sound_output.EventTimeline([(0.0, voice)], lambda v: clip(48000, 10000))
        mixer = sound_output.Mixer([timeline], volume=2.0)
        block = mixer.render(48000)
        self.assertEqual(block[0], 0)
        expected = int(10000 * 10 ** (-6 / 20) * 2.0)
        self.assertEqual(block[2 * 24000], expected)
        self.assertEqual(block[-1], expected)
        tail = mixer.render(48000)
        self.assertEqual(tail[2 * 23999], expected)
        self.assertEqual(tail[2 * 24000], 0)
        self.assertEqual(mixer.active, [])

    def test_mix_clips_to_int16(self):
        voice = wwise_bank.Voice({"id": 1, "source_id": 1, "stream_type": 0, "plugin": 0})
        timeline = sound_output.EventTimeline([(0.0, voice)], lambda v: clip(100, 30000))
        self.assertEqual(sound_output.Mixer([timeline], volume=4.0).render(10)[0], 32767)

    def test_clip_from_mono_and_other_rate(self):
        mono = sound_output.Clip.from_pcm(array.array("h", [0, 100, 200, 300]), 1, 24000)
        self.assertEqual(mono.frames, 8)
        self.assertEqual(list(mono.samples[:6]), [0, 0, 50, 50, 100, 100])


class FakeOutput:
    def __init__(self):
        self.headers = []
        self.blocks = []
        self.paused = 0

    def free_slots(self):
        return list(range(len(self.headers)))

    def write(self, block, slot=None):
        if slot is None:
            self.headers.append(object())
        self.blocks.append(block)

    def pause(self):
        self.paused += 1

    def resume(self):
        pass

    def close(self):
        pass


class StreamPlayerTest(unittest.TestCase):
    def test_writes_only_while_running(self):
        output = FakeOutput()
        voice = wwise_bank.Voice({"id": 1, "source_id": 1, "stream_type": 0, "plugin": 0},
                                 loop=0)
        mixer = sound_output.Mixer([sound_output.EventTimeline(
            [(0.0, voice)], lambda v: clip(4800))])
        player = sound_output.StreamPlayer(mixer, output_factory=lambda: output)
        try:
            import time
            time.sleep(0.15)
            self.assertEqual(output.blocks, [])
            player.set_running(True)
            deadline = time.time() + 2
            while not output.blocks and time.time() < deadline:
                time.sleep(0.01)
            self.assertTrue(output.blocks)
            self.assertEqual(output.blocks[0][0], 1000)
        finally:
            player.close()
        self.assertFalse(player._thread.is_alive())

    def test_output_failure_is_reported(self):
        def broken():
            raise sound_output.OutputUnavailable("no device")
        player = sound_output.StreamPlayer(sound_output.Mixer([]), output_factory=broken)
        player._thread.join(2)
        self.assertIn("no device", player.error)


# --------------------------------------------------------------- registry
ASSETS = b"""<AssetList><Groups><Group><Assets>
<Asset><Template>Audio</Template><Values><Standard><GUID>500</GUID>
<Name>wwe_loop</Name></Standard><WwiseStandard><WwiseID>70</WwiseID></WwiseStandard></Values></Asset>
<Asset><Template>FarmBuilding</Template><Values><Standard><GUID>100</GUID><Name>farm</Name></Standard>
<Object><Variations><Item><Filename>data/graphics/farm/farm.cfg</Filename></Item></Variations></Object>
<SoundEmitter><ActiveSounds><Item><Sound>500</Sound></Item></ActiveSounds>
<ConstructionSounds><BuildMoveEnd><Item><Sound>501</Sound></Item></BuildMoveEnd></ConstructionSounds>
</SoundEmitter></Values></Asset>
<Asset><BaseAssetGUID>100</BaseAssetGUID><Values><Standard><GUID>101</GUID><Name>farm skin</Name></Standard>
<Object><Variations><Item><Filename>data\\graphics\\farm\\farm_skin.cfg</Filename></Item></Variations></Object>
</Values></Asset>
</Assets></Group></Groups></AssetList>"""

BANKS_INFO = (b'{"SoundBanksInfo": {"SoundBanks": ['
              b'{"Language": "SFX", "Path": "7.bnk", "IncludedEvents": [{"Id": "70"}]},'
              b'{"Language": "en_us", "Path": "en_us/8.bnk", "IncludedEvents": [{"Id": "70"}]}'
              b']}}')


class RegistryTest(unittest.TestCase):
    def setUp(self):
        self.index = sounds_1800.build_asset_index(ASSETS)
        self.index["events"] = sounds_1800.build_event_banks(BANKS_INFO)

    def test_active_sounds_and_inheritance(self):
        rows = sounds_1800.cfg_events(self.index, "data/graphics/farm/farm.cfg")
        self.assertEqual([(r["audio"], r["name"], r["event"], r["banks"]) for r in rows],
                         [(500, "wwe_loop", 70, ["7.bnk"])])
        inherited = sounds_1800.cfg_events(self.index, "DATA/graphics/farm/farm_skin.cfg")
        self.assertEqual((inherited[0]["asset"], inherited[0]["from_asset"]), (101, 100))
        self.assertEqual(sounds_1800.cfg_events(self.index, "data/other.cfg"), [])

    def test_other_emitter_kinds_are_kept_but_not_played(self):
        self.assertEqual(self.index["emitters"][100],
                         {"ActiveSounds": [500], "ConstructionSounds/BuildMoveEnd": [501]})

    def test_library_plays_a_synthetic_bank(self):
        bank_bytes = _bank([_sound(23, 1003, 0, {wwise_bank.PROP_LOOP: 0}),
                            (3, struct.pack("<IHIB", 60, 0x0403, 23, 0) + b"\0\0\0"
                             + struct.pack("<I", 7)),
                            (4, struct.pack("<I", 70) + b"\x01" + struct.pack("<I", 60))],
                           {1003: _pcm_wem([500] * 96)})
        files = {sounds_1800.ASSETS_PATH: ASSETS, sounds_1800.BANKS_INFO_PATH: BANKS_INFO,
                 sounds_1800.SOUND_ROOT + "7.bnk": bank_bytes}
        entries = {path: ("archive", None) for path in files}
        library = sounds_1800.SoundLibrary(entries, files.get, "", "")
        farm = "data/graphics/farm/farm.cfg"
        played = library.sound_set([(farm, "")])
        self.assertEqual([(row["name"], row["voices"]) for row in played.rows],
                         [("wwe_loop", 1)])
        self.assertEqual([label for label, _prepare in played.extras],
                         ["ConstructionSounds/BuildMoveEnd"])
        block = sound_output.Mixer(played.ambient).render(100)
        self.assertEqual(block[0], 500)
        self.assertTrue(library.sound_set([("data/other.cfg", "")]).is_empty())


def _pcm_wem(values):
    body = array.array("h", values).tobytes()
    fmt = struct.pack("<HHIIHHHHI", 0xFFFE, 1, 48000, 96000, 2, 16, 6, 0, 0x4)
    return (b"RIFF" + struct.pack("<I", 4 + 8 + len(fmt) + 8 + len(body)) + b"WAVE"
            + b"fmt " + struct.pack("<I", len(fmt)) + fmt
            + b"data" + struct.pack("<I", len(body)) + body)


class SilenceTest(unittest.TestCase):
    def test_silence_plugin_is_a_timed_gap(self):
        body = (struct.pack("<IIBIIB", 24, wwise_bank.PLUGIN_SILENCE, 0, 0, 0, 0)
                + struct.pack("<Ifff", 12, 1.5, 0.0, 0.0) + _node_base(0))
        bank = wwise_bank.Bank(_bank([(2, body)], {}), "silence")
        voice = wwise_bank.Voice(bank.objects[24])
        self.assertEqual(voice.silence, 1.5)
        library = sounds_1800.SoundLibrary({}, lambda _p: None, "", "")
        gap = library.clip(voice, bank)
        self.assertEqual(gap.frames, 72000)
        self.assertFalse(any(gap.samples))


class AttachViewerTest(unittest.TestCase):
    """The 1800 module hands the viewer a loader (the missing call in 2026-12-12)."""

    def test_attach_sets_a_loader_that_reads_the_package_cfgs(self):
        from unittest import mock

        class Library:
            def sound_set(self, texts, picked, actors=()):
                return ("SET", texts, picked)

        class Browser:
            app = type("App", (), {"install_path": ""})()
            current_cfg_path = "data/farm/farm.cfg"

            def _read_entry(self, path):
                return {"data/farm/farm.cfg": "TOP",
                        "data/farm/farm_skin.cfg": "SKIN"}.get(path, "")

            def _package_sequence(self, _cfg):
                return 3000

        class Viewer:
            model = type("Model", (), {
                "skin_parts": [{"cfg": "data/farm/farm_skin.cfg"}]})()

            def __init__(self):
                self.loader = None
                self.reason = ""

            def set_sound_source(self, loader, reason=""):
                self.loader, self.reason = loader, reason

        viewer = Viewer()
        with mock.patch.object(sounds_1800, "library_for", return_value=Library()):
            sounds_1800.attach_viewer(Browser(), viewer, "data/farm/farm.cfg")
        self.assertIn("1800", viewer.reason)
        self.assertEqual(viewer.loader(),
                         ("SET", [("data/farm/farm.cfg", "TOP"),
                                  ("data/farm/farm_skin.cfg", "SKIN")], 3000))


class GainTest(unittest.TestCase):
    def test_gain_labels(self):
        self.assertEqual(viewer_sound.gain_factor("0 dB"), 1.0)
        self.assertAlmostEqual(viewer_sound.gain_factor("+24 dB"), 15.848931924611133)
        self.assertEqual(viewer_sound.gain_factor("junk"), 1.0)

    def test_the_games_suggested_gain_is_used_until_the_user_picks_one(self):
        class Variable:
            value = ""

            def set(self, value):
                self.value = value

        owner = object.__new__(viewer_sound.ViewerSound)
        owner.viewer = type("Viewer", (), {"sound_gain": Variable()})()
        saved = dict(viewer_sound._SESSION)
        try:
            viewer_sound._SESSION.update(gain=viewer_sound.DEFAULT_GAIN,
                                         gain_chosen=False)
            owner._apply_suggested_gain(12.0)          # Anno 117's loops
            self.assertEqual(owner.viewer.sound_gain.value, "+12 dB")
            owner._apply_suggested_gain(-6.0)          # Anno 1800 with its buses
            self.assertEqual(owner.viewer.sound_gain.value, "-6 dB")
            viewer_sound._SESSION["gain_chosen"] = True
            owner._apply_suggested_gain(12.0)          # the user's choice wins
            self.assertEqual(owner.viewer.sound_gain.value, "-6 dB")
        finally:
            viewer_sound._SESSION.update(saved)


class ProbabilityAndPitchTest(unittest.TestCase):
    def _voice(self, **extra):
        sound = {"id": 1, "source_id": 2, "stream_type": 0, "plugin": 0x00040001}
        return wwise_bank.Voice(sound, **extra)

    def test_a_chance_plays_about_its_share(self):
        clip = sound_output.Clip(480, array.array("h", bytes(4 * 480)))
        chance = wwise_bank.Chance([self._voice()], 25.0)
        session = engine()
        played = sum(bool(sound_output.EventTimeline([(0.0, chance)], lambda _v: clip,
                                                     session=session).pull(1.0))
                     for _ in range(2000))
        self.assertTrue(400 < played < 600, played)

    def test_a_skipped_chance_ends_at_its_start(self):
        chance = wwise_bank.Chance([self._voice()], 0.0)
        timeline = sound_output.EventTimeline([(0.0, chance)], lambda _v: None, start=3.0,
                                              session=engine())
        self.assertEqual(timeline.pull(4.0), [])
        self.assertEqual(timeline.end(), 3.0)

    def test_an_octave_up_halves_the_clip(self):
        clip = sound_output.Clip(1000, array.array("h", range(-1000, 1000)))
        up = sound_output.pitched(clip, 1200.0)
        self.assertEqual(up.frames, 500)
        self.assertIs(sound_output.pitched(clip, 1200.0), up)
        self.assertIs(sound_output.pitched(clip, 10.0), clip)
        self.assertEqual(sound_output.pitched(clip, -1200.0).frames, 2000)

    def test_long_clips_keep_their_pitch(self):
        frames = int(sound_output.PITCH_MAX_SECONDS * sound_output.OUTPUT_RATE) + 1
        clip = sound_output.Clip(frames, array.array("h", bytes(4 * frames)))
        self.assertIs(sound_output.pitched(clip, 600.0), clip)

    def test_a_voice_track_draws_its_pitch(self):
        clip = sound_output.Clip(1000, array.array("h", bytes(4000)))
        voice = self._voice(pitch_cents=1200.0)
        placement = sound_output.EventTimeline([(0.0, voice)], lambda _v: clip).pull(1.0)[0]
        self.assertEqual(placement.clip.frames, 500)


INSTALL = r"C:\Program Files (x86)\Steam\steamapps\common\Anno 1800"


@unittest.skipUnless(os.path.isfile(os.path.join(INSTALL, sounds_1800.EXE_RELATIVE)),
                     "Anno 1800 is not installed here")
class RealGameVorbisTest(unittest.TestCase):
    """The decoder against the game's own PCM copy of the same recording."""

    def test_vorbis_matches_its_pcm_twin(self):
        import anno_rda_extract as core
        install = core.Install.detect("1800", INSTALL)
        refs = core.load_order(install, "index", lambda _m: None)
        readers = {}

        def load(ref):
            readers[ref.name] = core.Reader(path=ref.path, name=ref.name)
            return core.parse_rda(readers[ref.name], ref.name)

        try:
            entries, _w, _r = core.merged_view(refs, load)
            archive, entry = entries[sounds_1800.SOUND_ROOT + "3315413841.bnk"]
            bank = wwise_bank.Bank(core.entry_bytes(readers[archive], entry), "3315413841")
        finally:
            for reader in readers.values():
                reader.close()
        with open(os.path.join(INSTALL, sounds_1800.EXE_RELATIVE), "rb") as fh:
            _table, blobs = wwise_vorbis.find_codebook_table(fh.read())
        self.assertEqual(len(blobs), 598)
        library = wwise_vorbis.CodebookLibrary(blobs)
        # wwc_sfx_veh_tractor_piston_os_02.wav, shipped as Vorbis and as PCM.
        decoder = wwise_vorbis.WwiseVorbisDecoder(bank.media_bytes(46142980), library)
        vorbis = decoder.decode()
        _info, pcm = wwise_vorbis.decode_wem(bank.media_bytes(360832131), library)
        self.assertEqual(len(vorbis), len(pcm))
        self.assertEqual(decoder.stats["unread_tail"], 0)
        self.assertEqual(decoder.stats["end_of_packet"], 0)
        signal = sum(float(v) * v for v in pcm)
        error = sum((float(a) - b) ** 2 for a, b in zip(vorbis, pcm))
        gain = math.sqrt(sum(float(v) * v for v in vorbis) / signal)
        self.assertGreater(10 * math.log10(signal / error), 8.0)
        self.assertAlmostEqual(gain, 1.0, delta=0.05)


if __name__ == "__main__":
    unittest.main()
