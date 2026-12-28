#!/usr/bin/env python3
"""
anno-rda-extract - extract Anno 117 / Anno 1800 RDA archives in the game's own load order.

The order is not guessed from file names. The game keeps it in
    maindata\\file_h.db   (Anno 117)   /   maindata\\file.db   (Anno 1800)
under the ArchiveFiles section: the first entry loads first, a later entry wins, and
the zz_patchfiles_* archives come last. This tool reads that list, extracts every
archive in exactly that order, lets a later copy overwrite an earlier one, and applies
the tombstone entries (block flag 8) that delete the files a patch removed.

Two strategies:
  layered  walk the archives in load order, overwrite, delete tombstones   (default)
  index    take the winner per path from the game index (the engine's own view)

Run `anno_rda_extract.py --help` for every option; README.md has worked examples.
"""

from __future__ import annotations

import argparse
import fnmatch
import functools
import gzip
import hashlib
import json
import mmap
import os
import posixpath
import re
import shutil
import struct
import sys
import threading
import time
import weakref
import zlib
from concurrent.futures import ThreadPoolExecutor

from external_tools import find_texconv, no_window_flags

VERSION = "1.0.0"

# ---------------------------------------------------------------- RDA format
#
# Two versions share one shape (RDAExplorer wiki, "RDA File Format"):
#   v2.0  Anno 2070      UTF-16 magic, 1048 B header, u32 fields, 540 B entries,
#                        20 B block header, 8 B memres info, XOR encryption
#   v2.2  Anno 117/1800  UTF-8 magic,  792 B header, u64 fields, 560 B entries,
#                        32 B block header, 16 B memres info, no encryption known
#
# Layout of a block, low to high: member data, file headers, optional
# memory-resident info, 32/20-byte block header. The block header's `next`
# links to the next block; the last one equals the file size.
#
# Block flags: 1 = zlib (the file-header table, and each member unless the
# block is memory-resident), 2 = XOR (same scopes), 4 = memory-resident
# (one contiguous data section before the headers, member offsets relative
# to it), 8 = tombstone (the single path names a file a patch deleted).

V20_TEXT = b"Resource File V2.0"
V22_MAGIC = b"Resource File V2.2"
V20_MAGIC = b"".join(bytes((byte, 0)) for byte in V20_TEXT)

PATH_FIELD = 520
BLOCK_ZLIB = 1
BLOCK_XOR = 2
BLOCK_MEMRES = 4
BLOCK_DEL = 8

CHUNK = 1 << 20
MAX_ANOMALIES = 8
SIDECAR_DEFAULT = "_a7m"
MARKER_FILES = {"_manifest.tsv", "_extract.log"}


class ExtractError(Exception):
    """A fatal, user-facing problem."""


class Unsupported(ExtractError):
    """A container feature this tool deliberately refuses."""


class Corrupt(ExtractError):
    """The archive does not match the format invariants."""


def align8(n: int) -> int:
    return (n + 7) & ~7


class Layout:
    """Sizes and field widths of one RDA version."""

    __slots__ = ("name", "magic", "header", "word", "entry", "block", "memres", "crypts",
                 "size_fmt", "entry_fmt")

    def __init__(self, name, magic, header, word, entry, block, memres, crypts):
        self.name = name
        self.magic = magic
        self.header = header
        self.word = word
        self.entry = entry
        self.block = block
        self.memres = memres
        self.crypts = crypts
        self.size_fmt = struct.Struct("<" + ("QQQ" if word == 8 else "III"))
        self.entry_fmt = struct.Struct("<" + ("QQQQ" if word == 8 else "IIII"))

    @property
    def first_field(self) -> int:
        """Offset of the first-block pointer inside the header."""
        return self.header - self.word

    def word_at(self, buf: bytes, off: int) -> int:
        return int.from_bytes(buf[off:off + self.word], "little")

    def unpack_block(self, raw: bytes):
        flags, count = struct.unpack_from("<II", raw, 0)
        sizes = self.size_fmt.unpack_from(raw, 8)
        return flags, count, sizes[0], sizes[1], sizes[2]

    def unpack_entry(self, rec: bytes):
        return self.entry_fmt.unpack_from(rec, PATH_FIELD)


V20 = Layout("v2.0", V20_MAGIC, 1048, 4, 540, 20, 8, True)
V22 = Layout("v2.2", V22_MAGIC, 792, 8, 560, 32, 16, False)
LAYOUTS = (V22, V20)


def detect_layout(head: bytes):
    for layout in LAYOUTS:
        if head[:len(layout.magic)] == layout.magic:
            return layout
    return None


def crypt_bytes(data: bytes) -> bytes:
    """v2.0 block encryption: XOR each u16 with an MSVC rand() key.

    Seed 666666, state = state*214013 + 2531011, key = (state >> 16) & 0x7FFF.
    The transform is its own inverse; a trailing odd byte stays as stored.
    """
    out = bytearray(data)
    x = 666_666
    for i in range(0, len(out) - 1, 2):
        x = (x * 214_013 + 2_531_011) & 0xFFFFFFFF
        key = (x >> 16) & 0x7FFF
        out[i] ^= key & 0xFF
        out[i + 1] ^= key >> 8
    return bytes(out)


def inflate(stored: bytes, want: int, what: str) -> bytes:
    # Bound the output: a tiny stream must not balloon past the declared size.
    try:
        stream = zlib.decompressobj()
        out = stream.decompress(stored, want + 1)
    except zlib.error as exc:
        raise Corrupt(f"{what}: zlib stream failed ({exc})")
    if len(out) > want or stream.unconsumed_tail:
        raise Corrupt(f"{what}: inflates past the expected {want} B")
    if len(out) != want:
        raise Corrupt(f"{what}: inflated to {len(out)} B, expected {want}")
    return out


class Reader:
    """Random access to an archive: a file on disk or bytes already in memory.

    Threads may read at once: each borrows a file handle of its own, since the
    place in a file belongs to its handle. A read under way when the reader is
    closed still ends well."""

    __slots__ = ("path", "data", "size", "fh", "name", "_free")

    def __init__(self, path=None, data=None, name=None):
        self.path = path
        self.data = data
        self.fh = None
        self._free = []         # handles nobody reads with; append and pop are atomic
        if data is not None:
            self.size = len(data)
            self.name = name or "<memory>"
        else:
            self.fh = open(path, "rb")
            self._free.append(self.fh)
            self.size = os.fstat(self.fh.fileno()).st_size
            self.name = name or os.path.basename(path)

    def read_at(self, off: int, n: int) -> bytes:
        if n <= 0:
            return b""
        if off < 0 or off + n > self.size:
            raise Corrupt(f"{self.name}: reading {n} B at {off} runs past the end ({self.size} B)")
        if self.data is not None:
            return self.data[off:off + n]
        try:
            handle = self._free.pop()
        except IndexError:
            handle = open(self.path, "rb")
        try:
            handle.seek(off)
            out = handle.read(n)
        finally:
            self._free.append(handle)
            if self.fh is None:         # closed meanwhile
                self._close_free()
        if len(out) != n:
            raise Corrupt(f"{self.name}: short read at {off}")
        return out

    def _close_free(self):
        while self._free:
            try:
                handle = self._free.pop()
            except IndexError:          # another thread took the last one
                return
            handle.close()

    def close(self):
        self.fh = None
        self._close_free()

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()


class Entry:
    """One file inside an archive, with its bytes already located."""

    __slots__ = ("path", "off", "stored", "raw_size", "mtime", "zlib", "crypt", "section")

    def __init__(self, path, off, stored, raw_size, mtime, zlib, crypt=False, section=None):
        self.path = path
        self.off = off
        self.stored = stored
        self.raw_size = raw_size
        self.mtime = mtime
        self.zlib = zlib
        self.crypt = crypt
        self.section = section     # decoded memory-resident section, or None

    def __repr__(self):
        return f"Entry({self.path!r}, off={self.off}, stored={self.stored})"


def read_path_field(raw: bytes) -> str:
    """The 520-byte name field: UTF-16LE, NUL terminated, zero padded."""
    end = 0
    limit = min(len(raw), PATH_FIELD)
    while end + 1 < limit:
        if raw[end] == 0 and raw[end + 1] == 0:
            break
        end += 2
    return raw[:end].decode("utf-16-le", "replace").replace("\\", "/")


class Archive:
    """A parsed RDA: live entries by lowercase path, plus its tombstone paths."""

    def __init__(self, name):
        self.name = name
        self.path = None
        self.size = 0
        self.version = None
        self.blocks = 0
        self.entries = {}        # lowercase virtual path -> Entry (last one wins)
        self.tombstones = []     # virtual paths a patch deleted
        self.anomalies = []
        self.live_count = 0
        self.tomb_count = 0
        self.raw_bytes = 0

    def note(self, text):
        if len(self.anomalies) < MAX_ANOMALIES:
            self.anomalies.append(text)

    def __repr__(self):
        return f"Archive({self.name!r}, {self.version}, {len(self.entries)} live, " \
               f"{len(self.tombstones)} tomb)"


def parse_rda(reader: Reader, name: str, want_entries: bool = True) -> Archive:
    """Walk the header and the forward chain of block headers."""
    head = reader.read_at(0, min(reader.size, max(l.header for l in LAYOUTS)))
    layout = detect_layout(head)
    if layout is None:
        raise Corrupt(f"{name}: not an RDA v2.0 or v2.2 archive (magic {head[:18]!r})")
    if reader.size < layout.header:
        raise Corrupt(f"{name}: {reader.size} B is shorter than the {layout.header} B header")

    head = reader.read_at(0, layout.header)
    first = layout.word_at(head, layout.first_field)
    if not layout.header <= first < reader.size:
        raise Corrupt(f"{name}: first block offset {first} is outside "
                      f"[{layout.header}, {reader.size})")

    arch = Archive(name)
    arch.path = reader.path
    arch.size = reader.size
    arch.version = layout.name
    off = first
    region_start = layout.header

    while off < reader.size:
        if off + layout.block > reader.size:
            raise Corrupt(f"{name}: block header at {off} runs past the end of the file")
        flags, count, csize, usize, nxt = layout.unpack_block(reader.read_at(off, layout.block))
        if (flags & BLOCK_XOR) and not layout.crypts:
            raise Unsupported(
                f"{name}: XOR-encrypted {layout.name} block at {off}. No v2.2 key scheme is "
                f"known; this tool refuses rather than write undecoded bytes."
            )
        if usize != count * layout.entry:
            raise Corrupt(f"{name}: block at {off} says {count} entries but {usize} B "
                          f"(expected {count * layout.entry})")
        if nxt <= off:
            raise Corrupt(f"{name}: block chain does not advance at {off} (next {nxt})")
        arch.blocks += 1
        if flags & BLOCK_DEL:
            arch.tomb_count += count
        else:
            arch.live_count += count

        if want_entries and count:
            memres = bool(flags & BLOCK_MEMRES)
            dir_end = off - (layout.memres if memres else 0)
            dir_start = dir_end - csize
            if dir_start < region_start:
                raise Corrupt(f"{name}: block at {off} headers would start before its region")
            table = reader.read_at(dir_start, csize)
            if flags & BLOCK_XOR:
                table = crypt_bytes(table)
            if flags & BLOCK_ZLIB:
                table = inflate(table, usize, f"{name}: block at {off} file-headers")
            elif csize != usize:
                raise Corrupt(f"{name}: block at {off} stores {csize} B for {count} entries")

            section = None
            if memres:
                info = reader.read_at(dir_end, layout.memres)
                if layout.memres == 16:
                    section_stored, section_raw = struct.unpack("<QQ", info)
                else:
                    section_stored, section_raw = struct.unpack("<II", info)
                section_start = dir_start - section_stored
                if section_start < region_start:
                    raise Corrupt(f"{name}: block at {off} memory section starts before its region")
                section = reader.read_at(section_start, section_stored)
                if flags & BLOCK_XOR:
                    section = crypt_bytes(section)
                if flags & BLOCK_ZLIB:
                    section = inflate(section, section_raw, f"{name}: block at {off} memory section")
                elif section_stored != section_raw:
                    raise Corrupt(f"{name}: block at {off} memory section is not zlib "
                                  f"({section_stored} B stored, {section_raw} B expected)")

            tombstone_block = bool(flags & BLOCK_DEL)
            for i in range(count):
                rec = table[i * layout.entry:(i + 1) * layout.entry]
                path = read_path_field(rec)
                pos, stored, raw_size, mtime = layout.unpack_entry(rec)
                if not path:
                    arch.note(f"empty path in the block at {off}")
                    continue
                if tombstone_block:
                    arch.tombstones.append(path)
                    continue
                if section is not None:
                    if pos + raw_size > len(section):
                        arch.note(f"{path}: {raw_size} B at {pos} run past the "
                                  f"{len(section)} B memory section")
                    entry = Entry(path, pos, raw_size, raw_size, mtime, False, False, section)
                else:
                    if stored and pos + stored > dir_start:
                        arch.note(f"{path}: {stored} B at {pos} run past the headers at {dir_start}")
                    elif pos + stored > reader.size:
                        arch.note(f"{path}: {stored} B at {pos} run past the end of the file")
                    entry = Entry(path, pos, stored, raw_size, mtime,
                                  bool(flags & BLOCK_ZLIB), bool(flags & BLOCK_XOR))
                arch.entries[path.lower()] = entry
                arch.raw_bytes += raw_size if section is not None else stored
        region_start = off + layout.block
        off = nxt

    if off != reader.size:
        raise Corrupt(f"{name}: block chain ends at {off}, the file is {reader.size} B")
    return arch


def entry_bytes(reader: Reader, entry: Entry) -> bytes:
    if entry.section is not None:
        chunk = entry.section[entry.off:entry.off + entry.raw_size]
        if len(chunk) != entry.raw_size:
            raise Corrupt(f"{entry.path}: memory section is too short")
        return chunk
    raw = reader.read_at(entry.off, entry.stored)
    if entry.crypt:
        raw = crypt_bytes(raw)
    if entry.zlib:
        return inflate(raw, entry.raw_size, entry.path)
    if entry.stored != entry.raw_size:
        raise Corrupt(f"{entry.path}: stored {entry.stored} B but {entry.raw_size} B expected, "
                      f"and the block is not marked zlib")
    return raw


# ---------------------------------------------------------------- FileDB index

def _close_index_resources(buf, fh):
    """Release a FileDB mapping and handle without masking the caller's exception."""
    if isinstance(buf, mmap.mmap):
        try:
            buf.close()
        except (BufferError, ValueError):
            pass
    if fh is not None:
        try:
            fh.close()
        except OSError:
            pass


class Index:
    """
    maindata\\file_h.db (117) or maindata\\file.db (1800): a FileDB v3 document.

    Only two sections matter here:
      ArchiveFiles  the load order, one UTF-16 name per entry
      FileMap       one record per virtual path (FileName, Flags, sizes, ...)
    Field ids are bound by name from the document's own dictionaries, never by position.
    """

    def __init__(self, path: str):
        self.path = path
        self.size = os.path.getsize(path)
        self._fh = open(path, "rb")
        self._closed = False
        try:
            try:
                self.buf = mmap.mmap(self._fh.fileno(), 0, access=mmap.ACCESS_READ)
            except (ValueError, OSError):
                self.buf = self._fh.read()
            if self.size < 32:
                raise Corrupt(f"{path}: not a FileDB document (too short)")
            tag_off, attr_off = struct.unpack_from("<II", self.buf, self.size - 16)
            self.tags = self._table(tag_off, "tag")
            self.attrs = self._table(attr_off, "attribute")
        except Exception:
            _close_index_resources(getattr(self, "buf", None), self._fh)
            self._closed = True
            raise
        self._finalizer = weakref.finalize(
            self, _close_index_resources, self.buf, self._fh)
        self._archive_files = None
        self._record_ids = None
        self._path_owners = None
        self.deleted_records = 0

    def close(self):
        """Release the mapping and handle; safe to call more than once."""
        if getattr(self, "_closed", False):
            return
        self._closed = True
        finalizer = getattr(self, "_finalizer", None)
        if finalizer is not None:
            finalizer()
        else:
            _close_index_resources(getattr(self, "buf", None),
                                   getattr(self, "_fh", None))
        self.buf = b""
        self._fh = None

    def _table(self, off: int, what: str) -> dict:
        if not 0 <= off < self.size - 4:
            raise Corrupt(f"{self.path}: {what} table offset {off} is outside the file")
        count = struct.unpack_from("<I", self.buf, off)[0]
        if count > 4096:
            raise Corrupt(f"{self.path}: {what} table claims {count} entries")
        if off + 4 + count * 2 > self.size:
            raise Corrupt(f"{self.path}: {what} table runs past the end of the file")
        ids = struct.unpack_from("<%dH" % count, self.buf, off + 4)
        p = off + 4 + count * 2
        names = []
        for _ in range(count):
            end = self.buf.find(b"\x00", p, p + 256)
            if end < 0:
                raise Corrupt(f"{self.path}: unterminated name in the {what} table")
            names.append(self.buf[p:end].decode("ascii", "replace"))
            p = end + 1
        return {name: ident for name, ident in zip(names, ids)}

    def _walk(self, on_frame_end):
        """Depth-first walk of the chunk stream. `on_frame_end` returns True to stop."""
        buf = self.buf
        frames = [{"id": 0, "attrs": {}, "key": None, "extra": None}]
        pos = 0
        while True:
            if pos + 8 > self.size:
                raise Corrupt(f"{self.path}: chunk stream overruns the document at {pos}")
            length, ident = struct.unpack_from("<II", buf, pos)
            pos += 8
            if ident == 0:
                frame = frames.pop()
                if not frames:
                    return
                if on_frame_end(frame, frames[-1]):
                    return
                continue
            if ident >= 0x8000:
                if length:
                    if pos + length > self.size:
                        raise Corrupt(f"{self.path}: attribute of {length} B at {pos} "
                                      f"runs past the end of the document")
                    payload = buf[pos:pos + length]
                    if ident == 0x8000:
                        current = frames[-1]
                        if current["key"] is None:
                            current["key"] = payload
                        else:
                            if current["extra"] is None:
                                current["extra"] = []
                            current["extra"].append(payload)
                    else:
                        frames[-1]["attrs"][ident] = payload
                    pos += align8(length)
                continue
            frames.append({"id": ident, "attrs": {}, "key": None, "extra": None})

    # -- ArchiveFiles -------------------------------------------------------

    def archive_files(self) -> list:
        if self._archive_files is not None:
            return self._archive_files
        cache_path = self._archive_files_cache_path()
        if cache_path and os.path.isfile(cache_path):
            try:
                with open(cache_path, encoding="utf-8") as fh:
                    cached = json.load(fh)
                if (isinstance(cached, list) and cached
                        and all(isinstance(name, str) for name in cached)):
                    self._archive_files = cached
                    return cached
            except (OSError, ValueError):
                pass
        section = self.tags.get("ArchiveFiles")
        if section is None:
            raise Corrupt(f"{self.path}: no ArchiveFiles section")
        names = []

        def on_end(frame, parent):
            if parent["id"] == section and frame["id"] == 1:
                payloads = [p for p in (frame["key"], *(frame["extra"] or []),
                                        *frame["attrs"].values()) if p]
                best = max(payloads, key=len, default=b"")
                text = best.decode("utf-16-le", "replace").split("\x00")[0]
                if text:
                    names.append(text)
            return frame["id"] == section

        self._walk(on_end)
        if not names:
            raise Corrupt(f"{self.path}: ArchiveFiles section is empty")
        self._archive_files = names
        if cache_path:
            temp = f"{cache_path}.{os.getpid()}.tmp"
            try:
                with open(temp, "w", encoding="utf-8") as fh:
                    json.dump(names, fh)
                os.replace(temp, cache_path)
            except OSError:
                try:
                    os.remove(temp)
                except OSError:
                    pass
        return names

    def _archive_files_cache_path(self):
        try:
            stat = os.stat(self.path)
        except OSError:
            return ""
        digest = hashlib.sha1(
            f"{os.path.abspath(self.path)}|{stat.st_size}|{stat.st_mtime_ns}"
            .encode("utf-8", "replace")).hexdigest()
        base = (os.environ.get("LOCALAPPDATA")
                or os.environ.get("XDG_CACHE_HOME")
                or os.path.join(os.path.expanduser("~"), ".cache"))
        folder = os.path.join(base, "anno-rda-extract", "cache")
        try:
            os.makedirs(folder, exist_ok=True)
        except OSError:
            return ""
        return os.path.join(folder, f"archive-files-v1-{digest}.json")

    def path_owners(self):
        """Virtual path -> winning archive name, without parsing every RDA.

        The FileMap already records the archive index; this is the cheap map used
        by dependency resolution and extraction to avoid opening all 43 archives.
        """
        if self._path_owners is not None:
            return self._path_owners
        cache_path = self._path_owners_cache_path()
        if cache_path and os.path.isfile(cache_path):
            try:
                with gzip.open(cache_path, "rt", encoding="utf-8") as fh:
                    cached = json.load(fh)
                if (isinstance(cached, dict) and cached
                        and all(isinstance(k, str) and isinstance(v, str)
                                for k, v in cached.items())):
                    self._path_owners = cached
                    return cached
            except (OSError, EOFError, ValueError, UnicodeDecodeError):
                pass
        names = [os.path.basename(name.replace("\\", "/"))
                 for name in self.archive_files()]
        owners = {}
        for record in self.records(skip_deleted=True):
            path, archive_index = record[0], record[1]
            if "|" in path or not 0 <= archive_index < len(names):
                continue
            owners[path.lower()] = names[archive_index]
        self._path_owners = owners
        if cache_path:
            temp = f"{cache_path}.{os.getpid()}.tmp"
            try:
                with gzip.open(temp, "wt", encoding="utf-8", compresslevel=1) as fh:
                    json.dump(owners, fh, separators=(",", ":"))
                os.replace(temp, cache_path)
            except OSError:
                try:
                    os.remove(temp)
                except OSError:
                    pass
        return owners

    def _path_owners_cache_path(self):
        try:
            stat = os.stat(self.path)
        except OSError:
            return ""
        digest = hashlib.sha1(
            f"{os.path.abspath(self.path)}|{stat.st_size}|{stat.st_mtime_ns}"
            .encode("utf-8", "replace")).hexdigest()
        base = (os.environ.get("LOCALAPPDATA")
                or os.environ.get("XDG_CACHE_HOME")
                or os.path.join(os.path.expanduser("~"), ".cache"))
        folder = os.path.join(base, "anno-rda-extract", "cache")
        try:
            os.makedirs(folder, exist_ok=True)
        except OSError:
            return ""
        return os.path.join(folder, f"path-owners-v2-{digest}.json.gz")

    # -- FileMap records ----------------------------------------------------

    def records(self, skip_deleted=True):
        """Return [(path, archive_index, flags, position, comp, uncomp, mtime, resident)]."""
        filemap = self.tags.get("FileMap")
        if filemap is None:
            raise Corrupt(f"{self.path}: no FileMap section")
        ids = tuple(self.attrs.get(n) for n in (
            "FileName", "ArchiveFileIndex", "Position", "CompressedSize",
            "UncompressedSize", "ModificationTime", "Flags", "ResidentBufferIndex"))
        fn, fi, pos, cs, us, mt, fl, rbi = ids
        if fn is None:
            raise Corrupt(f"{self.path}: no FileName attribute")
        out = []
        deleted = 0

        def on_end(frame, parent):
            nonlocal deleted
            if parent["id"] != filemap or frame["id"] != 1:
                return False
            attrs = frame["attrs"]
            payload = attrs.get(fn) or frame["key"]
            if not payload:
                return False
            flags = struct.unpack_from("<I", attrs[fl])[0] if fl in attrs else 0
            if flags & BLOCK_DEL:
                deleted += 1
                if skip_deleted:
                    return False
            path = payload.decode("utf-16-le", "replace").split("\x00")[0]
            if not path:
                return False
            out.append((
                path, struct.unpack_from("<I", attrs[fi])[0] if fi in attrs else 0, flags,
                struct.unpack_from("<Q", attrs[pos])[0] if pos in attrs else None,
                struct.unpack_from("<Q", attrs[cs])[0] if cs in attrs else None,
                struct.unpack_from("<Q", attrs[us])[0] if us in attrs else None,
                struct.unpack_from("<Q", attrs[mt])[0] if mt in attrs else None,
                struct.unpack_from("<I", attrs[rbi])[0] if rbi in attrs else None,
            ))
            return False

        try:
            self._walk(on_end)
        except struct.error as exc:
            raise Corrupt(f"{self.path}: truncated FileMap record ({exc})")
        self.deleted_records = deleted
        return out


# ---------------------------------------------------------------- installs

GAME_LABELS = {"117": "Anno 117: Pax Romana", "1800": "Anno 1800", "2070": "Anno 2070"}

def _steam_roots():
    """Steam root and library folders, from the registry and libraryfolders.vdf."""
    try:
        import winreg
    except ImportError:
        winreg = None
    roots = set()
    candidates = []
    if winreg is not None:
        for hive, key, value in (
            (winreg.HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
            (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
            (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
        ):
            try:
                with winreg.OpenKey(hive, key) as handle:
                    candidates.append(winreg.QueryValueEx(handle, value)[0])
            except OSError:
                pass
    if os.name == "nt":
        for var in ("ProgramFiles(x86)", "ProgramFiles"):
            base = os.environ.get(var)
            if base:
                candidates.append(os.path.join(base, "Steam"))
    else:
        home = os.path.expanduser("~")
        for base in (os.environ.get("XDG_DATA_HOME"),
                     os.path.join(home, ".local", "share"),
                     os.path.join(home, ".steam"),
                     os.path.join(home, ".steam", "root"),
                     os.path.join(home, ".var", "app", "com.valvesoftware.Steam",
                                  ".local", "share")):
            if not base:
                continue
            candidates.append(os.path.join(base, "Steam"))
            candidates.append(os.path.join(base, "steam"))
    for candidate in candidates:
        if not candidate or not os.path.isdir(candidate):
            continue
        steam = os.path.normpath(str(candidate))
        roots.add(steam)
        for vdf in (os.path.join(steam, "steamapps", "libraryfolders.vdf"),
                    os.path.join(steam, "config", "libraryfolders.vdf")):
            try:
                with open(vdf, encoding="utf-8", errors="replace") as fh:
                    text = fh.read()
            except OSError:
                continue
            for match in re.finditer(r'"path"\s+"([^"]*)"', text):
                library = match.group(1)
                if os.name == "nt":
                    library = library.replace("\\\\", "\\")
                if os.path.isdir(library):
                    roots.add(os.path.normpath(library))
    return roots


def _ubisoft_roots():
    """Ubisoft Connect install folders from the registry, plus the launcher default."""
    roots = set()
    if os.name != "nt":
        return roots
    try:
        import winreg
    except ImportError:
        return roots
    for key in (r"SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs",
                r"SOFTWARE\Ubisoft\Launcher\Installs"):
        try:
            with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, key, 0,
                                winreg.KEY_READ | winreg.KEY_WOW64_32KEY) as parent:
                index = 0
                while True:
                    try:
                        name = winreg.EnumKey(parent, index)
                    except OSError:
                        break
                    index += 1
                    try:
                        with winreg.OpenKey(parent, name) as item:
                            value = winreg.QueryValueEx(item, "InstallDir")[0]
                        if value and os.path.isdir(value):
                            roots.add(os.path.normpath(value))
                    except OSError:
                        pass
        except OSError:
            pass
    base = os.environ.get("ProgramFiles(x86)")
    if base:
        default = os.path.join(base, "Ubisoft", "Ubisoft Game Launcher", "games")
        if os.path.isdir(default):
            roots.add(default)
    return roots


def _epic_roots():
    """Game folders from Epic Games Launcher manifests."""
    roots = set()
    if os.name != "nt":
        return roots
    program_data = os.environ.get("ProgramData")
    if not program_data:
        return roots
    manifests = os.path.join(program_data, "Epic", "EpicGamesLauncher", "Data", "Manifests")
    try:
        names = os.listdir(manifests)
    except OSError:
        return roots
    for name in names:
        if not name.lower().endswith(".item"):
            continue
        try:
            with open(os.path.join(manifests, name), encoding="utf-8",
                      errors="replace") as fh:
                text = fh.read().lstrip("\ufeff")
            value = json.loads(text).get("InstallLocation")
        except (OSError, ValueError):
            continue
        if value and os.path.isdir(value):
            roots.add(os.path.normpath(value))
    return roots


def _candidate_game_dirs():
    """Yield every Anno install folder that has a maindata directory."""
    seen = set()
    for var in ("ANNO117_DIR", "ANNO117_PATH", "ANNO1800_DIR", "ANNO2070_DIR"):
        value = os.environ.get(var)
        if value and os.path.isdir(os.path.join(value, "maindata")):
            seen.add(os.path.normcase(os.path.realpath(value)))
            yield os.path.abspath(value)
    roots = [os.path.join(steam, "steamapps", "common") for steam in _steam_roots()]
    home_games = os.path.join(os.path.expanduser("~"), "Games")
    if os.name != "nt" and os.path.isdir(home_games):
        roots.append(home_games)
    roots.extend(_ubisoft_roots())
    roots.extend(_epic_roots())
    for root in roots:
        candidates = []
        if os.path.isdir(os.path.join(root, "maindata")):
            candidates.append(root)
        else:
            try:
                names = os.listdir(root)
            except OSError:
                continue
            for name in names:
                if "anno" in name.lower():
                    candidates.append(os.path.join(root, name))
        for path in candidates:
            if not os.path.isdir(os.path.join(path, "maindata")):
                continue
            real = os.path.normcase(os.path.realpath(path))
            if real in seen:
                continue
            seen.add(real)
            yield os.path.abspath(path)


class Install:
    def __init__(self, root: str, game: str):
        self.root = root
        self.maindata = os.path.join(root, "maindata")
        self.game = game
        self._index = None
        # Archives archives_on_disk() could not open: lower name -> (name, error).
        self.unreadable_archives = {}
        index_name = "file_h.db" if game == "117" else "file.db"
        self.index_path = os.path.join(self.maindata, index_name)

    @classmethod
    def detect(cls, game, game_dir) -> "Install":
        if game_dir:
            root, maindata = cls._split(game_dir)
            if not os.path.isdir(maindata):
                raise ExtractError(f"{maindata} is not a maindata folder")
            if game and game not in GAME_LABELS:
                raise ExtractError(f"unsupported game {game!r}; use 117, 1800 or 2070")
            try:
                guessed = cls._guess_game(maindata)
            except ExtractError:
                if not game:
                    raise
                # The GUI lets the user name the game of a folder it cannot identify.
                return cls(root, game)
            if game:
                if guessed != game:
                    raise ExtractError(
                        f"--game {game} does not match {maindata}, which looks like "
                        f"Anno {guessed}")
            game = guessed
            return cls(root, game)

        want = [game] if game else ["117", "1800", "2070"]
        env = {"117": ["ANNO117_DIR", "ANNO117_PATH"], "1800": ["ANNO1800_DIR"],
               "2070": ["ANNO2070_DIR"]}
        for g in want:
            for var in env[g]:
                value = os.environ.get(var)
                if value and os.path.isdir(os.path.join(value, "maindata")):
                    return cls(os.path.abspath(value), g)
        unidentified = []
        for path in _candidate_game_dirs():
            try:
                guess = cls._guess_game(os.path.join(path, "maindata"))
            except ExtractError as exc:
                unidentified.append((path, str(exc)))
                continue
            if game and guess != game:
                continue
            return cls(path, game or guess)
        wanted = f"an Anno {game} install" if game else "an Anno install"
        message = (
            f"could not find {wanted}. Pass --game-dir \"<install folder>\" "
            f"(the folder that contains maindata), or set ANNO117_DIR / ANNO1800_DIR / "
            f"ANNO2070_DIR."
        )
        if unidentified and not game:
            path, reason = unidentified[0]
            message += f"\nFirst unidentified install candidate: {path}\n  {reason}"
        raise ExtractError(message)

    @staticmethod
    def _guess_game(maindata: str) -> str:
        if os.path.isfile(os.path.join(maindata, "file_h.db")):
            return "117"
        if os.path.isfile(os.path.join(maindata, "file.db")):
            return "1800"
        layouts = set()
        unreadable = []
        try:
            with os.scandir(maindata) as scan:
                for item in scan:
                    if not item.name.lower().endswith(".rda"):
                        continue
                    try:
                        with open(item.path, "rb") as fh:
                            head = fh.read(36)
                    except OSError as exc:
                        unreadable.append((item.name, str(exc)))
                        continue
                    layout = detect_layout(head)
                    if layout is not None:
                        layouts.add(layout.name)
        except OSError as exc:
            raise ExtractError(f"cannot inspect game archives in {maindata}: {exc}") from exc
        if layouts == {V20.name}:
            return "2070"
        if layouts == {V22.name}:
            raise ExtractError(
                f"v2.2 archives in {maindata} cannot distinguish Anno 117 from Anno 1800; "
                "pass --game 117 or --game 1800 with --game-dir")
        if layouts:
            raise ExtractError(f"mixed or ambiguous RDA versions in {maindata}: "
                               + ", ".join(sorted(layouts)))
        reason = ""
        if unreadable:
            reason = f"; could not read {len(unreadable)} archive(s), first: {unreadable[0][0]}"
        raise ExtractError(
            f"could not identify the Anno version in {maindata}; expected file_h.db (117), "
            f"file.db (1800), or readable v2.0 Anno 2070 archives{reason}")

    @staticmethod
    def _split(path: str):
        path = os.path.abspath(path)
        if os.path.basename(path).lower() == "maindata":
            return os.path.dirname(path), path
        return path, os.path.join(path, "maindata")

    @property
    def index(self) -> Index:
        if self._index is None:
            if not os.path.isfile(self.index_path):
                raise ExtractError(f"{self.index_path} is missing")
            self._index = Index(self.index_path)
        return self._index

    def close(self):
        """Close the lazily opened game index, if any."""
        if self._index is not None:
            self._index.close()
            self._index = None

    def has_index(self) -> bool:
        return os.path.isfile(self.index_path)

    def archives_on_disk(self) -> list:
        """Names of the RDA archives in maindata; unopenable ones go to unreadable_archives."""
        out = []
        self.unreadable_archives = {}
        with os.scandir(self.maindata) as it:
            for item in it:
                if not item.is_file() or not item.name.lower().endswith(".rda"):
                    continue
                try:
                    with open(item.path, "rb") as fh:
                        head = fh.read(36)
                except OSError as exc:
                    # Locked or permission-denied: left out, but load_order says so.
                    self.unreadable_archives[item.name.lower()] = (item.name, str(exc))
                    continue
                if detect_layout(head) is not None:
                    out.append(item.name)
        return out

    def archive_path(self, name: str) -> str:
        return os.path.join(self.maindata, name)


def natural_key(name: str):
    stem = name[:-4] if name.lower().endswith(".rda") else name
    low = stem.lower()
    zz = 1 if low.startswith("zz_") else 0
    match = re.match(r"^(.*?)(\d+)$", low)
    if match:
        return (zz, match.group(1), int(match.group(2)), low)
    return (zz, low, -1, low)


class ArchiveRef:
    __slots__ = ("name", "path", "index", "listed")

    def __init__(self, name, path, index, listed):
        self.name = name
        self.path = path
        self.index = index      # position in ArchiveFiles, or None
        self.listed = listed

    def __repr__(self):
        return self.name


def load_order(install: Install, order: str, warn) -> list:
    """ArchiveFiles order when available, otherwise a documented fallback."""
    on_disk = install.archives_on_disk()
    by_lower = {name.lower(): name for name in on_disk}
    unreadable = getattr(install, "unreadable_archives", {})  # test doubles may omit it
    for name, error in unreadable.values():
        warn(f"{name} could not be opened ({error}); it is not extracted or verified")
    if order == "index":
        if not install.has_index():
            if install.game != "2070":
                warn(f"{install.index_path} is missing; falling back to --order numeric")
            order = "numeric"
        else:
            refs = []
            seen = set()
            for position, raw in enumerate(install.index.archive_files()):
                name = os.path.basename(raw.replace("\\", "/"))
                actual = by_lower.get(name.lower())
                if actual is None:
                    if name.lower() not in unreadable:
                        warn(f"ArchiveFiles lists {raw} but maindata has no such archive; "
                             "skipping")
                    continue
                refs.append(ArchiveRef(actual, install.archive_path(actual), position, True))
                seen.add(actual.lower())
            for name in sorted((n for n in on_disk if n.lower() not in seen), key=natural_key):
                warn(f"{name} is not in ArchiveFiles; extracting it last")
                refs.append(ArchiveRef(name, install.archive_path(name), None, False))
            return refs

    key = (lambda n: n.lower()) if order == "name" else natural_key
    return [ArchiveRef(n, install.archive_path(n), None, False)
            for n in sorted(on_disk, key=key)]


def merged_view(refs, load, on_step=None):
    """Replay the archives: winner path -> (archive name, entry), plus tombstones.

    `load(ref)` must return an Archive. Also returns the set of paths a patch
    deleted and the archive that first introduced each path.
    """
    first = {}
    winner = {}
    deleted = set()
    total = len(refs)
    for position, ref in enumerate(refs, 1):
        if on_step is not None:
            on_step(position, total, ref.name)
        arch = load(ref)
        for key, entry in arch.entries.items():
            if key not in first:
                first[key] = ref.name
            winner[key] = (ref.name, entry)
            deleted.discard(key)
        for path in arch.tombstones:
            key = path.lower()
            winner.pop(key, None)
            deleted.add(key)
        del arch
    return winner, deleted, first


# ---------------------------------------------------------------- selection

def parse_size(text: str) -> int:
    match = re.fullmatch(r"\s*(\d+(?:\.\d+)?)\s*([kmgt]?)i?b?\s*", text, re.I)
    if not match:
        raise argparse.ArgumentTypeError(f"not a size: {text!r} (try 10m, 2g, 512k)")
    unit = match.group(2).lower()
    factor = {"": 1, "k": 1 << 10, "m": 1 << 20, "g": 1 << 30, "t": 1 << 40}[unit]
    return int(float(match.group(1)) * factor)


def _pattern_matches(pattern: str, path: str) -> bool:
    pat = pattern.replace("\\", "/").strip("/").lower()
    if not pat:
        return False
    if any(ch in pat for ch in "*?["):
        return fnmatch.fnmatchcase(path, pat) or fnmatch.fnmatchcase(path, pat + "/*")
    return path == pat or path.startswith(pat + "/")


def _archive_matches(pattern: str, name: str) -> bool:
    """`ui`, `ui.rda` and `ui*` all match ui.rda; `zz_patchfiles_*` works too."""
    pat = pattern.strip().lower()
    low = name.lower()
    stem = low[:-4] if low.endswith(".rda") else low
    if fnmatch.fnmatchcase(low, pat) or fnmatch.fnmatchcase(stem, pat):
        return True
    if "." not in pat and not any(ch in pat for ch in "*?["):
        return low == pat + ".rda"
    return False


def parse_when(text: str) -> int:
    """A date or a relative age, as a Unix timestamp.

    Accepted: 2025-01-31, 2025-01-31T14:30, 2025-01, 2025, 30d, 12h, 2w, 6m, 1y,
    or a plain 10+ digit Unix timestamp. m/y are 30/365 days.
    """
    raw = text.strip()
    low = raw.lower()
    relative = re.fullmatch(r"(\d+)\s*([hdwmy])", low)
    if relative:
        seconds = {"h": 3600, "d": 86400, "w": 604800, "m": 2592000, "y": 31536000}
        return int(time.time()) - int(relative.group(1)) * seconds[relative.group(2)]
    if re.fullmatch(r"\d{10,}", low):
        return int(low)
    for fmt in ("%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M", "%Y-%m-%d", "%Y-%m", "%Y"):
        try:
            return int(time.mktime(time.strptime(raw, fmt)))
        except ValueError:
            continue
    raise argparse.ArgumentTypeError(
        f"not a date: {text!r} (try 2025-01-31, 2025-01, 2025, 30d, 12h, 2w)")


def strip_virtual(path: str, prefix: str) -> str:
    """Drop a leading folder from a virtual path (for --strip-prefix)."""
    if not prefix:
        return path
    pre = prefix.replace("\\", "/").strip("/").lower() + "/"
    return path[len(pre):] if path.lower().startswith(pre) else path


class Profile:
    """A named, curated selection preset: `--profile blender`, `--profile islands`, ..."""

    __slots__ = ("name", "description", "include", "exclude", "ext", "archives", "changed")

    def __init__(self, name, description, include=(), exclude=(), ext=None,
                 archives=(), changed=False):
        self.name = name
        self.description = description
        self.include = list(include)
        self.exclude = list(exclude)
        self.ext = {e.lower().lstrip(".") for e in ext} if ext else None
        self.archives = list(archives)
        self.changed = changed

    def wants(self, path: str, ignore_ext: bool = False) -> bool:
        low = path.lower()
        if self.include and not any(_pattern_matches(p, low) for p in self.include):
            return False
        if any(_pattern_matches(p, low) for p in self.exclude):
            return False
        if self.ext is not None and not ignore_ext:
            leaf = low.rsplit("/", 1)[-1]
            dot = leaf.rfind(".")
            if (leaf[dot + 1:] if dot > 0 else "") not in self.ext:
                return False
        return True

    def summary(self) -> str:
        bits = []
        if self.include:
            bits.append("include " + ", ".join(self.include))
        if self.exclude:
            bits.append("not " + ", ".join(self.exclude))
        if self.ext:
            bits.append("types " + ",".join(sorted(self.ext)))
        if self.archives:
            bits.append("archives " + ",".join(self.archives))
        if self.changed:
            bits.append("only files a patch added or changed")
        return "; ".join(bits) or "everything"


PROFILES = {p.name: p for p in (
    Profile("all", "the whole merged game view"),
    Profile("blender", "Blender object editing: .cfg buildings/props with .rdm models, "
                       ".ifo blockers, .fc feedback, .pfx particles and .dds textures",
            include=["data/graphics", "data/*/graphics", "data/*/props", "data/props",
                     "data/grand_gallery",
                     "shared", "data/base/config", "data/config"],
            ext=["cfg", "rdm", "bfg", "ifo", "cf7", "fc", "pfx", "prp", "dds", "png", "tga"]),
    Profile("blender-islands", "Blender island import: blender profile plus .a7m payloads, "
                               "map images, terrain meshes and the assets/templates XML",
            include=["data/graphics", "data/*/graphics", "data/*/props", "data/props",
                     "data/grand_gallery",
                     "shared", "data/base/config", "data/config",
                     "data/*/provinces", "data/sessions"],
            ext=["cfg", "rdm", "bfg", "ifo", "fc", "pfx", "prp", "dds", "png", "tga",
                 "a7m", "a7minfo", "a7t", "a7tinfo", "a7te", "tmc", "xml"]),
    Profile("models", "model geometry, materials and their config files",
            include=["data/graphics", "data/*/graphics", "data/*/props", "data/props",
                     "data/grand_gallery",
                     "shared"],
            ext=["rdm", "bfg", "cfg", "ifo", "cf7", "fc", "dds", "prp"]),
    Profile("textures", "all shipped image formats",
            include=["data/graphics", "data/ui", "shared"],
            ext=["dds", "png", "tga", "exr", "hdr"]),
    Profile("shaders", "shader sources and compiled variants", include=["data/shaders"]),
    Profile("ui", "UI screens, textures and the UI studio documents",
            include=["data/ui"], exclude=["filebrowsercache"]),
    Profile("islands", "island bundles, map images and terrain data",
            include=["data/*/provinces", "data/sessions"],
            ext=["a7m", "a7minfo", "a7t", "a7tinfo", "a7me", "a7te", "ctt", "tmc", "dds", "png"]),
    Profile("audio", "sound banks and audio metadata", include=["data/sound"],
            ext=["wem", "bnk", "json"]),
    Profile("config", "game configuration, assets, properties and templates",
            include=["data/base/config", "data/config", "shared/config", "shared/base/config"],
            ext=["xml", "csv", "json", "ini", "cfg", "txt", "yaml", "yml"]),
    Profile("scripts", "lua and python scripting layer", include=["data/script"],
            ext=["lua", "py", "a8s", "json", "txt", "bat"]),
    Profile("video", "intro and cutscene video", include=["data/ui/video", "data/video"],
            ext=["bk2", "bik", "srt", "mp4"]),
    Profile("patches", "only the zz_patchfiles archives (117)", archives=["zz_patchfiles*"]),
    Profile("new", "only files a patch archive added or replaced", changed=True),
)}
PROFILE_ORDER = ["all", "blender", "blender-islands", "models", "textures", "shaders", "ui", "islands",
                 "audio", "config", "scripts", "video", "patches", "new"]


def _extension_set(text):
    """'dds, .CFG;rdm  ifo' -> {'dds', 'cfg', 'rdm', 'ifo'} (same separators as --archives)."""
    return {part.lower().lstrip(".") for part in re.split(r"[,;\s]+", text)
            if part.strip(".")}


class Selection:
    """Which virtual paths this run touches. Every pattern is case-insensitive."""

    def __init__(self, include, exclude, ext, skip_ext, min_size, max_size,
                 archives, skip_archives, no_cache=False, profiles=(),
                 files_from=None, newer_than=None, older_than=None):
        self.include = list(include or ())
        self.exclude = list(exclude or ())
        if no_cache:
            self.exclude.append("filebrowsercache")
        self.ext = _extension_set(ext) if ext else None
        self.skip_ext = _extension_set(skip_ext) if skip_ext else set()
        self.min_size = min_size
        self.max_size = max_size
        self.archives = [part for entry in (archives or ())
                         for part in re.split(r"[,\s]+", entry) if part]
        self.skip_archives = [part for entry in (skip_archives or ())
                              for part in re.split(r"[,\s]+", entry) if part]
        self.profiles = [PROFILES[name] for name in (profiles or ())]
        self.files_from = files_from
        self.newer_than = newer_than
        self.older_than = older_than
        self.changed_only = any(p.changed for p in self.profiles)

    def wants_archive(self, name: str) -> bool:
        low = name.lower()
        if self.profiles:
            allowed = False
            for profile in self.profiles:
                if not profile.archives or any(_archive_matches(a, low)
                                               for a in profile.archives):
                    allowed = True
                    break
            if not allowed:
                return False
        if any(_archive_matches(p, low) for p in self.skip_archives):
            return False
        if self.archives:
            return any(_archive_matches(p, low) for p in self.archives)
        return True

    def wants(self, path: str, size=None, mtime=None, ignore_ext=False,
              member=False) -> bool:
        """`member=True`: a member of an already selected container (A7M), so the
        path-naming filters (--files-from, --include) do not apply to it."""
        low = path.lower()
        if self.profiles and not any(p.wants(low, ignore_ext=ignore_ext)
                                     for p in self.profiles):
            return False
        if not member and self.files_from is not None and low not in self.files_from:
            return False
        if not member and self.include and not any(_pattern_matches(p, low) for p in self.include):
            return False
        if any(_pattern_matches(p, low) for p in self.exclude):
            return False
        if not ignore_ext and (self.ext is not None or self.skip_ext):
            leaf = low.rsplit("/", 1)[-1]
            dot = leaf.rfind(".")
            extension = leaf[dot + 1:] if dot > 0 else ""
            if self.ext is not None and extension not in self.ext:
                return False
            if extension in self.skip_ext:
                return False
        if size is not None:
            if self.min_size is not None and size < self.min_size:
                return False
            if self.max_size is not None and size > self.max_size:
                return False
        if mtime:
            if self.newer_than is not None and mtime < self.newer_than:
                return False
            if self.older_than is not None and mtime > self.older_than:
                return False
        return True

    def describe(self) -> str:
        bits = []
        for profile in self.profiles:
            bits.append("profile " + profile.name)
        if self.include:
            bits.append("include " + ",".join(self.include))
        if self.exclude:
            bits.append("exclude " + ",".join(self.exclude))
        if self.ext is not None:
            bits.append("ext " + ",".join(sorted(self.ext)))
        if self.skip_ext:
            bits.append("skip-ext " + ",".join(sorted(self.skip_ext)))
        if self.archives:
            bits.append("archives " + ",".join(self.archives))
        if self.skip_archives:
            bits.append("skip-archives " + ",".join(self.skip_archives))
        if self.files_from is not None:
            bits.append(f"{len(self.files_from)} paths from a file")
        if self.newer_than is not None:
            bits.append("newer than " + time.strftime("%Y-%m-%d", time.localtime(self.newer_than)))
        if self.older_than is not None:
            bits.append("older than " + time.strftime("%Y-%m-%d", time.localtime(self.older_than)))
        if self.changed_only:
            bits.append("changed by patches only")
        return "; ".join(bits) if bits else "everything"


# ---------------------------------------------------------------- output

def human(n: float) -> str:
    for unit in ("B", "KiB", "MiB", "GiB", "TiB"):
        if abs(n) < 1024 or unit == "TiB":
            return f"{n:.0f} {unit}" if unit == "B" else f"{n:.1f} {unit}"
        n /= 1024
    return f"{n:.1f} TiB"


def human_count(n: int) -> str:
    return f"{n:,}"


class Palette:
    """ANSI colours, enabled on a terminal (or with --color always)."""

    def __init__(self, mode="auto"):
        self.on = mode == "always" or (mode == "auto" and sys.stdout.isatty())
        if self.on and os.name == "nt":
            try:
                import ctypes
                kernel32 = ctypes.windll.kernel32
                handle = kernel32.GetStdHandle(-11)
                mode_value = ctypes.c_uint32()
                if kernel32.GetConsoleMode(handle, ctypes.byref(mode_value)):
                    kernel32.SetConsoleMode(handle, mode_value.value | 0x0004)
                else:
                    self.on = mode == "always"
            except Exception:
                self.on = mode == "always"

    def _wrap(self, text, code):
        return f"\033[{code}m{text}\033[0m" if self.on else text

    def bold(self, text):
        return self._wrap(text, "1")

    def green(self, text):
        return self._wrap(text, "32")

    def yellow(self, text):
        return self._wrap(text, "33")

    def red(self, text):
        return self._wrap(text, "31")

    def cyan(self, text):
        return self._wrap(text, "36")


def _table(headers, rows, aligns=None, indent="  ", sep="  ", header_color=None):
    """Aligned text table. `aligns` holds '<' or '>' per column."""
    if not rows:
        return ""
    widths = [len(str(h)) for h in headers]
    for row in rows:
        for i, cell in enumerate(row):
            widths[i] = max(widths[i], len(str(cell)))
    aligns = aligns or ["<"] * len(headers)
    head = indent + sep.join(f"{str(h):{a}{w}}"
                             for h, a, w in zip(headers, aligns, widths))
    if header_color:
        head = header_color(head)
    lines = [head, indent + sep.join("-" * w for w in widths)]
    for row in rows:
        lines.append(indent + sep.join(f"{str(c):{a}{w}}"
                                       for c, a, w in zip(row, aligns, widths)))
    return "\n".join(lines)


def safe_join(root: str, virtual: str) -> str:
    relative = virtual.replace("\\", "/")
    if relative.startswith("/") or re.match(r"^[A-Za-z]:", relative):
        raise Corrupt(f"refusing to write absolute path {virtual!r}")
    parts = relative.split("/")
    if any(p == ".." for p in parts):
        raise Corrupt(f"refusing to write unsafe path {virtual!r}")
    parts = [p for p in parts if p not in ("", ".")]
    if not parts:
        raise Corrupt(f"refusing to write unsafe path {virtual!r}")
    root_abs = os.path.abspath(root)
    target = os.path.abspath(os.path.join(root_abs, *parts))
    try:
        common = os.path.commonpath((root_abs, target))
    except ValueError as exc:
        raise Corrupt(f"refusing to write unsafe path {virtual!r}") from exc
    if os.path.normcase(common) != os.path.normcase(root_abs):
        raise Corrupt(f"refusing to write unsafe path {virtual!r}")
    return target


def is_inside(path: str, folder: str) -> bool:
    """Whether *path* is *folder* or lies in it (both absolute)."""
    try:
        common = os.path.commonpath((path, folder))
    except ValueError:  # different drives
        return False
    return os.path.normcase(common) == os.path.normcase(folder)


def ensure_output_outside_install(path: str, install_root: str, description="output") -> str:
    """Prevent output from overlapping or modifying the installed game tree."""
    target = os.path.realpath(os.path.abspath(path))
    game_root = os.path.realpath(os.path.abspath(install_root))
    try:
        common = os.path.commonpath((target, game_root))
    except ValueError:
        return target
    common_key = os.path.normcase(common)
    if common_key in (os.path.normcase(game_root), os.path.normcase(target)):
        raise ExtractError(
            f"refusing to write {description} inside or overlapping the read-only game install:\n"
            f"  {target}\nChoose an output path outside:\n  {game_root}")
    return target


class Journal:
    """Append-only log plus a manifest of every action, for audits."""

    def __init__(self, log_path=None, manifest_path=None):
        self.log_path = log_path
        self.manifest_path = manifest_path
        self._log = open(log_path, "a", encoding="utf-8") if log_path else None
        self._manifest = (open(manifest_path, "w", encoding="utf-8", newline="")
                          if manifest_path else None)
        if self._manifest:
            self._manifest.write("action\tarchive\tpath\tsize\tmtime\n")
        self.rows = 0

    def event(self, text: str):
        if self._log:
            self._log.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')}  {text}\n")
            self._log.flush()

    def row(self, action, archive, path, size, mtime):
        if self._manifest:
            self._manifest.write(f"{action}\t{archive}\t{path}\t{size}\t{int(mtime or 0)}\n")
            self.rows += 1
            if self.rows % 4096 == 0:
                self._manifest.flush()

    def close(self):
        if self._log:
            self._log.close()
            self._log = None
        if self._manifest:
            self._manifest.flush()
            self._manifest.close()
            self._manifest = None


class Progress:
    """Single-line bar on a terminal, or a JSON stream for the GUI."""

    def __init__(self, mode="auto", quiet=False):
        if quiet:
            mode = "none"
        if mode == "auto":
            mode = "bar" if sys.stdout.isatty() else "plain"
        self.mode = mode
        self.label = ""
        self.start = time.time()
        self.last = 0.0
        self.active = False
        self.total = 0
        self._done = 0
        self.bytes_done = 0
        self.show_files = False
        self.seen = None        # a set: a file counts once, also when a patch replaces it

    def plan(self, total):
        self.total = max(0, int(total))
        self._emit(force=True)

    def tick(self, n=1, nbytes=0, label="", path=""):
        if self.seen is None:
            self._done += n
        else:
            self.seen.add(path.lower())
            self._done = len(self.seen)
        self.bytes_done += max(0, int(nbytes))
        if label:
            self.label = label
        self._emit()

    def file(self, archive, entry, kind):
        if self.mode != "json" or not self.show_files:
            return
        print(json.dumps({"event": "file", "archive": archive, "path": entry.path,
                          "action": kind, "size": entry.raw_size}), flush=True)

    def _emit(self, force=False):
        if self.mode != "json":
            return
        now = time.time()
        if not force and now - self.last < 0.25:
            return
        self.last = now
        elapsed = max(now - self.start, 1e-6)
        payload = {"event": "progress", "done": self._done, "total": self.total,
                   "bytes": self.bytes_done, "elapsed": round(elapsed, 2),
                   "rate": int(self.bytes_done / elapsed)}
        if self.total:
            payload["percent"] = round(100.0 * self._done / self.total, 2)
            payload["eta"] = int(max(0.0, elapsed * (self.total - self._done)
                                     / max(self._done, 1)))
        if self.label:
            payload["label"] = self.label
        print(json.dumps(payload), flush=True)

    def update(self, done, total, nbytes, label=""):
        if self.mode != "bar" or total == 0:
            return
        now = time.time()
        if now - self.last < 0.2 and done != total:
            return
        self.last = now
        elapsed = max(now - self.start, 1e-6)
        sys.stdout.write(
            f"\r  {(label or self.label):<24} {done:>7}/{total} {100.0 * done / total:5.1f}%  "
            f"{human(nbytes):>10}  {human(nbytes / elapsed):>9}/s   "
        )
        sys.stdout.flush()
        self.active = True

    def _clear(self):
        if self.active:
            sys.stdout.write("\r" + " " * 96 + "\r")
            self.active = False

    def done(self):
        self._clear()

    def final(self):
        """Emit the last counters even when the run was very short."""
        self._emit(force=True)



# ---------------------------------------------------------------- write logic

class ReaderPool:
    """One archive handle per worker thread."""

    def __init__(self, factory):
        self.factory = factory
        self.local = threading.local()
        self.lock = threading.Lock()
        self.all = []

    def get(self) -> Reader:
        reader = getattr(self.local, "reader", None)
        if reader is None:
            reader = self.factory()
            self.local.reader = reader
            with self.lock:
                self.all.append(reader)
        return reader

    def close(self):
        for reader in self.all:
            reader.close()
        self.all.clear()


class Extractor:
    def __init__(self, out, selection, journal, progress, *,
                 overwrite="always", preserve_mtime=False, jobs=8,
                 tombstones="delete", prune_empty=True, dry_run=False,
                 check_space=True, force=False, stats=True,
                 a7m_dir=None, progress_mode="bar", strip_prefix=None,
                 per_archive=None, chunk=CHUNK, max_errors=0, fail_fast=False,
                 sample=100, limit=0, verbose=False, changed_by=None,
                 read_only_root=None,
                 filedb_reader=None, file_owners=None):
        self.out = out
        self.sel = selection
        self.file_owners = file_owners
        if file_owners is not None and selection.files_from is not None:
            self.owner_archives = {
                file_owners[path] for path in selection.files_from
                if path in file_owners}
        else:
            self.owner_archives = None
        self.journal = journal
        self.progress = progress
        self.overwrite = overwrite
        self.preserve_mtime = preserve_mtime
        self.jobs = jobs
        self.tombstones = tombstones
        self.prune_empty = prune_empty
        self.dry_run = dry_run
        self.check_space = check_space
        self.force = force
        self.stats = stats
        self.a7m_dir = a7m_dir
        self.progress_mode = progress_mode
        self.strip_prefix = strip_prefix
        self.per_archive = per_archive
        self.chunk = max(4096, chunk)
        self.max_errors = max_errors
        self.fail_fast = fail_fast
        self.sample = max(1, min(100, sample))
        self.limit = max(0, limit)
        self.verbose = verbose
        self.changed_by = list(changed_by or ())
        self.read_only_root = (os.path.abspath(read_only_root)
                               if read_only_root else None)
        self.filedb_reader = filedb_reader
        self.out_override = None
        self.written = 0
        self.skipped = 0
        self.deleted = 0
        self.failed = 0
        self.bytes_written = 0
        self.index_only = 0
        self.a7m_members = 0
        self.island_xml = 0
        self.ext_hist = {}
        self.dds_targets = []  # .dds this run wrote or kept: what --convert-to converts
        self.errors = []
        self._dir_cache = threading.local()
        self._real_folders = {}      # output folder -> (links followed, not on disk)

    # -- helpers -----------------------------------------------------------

    def _root(self):
        return self.out_override or self.out

    def _relative(self, path: str) -> str:
        return strip_virtual(path, self.strip_prefix) if self.strip_prefix else path

    def _sampled(self, path: str) -> bool:
        if self.sample >= 100:
            return True
        return zlib.crc32(path.encode("utf-8", "replace")) % 100 < self.sample

    def _free_space(self):
        try:
            return shutil.disk_usage(self._root()).free
        except OSError:
            return None

    def _ensure_space(self, need):
        if not self.check_space or self.force or self.dry_run or need <= 0:
            return
        free = self._free_space()
        if free is not None and need > free:
            raise ExtractError(
                f"not enough free space on {self._root()}: {human(need)} still to write, "
                f"{human(free)} free (pass --force to try anyway)"
            )

    def _makedirs(self, path):
        seen = getattr(self._dir_cache, "seen", None)
        if seen is None:
            seen = self._dir_cache.seen = set()
        if path in seen:
            return
        os.makedirs(path, exist_ok=True)
        seen.add(path)

    def _outside_install(self, target, description="extracted file"):
        """``ensure_output_outside_install`` for one of very many files.

        Following the links of a path costs disk access, so each folder is
        followed once. A link in the file's own place is still followed, and a
        folder that holds the game install is checked again for every file.
        """
        folder, name = os.path.split(target)
        known = self._real_folders.get(folder)
        if known is not None:
            real, missing = known
            if missing or not os.path.islink(target):
                return os.path.join(real, name)
        checked = ensure_output_outside_install(target, self.read_only_root, description)
        if known is None and not os.path.islink(target):
            real = os.path.dirname(checked)
            game = os.path.realpath(os.path.abspath(self.read_only_root))
            if not is_inside(game, real):
                # Only a dry run leaves a missing folder missing.
                self._real_folders[folder] = (real, self.dry_run and not os.path.isdir(real))
        return checked

    def _write_one(self, pool: ReaderPool, entry: Entry) -> tuple:
        """Returns (kind, entry, extra): kind is write / plan / skip / fail."""
        try:
            target = safe_join(self._root(), self._relative(entry.path))
            if self.read_only_root:
                target = self._outside_install(target)
        except ExtractError as exc:
            return ("fail", entry, str(exc))
        if os.path.exists(target):
            if self.overwrite == "never":
                try:
                    if os.path.getsize(target) == entry.raw_size:
                        return ("skip", entry, 0)
                    # A partial file from an interrupted run: rewrite it.
                except OSError:
                    pass
            if self.overwrite == "newer":
                try:
                    st = os.stat(target)
                    fresh = st.st_size == entry.raw_size
                    if fresh and self.preserve_mtime and entry.mtime:
                        fresh = st.st_mtime >= entry.mtime - 1
                    if fresh:
                        return ("skip", entry, 0)
                except OSError:
                    pass
        if self.dry_run:
            return ("plan", entry, entry.raw_size)
        existed = os.path.exists(target)
        try:
            parent = os.path.dirname(target)
            if parent:
                self._makedirs(parent)
            self._copy_to(pool.get(), entry, target)
        except PermissionError:
            # A read-only leftover from an earlier run or a copied folder.
            try:
                os.chmod(target, os.stat(target).st_mode | 0o200)
                self._copy_to(pool.get(), entry, target)
            except (OSError, Corrupt) as exc:
                cleanup_error = self._drop_partial(target, existed)
                return ("fail", entry, f"{exc}{cleanup_error}")
        except (OSError, Corrupt) as exc:
            cleanup_error = self._drop_partial(target, existed)
            return ("fail", entry, f"{exc}{cleanup_error}")
        if self.preserve_mtime and entry.mtime:
            try:
                os.utime(target, (entry.mtime, entry.mtime))
            except OSError as exc:
                self.journal.event(
                    f"could not preserve modification time for {entry.path}: {exc}")
        return ("write", entry, entry.raw_size)

    def _copy_to(self, reader, entry, target):
        """Write through a sibling temp file so a failed read cannot truncate a good file."""
        temp = f"{target}.{os.getpid()}.{threading.get_ident()}.tmp"
        try:
            if entry.zlib or entry.crypt or entry.section is not None:
                data = entry_bytes(reader, entry)
                with open(temp, "wb") as fh:
                    fh.write(data)
            else:
                if entry.stored != entry.raw_size:
                    raise Corrupt(f"{entry.path}: stored {entry.stored} B but {entry.raw_size} B "
                                  f"expected, and the block is not marked zlib")
                remaining = entry.stored
                off = entry.off
                with open(temp, "wb") as fh:
                    while remaining > 0:
                        chunk = reader.read_at(off, min(remaining, self.chunk))
                        if not chunk:
                            raise Corrupt(f"{entry.path}: archive ends {remaining} B early")
                        fh.write(chunk)
                        off += len(chunk)
                        remaining -= len(chunk)
            os.replace(temp, target)
        except BaseException:
            try:
                os.remove(temp)
            except FileNotFoundError:
                pass
            except OSError:
                pass
            raise

    def _drop_partial(self, target, existed):
        """A failed write must not leave a half file behind."""
        if existed:
            return ""
        try:
            if os.path.exists(target):
                os.remove(target)
        except FileNotFoundError:
            return ""
        except OSError as exc:
            return f"; could not remove partial output {target}: {exc}"
        return ""

    def _note_dds(self, entry):
        if entry.path.lower().endswith(".dds"):
            try:
                self.dds_targets.append(safe_join(self._root(), self._relative(entry.path)))
            except ExtractError:
                pass

    def _harvest(self, results, archive_name):
        for kind, entry, extra in results:
            self.progress.tick(1, extra if kind in ("write", "plan") else 0,
                               label=archive_name, path=entry.path)
            self.progress.file(archive_name, entry, kind)
            if kind in ("write", "plan"):
                self.written += 1
                self.bytes_written += extra
                leaf = entry.path.rsplit("/", 1)[-1]
                dot = leaf.rfind(".")
                extension = leaf[dot + 1:].lower() if dot > 0 else ""
                self.ext_hist[extension] = self.ext_hist.get(extension, 0) + 1
                if kind == "write":
                    self.journal.row("write", archive_name, entry.path, extra, entry.mtime)
                    self._note_dds(entry)
            elif kind == "skip":
                self.skipped += 1
                self._note_dds(entry)
                self.journal.row("skip", archive_name, entry.path, entry.raw_size, entry.mtime)
            elif kind == "fail":
                self.failed += 1
                self.errors.append((archive_name, entry.path, extra))
                self.journal.row("fail", archive_name, entry.path, entry.stored, entry.mtime)
        if self.failed and (self.fail_fast or (self.max_errors and self.failed >= self.max_errors)):
            raise ExtractError(
                f"stopping after {self.failed} failed writes; the log lists them all")

    def _apply_tombstones(self, arch: Archive):
        if self.tombstones == "ignore" or not arch.tombstones:
            return
        if self.per_archive:
            return
        for path in arch.tombstones:
            if not self.sel.wants(path):
                continue
            try:
                target = safe_join(self.out, self._relative(path))
                if self.read_only_root:
                    target = self._outside_install(target, "tombstone target")
            except ExtractError as exc:
                self.errors.append((arch.name, path, str(exc)))
                continue
            if not os.path.exists(target):
                continue
            if self.dry_run or self.tombstones == "report":
                self.deleted += 1
                self.journal.row("would-delete", arch.name, path, 0, 0)
                continue
            try:
                os.remove(target)
                self.deleted += 1
                self.journal.row("delete", arch.name, path, 0, 0)
                if self.prune_empty:
                    self._prune(os.path.dirname(target))
            except OSError as exc:
                self.errors.append((arch.name, path, f"delete failed: {exc}"))

    def _prune(self, directory):
        root = os.path.normcase(os.path.abspath(self.out))
        current = os.path.normcase(os.path.abspath(directory))
        while len(current) > len(root) and current.startswith(root):
            try:
                os.rmdir(current)
            except OSError:
                return
            current = os.path.dirname(current)

    # -- per-archive work --------------------------------------------------

    def _load(self, ref: ArchiveRef) -> Archive:
        with Reader(path=ref.path, name=ref.name) as reader:
            return parse_rda(reader, ref.name)

    def _load_or_record(self, ref: ArchiveRef):
        """Load an archive; on a corrupt/unreadable file record the error and
        return None so the run continues (honouring fail_fast / max_errors)."""
        try:
            return self._load(ref)
        except (Corrupt, OSError) as exc:
            self.failed += 1
            self.errors.append((ref.name, "", f"archive unreadable: {exc}"))
            self.journal.event(f"{ref.name}: archive unreadable: {exc}")
            if self.fail_fast or (self.max_errors and self.failed >= self.max_errors):
                raise ExtractError(
                    f"stopping after {self.failed} failures; the log lists them all") from exc
            return None

    def _factory(self, ref: ArchiveRef):
        return (lambda p=ref.path, n=ref.name: Reader(path=p, name=n))

    def _write_entries(self, arch: Archive, factory):
        entries = [e for e in arch.entries.values()
                   if self.sel.wants(e.path, e.raw_size, e.mtime) and self._sampled(e.path)]
        if self.limit:
            remaining = self.limit - self.written
            if remaining <= 0:
                return
            entries = entries[:remaining]
        if not entries:
            return
        self._ensure_space(sum(e.raw_size for e in entries))
        total = len(entries)
        pool = ReaderPool(factory)
        try:
            if self.jobs <= 1 or self.dry_run:
                batch = []
                for done, entry in enumerate(entries, 1):
                    batch.append(self._write_one(pool, entry))
                    if len(batch) >= 64 or done == total:
                        self._harvest(batch, arch.name)
                        batch.clear()
                        self.progress.update(done, total, self.bytes_written)
            else:
                self._write_threaded(pool, entries, arch.name)
        finally:
            pool.close()

    def _write_threaded(self, pool, entries, archive_name):
        """Write in worker threads; a fail-fast stop cancels the work not yet started."""
        total = len(entries)
        executor = ThreadPoolExecutor(max_workers=self.jobs)
        try:
            results = executor.map(lambda e: self._write_one(pool, e), entries, chunksize=16)
            for done, result in enumerate(results, 1):
                self._harvest((result,), archive_name)
                if done % 64 == 0 or done == total:
                    self.progress.update(done, total, self.bytes_written)
        except BaseException:
            executor.shutdown(wait=True, cancel_futures=True)
            raise
        executor.shutdown(wait=True)

    def _unpack_a7m(self, arch: Archive, factory):
        """Write the members of every .a7m in this archive to the sidecar tree."""
        if not self.a7m_dir:
            return
        pool = ReaderPool(factory)
        try:
            for entry in arch.entries.values():
                if not entry.path.lower().endswith(".a7m"):
                    continue
                # --unpack-a7m is an explicit request for island payloads, so the
                # container is unpacked even when --ext would exclude the .a7m.
                if not self.sel.wants(entry.path, entry.raw_size, entry.mtime, ignore_ext=True):
                    continue
                try:
                    reader = pool.get()
                    blob = entry_bytes(reader, entry)
                    nested = parse_rda(Reader(data=blob, name=entry.path), entry.path)
                except ExtractError as exc:
                    self.errors.append((arch.name, entry.path, f"nested archive: {exc}"))
                    continue
                inner = Reader(data=blob, name=entry.path)
                for member in nested.entries.values():
                    rel = f"{entry.path}/{member.path}"
                    # The container was selected; --files-from/--include name the
                    # container path, so they must not reject its members.
                    if not self.sel.wants(rel, member.raw_size, member.mtime, ignore_ext=True,
                                          member=True):
                        continue
                    try:
                        target = safe_join(self.a7m_dir, rel)
                        if self.read_only_root:
                            target = ensure_output_outside_install(
                                target, self.read_only_root, "A7M member")
                        data = entry_bytes(inner, member)
                        if not self.dry_run:
                            self._makedirs(os.path.dirname(target))
                            temp = f"{target}.{os.getpid()}.{threading.get_ident()}.tmp"
                            try:
                                with open(temp, "wb") as fh:
                                    fh.write(data)
                                os.replace(temp, target)
                            except BaseException:
                                try:
                                    os.remove(temp)
                                except OSError:
                                    pass
                                raise
                        self.a7m_members += 1
                    except (OSError, ExtractError) as exc:
                        self.errors.append((entry.path, member.path, str(exc)))
        finally:
            pool.close()

    def convert_island_xml(self):
        """Convert final sidecar gamedata.data/rd3d.data to XML once, after extraction."""
        if self.dry_run or not self.a7m_dir or not self.filedb_reader:
            return
        for base, _dirs, files in os.walk(self.a7m_dir):
            for name in files:
                if name.lower() in ("gamedata.data", "rd3d.data"):
                    self._convert_island_xml(os.path.join(base, name), name)

    def _convert_island_xml(self, target, member_name):
        """Use FileDBReader to turn gamedata.data/rd3d.data into the XML Blender wants."""
        import subprocess
        if self.read_only_root:
            try:
                target = ensure_output_outside_install(
                    target, self.read_only_root, "FileDBReader input/output")
            except ExtractError as exc:
                self.errors.append((target, member_name, str(exc)))
                return
        schema = ("Island_RD3D.xml" if member_name.lower() == "rd3d.data"
                  else "Island_Gamedata.xml")
        schema_path = os.path.join(os.path.dirname(self.filedb_reader), "FileFormats", schema)
        if not os.path.isfile(schema_path):
            self.errors.append((target, schema, "FileDBReader schema missing"))
            return
        produced = os.path.splitext(target)[0] + ".xml"
        try:
            os.remove(produced)  # a stale XML must not mask a failed run
        except FileNotFoundError:
            pass
        except OSError as exc:
            # Left in place, the stale XML would count a failed run as converted.
            self.errors.append((target, schema, f"could not remove stale {produced}: {exc}"))
            return
        try:
            creation = no_window_flags()
            result = subprocess.run(
                [self.filedb_reader, "decompress", "-f", target, "-c", "2",
                 "-i", schema_path],
                capture_output=True, text=True, errors="replace", timeout=120, creationflags=creation)
        except (OSError, subprocess.SubprocessError) as exc:
            self.errors.append((target, schema, str(exc)))
            return
        if os.path.isfile(produced):
            self.island_xml += 1
        else:
            self.errors.append((target, schema,
                                (result.stderr or result.stdout or "no XML produced").strip()[:200]))

    # -- strategies --------------------------------------------------------

    def run_layered(self, install: Install, refs: list):
        selected = [r for r in refs if self.sel.wants_archive(r.name)]
        total = len(selected)
        for i, ref in enumerate(selected, 1):
            start = time.time()
            if (self.owner_archives is not None
                    and ref.name not in self.owner_archives):
                continue
            if self.per_archive:
                stem = ref.name[:-4] if ref.name.lower().endswith(".rda") else ref.name
                self.out_override = os.path.join(self.per_archive, stem)
                if not self.dry_run:
                    os.makedirs(self.out_override, exist_ok=True)
            arch = self._load_or_record(ref)
            if arch is None:
                continue
            useful = any(self.sel.wants(e.path, e.raw_size, e.mtime) for e in arch.entries.values())
            useful = useful or any(self.sel.wants(p) for p in arch.tombstones)
            self.progress.label = ref.name
            for anomaly in arch.anomalies:
                self.journal.event(f"{ref.name}: {anomaly}")
            if self.verbose and arch.anomalies:
                print(f"  {ref.name}: {len(arch.anomalies)} anomalies, first: {arch.anomalies[0]}")
            self.journal.event(
                f"{ref.name}: {arch.blocks} blocks, {len(arch.entries)} live, "
                f"{len(arch.tombstones)} tombstones, {human(arch.raw_bytes)}"
            )
            written_before = self.written
            bytes_before = self.bytes_written
            deleted_before = self.deleted
            self._write_entries(arch, self._factory(ref))
            if self.a7m_dir:
                self._unpack_a7m(arch, self._factory(ref))
            self.progress.done()
            self._apply_tombstones(arch)
            if self.per_archive and arch.tombstones and not self.dry_run:
                note = os.path.join(self.out_override, "_tombstones.txt")
                if self.read_only_root:
                    note = ensure_output_outside_install(
                        note, self.read_only_root, "tombstone report")
                with open(note, "w", encoding="utf-8") as fh:
                    fh.write("\n".join(arch.tombstones) + "\n")
            if self.stats and useful:
                print(f"  [{i:>2}/{total}] {ref.name:<27} "
                      f"{human_count(self.written - written_before):>7} written  "
                      f"{human(self.bytes_written - bytes_before):>10}  "
                      f"{self.deleted - deleted_before:>5} deleted  {time.time() - start:4.1f}s")
            self.journal.event(f"{ref.name}: done in {time.time() - start:.1f}s")
            del arch
            if self.limit and self.written >= self.limit:
                if self.stats:
                    print(f"  limit of {human_count(self.limit)} files reached")
                break
        self._finish()

    def run_changed(self, install: Install, refs: list):
        """Only the files a patch archive added or replaced, at their final content."""
        if self.stats:
            print("  scanning every archive to find what the patches changed ...")
        winner, deleted, first = merged_view(refs, self._load)
        changed = changed_paths(winner, first, self.changed_by)
        deleted_final = sorted(deleted - set(winner))
        if self.stats:
            print(f"  {human_count(len(first))} paths in the archives, "
                  f"{human_count(len(changed))} changed by patches, "
                  f"{human_count(len(deleted_final))} deleted by patches")
        refs_by_name = {ref.name: ref for ref in refs}
        grouped = {}
        for key in changed:
            name, entry = winner[key]
            grouped.setdefault(name, []).append(entry)
        order = {name: (refs_by_name[name].index if refs_by_name[name].index is not None
                        else 10 ** 6) for name in grouped}
        plan_batches = []
        planned_total = 0
        for name in sorted(grouped, key=lambda n: order[n]):
            if not self.sel.wants_archive(name):
                continue
            entries = [e for e in grouped[name]
                       if self.sel.wants(e.path, e.raw_size, e.mtime) and self._sampled(e.path)]
            if self.limit:
                remaining = self.limit - planned_total
                if remaining <= 0:
                    break
                entries = entries[:remaining]
            if entries:
                plan_batches.append((name, entries))
                planned_total += len(entries)
        if self.progress.mode == "json" and not self.dry_run:
            self.progress.plan(planned_total)
        total = len(plan_batches)
        for i, (name, entries) in enumerate(plan_batches, 1):
            ref = refs_by_name[name]
            self.progress.label = name
            self._ensure_space(sum(e.raw_size for e in entries))
            written_before = self.written
            bytes_before = self.bytes_written
            pool = ReaderPool(self._factory(ref))
            try:
                for done, entry in enumerate(entries, 1):
                    self._harvest((self._write_one(pool, entry),), name)
                    if done % 64 == 0 or done == len(entries):
                        self.progress.update(done, len(entries), self.bytes_written)
            finally:
                pool.close()
            self.progress.done()
            if self.stats:
                print(f"  [{i:>2}/{total}] {name:<27} "
                      f"{human_count(self.written - written_before):>7} written  "
                      f"{human(self.bytes_written - bytes_before):>10}")
        if self.tombstones != "ignore":
            for key in deleted_final:
                if not self.sel.wants(key):
                    continue
                try:
                    target = safe_join(self.out, self._relative(key))
                    if self.read_only_root:
                        target = self._outside_install(target, "tombstone target")
                except ExtractError as exc:
                    self.errors.append(("patches", key, str(exc)))
                    continue
                if not os.path.exists(target):
                    continue
                if self.dry_run or self.tombstones == "report":
                    self.deleted += 1
                    self.journal.row("would-delete", "patches", key, 0, 0)
                else:
                    try:
                        os.remove(target)
                        self.deleted += 1
                        self.journal.row("delete", "patches", key, 0, 0)
                        if self.prune_empty:
                            self._prune(os.path.dirname(target))
                    except OSError as exc:
                        self.errors.append(("patches", key, f"delete failed: {exc}"))
        self._finish()

    def run_index(self, install: Install, refs: list):
        index = install.index
        names = [os.path.basename(n.replace("\\", "/")) for n in index.archive_files()]
        records = index.records(skip_deleted=True)
        live = len(records)
        compound = []
        wanted = {}
        for path, archive_index, flags, position, comp, uncomp, mtime, resident in records:
            base, sep, member = path.partition("|")
            if sep:
                if self.a7m_dir:
                    compound.append((base, member, archive_index, flags, comp, uncomp, mtime))
                continue
            if not self.sel.wants(path, uncomp or comp, mtime) or not self._sampled(path):
                continue
            wanted.setdefault(archive_index, []).append(path)
        if self.stats:
            print(f"  index: {human_count(live)} live records, "
                  f"{human_count(len(compound))} nested members, "
                  f"{human_count(sum(len(v) for v in wanted.values()))} selected")
        refs_by_index = {r.index: r for r in refs if r.index is not None}
        for archive_index in sorted(wanted):
            ref = refs_by_index.get(archive_index)
            if ref is None or not self.sel.wants_archive(ref.name):
                continue
            if self.per_archive:
                stem = ref.name[:-4] if ref.name.lower().endswith(".rda") else ref.name
                self.out_override = os.path.join(self.per_archive, stem)
                if not self.dry_run:
                    os.makedirs(self.out_override, exist_ok=True)
            arch = self._load_or_record(ref)
            if arch is None:
                continue
            entries = []
            missing = 0
            for path in wanted[archive_index]:
                entry = arch.entries.get(path.lower())
                if entry is None:
                    missing += 1
                else:
                    entries.append(entry)
            self.index_only += missing
            if self.limit:
                remaining = self.limit - self.written
                if remaining <= 0:
                    break
                entries = entries[:remaining]
            self.progress.label = ref.name
            written_before = self.written
            bytes_before = self.bytes_written
            factory = self._factory(ref)
            if entries:
                self._ensure_space(sum(e.raw_size for e in entries))
                pool = ReaderPool(factory)
                try:
                    if self.jobs <= 1 or self.dry_run:
                        for done, entry in enumerate(entries, 1):
                            self._harvest((self._write_one(pool, entry),), ref.name)
                            if done % 64 == 0 or done == len(entries):
                                self.progress.update(done, len(entries), self.bytes_written)
                    else:
                        self._write_threaded(pool, entries, ref.name)
                finally:
                    pool.close()
            if self.a7m_dir:
                self._unpack_a7m(arch, factory)
            self.progress.done()
            if self.stats and self.written > written_before:
                print(f"  [{archive_index + 1:>2}/{len(names)}] {ref.name:<27} "
                      f"{human_count(self.written - written_before):>7} written  "
                      f"{human(self.bytes_written - bytes_before):>10}  "
                      f"{missing:>5} index-only")
            del arch
        # Compound "<container>|<member>" records live inside .a7m files. If the
        # only thing selected from an archive is such a member, unpack its container.
        if self.a7m_dir and compound:
            seen = set()
            for _, _, archive_index, *_ in compound:
                if archive_index in seen:
                    continue
                seen.add(archive_index)
                ref = refs_by_index.get(archive_index)
                if ref is None or not self.sel.wants_archive(ref.name):
                    continue
                arch = self._load_or_record(ref)
                if arch is None:
                    continue
                self._unpack_a7m(arch, self._factory(ref))
                del arch
        self._finish()

    def _finish(self):
        self.progress.done()
        if self.stats:
            label = "would write" if self.dry_run else "written  "
            print()
            print(f"  {label} {human_count(self.written):>9} files  {human(self.bytes_written)}")
            if self.skipped:
                print(f"  skipped   {human_count(self.skipped):>9} files")
            if self.deleted:
                label = "would delete" if self.tombstones == "report" else "deleted  "
                print(f"  {label} {human_count(self.deleted):>9} tombstones")
            if self.index_only:
                print(f"  index-only{human_count(self.index_only):>9} paths had no container entry")
            if self.a7m_dir:
                print(f"  a7m members {human_count(self.a7m_members):>7} in {self.a7m_dir}")
            if self.failed:
                print(f"  FAILED    {human_count(self.failed):>9} files (see the log)")
            if self.ext_hist:
                top = sorted(self.ext_hist.items(), key=lambda kv: -kv[1])[:8]
                print("  top types " + ", ".join(f".{e or 'none'} {human_count(n)}" for e, n in top))


# ---------------------------------------------------------------- commands

def _read_lines(path, what):
    try:
        with open(path, encoding="utf-8-sig") as fh:
            lines = [line.strip() for line in fh]
    except OSError as exc:
        raise ExtractError(f"cannot read the {what} file {path}: {exc}")
    return [line for line in lines if line and not line.startswith("#")]


def _selection(args):
    include = list(args.include or ())
    if getattr(args, "pattern_file", None):
        include.extend(_read_lines(args.pattern_file, "pattern"))
    files_from = None
    if getattr(args, "files_from", None):
        files_from = {line.replace("\\", "/").strip("/").lower()
                      for line in _read_lines(args.files_from, "path list")}
    profiles = []
    for name in (getattr(args, "profile", None) or ()):
        for part in name.replace(",", " ").split():
            if part not in PROFILES:
                raise ExtractError(
                    f"unknown profile {part!r}; try one of: {', '.join(PROFILE_ORDER)}")
            profiles.append(part)
    return Selection(include, args.exclude, args.ext,
                     args.skip_ext, args.min_size, args.max_size, args.archives,
                     args.skip_archives, args.no_cache, profiles=profiles,
                     files_from=files_from,
                     newer_than=getattr(args, "newer_than", None),
                     older_than=getattr(args, "older_than", None))


def cmd_order(args, install, warn):
    refs = load_order(install, args.order, warn)
    rows = []
    for i, ref in enumerate(refs):
        row = {"position": i, "name": ref.name, "listed": ref.listed,
               "bytes": os.path.getsize(ref.path)}
        if args.counts:
            try:
                with Reader(path=ref.path, name=ref.name) as reader:
                    arch = parse_rda(reader, ref.name, want_entries=False)
            except ExtractError as exc:
                warn(f"{ref.name}: {exc}")
                row.update(blocks=0, live=0, tombstones=0, version="?", error=str(exc))
            else:
                row.update(blocks=arch.blocks, live=arch.live_count,
                           tombstones=arch.tomb_count, version=arch.version)
        rows.append(row)
    if args.json:
        print(json.dumps(rows, indent=2))
        return 0
    colors = Palette(args.color)
    from_index = any(row["listed"] for row in rows)
    if from_index:
        source = install.index_path
    elif args.order == "name":
        source = "file names, alphabetical (fallback)"
    else:
        source = "file names, numeric with zz_patchfiles last (fallback)"
    print(colors.bold(f"{GAME_LABELS[install.game]}  ({install.game})"))
    print(f"  install  {install.root}")
    print(f"  order    {source}")
    print()
    headers = ["#", "archive", "listed", "size"]
    aligns = [">", "<", "<", ">"]
    if args.counts:
        headers += ["ver", "blocks", "entries", "deleted"]
        aligns += ["<", ">", ">", ">"]
    body = []
    for row in rows:
        cells = [row["position"], row["name"],
                 "yes" if row["listed"] else ("no" if from_index else "-"),
                 human(row["bytes"])]
        if args.counts:
            cells += [row.get("version", "?"), row["blocks"],
                      human_count(row["live"]), human_count(row["tombstones"])]
        body.append(cells)
    print(_table(headers, body, aligns, header_color=colors.bold))
    print()
    tail = f"  {len(rows)} archives, {human(sum(row['bytes'] for row in rows))}"
    if args.counts:
        tail += (f"; {human_count(sum(r['live'] for r in rows))} entries, "
                 f"{human_count(sum(r['tombstones'] for r in rows))} tombstones")
    print(tail)
    return 0


def _install_candidates():
    yield from _candidate_game_dirs()


def _list_installs(args, warn):
    rows = []
    for path in _install_candidates():
        maindata = os.path.join(path, "maindata")
        try:
            game = Install._guess_game(maindata)
        except ExtractError as exc:
            warn(f"skipping unidentified install {path}: {exc}")
            continue
        archives = 0
        total = 0
        try:
            for item in os.scandir(maindata):
                if item.is_file() and item.name.lower().endswith(".rda"):
                    try:
                        size = item.stat().st_size
                    except OSError as exc:
                        warn(f"could not stat archive {item.path}: {exc}")
                        continue
                    archives += 1
                    total += size
        except OSError as exc:
            warn(f"could not scan {maindata}: {exc}")
        rows.append({"game": game, "label": GAME_LABELS.get(game, game), "path": path,
                     "archives": archives, "bytes": total,
                     "index": os.path.isfile(os.path.join(maindata,
                                                          "file_h.db" if game == "117" else "file.db"))})
    if args.json:
        print(json.dumps(rows, indent=2))
        return 0
    if not rows:
        print("no Anno install found; pass --game-dir \"<install folder>\"")
        return 2
    colors = Palette(getattr(args, "color", "auto"))
    print(colors.bold(f"{len(rows)} install(s) found"))
    print()
    body = [[row["label"], human_count(row["archives"]), human(row["bytes"]),
             "yes" if row["index"] else "NO", row["path"]] for row in rows]
    print(_table(["game", "archives", "size", "index", "path"], body,
                 ["<", ">", ">", "<", "<"], header_color=colors.bold))
    return 0


def cmd_info(args, install, warn):
    sel = _selection(args)
    if getattr(args, "list_installs", False):
        return _list_installs(args, warn)
    if getattr(args, "list_profiles", False):
        return cmd_profiles(args, install, warn)
    refs = load_order(install, args.order, warn)
    info = {
        "game": install.game, "label": GAME_LABELS[install.game], "root": install.root,
        "maindata": install.maindata,
        "index": install.index_path if install.has_index() else None,
        "archives": len(refs),
        "archive_bytes": sum(os.path.getsize(r.path) for r in refs),
        "unlisted_archives": [r.name for r in refs if not r.listed],
        "filters": sel.describe(),
    }
    if install.has_index():
        try:
            index = install.index
            info["archive_files"] = len(index.archive_files())
            records = index.records(skip_deleted=True)
            info["index_live"] = len(records)
            info["index_deleted"] = index.deleted_records
            info["index_resident"] = sum(1 for r in records if r[2] & 4)
            info["index_compressed"] = sum(1 for r in records if r[2] & 1)
            info["index_bytes"] = sum((r[5] or r[4] or 0) for r in records)
        except ExtractError as exc:
            info["index_error"] = str(exc)
    if args.estimate:
        def load(ref):
            with Reader(path=ref.path, name=ref.name) as reader:
                return parse_rda(reader, ref.name)

        winner, deleted, first = merged_view(refs, load)
        files = total = 0
        for key, (archive, entry) in winner.items():
            if not sel.wants_archive(archive):
                continue
            if (sel.changed_only and first.get(key) == archive
                    and not is_patch_archive(archive)):
                continue
            if sel.wants(entry.path, entry.raw_size, entry.mtime):
                files += 1
                total += entry.raw_size
        info["selected_files"] = files
        info["selected_bytes"] = total
    try:
        info["free_bytes"] = shutil.disk_usage(os.path.abspath(args.out or ".")).free
    except OSError:
        pass
    if args.json:
        print(json.dumps(info, indent=2))
        return 0
    print(Palette(args.color).bold(f"{info['label']}  (game {info['game']})"))
    print(f"  install      {info['root']}")
    print(f"  maindata     {info['maindata']}")
    if info["index"]:
        index_line = info["index"]
    elif info["game"] == "2070":
        index_line = "none (2070 ships no FileDB index; name order is used)"
    else:
        index_line = "MISSING (falling back to file names)"
    print(f"  index        {index_line}")
    print(f"  archives     {info['archives']}  ({human(info['archive_bytes'])})")
    if info["unlisted_archives"]:
        print(f"  not listed   {', '.join(info['unlisted_archives'])}  (extracted last)")
    if "archive_files" in info:
        print(f"  ArchiveFiles {info['archive_files']} entries")
        print(f"  index        {human_count(info['index_live'])} live, "
              f"{human_count(info['index_deleted'])} deleted")
        if info.get("index_resident"):
            print(f"               {human_count(info['index_resident'])} entries use "
                  f"block-relative offsets")
        if info.get("index_compressed"):
            print(f"               {human_count(info['index_compressed'])} nested members "
                  f"(<a7m>|gamedata.data)")
        print(f"  content      {human(info['index_bytes'])}")
    if "index_error" in info:
        print(f"  index error  {info['index_error']}")
    if "selected_files" in info:
        print(f"  selected     {human_count(info['selected_files'])} files, "
              f"{human(info['selected_bytes'])}  [{info['filters']}]")
        if info.get("free_bytes"):
            print(f"  free space   {human(info['free_bytes'])} on the output drive")
    return 0



def _deps_pick_all(winner, target, ext, quality):
    """Pick the shipped file(s) for a dependency, honoring the texture quality."""
    if not target:
        return []
    targets = [target]
    if target.startswith("data/"):
        targets.append("shared/" + target[5:])
    elif target.startswith("shared/"):
        targets.append("data/" + target[7:])

    for candidate_target in targets:
        stem = candidate_target.rsplit(".", 1)[0]
        if ext in ("tga", "png", "bmp", "jpg", "jpeg", "psd", "tif", "tiff"):
            if quality == "all":
                found = []
                for candidate in (stem + ".dds", stem + "_0.dds", stem + "_1.dds",
                                  stem + "_2.dds", stem + "_3.dds", candidate_target):
                    if candidate in winner and candidate not in found:
                        found.append(candidate)
                if found:
                    return found
                continue
            # Shipped quality ladder: _0 is the full mip-0 slice, _1.._4 are
            # the smaller slices (1800 texture manager %ls_%u.dds). When both
            # <stem>.dds and <stem>_0.dds ship (12 117 textures: worldmap_hdri,
            # planar_clouds quad0..2, ...) the _0 slice is 4x the texels, so
            # never let the unsuffixed file win over _0/_1/_2.
            if quality == "medium":
                candidates = [stem + "_1.dds", stem + "_0.dds", stem + ".dds",
                              stem + "_2.dds"]
            elif quality == "low":
                candidates = [stem + "_2.dds", stem + "_1.dds", stem + "_0.dds",
                              stem + ".dds"]
            else:
                candidates = [stem + "_0.dds", stem + ".dds", stem + "_1.dds",
                              stem + "_2.dds"]
            candidates.append(candidate_target)
        elif ext in ("rdm", "fbx"):
            candidates = [stem + ".rdm", stem + "_0.rdm", candidate_target]
        else:
            candidates = [candidate_target]
        for candidate in candidates:
            if candidate in winner:
                return [candidate]
    return []


def _deps_pick(winner, target, ext, quality):
    """Pick the single best shipped file for a dependency."""
    picked = _deps_pick_all(winner, target, ext, quality)
    return picked[0] if picked else None


def _find_deps_filedb():
    """Locate FileDBReader.exe so --deps can also resolve binary .prp meshes & textures."""
    import glob
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    candidates = [
        os.environ.get("FILEDB_READER", ""),
        os.environ.get("FILEDBREADER", ""),
        os.path.join(root, "tools", "bin", "FileDBReader.exe"),
        os.path.join(root, "tools", "FileDBReader.exe"),
    ]
    for editor in (".vscode", ".cursor"):
        pattern = os.path.join(
            os.path.expanduser("~"), editor, "extensions", "*", "external",
            "FileDBReader", "FileDBReader.exe")
        candidates.extend(sorted(glob.glob(pattern), reverse=True))
    for candidate in candidates:
        if candidate and os.path.isfile(candidate):
            return os.path.abspath(candidate)
    found = shutil.which("FileDBReader") or shutil.which("FileDBReader.exe")
    return os.path.abspath(found) if found else ""


def _collect_dependencies(refs, roots, quality, install=None, warn=None):
    """Resolve cfg folders/files to the exact archive paths the add-on needs."""
    def skipped(path, reason):
        """A dependency source that could not be scanned leaves the bundle incomplete."""
        if warn is not None:
            warn(f"--deps: {reason} for {path}; files it references are not included")

    import fnmatch
    import subprocess
    import tempfile

    readers = {}
    archives = {}
    refs_by_name = {ref.name: ref for ref in refs}
    owners = None
    winner = None
    if install is not None and install.has_index():
        owners = install.index.path_owners()
        membership = owners
    else:
        def load(ref):
            reader = readers.get(ref.name)
            if reader is None:
                reader = Reader(path=ref.path, name=ref.name)
                readers[ref.name] = reader
            return parse_rda(reader, ref.name)

        try:
            winner, _, _ = merged_view(refs, load)
        except BaseException:
            for reader in readers.values():
                try:
                    reader.close()
                except Exception:  # noqa: BLE001
                    pass
            raise
        membership = winner

    def archive_and_entry(path):
        if owners is None:
            return winner.get(path)
        name = owners.get(path)
        if not name:
            return None, None
        ref = refs_by_name.get(name)
        if ref is None:
            return None, None
        archive = archives.get(name)
        if archive is None:
            reader = readers.get(name)
            if reader is None:
                reader = Reader(path=ref.path, name=name)
                readers[name] = reader
            archive = parse_rda(reader, name)
            archives[name] = archive
        entry = archive.entries.get(path)
        return (name, entry) if entry is not None else (None, None)

    filedb = _find_deps_filedb()
    creation = no_window_flags()
    try:
        wanted = set()
        cfg_count = 0
        pending_prp = []
        seen_prp = set()

        def scan_refs(source_key, text, pending_cfgs):
            for raw, ext in _blender_refs(text):
                target = _resolve_blender_ref(source_key, raw)
                for picked in _deps_pick_all(membership, target, ext, quality):
                    wanted.add(picked)
                    if ext == "cfg":
                        pending_cfgs.append(picked)
                    elif picked.endswith(".prp") and picked not in seen_prp:
                        pending_prp.append(picked)

        for origin in roots:
            root = origin.replace("\\", "/").strip("/").lower()
            if not root:
                continue
            if any(ch in root for ch in "*?[]"):
                cfg_keys = [key for key in membership
                            if key.endswith(".cfg") and fnmatch.fnmatch(key, root)]
            elif root.endswith(".cfg"):
                cfg_keys = [root] if root in membership else []
                if not cfg_keys and root.startswith("data/"):
                    alt = "shared/" + root[5:]
                    if alt in membership:
                        cfg_keys = [alt]
                elif not cfg_keys and root.startswith("shared/"):
                    alt = "data/" + root[7:]
                    if alt in membership:
                        cfg_keys = [alt]
            else:
                prefix = root + "/"
                cfg_keys = [key for key in membership
                            if key.startswith(prefix) and key.endswith(".cfg")]
            pending = list(cfg_keys)
            seen_cfg = set()
            while pending:
                key = pending.pop()
                if key in seen_cfg or key not in membership:
                    continue
                seen_cfg.add(key)
                pair = archive_and_entry(key)
                if not pair or pair[0] is None:
                    continue
                archive, entry = pair
                wanted.add(key)
                try:
                    data = entry_bytes(readers[archive], entry)[:8_000_000]
                except ExtractError as exc:
                    skipped(key, f"could not read the cfg ({exc})")
                    continue
                text = data.decode("utf-8", "replace")
                scan_refs(key, text, pending)
                stem = key[:-4]
                stem_alts = [stem]
                if stem.startswith("data/"):
                    stem_alts.append("shared/" + stem[5:])
                elif stem.startswith("shared/"):
                    stem_alts.append("data/" + stem[7:])
                for stem_cand in stem_alts:
                    for companion in (".ifo", ".fc", ".cf7", ".bfg", ".prp"):
                        cand = stem_cand + companion
                        if cand in membership:
                            wanted.add(cand)
                            if companion == ".prp" and cand not in seen_prp:
                                pending_prp.append(cand)
            cfg_count += len(seen_cfg)

        # Decode referenced .prp files (text XML or binary FileDB) so prop meshes
        # and shared prop atlases are included in extracted bundles.
        if pending_prp:
            with tempfile.TemporaryDirectory(prefix="anno-deps-prp-") as prp_tmp:
                extra_cfgs = []
                while pending_prp:
                    prp_key = pending_prp.pop()
                    if prp_key in seen_prp or prp_key not in membership:
                        continue
                    seen_prp.add(prp_key)
                    pair = archive_and_entry(prp_key)
                    if not pair or pair[0] is None:
                        continue
                    archive, entry = pair
                    try:
                        raw_prp = entry_bytes(readers[archive], entry)[:8_000_000]
                    except Exception as exc:  # noqa: BLE001 - any archive/decode error
                        skipped(prp_key, f"could not read the prp ({exc})")
                        continue
                    prp_text = raw_prp.decode("utf-8", "replace").lstrip()
                    if prp_text.startswith("<"):
                        scan_refs(prp_key, prp_text, extra_cfgs)
                    elif filedb and os.path.isfile(filedb):
                        try:
                            src = os.path.join(prp_tmp, f"p_{len(seen_prp)}.prp")
                            xml_out = os.path.join(prp_tmp, f"p_{len(seen_prp)}.xml")
                            with open(src, "wb") as fh:
                                fh.write(raw_prp)
                            res = subprocess.run(
                                [filedb, "fctohex", "-y", "-f", src],
                                capture_output=True, text=True, errors="replace", timeout=30,
                                creationflags=creation)
                            if res.returncode == 0 and os.path.isfile(xml_out):
                                with open(xml_out, "r", encoding="utf-8", errors="replace") as fh:
                                    scan_refs(prp_key, fh.read(), extra_cfgs)
                            else:
                                detail = (res.stderr or res.stdout or "").strip()[:200]
                                skipped(prp_key, f"FileDBReader fctohex exited "
                                                 f"{res.returncode} ({detail})")
                        except Exception as exc:  # noqa: BLE001 - tool, timeout or scan error
                            skipped(prp_key, f"could not decode the binary prp ({exc})")
                            continue
                    else:
                        skipped(prp_key, "binary prp not decoded (FileDBReader not found)")
        return wanted, cfg_count, owners
    finally:
        for reader in readers.values():
            try:
                reader.close()
            except Exception:  # noqa: BLE001
                pass


def cmd_extract(args, install, warn):
    if not 1 <= args.sample <= 100:
        raise ExtractError("--sample must be between 1 and 100")
    if args.max_errors < 0:
        raise ExtractError("--max-errors cannot be negative")
    if args.json:
        args.quiet = True
    sel = _selection(args)
    colors = Palette(args.color)
    if getattr(args, "convert_to", None) and not args.dry_run and not args.list_profiles:
        if not find_texconv(args.texconv):
            raise ExtractError("texconv is required for --convert-to; put it in tools/bin "
                               "or pass --texconv (checked before extracting)")
    if args.list_profiles:
        return cmd_profiles(args, install, warn)
    changed = sel.changed_only or args.changed_only or bool(args.changed_by)
    sel.changed_only = changed
    if changed and args.per_archive:
        warn("--changed-only writes a merged tree; using the same folder without per-archive layout")
        args.out = args.out or args.per_archive
        args.per_archive = None
    if changed and args.overwrite == "never":
        warn("--changed-only rewrites changed files; ignoring --overwrite never")
        args.overwrite = "always"
    if sel.changed_only and args.strategy == "index":
        warn("--profile new needs to scan the archives; using the layered strategy")
        args.strategy = "layered"
    if args.strategy == "index" and args.order != "index":
        warn("--strategy index needs the ArchiveFiles order; using --order index")
        args.order = "index"

    if args.per_archive:
        out = os.path.abspath(args.per_archive)
    else:
        out = os.path.abspath(args.out)
    out = ensure_output_outside_install(out, install.root, "extraction output")
    if os.path.exists(out) and not os.path.isdir(out):
        raise ExtractError(f"{out} exists and is not a folder")

    refs = load_order(install, args.order, warn)
    refs = _archive_slice(refs, args.from_archive, args.to_archive)
    selected = [r for r in refs if sel.wants_archive(r.name)]
    if not selected:
        raise ExtractError("no archives selected by the filters; drop --archives, --profile or --skip-archives")

    dep_count = 0
    dep_owners = None
    if getattr(args, "deps", None):
        wanted, cfg_count, dep_owners = _collect_dependencies(
            selected, args.deps, getattr(args, "deps_quality", "high"),
            install=install, warn=warn)
        if not wanted:
            raise ExtractError("no .cfg matched --deps; point it at a cfg or its folder")
        sel.profiles = []
        sel.include = []
        sel.exclude = []
        sel.ext = None
        sel.skip_ext = set()
        sel.changed_only = False
        sel.files_from = wanted
        dep_count = len(wanted)
        if not args.quiet:
            print(f"dependencies: {dep_count:,} files from {cfg_count:,} cfg")

    manifest = None if (args.no_manifest or args.dry_run) else (
        args.manifest or os.path.join(out, "_manifest.tsv"))
    log = None if args.no_log else (args.log or (None if args.dry_run else
                                                 os.path.join(out, "_extract.log")))
    if manifest:
        manifest = ensure_output_outside_install(manifest, install.root, "manifest")
    if log:
        log = ensure_output_outside_install(log, install.root, "extract log")
    a7m_dir = None
    if args.unpack_a7m is not None:
        base = out if not args.per_archive else args.per_archive
        a7m_dir = os.path.abspath(args.unpack_a7m or os.path.join(base, SIDECAR_DEFAULT))
        a7m_dir = ensure_output_outside_install(a7m_dir, install.root, "A7M sidecar output")
    if not args.dry_run:
        os.makedirs(out, exist_ok=True)
        if a7m_dir:
            os.makedirs(a7m_dir, exist_ok=True)
    jobs = args.jobs if args.jobs and args.jobs > 0 else min(16, (os.cpu_count() or 4))
    progress = Progress(args.progress, args.quiet)
    progress.show_files = bool(getattr(args, "progress_files", False))
    if args.progress == "json" and not args.dry_run:
        if sel.files_from is not None:
            progress.seen = set()
            progress.plan(len(sel.files_from))
        elif sel.describe() == "everything":
            total = 0
            for ref in selected:
                try:
                    with Reader(path=ref.path, name=ref.name) as reader:
                        total += parse_rda(reader, ref.name, want_entries=False).live_count
                except ExtractError:
                    pass
            progress.plan(total)
    journal = Journal(log, manifest)
    extractor = Extractor(
        out, sel, journal, progress,
        overwrite=args.overwrite, preserve_mtime=args.preserve_mtime, jobs=jobs,
        tombstones=args.tombstones, prune_empty=not args.keep_empty,
        dry_run=args.dry_run, check_space=not args.no_space_check,
        force=args.force, stats=not args.quiet,
        filedb_reader=_find_filedb_reader(getattr(args, "filedb_reader", None)),
        file_owners=dep_owners,
        a7m_dir=a7m_dir, progress_mode=progress.mode,
        strip_prefix=args.strip_prefix, per_archive=os.path.abspath(args.per_archive)
        if args.per_archive else None,
        chunk=args.buffer, max_errors=args.max_errors, fail_fast=args.fail_fast,
        sample=args.sample, limit=args.limit, verbose=args.verbose,
        changed_by=args.changed_by,
        read_only_root=install.root,
    )
    mode = "DRY RUN (nothing written)" if args.dry_run else "writing"
    if not args.quiet:
        print()
        target = f"{out} (one folder per archive)" if args.per_archive else out
        print(f"{colors.bold(GAME_LABELS[install.game])}  ->  {target}")
        print(f"order: {args.order}   strategy: {args.strategy}   filters: {sel.describe()}")
        extras = []
        if args.strip_prefix:
            extras.append("strip " + args.strip_prefix)
        if args.sample < 100:
            extras.append(f"sample {args.sample}%")
        if args.limit:
            extras.append(f"limit {args.limit}")
        if args.from_archive or args.to_archive:
            extras.append(f"archives {args.from_archive or 'first'} .. "
                          f"{args.to_archive or 'last'}")
        if args.changed_by:
            extras.append("changed by " + ",".join(args.changed_by))
        print(f"archives: {len(selected)} of {len(refs)}   jobs: {jobs}   mode: {mode}"
              + ("   " + ", ".join(extras) if extras else ""))
        print()
    if (getattr(args, "out_defaulted", False) and not args.dry_run and not args.yes
            and sys.stdin.isatty()):
        answer = input("Extract into the default folder above? [y/N] ").strip().lower()
        if answer not in ("y", "yes"):
            print("cancelled; pass --out DIR or -y next time")
            return 0
    journal.event(f"start game={install.game} out={out} order={args.order} "
                  f"strategy={args.strategy} filters={sel.describe()}")
    start = time.time()
    interrupted = False
    try:
        if changed:
            extractor.run_changed(install, refs)
        elif args.strategy == "index":
            extractor.run_index(install, refs)
        else:
            extractor.run_layered(install, refs)
    except KeyboardInterrupt:
        interrupted = True
        print()
        print("interrupted - the manifest and log record what was already written")
        journal.event("interrupted by user")
    finally:
        journal.event(f"stop written={extractor.written} deleted={extractor.deleted} "
                      f"skipped={extractor.skipped} failed={extractor.failed}")
        if not interrupted:
            extractor.convert_island_xml()
        progress.final()
        journal.close()
    if interrupted:
        return 130

    def finish_output():
        # After verify: verify compares the tree with the archives, and converted
        # .png/.tga (and deleted .dds) would all count as differences. The folder
        # opens once its textures are converted.
        if getattr(args, "convert_to", None) and not args.dry_run:
            convert_dds_tree(out, args.convert_to, args.convert_alpha,
                             delete=args.delete_dds, texconv=args.texconv,
                             quiet=args.quiet or args.json, workers=jobs,
                             paths=extractor.dds_targets)
        if args.open and not args.dry_run:
            _open_path(out)

    if not args.quiet:
        print(f"done in {time.time() - start:.1f}s")
    if extractor.errors and not args.json:
        print(f"\n{colors.red(str(len(extractor.errors)) + ' problems')}; first few:")
        for err in extractor.errors[:5]:
            print(f"  {err[0]}: {err[1]}: {err[2]}")
    if args.json:
        finish_output()
        print(json.dumps({
            "game": install.game,
            "out": out,
            "strategy": "changed" if changed else args.strategy,
            "filters": sel.describe(),
            "written": extractor.written,
            "bytes": extractor.bytes_written,
            "skipped": extractor.skipped,
            "deleted": extractor.deleted,
            "failed": extractor.failed,
            "a7m_members": extractor.a7m_members,
            "dry_run": args.dry_run,
            "seconds": round(time.time() - start, 1),
        }, indent=2))
        return 1 if extractor.failed else 0
    if args.verify_after and args.json:
        warn("--verify-after is skipped with --json; run `verify` separately")
    partial_run = bool(
        args.limit or getattr(args, "sample", 100) < 100 or changed
        or args.from_archive or args.to_archive)
    if args.verify_after and partial_run:
        warn("--verify-after needs a complete extraction; skipping it for a "
             "limited, sampled, changed or archive-sliced run")
    if (args.verify_after and not partial_run and not args.dry_run
            and not args.per_archive and not args.json):
        print()
        verify_args = argparse.Namespace(
            dir=out, compare="auto", quick=False, report=None, limit=20,
            order=args.order, include=args.include, exclude=args.exclude, ext=args.ext,
            skip_ext=args.skip_ext, min_size=args.min_size, max_size=args.max_size,
            archives=args.archives, skip_archives=args.skip_archives,
            no_cache=args.no_cache, json=False, profile=args.profile,
            files_from=args.files_from, pattern_file=args.pattern_file,
            newer_than=args.newer_than, older_than=args.older_than,
            strip_prefix=args.strip_prefix, against=None, hash_content=False,
            color=args.color,
        )
        verify_code = run_verify(verify_args, install, warn)
        finish_output()
        return verify_code
    finish_output()
    return 1 if extractor.failed else 0


def _archive_slice(refs, from_archive, to_archive):
    """Apply --from-archive / --to-archive to the load order."""
    if not from_archive and not to_archive:
        return refs
    def index_of(text):
        for i, ref in enumerate(refs):
            if _archive_matches(text, ref.name):
                return i
        raise ExtractError(f"no archive matches {text!r}; run `order` to see the names")
    start = index_of(from_archive) + 1 if from_archive else 0
    stop = index_of(to_archive) + 1 if to_archive else len(refs)
    if start >= stop:
        raise ExtractError("--from-archive is not before --to-archive in the load order")
    return refs[start:stop]


# ---------------------------------------------------------------- verify / diff

def _walk_tree(root, sidecar=False):
    """Yield (lowercase rel, rel, full) for every file, skipping our own marker files."""
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if sidecar or d != SIDECAR_DEFAULT)
        for name in filenames:
            low = name.lower()
            if low in MARKER_FILES or low.startswith("_checksums."):
                continue
            rel = os.path.relpath(os.path.join(dirpath, name), root).replace("\\", "/")
            yield rel.lower(), rel, os.path.join(dirpath, name)


def is_patch_archive(name: str) -> bool:
    """True for archive names that carry patch content (117 zz_patchfiles, 1800 dataN>0)."""
    stem = os.path.splitext(os.path.basename(name.replace("\\", "/")))[0].lower()
    if stem.startswith("zz_patchfiles"):
        return True
    match = re.fullmatch(r"data(\d+)", stem)
    return bool(match) and int(match.group(1)) > 0


def changed_paths(winner, first, changed_by=()):
    """Paths a patch archive added or replaced, including patch-only additions."""
    out = []
    for key, (name, _entry) in winner.items():
        if first.get(key) == name and not is_patch_archive(name):
            continue
        if changed_by and not any(_archive_matches(pattern, name)
                                  for pattern in changed_by):
            continue
        out.append(key)
    return out


def expected_layered(install, refs, sel, warn, strip=None):
    expected = {}
    for ref in refs:
        if not sel.wants_archive(ref.name):
            continue
        try:
            with Reader(path=ref.path, name=ref.name) as reader:
                arch = parse_rda(reader, ref.name)
        except ExtractError as exc:
            warn(f"{ref.name}: {exc}")
            continue
        for entry in arch.entries.values():
            if sel.wants(entry.path, entry.raw_size, entry.mtime):
                rel = strip_virtual(entry.path, strip)
                expected[rel.lower()] = (rel, entry.raw_size)
        for path in arch.tombstones:
            if sel.wants(path):
                expected.pop(strip_virtual(path, strip).lower(), None)
    return expected


def expected_index(install, sel, warn, strip=None):
    expected = {}
    archive_names = [os.path.basename(name.replace("\\", "/"))
                     for name in install.index.archive_files()]
    for path, archive_index, flags, position, comp, uncomp, mtime, resident in install.index.records():
        base, sep, member = path.partition("|")
        if sep:
            continue
        if 0 <= archive_index < len(archive_names):
            if not sel.wants_archive(archive_names[archive_index]):
                continue
        if not sel.wants(path, uncomp or comp, mtime):
            continue
        rel = strip_virtual(path, strip)
        expected[rel.lower()] = (rel, uncomp or comp or 0)
    return expected


def _hash_entry(reader: Reader, entry: Entry) -> str:
    """SHA-1 of an archive member without materialising large files."""
    digest = hashlib.sha1()
    if entry.section is not None:
        digest.update(memoryview(entry.section)[entry.off:entry.off + entry.raw_size])
        return digest.hexdigest()
    if entry.zlib or entry.crypt:
        digest.update(entry_bytes(reader, entry))
        return digest.hexdigest()
    remaining = entry.stored
    off = entry.off
    while remaining > 0:
        chunk = reader.read_at(off, min(remaining, CHUNK))
        digest.update(chunk)
        off += len(chunk)
        remaining -= len(chunk)
    return digest.hexdigest()


def _hash_file(path, algo="sha1"):
    digest = hashlib.new(algo)
    with open(path, "rb") as fh:
        for block in iter(lambda: fh.read(CHUNK), b""):
            digest.update(block)
    return digest.hexdigest()


def _expected_manifest(path, strip=None, sel=None):
    """Expected set from a run's own manifest: the extraction proves itself."""
    expected = {}
    try:
        with open(path, encoding="utf-8") as fh:
            next(fh, None)
            for line in fh:
                parts = line.rstrip("\n").split("\t")
                if len(parts) < 4:
                    continue
                action, vpath = parts[0], parts[2]
                try:
                    size = int(parts[3] or 0)
                except ValueError:
                    size = 0
                rel = strip_virtual(vpath, strip)
                key = rel.lower()
                if action in ("write", "skip", "plan"):
                    if sel is None or sel.wants(vpath, size):
                        expected[key] = (rel, size)
                elif action in ("delete", "would-delete"):
                    expected.pop(key, None)
    except OSError as exc:
        raise ExtractError(f"cannot read {path}: {exc}")
    if not expected:
        raise ExtractError(f"{path} lists no files")
    return expected


def _verify_against(args, install, root, sel, warn):
    """Compare two extracted trees instead of comparing with the game."""
    other = os.path.abspath(args.against)
    if not os.path.isdir(other):
        raise ExtractError(f"{other} is not a folder")

    def collect(base):
        found = {}
        for low, rel, full in _walk_tree(base):
            try:
                size = os.stat(full).st_size
            except OSError:
                continue
            if not sel.wants(rel, size):
                continue
            found[low] = (rel, size, full)
        return found

    left = collect(root)
    right = collect(other)
    missing = sorted(set(left) - set(right))     # in the first tree only
    extra = sorted(set(right) - set(left))       # in the second tree only
    differing = []
    if not args.quick:
        for low in sorted(set(left) & set(right)):
            a, b = left[low], right[low]
            if a[1] != b[1]:
                differing.append((a[0], a[1], b[1], "size"))
            elif args.hash_content:
                if _hash_file(a[2]) != _hash_file(b[2]):
                    differing.append((a[0], a[1], b[1], "content"))
    clean = not missing and not extra and not differing
    if args.json:
        print(json.dumps({
            "dir": root, "against": other, "game": install.game,
            "filters": sel.describe(), "missing": len(missing), "extra": len(extra),
            "differing": len(differing), "clean": clean,
            "examples": {
                "missing": [left[low][0] for low in missing[:args.limit]],
                "extra": [right[low][0] for low in extra[:args.limit]],
                "differing": [p for p, _, _, _ in differing[:args.limit]],
            },
        }, indent=2))
        return 0 if clean else 2
    print(f"compare {root}")
    print(f"     vs {other}   [{sel.describe()}]"
          + ("   (content hashes)" if args.hash_content else ""))
    print(f"  only here {human_count(len(missing))}   only there {human_count(len(extra))}"
          + ("" if args.quick else f"   differing {human_count(len(differing))}"))
    if args.report:
        args.report = ensure_output_outside_install(args.report, install.root, "compare report")
        with open(args.report, "w", encoding="utf-8", newline="") as fh:
            fh.write("kind\tpath\there\tthere\n")
            for low in missing:
                fh.write(f"only-here\t{left[low][0]}\t{left[low][1]}\t\n")
            for low in extra:
                fh.write(f"only-there\t{right[low][0]}\t\t{right[low][1]}\n")
            for path, a, b, why in differing:
                fh.write(f"{why}\t{path}\t{a}\t{b}\n")
        print(f"  report written to {args.report}")
    for title, rows, key in (("only here", missing, left), ("only there", extra, right)):
        if rows:
            print(f"\n  {title} (first {min(args.limit, len(rows))}):")
            for low in rows[:args.limit]:
                print(f"    {key[low][0]}")
    if differing:
        print(f"\n  differing (first {min(args.limit, len(differing))}):")
        for path, a, b, why in differing[:args.limit]:
            print(f"    {path}  {a} vs {b} ({why})")
    print("\n  clean: " + ("yes" if clean else "no"))
    return 0 if clean else 2


def run_verify(args, install, warn):
    root = os.path.abspath(args.dir)
    if not os.path.isdir(root):
        raise ExtractError(f"{root} is not a folder")
    sel = _selection(args)
    if getattr(args, "against", None):
        return _verify_against(args, install, root, sel, warn)
    colors = Palette(getattr(args, "color", "auto"))
    strip = getattr(args, "strip_prefix", None)
    manifest = getattr(args, "manifest", None)
    mode = args.compare
    if manifest is not None:
        manifest_path = manifest or os.path.join(root, "_manifest.tsv")
        if not os.path.isfile(manifest_path):
            raise ExtractError(f"{manifest_path} is missing; extract first or drop --manifest")
        expected = _expected_manifest(manifest_path, strip, sel)
        mode = "manifest"
    elif mode == "auto":
        mode = "index" if install.has_index() else "layered"
    hash_expected = None
    if args.hash_content and not args.against:
        if mode != "manifest":
            mode = "layered"
        refs = load_order(install, args.order, warn)

        def load(ref):
            with Reader(path=ref.path, name=ref.name) as reader:
                return parse_rda(reader, ref.name)

        winner, _, _ = merged_view(refs, load)
        by_archive = {}
        for key, (name, entry) in winner.items():
            if not sel.wants(entry.path, entry.raw_size, entry.mtime):
                continue
            rel = strip_virtual(entry.path, strip)
            by_archive.setdefault(name, []).append((rel.lower(), rel, entry))
        hash_expected = {}
        if not args.quiet and not args.json:
            total = sum(len(items) for items in by_archive.values())
            print(f"  hashing {human_count(total)} archive members ...")
        refs_by_name = {ref.name: ref for ref in refs}
        done = 0
        total = sum(len(items) for items in by_archive.values())
        for name, items in by_archive.items():
            with Reader(path=refs_by_name[name].path, name=name) as reader:
                for low, rel, entry in items:
                    hash_expected[low] = _hash_entry(reader, entry)
                    done += 1
                    if done % 2000 == 0 and not args.json:
                        sys.stdout.write(f"\r  hashed {done:,}/{total:,} members")
                        sys.stdout.flush()
        if not args.json and total >= 2000:
            sys.stdout.write("\r" + " " * 40 + "\r")

    if mode == "layered":
        expected = expected_layered(install, load_order(install, args.order, warn), sel, warn,
                                    strip=strip)
    elif mode == "index":
        expected = expected_index(install, sel, warn, strip=strip)
    actual = {}
    for low, rel, full in _walk_tree(root):
        try:
            actual[low] = (rel, os.stat(full).st_size, full)
        except OSError:
            continue

    missing = sorted(set(expected) - set(actual))
    extra = sorted(set(actual) - set(expected))
    differing = []
    if not args.quick:
        for low in sorted(set(expected) & set(actual)):
            if expected[low][1] != actual[low][1]:
                differing.append((expected[low][0], expected[low][1], actual[low][1]))

    hash_bad = []
    unreadable = []  # could not be hashed, so their content is unverified
    if hash_expected is not None:
        for low in sorted(set(hash_expected) & set(actual)):
            try:
                digest = _hash_file(actual[low][2])
            except OSError as exc:
                unreadable.append((actual[low][0], str(exc)))
                continue
            if digest != hash_expected[low]:
                hash_bad.append((actual[low][0], actual[low][1]))

    clean = (not missing and not extra and not differing and not hash_bad
             and not unreadable)
    if args.json:
        print(json.dumps({
            "dir": root,
            "compared_with": mode,
            "game": install.game,
            "filters": sel.describe(),
            "expected": len(expected),
            "found": len(actual),
            "missing": len(missing),
            "extra": len(extra),
            "size_differs": len(differing),
            "hash_differs": len(hash_bad),
            "unreadable": len(unreadable),
            "clean": clean,
            "examples": {
                "missing": [expected[low][0] for low in missing[:args.limit]],
                "extra": [actual[low][0] for low in extra[:args.limit]],
                "size_differs": [p for p, _, _ in differing[:args.limit]],
                "hash_differs": [p for p, _ in hash_bad[:args.limit]],
                "unreadable": [p for p, _ in unreadable[:args.limit]],
            },
        }, indent=2))
        return 0 if clean else 2

    print(f"verify {root}")
    print(f"  compared with the {mode} view of {GAME_LABELS[install.game]}   [{sel.describe()}]")
    print(f"  expected {human_count(len(expected))} files, found {human_count(len(actual))}")
    print(f"  missing {human_count(len(missing))}   extra {human_count(len(extra))}"
          + ("" if args.quick else f"   size differs {human_count(len(differing))}")
          + (f"   content differs {human_count(len(hash_bad))}" if hash_expected is not None else "")
          + (f"   unreadable {human_count(len(unreadable))}" if unreadable else ""))
    if args.report:
        args.report = ensure_output_outside_install(args.report, install.root, "verify report")
        with open(args.report, "w", encoding="utf-8", newline="") as fh:
            fh.write("kind\tpath\texpected_size\tactual_size\n")
            for low in missing:
                fh.write(f"missing\t{expected[low][0]}\t{expected[low][1]}\t\n")
            for low in extra:
                fh.write(f"extra\t{actual[low][0]}\t\t{actual[low][1]}\n")
            for path, want, have in differing:
                fh.write(f"size\t{path}\t{want}\t{have}\n")
            for path, size in hash_bad:
                fh.write(f"content\t{path}\t{size}\t{size}\n")
            for path, error in unreadable:
                fh.write(f"unreadable\t{path}\t\t{error}\n")
        print(f"  report written to {args.report}")
    if missing:
        print(f"\n  missing (first {min(args.limit, len(missing))}):")
        for low in missing[:args.limit]:
            print(f"    {expected[low][0]}")
    if extra:
        print(f"\n  extra (first {min(args.limit, len(extra))}); before patching, this is your old extract:")
        for low in extra[:args.limit]:
            print(f"    {actual[low][0]}")
    if differing:
        print(f"\n  size differs (first {min(args.limit, len(differing))}):")
        for path, want, have in differing[:args.limit]:
            print(f"    {path}  expected {want} B, found {have} B")
    if unreadable:
        print(f"\n  unreadable, content not checked (first {min(args.limit, len(unreadable))}):")
        for path, error in unreadable[:args.limit]:
            print(f"    {path}: {error}")
    if hash_bad:
        print(f"\n  content differs (first {min(args.limit, len(hash_bad))}):")
        for path, size in hash_bad[:args.limit]:
            print(f"    {path}  ({size:,} B)")
    print("\n  clean: " + colors.green("yes") if clean else "\n  clean: " + colors.red("no"))
    return 0 if clean else 2


def cmd_verify(args, install, warn):
    return run_verify(args, install, warn)


def cmd_diff(args, install, warn):
    if not install.has_index():
        raise ExtractError(f"{install.index_path} is missing; cannot diff against the index")
    sel = _selection(args)
    refs = load_order(install, "index", warn)
    layered = expected_layered(install, refs, sel, warn)
    indexed = expected_index(install, sel, warn)
    only_layered = sorted(set(layered) - set(indexed))
    only_index = sorted(set(indexed) - set(layered))
    size_bad = [(layered[key][0], layered[key][1], indexed[key][1])
                for key in sorted(set(layered) & set(indexed))
                if layered[key][1] != indexed[key][1]]
    if args.json:
        print(json.dumps({
            "game": install.game,
            "filters": sel.describe(),
            "layered_paths": len(layered),
            "index_paths": len(indexed),
            "only_in_layered": len(only_layered),
            "only_in_index": len(only_index),
            "size_differs": len(size_bad),
            "examples": {
                "only_in_layered": [layered[low][0] for low in only_layered[:args.limit]],
                "only_in_index": [indexed[low][0] for low in only_index[:args.limit]],
            },
        }, indent=2))
        return 0 if not only_layered and not only_index and not size_bad else 2
    print(f"diff {GAME_LABELS[install.game]}   [{sel.describe()}]")
    print(f"  layered view {human_count(len(layered))} paths")
    print(f"  index view   {human_count(len(indexed))} paths")
    print(f"  only in layered {human_count(len(only_layered))}")
    print(f"  only in index   {human_count(len(only_index))}")
    print(f"  size differs    {human_count(len(size_bad))}")
    if only_layered:
        print(f"\n  only in layered (first {min(args.limit, len(only_layered))}):")
        for low in only_layered[:args.limit]:
            print(f"    {layered[low][0]}")
    if only_index:
        print(f"\n  only in index (first {min(args.limit, len(only_index))}):")
        for low in only_index[:args.limit]:
            print(f"    {indexed[low][0]}")
    if size_bad:
        print(f"\n  size differs (first {min(args.limit, len(size_bad))}):")
        for path, want, have in size_bad[:args.limit]:
            print(f"    {path}  layered {want:,} B, index {have:,} B")
    if args.report:
        args.report = ensure_output_outside_install(args.report, install.root, "diff report")
        with open(args.report, "w", encoding="utf-8", newline="") as fh:
            fh.write("side\tpath\tlayered_bytes\tindex_bytes\n")
            for low in only_layered:
                fh.write(f"layered\t{layered[low][0]}\t\t\n")
            for low in only_index:
                fh.write(f"index\t{indexed[low][0]}\t\t\n")
            for path, want, have in size_bad:
                fh.write(f"size\t{path}\t{want}\t{have}\n")
        print(f"\n  report written to {args.report}")
    return 0 if not only_layered and not only_index and not size_bad else 2


def cmd_profiles(args, install, warn):
    counts = None
    if getattr(args, "estimate", False):
        def load(ref):
            with Reader(path=ref.path, name=ref.name) as reader:
                return parse_rda(reader, ref.name)

        winner, deleted, first = merged_view(load_order(install, args.order, warn), load)
        counts = {name: [0, 0] for name in PROFILE_ORDER}
        for key, (archive, entry) in winner.items():
            for name in PROFILE_ORDER:
                profile = PROFILES[name]
                if profile.archives and not any(_archive_matches(a, archive)
                                               for a in profile.archives):
                    continue
                if profile.changed:
                    if first.get(key) == archive:
                        continue
                elif not profile.wants(entry.path):
                    continue
                counts[name][0] += 1
                counts[name][1] += entry.raw_size
    colors = Palette(getattr(args, "color", "auto"))
    if getattr(args, "json", False):
        print(json.dumps([{"name": name, "description": PROFILES[name].description,
                           "selection": PROFILES[name].summary(),
                           "files": counts[name][0] if counts else None,
                           "bytes": counts[name][1] if counts else None}
                          for name in PROFILE_ORDER], indent=2))
        return 0
    print(colors.bold(f"profiles for {GAME_LABELS[install.game]}"))
    print()
    headers = ["name"]
    aligns = ["<"]
    if counts:
        headers += ["files", "size"]
        aligns += [">", ">"]
    headers.append("what")
    aligns.append("<")
    body = []
    for name in PROFILE_ORDER:
        cells = [name]
        if counts:
            cells += [human_count(counts[name][0]), human(counts[name][1])]
        cells.append(PROFILES[name].description)
        body.append(cells)
    print(_table(headers, body, aligns, header_color=colors.bold))
    if getattr(args, "long", False):
        print()
        for name in PROFILE_ORDER:
            print(f"  {name:<10} {PROFILES[name].summary()}")
    print()
    print("  use --profile blender for the add-on; --profile blender-islands for island import")
    if not counts:
        print("  add --estimate to count files and bytes for each profile")
    return 0


def _find_match(pattern: str, path: str) -> bool:
    pat = pattern.strip().lower()
    if any(ch in pat for ch in "*?["):
        return fnmatch.fnmatchcase(path, pat) or _pattern_matches(pat, path)
    return pat in path


def cmd_find(args, install, warn):
    sel = _selection(args)
    colors = Palette(getattr(args, "color", "auto"))
    refs = load_order(install, args.order, warn)
    last = {}
    paths = {}
    layers = {} if args.layers else None
    for ref in refs:
        if not sel.wants_archive(ref.name):
            continue
        try:
            with Reader(path=ref.path, name=ref.name) as reader:
                arch = parse_rda(reader, ref.name)
        except ExtractError as exc:
            warn(f"{ref.name}: {exc}")
            continue
        for key, entry in arch.entries.items():
            if not _find_match(args.pattern, entry.path):
                continue
            if not sel.wants(entry.path, entry.raw_size, entry.mtime):
                continue
            last[key] = ("live", ref.name, entry)
            paths[key] = entry.path
            if layers is not None:
                layers.setdefault(key, []).append((ref.name, entry))
        for path in arch.tombstones:
            if not _find_match(args.pattern, path):
                continue
            key = path.lower()
            if not sel.wants(path):
                continue
            last[key] = ("deleted", ref.name, None)
            paths[key] = path
            if layers is not None:
                layers.setdefault(key, []).append((ref.name, None))
    matches = sorted(paths, key=lambda key: paths[key].lower())
    total = len(matches)
    if args.limit and args.limit > 0:
        matches = matches[:args.limit]
    if args.json:
        print(json.dumps([{
            "path": paths[key],
            "state": last[key][0],
            "archive": last[key][1],
            "size": last[key][2].raw_size if last[key][2] else 0,
            "layers": ([{"archive": name, "size": entry.raw_size if entry else 0,
                         "deleted": entry is None} for name, entry in layers[key]]
                       if layers is not None else None),
        } for key in matches], indent=2))
        return 0 if matches else 2
    print(colors.bold(f"{human_count(total)} match(es) for {args.pattern!r}") +
          f"   [{sel.describe()}]")
    if total > len(matches):
        print(f"  showing the first {human_count(len(matches))}")
    print()
    if not matches:
        print("  nothing matched; try a shorter substring or a glob like *island*")
        return 2
    if layers is not None:
        for key in matches:
            kind, archive, entry = last[key]
            state = "deleted" if entry is None else human(entry.raw_size)
            print(f"  {paths[key]}")
            print(f"    final    {state:<10} {archive}")
            for name, layer in layers[key]:
                size = human(layer.raw_size) if layer else "tombstone"
                print(f"    {size:>10}  {name}")
    else:
        body = []
        for key in matches:
            kind, archive, entry = last[key]
            if entry is None:
                body.append(["deleted", archive, paths[key]])
            else:
                body.append([human(entry.raw_size), archive, paths[key]])
        print(_table(["size", "final archive", "path"], body, [">", "<", "<"],
                     header_color=colors.bold))
    return 0


def cmd_stat(args, install, warn):
    target = args.path.replace("\\", "/").strip("/")
    key = target.lower()
    colors = Palette(args.color)
    events = []
    refs = load_order(install, args.order, warn)
    for ref in refs:
        try:
            with Reader(path=ref.path, name=ref.name) as reader:
                arch = parse_rda(reader, ref.name)
        except ExtractError as exc:
            warn(f"{ref.name}: {exc}")
            continue
        entry = arch.entries.get(key)
        if entry is not None:
            events.append(("live", ref.name, entry))
        if any(p.lower() == key for p in arch.tombstones):
            events.append(("deleted", ref.name, None))
    if not events:
        raise ExtractError(f"{target} is not in any of the {len(refs)} archives searched")
    winner = events[-1]
    if args.json:
        print(json.dumps({
            "path": target,
            "state": "deleted" if winner[0] == "deleted" else "live",
            "winner": winner[1],
            "layers": [{"archive": name, "state": kind,
                        "offset": entry.off if entry else None,
                        "stored": entry.stored if entry else None,
                        "size": entry.raw_size if entry else None,
                        "mtime": entry.mtime if entry else None}
                       for kind, name, entry in events],
        }, indent=2))
        return 0
    print(f"{colors.bold(target)}")
    print()
    print(f"  {'#':>2}  {'archive':<26} {'state':<9} {'offset':>12} {'stored':>10} {'size':>10}  mtime")
    for i, (kind, name, entry) in enumerate(events):
        if entry is None:
            print(f"  {i:>2}  {name:<26} {'tombstone':<9}")
        else:
            stamp = time.strftime("%Y-%m-%d %H:%M", time.gmtime(entry.mtime)) if entry.mtime else "-"
            print(f"  {i:>2}  {name:<26} {'live':<9} {entry.off:>12,} "
                  f"{entry.stored:>10,} {entry.raw_size:>10,}  {stamp}")
    print()
    if winner[0] == "deleted":
        print(f"  final: deleted by {colors.yellow(winner[1])}")
    else:
        print(f"  final: {human(winner[2].raw_size)} from {colors.green(winner[1])}")
    live = [(name, entry) for kind, name, entry in events if entry is not None]
    if getattr(args, "save", None) and live:
        base = ensure_output_outside_install(
            args.save, install.root, "stat save directory")
        for name, entry in live:
            ref = next((item for item in refs if item.name == name), None)
            if ref is None:
                continue
            with Reader(path=ref.path, name=ref.name) as reader:
                data = entry_bytes(reader, entry)
            archive_dir = safe_join(base, os.path.splitext(name)[0])
            out = safe_join(archive_dir, target)
            out = ensure_output_outside_install(out, install.root, "stat saved file")
            os.makedirs(os.path.dirname(out), exist_ok=True)
            with open(out, "wb") as fh:
                fh.write(data)
            print(f"  saved: {out} ({len(data):,} B)")

    if getattr(args, "diff", False) and len(live) > 1:
        import difflib
        import hashlib
        max_bytes = max(1000, args.diff_max)
        for (old_name, old_entry), (new_name, new_entry) in zip(live, live[1:]):
            old_ref = next((item for item in refs if item.name == old_name), None)
            new_ref = next((item for item in refs if item.name == new_name), None)
            if old_ref is None or new_ref is None:
                continue
            with Reader(path=old_ref.path, name=old_ref.name) as reader:
                old_data = entry_bytes(reader, old_entry)
            with Reader(path=new_ref.path, name=new_ref.name) as reader:
                new_data = entry_bytes(reader, new_entry)
            print()
            print(f"  {colors.bold(old_name)} -> {colors.bold(new_name)}  "
                  f"({old_entry.raw_size:,} -> {new_entry.raw_size:,} B)")
            if old_data == new_data:
                print("    identical content")
                continue
            suffix = ("." + target.rsplit(".", 1)[1].lower()) if "." in target else ""
            text = suffix in TEXT_SUFFIXES
            if not text and old_entry.raw_size <= max_bytes and new_entry.raw_size <= max_bytes:
                text = _looks_text(old_data) and _looks_text(new_data)
            if text and old_entry.raw_size <= max_bytes and new_entry.raw_size <= max_bytes:
                diff = list(difflib.unified_diff(
                    old_data.decode("utf-8", "replace").splitlines(keepends=True),
                    new_data.decode("utf-8", "replace").splitlines(keepends=True),
                    fromfile=old_name, tofile=new_name, n=2))
                cut = len(diff) > args.diff_lines
                for line in diff[:args.diff_lines]:
                    line_text = line.replace("\r\n", "\n").replace("\r", "\n")
                    if not line_text.endswith("\n"):
                        line_text += "\n"
                    if line_text.startswith("+") and not line_text.startswith("+++"):
                        sys.stdout.write(colors.green(line_text))
                    elif line_text.startswith("-") and not line_text.startswith("---"):
                        sys.stdout.write(colors.red(line_text))
                    elif line_text.startswith("@@"):
                        sys.stdout.write(colors.yellow(line_text))
                    else:
                        sys.stdout.write(line_text)
                if cut:
                    print(f"    ... diff truncated ({len(diff):,} lines, --diff-lines {args.diff_lines})")
            else:
                old_hash = hashlib.sha1(old_data).hexdigest()[:12]
                new_hash = hashlib.sha1(new_data).hexdigest()[:12]
                print(f"    binary: sha1 {old_hash} -> {new_hash} "
                      f"({old_entry.raw_size:,} -> {new_entry.raw_size:,} B)")

    if args.dir:
        from_path = os.path.join(os.path.abspath(args.dir), *target.split("/"))
        if os.path.isfile(from_path):
            size = os.path.getsize(from_path)
            want = winner[2].raw_size if winner[2] else 0
            verdict = colors.green("matches") if size == want else colors.red("differs")
            print(f"  on disk: {from_path} ({size:,} B) {verdict}")
        else:
            print(f"  on disk: not extracted ({from_path})")
    return 0



def audit_chain(reader: Reader, name: str) -> dict:
    """Walk the descriptor chain and prove the byte budget closes (docs/RDA-DESCRIPTOR-CHAIN)."""
    head = reader.read_at(0, min(reader.size, max(layout.header for layout in LAYOUTS)))
    layout = detect_layout(head)
    if layout is None:
        raise Corrupt(f"{name}: not an RDA v2.0 or v2.2 archive")
    head = reader.read_at(0, layout.header)
    off = layout.word_at(head, layout.first_field)
    if not layout.header <= off < reader.size:
        raise Corrupt(f"{name}: first descriptor {off} outside the file")
    prev_end = layout.header
    blocks = entries = dirs = data = 0
    while off < reader.size:
        if off + layout.block > reader.size:
            raise Corrupt(f"{name}: descriptor at {off} runs past EOF")
        flags, count, csize, usize, nxt = layout.unpack_block(reader.read_at(off, layout.block))
        if usize != count * layout.entry:
            raise Corrupt(f"{name}: descriptor {off}: {count} entries but {usize} B")
        if nxt <= off or nxt > reader.size:
            raise Corrupt(f"{name}: descriptor {off}: next {nxt} is not forward/in range")
        dir_end = off - (layout.memres if flags & BLOCK_MEMRES else 0)
        dir_start = dir_end - csize
        if dir_start < prev_end:
            raise Corrupt(f"{name}: descriptor {off}: headers start before the previous block")
        data += dir_start - prev_end
        dirs += csize
        prev_end = off + layout.block
        blocks += 1
        entries += count
        off = nxt
    if off != reader.size:
        raise Corrupt(f"{name}: chain ends at {off}, file is {reader.size}")
    if prev_end != reader.size:
        raise Corrupt(f"{name}: last descriptor ends at {prev_end}, file is {reader.size}")
    expected = layout.header + data + dirs + layout.block * blocks
    return {"archive": name, "version": layout.name, "blocks": blocks, "entries": entries,
            "data": data, "dirs": dirs, "desc": layout.block * blocks,
            "expected": expected, "size": reader.size, "delta": reader.size - expected}



BLENDER_REF_RE = re.compile(
    r"(?<![A-Za-z0-9_])(?P<path>/?(?:data|shared)[/\\][^\s<>\"']+?\.(?:rdm|fbx|dds|ifo|fc|cf7|pfx|rdp|prp|bfg|tga|png|psd|tif|tiff|bmp|cfg))",
    re.IGNORECASE)
BLENDER_STUDIO_PATH_RE = re.compile(
    r"^[a-z]:/(?:[^/]+/)*(?=(?:data|shared)/)", re.IGNORECASE)
BLENDER_REF_EXTS = {"rdm", "fbx", "dds", "ifo", "fc", "cf7", "pfx", "rdp", "prp", "bfg", "tga", "png", "psd", "tif", "tiff", "bmp", "cfg"}


def _blender_refs(text):
    for match in BLENDER_REF_RE.finditer(text):
        raw = match.group("path").replace("\\", "/").lstrip("/")
        ext = raw.rsplit(".", 1)[-1].lower()
        if ext in BLENDER_REF_EXTS:
            yield raw, ext


@functools.lru_cache(maxsize=1 << 14)
def _resolve_blender_ref(cfg_path, raw):
    raw = raw.replace("\\", "/").strip()
    raw = BLENDER_STUDIO_PATH_RE.sub("", raw, count=1)
    authoring = re.match(
        r"^(?:\.\./)+(?:[^/]+/)*?(?P<root>data|shared)/", raw, re.IGNORECASE)
    if authoring:
        raw = raw[authoring.start("root"):]
    if raw.startswith("/"):
        raw = raw.lstrip("/")
    low = raw.lower()
    if low.startswith("data/") or low.startswith("shared/"):
        return posixpath.normpath(low)
    return posixpath.normpath(posixpath.join(posixpath.dirname(cfg_path.lower()), low))


def cmd_blendercheck(args, install, warn):
    """Check that every cfg has the rdm/dds/ifo/fc it references (addon preflight)."""
    colors = Palette(args.color)
    limit = max(1, args.limit)
    by_ext = {}
    missing_by_ext = {}
    missing = []
    profile_missing = 0
    absent_from_game = 0
    profile_examples = []
    absent_examples = []
    cfg_count = 0
    ref_count = 0
    prop_assets = 0
    ifo_present = ifo_absent = fc_present = fc_absent = 0

    def note_ref(ext):
        by_ext[ext] = by_ext.get(ext, 0) + 1

    examples_by_ext = {}

    def note_missing(ext, cfg_path, target):
        missing_by_ext[ext] = missing_by_ext.get(ext, 0) + 1
        bucket = examples_by_ext.setdefault(ext, [])
        if len(bucket) < 5:
            bucket.append((cfg_path, target))
        if len(missing) < 5000:
            missing.append((cfg_path, target, ext))

    all_paths = None
    if args.dir:
        root = os.path.abspath(args.dir)
        if not os.path.isdir(root):
            raise ExtractError(f"{root} is not a folder")
        cfgs = []
        for base, _dirs, files in os.walk(root):
            for name in files:
                if name.lower().endswith(".cfg"):
                    full = os.path.join(base, name)
                    rel = os.path.relpath(full, root).replace(os.sep, "/")
                    cfgs.append((rel.lower(), full))
                elif name.lower().endswith(".prp"):
                    prop_assets += 1
        label = root

        def exists(key):
            return os.path.isfile(os.path.join(root, *key.split("/")))
    else:
        refs = load_order(install, args.order, warn)
        sel = _selection(args)
        # merged_view needs a loader; reuse parse per archive with a reader cache
        readers = {}

        def load(ref):
            reader = readers.get(ref.name)
            if reader is None:
                reader = Reader(path=ref.path, name=ref.name)
                readers[ref.name] = reader
            return parse_rda(reader, ref.name)

        try:
            winner, _, _ = merged_view(refs, load)
        except BaseException:
            for reader in readers.values():
                try:
                    reader.close()
                except Exception:  # noqa: BLE001
                    pass
            raise
        selected = {key for key, (_name, entry) in winner.items()
                    if sel.wants(entry.path, entry.raw_size, entry.mtime)}
        prop_assets = sum(1 for key in selected if key.endswith(".prp"))
        all_paths = set(winner)
        cfgs = [(key, (name, entry)) for key, (name, entry) in winner.items()
                if entry.path.lower().endswith(".cfg")
                and sel.wants(entry.path, entry.raw_size, entry.mtime)]
        label = f"{GAME_LABELS[install.game]} (profile/filters: {sel.describe()})"

        def exists(key):
            return key in selected

        def read_cfg(item):
            name, entry = item
            return entry_bytes(readers[name], entry)

    try:
        if not cfgs:
            raise ExtractError("no .cfg files were selected; nothing to check")

        for item in cfgs:
            if args.dir:
                cfg_key, full = item
                try:
                    with open(full, "rb") as fh:
                        data = fh.read(8_000_000)
                except OSError as exc:
                    warn(f"could not read cfg {full}: {exc}")
                    continue
            else:
                cfg_key = item[0]
                try:
                    data = read_cfg(item[1])
                except ExtractError as exc:
                    warn(f"could not read cfg {cfg_key} from {item[1][0]}: {exc}")
                    continue
            text = data.decode("utf-8", "replace")
            cfg_count += 1
            for raw, ext in _blender_refs(text):
                ref_count += 1
                note_ref(ext)
                target = _resolve_blender_ref(cfg_key, raw)
                candidates = [target]
                if ext in ("tga", "png", "psd", "tif", "tiff", "bmp", "jpg", "jpeg"):
                    stem = target.rsplit(".", 1)[0]
                    candidates.extend([stem + ".dds", stem + "_0.dds", stem + "_1.dds"])
                if ext in ("rdm", "fbx"):
                    stem = target.rsplit(".", 1)[0]
                    candidates.extend([stem + ".rdm", stem + "_0.rdm"])
                if ext == "prp":
                    candidates.append(target[:-4] + ".ifo")
                if any(exists(candidate) for candidate in candidates):
                    continue
                if args.dir:
                    profile_missing += 1
                    if len(profile_examples) < 20:
                        profile_examples.append((cfg_key, target, ext))
                elif all_paths is not None and any(candidate in all_paths for candidate in candidates):
                    profile_missing += 1
                    if len(profile_examples) < 20:
                        profile_examples.append((cfg_key, target, ext))
                else:
                    absent_from_game += 1
                    if len(absent_examples) < 20:
                        absent_examples.append((cfg_key, target, ext))
            stem = cfg_key[:-4]
            if exists(stem + ".ifo"):
                ifo_present += 1
            else:
                ifo_absent += 1
            if exists(stem + ".fc"):
                fc_present += 1
            else:
                fc_absent += 1
    finally:
        if not args.dir:
            for reader in readers.values():
                try:
                    reader.close()
                except Exception:  # noqa: BLE001
                    pass

    if args.json:
        print(json.dumps({
            "dir": args.dir, "cfgs": cfg_count, "references": ref_count,
            "prop_assets": prop_assets,
            "by_extension": by_ext,
            "missing": profile_missing,
            "absent_from_game": absent_from_game,
            "missing_by_extension": missing_by_ext,
            "ifo_present": ifo_present, "ifo_absent": ifo_absent,
            "fc_present": fc_present, "fc_absent": fc_absent,
            "examples": [{"cfg": c, "missing": m, "ext": e} for c, m, e in profile_examples[:limit]],
            "absent_examples": [{"cfg": c, "missing": m, "ext": e}
                                for c, m, e in absent_examples[:limit]],
            "examples_by_extension": {
                ext: [{"cfg": c, "missing": m} for c, m in rows]
                for ext, rows in examples_by_ext.items()},
        }, indent=2))
        return 0 if not profile_missing else 2

    print(colors.bold(f"blender check - {label}"))
    print(f"  cfgs {cfg_count:,}   .prp prop assets {prop_assets:,}   references {ref_count:,}")
    if by_ext:
        print("  references by type: " + ", ".join(
            f"{ext} {count:,}" for ext, count in sorted(by_ext.items())))
    print(f"  companion .ifo: {ifo_present:,} present, {ifo_absent:,} absent")
    print(f"  companion .fc:  {fc_present:,} present, {fc_absent:,} absent")
    print()
    if profile_missing:
        if args.dir:
            print(colors.red(f"  {profile_missing:,} references are missing from this extraction"))
        else:
            print(colors.red(f"  {profile_missing:,} references exist in the game but are outside the selected profile"))
        for cfg_path, target, ext in profile_examples[:limit]:
            print(f"    {target}   (from {cfg_path})")
        return 2
    if absent_from_game:
        print(colors.yellow(f"  {absent_from_game:,} references are absent from the shipped game "
                            f"(dev/dummy/source-only names; extraction cannot provide them)"))
        for cfg_path, target, ext in absent_examples[:min(limit, 5)]:
            print(f"    {target}   (from {cfg_path})")
    print(colors.green("  every shipped reference needed by the selected cfgs is present"))
    return 0


def cmd_check(args, install, warn):
    refs = load_order(install, args.order, warn)
    sel = _selection(args)
    colors = Palette(args.color)
    selected = [r for r in refs if sel.wants_archive(r.name)]
    if not selected:
        raise ExtractError("no archives matched --archives/--skip-archives")
    if getattr(args, "chain", False):
        rows = []
        bad = 0
        for ref in selected:
            try:
                with Reader(path=ref.path, name=ref.name) as reader:
                    rows.append(audit_chain(reader, ref.name))
            except (ExtractError, Corrupt) as exc:
                rows.append({"archive": ref.name, "error": str(exc)})
                bad += 1
        good = [row for row in rows if "error" not in row]
        if args.json:
            print(json.dumps({"archives": rows, "bad": bad}, indent=2))
            return 0 if bad == 0 else 2
        body = []
        for row in rows:
            if "error" in row:
                body.append([row["archive"], "-", "-", "-", "-", "-", "-", colors.red("FAIL")])
                continue
            body.append([row["archive"], row["version"], human_count(row["blocks"]),
                         human_count(row["entries"]), human(row["data"]), human(row["dirs"]),
                         f"{row['delta']:+,}",
                         colors.green("ok") if row["delta"] == 0 else colors.red("delta")])
        print()
        print(_table(["archive", "ver", "blocks", "entries", "data", "dirs", "delta", "result"],
                     body, ["<", "<", ">", ">", ">", ">", ">", "<"], header_color=colors.bold))
        print()
        if bad:
            print(colors.red(f"  {bad} archive(s) failed the chain audit"))
            for row in rows:
                if "error" in row:
                    print(f"  {row['archive']}: {row['error']}")
        else:
            print(colors.green(f"  {len(good)}/{len(good)} descriptor chains close "
                               f"(header + data + directories + 32-byte descriptors = file size)"))
        print(f"  {human_count(sum(r.get('blocks', 0) for r in good))} blocks, "
              f"{human_count(sum(r.get('entries', 0) for r in good))} entries")
        return 0 if bad == 0 else 2

    if not args.json:
        print(colors.bold(f"checking {len(selected)} archive(s) for {GAME_LABELS[install.game]}"))
    rows = []
    problems = 0
    for ref in selected:
        start = time.time()
        row = {"archive": ref.name, "version": "?", "blocks": 0, "live": 0,
               "tombstones": 0, "anomalies": 0, "deep": 0, "deep_bad": 0, "error": None}
        try:
            with Reader(path=ref.path, name=ref.name) as reader:
                arch = parse_rda(reader, ref.name)
                row.update(version=arch.version, blocks=arch.blocks,
                           live=arch.live_count, tombstones=arch.tomb_count,
                           anomalies=len(arch.anomalies))
                if args.deep > 0:
                    entries = list(arch.entries.values())
                    step = max(1, len(entries) // args.deep)
                    for entry in entries[::step][:args.deep]:
                        row["deep"] += 1
                        try:
                            data = entry_bytes(reader, entry)
                            if len(data) != entry.raw_size:
                                row["deep_bad"] += 1
                        except ExtractError:
                            row["deep_bad"] += 1
        except ExtractError as exc:
            row["error"] = str(exc)
        row["seconds"] = round(time.time() - start, 2)
        rows.append(row)
        if row["error"] or row["anomalies"] or row["deep_bad"]:
            problems += 1
    if args.json:
        print(json.dumps({"archives": rows, "problems": problems}, indent=2))
        return 0 if problems == 0 else 2
    body = []
    for row in rows:
        if row["error"]:
            body.append([row["archive"], row["version"], "-", "-", "-", "-",
                         colors.red("ERROR")])
            continue
        sample = f"{row['deep'] - row['deep_bad']}/{row['deep']}" if args.deep else "-"
        bad = row["anomalies"] or row["deep_bad"]
        body.append([row["archive"], row["version"], row["blocks"],
                     human_count(row["live"]), human_count(row["tombstones"]),
                     sample, colors.red("FAIL") if bad else colors.green("ok")])
    print()
    print(_table(["archive", "ver", "blocks", "entries", "deleted", "sample", "result"],
                 body, ["<", "<", ">", ">", ">", ">", "<"], header_color=colors.bold))
    for row in rows:
        if row["error"]:
            print(f"  {row['archive']}: {row['error']}")
        elif row["anomalies"]:
            print(f"  {row['archive']}: {row['anomalies']} anomalies")
    print()
    if problems:
        print(colors.red(f"  {problems} archive(s) need attention"))
    else:
        print(colors.green("  all archives read cleanly"
                           + (" and every sampled member matched" if args.deep else "")))
    print(f"  {len(rows)} archives, {human_count(sum(r['live'] for r in rows))} entries, "
          f"{human_count(sum(r['tombstones'] for r in rows))} tombstones")
    return 0 if problems == 0 else 2


def cmd_hash(args, install, warn):
    root = os.path.abspath(args.dir)
    if not os.path.isdir(root):
        raise ExtractError(f"{root} is not a folder")
    sel = _selection(args)
    algo = args.algo
    if args.check:
        return _hash_check(args, root, sel, algo)
    target = os.path.abspath(args.out or os.path.join(root, f"_checksums.{algo}"))
    target_identity = os.path.normcase(os.path.realpath(target))
    if install is not None:
        install_roots = [install.root]
    else:
        install_roots = list(_candidate_game_dirs())
        try:
            install_roots.append(Install.detect(None, root).root)
        except ExtractError:
            pass
    for install_root in dict.fromkeys(
            os.path.normcase(os.path.realpath(path)) for path in install_roots):
        target = ensure_output_outside_install(
            target, install_root, "checksum report")
    count = 0
    total = 0
    error_count = 0
    errors = []
    try:
        with open(target, "w", encoding="utf-8", newline="") as fh:
            fh.write("algo\thash\tsize\tpath\n")
            for low, rel, full in _walk_tree(root, getattr(args, "with_sidecar", False)):
                if os.path.normcase(os.path.realpath(full)) == target_identity:
                    continue
                try:
                    size = os.stat(full).st_size
                    if not sel.wants(rel, size):
                        continue
                    digest = _hash_file(full, algo)
                except OSError as exc:
                    error_count += 1
                    if len(errors) < max(0, args.limit):
                        errors.append({"path": rel, "error": str(exc)})
                    continue
                fh.write(f"{algo}\t{digest}\t{size}\t{rel}\n")
                count += 1
                total += size
                if count % 5000 == 0 and not args.quiet and not getattr(args, "json", False):
                    print(f"\r  hashed {human_count(count)} files  {human(total)}", end="")
    except OSError as exc:
        raise ExtractError(f"cannot write checksum file {target}: {exc}") from exc
    if getattr(args, "json", False):
        print(json.dumps({
            "checksum_file": target, "algo": algo, "files": count, "bytes": total,
            "unreadable": error_count, "unreadable_examples": errors,
        }, indent=2))
        return 1 if error_count else 0
    if not args.quiet:
        print(f"\r  hashed {human_count(count)} files  {human(total)}{' ' * 20}")
        if error_count:
            print(f"  {error_count} file(s) could not be hashed")
            for error in errors:
                print(f"    {error['path']}: {error['error']}")
    print(f"  {target}")
    return 1 if error_count else 0


def _hash_check(args, root, sel, algo):
    colors = Palette(args.color)
    listed = {}
    file_algo = None
    try:
        with open(args.check, encoding="utf-8-sig") as fh:
            for line_number, line in enumerate(fh, 1):
                line = line.rstrip("\n")
                if not line or line.startswith("#"):
                    continue
                parts = line.split("\t")
                if len(parts) < 4 or parts[0] == "algo":
                    continue
                if file_algo is None:
                    file_algo = parts[0]
                try:
                    size = int(parts[2])
                except ValueError as exc:
                    raise ExtractError(
                        f"invalid checksum size at {args.check}:{line_number}") from exc
                listed[parts[3].lower()] = (parts[3], parts[1], size)
    except OSError as exc:
        raise ExtractError(f"cannot read {args.check}: {exc}") from exc
    if file_algo:
        try:
            hashlib.new(file_algo)
        except ValueError as exc:
            raise ExtractError(
                f"unsupported checksum algorithm {file_algo!r} in {args.check}") from exc
        algo = file_algo
    found = {}
    unreadable = {}
    for low, rel, full in _walk_tree(root, getattr(args, "with_sidecar", False)):
        try:
            size = os.stat(full).st_size
        except OSError as exc:
            unreadable[low] = (rel, str(exc))
            continue
        if sel.wants(rel, size):
            found[low] = (rel, full)
    changed = []
    for low in sorted(set(found) & set(listed)):
        try:
            digest = _hash_file(found[low][1], algo)
        except OSError as exc:
            unreadable[low] = (found[low][0], str(exc))
            continue
        if digest != listed[low][1]:
            changed.append(found[low][0])
    missing = [low for low, (path, _, size) in listed.items()
               if low not in found and low not in unreadable and sel.wants(path, size)]
    extra = sorted(low for low in set(found) - set(listed) if low not in unreadable)
    clean = not missing and not extra and not changed and not unreadable
    unreadable_examples = [
        {"path": path, "error": error}
        for path, error in list(unreadable.values())[:max(0, args.limit)]
    ]
    if getattr(args, "json", False):
        print(json.dumps({
            "dir": root, "checksum_file": args.check, "algo": algo,
            "listed": len(listed), "missing": len(missing), "extra": len(extra),
            "changed": len(changed), "unreadable": len(unreadable),
            "unreadable_examples": unreadable_examples, "clean": clean,
        }, indent=2))
        return 0 if clean else 2
    print(f"check {root} against {args.check}   ({algo})")
    print(f"  listed {human_count(len(listed))}   missing {human_count(len(missing))}   "
          f"extra {human_count(len(extra))}   changed {human_count(len(changed))}   "
          f"unreadable {human_count(len(unreadable))}")
    for low in missing[:args.limit]:
        print(f"    missing  {listed[low][0]}")
    for low in extra[:args.limit]:
        print(f"    extra    {found[low][0]}")
    for rel in changed[:args.limit]:
        print(f"    changed  {rel}")
    for path, error in list(unreadable.values())[:max(0, args.limit)]:
        print(f"    unreadable {path}: {error}")
    print("  clean: " + (colors.green("yes") if clean else colors.red("no")))
    return 0 if clean else 2


def _ow_bar(value, peak, width=28):
    if peak <= 0 or value <= 0:
        return ""
    n = max(1, int(round(width * value / peak)))
    return "#" * n


def _ow_svg_bars(rows, width=1000, row_h=22, only_replaced=False):
    if only_replaced:
        rows = [r for r in rows if r["replaced"]]
    if not rows:
        return ""
    peak = (max(r["replaced_bytes"] for r in rows) if only_replaced
            else max((r["new_bytes"] + r["replaced_bytes"]) for r in rows)) or 1
    import html as _html
    x0, x1 = 300, width - 210
    height = 26 + row_h * len(rows)
    parts = [f'<svg viewBox="0 0 {width} {height}" width="100%" height="{height}" '
             f'xmlns="http://www.w3.org/2000/svg">']
    parts.append('<text x="0" y="14" class="axis">archive</text>')
    if only_replaced:
        parts.append(f'<text x="{x1 - 80}" y="14" class="axis">replaced bytes</text>')
    else:
        parts.append(f'<text x="{x1 - 120}" y="14" class="axis">new</text>')
        parts.append(f'<text x="{x1 - 55}" y="14" class="axis">replaced</text>')
    for i, row in enumerate(rows):
        y = 24 + i * row_h
        name = _html.escape(str(row["name"]))
        tip = (f'{name}: {row["new"]:,} new, {row["replaced"]:,} replaced, '
               f'{row["deleted"]:,} deleted')
        new_w = 0 if only_replaced else (x1 - x0) * row["new_bytes"] / peak
        rep_w = (x1 - x0) * row["replaced_bytes"] / peak
        row_parts = [f'<text x="0" y="{y + 14}" class="lbl">{name}</text>']
        if new_w:
            row_parts.append(f'<rect x="{x0}" y="{y + 4}" width="{new_w:.1f}" '
                             f'height="{row_h - 8}" class="new"><title>{tip}</title></rect>')
        row_parts.append(f'<rect x="{x0 + new_w:.1f}" y="{y + 4}" width="{rep_w:.1f}" '
                         f'height="{row_h - 8}" class="rep"><title>{tip}</title></rect>')
        if row["replaced"] or row["deleted"]:
            parts.append(f'<a href="#a{row["index"]}">' + "".join(row_parts) + "</a>")
        else:
            parts.extend(row_parts)
        if row["replaced"]:
            note = f'{human(row["replaced_bytes"])} · {row["replaced"]:,} files'
            if row["deleted"]:
                note += f' · {row["deleted"]:,} deleted'
        else:
            note = "-"
        parts.append(f'<text x="{x1 + 8}" y="{y + 14}" class="val">{note}</text>')
    parts.append("</svg>")
    return "".join(parts)


def _ow_svg_live(rows, width=1000, height=170):
    if len(rows) < 2:
        return ""
    values = [r["live_after"] for r in rows]
    top = max(values) or 1
    x0, x1 = 40, width - 90
    y0, y1 = 20, height - 30
    n = len(rows)
    points = []
    for i, row in enumerate(rows):
        x = x0 + (x1 - x0) * i / (n - 1)
        y = y1 - (y1 - y0) * row["live_after"] / top
        points.append(f"{x:.1f},{y:.1f}")
    poly = " ".join(points)
    last = rows[-1]
    parts = [f'<svg viewBox="0 0 {width} {height}" width="100%" height="{height}" '
             f'xmlns="http://www.w3.org/2000/svg">']
    parts.append(f'<polyline points="{poly}" fill="none" class="line" />')
    parts.append(f'<text x="0" y="14" class="axis">{top:,}</text>')
    import html as _html
    parts.append(f'<text x="{x0}" y="{height - 8}" class="axis">'
                 f'{_html.escape(str(rows[0]["name"]))}</text>')
    parts.append(f'<text x="{x1 - 120}" y="{height - 8}" class="axis">'
                 f'{_html.escape(str(last["name"]))}</text>')
    parts.append(f'<text x="{x1 - 60}" y="{y1 - (y1 - y0) * last["live_after"] / top - 6:.0f}" '
                 f'class="val">{last["live_after"]:,} files</text>')
    parts.append("</svg>")
    return "".join(parts)


def _ow_html(game, label, rows, totals, folders, top_files, names, focus_name,
             focus_rows, focus_deletes, filters, generated, detail=None, trace=None,
             trace_key=None, has_csv=False, html_limit=0, diff_href=None, diff_files=0,
             image_href=None, image_files=0):
    import html as _html

    def esc(text):
        return _html.escape(str(text))

    bars = _ow_svg_bars(rows)
    live = _ow_svg_live(rows)
    cards = [
        ("archives", f"{len(rows):,}"),
        ("final files", f"{totals['final_files']:,}"),
        ("overwritten files", f"{len(totals['overwritten']):,}"),
        ("replacement events", f"{totals['replaced']:,}"),
        ("replaced bytes", human(totals["replaced_bytes"])),
        ("deletions", f"{totals['deleted']:,}"),
    ]
    card_html = "".join(
        f'<div class="card"><div class="k">{esc(k)}</div><div class="v">{esc(v)}</div></div>'
        for k, v in cards)

    toc_items = []
    if focus_name:
        toc_items.append(("#focus", f"focus: {focus_name}"))
    for row in rows:
        events = (detail or {}).get(row["index"], {})
        if row["replaced"] or row["deleted"]:
            if focus_name and row["name"] == focus_name:
                continue
            toc_items.append((f"#a{row['index']}", row["name"]))
    if diff_href:
        toc_items.append((diff_href, f"content diffs ({diff_files})"))
    if image_href:
        toc_items.append((image_href, f"visual diffs ({image_files})"))
    toc_html = ""
    if toc_items:
        links = "".join(f"<a href='{esc(href)}'>{esc(label)}</a>" for href, label in toc_items)
        toc_html = f"<div class='toc'><span>jump to</span>{links}</div>"

    folder_peak = max((b for _, b in folders), default=1) or 1
    folder_html = ""
    for name, size in folders:
        pct = 100.0 * size / folder_peak
        folder_html += (
            f'<div class="frow"><div class="fname">{esc(name)}</div>'
            f'<div class="fbar"><span style="width:{pct:.1f}%"></span></div>'
            f'<div class="fval">{human(size)}</div></div>')

    top_html = ""
    for key, count, first_idx, last_idx, last_size, total_bytes, display in top_files:
        chain = f"{esc(names[first_idx])} → {esc(names[last_idx])}"
        top_html += (f"<tr><td class='p'>{esc(display)}</td><td class='n'>{count}</td>"
                     f"<td>{chain}</td><td class='n'>{human(total_bytes)}</td>"
                     f"<td class='n'>{human(last_size)}</td></tr>")

    focus_html = ""
    if focus_name:
        shown = 0
        for path, prev_idx, old_size, new_size in (focus_rows[:html_limit]
                                                   if html_limit else focus_rows):
            delta = new_size - old_size
            focus_html += (f"<tr><td class='p'>{esc(path)}</td>"
                           f"<td>{esc(names[prev_idx])}</td>"
                           f"<td class='n'>{old_size:,}</td><td class='n'>{new_size:,}</td>"
                           f"<td class='n'>{delta:+,}</td></tr>")
            shown += 1
        if html_limit and len(focus_rows) > html_limit:
            where = "in the CSV" if has_csv else "with --csv"
            focus_html += (f"<tr><td colspan='5'>… {len(focus_rows) - html_limit:,} more rows "
                           f"{where} or --html-limit 0</td></tr>")
        del_html = "".join(
            f"<tr><td class='p'>{esc(path)}</td><td class='n'>{size:,}</td></tr>"
            for path, size in (focus_deletes[:html_limit] if html_limit else focus_deletes))
        if html_limit and len(focus_deletes) > html_limit:
            where = "in the CSV" if has_csv else "with --csv"
            del_html += (f"<tr><td colspan='2'>… {len(focus_deletes) - html_limit:,} more "
                         f"{where} or --html-limit 0</td></tr>")

    trace_html = ""
    if trace_key:
        rows_html = ""
        for gi, state, size, mtime in (trace or []):
            stamp = (time.strftime("%Y-%m-%d %H:%M", time.gmtime(mtime)) if mtime else "-")
            style = "live" if state == "live" else "dead"
            rows_html += (f"<tr><td>{esc(names[gi])}</td>"
                          f"<td><span class='{style}'>{esc(state)}</span></td>"
                          f"<td class='n'>{size:,}</td><td>{stamp}</td></tr>")
        trace_html = (
            f"<h2 class='plain'>Trace: {esc(trace_key)}</h2>"
            f"<table><tr><th>archive</th><th>state</th><th class='n'>bytes</th>"
            f"<th>modified (UTC)</th></tr>"
            f"{rows_html or '<tr><td colspan=4>not found</td></tr>'}</table>")

    detail_html = ""
    for row in rows:
        events = (detail or {}).get(row["index"], {})
        replaced = events.get("replaced", [])
        deleted = events.get("deleted", [])
        if not replaced and not deleted:
            continue
        if focus_name and row["name"] == focus_name:
            continue
        detail_html += (f"<details id='a{row['index']}'>"
                        f"<summary><span class='aname'>{esc(row['name'])}</span>"
                        f"<span class='asub'>{row['replaced']:,} replaced · "
                        f"{row['deleted']:,} deleted · "
                        f"{human(row['replaced_bytes'])}</span></summary>")
        if replaced:
            body = ""
            ordered = sorted(replaced, key=lambda r: -r[2])
            for path, prev_idx, old_size, new_size in (ordered[:html_limit] if html_limit
                                                       else ordered):
                body += (f"<tr><td class='p'>{esc(path)}</td><td>{esc(names[prev_idx])}</td>"
                         f"<td class='n'>{old_size:,}</td><td class='n'>{new_size:,}</td>"
                         f"<td class='n'>{new_size - old_size:+,}</td></tr>")
            detail_html += (
                "<table class='fixed'><colgroup><col style='width:44%'><col style='width:20%'>"
                "<col style='width:12%'><col style='width:12%'><col style='width:12%'></colgroup>"
                "<tr><th>path</th><th>previous archive</th><th class='n'>old</th>"
                f"<th class='n'>new</th><th class='n'>delta</th></tr>{body}</table>")
            if html_limit and len(replaced) > html_limit:
                where = "in the CSV" if has_csv else "with --csv"
                detail_html += (f"<div class='sub'>… {len(replaced) - html_limit:,} more replaced "
                                f"files {where} or --html-limit 0</div>")
        if deleted:
            shown_deleted = deleted[:html_limit] if html_limit else deleted
            body = "".join(
                f"<tr><td class='p'>{esc(path)}</td><td class='n'>{size:,}</td></tr>"
                for path, size in shown_deleted)
            detail_html += ("<h4>deleted</h4><table class='fixed'>"
                            "<colgroup><col style='width:85%'><col style='width:15%'></colgroup>"
                            f"<tr><th>path</th><th class='n'>bytes</th></tr>{body}</table>")
            if html_limit and len(deleted) > html_limit:
                where = "in the CSV" if has_csv else "with --csv"
                detail_html += f"<div class='sub'>… {len(deleted) - html_limit:,} more deletions {where} or --html-limit 0</div>"
        detail_html += "</details>"

    return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<title>Anno overwrite report - {esc(label)}</title>
<style>
:root {{ color-scheme: dark; }}
body {{ margin:0; padding:28px; background:#11151c; color:#d7dee8;
       font:14px/1.45 "Segoe UI", system-ui, sans-serif; }}
h1 {{ font-size:22px; margin:0 0 4px; }}
h2 {{ font-size:15px; margin:26px 0 10px; color:#9fb3c8; text-transform:uppercase;
      letter-spacing:.08em; }}
h2.plain {{ text-transform:none; letter-spacing:0; }}
h3 {{ font-size:14px; margin:20px 0 2px; color:#c9d4e2; font-family:"Consolas", monospace; }}
details {{ border-top:1px solid #1f2833; padding:6px 0; }}
summary {{ cursor:pointer; padding:6px 0; }}
summary .aname {{ color:#c9d4e2; font-family:"Consolas", monospace; font-size:13px; }}
summary .asub {{ color:#7f8ea3; font-size:12px; margin-left:14px; }}
.toc {{ display:flex; flex-wrap:wrap; gap:6px; align-items:center; margin:12px 0 4px; }}
.toc span {{ color:#7f8ea3; font-size:12px; margin-right:4px; }}
.toc a {{ background:#1a212b; border:1px solid #253040; border-radius:6px;
          padding:3px 8px; font-family:"Consolas", monospace; font-size:12px; color:#9fb3c8; }}
.toc a:hover {{ color:#d7dee8; border-color:#3b4b60; }}
.overlay {{ display:none; position:fixed; inset:0; z-index:50;
            background:rgba(5,8,12,.82); overflow:auto; }}
.overlay.show {{ display:block; }}
.modal {{ position:relative; max-width:1180px; margin:40px auto; padding:20px 24px;
          background:#11151c; border:1px solid #253040; border-radius:12px;
          box-shadow:0 20px 60px rgba(0,0,0,.55); }}
.modal h3 {{ margin:0 24px 12px 0; }}
.mbar {{ display:flex; gap:10px; align-items:center; margin:6px 0 12px; }}
.mfilter {{ flex:1; max-width:460px; background:#0d1117; color:#d7dee8;
            border:1px solid #253040; border-radius:6px; padding:6px 10px;
            font:13px "Segoe UI", system-ui, sans-serif; }}
.mfilter:focus {{ outline:none; border-color:#3b6b8c; }}
.mcount {{ color:#7f8ea3; font-size:12px; }}
.mcsv {{ background:#1a212b; color:#9fb3c8; border:1px solid #253040; border-radius:6px;
         padding:5px 10px; cursor:pointer; font-size:12px; }}
.mcsv:hover {{ color:#ffffff; border-color:#3b4b60; }}
.close {{ position:absolute; right:10px; top:6px; background:transparent; border:0;
          color:#9fb3c8; font-size:24px; line-height:1; cursor:pointer; }}
.close:hover {{ color:#ffffff; }}
.totop {{ position:fixed; right:18px; bottom:18px; background:#1a212b;
          border:1px solid #253040; border-radius:8px; padding:6px 12px;
          font-size:12px; color:#9fb3c8; }}
.totop:hover {{ color:#ffffff; border-color:#3b4b60; }}
.tools {{ margin:0 0 8px; }}
.tools button {{ background:#1a212b; color:#9fb3c8; border:1px solid #253040;
                border-radius:6px; padding:4px 10px; margin-right:8px; cursor:pointer; }}
.live {{ color:#58a6a6; }}
.dead {{ color:#d08a3e; }}
h4 {{ font-size:12px; margin:14px 0 4px; color:#7f8ea3; font-weight:600; }}
a {{ color:inherit; text-decoration:none; }}
.sub {{ color:#7f8ea3; margin-bottom:18px; }}
.wrap {{ max-width:1240px; margin:0 auto; }}
.cards {{ display:flex; gap:12px; flex-wrap:wrap; margin:16px 0 8px; }}
.card {{ background:#1a212b; border:1px solid #253040; border-radius:10px;
         padding:10px 16px; min-width:120px; }}
.card .k {{ color:#7f8ea3; font-size:12px; }}
.card .v {{ font-size:20px; font-weight:600; }}
svg .lbl {{ fill:#c9d4e2; font:11px "Consolas", monospace; }}
svg a {{ cursor:pointer; }}
svg a .lbl {{ fill:#a9c8e3; }}
svg a:hover .lbl {{ fill:#ffffff; text-decoration:underline; }}
svg .val {{ fill:#8fa3b8; font:11px "Consolas", monospace; }}
svg .axis {{ fill:#5f7188; font:11px "Segoe UI", sans-serif; }}
svg .new {{ fill:#3d7ea6; }}
svg .rep {{ fill:#d08a3e; }}
svg .line {{ stroke:#58a6a6; stroke-width:2; }}
table {{ border-collapse:collapse; width:100%; }}
th, td {{ text-align:left; padding:6px 10px; border-bottom:1px solid #1f2833; }}
th.n {{ text-align:right; }}
th {{ color:#7f8ea3; font-weight:600; }}
td.n {{ text-align:right; font-variant-numeric:tabular-nums; }}
td.p {{ font-family:"Consolas", monospace; font-size:12px; word-break:break-all; }}
.legend {{ color:#8fa3b8; font-size:12px; margin:0 0 8px; }}
.sw {{ display:inline-block; width:10px; height:10px; border-radius:2px; margin:0 4px 0 14px; }}
.sw.new {{ background:#3d7ea6; }}
.sw.rep {{ background:#d08a3e; }}
table.fixed {{ table-layout:fixed; }}
.frow {{ display:grid; grid-template-columns:260px 1fr 90px; gap:10px; align-items:center;
         margin:4px 0; }}
.fname {{ font-family:"Consolas", monospace; font-size:12px; color:#c9d4e2; }}
.fbar {{ background:#1a212b; height:10px; border-radius:5px; overflow:hidden; }}
.fbar span {{ display:block; height:100%; background:#d08a3e; }}
.fval {{ text-align:right; font-variant-numeric:tabular-nums; color:#9fb3c8; }}
.foot {{ margin-top:26px; color:#5f7188; font-size:12px; }}
.bad {{ color:#d08a3e; }}
</style></head><body>
<div class="wrap" id="top">
<h1>What later archives replace - {esc(label)}</h1>
<div class="sub">{esc(filters)} &middot; generated {esc(generated)}</div>
<div class="cards">{card_html}</div>
{toc_html}

<h2>Per archive: new vs replaced content</h2>
<div class="legend"><span class="sw new"></span> new bytes
<span class="sw rep"></span> replaced bytes</div>
{bars}

<h2>Patch impact: replaced bytes only</h2>
{_ow_svg_bars(rows, only_replaced=True)}

<h2>Live files after each archive</h2>
{live}

<h2>Where the churn is (replaced bytes by folder)</h2>
{folder_html or "<div class='sub'>no replaced bytes</div>"}

<h2>Most overwritten files</h2>
<table class="fixed"><colgroup><col style="width:46%"><col style="width:9%">
<col style="width:19%"><col style="width:13%"><col style="width:13%"></colgroup>
<tr><th>path</th><th class="n">versions</th><th>first → last</th>
<th class="n">total bytes</th><th class="n">final size</th></tr>
{top_html or "<tr><td colspan=5>none</td></tr>"}</table>

{trace_html}

{f'''<details id="focus"><summary><span class="aname">Focus: {esc(focus_name)}</span>
<span class="asub">{len(focus_rows):,} replaced · {len(focus_deletes):,} deleted</span></summary>
<table class="fixed"><colgroup><col style="width:44%"><col style="width:20%">
<col style="width:12%"><col style="width:12%"><col style="width:12%"></colgroup>
<tr><th>path</th><th>previous archive</th><th class="n">old bytes</th>
<th class="n">new bytes</th><th class="n">delta</th></tr>{focus_html or '<tr><td colspan=5>nothing replaced</td></tr>'}</table>
<h4>deleted by this archive</h4>
<table class="fixed"><colgroup><col style="width:85%"><col style="width:15%"></colgroup>
<tr><th>path</th><th class="n">bytes</th></tr>{del_html or '<tr><td colspan=2>none</td></tr>'}</table>
</details>'''
if focus_name else ''}

<h2>Archive detail</h2>
<div class="sub">click an archive to expand it; everything is in the file, nothing is cut.</div>
<div class="tools"><button onclick="for (const d of document.querySelectorAll('details')) d.open = true">expand all</button>
<button onclick="for (const d of document.querySelectorAll('details')) d.open = false">collapse all</button></div>
{detail_html or "<div class='sub'>no replacements in this selection</div>"}

</div>
<div class="foot">ano-rda-extract &middot; every number comes from the archives' own file tables.</div>
<a class="totop" href="#top" title="back to the top">top</a>
<div id="overlay" class="overlay">
  <div class="modal">
    <button class="close" title="close"
            onclick="document.getElementById('overlay').classList.remove('show')">&times;</button>
    <div id="modal-body"></div>
  </div>
</div>
<script>
function enhanceModal(body) {{
  const table = body.querySelector("table");
  if (!table) return;
  const bar = document.createElement("div");
  bar.className = "mbar";
  const input = document.createElement("input");
  input.type = "search";
  input.placeholder = "filter paths, archives, sizes...";
  input.className = "mfilter";
  const count = document.createElement("span");
  count.className = "mcount";
  const csv = document.createElement("button");
  csv.type = "button";
  csv.className = "mcsv";
  csv.textContent = "download CSV";
  bar.appendChild(input);
  bar.appendChild(count);
  bar.appendChild(csv);
  body.insertBefore(bar, table);
  const rows = Array.from(table.querySelectorAll("tr")).slice(1);
  function apply() {{
    const query = input.value.trim().toLowerCase();
    let shown = 0;
    for (const row of rows) {{
      const ok = !query || row.textContent.toLowerCase().indexOf(query) !== -1;
      row.style.display = ok ? "" : "none";
      if (ok) shown += 1;
    }}
    count.textContent = shown.toLocaleString() + " / " + rows.length.toLocaleString() + " rows";
  }}
  input.addEventListener("input", apply);
  apply();
  csv.addEventListener("click", function () {{
    const lines = [];
    for (const row of table.querySelectorAll("tr")) {{
      const cells = Array.from(row.children).map(function (cell) {{
        return '"' + cell.textContent.replace(/"/g, '""').trim() + '"';
      }});
      lines.push(cells.join(","));
    }}
    const blob = new Blob([lines.join(String.fromCharCode(13, 10))], {{ type: "text/csv" }});
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = "archive-changes.csv";
    link.click();
    setTimeout(function () {{ URL.revokeObjectURL(link.href); }}, 1000);
  }});
}}

function showModal(details) {{
  const overlay = document.getElementById("overlay");
  const body = document.getElementById("modal-body");
  const name = details.querySelector("summary .aname");
  const sub = details.querySelector("summary .asub");
  body.innerHTML = "";
  const heading = document.createElement("h3");
  heading.textContent = (name ? name.textContent.trim() : "archive")
    + (sub ? "  \u2014  " + sub.textContent.trim() : "");
  body.appendChild(heading);
  for (const child of Array.from(details.children)) {{
    if (child.tagName === "SUMMARY") continue;
    body.appendChild(child.cloneNode(true));
  }}
  enhanceModal(body);
  overlay.classList.add("show");
}}
document.addEventListener("click", function (event) {{
  const overlay = document.getElementById("overlay");
  if (event.target === overlay) {{
    overlay.classList.remove("show");
    return;
  }}
  const link = event.target.closest ? event.target.closest('a[href^="#"]') : null;
  if (!link) return;
  const href = link.getAttribute("href");
  if (!href || href === "#" || href === "#top") return;
  let el;
  try {{ el = document.querySelector(href); }} catch (err) {{ return; }}
  if (el && el.tagName === "DETAILS") {{
    event.preventDefault();
    showModal(el);
    try {{ history.replaceState(null, "", href); }} catch (err) {{}}
  }}
}});
document.addEventListener("keydown", function (event) {{
  if (event.key === "Escape") document.getElementById("overlay").classList.remove("show");
}});
addEventListener("hashchange", function () {{ revealHash(); }});
function revealHash() {{
  const hash = location.hash;
  if (!hash || hash.length < 2) return;
  let el;
  try {{ el = document.querySelector(hash); }} catch (err) {{ return; }}
  if (el && el.tagName === "DETAILS") showModal(el);
}}
addEventListener("load", function () {{ revealHash(); }});
</script>
</body></html>
"""



TEXT_SUFFIXES = {".xml", ".json", ".txt", ".ini", ".cfg", ".csv", ".yaml", ".yml",
                 ".lua", ".py", ".md", ".html", ".js", ".css", ".tsv", ".log"}


def _looks_text(data: bytes) -> bool:
    if not data:
        return True
    sample = data[:4096]
    if b"\x00" in sample:
        return False
    try:
        sample.decode("utf-8")
    except UnicodeDecodeError:
        return False
    return True



IMAGE_SUFFIXES = {".dds", ".png", ".tga", ".bmp", ".jpg", ".jpeg",
                   ".tif", ".tiff", ".webp"}
# `_CTT` terrain height pages and .exr/.hdr need decoders this tool does not embed yet.
IMAGE_UNDECODED = {".ctt", ".exr", ".hdr"}
IMAGE_EXTENSIONS = IMAGE_SUFFIXES | IMAGE_UNDECODED


def _report_archive_entries(archive_name, by_name, readers, warn, purpose):
    if archive_name not in readers:
        ref = by_name.get(archive_name)
        if ref is None:
            readers[archive_name] = None
            warn(f"{purpose}: archive {archive_name} is missing from the load order")
        else:
            reader = None
            try:
                reader = Reader(path=ref.path, name=ref.name)
                archive = parse_rda(reader, ref.name)
            except Exception as exc:  # noqa: BLE001 - malformed layers should not abort a report
                if reader is not None:
                    try:
                        reader.close()
                    except OSError as close_exc:
                        warn(f"could not close archive {ref.name} after {purpose} "
                             f"parse failure: {close_exc}")
                readers[archive_name] = None
                warn(f"could not read archive {ref.name} ({ref.path}) for {purpose}: "
                     f"{type(exc).__name__}: {exc}")
            else:
                readers[archive_name] = (
                    reader, {entry.path.lower(): entry for entry in archive.entries.values()})
    pair = readers[archive_name]
    return pair if pair is not None else (None, None)


def _close_report_readers(readers, warn, purpose):
    for archive_name, pair in readers.items():
        if pair is None:
            continue
        try:
            pair[0].close()
        except OSError as exc:
            warn(f"could not close archive {archive_name} after {purpose}: {exc}")


def _write_text_report(path, text, description):
    try:
        with open(path, "w", encoding="utf-8", newline="") as fh:
            fh.write(text)
    except OSError as exc:
        raise ExtractError(f"cannot write {description} {path}: {exc}") from exc


def write_image_diffs(rows, detail, names, refs, path, focus_name, warn,
                      max_files=24, max_bytes=24_000_000, thumb=480):
    """Old-vs-new thumbnails for the image files a report replaced."""
    import base64
    import html as _html
    import io as _io
    try:
        from PIL import Image, ImageChops, ImageDraw, ImageFont
    except ImportError:
        warn("Pillow is not available; skipping visual diffs")
        return {"path": None, "files": 0, "detected": 0,
                "skipped_unsupported": 0, "skipped_large": 0}

    def esc(text):
        return _html.escape(str(text))

    readers = {}
    by_name = {ref.name: ref for ref in refs}

    def entries_for(archive_name):
        return _report_archive_entries(
            archive_name, by_name, readers, warn, "visual diff")

    import collections

    events = []
    by_ext = collections.Counter()
    added_images = deleted_images = 0
    for row in rows:
        if focus_name and row["name"] != focus_name:
            continue
        data = (detail or {}).get(row["index"], {})
        for item in data.get("replaced", []):
            suffix = ("." + item[0].rsplit(".", 1)[1].lower()) if "." in item[0] else ""
            if suffix in IMAGE_EXTENSIONS:
                events.append((row["name"], item, suffix))
                by_ext[suffix] += 1
        for item_path, _size in data.get("added", []):
            suffix = ("." + item_path.rsplit(".", 1)[1].lower()) if "." in item_path else ""
            if suffix in IMAGE_EXTENSIONS:
                added_images += 1
        for item_path, _size in data.get("deleted", []):
            suffix = ("." + item_path.rsplit(".", 1)[1].lower()) if "." in item_path else ""
            if suffix in IMAGE_EXTENSIONS:
                deleted_images += 1
    events.sort(key=lambda event: -event[1][2])

    undecoded = sum(count for suffix, count in by_ext.items() if suffix in IMAGE_UNDECODED)
    skipped_big = sum(1 for _, (_, _, old_size, new_size), suffix in events
                      if suffix in IMAGE_SUFFIXES
                      and (old_size > max_bytes or new_size > max_bytes))
    candidates = [(archive, item, suffix) for archive, item, suffix in events
                  if suffix in IMAGE_SUFFIXES
                  and item[2] <= max_bytes and item[3] <= max_bytes]

    try:
        cards = []
        decoded = skipped_binary = not_attempted = 0
        localized = whole_count = unchanged = 0
        for position, (new_archive, (vpath, prev_idx, old_size, new_size), suffix) in enumerate(candidates):
            if max_files and decoded >= max_files:
                not_attempted = len(candidates) - position
                break
            old_archive = names[prev_idx]
            new_reader, new_map = entries_for(new_archive)
            old_reader, old_map = entries_for(old_archive)
            if not new_reader or not old_reader:
                continue
            key = vpath.lower()
            new_entry = new_map.get(key)
            old_entry = old_map.get(key)
            if new_entry is None or old_entry is None:
                continue
            try:
                old_data = entry_bytes(old_reader, old_entry)
                new_data = entry_bytes(new_reader, new_entry)
            except Exception:  # noqa: BLE001
                skipped_binary += 1
                continue

            def decode(data):
                image = Image.open(_io.BytesIO(data))
                width, height = image.size
                if width * height > 40_000_000:
                    image.close()
                    raise ValueError(f"{width}x{height} is too large")
                image.load()
                image = image.convert("RGBA")
                image.thumbnail((thumb, thumb))
                return width, height, image

            def encode(image):
                buffer = _io.BytesIO()
                image.save(buffer, "PNG")
                return base64.b64encode(buffer.getvalue()).decode()

            old_im = None
            try:
                old_w, old_h, old_im = decode(old_data)
                new_w, new_h, new_im = decode(new_data)
            except Exception:  # noqa: BLE001 - unsupported DDS is normal
                if old_im is not None:
                    old_im.close()
                skipped_binary += 1
                continue

            if old_im.size != new_im.size:
                new_im = new_im.resize(old_im.size, Image.LANCZOS)
            width, height = old_im.size
            diff = ImageChops.difference(old_im, new_im)
            channels = diff.split()
            peak = channels[0]
            for channel in channels[1:]:
                peak = ImageChops.lighter(peak, channel)
            mask = peak.point(lambda value: 255 if value > 18 else 0)
            total = width * height
            changed = mask.histogram()[255]
            ratio = (changed / total) if total else 0.0

            cell = max(8, min(width, height) // 24)
            rows = (height + cell - 1) // cell
            cols = (width + cell - 1) // cell
            active = [[False] * cols for _ in range(rows)]
            for row in range(rows):
                for col in range(cols):
                    box = (col * cell, row * cell,
                           min(width, (col + 1) * cell), min(height, (row + 1) * cell))
                    block = mask.crop(box)
                    area = block.width * block.height
                    if area and block.histogram()[255] / area > 0.04:
                        active[row][col] = True

            boxes = []
            seen = [[False] * cols for _ in range(rows)]
            for row in range(rows):
                for col in range(cols):
                    if not active[row][col] or seen[row][col]:
                        continue
                    stack = [(row, col)]
                    seen[row][col] = True
                    cells = []
                    while stack:
                        rr, cc = stack.pop()
                        cells.append((rr, cc))
                        for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                            nr, nc = rr + dr, cc + dc
                            if (0 <= nr < rows and 0 <= nc < cols
                                    and active[nr][nc] and not seen[nr][nc]):
                                seen[nr][nc] = True
                                stack.append((nr, nc))
                    rs = [item[0] for item in cells]
                    cs = [item[1] for item in cells]
                    x0 = max(0, min(cs) * cell - 4)
                    y0 = max(0, min(rs) * cell - 4)
                    x1 = min(width - 1, (max(cs) + 1) * cell + 4)
                    y1 = min(height - 1, (max(rs) + 1) * cell + 4)
                    boxes.append((len(cells), x0, y0, x1, y1))
            boxes.sort(reverse=True)
            boxes = boxes[:8]

            whole = ratio > 0.6 or bool(
                boxes and (boxes[0][3] - boxes[0][1]) * (boxes[0][4] - boxes[0][2]) > 0.85 * width * height)
            if whole:
                boxes = []

            annotated = new_im.copy()
            dark = Image.eval(new_im.convert("RGB"), lambda value: value // 3).convert("RGBA")
            red = Image.new("RGBA", (width, height), (255, 64, 64, 0))
            red.putalpha(mask.point(lambda value: 190 if value else 0))
            heat = Image.alpha_composite(dark, red)

            draw_new = ImageDraw.Draw(annotated)
            draw_heat = ImageDraw.Draw(heat)
            try:
                font = ImageFont.load_default(size=max(11, min(width, height) // 22))
            except Exception:  # noqa: BLE001 - older Pillow
                font = ImageFont.load_default()
            for index, (_, x0, y0, x1, y1) in enumerate(boxes, 1):
                for draw in (draw_new, draw_heat):
                    draw.ellipse([x0, y0, x1, y1], outline=(255, 80, 80, 255), width=3)
                    draw.text((x0 + 4, y0 + 3), str(index), fill=(255, 255, 255, 255),
                              font=font, stroke_width=2, stroke_fill=(0, 0, 0, 255))
            if whole:
                for draw in (draw_new, draw_heat):
                    draw.rectangle([1, 1, width - 2, height - 2], outline=(255, 80, 80, 255), width=3)
                    draw.text((6, 6), "whole image changed", fill=(255, 255, 255, 255),
                              font=font, stroke_width=2, stroke_fill=(0, 0, 0, 255))

            stats = (f"{ratio * 100:.1f}% of pixels changed"
                     + (" · whole image" if whole else f" · {len(boxes)} region(s)"))
            new_caption = ("new · whole image changed (red outline)" if whole
                           else f"new · {len(boxes)} changed region(s) circled")
            if not whole and not boxes:
                new_caption = "new · no significant pixel change"

            delta = new_size - old_size
            group = 0 if boxes else (1 if whole else 2)
            if group == 0:
                localized += 1
            elif group == 1:
                whole_count += 1
            else:
                unchanged += 1
            cards.append((group, -old_size,
                f"<div class='tile'><div class='name'>{esc(vpath)}</div>"
                f"<div class='meta'>{esc(old_archive)} → {esc(new_archive)} · "
                f"{old_w}×{old_h} → {new_w}×{new_h} · "
                f"{old_size:,} → {new_size:,} B ({delta:+,}) · <b>{stats}</b></div>"
                f"<div class='pair'>"
                f"<figure><img src='data:image/png;base64,{encode(old_im)}' alt='old'>"
                f"<figcaption>old · {esc(old_archive)}</figcaption></figure>"
                f"<figure><img src='data:image/png;base64,{encode(annotated)}' alt='new'>"
                f"<figcaption>{esc(new_caption)}</figcaption></figure>"
                f"<figure><img src='data:image/png;base64,{encode(heat)}' alt='difference'>"
                f"<figcaption>difference (red = changed pixels)</figcaption></figure>"
                f"</div></div>"))
            decoded += 1
    finally:
        _close_report_readers(readers, warn, "visual diff")

    cards.sort(key=lambda item: (item[0], item[1]))
    tiles = [item[2] for item in cards]
    document = f"""<!DOCTYPE html><html><head><meta charset="utf-8">
<title>visual changes - Anno Asset Browser</title>
<style>
body {{ background:#0b0f14; color:#d7dee8; font:14px "Segoe UI", system-ui, sans-serif;
        margin:0; padding:28px; }}
.wrap {{ max-width:1240px; margin:0 auto; }}
h1 {{ font:600 22px "Segoe UI", sans-serif; margin:0 0 4px; }}
.sub {{ color:#7f8ea3; font-size:12px; margin:4px 0 14px; }}
.tile {{ background:#11151c; border:1px solid #1f2833; border-radius:10px;
         padding:12px 14px; margin-bottom:16px; }}
.name {{ font-family:"Consolas", monospace; font-size:12px; word-break:break-all; }}
.meta {{ color:#7f8ea3; font-size:12px; margin:2px 0 10px; }}
.pair {{ display:flex; gap:14px; flex-wrap:wrap; }}
figure {{ margin:0; flex:1 1 240px; }}
figure img {{ width:100%; max-width:380px; border:1px solid #253040; border-radius:8px;
              background:repeating-conic-gradient(#141a22 0% 25%, #0f141b 0% 50%) 50% / 18px 18px; }}
figcaption {{ color:#7f8ea3; font-size:11px; margin-top:4px; }}
a {{ color:#8fc7ff; }}
</style></head><body><div class="wrap">
<h1>Visual changes - textures</h1>
<div class="sub"><b>Replaced images in this scope:</b> {sum(by_ext.values()):,}
({", ".join(f"{suffix[1:]} {count:,}" for suffix, count in by_ext.most_common())})<br>
shown {decoded:,} · not attempted (--image-files limit) {not_attempted:,} ·
too large {skipped_big:,} · decode failed {skipped_binary:,} · not decodable {undecoded:,} (.ctt/.exr/.hdr)<br>
<b>Not rendered at all:</b> new images {added_images:,} and deleted images {deleted_images:,}
(this page compares replacements only).</div>
<div class="sub">old vs new for replaced, decodable images: localized changes first, then whole-image,
then unchanged (largest first within each) · red circles mark changed regions, the third panel is the
pixel difference</div>
{''.join(tiles) or "<div class='sub'>no image changes found in this selection</div>"}
<div class="sub">ano-rda-extract · thumbnails decoded from the archives; alpha is shown over a checkerboard.</div>
</div></body></html>"""
    _write_text_report(path, document, "image-diff report")
    return {"path": path, "files": decoded, "detected": len(events),
            "skipped_unsupported": skipped_binary, "skipped_large": skipped_big}


def write_content_diffs(rows, detail, names, refs, path, focus_name, warn,
                        max_files=40, max_bytes=1_000_000, max_lines=200):
    """Write an HTML file with unified diffs of the text files a report replaced."""
    import difflib
    import html as _html

    def esc(text):
        return _html.escape(str(text))

    readers = {}
    by_name = {ref.name: ref for ref in refs}

    def entries_for(archive_name):
        return _report_archive_entries(
            archive_name, by_name, readers, warn, "content diff")

    events = []
    for row in rows:
        if focus_name and row["name"] != focus_name:
            continue
        data = (detail or {}).get(row["index"], {})
        for item in data.get("replaced", []):
            events.append((row["name"], row["index"], item))
    events.sort(key=lambda event: -event[2][2])

    try:
        blocks = []
        diffed = skipped_binary = skipped_big = 0
        for new_archive, new_idx, (vpath, prev_idx, old_size, new_size) in events:
            if diffed >= max_files:
                break
            if old_size > max_bytes or new_size > max_bytes:
                skipped_big += 1
                continue
            old_archive = names[prev_idx]
            new_reader, new_map = entries_for(new_archive)
            old_reader, old_map = entries_for(old_archive)
            if not new_reader or not old_reader:
                continue
            key = vpath.lower()
            new_entry = new_map.get(key)
            old_entry = old_map.get(key)
            if new_entry is None or old_entry is None:
                continue
            try:
                new_data = entry_bytes(new_reader, new_entry)
                old_data = entry_bytes(old_reader, old_entry)
            except Exception as exc:  # noqa: BLE001 - a broken layer should not kill the report
                warn(f"could not read {vpath} for a diff: {exc}")
                continue
            suffix = ("." + vpath.rsplit(".", 1)[1].lower()) if "." in vpath else ""
            if suffix not in TEXT_SUFFIXES and not (_looks_text(old_data) and _looks_text(new_data)):
                skipped_binary += 1
                continue
            old_text = old_data.decode("utf-8", "replace").splitlines(keepends=True)
            new_text = new_data.decode("utf-8", "replace").splitlines(keepends=True)
            diff = list(difflib.unified_diff(old_text, new_text, fromfile=old_archive,
                                             tofile=new_archive, n=2))
            if not diff:
                continue
            cut = False
            if len(diff) > max_lines:
                diff = diff[:max_lines]
                cut = True
            diffed += 1
            adds = sum(1 for line in diff if line.startswith("+") and not line.startswith("+++"))
            dels = sum(1 for line in diff if line.startswith("-") and not line.startswith("---"))

            def diff_html(lines):
                out = []
                for line in lines:
                    text = line.replace("\r\n", "\n").replace("\n", "")
                    if text.startswith("+++") or text.startswith("---"):
                        cls = "hdr"
                    elif text.startswith("@@"):
                        cls = "hunk"
                    elif text.startswith("+"):
                        cls = "add"
                    elif text.startswith("-"):
                        cls = "del"
                    else:
                        cls = "ctx"
                    out.append(f"<span class='dl {cls}'>{esc(text) or ' '}</span>")
                return "".join(out)

            body = diff_html(diff)
            note = "<div class='cut'>… diff truncated (--diff-lines)</div>" if cut else ""
            blocks.append(f"<details><summary>{esc(vpath)} <span class='meta'>{esc(old_archive)} → "
                          f"{esc(new_archive)} · {old_size:,} → {new_size:,} B · "
                          f"<span class='plus'>+{adds:,}</span> "
                          f"<span class='minus'>−{dels:,}</span></span></summary>"
                          f"<pre>{body}</pre>{note}</details>")
    finally:
        _close_report_readers(readers, warn, "content diff")

    html = ["""<!DOCTYPE html><html><head><meta charset="utf-8">
<title>content changes - Anno Asset Browser</title>
<style>
body {{ background:#0b0f14; color:#d7dee8; font:14px "Segoe UI", system-ui, sans-serif;
        margin:0; padding:28px; }}
.wrap {{ max-width:1240px; margin:0 auto; }}
h1 {{ font:600 22px "Segoe UI", sans-serif; margin:0 0 4px; }}
.sub {{ color:#7f8ea3; font-size:12px; margin:4px 0 14px; }}
details {{ border-top:1px solid #1c2430; padding:8px 0; }}
summary {{ cursor:pointer; font-family:"Consolas", monospace; font-size:13px; }}
.meta {{ color:#7f8ea3; font-size:12px; }}
.plus {{ color:#7ee787; }}
.minus {{ color:#ff7b72; }}
pre {{ background:#0d1117; border:1px solid #1f2833; border-radius:8px; padding:12px;
       overflow:auto; font:12px "Consolas", monospace; line-height:1.45; }}
pre .dl {{ display:block; white-space:pre; padding:0 8px; margin:0 -8px; }}
pre .add {{ color:#7ee787; background:rgba(63,185,80,.13); }}
pre .del {{ color:#ff7b72; background:rgba(248,81,73,.13); }}
pre .hunk {{ color:#79c0ff; }}
pre .hdr {{ color:#d2a8ff; font-weight:600; }}
pre .ctx {{ color:#9fb3c8; }}
.cut {{ color:#d9a441; font-size:12px; }}
a {{ color:#8fc7ff; }}
</style></head><body><div class="wrap">
<h1>Content changes - text files</h1>
<div class="sub">green = added, red = removed, blue = hunk header ·
unified diffs of replaced text files, largest first ·
detected {detected} · diffed {diffed} · skipped binary {binary} · skipped large {big}</div>
{blocks}
<div class="sub">ano-rda-extract · generated from the archives; binary formats are listed in the main report only.</div>
</div></body></html>"""]

    detected = len(events)
    document = html[0].format(
        detected=f"{detected:,}", diffed=f"{diffed:,}", binary=f"{skipped_binary:,}",
        big=f"{skipped_big:,}",
        blocks="\n".join(blocks) or "<div class='sub'>no text differences found</div>",
    )
    _write_text_report(path, document, "content-diff report")
    return {"path": path, "files": diffed, "detected": detected,
            "binary": skipped_binary, "large": skipped_big}


def cmd_overwrites(args, install, warn):
    sel = _selection(args)
    colors = Palette(getattr(args, "color", "auto"))
    refs = load_order(install, args.order, warn)
    names = [ref.name for ref in refs]
    report = {i for i, ref in enumerate(refs) if sel.wants_archive(ref.name)}
    if not report:
        raise ExtractError("no archives selected by the filters")
    scan = [(i, ref) for i, ref in enumerate(refs)]
    if not (args.focus or args.trace):
        scan = [(i, ref) for i, ref in enumerate(refs) if i in report]
    elif args.archives or args.skip_archives:
        warn("--focus/--trace replay the full load order; archive filters scope the report")

    focus_idx = None
    focus_name = None
    if args.focus:
        if args.focus.lower() in ("latest", "newest"):
            candidates = [i for i, _ in enumerate(refs) if i in report]
            if not candidates:
                raise ExtractError("no archives in the report scope")
            def latest_rank(i):
                stem = refs[i].name.lower()
                if stem.endswith(".rda"):
                    stem = stem[:-4]
                if stem.startswith("zz_patchfiles"):
                    tier = 3
                elif re.fullmatch(r"data\d+", stem):
                    tier = 2
                else:
                    tier = 1
                return (tier, i)
            focus_idx = max(candidates, key=latest_rank)
            focus_ref = refs[focus_idx]
        else:
            hits = [(i, ref) for i, ref in enumerate(refs)
                    if i in report and _archive_matches(args.focus, ref.name)]
            if not hits:
                raise ExtractError(f"no archive in the report scope matches {args.focus!r}")
            focus_idx, focus_ref = hits[0]
        focus_name = focus_ref.name

    if not args.quiet and not args.json:
        line = f"scanning {len(scan)} archive(s) for {GAME_LABELS[install.game]}"
        if len(report) != len(scan):
            line += f"; report covers {len(report)}"
        print(colors.bold(line))

    trace_key = args.trace.replace("\\", "/").strip("/").lower() if args.trace else None
    trace = []
    rows = []
    last = {}
    first = {}
    counts = {}
    totals_by_path = {}
    detail = {}
    live = 0
    folder_churn = {}
    for position, (gi, ref) in enumerate(scan, 1):
        if not args.quiet and not args.json and sys.stdout.isatty():
            sys.stdout.write(f"\r  scanning {position}/{len(scan)} {ref.name:<28}")
            sys.stdout.flush()
        in_report = gi in report
        try:
            with Reader(path=ref.path, name=ref.name) as reader:
                arch = parse_rda(reader, ref.name)
        except ExtractError as exc:
            warn(f"{ref.name}: {exc}")
            continue
        row = {"index": gi, "name": ref.name, "new": 0, "replaced": 0, "reborn": 0,
               "deleted": 0, "new_bytes": 0, "replaced_bytes": 0, "incoming_bytes": 0,
               "deleted_bytes": 0, "live_after": 0}
        if in_report:
            detail[gi] = {"replaced": [], "deleted": [], "added": []}
        for key, entry in arch.entries.items():
            if not sel.wants(entry.path, entry.raw_size, entry.mtime):
                continue
            prev = last.get(key)
            if prev is None:
                row["new"] += 1
                row["new_bytes"] += entry.raw_size
                live += 1
                first.setdefault(key, gi)
                if in_report:
                    suffix = ("." + entry.path.rsplit(".", 1)[1].lower()
                              if "." in entry.path else "")
                    if suffix in IMAGE_EXTENSIONS:
                        detail[gi]["added"].append((entry.path, entry.raw_size))
            elif prev[0] == "live":
                row["replaced"] += 1
                row["replaced_bytes"] += prev[1]
                row["incoming_bytes"] += entry.raw_size
                if in_report:
                    folder = "/".join(entry.path.split("/")[:2])
                    folder_churn[folder] = folder_churn.get(folder, 0) + prev[1]
                    detail[gi]["replaced"].append(
                        (entry.path, prev[2], prev[1], entry.raw_size))
            else:
                row["reborn"] += 1
                row["new_bytes"] += entry.raw_size
                live += 1
                if in_report:
                    suffix = ("." + entry.path.rsplit(".", 1)[1].lower()
                              if "." in entry.path else "")
                    if suffix in IMAGE_EXTENSIONS:
                        detail[gi]["added"].append((entry.path, entry.raw_size))
            last[key] = ("live", entry.raw_size, gi, entry.path)
            counts[key] = counts.get(key, 0) + 1
            totals_by_path[key] = totals_by_path.get(key, 0) + entry.raw_size
            if trace_key is not None and key == trace_key:
                trace.append((gi, "live", entry.raw_size, entry.mtime))
        for path in arch.tombstones:
            if not sel.wants(path):
                continue
            key = path.lower()
            prev = last.get(key)
            if prev is None or prev[0] != "live":
                continue
            row["deleted"] += 1
            row["deleted_bytes"] += prev[1]
            live -= 1
            if in_report:
                detail[gi]["deleted"].append((prev[3], prev[1]))
            if trace_key is not None and key == trace_key:
                trace.append((gi, "deleted", prev[1], 0))
            last[key] = ("deleted", prev[1], gi, prev[3])
        row["live_after"] = live
        if in_report:
            rows.append(row)
        del arch

    if not args.quiet and not args.json and sys.stdout.isatty():
        sys.stdout.write("\r" + " " * 64 + "\r")
    totals = {
        "final_files": sum(1 for state in last.values()
                           if state[0] == "live" and state[2] in report),
        "new": sum(r["new"] for r in rows),
        "replaced": sum(r["replaced"] for r in rows),
        "deleted": sum(r["deleted"] for r in rows),
        "new_bytes": sum(r["new_bytes"] for r in rows),
        "replaced_bytes": sum(r["replaced_bytes"] for r in rows),
        "deleted_bytes": sum(r["deleted_bytes"] for r in rows),
        "overwritten": set(),
    }
    overwritten = [(key, count) for key, count in counts.items() if count > 1]
    totals["overwritten"] = {key for key, _ in overwritten}
    top_keys = sorted((key for key, _ in overwritten if last[key][2] in report),
                      key=lambda key: (-counts[key], -last[key][1]))[:max(1, args.top)]
    top_files = [(key, counts[key], first.get(key, last[key][2]), last[key][2],
                  last[key][1], totals_by_path.get(key, 0), last[key][3])
                 for key in top_keys]
    folders = sorted(folder_churn.items(), key=lambda kv: -kv[1])[:max(1, args.top)]
    focus_rows = list(detail.get(focus_idx, {}).get("replaced", [])) if focus_idx is not None else []
    focus_deletes = list(detail.get(focus_idx, {}).get("deleted", [])) if focus_idx is not None else []
    focus_rows.sort(key=lambda row: -row[2])

    summary = {
        "game": install.game,
        "filters": sel.describe(),
        "archives": len(rows),
        "scanned_archives": len(scan),
        "final_files": totals["final_files"],
        "replaced_files": len(overwritten),
        "replace_events": totals["replaced"],
        "replaced_bytes": totals["replaced_bytes"],
        "deleted_events": totals["deleted"],
        "focus": focus_name,
        "focus_replaced": len(focus_rows),
        "focus_deleted": len(focus_deletes),
        "trace": args.trace,
        "trace_layers": len(trace),
        "trace_events": [{"archive": names[gi], "state": state, "bytes": size,
                          "mtime": mtime} for gi, state, size, mtime in trace],
        "focus_examples": [{"path": path, "previous_archive": names[pi],
                            "old_bytes": old, "new_bytes": new}
                           for path, pi, old, new in focus_rows[:50]],
        "csv": None,
        "per_archive": rows,
        "top_folders": [{"folder": name, "bytes": size} for name, size in folders],
        "top_files": [{"path": last[key][3], "versions": counts[key],
                       "final_size": last[key][1],
                       "total_bytes": totals_by_path.get(key, 0)} for key in top_keys],
    }

    csv_path = None
    if args.csv is not None:
        import csv as _csv
        csv_path = os.path.abspath(args.csv or f"overwrites-{install.game}.csv")
        csv_path = ensure_output_outside_install(
            csv_path, install.root, "overwrite CSV report")
        try:
            with open(csv_path, "w", encoding="utf-8", newline="") as fh:
                writer = _csv.writer(fh)
                writer.writerow(["kind", "archive", "path", "previous_archive",
                                 "old_bytes", "new_bytes", "delta"])
                for row in rows:
                    events = detail.get(row["index"], {})
                    for path, prev_idx, old, new in events.get("replaced", []):
                        writer.writerow(["replaced", row["name"], path, names[prev_idx],
                                         old, new, new - old])
                    for path, size in events.get("deleted", []):
                        writer.writerow(["deleted", row["name"], path, "", size, "", ""])
        except OSError as exc:
            raise ExtractError(f"cannot write overwrite CSV report {csv_path}: {exc}") from exc
        summary["csv"] = csv_path

    diff_path = None
    diff_info = None
    if args.content_diffs:
        base = os.path.splitext(os.path.abspath(args.html or
                                                f"overwrites-{install.game}.html"))[0]
        diff_path = base + "-diffs.html"
        diff_path = ensure_output_outside_install(
            diff_path, install.root, "content-diff report")
        diff_info = write_content_diffs(rows, detail, names, refs, diff_path, focus_name, warn,
                                        max_files=max(1, args.diff_files),
                                        max_bytes=max(1000, args.diff_max),
                                        max_lines=max(20, args.diff_lines))
        summary["content_diffs"] = diff_info

    image_path = None
    image_info = None
    if args.visual_diffs:
        base = os.path.splitext(os.path.abspath(args.html or
                                                f"overwrites-{install.game}.html"))[0]
        image_path = base + "-images.html"
        image_path = ensure_output_outside_install(
            image_path, install.root, "image-diff report")
        image_info = write_image_diffs(rows, detail, names, refs, image_path, focus_name, warn,
                                       max_files=max(0, args.image_files),
                                       max_bytes=max(1_000_000, args.image_max))
        summary["image_diffs"] = image_info

    html_path = None
    if not args.no_html:
        html_path = os.path.abspath(args.html or f"overwrites-{install.game}.html")
        html_path = ensure_output_outside_install(
            html_path, install.root, "overwrite HTML report")
        generated = time.strftime("%Y-%m-%d %H:%M")
        html = _ow_html(install.game, GAME_LABELS[install.game], rows, totals, folders,
                        top_files, names, focus_name, focus_rows, focus_deletes,
                        sel.describe(), generated, detail=detail, trace=trace,
                        trace_key=trace_key, has_csv=bool(csv_path),
                        html_limit=args.html_limit,
                        diff_href=(os.path.basename(diff_path)
                                   if diff_info and diff_info["files"] else None),
                        diff_files=(diff_info["files"] if diff_info else 0),
                        image_href=(os.path.basename(image_path)
                                    if image_info and image_info["files"] else None),
                        image_files=(image_info["files"] if image_info else 0))
        _write_text_report(html_path, html, "overwrite HTML report")
        summary["html"] = html_path
        summary["html_bytes"] = os.path.getsize(html_path)

    if args.json:
        print(json.dumps(summary, indent=2))
        if args.open and html_path:
            _open_path(html_path)
        return 0

    print()
    print(colors.bold(f"what later archives replace - {GAME_LABELS[install.game]}"))
    print(f"  {sel.describe()}   ·   {len(rows)} archives   ·   "
          f"{human_count(totals['final_files'])} final files")
    print()
    peak = max((r["replaced_bytes"] for r in rows), default=0)
    body = []
    for row in rows:
        body.append([row["name"], human_count(row["new"]), human_count(row["replaced"]),
                     human_count(row["deleted"]), human(row["replaced_bytes"]),
                     _ow_bar(row["replaced_bytes"], peak)])
    print(_table(["archive", "new files", "replaced files", "deleted files",
                  "replaced bytes", "share"], body,
                 ["<", ">", ">", ">", ">", "<"], header_color=colors.bold))
    print(f"  {human_count(totals['replaced'])} replacement events, "
          f"{human(totals['replaced_bytes'])} of earlier files replaced, "
          f"{human_count(totals['deleted'])} deletions "
          f"({human(totals['deleted_bytes'])} removed)")
    print()
    print(colors.bold("  top folders by replaced bytes"))
    for name, size in folders[:min(len(folders), args.top)]:
        print(f"    {human(size):>12}  {name}")
    print()
    print(colors.bold("  most overwritten files"))
    for key in top_keys[:min(len(top_keys), args.top)]:
        print(f"    {counts[key]:>3} versions  {human(totals_by_path[key]):>10} total  "
              f"{human(last[key][1]):>10} final  {last[key][3]}")
    if focus_name:
        print()
        print(colors.bold(f"  focus {focus_name}: {human_count(len(focus_rows))} replaced, "
                          f"{human_count(len(focus_deletes))} deleted"))
        for path, prev_idx, old_size, new_size in focus_rows[:min(len(focus_rows), args.top)]:
            print(f"    {human(old_size):>10} -> {human(new_size):<10} "
                  f"from {names[prev_idx]:<24} {path}")
    if trace_key is not None:
        print()
        print(colors.bold(f"  trace {args.trace}"))
        if not trace:
            print("    not found in the selected archives")
        for gi, state, size, mtime in trace:
            stamp = (time.strftime("%Y-%m-%d %H:%M", time.gmtime(mtime)) if mtime else "-")
            style = colors.green if state == "live" else colors.red
            print(f"    {names[gi]:<27} {style(state):<8} {human(size):>10}  {stamp}")
    if diff_path:
        print()
        print(f"  diffs   {diff_path}  ({human_count(diff_info['files'])} text files)")
    if image_path:
        print()
        print(f"  images  {image_path}  ({human_count(image_info['files'])} thumbnails)")
    if csv_path:
        print()
        print(f"  csv     {csv_path}")
    if html_path:
        print()
        print(f"  report  {html_path}  ({human(os.path.getsize(html_path))})")
        if os.path.getsize(html_path) > 15 * 1024 * 1024:
            print("  note: everything is expanded; --html-limit N caps rows per table")
    if args.open and html_path:
        _open_path(html_path)
    return 0


def _texconv_batches(paths, command_prefix, max_files=12, max_chars=24_000):
    """Split texconv inputs by both process count and CreateProcess command length."""
    import subprocess
    batches = []
    oversized = []
    current = []
    for path in paths:
        candidate = [*current, path]
        command_chars = len(subprocess.list2cmdline([*command_prefix, *candidate]))
        if current and (len(candidate) > max_files or command_chars > max_chars):
            batches.append(current)
            current = []
            candidate = [path]
            command_chars = len(subprocess.list2cmdline([*command_prefix, path]))
        if command_chars > max_chars:
            oversized.append(path)
            continue
        current.append(path)
    if current:
        batches.append(current)
    return batches, oversized


def convert_dds_tree(root, fmt, alpha="none", delete=False, texconv="", quiet=False,
                     workers=4, paths=None):
    """Convert DDS files in bounded per-folder batches and parallel texconv workers.

    *paths*: the .dds files to convert (an extraction passes the ones it selected,
    so textures and .dds left by earlier runs are untouched); None walks *root*.
    """
    import subprocess
    texconv = find_texconv(texconv)
    if not texconv:
        raise ExtractError("texconv is required for --convert-to; put it in tools/ or pass --texconv")
    if paths is not None:
        files = sorted({path for path in paths if os.path.isfile(path)})
    else:
        files = []
        for base, _dirs, names in os.walk(root):
            for name in names:
                if name.lower().endswith(".dds"):
                    files.append(os.path.join(base, name))
    if not files:
        return 0
    flags = ["-nologo", "-y", "--ignore-mips", "-ft", fmt]
    if fmt.lower() in {"png", "jpg", "jpeg", "bmp", "tga"}:
        flags += ["-f", "R8G8B8A8_UNORM"]
    if alpha == "separate":
        flags.append("-sepalpha")
    elif alpha == "premultiply":
        flags.append("-pmalpha")
    converted = 0
    failures = []
    failed_batches = 0
    batch_count = 0
    file_slots = 0
    by_dir = {}
    for path in files:
        by_dir.setdefault(os.path.dirname(path), []).append(path)
    creation = no_window_flags()
    tasks = []
    for folder, paths in by_dir.items():
        prefix = [texconv, *flags, "-o", folder]
        batches, oversized = _texconv_batches(
            paths, prefix, max_chars=24_000 if os.name == "nt" else 128_000)
        batch_count += len(batches)
        file_slots += sum(len(batch) for batch in batches)
        failures.extend((path, "command line exceeds safe length") for path in oversized)
        tasks.extend((prefix, batch) for batch in batches)

    def run_batch(item):
        prefix, batch = item
        try:
            result = subprocess.run(
                [*prefix, *batch], capture_output=True, text=True, errors="replace", timeout=300,
                creationflags=creation)
            output = (result.stderr or result.stdout or "").strip().replace("\n", " ")[:1000]
            return batch, result.returncode, output, ""
        except (OSError, subprocess.SubprocessError) as exc:
            return batch, -1, "", f"{type(exc).__name__}: {exc}"

    if tasks:
        from concurrent.futures import ThreadPoolExecutor, as_completed

        worker_count = max(1, min(int(workers or 1), len(tasks)))
        with ThreadPoolExecutor(max_workers=worker_count) as pool:
            futures = {pool.submit(run_batch, task): task for task in tasks}
            for future in as_completed(futures):
                batch, returncode, output, error = future.result()
                if error:
                    failed_batches += 1
                    failures.extend((path, error) for path in batch)
                    continue
                if returncode != 0:
                    failed_batches += 1
                for path in batch:
                    target = os.path.splitext(path)[0] + "." + fmt
                    if os.path.isfile(target):
                        converted += 1
                        if delete:
                            try:
                                os.remove(path)
                            except OSError as exc:
                                failures.append((path, f"converted; source delete failed: {exc}"))
                    else:
                        reason = (output[:240] if output else
                                  f"texconv exit {returncode}; output missing")
                        failures.append((path, reason))
    if not quiet:
        print(f"converted {converted:,} DDS -> {fmt} "
              f"({file_slots:,} file slots, {batch_count:,} batch(es), "
              f"{max(1, min(int(workers or 1), max(1, batch_count)))} worker(s))")
    if failed_batches and not failures:
        print(f"warning: texconv returned nonzero for {failed_batches:,} batch(es), "
              "but every expected output file exists.", file=sys.stderr)
    if failures:
        if not quiet:
            print(f"{len(failures):,} DDS conversion/file operations failed "
                  f"in {failed_batches:,} batch(es); examples:")
            for path, reason in failures[:10]:
                print(f"  {path}: {reason}")
        examples = "; ".join(f"{path}: {reason}" for path, reason in failures[:3])
        raise ExtractError(
            f"{len(failures):,} DDS conversion/file operation(s) failed; "
            f"{converted:,} converted, {failed_batches:,} texconv batch failure(s). "
            f"Examples: {examples}")
    return converted


def _find_filedb_reader(value):
    """Resolve 'auto', $FILEDB_READER, tools/, PATH, or an explicit FileDBReader path."""
    import glob
    if not value:
        value = os.environ.get("FILEDB_READER", "")
    if value and value.lower() != "auto":
        return os.path.abspath(value) if os.path.isfile(value) else None
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    for folder in (os.path.join(root, "tools", "bin"),
                   os.path.join(root, "tools")):
        tools_local = os.path.join(folder, "FileDBReader.exe")
        if os.path.isfile(tools_local):
            return os.path.abspath(tools_local)
    patterns = [
        os.path.join(os.path.expanduser("~"), ".vscode", "extensions", "*",
                     "external", "FileDBReader", "FileDBReader.exe"),
        os.path.join(os.path.expanduser("~"), ".vscode", "extensions", "*",
                     "external", "FileDBReader", "FileDBReader"),
    ]
    for pattern in patterns:
        matches = sorted(glob.glob(pattern))
        if matches:
            return matches[-1]
    return shutil.which("FileDBReader") or shutil.which("FileDBReader.exe") or None


def _open_path(path):
    try:
        if os.name == "nt":
            os.startfile(path)          # noqa: S606 - deliberate
            return
        import subprocess
        opener = shutil.which("xdg-open") or shutil.which("open")
        if not opener:
            print(f"open {path} yourself")
            return
        subprocess.Popen([opener, path], stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL)
    except OSError:
        print(f"open {path} yourself")


def cmd_sizes(args, install, warn):
    """Folder sizes and largest files of the merged game view."""
    sel = _selection(args)
    colors = Palette(args.color)
    refs = [r for r in load_order(install, args.order, warn) if sel.wants_archive(r.name)]
    if not refs:
        raise ExtractError("no archives selected by the filters")

    def load(ref):
        with Reader(path=ref.path, name=ref.name) as reader:
            return parse_rda(reader, ref.name)

    progress_callback = None
    if not args.json and sys.stdout.isatty():
        def show_progress(position, total, name):
            sys.stdout.write(f"\r  scanning {position}/{total} {name:<28}")
            sys.stdout.flush()
        progress_callback = show_progress

    winner, _, _ = merged_view(refs, load, progress_callback)
    if progress_callback is not None:
        sys.stdout.write("\r" + " " * 64 + "\r")
    depth = max(1, args.depth)
    strip = getattr(args, "strip_prefix", None)
    folders = {}
    files = []
    total = 0
    count = 0
    for key, (archive, entry) in winner.items():
        if not sel.wants(entry.path, entry.raw_size, entry.mtime):
            continue
        rel = strip_virtual(entry.path, strip) if strip else entry.path
        parts = rel.split("/")
        prefix = ("/".join(parts[:depth]) if len(parts) > depth
                  else ("/".join(parts[:-1]) or "(root)"))
        record = folders.setdefault(prefix, [0, 0])
        record[0] += 1
        record[1] += entry.raw_size
        total += entry.raw_size
        count += 1
        files.append((entry.raw_size, rel))
    files.sort(reverse=True)
    ordered = sorted(folders.items(), key=lambda item: -item[1][1])
    shown = ordered if not args.top else ordered[:args.top]
    largest = files[:max(1, args.top)]

    summary = {
        "game": install.game,
        "filters": sel.describe(),
        "depth": depth,
        "files": count,
        "bytes": total,
        "folders": [{"folder": name, "files": n, "bytes": size} for name, (n, size) in ordered],
        "largest": [{"path": rel, "bytes": size} for size, rel in largest],
    }
    if args.json:
        print(json.dumps(summary, indent=2))
        return 0

    print(colors.bold(f"sizes for {GAME_LABELS[install.game]}   [{sel.describe()}]"))
    print(f"  {human_count(count)} files, {human(total)} across {human_count(len(ordered))} folders "
          f"at depth {depth}")
    print()
    peak = ordered[0][1][1] if ordered else 1
    body = []
    for name, (n, size) in shown:
        share = 100.0 * size / total if total else 0.0
        body.append([name, human_count(n), human(size), f"{share:4.1f}%",
                     _ow_bar(size, peak)])
    print(_table(["folder", "files", "size", "share", ""], body,
                 ["<", ">", ">", ">", "<"], header_color=colors.bold))
    if args.top and len(ordered) > args.top:
        print(f"  … {human_count(len(ordered) - args.top)} more folders (--top 0 for all)")
    print()
    print(colors.bold("  largest files"))
    for size, rel in largest:
        print(f"    {human(size):>10}  {rel}")
    return 0


# ---------------------------------------------------------------- CLI

EPILOG = """\
examples
  # the real load order, straight from maindata\\file_h.db -> ArchiveFiles
  anno_rda_extract.py order --game 117 --counts

  # everything, in load order
  anno_rda_extract.py --game 117 --out .\\Anno117

  # named presets instead of hand-written filters
  anno_rda_extract.py profiles --game 117 --estimate
  anno_rda_extract.py --game 117 --out .\\Anno117 --profile blender
  anno_rda_extract.py --game 117 --out .\\Anno117 --profile models --profile textures

  # only what the patches changed, at the final content
  anno_rda_extract.py --game 117 --out .\\Anno117 --changed-only --dry-run
  anno_rda_extract.py --game 117 --out .\\Anno117 --changed-by "zz_patchfiles_301"

  # every archive side by side, no merging
  anno_rda_extract.py --game 117 --per-archive .\\raw117 --archives "zz_patchfiles*"

  # search and inspect without extracting
  anno_rda_extract.py find --game 117 island_deco --limit 5 --layers
  anno_rda_extract.py stat --game 117 data/base/config/export/main/asset/assets.xml
  anno_rda_extract.py check --game 117 --deep 3

  # dates, sizes, samples, archive ranges
  anno_rda_extract.py --game 117 --out .\\Anno117 --profile models --newer-than 2026-09-01
  anno_rda_extract.py --game 117 --out .\\Anno117 --min-size 1m --max-size 50m --sample 10
  anno_rda_extract.py --game 117 --out .\\Anno117 --from-archive zz_patchfiles_150

  # exact path lists and repeatable pattern files
  anno_rda_extract.py --game 117 --out .\\Anno117 --files-from wanted.txt

  # see what would be written without copying a byte
  anno_rda_extract.py --game 117 --out .\\Anno117 --dry-run

  # patch pass only: the zz_patchfiles archives, deleting what they removed
  anno_rda_extract.py --game 117 --out .\\Anno117 --profile patches

  # where the bytes are, before extracting anything
  anno_rda_extract.py sizes --game 117 --depth 2 --top 10

  # what later archives replace, with a per-archive HTML report
  anno_rda_extract.py overwrites --game 1800 --focus latest --open
  anno_rda_extract.py overwrites --game 117 --trace data/base/config/export/main/asset/assets.xml
  anno_rda_extract.py overwrites --game 1800 --csv

  # did the patchfiles land last?
  anno_rda_extract.py verify --game 117 --dir .\\Anno117 --report diffs.tsv
  anno_rda_extract.py verify --dir .\\Anno117 --against .\\Anno117-old --hash

  # checksums for an extracted folder
  anno_rda_extract.py hash .\\Anno117
  anno_rda_extract.py hash .\\Anno117 --check .\\Anno117\\_checksums.sha1

  # how does the layering differ from the engine's index, path by path
  anno_rda_extract.py diff --game 117

  # Anno 1800, same tool (dataN archives, numeric order from file.db)
  anno_rda_extract.py --game 1800 --out .\\Anno1800 --archives "data*"

exit codes
  0  success / clean              2  verify, diff, check or hash found differences/unreadable inputs
  1  file I/O error (read/write)  3  unsupported input (v2.2 XOR-encrypted block)
"""


def build_parser():
    parser = argparse.ArgumentParser(
        prog="anno_rda_extract.py",
        description="Extract Anno 117 / Anno 1800 RDA archives in the game's own load order.",
        epilog=EPILOG,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("--version", action="version", version=f"%(prog)s {VERSION}")
    sub = parser.add_subparsers(dest="command")

    def common(p):
        p.add_argument("--game", choices=["117", "1800", "2070"], help="which game (default: auto-detect)")
        p.add_argument("--game-dir", metavar="DIR", help="install folder or its maindata folder")
        p.add_argument("--order", choices=["index", "name", "numeric"], default="index",
                       help="load order source: index = ArchiveFiles (default), name, numeric")
        p.add_argument("-q", "--quiet", action="store_true", help="no progress, no stats")
        p.add_argument("--json", action="store_true", help="machine-readable output")
        p.add_argument("--color", choices=["auto", "always", "never"], default="auto",
                       help="colour output (default auto)")

    def filters(p):
        p.add_argument("--include", action="append", metavar="PATTERN",
                       help="only paths matching this prefix or glob; repeatable")
        p.add_argument("--exclude", action="append", metavar="PATTERN",
                       help="skip paths matching this prefix or glob; repeatable")
        p.add_argument("--profile", action="append", metavar="NAME",
                       help="preset selection, repeatable (" + ", ".join(PROFILE_ORDER) + ")")
        p.add_argument("--ext", metavar="LIST", help="only these extensions, e.g. dds,rdm,cfg")
        p.add_argument("--skip-ext", metavar="LIST", help="skip these extensions")
        p.add_argument("--min-size", type=parse_size, metavar="N", help="skip smaller files (10k, 2m)")
        p.add_argument("--max-size", type=parse_size, metavar="N", help="skip larger files")
        p.add_argument("--newer-than", type=parse_when, metavar="WHEN",
                       help="only files stamped after WHEN (2025-01-31, 2025-01, 30d, 12h)")
        p.add_argument("--older-than", type=parse_when, metavar="WHEN",
                       help="only files stamped before WHEN")
        p.add_argument("--files-from", metavar="FILE",
                       help="only the exact virtual paths listed in FILE, one per line")
        p.add_argument("--pattern-file", metavar="FILE",
                       help="extra --include patterns, one per line")
        p.add_argument("--archives", action="append", metavar="GLOB",
                       help="only archives matching this glob; repeatable")
        p.add_argument("--skip-archives", action="append", metavar="GLOB",
                       help="skip archives matching this glob; repeatable")
        p.add_argument("--no-cache", action="store_true",
                       help="shorthand for --exclude filebrowsercache")

    p_extract = sub.add_parser("extract", help="extract archives (the default command)")
    common(p_extract)
    filters(p_extract)
    p_extract.add_argument("-o", "--out", metavar="DIR",
                           help="output folder (default: out/<game> next to this script)")
    p_extract.add_argument("--per-archive", metavar="DIR",
                           help="write every archive to DIR/<archive>/ instead of merging")
    p_extract.add_argument("--strategy", choices=["layered", "index"], default="layered",
                           help="layered = load order + overwrites + tombstones (default); "
                                "index = the engine's own winner per path")
    p_extract.add_argument("--changed-only", action="store_true",
                           help="only files a patch archive added or replaced")
    p_extract.add_argument("--changed-by", action="append", metavar="GLOB",
                           help="only changed files whose final copy is in a matching archive")
    p_extract.add_argument("--strip-prefix", metavar="PATH",
                           help="drop this leading folder from output paths")
    p_extract.add_argument("--from-archive", metavar="NAME",
                           help="start after this archive in the load order")
    p_extract.add_argument("--to-archive", metavar="NAME", help="stop after this archive")
    p_extract.add_argument("--dry-run", action="store_true", help="parse and report, write nothing")
    p_extract.add_argument("--limit", type=int, default=0, metavar="N",
                           help="stop after N files (0 = no limit)")
    p_extract.add_argument("--sample", type=int, default=100, metavar="PCT",
                           help="write a stable PCT%% sample of the selection (default 100)")
    p_extract.add_argument("--jobs", type=int, default=8, metavar="N",
                           help="parallel writers (default 8; 1 = serial)")
    p_extract.add_argument("--buffer", type=parse_size, default=CHUNK, metavar="N",
                           help="read/write chunk size (default 1m)")
    p_extract.add_argument("--overwrite", choices=["always", "never", "newer"], default="always",
                           help="existing files: always (default), never, newer")
    p_extract.add_argument("--resume", action="store_true", help="alias for --overwrite never")
    p_extract.add_argument("--tombstones", choices=["delete", "report", "ignore"], default="delete",
                           help="patch deletions: delete extracted copies (default), report, ignore")
    p_extract.add_argument("--keep-empty", action="store_true",
                           help="keep folders whose last file a patch deleted")
    p_extract.add_argument("--preserve-mtime", action="store_true",
                           help="set the timestamp recorded in the archive")
    p_extract.add_argument("--unpack-a7m", nargs="?", const="", metavar="DIR",
                           help=f"also unpack nested .a7m islands into DIR "
                                f"(default: <out>/{SIDECAR_DEFAULT})")
    p_extract.add_argument("--manifest", metavar="TSV",
                           help="manifest path (default <out>/_manifest.tsv)")
    p_extract.add_argument("--no-manifest", action="store_true", help="do not write a manifest")
    p_extract.add_argument("--log", metavar="FILE", help="log path (default <out>/_extract.log)")
    p_extract.add_argument("--no-log", action="store_true", help="do not write a log")
    p_extract.add_argument("--progress-files", action="store_true",
                           help="with --progress json, emit one event per file")
    p_extract.add_argument("--progress", choices=["auto", "bar", "plain", "none", "json"],
                           default="auto", help="progress output (default auto)")
    p_extract.add_argument("--convert-to", choices=["png", "jpg", "jpeg", "bmp", "tga"],
                           help="after extraction, convert every DDS to this format with texconv")
    p_extract.add_argument("--convert-alpha", choices=["none", "separate", "premultiply"],
                           default="none", help="texconv alpha mode for --convert-to")
    p_extract.add_argument("--delete-dds", action="store_true",
                           help="delete the DDS after a successful --convert-to")
    p_extract.add_argument("--texconv", metavar="PATH",
                           help="texconv.exe path for --convert-to (auto-detected otherwise)")
    p_extract.add_argument("--deps", action="append", metavar="PATH",
                           help="extract only this cfg/folder and its rdm/dds/ifo/fc dependencies; repeatable")
    p_extract.add_argument("--deps-quality", choices=["high", "medium", "low", "all"],
                           default="high", help="texture level used by --deps (default high = _0.dds)")
    p_extract.add_argument("--filedb-reader", metavar="PATH",
                           help="FileDBReader.exe path (or 'auto') to convert a7m "
                                "gamedata/rd3d .data into XML for Blender island import")
    p_extract.add_argument("--no-space-check", action="store_true",
                           help="do not stop when the output drive runs low")
    p_extract.add_argument("--force", action="store_true",
                           help="ignore the free-space guard")
    p_extract.add_argument("--max-errors", type=int, default=0, metavar="N",
                           help="stop after N failed writes (0 = keep going)")
    p_extract.add_argument("--fail-fast", action="store_true",
                           help="stop at the first failed write")
    p_extract.add_argument("-y", "--yes", action="store_true",
                           help="do not ask before extracting into the default output folder")
    p_extract.add_argument("--open", action="store_true",
                           help="open the output folder when finished")
    p_extract.add_argument("-v", "--verbose", action="store_true",
                           help="report archive anomalies and extra detail")
    p_extract.add_argument("--list-profiles", action="store_true",
                           help="print the built-in profiles and exit")
    p_extract.add_argument("--verify-after", action="store_true",
                           help="verify the result when extraction finishes")

    p_profiles = sub.add_parser("profiles", help="list the built-in selection profiles")
    common(p_profiles)
    p_profiles.add_argument("--estimate", action="store_true",
                            help="count files and bytes for every profile")
    p_profiles.add_argument("--long", action="store_true",
                            help="also print the full selection of every profile")

    p_order = sub.add_parser("order", help="show the archive load order")
    common(p_order)
    p_order.add_argument("--counts", action="store_true",
                         help="also count blocks, live entries and tombstones per archive")
    p_list = sub.add_parser("list", help="alias for order")
    common(p_list)
    p_list.add_argument("--counts", action="store_true")

    p_find = sub.add_parser("find", help="search virtual paths across all archives")
    common(p_find)
    filters(p_find)
    p_find.add_argument("pattern", help="substring or glob, e.g. island or *.a7m")
    p_find.add_argument("--layers", action="store_true", help="show every archive a match lives in")
    p_find.add_argument("--limit", type=int, default=100, help="matches to print (default 100)")

    p_stat = sub.add_parser("stat", help="every archive layer of one virtual path")
    common(p_stat)
    p_stat.add_argument("path", help="virtual path, e.g. data/base/config/export/main/asset/assets.xml")
    p_stat.add_argument("-d", "--dir", metavar="DIR", help="also check the extracted copy here")
    p_stat.add_argument("--save", metavar="DIR",
                        help="write every live version to DIR/<archive>/<path>")
    p_stat.add_argument("--diff", action="store_true",
                        help="print unified diffs between consecutive live versions")
    p_stat.add_argument("--diff-lines", type=int, default=160, metavar="N",
                        help="diff lines per version pair (default 160)")
    p_stat.add_argument("--diff-max", type=int, default=2_000_000, metavar="BYTES",
                        help="skip content diffs larger than this (default 2 MB)")

    p_blender = sub.add_parser("blendercheck", aliases=["blender-check"],
                               help="check cfg references and Blender companions in an extraction/profile")
    common(p_blender)
    filters(p_blender)
    p_blender.add_argument("--dir", metavar="DIR",
                           help="also/instead check an extracted folder (default: the archive selection)")
    p_blender.add_argument("--limit", type=int, default=20, metavar="N",
                           help="missing examples to print (default 20)")

    p_check = sub.add_parser("check", help="validate the archives without extracting")
    common(p_check)
    filters(p_check)
    p_check.add_argument("--deep", type=int, default=0, metavar="N",
                        help="also read N members per archive to prove the offsets")
    p_check.add_argument("--chain", action="store_true",
                         help="audit the 32-byte descriptor chain and byte budget instead of parsing")

    p_hash = sub.add_parser("hash", help="write or check checksums for an extracted folder")
    common(p_hash)
    filters(p_hash)
    p_hash.add_argument("dir", help="extracted folder")
    p_hash.add_argument("--algo", choices=["md5", "sha1", "sha256"], default="sha1")
    p_hash.add_argument("--out", metavar="FILE", help="checksum file to write")
    p_hash.add_argument("--check", metavar="FILE", help="verify against this checksum file")
    p_hash.add_argument("--with-sidecar", action="store_true",
                        help="include the _a7m sidecar tree")
    p_hash.add_argument("--limit", type=int, default=20)

    p_info = sub.add_parser("info", help="install, index and filter summary")
    common(p_info)
    filters(p_info)
    p_info.add_argument("-o", "--out", metavar="DIR", help="check free space for this folder")
    p_info.add_argument("--estimate", action="store_true",
                        help="parse the archives and size the current filters")
    p_info.add_argument("--list-installs", action="store_true",
                        help="show every Anno install found and exit")
    p_info.add_argument("--list-profiles", action="store_true",
                        help="show profiles and their sizes and exit")

    p_verify = sub.add_parser("verify", help="compare an extracted folder with the game's view")
    common(p_verify)
    filters(p_verify)
    p_verify.add_argument("-d", "--dir", required=True, metavar="DIR", help="extracted folder")
    p_verify.add_argument("--compare", choices=["auto", "index", "layered"], default="auto",
                          help="expected view (default: index when available)")
    p_verify.add_argument("--against", metavar="DIR",
                          help="compare with another extracted folder instead")
    p_verify.add_argument("--hash", dest="hash_content", action="store_true",
                          help="with --against: compare content hashes, not just sizes")
    p_verify.add_argument("--strip-prefix", metavar="PATH",
                          help="the --strip-prefix the extraction used")
    p_verify.add_argument("--quick", action="store_true", help="compare names only")
    p_verify.add_argument("--manifest", nargs="?", const="", metavar="TSV",
                          help="expect exactly what a run's manifest lists "
                               "(default: <dir>/_manifest.tsv)")
    p_verify.add_argument("--report", metavar="TSV", help="write every difference to this file")
    p_verify.add_argument("--limit", type=int, default=20, help="examples to print (default 20)")

    p_sizes = sub.add_parser("sizes", aliases=["du"],
                             help="folder sizes and largest files of the merged view")
    common(p_sizes)
    filters(p_sizes)
    p_sizes.add_argument("--depth", type=int, default=2, metavar="N",
                         help="folder depth to group by (default 2, e.g. data/graphics)")
    p_sizes.add_argument("--top", type=int, default=20, metavar="N",
                         help="folders and files to list (0 = every folder)")
    p_sizes.add_argument("--strip-prefix", metavar="PATH",
                         help="drop this leading folder before grouping")

    p_ow = sub.add_parser("overwrites",
                          help="what later archives replace or delete (console + HTML)")
    common(p_ow)
    filters(p_ow)
    p_ow.add_argument("--html", metavar="FILE",
                      help="write the HTML report here (default overwrites-<game>.html)")
    p_ow.add_argument("--no-html", action="store_true", help="console only")
    p_ow.add_argument("--open", action="store_true", help="open the HTML report when done")
    p_ow.add_argument("--top", type=int, default=20, metavar="N",
                      help="rows in the folder/file lists (default 20)")
    p_ow.add_argument("--focus", metavar="ARCHIVE",
                      help="also list what this one archive replaced and deleted")
    p_ow.add_argument("--trace", metavar="PATH",
                      help="follow one virtual path through every archive")
    p_ow.add_argument("--csv", nargs="?", const="", metavar="FILE",
                      help="write every replacement and deletion as CSV "
                           "(default overwrites-<game>.csv)")
    p_ow.add_argument("--html-limit", type=int, default=0, metavar="N",
                      help="cap rows per table in the HTML report (0 = everything, default)")
    p_ow.add_argument("--content-diffs", action="store_true",
                      help="also write HTML diffs of replaced text files (XML/JSON/txt)")
    p_ow.add_argument("--visual-diffs", action="store_true",
                      help="also write old-vs-new thumbnails of replaced images (DDS/PNG)")
    p_ow.add_argument("--image-files", type=int, default=24, metavar="N",
                      help="images to render (default 24, 0 = every decodable candidate)")
    p_ow.add_argument("--image-max", type=int, default=24_000_000, metavar="BYTES",
                      help="skip image files larger than this (default 24 MB)")
    p_ow.add_argument("--diff-files", type=int, default=40, metavar="N",
                      help="most-changed text files to diff (default 40)")
    p_ow.add_argument("--diff-lines", type=int, default=200, metavar="N",
                      help="diff lines per file (default 200)")
    p_ow.add_argument("--diff-max", type=int, default=1_000_000, metavar="BYTES",
                      help="skip files larger than this for diffs (default 1 MB)")

    p_diff = sub.add_parser("diff", help="layered vs index view, path by path")
    common(p_diff)
    filters(p_diff)
    p_diff.add_argument("--report", metavar="TSV", help="write the differences to this file")
    p_diff.add_argument("--limit", type=int, default=20, help="examples to print (default 20)")

    return parser


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    commands = {"extract", "order", "list", "info", "verify", "diff",
                "profiles", "find", "stat", "check", "hash", "overwrites", "sizes", "du",
                "blendercheck", "blender-check"}
    if not argv:
        argv = ["extract"]
    elif argv[0] not in commands and argv[0] not in ("-h", "--help", "--version"):
        argv.insert(0, "extract")
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.command is None:
        args.command = "extract"
    if getattr(args, "resume", False):
        args.overwrite = "never"

    def warn(message):
        print(f"warning: {message}", file=sys.stderr)

    install = None
    try:
        if args.command == "info" and getattr(args, "list_installs", False):
            return _list_installs(args, warn)
        if args.command != "hash" or args.game or args.game_dir:
            install = Install.detect(getattr(args, "game", None), getattr(args, "game_dir", None))
        if args.command == "extract" and args.out is None and not args.per_archive:
            args.out = os.path.join(os.getcwd(), "out", install.game)
            args.out_defaulted = True
        handler = {"extract": cmd_extract, "order": cmd_order, "list": cmd_order,
                   "info": cmd_info, "verify": cmd_verify, "diff": cmd_diff,
                   "profiles": cmd_profiles, "find": cmd_find, "stat": cmd_stat,
                   "check": cmd_check, "hash": cmd_hash,
                   "overwrites": cmd_overwrites, "sizes": cmd_sizes,
                   "du": cmd_sizes, "blendercheck": cmd_blendercheck,
                   "blender-check": cmd_blendercheck}[args.command]
        return handler(args, install, warn)
    except Unsupported as exc:
        print(f"unsupported: {exc}", file=sys.stderr)
        return 3
    except ExtractError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print("\ninterrupted", file=sys.stderr)
        return 130
    finally:
        if install is not None:
            install.close()


if __name__ == "__main__":
    sys.exit(main())
