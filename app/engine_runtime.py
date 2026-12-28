"""Runtime readers for values that live in the installed Anno executables.

This is the Python counterpart of the rules in ``AGENTS.md`` / ``docs/shared/rules/RULES.md``:
values kept in ``Anno1800.exe`` or ``Anno117.exe`` are read from the user's own
executable at run time, addressed by virtual address, never typed into the
viewer.  A read is only accepted when the file maps the address through the PE
section table and (for instruction immediates) the expected instruction bytes
agree.  An unreadable or mismatching read is reported as ``NF-ENGINE-CONSTANT``
and returns ``None``; no fallback number is substituted.

The executable is memory-mapped read-only (the 117 and 1800 images are
390/430 MB, so they are not copied into Python bytes).
"""
from __future__ import annotations

import mmap
import os
import struct
import threading
from dataclasses import dataclass

try:  # optional diagnostics sink
    import debug_tools
except Exception:  # pragma: no cover - the app always has it
    debug_tools = None


def _log(tag, message, **fields):
    if debug_tools is None:
        return
    try:
        debug_tools.log(tag, message, **fields)
    except Exception:  # noqa: BLE001 - logging must never break a read
        pass


def _nf(name, address, reason):
    _log("engine.constant",
         f"engine constant {name} (0x{address:x}): {reason}; no value substituted",
         level="WARN", code="NF-ENGINE-CONSTANT", name=name,
         address=f"0x{address:x}", reason=reason)


@dataclass(frozen=True)
class Section:
    name: str
    virtual_address: int
    virtual_size: int
    raw_offset: int
    raw_size: int
    characteristics: int

    @property
    def span(self):
        return max(self.virtual_size, self.raw_size)


class GameExecutable:
    """Read-only view of a PE32+ executable addressed by virtual address."""

    _cache: dict[str, "GameExecutable"] = {}

    def __init__(self, path):
        self.path = os.path.abspath(path)
        self.readers = {}       # game -> its EngineConstantReader (open_reader)
        self._file = open(self.path, "rb")
        try:
            size = os.fstat(self._file.fileno()).st_size
            if size < 0x40:
                raise ValueError("file is smaller than a DOS header")
            self._image = mmap.mmap(self._file.fileno(), 0, access=mmap.ACCESS_READ)
        except Exception:
            self._file.close()
            raise
        try:
            self.image_base = self._parse_pe(size)
        except Exception:
            self._image.close()
            self._file.close()
            raise

    def _parse_pe(self, size):
        if self._image[:2] != b"MZ":
            raise ValueError("not a PE image (missing MZ)")
        pe = struct.unpack_from("<I", self._image, 0x3C)[0]
        if pe <= 0 or pe + 0x18 > size or self._image[pe:pe + 4] != b"PE\0\0":
            raise ValueError("not a PE image (missing PE signature)")
        sections_count = struct.unpack_from("<H", self._image, pe + 6)[0]
        optional_size = struct.unpack_from("<H", self._image, pe + 20)[0]
        optional = pe + 24
        if optional + optional_size > size:
            raise ValueError("PE optional header outside file")
        if struct.unpack_from("<H", self._image, optional)[0] != 0x20B:
            raise ValueError("not a PE32+ image")
        image_base = struct.unpack_from("<Q", self._image, optional + 24)[0]
        table = optional + optional_size
        sections = []
        for index in range(sections_count):
            start = table + index * 40
            if start + 40 > size:
                break
            raw_name = self._image[start:start + 8]
            name = raw_name.split(b"\0", 1)[0].decode("ascii", "replace")
            virtual_size, virtual_rva, raw_size, raw_offset = struct.unpack_from(
                "<IIII", self._image, start + 8)
            characteristics = struct.unpack_from("<I", self._image, start + 36)[0]
            sections.append(Section(
                name=name,
                virtual_address=image_base + virtual_rva,
                virtual_size=virtual_size,
                raw_offset=raw_offset,
                raw_size=raw_size,
                characteristics=characteristics,
            ))
        if not sections:
            raise ValueError("PE image has no sections")
        self.sections = tuple(sections)
        return image_base

    @classmethod
    def open(cls, path):
        """Open (and cache) an executable; ``None`` when absent or invalid."""
        if not path:
            return None
        key = os.path.abspath(path)
        cached = cls._cache.get(key)
        if cached is not None:
            return cached
        if not os.path.isfile(key):
            return None
        try:
            executable = cls(key)
        except (OSError, ValueError, struct.error) as exc:
            _log("engine.executable",
                 f"cannot open {key}: {exc}", level="WARN",
                 code="NF-ENGINE-EXECUTABLE", path=key)
            return None
        cls._cache[key] = executable
        return executable

    def close(self):
        """Release the mapping (only for tests; cached readers stay open)."""
        image = getattr(self, "_image", None)
        if image is not None:
            try:
                image.close()
            except (BufferError, OSError):
                pass
            self._image = None
        handle = getattr(self, "_file", None)
        if handle is not None:
            try:
                handle.close()
            except OSError:
                pass
            self._file = None
        if self._cache.get(self.path) is self:
            self._cache.pop(self.path, None)

    def is_executable(self, address):
        return any(
            (section.characteristics & 0x20000000) != 0
            and section.virtual_address <= address
            < section.virtual_address + section.span
            for section in self.sections
        )

    def read(self, address, length):
        """Return ``(bytes, location)`` or ``(None, reason)``."""
        if self._image is None:
            return None, "executable is closed"
        if length < 0:
            return None, "negative read length"
        for section in self.sections:
            if not (section.virtual_address <= address
                    < section.virtual_address + section.span):
                continue
            offset = address - section.virtual_address
            if offset + length > section.raw_size:
                return None, (
                    f"0x{address:x} lies in {section.name} beyond its raw data "
                    f"({section.raw_size} B in the file): not stored on disk")
            file_offset = section.raw_offset + offset
            if file_offset + length > len(self._image):
                return None, f"0x{address:x} maps past the end of {os.path.basename(self.path)}"
            return bytes(self._image[file_offset:file_offset + length]), (
                f"{section.name}+0x{offset:x}")
        return None, f"0x{address:x} is in no section of {os.path.basename(self.path)}"

    def header(self, length):
        """The first *length* bytes of the file: the PE headers."""
        return bytes(self._image[:length])

    def float(self, address):
        data, where = self.read(address, 4)
        if data is None:
            return None, where
        return struct.unpack("<f", data)[0], where

    def dword(self, address):
        data, where = self.read(address, 4)
        if data is None:
            return None, where
        return struct.unpack("<I", data)[0], where

    def floats(self, address, count):
        data, where = self.read(address, count * 4)
        if data is None:
            return None, where
        return list(struct.unpack(f"<{count}f", data)), where

    def utf32_string(self, address, limit=256):
        """UTF-32LE literal ended by 0 or 0xFFFFFFFF (ANTLR3 grammar literals)."""
        data, where = self.read(address, limit)
        if data is None:
            return None, where
        chars = []
        for offset in range(0, len(data) - 3, 4):
            code = struct.unpack_from("<I", data, offset)[0]
            if code in (0, 0xFFFFFFFF):
                if not chars:
                    return None, f"empty UTF-32 literal at 0x{address:x}"
                return "".join(chars), where
            if code < 0x20 or code > 0x7E:
                return None, (f"non-printable UTF-32 code 0x{code:x} at "
                              f"0x{address + offset:x}")
            chars.append(chr(code))
        return None, f"unterminated UTF-32 literal at 0x{address:x}"


def executable_path(game, install_root):
    """The installed game's executable path (``Bin/Win64/<game>.exe``)."""
    names = {"117": "Anno117.exe", "1800": "Anno1800.exe"}
    name = names.get(str(game))
    if not name or not install_root:
        return None
    path = os.path.join(str(install_root), "Bin", "Win64", name)
    return path if os.path.isfile(path) else None


_ROOT_CACHE = {}
_FINDING_ROOT = threading.Lock()    # all parts of a first building ask at the same time


def installed_root(game, install_root=None):
    """Install root of *game* from env vars or the install detector, or None."""
    if install_root:
        return str(install_root)
    game = str(game)
    with _FINDING_ROOT:
        if game not in _ROOT_CACHE:
            _ROOT_CACHE[game] = _find_root(game)
        return _ROOT_CACHE[game]


def _find_root(game):
    value = None
    env_names = {"117": ("ANNO117_DIR", "ANNO117_PATH"),
                 "1800": ("ANNO1800_DIR",)}.get(game, ())
    for name in env_names:
        candidate = os.environ.get(name)
        if candidate and os.path.isdir(os.path.join(candidate, "maindata")):
            value = candidate
            break
    if value is None:
        try:
            import anno_rda_extract as core
            value = core.Install.detect(game, None).root
        except Exception:  # noqa: BLE001 - callers report NOT FOUND
            value = None
    return value


_ANIMATION_RESET_CACHE = {}


def animation_reset_defaults(game, install_root=None):
    """ANIMATION record reset defaults (LoopCount, Scale) from the exe.

    Anno 1800: reset ``0x141c8ba3e`` (`xor ebx,ebx` -> LoopCount 0) and
    ``0x141c8ba63`` (`mov [rdi+0x3c], 1.0`).  Anno 117 (installed build):
    reset ``0x14f321df7`` (`xor esi,esi`) and ``0x14f321e4a``.
    Unreadable values are None (NF-ENGINE-CONSTANT); no number is substituted.
    """
    game = str(game)
    key = (game, str(install_root or ""))
    if key in _ANIMATION_RESET_CACHE:
        return _ANIMATION_RESET_CACHE[key]
    reader = open_reader(game, install_root or installed_root(game))
    if game == "1800":
        loop_zero = reader.zeroed(0x141c8ba3e, "33db", "AnimationDefaultLoopCount")
        scale = reader.immediate_float(0x141c8ba63, "c7473c",
                                       "AnimationDefaultScale")
    elif game == "117":
        loop_zero = reader.zeroed(0x14f321df7, "31f6", "AnimationDefaultLoopCount")
        scale = reader.immediate_float(0x14f321e4a, "c7473c",
                                       "AnimationDefaultScale")
    else:
        _nf("AnimationDefaultScale", 0, f"unknown game {game!r}")
        loop_zero = scale = None
    result = {"loop_count": loop_zero, "scale": scale}
    _ANIMATION_RESET_CACHE[key] = result
    return result


_FEEDBACK_CONFIG_DEFAULTS_CACHE = {}
_PATH_MERGE_DISTANCE_CACHE = {}


def path_point_merge_distance(game, install_root=None):
    """Distance below which the unit path builder drops a following point.

    Anno 1800 ``0x141c17090`` loads it with ``movss xmm3, [rip+d]`` at
    ``0x141c17176`` (target ``0x14550d488``) and passes it to the point
    cleaner ``sub_141c1ab20`` before it plans a feedback walk. Anno 117 is
    not decoded: None (NF-ENGINE-CONSTANT).
    """
    game = str(game)
    key = (game, str(install_root or ""))
    if key in _PATH_MERGE_DISTANCE_CACHE:
        return _PATH_MERGE_DISTANCE_CACHE[key]
    value = None
    if game == "1800":
        reader = open_reader(game, install_root or installed_root(game))
        value = reader.rip_float(0x141c17176, "f30f101d", "PathPointMergeDistance")
    else:
        _nf("PathPointMergeDistance", 0, f"Anno {game} unit path builder is not decoded")
    _PATH_MERGE_DISTANCE_CACHE[key] = value
    return value



def feedback_config_defaults(game, install_root=None):
    """FeedbackConfigs item constructor defaults read from the installed exe.

    Anno 1800 constructor ``0x144039450``/``0x14403945a``/``0x144039464``
    (installed exe): ActorCount ``+0xa8=1``, MaxActorCount ``+0xac=1``,
    qword ``+0xb0=100`` (CreateChance 100, RenderFlags 0).
    Anno 117 installed constructor ``0x15218836d``/``0x152188377``/
    ``0x152188381``: ActorCount ``+0x94=1``, MaxActorCount ``+0x98=1``,
    qword ``+0x9c=100`` (CreateChance 100, RenderFlags 0).
    Any checked read that fails is None (NF-ENGINE-CONSTANT).
    """
    game = str(game)
    key = (game, str(install_root or ""))
    if key in _FEEDBACK_CONFIG_DEFAULTS_CACHE:
        return _FEEDBACK_CONFIG_DEFAULTS_CACHE[key]
    reader = open_reader(game, install_root or installed_root(game))
    if game == "1800":
        actor = reader.immediate(0x144039450, "c787a8000000", 4,
                                 "FeedbackDefaultActorCount")
        maximum = reader.immediate(0x14403945a, "c787ac000000", 4,
                                   "FeedbackDefaultMaxActorCount")
        chance = reader.immediate(0x144039464, "48c787b0000000", 4,
                                  "FeedbackDefaultCreateChance")
        render_flags = reader.zeroed(0x144039464,
                                     "48c787b000000064000000",
                                     "FeedbackDefaultRenderFlags")
    elif game == "117":
        actor = reader.immediate(0x15218836d, "c78794000000", 4,
                                 "FeedbackDefaultActorCount")
        maximum = reader.immediate(0x152188377, "c78798000000", 4,
                                   "FeedbackDefaultMaxActorCount")
        chance = reader.immediate(0x152188381, "48c7879c000000", 4,
                                  "FeedbackDefaultCreateChance")
        render_flags = reader.zeroed(0x152188381,
                                     "48c7879c00000064000000",
                                     "FeedbackDefaultRenderFlags")
    else:
        _nf("FeedbackDefaultActorCount", 0, f"unknown game {game!r}")
        actor = maximum = chance = render_flags = None
    result = {"actor_count": actor, "max_actor_count": maximum,
              "create_chance": chance, "render_flags": render_flags}
    _FEEDBACK_CONFIG_DEFAULTS_CACHE[key] = result
    return result


def open_reader(game, install_root):
    """``EngineConstantReader`` for an install; reads report NF when absent. An
    executable has one per game, which keeps what it has read."""
    path = executable_path(game, install_root)
    executable = GameExecutable.open(path) if path else None
    if executable is None:
        if path:
            _log("engine.executable", f"game executable unavailable: {path}",
                 level="WARN", code="NF-ENGINE-EXECUTABLE", path=path)
        return EngineConstantReader(None, str(game))
    reader = executable.readers.get(str(game))
    if reader is None:
        reader = executable.readers.setdefault(
            str(game), EngineConstantReader(executable, str(game)))
    return reader


class EngineConstantReader:
    """Typed, checked, cached reads from one game executable."""

    def __init__(self, executable, game=""):
        self.executable = executable
        self.game = str(game)
        self._floats = {}
        self._immediates = {}
        self._dwords = {}
        self._lea_strings = {}
        self._wide_strings = {}

    def _exe_name(self):
        return "Anno117.exe" if self.game == "117" else "Anno1800.exe"

    def float(self, address, name, index=0):
        """Float at ``address + 4 * index``; ``None`` when it cannot be read."""
        at = address + index * 4
        key = (at, index)
        if key in self._floats:
            return self._floats[key]
        if self.executable is None:
            _nf(name, at, f"{self._exe_name()} is not open")
            return None
        value, where = self.executable.float(at)
        if value is None:
            _nf(name, at, where)
            return None
        self._floats[key] = value
        _log("engine.constant",
             f"engine constant {name} = {value!r} read from {self._exe_name()} "
             f"0x{at:x} ({where})",
             code="ENGINE-CONSTANT", name=name, address=f"0x{at:x}", value=value)
        return value

    def dword(self, address, name, index=0):
        at = address + index * 4
        key = (at, index)
        if key in self._dwords:
            return self._dwords[key]
        if self.executable is None:
            _nf(name, at, f"{self._exe_name()} is not open")
            return None
        value, where = self.executable.dword(at)
        if value is None:
            _nf(name, at, where)
            return None
        self._dwords[key] = value
        _log("engine.constant",
             f"engine table {name}[{index}] = {value} (0x{value:x}) read from "
             f"{self._exe_name()} 0x{at:x}",
             code="ENGINE-CONSTANT", name=name, address=f"0x{at:x}", value=value)
        return value

    def immediate(self, instruction, form_hex, size, name):
        """Immediate operand after the expected opcode bytes; ``None`` on mismatch."""
        if size not in (1, 2, 4):
            raise ValueError("immediate size must be 1, 2 or 4")
        key = (instruction, form_hex, size)
        if key in self._immediates:
            return self._immediates[key]
        if self.executable is None:
            _nf(name, instruction, f"{self._exe_name()} is not open")
            return None
        try:
            expected = bytes.fromhex(form_hex)
        except ValueError as exc:
            _nf(name, instruction, f"invalid expected instruction form: {exc}")
            return None
        code, reason = self.executable.read(instruction, len(expected) + size)
        if code is None:
            _nf(name, instruction, f"instruction unreadable ({reason})")
            return None
        if code[:len(expected)] != expected:
            _nf(name, instruction,
                f"instruction is {code.hex()} and does not start with {form_hex}")
            return None
        raw = code[len(expected):len(expected) + size]
        if size == 1:
            value = struct.unpack("<b", raw)[0]
        elif size == 2:
            value = struct.unpack("<h", raw)[0]
        else:
            value = struct.unpack("<i", raw)[0]
        self._immediates[key] = value
        _log("engine.constant",
             f"engine constant {name} = {value} (0x{value:x}) read from the "
             f"immediate of {self._exe_name()} instruction 0x{instruction:x} "
             f"({form_hex} ..)",
             code="ENGINE-CONSTANT", name=name,
             address=f"0x{instruction:x}", value=value)
        return value

    def immediate_float(self, instruction, form_hex, name):
        value = self.immediate(instruction, form_hex, 4, name)
        if value is None:
            return None
        return struct.unpack("<f", struct.pack("<I", value & 0xFFFFFFFF))[0]

    def zeroed(self, instruction, form_hex, name):
        """Zero written by a checked zeroing instruction (e.g. ``xor r,r``)."""
        key = (instruction, form_hex, "zero")
        if key in self._immediates:
            return self._immediates[key]
        if self.executable is None:
            _nf(name, instruction, f"{self._exe_name()} is not open")
            return None
        try:
            expected = bytes.fromhex(form_hex)
        except ValueError as exc:
            _nf(name, instruction, f"invalid expected instruction form: {exc}")
            return None
        code, reason = self.executable.read(instruction, len(expected))
        if code is None:
            _nf(name, instruction, f"instruction unreadable ({reason})")
            return None
        if code != expected:
            _nf(name, instruction,
                f"instruction is {code.hex()} and does not equal {form_hex}")
            return None
        self._immediates[key] = 0
        _log("engine.constant",
             f"engine constant {name} = 0 read from the checked zeroing "
             f"instruction of {self._exe_name()} 0x{instruction:x} "
             f"({form_hex})",
             code="ENGINE-CONSTANT", name=name,
             address=f"0x{instruction:x}", value=0)
        return 0

    def rip_float(self, instruction, form_hex, name):
        """Float a RIP-relative load (e.g. ``movss xmm, [rip+d]``) reads.

        *form_hex* is everything before the displacement: 4 bytes, 5 with a
        REX prefix (xmm8 and up), or 3 for a ``comiss`` with the constant.
        """
        key = (instruction, form_hex, "rip")
        if key in self._floats:
            return self._floats[key]
        if self.executable is None:
            _nf(name, instruction, f"{self._exe_name()} is not open")
            return None
        expected = bytes.fromhex(form_hex)
        size = len(expected)
        if size not in (3, 4, 5):
            _nf(name, instruction, "RIP load form must be 3 to 5 opcode/ModRM bytes")
            return None
        code, reason = self.executable.read(instruction, size + 4)
        if code is None:
            _nf(name, instruction, f"instruction unreadable ({reason})")
            return None
        if code[:size] != expected:
            _nf(name, instruction,
                f"instruction is {code.hex()} and does not start with {form_hex}")
            return None
        target = instruction + size + 4 + struct.unpack("<i", code[size:])[0]
        value, where = self.executable.float(target)
        if value is None:
            _nf(name, target, where)
            return None
        self._floats[key] = value
        _log("engine.constant",
             f"engine constant {name} = {value!r} read from {self._exe_name()} "
             f"0x{target:x} ({where}; load at 0x{instruction:x})",
             code="ENGINE-CONSTANT", name=name, address=f"0x{target:x}", value=value)
        return value

    def lea_string(self, instruction, form_hex, name):
        """NUL-terminated ASCII string a 7-byte RIP-relative LEA points at."""
        key = (instruction, form_hex)
        cached = self._lea_strings.get(key)
        if cached is not None:
            return cached
        if self.executable is None:
            _nf(name, instruction, f"{self._exe_name()} is not open")
            return None
        try:
            expected = bytes.fromhex(form_hex)
        except ValueError as exc:
            _nf(name, instruction, f"invalid expected LEA form: {exc}")
            return None
        if len(expected) != 3:
            _nf(name, instruction, "LEA form must be 3 opcode/ModRM bytes")
            return None
        code, reason = self.executable.read(instruction, 7)
        if code is None:
            _nf(name, instruction, f"instruction unreadable ({reason})")
            return None
        if code[:3] != expected:
            _nf(name, instruction,
                f"instruction is {code.hex()} and does not start with {form_hex}")
            return None
        target = instruction + 7 + struct.unpack("<i", code[3:7])[0]
        data = b""
        # A string can cross a section end in theory; read byte-by-byte up to 256.
        for offset in range(0, 256, 7):
            chunk, _where = self.executable.read(target + offset, 7)
            if chunk is None:
                break
            data += chunk
            if b"\0" in chunk:
                break
        end = data.find(b"\0")
        if end <= 0:
            _nf(name, instruction,
                f"target 0x{target:x} unreadable or empty")
            return None
        value = data[:end].decode("ascii", "replace")
        self._lea_strings[key] = value
        _log("engine.constant",
             f"engine string {name} = {value!r} read from {self._exe_name()} "
             f"0x{target:x} (lea at 0x{instruction:x})",
             code="ENGINE-CONSTANT", name=name,
             address=f"0x{target:x}", value=value)
        return value

    def wide_string(self, address, name):
        """NUL-terminated UTF-16LE string at ``address``."""
        if address in self._wide_strings:
            return self._wide_strings[address]
        if self.executable is None:
            _nf(name, address, f"{self._exe_name()} is not open")
            return None
        data, reason = self.executable.read(address, 512)
        if data is None:
            _nf(name, address, reason)
            return None
        end = 0
        while end + 1 < len(data) and (data[end] != 0 or data[end + 1] != 0):
            end += 2
        if end <= 0:
            _nf(name, address, "not a readable UTF-16 string")
            return None
        value = data[:end].decode("utf-16-le", "replace")
        self._wide_strings[address] = value
        _log("engine.constant",
             f"engine string {name} = {value!r} read from {self._exe_name()} 0x{address:x}",
             code="ENGINE-CONSTANT", name=name,
             address=f"0x{address:x}", value=value)
        return value


def _close_cached_executables():
    """Close cached mappings before interpreter shutdown (no ResourceWarning)."""
    for executable in list(GameExecutable._cache.values()):
        try:
            executable.close()
        except Exception:  # noqa: BLE001 - shutdown must not raise
            pass


import atexit as _atexit
_atexit.register(_close_cached_executables)
