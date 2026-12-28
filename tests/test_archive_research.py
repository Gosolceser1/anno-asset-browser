"""The archive searches of rust/research against the app's own reader, on small archives."""
import os
import struct
import subprocess
import sys
import tempfile
import unittest
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [os.path.join(ROOT, "app"), os.path.join(ROOT, "tests")]

import anno_rda_extract as rda  # noqa: E402
from test_exe_research import PROGRAM  # noqa: E402

PACKED, ONE_PIECE, DELETED = 1, 4, 8
MANY = b"<A>1</A>" * 5000 + bytes(range(256)) * 20


def archive(*blocks):
    """The bytes of an archive with *blocks* of (flags, {name: bytes})."""
    data = bytearray(b"Resource File V2.2".ljust(792, b"\0"))
    link = 784
    for flags, files in blocks:
        pack = zlib.compress if flags & PACKED else bytes
        table, piece = b"", b""
        for name, content in files.items():
            stored = b"" if flags & DELETED else pack(content)
            if flags & ONE_PIECE:
                place, stored = len(piece), content
                piece += content
            else:
                place = len(data)
                data += stored
            size = 0 if flags & DELETED else len(content)
            table += name.encode("utf-16-le").ljust(520, b"\0") + struct.pack(
                "<5Q", place, len(stored), size, 0, 0)
        if flags & ONE_PIECE:
            data += pack(piece)
        listed = pack(table)
        data += listed
        if flags & ONE_PIECE:
            data += struct.pack("<QQ", len(pack(piece)), len(piece))
        struct.pack_into("<Q", data, link, len(data))
        link = len(data) + 24
        data += struct.pack("<IIQQQ", flags, len(files), len(listed), len(table), 0)
    struct.pack_into("<Q", data, link, len(data))
    return bytes(data)


ARCHIVES = {
    "data2.rda": archive((0, {"data/a.xml": b"<A></A><B>old</B>", "data/gone.xml": b"<C>1</C>"}),
                         (PACKED, {"data/b.cfg": MANY})),
    "data10.rda": archive((0, {"data/a.xml": b"<A></A><B>new</B>"}),
                          (DELETED, {"data/gone.xml": b""}),
                          (PACKED | ONE_PIECE, {"data/c.fc": b"<A>2</A>", "data/d.bin": MANY}),
                          (ONE_PIECE, {"data/e.cfg": b"<D>\n3"})),
}
ORDER = ("data2.rda", "data10.rda")


@unittest.skipUnless(os.path.isfile(PROGRAM), "anno_research.exe is not built")
class ArchiveTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = folder.name
        for name, data in ARCHIVES.items():
            self._write(name, data)

    def _write(self, name, data):
        with open(os.path.join(self.folder, name), "wb") as handle:
            handle.write(data)

    def _run(self, game, *words):
        return subprocess.run([PROGRAM, game, *words], capture_output=True, encoding="utf-8",
                              timeout=30)

    def _app(self):
        """What the app's reader finds: name -> bytes."""
        found = {}
        for name in ORDER:
            with rda.Reader(os.path.join(self.folder, name)) as reader:
                opened = rda.parse_rda(reader, name)
                for path in opened.tombstones:
                    found.pop(path, None)
                for path, entry in opened.entries.items():
                    found[path] = rda.entry_bytes(reader, entry)
        return found

    def test_the_files_the_game_sees(self):
        for game in ("117", "1800"):
            with self.subTest(game=game):
                out = os.path.join(self.folder, "out" + game)
                answer = self._run(game, "files", self.folder, "", "--out", out)
                self.assertEqual(answer.returncode, 0, answer.stderr)
                expected = self._app()
                self.assertEqual(len(expected), 5)
                for path, content in expected.items():
                    with open(os.path.join(out, *path.split("/")), "rb") as handle:
                        self.assertEqual(handle.read(), content, path)
                self.assertFalse(os.path.exists(os.path.join(out, "data", "gone.xml")))

    def test_the_index_has_replaced_and_deleted_ones(self):
        out = os.path.join(self.folder, "index.tsv")
        self._run("1800", "index", self.folder, out)
        with open(out, encoding="utf-8") as handle:
            rows = [line.split("\t")[:3] for line in handle][1:]
        self.assertEqual(rows, [
            ["data2.rda", "0", "data/a.xml"], ["data2.rda", "0", "data/gone.xml"],
            ["data2.rda", "1", "data/b.cfg"], ["data10.rda", "0", "data/a.xml"],
            ["data10.rda", "8", "data/gone.xml"], ["data10.rda", "5", "data/c.fc"],
            ["data10.rda", "5", "data/d.bin"], ["data10.rda", "4", "data/e.cfg"]])

    def test_the_tags(self):
        out = os.path.join(self.folder, "tags.tsv")
        self.assertIn("4 text files, 0 not read, 3 tags",
                      self._run("1800", "census", self.folder, out).stdout)
        with open(out, encoding="utf-8") as handle:
            rows = {row[0]: row[1:] for row in (line.rstrip("\n").split("\t") for line in handle)}
        self.assertEqual(rows["A"][:3], ["3", "5002", ".cfg,.fc,.xml"])
        self.assertEqual(rows["B"], ["1", "1", ".xml", "data/a.xml", "new"])
        self.assertEqual(rows["D"], ["1", "1", ".cfg", "data/e.cfg", "3"])

    def test_damage_and_names_that_leave_the_folder_are_told(self):
        self._write("data11.rda", archive((0, {"../out.xml": b"1"})))
        answer = self._run("1800", "files", self.folder, "out.xml", "--out",
                           os.path.join(self.folder, "x"))
        self.assertEqual(answer.returncode, 2)
        self.assertFalse(os.path.exists(os.path.join(self.folder, "out.xml")))
        self._write("data11.rda", b"Resource File V2.2" + b"\1" * 900)
        self.assertEqual(self._run("1800", "files", self.folder, "a").returncode, 2)


if __name__ == "__main__":
    unittest.main()
