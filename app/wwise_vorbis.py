"""Decode Wwise "Vorbis" media (RIFF ``fmt`` tag 0xFFFF) to 16-bit PCM.

Pure standard library, no download: the codebooks Wwise strips from every
setup packet are read out of the game's own executable.

Format (Anno 1800 banks are Wwise generator version 0x87; every Vorbis
``fmt`` chunk is 0x42 bytes, ``cbSize`` 0x30):

* ``fmt+0x18`` s32 sample count; ``fmt+0x28`` u32 seek-table size (the setup
  packet follows it); ``fmt+0x2C`` u32 offset of the first audio packet;
  ``fmt+0x40``/``0x41`` u8 short/long blocksize exponents (vgmstream
  ``meta/wwise.c``, extra size 0x30).
* Packets: u16 size + payload, no granule.
* The setup packet keeps only codebook ids (10 bits each, into the shared
  aoTuV 6.03 codebook library) and a stripped floor/residue/mapping/mode
  layout; audio packets drop the packet-type bit and the long-window
  neighbour flags, which come from the neighbouring packets' modes
  (vgmstream ``coding/vorbis_custom_utils_wwise.c``, a port of ww2ogg).

Decoding past that point is plain Vorbis I (Xiph specification): floor 1,
residue 0/1/2, channel coupling, IMDCT, power-sine windows, overlap-add.
"""
from __future__ import annotations

import cmath
import math
import struct

CODEBOOK_POINTERS = 599         # exe table: 598 book starts + the end of the last
FORMAT_VORBIS = 0xFFFF
FORMAT_PCM_EXTENSIBLE = 0xFFFE
FORMAT_PCM = 0x0001

# Vorbis I spec 10.1: floor1_inverse_dB_table is the geometric series
# r**(i - 255), r = 1.0649863 (table[0] = 1.0649863e-07, table[255] = 1.0).
_FLOOR1_STEP = 1.0649863e-07 ** (-1.0 / 255.0)
FLOOR1_INVERSE_DB = [_FLOOR1_STEP ** (i - 255) for i in range(256)]
FLOOR1_RANGE = (256, 128, 86, 64)


class VorbisError(Exception):
    """Malformed Wwise Vorbis data."""


class EndOfPacket(Exception):
    """A read ran past the end of the packet (spec: end-of-packet condition)."""


def ilog(value):
    return value.bit_length() if value > 0 else 0


class BitReader:
    """LSB-first bit reader over one packet."""

    __slots__ = ("data", "pos", "limit")

    def __init__(self, data, start_byte=0):
        self.data = bytes(data) + b"\0\0\0\0\0"
        self.pos = start_byte * 8
        self.limit = len(data) * 8

    def read(self, count):
        if count == 0:
            return 0
        pos = self.pos
        end = pos + count
        if end > self.limit:
            self.pos = self.limit
            raise EndOfPacket
        self.pos = end
        byte = pos >> 3
        if count <= 32:
            raw = int.from_bytes(self.data[byte:byte + 5], "little")
        else:
            raw = int.from_bytes(self.data[byte:byte + (count >> 3) + 2], "little")
        return (raw >> (pos & 7)) & ((1 << count) - 1)

    def peek(self, count):
        """Up to *count* next bits; bits past the end read as 0."""
        pos = self.pos
        byte = pos >> 3
        raw = int.from_bytes(self.data[byte:byte + 4], "little")
        return (raw >> (pos & 7)) & ((1 << count) - 1)

    def bits_left(self):
        return self.limit - self.pos


def float32_unpack(value):
    mantissa = value & 0x1FFFFF
    sign = value & 0x80000000
    exponent = (value & 0x7FE00000) >> 21
    if sign:
        mantissa = -mantissa
    return math.ldexp(float(mantissa), exponent - 788)


def lookup1_values(entries, dimensions):
    values = int(math.floor(entries ** (1.0 / dimensions)))
    while (values + 1) ** dimensions <= entries:
        values += 1
    while values > 0 and values ** dimensions > entries:
        values -= 1
    return values


# --------------------------------------------------------------- codebooks
class Codebook:
    """One Vorbis codebook: Huffman decode table plus optional VQ vectors."""

    FAST_BITS = 10

    def __init__(self, dimensions, lengths, vectors):
        self.dimensions = dimensions
        self.entries = len(lengths)
        self.lengths = lengths
        self.vectors = vectors            # list of tuples, or None
        self._build_tables()

    def _build_tables(self):
        lengths = self.lengths
        used = [i for i, length in enumerate(lengths) if length > 0]
        self.single = None
        if not used:
            self.fast = None
            self.slow = {}
            self.max_length = 0
            return
        if len(used) == 1:
            # Spec 3.2.1: a single used entry decodes without a valid tree.
            self.single = (used[0], lengths[used[0]])
        codes = _assign_codewords(lengths)
        if codes is None and self.single is None:
            raise VorbisError("over-specified Huffman tree")
        self.max_length = max(lengths)
        fast_bits = min(self.FAST_BITS, self.max_length)
        self.fast_bits = fast_bits
        fast = [None] * (1 << fast_bits)
        slow = {}
        for entry, (code, length) in (codes or {}).items():
            reversed_code = int(format(code, f"0{length}b")[::-1], 2)
            if length <= fast_bits:
                for fill in range(reversed_code, 1 << fast_bits, 1 << length):
                    fast[fill] = (entry, length)
            else:
                slow[(length, reversed_code)] = entry
        self.fast = fast
        self.slow = slow
        self.slow_lengths = sorted({length for length, _ in slow})

    def decode_scalar(self, reader):
        if self.single is not None:
            reader.read(self.single[1])
            return self.single[0]
        hit = self.fast[reader.peek(self.fast_bits)]
        if hit is not None:
            reader.read(hit[1])
            return hit[0]
        for length in self.slow_lengths:
            entry = self.slow.get((length, reader.peek(length) if length <= 32 else -1))
            if entry is not None:
                reader.read(length)
                return entry
        raise EndOfPacket if reader.bits_left() < self.max_length else VorbisError(
            "invalid Huffman codeword")

    def decode_vector(self, reader):
        return self.vectors[self.decode_scalar(reader)]


def _assign_codewords(lengths):
    """Spec 3.2.1 codeword assignment (stb_vorbis ``compute_codewords``)."""
    available = [0] * 33
    codes = {}
    first = next(i for i, length in enumerate(lengths) if length > 0)
    codes[first] = (0, lengths[first])
    for depth in range(1, lengths[first] + 1):
        available[depth] = 1 << (32 - depth)
    for entry in range(first + 1, len(lengths)):
        length = lengths[entry]
        if length <= 0:
            continue
        depth = length
        while depth > 0 and not available[depth]:
            depth -= 1
        if depth == 0:
            return None
        value = available[depth]
        available[depth] = 0
        codes[entry] = (value >> (32 - length), length)
        for deeper in range(length, depth, -1):
            available[deeper] = value + (1 << (32 - deeper))
    return codes


def parse_packed_codebook(blob):
    """Parse one codebook of the Wwise packed (stripped) layout.

    Bit widths from vgmstream ``ww2ogg_codebook_library_rebuild``:
    dimensions 4, entries 14, ordered 1, [ordered: initial length 5 then
    runs] else codeword_length_length 3, sparse 1, lengths; lookup type 1
    bit; lookup1: min 32, max 32, value_length 4, sequence 1, values.
    Codeword lengths are stored minus one, as in the full Vorbis layout
    (checked: every book of the 1800 library then builds a complete tree).
    """
    reader = BitReader(blob)
    dimensions = reader.read(4)
    entries = reader.read(14)
    lengths = [0] * entries
    if reader.read(1):                     # ordered
        current = 0
        length = reader.read(5) + 1
        while current < entries:
            number = reader.read(ilog(entries - current))
            for i in range(current, current + number):
                lengths[i] = length
            current += number
            length += 1
        if current > entries:
            raise VorbisError("ordered codebook overrun")
    else:
        width = reader.read(3)
        sparse = reader.read(1)
        if not 0 < width <= 5:
            raise VorbisError(f"bad codeword length width {width}")
        for i in range(entries):
            if not sparse or reader.read(1):
                lengths[i] = reader.read(width) + 1
    lookup_type = reader.read(1)
    vectors = None
    if lookup_type == 1:
        minimum = float32_unpack(reader.read(32))
        delta = float32_unpack(reader.read(32))
        value_bits = reader.read(4) + 1
        sequence = reader.read(1)
        quant_count = lookup1_values(entries, dimensions)
        multiplicands = [reader.read(value_bits) for _ in range(quant_count)]
        vectors = []
        for entry in range(entries):
            last = 0.0
            index_divisor = 1
            vector = []
            for _dim in range(dimensions):
                offset = (entry // index_divisor) % quant_count
                value = multiplicands[offset] * delta + minimum + last
                if sequence:
                    last = value
                vector.append(value)
                index_divisor *= quant_count
            vectors.append(tuple(vector))
    # The library sizes each book as bits // 8 + 1 bytes (vgmstream's
    # "iw_bytes" check), so a book ending on a byte edge carries a pad byte.
    return Codebook(dimensions, lengths, vectors), reader.pos // 8 + 1


class CodebookLibrary:
    """The shared codebooks, as raw blobs, parsed on first use."""

    def __init__(self, blobs):
        self.blobs = list(blobs)
        self._parsed = {}

    def __len__(self):
        return len(self.blobs)

    def get(self, index):
        book = self._parsed.get(index)
        if book is None:
            if not 0 <= index < len(self.blobs):
                raise VorbisError(f"codebook id {index} outside library of {len(self.blobs)}")
            book, _size = parse_packed_codebook(self.blobs[index])
            self._parsed[index] = book
        return book


def _pe_sections(image):
    pe = struct.unpack_from("<I", image, 0x3C)[0]
    if image[pe:pe + 4] != b"PE\0\0":
        raise VorbisError("not a PE image")
    count = struct.unpack_from("<H", image, pe + 6)[0]
    optional = struct.unpack_from("<H", image, pe + 20)[0]
    base = struct.unpack_from("<Q", image, pe + 24 + 24)[0]
    sections = []
    for index in range(count):
        offset = pe + 24 + optional + 40 * index
        vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", image, offset + 8)
        sections.append((vaddr, max(vsize, rsize), raddr, rsize))
    return base, sections


def _va_to_offset(base, sections, va):
    rva = va - base
    for vaddr, span, raddr, rsize in sections:
        if vaddr <= rva < vaddr + span and rva - vaddr < rsize:
            return raddr + rva - vaddr
    return None


def find_codebook_table(image):
    """File offsets of the codebook blobs in a 64-bit game executable.

    The Wwise runtime keeps the library as a table of 599 pointers: the
    starts of 598 packed codebooks laid out back to back, then the end of
    the last one (Anno1800.exe: table at file offset
    0x5E600F0, books from VA 0x144F84640). The table is found as the first
    run of 599 ascending in-image pointers whose gaps are all < 4 KiB and
    whose books all parse; nothing about its address is assumed.
    """
    base, sections = _pe_sections(image)
    low, high = base, base + max(v + s for v, s, _r, _rs in sections)
    view = memoryview(image)
    count = len(image) // 8
    qwords = struct.unpack_from(f"<{count}Q", view, 0)
    index = 0
    while index < count - CODEBOOK_POINTERS:
        value = qwords[index]
        if not low <= value < high:
            index += 1
            continue
        end = index + 1
        while end < count and 0 < qwords[end] - qwords[end - 1] < 4096:
            end += 1
        if end - index == CODEBOOK_POINTERS:
            pointers = qwords[index:end]
            offsets = [_va_to_offset(base, sections, va) for va in pointers]
            if all(offset is not None for offset in offsets):
                blobs = _blobs_from_offsets(image, offsets)
                if blobs is not None:
                    return index * 8, blobs
        index = end
    return None, None


def _blobs_from_offsets(image, offsets):
    blobs = []
    for start, stop in zip(offsets, offsets[1:]):
        blob = bytes(image[start:stop])
        try:
            _book, used = parse_packed_codebook(blob)
        except (VorbisError, EndOfPacket):
            return None
        if used != len(blob):
            return None
        blobs.append(blob)
    return blobs


# ------------------------------------------------------------------ header
class WemInfo:
    """What the RIFF header of one ``.wem`` says."""

    def __init__(self, fmt_tag, channels, sample_rate, bits, fmt_offset,
                 fmt_size, data_offset, data_size, extra):
        self.fmt_tag = fmt_tag
        self.channels = channels
        self.sample_rate = sample_rate
        self.bits = bits
        self.fmt_offset = fmt_offset
        self.fmt_size = fmt_size
        self.data_offset = data_offset
        self.data_size = data_size
        self.extra = extra
        self.loop = None                  # (start, end) samples from smpl

    @property
    def codec(self):
        return {FORMAT_VORBIS: "vorbis", FORMAT_PCM_EXTENSIBLE: "pcm",
                FORMAT_PCM: "pcm"}.get(self.fmt_tag, f"0x{self.fmt_tag:04X}")


def parse_wem_header(data):
    if data[:4] != b"RIFF" or data[8:12] != b"WAVE":
        raise VorbisError("not RIFF/WAVE")
    offset = 12
    fmt = None
    data_chunk = None
    loop = None
    while offset + 8 <= len(data):
        tag = data[offset:offset + 4]
        size = struct.unpack_from("<I", data, offset + 4)[0]
        body = offset + 8
        if tag == b"fmt ":
            fmt = (body, size)
        elif tag == b"data":
            data_chunk = (body, min(size, len(data) - body))
        elif tag == b"smpl" and size >= 0x34:
            if struct.unpack_from("<I", data, body + 0x1C)[0] == 1 \
                    and struct.unpack_from("<I", data, body + 0x28)[0] == 0:
                loop = (struct.unpack_from("<I", data, body + 0x2C)[0],
                        struct.unpack_from("<I", data, body + 0x30)[0] + 1)
        offset = body + size + (size & 1)
    if fmt is None or data_chunk is None:
        raise VorbisError("fmt or data chunk missing")
    body, size = fmt
    tag, channels, rate = struct.unpack_from("<HHI", data, body)
    bits = struct.unpack_from("<H", data, body + 14)[0]
    info = WemInfo(tag, channels, rate, bits, body, size, data_chunk[0],
                   data_chunk[1], bytes(data[body + 0x12:body + size]))
    info.loop = loop
    return info


# ----------------------------------------------------------------- decoder
class _Floor1:
    __slots__ = ("partition_class", "class_dims", "class_subclasses",
                 "class_masterbook", "subclass_books", "multiplier", "xs",
                 "low", "high", "order")


class _Residue:
    __slots__ = ("kind", "begin", "end", "partition_size", "classifications",
                 "classbook", "books")


class _Mapping:
    __slots__ = ("submaps", "coupling", "mux", "submap_floor", "submap_residue")


class WwiseVorbisDecoder:
    """Decode one Wwise Vorbis media to interleaved int16 samples."""

    def __init__(self, data, library, info=None):
        self.data = bytes(data)
        self.info = info or parse_wem_header(self.data)
        if self.info.fmt_tag != FORMAT_VORBIS:
            raise VorbisError(f"not Wwise Vorbis (format 0x{self.info.fmt_tag:04X})")
        if self.info.fmt_size != 0x42:
            raise VorbisError(f"unsupported Wwise Vorbis fmt size 0x{self.info.fmt_size:X}")
        fmt = self.info.fmt_offset
        self.sample_count = struct.unpack_from("<i", self.data, fmt + 0x18)[0]
        seek_size = struct.unpack_from("<I", self.data, fmt + 0x28)[0]
        audio_offset = struct.unpack_from("<I", self.data, fmt + 0x2C)[0]
        self.blocksize_short = 1 << self.data[fmt + 0x40]
        self.blocksize_long = 1 << self.data[fmt + 0x41]
        self.channels = self.info.channels
        self.library = library
        start = self.info.data_offset
        self.setup_offset = start + seek_size
        self.audio_offset = start + audio_offset
        self.audio_end = start + self.info.data_size
        self._parse_setup()
        self._windows = {}
        self._imdct_tables = {}
        # Decode health: a packet whose bits are not used up to the final
        # byte (``unread_tail``) or that runs out early (``end_of_packet``)
        # points at a misread layout; libvorbis packets end within a byte.
        self.stats = {"packets": 0, "end_of_packet": 0, "unread_tail": 0}

    # -- packets
    def _packet_at(self, offset):
        if offset + 2 > self.audio_end:
            return None, offset
        size = struct.unpack_from("<H", self.data, offset)[0]
        stop = offset + 2 + size
        if stop > self.audio_end:
            raise VorbisError(f"packet at 0x{offset:X} runs past the data chunk")
        return self.data[offset + 2:stop], stop

    def packets(self):
        offset = self.audio_offset
        while True:
            packet, offset = self._packet_at(offset)
            if packet is None:
                return
            yield packet

    # -- setup
    def _parse_setup(self):
        size = struct.unpack_from("<H", self.data, self.setup_offset)[0]
        reader = BitReader(self.data[self.setup_offset + 2:self.setup_offset + 2 + size])
        book_count = reader.read(8) + 1
        self.codebooks = [self.library.get(reader.read(10)) for _ in range(book_count)]
        self.floors = [self._read_floor(reader) for _ in range(reader.read(6) + 1)]
        self.residues = [self._read_residue(reader) for _ in range(reader.read(6) + 1)]
        self.mappings = [self._read_mapping(reader) for _ in range(reader.read(6) + 1)]
        self.modes = []
        for _ in range(reader.read(6) + 1):
            blockflag = reader.read(1)
            mapping = reader.read(8)
            if mapping >= len(self.mappings):
                raise VorbisError("mode names a missing mapping")
            self.modes.append((blockflag, mapping))
        # The mode field is never narrower than 1 bit: ilog(0) would make it
        # 0 bits for a single-mode setup, but the six single-mode 117 media
        # (harbor and warehouse cranes, 1,633 packets) all carry a 0 bit
        # there; read as 0 bits, every floor came out unused and the files
        # decoded silent with ~93 % of each packet unread.
        self.mode_bits = max(1, ilog(len(self.modes) - 1))

    def _read_floor(self, reader):
        floor = _Floor1()
        partitions = reader.read(5)
        floor.partition_class = [reader.read(4) for _ in range(partitions)]
        classes = (max(floor.partition_class) + 1) if partitions else 0
        floor.class_dims, floor.class_subclasses = [], []
        floor.class_masterbook, floor.subclass_books = [], []
        for _ in range(classes):
            floor.class_dims.append(reader.read(3) + 1)
            subclasses = reader.read(2)
            floor.class_subclasses.append(subclasses)
            floor.class_masterbook.append(reader.read(8) if subclasses else -1)
            floor.subclass_books.append(
                [reader.read(8) - 1 for _ in range(1 << subclasses)])
        floor.multiplier = reader.read(2) + 1
        rangebits = reader.read(4)
        xs = [0, 1 << rangebits]
        for cls in floor.partition_class:
            xs.extend(reader.read(rangebits) for _ in range(floor.class_dims[cls]))
        floor.xs = xs
        floor.low, floor.high = [0, 0], [0, 0]
        for i in range(2, len(xs)):
            low = high = None
            for j in range(i):
                if xs[j] < xs[i] and (low is None or xs[j] > xs[low]):
                    low = j
                if xs[j] > xs[i] and (high is None or xs[j] < xs[high]):
                    high = j
            floor.low.append(low)
            floor.high.append(high)
        floor.order = sorted(range(len(xs)), key=lambda k: xs[k])
        return floor

    def _read_residue(self, reader):
        residue = _Residue()
        residue.kind = reader.read(2)
        if residue.kind > 2:
            raise VorbisError(f"residue type {residue.kind}")
        residue.begin = reader.read(24)
        residue.end = reader.read(24)
        residue.partition_size = reader.read(24) + 1
        residue.classifications = reader.read(6) + 1
        residue.classbook = reader.read(8)
        cascades = []
        for _ in range(residue.classifications):
            low = reader.read(3)
            high = reader.read(5) if reader.read(1) else 0
            cascades.append(high * 8 + low)
        residue.books = [[reader.read(8) if cascade & (1 << bit) else -1
                          for bit in range(8)] for cascade in cascades]
        return residue

    def _read_mapping(self, reader):
        mapping = _Mapping()
        mapping.submaps = reader.read(4) + 1 if reader.read(1) else 1
        mapping.coupling = []
        if reader.read(1):
            width = ilog(self.channels - 1)
            for _ in range(reader.read(8) + 1):
                mapping.coupling.append((reader.read(width), reader.read(width)))
        if reader.read(2):
            raise VorbisError("mapping reserved bits set")
        if mapping.submaps > 1:
            mapping.mux = [reader.read(4) for _ in range(self.channels)]
        else:
            mapping.mux = [0] * self.channels
        mapping.submap_floor, mapping.submap_residue = [], []
        for _ in range(mapping.submaps):
            reader.read(8)
            mapping.submap_floor.append(reader.read(8))
            mapping.submap_residue.append(reader.read(8))
        return mapping

    # -- audio
    def decode(self):
        """Interleaved int16 samples (``array('h')``) trimmed to the header count."""
        import array
        out = array.array("h")
        previous = None          # (blocksize, windowed samples) of the last block
        prev_long = 0
        packet_list = list(self.packets())
        modes = self.modes
        mask = (1 << self.mode_bits) - 1
        channels = self.channels
        for index, packet in enumerate(packet_list):
            if not packet:
                continue
            mode_number = packet[0] & mask
            if mode_number >= len(modes):
                raise VorbisError(f"mode {mode_number} outside {len(modes)} modes")
            long_block = modes[mode_number][0]
            next_long = 0
            if index + 1 < len(packet_list) and packet_list[index + 1]:
                next_long = modes[packet_list[index + 1][0] & mask][0]
            size = self.blocksize_long if long_block else self.blocksize_short
            block = self._decode_block(packet, mode_number, size, prev_long, next_long)
            if previous is not None:
                self._emit(out, previous, (size, block), channels)
            previous = (size, block)
            prev_long = long_block
            if len(out) >= self.sample_count * channels:
                break
        del out[self.sample_count * channels:]
        return out

    @staticmethod
    def _emit(out, previous, current, channels):
        prev_size, prev_block = previous
        size, block = current
        start = prev_size // 2
        stop = 3 * prev_size // 4 + size // 4
        shift = size // 4 - 3 * prev_size // 4
        frames = stop - start
        mixed = []
        for ch in range(channels):
            pb = prev_block[ch]
            cb = block[ch]
            column = []
            for pos in range(start, stop):
                value = pb[pos] if pos < prev_size else 0.0
                cpos = pos + shift
                if 0 <= cpos < size:
                    value += cb[cpos]
                column.append(value)
            mixed.append(column)
        for i in range(frames):
            for ch in range(channels):
                sample = int(round(mixed[ch][i] * 32767.0))
                out.append(32767 if sample > 32767 else -32768 if sample < -32768 else sample)

    def _decode_block(self, packet, mode_number, size, prev_long, next_long):
        reader = BitReader(packet)
        reader.pos = self.mode_bits
        half = size // 2
        mapping = self.mappings[self.modes[mode_number][1]]
        channels = self.channels
        floors = [None] * channels
        for ch in range(channels):
            floor = self.floors[mapping.submap_floor[mapping.mux[ch]]]
            try:
                floors[ch] = self._decode_floor(reader, floor)
            except EndOfPacket:
                floors[ch] = None
        no_residue = [floors[ch] is None for ch in range(channels)]
        for magnitude, angle in mapping.coupling:
            if not no_residue[magnitude] or not no_residue[angle]:
                no_residue[magnitude] = no_residue[angle] = False
        vectors = [[0.0] * half for _ in range(channels)]
        for submap in range(mapping.submaps):
            members = [ch for ch in range(channels) if mapping.mux[ch] == submap]
            residue = self.residues[mapping.submap_residue[submap]]
            try:
                self._decode_residue(reader, residue, [vectors[ch] for ch in members],
                                     [no_residue[ch] for ch in members], half)
            except EndOfPacket:
                self.stats["end_of_packet"] += 1
        self.stats["packets"] += 1
        if reader.bits_left() >= 8:
            self.stats["unread_tail"] += 1
        for magnitude, angle in reversed(mapping.coupling):
            mags = vectors[magnitude]
            angs = vectors[angle]
            for j in range(half):
                m = mags[j]
                a = angs[j]
                if m > 0:
                    if a > 0:
                        mags[j], angs[j] = m, m - a
                    else:
                        mags[j], angs[j] = m + a, m
                else:
                    if a > 0:
                        mags[j], angs[j] = m, m + a
                    else:
                        mags[j], angs[j] = m - a, m
        window = self._window(size, prev_long, next_long)
        out = []
        for ch in range(channels):
            curve = floors[ch]
            if curve is None:
                out.append([0.0] * size)
                continue
            spectrum = [v * c for v, c in zip(vectors[ch], self._floor_curve(curve, half))]
            samples = self._imdct(spectrum, size)
            out.append([s * w for s, w in zip(samples, window)])
        return out

    # -- floor 1
    def _decode_floor(self, reader, floor):
        if not reader.read(1):
            return None
        span = FLOOR1_RANGE[floor.multiplier - 1]
        width = ilog(span - 1)
        ys = [reader.read(width), reader.read(width)]
        books = self.codebooks
        for cls in floor.partition_class:
            dims = floor.class_dims[cls]
            bits = floor.class_subclasses[cls]
            subclass_mask = (1 << bits) - 1
            value = books[floor.class_masterbook[cls]].decode_scalar(reader) if bits else 0
            subs = floor.subclass_books[cls]
            for _ in range(dims):
                book = subs[value & subclass_mask]
                value >>= bits
                ys.append(books[book].decode_scalar(reader) if book >= 0 else 0)
        return (floor, ys)

    @staticmethod
    def _render_point(x0, y0, x1, y1, x):
        dy = y1 - y0
        adx = x1 - x0
        offset = (abs(dy) * (x - x0)) // adx
        return y0 - offset if dy < 0 else y0 + offset

    def _floor_curve(self, decoded, half):
        floor, ys = decoded
        xs = floor.xs
        span = FLOOR1_RANGE[floor.multiplier - 1]
        count = len(xs)
        final = [0] * count
        used = [False] * count
        final[0], final[1] = ys[0], ys[1]
        used[0] = used[1] = True
        for i in range(2, count):
            low, high = floor.low[i], floor.high[i]
            predicted = self._render_point(xs[low], final[low], xs[high], final[high], xs[i])
            value = ys[i]
            high_room = span - predicted
            low_room = predicted
            room = (high_room if high_room < low_room else low_room) * 2
            if value:
                used[low] = used[high] = used[i] = True
                if value >= room:
                    final[i] = (value - low_room + predicted if high_room > low_room
                                else predicted - value + high_room - 1)
                elif value & 1:
                    final[i] = predicted - (value + 1) // 2
                else:
                    final[i] = predicted + value // 2
            else:
                final[i] = predicted
        curve = [0] * half
        multiplier = floor.multiplier
        lx, ly = 0, final[floor.order[0]] * multiplier
        hx, hy = 0, ly
        for k in floor.order[1:]:
            if used[k]:
                hx = xs[k]
                hy = final[k] * multiplier
                self._render_line(lx, ly, hx, hy, curve, half)
                lx, ly = hx, hy
        if hx < half:
            self._render_line(hx, hy, half, hy, curve, half)
        table = FLOOR1_INVERSE_DB
        return [table[v if 0 <= v < 256 else (0 if v < 0 else 255)] for v in curve]

    @staticmethod
    def _render_line(x0, y0, x1, y1, curve, limit):
        dy = y1 - y0
        adx = x1 - x0
        if adx <= 0:
            return
        ady = abs(dy)
        base = int(dy / adx)
        step = base - 1 if dy < 0 else base + 1
        ady -= abs(base) * adx
        y = y0
        err = 0
        if x0 < limit:
            curve[x0] = y
        for x in range(x0 + 1, min(x1, limit)):
            err += ady
            if err >= adx:
                err -= adx
                y += step
            else:
                y += base
            curve[x] = y

    # -- residue
    def _decode_residue(self, reader, residue, vectors, skip, half):
        channels = len(vectors)
        if residue.kind == 2:
            if all(skip):
                return
            joined = [0.0] * (half * channels)
            self._residue_partitions(reader, residue, [joined], [False], half * channels, 2)
            for ch in range(channels):
                target = vectors[ch]
                for i in range(half):
                    target[i] += joined[i * channels + ch]
            return
        self._residue_partitions(reader, residue, vectors, skip, half, residue.kind)

    def _residue_partitions(self, reader, residue, vectors, skip, size, kind):
        begin = min(residue.begin, size)
        end = min(residue.end, size)
        psize = residue.partition_size
        to_read = (end - begin) // psize
        if to_read <= 0:
            return
        classbook = self.codebooks[residue.classbook]
        per_word = classbook.dimensions
        nclass = residue.classifications
        books = self.codebooks
        active = [j for j in range(len(vectors)) if not skip[j]]
        classes = [[0] * (to_read + per_word) for _ in vectors]
        for stage in range(8):
            partition = 0
            while partition < to_read:
                if stage == 0:
                    for j in active:
                        word = classbook.decode_scalar(reader)
                        row = classes[j]
                        for i in range(per_word - 1, -1, -1):
                            row[i + partition] = word % nclass
                            word //= nclass
                for _ in range(per_word):
                    if partition >= to_read:
                        break
                    for j in active:
                        book_index = residue.books[classes[j][partition]][stage]
                        if book_index < 0:
                            continue
                        book = books[book_index]
                        target = vectors[j]
                        offset = begin + partition * psize
                        if kind == 0:
                            dims = book.dimensions
                            step = psize // dims
                            for k in range(step):
                                vector = book.decode_vector(reader)
                                for d in range(dims):
                                    target[offset + k + d * step] += vector[d]
                        else:
                            pos = offset
                            stop = offset + psize
                            while pos < stop:
                                for value in book.decode_vector(reader):
                                    target[pos] += value
                                    pos += 1
                    partition += 1

    # -- transform and window
    def _window(self, size, prev_long, next_long):
        key = (size, prev_long, next_long)
        window = self._windows.get(key)
        if window is not None:
            return window
        short = self.blocksize_short
        if size == short:
            left = (0, size // 2)
            right = (size // 2, size)
        else:
            left = (0, size // 2) if prev_long else (size // 4 - short // 4, size // 4 + short // 4)
            right = ((size // 2, size) if next_long
                     else (3 * size // 4 - short // 4, 3 * size // 4 + short // 4))
        window = [0.0] * size
        left_n = left[1] - left[0]
        right_n = right[1] - right[0]
        half_pi = math.pi / 2
        for i in range(left[0], left[1]):
            x = math.sin((i - left[0] + 0.5) / left_n * half_pi)
            window[i] = math.sin(half_pi * x * x)
        for i in range(left[1], right[0]):
            window[i] = 1.0
        for i in range(right[0], right[1]):
            x = math.sin((i - right[0] + 0.5) / right_n * half_pi + half_pi)
            window[i] = math.sin(half_pi * x * x)
        self._windows[key] = window
        return window

    def _imdct(self, spectrum, size):
        """y[n] = sum_k X[k] cos(2*pi/N (n + 1/2 + N/4)(k + 1/2)), N = *size*.

        Unnormalised, as libvorbis ``mdct_backward``. Computed through a
        DCT-IV of N/2 points from an N/4-point complex FFT, then unfolded.
        """
        m = size // 2
        u = _dct4(spectrum, m, self._imdct_tables)
        q = m // 2
        y = [0.0] * size
        for n in range(q):
            y[n] = u[n + q]
        for n in range(q, 3 * q):
            y[n] = -u[3 * q - 1 - n]
        for n in range(3 * q, size):
            y[n] = -u[n - 3 * q]
        return y


def _dct4(x, m, cache):
    """u[n] = sum_k x[k] cos(pi/m (n + 1/2)(k + 1/2)) for n < m."""
    tables = cache.get(m)
    if tables is None:
        half = m // 2
        # C[n] = sum_p z[p] e^{-i pi/m (2p+1/2)(2n+1/2)}: pre e^{-i pi p/m},
        # a half-point FFT, post e^{-i pi (n+1/4)/m}; u[2n] = Re C[n],
        # u[m-1-2n] = -Im C[n] with z[p] = x[2p] + i x[m-1-2p].
        pre = [cmath.exp(-1j * math.pi * n / m) for n in range(half)]
        post = [cmath.exp(-1j * math.pi * (k + 0.25) / m) for k in range(half)]
        tables = (pre, post, _fft_plan(half))
        cache[m] = tables
    pre, post, plan = tables
    half = m // 2
    z = [complex(x[2 * n], x[m - 1 - 2 * n]) * pre[n] for n in range(half)]
    z = _fft(z, plan)
    u = [0.0] * m
    for k in range(half):
        w = z[k] * post[k]
        u[2 * k] = w.real
        u[m - 1 - 2 * k] = -w.imag
    return u


def _fft_plan(n):
    bits = n.bit_length() - 1
    if 1 << bits != n:
        raise VorbisError(f"FFT size {n} is not a power of two")
    reverse = [int(format(i, f"0{bits}b")[::-1], 2) if bits else 0 for i in range(n)]
    twiddles = {}
    length = 2
    while length <= n:
        twiddles[length] = [cmath.exp(-2j * math.pi * k / length) for k in range(length // 2)]
        length *= 2
    return reverse, twiddles


def _fft(values, plan):
    reverse, twiddles = plan
    n = len(values)
    data = [values[i] for i in reverse]
    length = 2
    while length <= n:
        half = length // 2
        table = twiddles[length]
        for start in range(0, n, length):
            for k in range(half):
                a = data[start + k]
                b = data[start + k + half] * table[k]
                data[start + k] = a + b
                data[start + k + half] = a - b
        length *= 2
    return data


def decode_pcm(data, info=None):
    """Interleaved int16 samples of a PCM ``.wem`` (16-bit only)."""
    import array
    info = info or parse_wem_header(data)
    if info.bits != 16:
        raise VorbisError(f"{info.bits}-bit PCM is not supported")
    samples = array.array("h")
    body = data[info.data_offset:info.data_offset + info.data_size]
    samples.frombytes(bytes(body[:len(body) - (len(body) & 1)]))
    return samples


def decode_wem(data, library):
    """``(info, interleaved int16 samples)`` for a Vorbis or PCM media."""
    info = parse_wem_header(data)
    if info.fmt_tag == FORMAT_VORBIS:
        return info, WwiseVorbisDecoder(data, library, info).decode()
    if info.fmt_tag in (FORMAT_PCM, FORMAT_PCM_EXTENSIBLE):
        return info, decode_pcm(data, info)
    raise VorbisError(f"unsupported codec 0x{info.fmt_tag:04X}")
