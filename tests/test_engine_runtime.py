"""Runtime game-executable readers (app/engine_runtime.py).

Values in Anno117.exe / Anno1800.exe are read by virtual address through the
PE section table, with instruction bytes checked for immediates.  Missing or
mismatching reads report NF-ENGINE-CONSTANT and return None (no substitution).
"""
import os
import struct
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import engine_runtime  # noqa: E402


def make_pe(section_rva=0x1000, image_base=0x180000000):
    """A tiny PE32+ with one .data section; returns (bytes, section VA)."""
    raw_offset = 0x200
    raw_size = 0x400
    data = bytearray(raw_size)
    struct.pack_into("<f", data, 0x00, 1.5)
    struct.pack_into("<f", data, 0x04, -2.25)
    struct.pack_into("<I", data, 0x08, 0x12345678)
    data[0x20:0x20 + len(b"engine-string\0")] = b"engine-string\0"
    wide = "wide-value".encode("utf-16-le") + b"\0\0"
    data[0x40:0x40 + len(wide)] = wide
    # B8 imm32 (mov eax, imm32); float bits at a second instruction.
    data[0x80:0x85] = b"\xB8" + struct.pack("<I", 0x12345678)
    data[0x86:0x8B] = b"\xB8" + struct.pack("<f", 2.5)
    # 48 8D 15 rel32 (lea rdx, [rip+rel32]) -> ASCII string at section+0x20.
    va = image_base + section_rva
    instr_va = va + 0x90
    rel = (va + 0x20) - (instr_va + 7)
    data[0x90:0x97] = b"\x48\x8D\x15" + struct.pack("<i", rel)

    image = bytearray(raw_offset + raw_size)
    image[0:2] = b"MZ"
    struct.pack_into("<I", image, 0x3C, 0x80)
    pe = 0x80
    image[pe:pe + 4] = b"PE\0\0"
    struct.pack_into("<HHIIIHH", image, pe + 4,
                     0x8664, 1, 0, 0, 0, 0xF0, 0x2022)
    optional = pe + 24
    struct.pack_into("<H", image, optional, 0x20B)
    struct.pack_into("<Q", image, optional + 24, image_base)
    table = optional + 0xF0
    image[table:table + 8] = b".data\0\0\0"
    struct.pack_into("<IIII", image, table + 8,
                     0x1000, section_rva, raw_size, raw_offset)
    struct.pack_into("<I", image, table + 36, 0x40000040)
    image[raw_offset:raw_offset + raw_size] = data
    return bytes(image), va


class SyntheticPe:
    def setUp(self):
        self.image, self.va = make_pe()
        self.tmp = tempfile.TemporaryDirectory()
        self.path = os.path.join(self.tmp.name, "Bin", "Win64", "Anno117.exe")
        os.makedirs(os.path.dirname(self.path))
        with open(self.path, "wb") as handle:
            handle.write(self.image)
        self.exe = engine_runtime.GameExecutable.open(self.path)

    def tearDown(self):
        if self.exe is not None:
            self.exe.close()
        self.tmp.cleanup()


class GameExecutableTests(SyntheticPe, unittest.TestCase):
    def test_sections_and_typed_reads(self):
        self.assertEqual(self.exe.image_base, 0x180000000)
        self.assertEqual([s.name for s in self.exe.sections], [".data"])
        self.assertTrue(self.exe.is_executable(0x180001000) is False)
        value, where = self.exe.float(self.va)
        self.assertEqual(value, 1.5)
        self.assertEqual(where, ".data+0x0")
        self.assertEqual(self.exe.dword(self.va + 8), (0x12345678, ".data+0x8"))
        self.assertEqual(self.exe.floats(self.va, 2)[0], [1.5, -2.25])

    def test_read_outside_raw_data_returns_reason(self):
        data, reason = self.exe.read(self.va + 0x3FE, 8)
        self.assertIsNone(data)
        self.assertIn("beyond its raw data", reason)
        data, reason = self.exe.read(self.va + 0x2000, 4)
        self.assertIsNone(data)
        self.assertIn("no section", reason)

    def test_executable_path_and_open(self):
        self.assertEqual(engine_runtime.executable_path("117", self.tmp.name), self.path)
        self.assertIsNone(engine_runtime.executable_path("1800", self.tmp.name))
        self.assertIsNone(engine_runtime.executable_path("2070", self.tmp.name))
        self.assertIs(engine_runtime.GameExecutable.open(self.path), self.exe)
        self.assertIsNone(engine_runtime.GameExecutable.open(
            os.path.join(self.tmp.name, "missing.exe")))


class EngineConstantReaderTests(SyntheticPe, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.reader = engine_runtime.EngineConstantReader(self.exe, "117")
        self.logged = []
        patcher = mock.patch.object(
            engine_runtime, "_log", side_effect=lambda tag, message, **fields:
            self.logged.append((tag, message, fields)))
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_float_dword_and_index(self):
        self.assertEqual(self.reader.float(self.va, "TestFloat"), 1.5)
        self.assertEqual(self.reader.float(self.va, "TestFloat", index=1), -2.25)
        self.assertEqual(self.reader.dword(self.va + 8, "TestDword"), 0x12345678)
        self.assertEqual(self.logged[0][2]["code"], "ENGINE-CONSTANT")
        self.assertIn("0x180001000", self.logged[0][2]["address"])

    def test_immediate_checks_opcode_bytes(self):
        instr = self.va + 0x80
        self.assertEqual(self.reader.immediate(instr, "b8", 4, "TestImm"), 0x12345678)
        self.assertIsNone(self.reader.immediate(instr, "b9", 4, "WrongForm"))
        self.assertIn("NF-ENGINE-CONSTANT", self.logged[-1][2]["code"])
        self.assertIsNone(self.reader.immediate(self.va + 0x86, "b9", 4, "WrongForm2"))
        # The immediate at the second instruction is a float bit pattern.
        self.reader._immediates.clear()
        self.assertEqual(self.reader.immediate_float(self.va + 0x86, "b8", "F"), 2.5)

    def test_lea_and_wide_strings(self):
        instr = self.va + 0x90
        self.assertEqual(self.reader.lea_string(instr, "488d15", "Lea"), "engine-string")
        self.assertIsNone(self.reader.lea_string(instr, "488d16", "WrongLea"))
        self.assertEqual(self.reader.wide_string(self.va + 0x40, "Wide"), "wide-value")
        self.assertIsNone(self.reader.wide_string(self.va + 0x3FF, "BadWide"))

    def test_missing_executable_reports_nf_and_returns_none(self):
        reader = engine_runtime.EngineConstantReader(None, "117")
        self.assertIsNone(reader.float(0x180001000, "NoExe"))
        self.assertIsNone(reader.dword(0x180001000, "NoExe"))
        self.assertIsNone(reader.immediate(0x180001080, "b8", 4, "NoExe"))
        self.assertIsNone(reader.lea_string(0x180001090, "488d15", "NoExe"))
        self.assertIsNone(reader.wide_string(0x180001040, "NoExe"))
        nf = [entry for entry in self.logged if entry[2].get("code") == "NF-ENGINE-CONSTANT"]
        self.assertEqual(len(nf), 5)
        self.assertIn("no value substituted", nf[0][1])

    def test_an_executable_keeps_one_reader_per_game(self):
        first = engine_runtime.open_reader("117", self.tmp.name)
        self.assertIs(engine_runtime.open_reader("117", self.tmp.name), first)
        first.executable.close()
        again = engine_runtime.open_reader("117", self.tmp.name)
        self.exe = again.executable
        self.assertIsNot(again, first)

    def test_open_reader_for_install(self):
        reader = engine_runtime.open_reader("117", self.tmp.name)
        self.assertIs(reader.executable, self.exe)
        self.assertEqual(reader.game, "117")
        missing = engine_runtime.open_reader("1800", self.tmp.name)
        self.assertIsNone(missing.executable)


if __name__ == "__main__":
    unittest.main()
