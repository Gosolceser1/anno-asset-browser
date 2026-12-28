"""rust/research, the exe search as a program, on a small exe made here."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tests"))

from small_exe import (  # noqa: E402
    BASE, DATA, FAR, FIRST, POINTER, REST, TEXT, make_exe)

PROGRAM = os.environ.get("ANNO_RESEARCH") or os.path.join(ROOT, "tools", "dev", "anno_research.exe")


@unittest.skipUnless(os.path.isfile(PROGRAM), "anno_research.exe is not built")
class ExeSearchTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(folder.cleanup)
        cls.path = os.path.join(folder.name, "small.exe")
        with open(cls.path, "wb") as handle:
            handle.write(make_exe())

    def _rust(self, game, *words):
        return subprocess.run([PROGRAM, game, *words, "--exe", self.path],
                              capture_output=True, encoding="utf-8", timeout=30)

    def test_the_recorded_lines(self):
        # Recorded on 2026-12-25 from the Python search that this program replaced.
        with open(os.path.join(ROOT, "tests", "small_exe_answers.json"), encoding="utf-8") as handle:
            answers = json.load(handle)
        for game in ("117", "1800"):
            for words, lines in answers.items():
                with self.subTest(game=game, words=words):
                    self.assertEqual(self._rust(game, *(("text", "not there") if words == "text not there" else words.split())).stdout.splitlines(), lines)

    def test_sections_go_by_their_flags(self):
        lines = self._rust("117", "sections").stdout.splitlines()
        self.assertEqual([line.rsplit("  ", 1)[1] for line in lines[1:]], ["code", "read only"])

    def test_bytes(self):
        self.assertEqual(self._rust("117", "bytes", hex(BASE + TEXT), "3").stdout.split(),
                         [hex(BASE + TEXT), "45", "79", "65", "Eye"])

    def test_slots_end_where_the_code_does(self):
        # The word at POINTER is the address of a text, not of code.
        self.assertEqual(self._rust("117", "slots", hex(BASE + POINTER)).stdout, "0 slots\n")

    def test_writers_and_the_functions_that_store(self):
        lines = self._rust("1800", "writers", "0x2b4").stdout.splitlines()
        self.assertEqual([line.split()[0] for line in lines[:-1]],
                         [hex(BASE + FIRST + at) for at in (0, 48, 82, 98)])
        for what, count in (("storers", 1), ("readers", 1)):
            found = self._rust("1800", what, "0x2b4").stdout.splitlines()
            self.assertEqual(found[-1], f"{count} functions")
            self.assertTrue(found[0].startswith(hex(BASE + FIRST)))
        self.assertEqual(self._rust("1800", "storers", "0x2b4", "0x40").stdout, "0 functions\n")

    def test_a_tag_and_its_reader(self):
        rows = [line.split("\t") for line in
                self._rust("1800", "tag", "Eye Adaptation", "Eye").stdout.splitlines()]
        self.assertEqual(rows[1][:7], ["Eye Adaptation", hex(BASE + TEXT), hex(BASE + FAR),
                                       hex(BASE + FAR), "rcx", "-", hex(BASE + FIRST)])
        self.assertEqual(rows[2][-1], "string not in the exe")
        self.assertIn("not handed over", self._rust("117", "tag", "Eye Adaptation").stdout)

    def test_what_it_cannot_do_is_an_error(self):
        for words in (("field", "0x10"), ("floats", hex(BASE + DATA)), ("bytes", "0x1"),
                      ("refs", "word"), ("refs",), ("other", "1")):
            with self.subTest(words=words):
                answer = self._rust("117", *words)
                self.assertEqual((answer.returncode, answer.stdout), (2, ""))
                self.assertTrue(answer.stderr)


if __name__ == "__main__":
    unittest.main()
