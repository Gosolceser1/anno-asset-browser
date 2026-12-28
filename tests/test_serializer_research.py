"""The searches of rust/research for whole readers of game files, on a small exe."""
import os
import subprocess
import tempfile
import unittest

from tests.test_exe_research import PROGRAM
from tests.small_exe import (
    BASE, CODE, CODE_SIZE, DATA, FAR, FIRST, REST, TEXT, make_exe, relative)

SECOND, TABLE = DATA + 0x300, DATA + 0x340      # a name that only a table holds
HIDDEN = DATA + 0x360
CLASS_117, READER_117, OPENER_117 = CODE + 0x800, CODE + 0x900, CODE + 0xA00
TAGS = "tag\tfiles\ttimes\tkinds\nEyeAdaption\t1\t1\t.cfg,.xml\nSecond\t1\t1\t.fc\nThird\t1\t1\t.fc\n"


def small_exe(of_117=False):
    data = bytearray(make_exe().replace(b"Eye Adaptation", b"EyeAdaption\0\0\0"))

    def put(at, blob):
        place = 0x400 + at - CODE if at < DATA else 0x400 + CODE_SIZE + at - DATA
        data[place:place + len(blob)] = blob

    put(REST + 32, b"\xE8" + relative(REST + 33, FAR))              # call FAR
    put(REST + 48, b"\x48\x8D\x05" + relative(REST + 51, TABLE))    # lea rax, [TABLE]
    put(FAR - 12, b"\x4C\x8D\x43\x18")                              # lea r8, [rbx+18]
    put(SECOND, b"Second")
    if of_117:
        put(HIDDEN, b"\x29\0\0\0")
        put(CLASS_117, class_of_117())
        put(READER_117, b"\x41\x89\0\xC3")                          # mov [r8], eax; ret
        put(OPENER_117, b"\x33\xC0\xC3")                            # xor eax, eax; ret
    put(TABLE, (BASE + SECOND).to_bytes(8, "little"))
    return bytes(data)


def class_of_117():
    """A function that hands the tag to a reader twice, then to one that takes no value."""
    code = b"\x48\x83\xEC\x38"                                      # sub rsp, 38

    def add(*parts):
        nonlocal code
        code += b"".join(parts)

    def read(place, reader):
        add(b"\x48\x8D\x05", relative(CLASS_117 + len(code) + 3, TEXT))      # lea rax, [name]
        add(b"\x48\x89\x44\x24\x20\x48\xC7\x44\x24\x28\x0B\0\0\0")       # its length: 11
        add(place, b"\x48\x8D\x54\x24\x20")                             # lea rdx, [rsp+20]
        add(b"\xE8", relative(CLASS_117 + len(code) + 1, reader))

    read(b"\x4C\x8D\x43\x18", READER_117)                              # lea r8, [rbx+18]
    add(b"\x41\xB8\x05\0\0\0")                                        # mov r8d, 5
    add(b"\x44\x33\x05", relative(CLASS_117 + len(code) + 3, HIDDEN))  # xor r8d, [HIDDEN]
    read(b"\x49\x01\xD8", READER_117)                                  # add r8, rbx
    read(b"\x4C\x8D\x43\x30", OPENER_117)                              # lea r8, [rbx+30]
    return code + b"\xC3"


@unittest.skipUnless(os.path.isfile(PROGRAM), "anno_research.exe is not built")
class SerializerTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = folder.name
        with open(self._path("small.exe"), "wb") as handle:
            handle.write(small_exe())
        with open(self._path("tags.tsv"), "w", encoding="utf-8") as handle:
            handle.write(TAGS)

    def _path(self, name):
        return os.path.join(self.folder, name)

    def _run(self, game, *words):
        answer = subprocess.run([PROGRAM, game, *words, "--exe", self._path("small.exe")],
                                capture_output=True, encoding="utf-8", timeout=30)
        self.assertEqual(answer.returncode, 0, answer.stderr)
        return answer.stdout

    def _rows(self, name):
        with open(self._path(name), encoding="utf-8") as handle:
            return [line.rstrip("\n").split("\t") for line in handle][1:]

    def test_a_reader_with_the_class_inside_it(self):
        tag = f"    EyeAdaption\trbx+0x18\t{BASE + FIRST:#x}\t{BASE + FAR:#x}"
        self.assertEqual(self._run("1800", "schema", hex(BASE + REST)).splitlines(), [
            f"class {BASE + FIRST:#x}\t0 tag(s)", f"  class {BASE + FAR:#x}\t1 tag(s)", tag,
            f"2 classes, 1 tags below {BASE + FIRST:#x}"])

    def test_each_game_hands_over_a_tag_in_its_own_way(self):
        told = self._run("117", "schema", hex(BASE + REST))
        self.assertIn("    EyeAdaption\t-\t-", told)          # no record: no reader, no field

    def test_fields_of_117(self):
        with open(self._path("small.exe"), "wb") as handle:
            handle.write(small_exe(of_117=True))
        told = self._run("117", "schema", hex(BASE + CLASS_117)).splitlines()
        self.assertEqual([line.split("\t")[:3] for line in told[1:-1]], [
            ["  EyeAdaption", "rbx+0x18", hex(BASE + READER_117)],
            ["  EyeAdaption", "rbx+0x2c", hex(BASE + READER_117)],   # 5 ^ 29
            ["  EyeAdaption", "-", hex(BASE + OPENER_117)]])         # takes no place

    def test_what_lies_deeper_is_told(self):
        told = self._run("1800", "schema", hex(BASE + REST), "--depth", "0")
        self.assertIn("1 tag(s), deeper", told)

    def test_the_catalog(self):
        for game in ("117", "1800"):
            self._run(game, "catalog", self._path(game), self._path("tags.tsv"))
            row = [hex(BASE + FAR), "1", "1", ".cfg,.xml", "0", "0", "EyeAdaption"]
            self.assertEqual(self._rows(os.path.join(game, "serializers.tsv")), [row])
            self.assertEqual(self._rows(os.path.join(game, "serializer-roots.tsv")),
                             [[hex(BASE + FAR), "1", "1", ".cfg,.xml", "EyeAdaption"]])

    def test_names_that_only_a_table_holds(self):
        for game in ("117", "1800"):
            told = self._run(game, "tables", self._path("tables.tsv"), self._path("tags.tsv"))
            self.assertTrue(told.startswith("1 names"), told)
            self.assertEqual(self._rows("tables.tsv"),
                             [[hex(BASE + TABLE), "1", hex(BASE + FIRST), "Second"]])


if __name__ == "__main__":
    unittest.main()
