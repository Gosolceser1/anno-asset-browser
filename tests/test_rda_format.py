"""End-to-end tests for the RDA container, the FileDB index and the load order.

Every archive and index here is built byte by byte in a temporary folder from the
layouts the parser declares (header size, word width, block and entry structs), then
read back through the module's real path: Reader -> parse_rda -> entry_bytes, and
Index -> archive_files / records / path_owners -> load_order -> merged_view.
"""

import os
import struct
import sys
import tempfile
import unittest
import zlib
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract as core


# ---------------------------------------------------------------- RDA builder

class FileSpec:
    """One file to store in a block: virtual path (as written), bytes, mtime."""

    def __init__(self, path: str, data: bytes = b"", mtime: int = 0):
        self.path = path
        self.data = data
        self.mtime = mtime


class BlockSpec:
    """One block: its files and its flag bits (BLOCK_ZLIB / XOR / MEMRES / DEL)."""

    def __init__(self, files, flags: int = 0):
        self.files = list(files)
        self.flags = flags


def _encode(layout, flags: int, raw: bytes) -> bytes:
    """Apply the block's storage transforms in writer order: compress, then XOR."""
    stored = zlib.compress(raw) if flags & core.BLOCK_ZLIB else raw
    if flags & core.BLOCK_XOR:
        stored = core.crypt_bytes(stored)
    return stored


def _entry_record(layout, path: str, pos: int, stored: int, raw: int, mtime: int) -> bytes:
    name = path.encode("utf-16-le")
    assert len(name) < core.PATH_FIELD
    record = name + b"\0" * (core.PATH_FIELD - len(name))
    record += layout.entry_fmt.pack(pos, stored, raw, mtime)
    return record + b"\0" * (layout.entry - len(record))


def _memres_info(layout, stored: int, raw: int) -> bytes:
    return struct.pack("<QQ" if layout.memres == 16 else "<II", stored, raw)


def build_rda(layout, blocks) -> bytes:
    """Lay out header, then per block: data, file headers, memres info, block header.

    Each block header's `next` field (and the header's first-block field) points at
    the following block header; the last one points at the end of the file.
    """
    out = bytearray(layout.magic)
    out += b"\0" * (layout.header - len(out))
    pointer_at = layout.first_field
    for block in blocks:
        records = []
        section_raw = b""
        section_stored = b""
        if block.flags & core.BLOCK_MEMRES:
            for spec in block.files:
                records.append(_entry_record(layout, spec.path, len(section_raw),
                                             len(spec.data), len(spec.data), spec.mtime))
                section_raw += spec.data
            section_stored = _encode(layout, block.flags, section_raw)
            out += section_stored
        else:
            for spec in block.files:
                if block.flags & core.BLOCK_DEL:
                    records.append(_entry_record(layout, spec.path, 0, 0, 0, spec.mtime))
                    continue
                stored = _encode(layout, block.flags, spec.data)
                records.append(_entry_record(layout, spec.path, len(out), len(stored),
                                             len(spec.data), spec.mtime))
                out += stored
        table = b"".join(records)
        stored_table = _encode(layout, block.flags, table)
        out += stored_table
        if block.flags & core.BLOCK_MEMRES:
            out += _memres_info(layout, len(section_stored), len(section_raw))
        header_off = len(out)
        out[pointer_at:pointer_at + layout.word] = header_off.to_bytes(layout.word, "little")
        out += struct.pack("<II", block.flags, len(block.files))
        out += layout.size_fmt.pack(len(stored_table), len(table), 0)
        pointer_at = header_off + 8 + 2 * layout.word
    out[pointer_at:pointer_at + layout.word] = len(out).to_bytes(layout.word, "little")
    return bytes(out)


def write_file(path: str, data: bytes) -> str:
    with open(path, "wb") as fh:
        fh.write(data)
    return path


def read_all(path: str, name: str = None) -> dict:
    """Parse an archive from disk and read every live entry through entry_bytes."""
    with core.Reader(path) as reader:
        arch = core.parse_rda(reader, name or os.path.basename(path))
        return {key: core.entry_bytes(reader, entry) for key, entry in arch.entries.items()}


# ---------------------------------------------------------------- FileDB builder

TAG_NONE = 1
ATTR_KEY = 0x8000


class FileDBBuilder:
    """Writes a minimal FileDB v3 document: chunk stream, tag/attribute tables, trailer.

    Stream: (0, tag) opens a node, (len, attr>=0x8000) + payload padded to 8 is an
    attribute, (0, 0) closes the current node; the final (0, 0) closes the root.
    Trailer: u32 tag-table offset, u32 attribute-table offset, 8 bytes of magic.
    """

    def __init__(self, tags: dict, attrs: dict):
        self.tags = tags
        self.attrs = attrs
        self.stream = bytearray()

    def open(self, tag_id: int):
        self.stream += struct.pack("<II", 0, tag_id)

    def close(self):
        self.stream += struct.pack("<II", 0, 0)

    def attr(self, attr_id: int, payload: bytes):
        self.stream += struct.pack("<II", len(payload), attr_id)
        self.stream += payload + b"\0" * (core.align8(len(payload)) - len(payload))

    @staticmethod
    def _table(names: dict) -> bytes:
        out = struct.pack("<I", len(names))
        out += b"".join(struct.pack("<H", ident) for ident in names.values())
        out += b"".join(name.encode("ascii") + b"\0" for name in names)
        return out

    def build(self) -> bytes:
        doc = bytearray(self.stream)
        doc += struct.pack("<II", 0, 0)    # closes the implicit root node
        tag_off = len(doc)
        doc += self._table(self.tags)
        attr_off = len(doc)
        doc += self._table(self.attrs)
        doc += struct.pack("<II", tag_off, attr_off) + b"\x08\0\0\0\xfe\xff\xff\xff"
        return bytes(doc)


INDEX_TAGS = {"None": TAG_NONE, "ArchiveFiles": 2, "FileMap": 3}
INDEX_ATTRS = {"FileName": 0x8001, "ArchiveFileIndex": 0x8002, "Flags": 0x8003,
               "Position": 0x8004, "CompressedSize": 0x8005,
               "UncompressedSize": 0x8006, "ModificationTime": 0x8007}


def utf16z(text: str) -> bytes:
    return (text + "\0").encode("utf-16-le")


def build_index(archive_names, records=()) -> bytes:
    """ArchiveFiles lists `archive_names`; FileMap holds (path, archive, flags, size)."""
    db = FileDBBuilder(INDEX_TAGS, INDEX_ATTRS)
    db.open(INDEX_TAGS["ArchiveFiles"])
    for name in archive_names:
        db.open(TAG_NONE)
        db.attr(ATTR_KEY, utf16z(name))
        db.close()
    db.close()
    db.open(INDEX_TAGS["FileMap"])
    for path, archive_index, flags, size in records:
        db.open(TAG_NONE)
        db.attr(INDEX_ATTRS["FileName"], utf16z(path))
        db.attr(INDEX_ATTRS["ArchiveFileIndex"], struct.pack("<I", archive_index))
        db.attr(INDEX_ATTRS["Flags"], struct.pack("<I", flags))
        db.attr(INDEX_ATTRS["Position"], struct.pack("<Q", 0))
        db.attr(INDEX_ATTRS["CompressedSize"], struct.pack("<Q", size))
        db.attr(INDEX_ATTRS["UncompressedSize"], struct.pack("<Q", size))
        db.attr(INDEX_ATTRS["ModificationTime"], struct.pack("<Q", 1234))
        db.close()
    db.close()
    return db.build()


class TempDirTestCase(unittest.TestCase):
    """A temp folder per test, with the index caches redirected into it."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.tmp = temp.name
        cache_root = os.path.join(self.tmp, "cache-root")
        env = mock.patch.dict(os.environ, {"LOCALAPPDATA": cache_root})
        env.start()
        self.addCleanup(env.stop)


# ---------------------------------------------------------------- tests

class DetectLayoutTests(unittest.TestCase):
    def test_v22_magic_is_ascii(self):
        self.assertIs(core.detect_layout(b"Resource File V2.2" + b"\0" * 20), core.V22)

    def test_v20_magic_is_utf16(self):
        head = "Resource File V2.0".encode("utf-16-le")
        self.assertIs(core.detect_layout(head), core.V20)

    def test_ascii_v20_and_junk_are_rejected(self):
        self.assertIsNone(core.detect_layout(b"Resource File V2.0" + b"\0" * 20))
        self.assertIsNone(core.detect_layout(b"PK\x03\x04"))
        self.assertIsNone(core.detect_layout(b""))


class RdaParseCases:
    """Archive cases shared by both layouts; subclasses set `layout`."""

    layout = None

    def _parse(self, blocks, **kw):
        data = build_rda(self.layout, blocks)
        path = write_file(os.path.join(self.tmp, "test.rda"), data)
        reader = core.Reader(path)
        self.addCleanup(reader.close)
        return reader, core.parse_rda(reader, "test.rda", **kw)

    def test_uncompressed_files_and_nested_path(self):
        files = [FileSpec("data/config/Game.xml", b"<Game/>", mtime=1700000000),
                 FileSpec("data\\Graphics\\Deep\\Tex.dds", b"DDS " + bytes(range(60)))]
        reader, arch = self._parse([BlockSpec(files)])

        self.assertEqual(arch.version, self.layout.name)
        self.assertEqual(arch.blocks, 1)
        self.assertEqual(arch.live_count, 2)
        self.assertEqual(arch.tomb_count, 0)
        self.assertEqual(arch.anomalies, [])
        self.assertEqual(sorted(arch.entries),
                         ["data/config/game.xml", "data/graphics/deep/tex.dds"])
        game = arch.entries["data/config/game.xml"]
        self.assertEqual(game.path, "data/config/Game.xml")
        self.assertEqual(game.mtime, 1700000000)
        self.assertFalse(game.zlib)
        self.assertEqual(core.entry_bytes(reader, game), b"<Game/>")
        tex = arch.entries["data/graphics/deep/tex.dds"]
        self.assertEqual(tex.path, "data/Graphics/Deep/Tex.dds")
        self.assertEqual(core.entry_bytes(reader, tex), b"DDS " + bytes(range(60)))
        self.assertEqual(arch.raw_bytes, 7 + 64)

    def test_zlib_block(self):
        payload = b"compress me " * 200
        reader, arch = self._parse([BlockSpec([FileSpec("a/big.txt", payload)],
                                              core.BLOCK_ZLIB)])
        entry = arch.entries["a/big.txt"]
        self.assertTrue(entry.zlib)
        self.assertEqual(entry.raw_size, len(payload))
        self.assertLess(entry.stored, entry.raw_size)
        self.assertEqual(core.entry_bytes(reader, entry), payload)

    def test_memory_resident_zlib_block(self):
        files = [FileSpec("small/one.txt", b"first"), FileSpec("small/two.txt", b"second!" * 9)]
        reader, arch = self._parse([BlockSpec(files, core.BLOCK_MEMRES | core.BLOCK_ZLIB)])
        self.assertEqual(arch.anomalies, [])
        one = arch.entries["small/one.txt"]
        self.assertIsNotNone(one.section)
        self.assertEqual(core.entry_bytes(reader, one), b"first")
        self.assertEqual(core.entry_bytes(reader, arch.entries["small/two.txt"]), b"second!" * 9)

    def test_memory_resident_uncompressed_block(self):
        files = [FileSpec("m/a", b"AAAA"), FileSpec("m/b", b"BB")]
        reader, arch = self._parse([BlockSpec(files, core.BLOCK_MEMRES)])
        self.assertEqual(core.entry_bytes(reader, arch.entries["m/a"]), b"AAAA")
        self.assertEqual(core.entry_bytes(reader, arch.entries["m/b"]), b"BB")

    def test_block_chain_with_empty_block_and_mixed_flags(self):
        blocks = [BlockSpec([FileSpec("x/plain.bin", b"\x00\x01\x02")]),
                  BlockSpec([]),
                  BlockSpec([FileSpec("x/packed.bin", b"z" * 500)], core.BLOCK_ZLIB),
                  BlockSpec([FileSpec("x/res.bin", b"resident")],
                            core.BLOCK_MEMRES | core.BLOCK_ZLIB)]
        reader, arch = self._parse(blocks)
        self.assertEqual(arch.blocks, 4)
        self.assertEqual(arch.live_count, 3)
        self.assertEqual(arch.anomalies, [])
        got = {key: core.entry_bytes(reader, e) for key, e in arch.entries.items()}
        self.assertEqual(got, {"x/plain.bin": b"\x00\x01\x02", "x/packed.bin": b"z" * 500,
                               "x/res.bin": b"resident"})

    def test_later_block_wins_for_same_path(self):
        blocks = [BlockSpec([FileSpec("dup.txt", b"old")]),
                  BlockSpec([FileSpec("DUP.txt", b"new")])]
        reader, arch = self._parse(blocks)
        self.assertEqual(list(arch.entries), ["dup.txt"])
        self.assertEqual(core.entry_bytes(reader, arch.entries["dup.txt"]), b"new")

    def test_tombstone_block(self):
        blocks = [BlockSpec([FileSpec("keep.txt", b"kept")]),
                  BlockSpec([FileSpec("data/Removed.xml"), FileSpec("data\\gone\\b.dds")],
                            core.BLOCK_DEL)]
        _, arch = self._parse(blocks)
        self.assertEqual(arch.live_count, 1)
        self.assertEqual(arch.tomb_count, 2)
        self.assertEqual(arch.tombstones, ["data/Removed.xml", "data/gone/b.dds"])
        self.assertEqual(list(arch.entries), ["keep.txt"])

    def test_counts_only_without_entries(self):
        blocks = [BlockSpec([FileSpec("a", b"1"), FileSpec("b", b"2")], core.BLOCK_ZLIB),
                  BlockSpec([FileSpec("c")], core.BLOCK_DEL)]
        _, arch = self._parse(blocks, want_entries=False)
        self.assertEqual((arch.blocks, arch.live_count, arch.tomb_count), (2, 2, 1))
        self.assertEqual(arch.entries, {})
        self.assertEqual(arch.tombstones, [])

    def test_in_memory_reader_matches_file_reader(self):
        data = build_rda(self.layout, [BlockSpec([FileSpec("mem.txt", b"in memory")],
                                                 core.BLOCK_ZLIB)])
        reader = core.Reader(data=data, name="mem.rda")
        arch = core.parse_rda(reader, "mem.rda")
        self.assertIsNone(arch.path)
        self.assertEqual(arch.size, len(data))
        self.assertEqual(core.entry_bytes(reader, arch.entries["mem.txt"]), b"in memory")



class ParseRdaV22Tests(RdaParseCases, TempDirTestCase):
    layout = core.V22

    def test_xor_block_is_refused(self):
        data = build_rda(self.layout, [BlockSpec([FileSpec("s.txt", b"secret")],
                                                 core.BLOCK_XOR)])
        with self.assertRaises(core.Unsupported):
            core.parse_rda(core.Reader(data=data), "enc.rda")


class ParseRdaV20Tests(RdaParseCases, TempDirTestCase):
    """Same archives in the v2.0 layout: UTF-16 magic, 32-bit words, XOR allowed."""

    layout = core.V20

    def test_xor_block_decrypts(self):
        reader, arch = self._parse([BlockSpec([FileSpec("enc/a.txt", b"odd-length!")],
                                              core.BLOCK_XOR)])
        entry = arch.entries["enc/a.txt"]
        self.assertTrue(entry.crypt)
        self.assertEqual(core.entry_bytes(reader, entry), b"odd-length!")

    def test_xor_zlib_block_decrypts(self):
        payload = b"2070 data " * 50
        reader, arch = self._parse([BlockSpec([FileSpec("enc/b.txt", payload)],
                                              core.BLOCK_XOR | core.BLOCK_ZLIB)])
        self.assertEqual(core.entry_bytes(reader, arch.entries["enc/b.txt"]), payload)

    def test_xor_memory_resident_block_decrypts(self):
        files = [FileSpec("r/1", b"one"), FileSpec("r/2", b"two two")]
        flags = core.BLOCK_XOR | core.BLOCK_ZLIB | core.BLOCK_MEMRES
        reader, arch = self._parse([BlockSpec(files, flags)])
        self.assertEqual(core.entry_bytes(reader, arch.entries["r/1"]), b"one")
        self.assertEqual(core.entry_bytes(reader, arch.entries["r/2"]), b"two two")


class CryptBytesTests(unittest.TestCase):
    def test_is_its_own_inverse_and_keeps_trailing_odd_byte(self):
        data = bytes(range(33))
        once = core.crypt_bytes(data)
        self.assertNotEqual(once[:32], data[:32])
        self.assertEqual(once[32], data[32])
        self.assertEqual(core.crypt_bytes(once), data)


class IndexTests(TempDirTestCase):
    def _index(self, data: bytes) -> core.Index:
        path = write_file(os.path.join(self.tmp, "file.db"), data)
        index = core.Index(path)
        self.addCleanup(index.close)
        return index

    def test_tables_are_bound_by_name(self):
        index = self._index(build_index(["a.rda"]))
        self.assertEqual(index.tags, INDEX_TAGS)
        self.assertEqual(index.attrs, INDEX_ATTRS)

    def test_archive_files_keeps_document_order(self):
        names = ["maindata\\data0.rda", "maindata/data10.rda", "data2.rda",
                 "zz_patchfiles_1.rda"]
        index = self._index(build_index(names))
        self.assertEqual(index.archive_files(), names)

    def test_archive_files_survives_cache_round_trip(self):
        names = ["data0.rda", "data1.rda"]
        path = write_file(os.path.join(self.tmp, "file.db"), build_index(names))
        first = core.Index(path)
        self.addCleanup(first.close)
        self.assertEqual(first.archive_files(), names)
        second = core.Index(path)
        self.addCleanup(second.close)
        with mock.patch.object(second, "_walk", side_effect=AssertionError("cache missed")):
            self.assertEqual(second.archive_files(), names)

    def test_records_and_deleted_flag(self):
        records = [("data/a.xml", 0, 0, 10),
                   ("data/b.dds", 1, core.BLOCK_ZLIB, 20),
                   ("data/dead.xml", 1, core.BLOCK_DEL, 0)]
        index = self._index(build_index(["data0.rda", "data1.rda"], records))

        live = index.records()
        self.assertEqual([(r[0], r[1], r[2], r[4], r[6]) for r in live],
                         [("data/a.xml", 0, 0, 10, 1234),
                          ("data/b.dds", 1, core.BLOCK_ZLIB, 20, 1234)])
        self.assertIsNone(live[0][7])  # no ResidentBufferIndex attribute in this document
        self.assertEqual(index.deleted_records, 1)

        everything = index.records(skip_deleted=False)
        self.assertEqual([r[0] for r in everything], ["data/a.xml", "data/b.dds", "data/dead.xml"])

    def test_path_owners_maps_paths_to_archive_basenames(self):
        records = [("Data/A.xml", 0, 0, 1),
                   ("data/b.dds", 1, 0, 1),
                   ("data/c.dds|variant", 1, 0, 1),   # composite keys are skipped
                   ("data/orphan.xml", 7, 0, 1),      # index out of range is skipped
                   ("data/dead.xml", 0, core.BLOCK_DEL, 0)]
        index = self._index(build_index(["maindata\\data0.rda", "maindata/data1.rda"], records))
        self.assertEqual(index.path_owners(), {"data/a.xml": "data0.rda",
                                               "data/b.dds": "data1.rda"})

    def test_missing_archive_files_section_is_corrupt(self):
        db = FileDBBuilder({"None": TAG_NONE, "FileMap": 3}, INDEX_ATTRS)
        db.open(3)
        db.close()
        index = self._index(db.build())
        with self.assertRaises(core.Corrupt):
            index.archive_files()


class LoadOrderTests(TempDirTestCase):
    def _install(self, archives, game="1800", index_names=None) -> core.Install:
        maindata = os.path.join(self.tmp, "game", "maindata")
        os.makedirs(maindata)
        for name in archives:
            data = build_rda(core.V22, [BlockSpec([FileSpec(f"{name}.txt", name.encode())])])
            write_file(os.path.join(maindata, name), data)
        write_file(os.path.join(maindata, "notes.rda"), b"not an archive at all")
        install = core.Install(os.path.join(self.tmp, "game"), game)
        self.addCleanup(install.close)
        if index_names is not None:
            write_file(install.index_path, build_index(index_names))
        return install

    def _order(self, install, order):
        warnings = []
        refs = core.load_order(install, order, warnings.append)
        return refs, warnings

    def test_index_order_with_unlisted_and_missing_archives(self):
        install = self._install(
            ["data0.rda", "data1.rda", "data2.rda", "data10.rda", "zz_patch.rda"],
            index_names=["maindata\\DATA1.rda", "data0.rda", "maindata\\missing.rda",
                         "zz_patch.rda"])
        refs, warnings = self._order(install, "index")

        self.assertEqual([r.name for r in refs],
                         ["data1.rda", "data0.rda", "zz_patch.rda", "data2.rda", "data10.rda"])
        self.assertEqual([r.index for r in refs], [0, 1, 3, None, None])
        self.assertEqual([r.listed for r in refs], [True, True, True, False, False])
        self.assertEqual(refs[0].path, install.archive_path("data1.rda"))
        self.assertEqual(warnings, [
            "ArchiveFiles lists maindata\\missing.rda but maindata has no such archive; skipping",
            "data2.rda is not in ArchiveFiles; extracting it last",
            "data10.rda is not in ArchiveFiles; extracting it last",
        ])

    def test_numeric_and_name_orders(self):
        install = self._install(["zz_patch.rda", "data10.rda", "data2.rda", "data0.rda"])
        numeric, warnings = self._order(install, "numeric")
        self.assertEqual([r.name for r in numeric],
                         ["data0.rda", "data2.rda", "data10.rda", "zz_patch.rda"])
        self.assertEqual(warnings, [])
        self.assertTrue(all(r.index is None and not r.listed for r in numeric))
        by_name, _ = self._order(install, "name")
        self.assertEqual([r.name for r in by_name],
                         ["data0.rda", "data10.rda", "data2.rda", "zz_patch.rda"])

    def test_missing_index_falls_back_to_numeric_with_warning(self):
        install = self._install(["data10.rda", "data2.rda"])
        refs, warnings = self._order(install, "index")
        self.assertEqual([r.name for r in refs], ["data2.rda", "data10.rda"])
        self.assertEqual(len(warnings), 1)
        self.assertIn("falling back to --order numeric", warnings[0])

    def test_anno_2070_has_no_index_and_does_not_warn(self):
        install = self._install(["data10.rda", "data2.rda"], game="2070")
        refs, warnings = self._order(install, "index")
        self.assertEqual([r.name for r in refs], ["data2.rda", "data10.rda"])
        self.assertEqual(warnings, [])


class MergedViewTests(TempDirTestCase):
    """Base archive, an override patch, a delete patch, then a re-adding patch."""

    def setUp(self):
        super().setUp()
        maindata = os.path.join(self.tmp, "game", "maindata")
        os.makedirs(maindata)
        archives = {
            "data0.rda": [BlockSpec([FileSpec("data/Shared.xml", b"base"),
                                     FileSpec("data\\nested\\deep\\only_base.txt", b"base only"),
                                     FileSpec("data/doomed.xml", b"doomed"),
                                     FileSpec("data/phoenix.xml", b"first life")],
                                    core.BLOCK_ZLIB)],
            "data1.rda": [BlockSpec([FileSpec("DATA/shared.xml", b"patched")]),
                          BlockSpec([FileSpec("data/new_in_1.txt", b"new")],
                                    core.BLOCK_MEMRES | core.BLOCK_ZLIB)],
            "zz_patch1.rda": [BlockSpec([FileSpec("data/doomed.xml"),
                                         FileSpec("data/phoenix.xml")], core.BLOCK_DEL)],
            "zz_patch2.rda": [BlockSpec([FileSpec("data/phoenix.xml", b"second life")])],
        }
        for name, blocks in archives.items():
            write_file(os.path.join(maindata, name), build_rda(core.V22, blocks))
        self.install = core.Install(os.path.join(self.tmp, "game"), "117")
        self.addCleanup(self.install.close)
        write_file(self.install.index_path, build_index(list(archives)))

    def _load(self, ref):
        with core.Reader(ref.path) as reader:
            return core.parse_rda(reader, ref.name)

    def test_winner_deleted_and_first(self):
        refs = core.load_order(self.install, "index", self.fail)
        steps = []
        winner, deleted, first = core.merged_view(
            refs, self._load, on_step=lambda *step: steps.append(step))

        self.assertEqual(steps, [(1, 4, "data0.rda"), (2, 4, "data1.rda"),
                                 (3, 4, "zz_patch1.rda"), (4, 4, "zz_patch2.rda")])
        self.assertEqual({key: owner for key, (owner, _) in winner.items()}, {
            "data/shared.xml": "data1.rda",
            "data/nested/deep/only_base.txt": "data0.rda",
            "data/new_in_1.txt": "data1.rda",
            "data/phoenix.xml": "zz_patch2.rda",
        })
        self.assertEqual(deleted, {"data/doomed.xml"})
        self.assertEqual(first["data/shared.xml"], "data0.rda")
        self.assertEqual(first["data/phoenix.xml"], "data0.rda")
        self.assertEqual(first["data/new_in_1.txt"], "data1.rda")
        self.assertEqual(first["data/doomed.xml"], "data0.rda")

        contents = {}
        for key, (owner, entry) in winner.items():
            with core.Reader(self.install.archive_path(owner)) as reader:
                contents[key] = core.entry_bytes(reader, entry)
        self.assertEqual(contents, {
            "data/shared.xml": b"patched",
            "data/nested/deep/only_base.txt": b"base only",
            "data/new_in_1.txt": b"new",
            "data/phoenix.xml": b"second life",
        })

    def test_tombstone_in_last_archive_removes_winner(self):
        refs = core.load_order(self.install, "index", self.fail)[:3]
        winner, deleted, _ = core.merged_view(refs, self._load)
        self.assertEqual(deleted, {"data/doomed.xml", "data/phoenix.xml"})
        self.assertNotIn("data/phoenix.xml", winner)

    def test_patch_archive_reads_back_on_its_own(self):
        self.assertEqual(read_all(self.install.archive_path("zz_patch2.rda")),
                         {"data/phoenix.xml": b"second life"})


if __name__ == "__main__":
    unittest.main()
