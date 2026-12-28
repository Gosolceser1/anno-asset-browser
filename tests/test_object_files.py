"""The lines about what belongs to an object besides its CFG."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import object_files  # noqa: E402


def sequence(number):
    return (f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{number}</SequenceID>"
            "</Config>")


class ObjectFileTests(unittest.TestCase):
    def said(self, text, files=(), game="1800"):
        lines = object_files.lines("data\\mill.cfg", game, set(files).__contains__,
                                   {"data/mill.cfg": text.encode()}.get)
        return {line.label: (line.text, line.copied.splitlines()) for line in lines}

    def test_the_files_of_the_same_name(self):
        said = self.said("", ["data/mill.ifo", "data/mill.fc", "data/oven.bfg"])
        self.assertEqual(said, {"Goes with": (
            ".ifo, .fc", ["data/mill.cfg", "data/mill.ifo", "data/mill.fc"])})

    def test_anno_117_has_them_in_two_folders(self):
        files = ["shared/mill.bfg", "data/mill.ifo", "data/mill.bfg"]
        self.assertEqual(self.said("", files, "117"), {"Goes with": (
            ".ifo, .bfg", ["data/mill.cfg", "data/mill.ifo", "data/mill.bfg", "shared/mill.bfg"])})
        self.assertEqual(self.said("", files[:1]), {})      # 1800 has no such copies

    def test_sequences_and_effects(self):
        numbers = "1000", "1010", "2000", "3000", "3010", "1000"
        said = self.said("<Sequences>" + "".join(map(sequence, numbers)) + "</Sequences>"
                         "<FileName>data\\smoke.rdp</FileName><FileName>data/fire.rdp</FileName>"
                         "<FileName>data\\smoke.rdp</FileName><FileName>data/mill.rdm</FileName>")
        self.assertEqual(said["Sequences"],
                         ("1000, 1010, 2000, 3000 and 1 more", list(numbers[:5])))
        self.assertEqual(said["Effects"],
                         ("smoke.rdp and 1 more", ["data/smoke.rdp", "data/fire.rdp"]))

    def test_nothing_is_said_of_what_is_not_there(self):
        self.assertEqual(object_files.lines("data/x.cfg", "117", lambda _path: False,
                                            lambda _path: None), ())


if __name__ == "__main__":
    unittest.main()
