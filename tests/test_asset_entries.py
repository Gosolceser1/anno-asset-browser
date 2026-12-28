"""Where the entries of an assets.xml are."""
import os
import random
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import anno_asset_browser  # noqa: E402
import asset_entries  # noqa: E402
import feedback_state_117  # noqa: E402
import feedback_state_1800  # noqa: E402
import night_people  # noqa: E402
import region_ambients  # noqa: E402
import rust_library  # noqa: E402

TEXT = ("<AssetList><Assets>"
        "<Asset><Template>Projectile</Template><Values><Cost><GUID>7</GUID></Cost>"
        "<Standard><GUID>1</GUID></Standard><Use><Asset>99</Asset></Use></Values></Asset>"
        "<Asset><Values><Standard><GUID>2</GUID></Standard><Made>"
        "<Asset><Template>Inner</Template></Asset></Made><Last /></Values></Asset>"
        "<Asset><Values><Standard><Name>none</Name></Standard></Values></Asset>"
        "</Assets></AssetList>")


class PlacesTests(unittest.TestCase):
    def test_an_asset_has_its_own_guid_and_all_of_its_text(self):
        for text in (TEXT, TEXT.encode()):
            found = {guid: text[start:end] for guid, start, end in asset_entries.places(text)}
            self.assertEqual(list(found), [1, 2])
            end = "<Last /></Values>" if text is TEXT else b"<Last /></Values>"
            self.assertTrue(found[2].endswith(end))


PIECES = ("<Asset>", "</Asset>", "<Asset>", "</Asset>", "<Standard>", "</Standard>", "<GUID>",
          "</GUID>", "<GUID>12</GUID>", "<GUID> -7\n</GUID>", "<GUID>\x1c3</GUID>",
          "<Standard><GUID>5</GUID></Standard>", "<Template>", "</Template>",
          "<Template>Ship_1</Template>", "<Template>a b</Template>", "<BaseAssetGUID> 44",
          "<Walk>", "<Slot>", "<Building/>", "<Building>", "text", ".ä€𝄞.", " ", "<", ">",
          "x" * 90)
STRANGE = ("ä", "<Template>Häuser</Template>", "<GUID>٣</GUID>", "<GUID>\xa08</GUID>",
           "<BaseAssetGUID>1٣", "<GUID>99999999999999999999</GUID>")


@unittest.skipIf(rust_library.load("files", asset_entries._VERSION) is None, "no Rust library")
class RustTests(unittest.TestCase):
    """rust/files answers what Python answers."""

    def both(self, ask):
        with mock.patch.object(rust_library, "load", return_value=None):
            python = ask()
        self.assertEqual(ask(), python)
        return python

    def texts(self, pieces):
        chance = random.Random(3)
        return ["".join(chance.choices(pieces, k=chance.randrange(80))) for _ in range(1000)]

    def test_places_and_entries_are_the_same(self):
        found = 0
        for text in self.texts(PIECES) + self.texts(PIECES + STRANGE):
            self.both(lambda: list(asset_entries.places(text.encode())))
            self.both(lambda: list(asset_entries.places(text)))
            found += len(self.both(lambda: self._entries(text)))
        self.assertGreater(found, 300)

    @staticmethod
    def _entries(text):
        """What each entry says, whatever its positions count."""
        document = asset_entries.Document(text.encode())
        return [(entry.guid, document.cut(entry.start, entry.end), entry.template, entry.base,
                 document.cut(entry.section, entry.end) if entry.section >= 0 else None)
                for entry in document.entries("Walk")]

    def test_the_common_text_is_not_left_to_python(self):
        for text in self.texts(PIECES):
            self.assertIsNotNone(asset_entries._rust_rows(text, "<Walk>"))

    def test_an_entry_says_which_tags_are_in_it(self):
        tags = ("<Slot>", "<Building")
        for text in self.texts(PIECES):
            document = asset_entries.Document(text.encode())
            for entry in document.entries("Walk", tags):
                block = document.cut(entry.start, entry.end)
                self.assertEqual([entry.tags >> number & 1 for number in range(2)],
                                 [tag in block for tag in tags])


class TableTests(unittest.TestCase):
    """A table gets no text of an asset without its tags: it must say the same then."""

    def test_an_asset_without_a_tables_tags_is_like_an_empty_one(self):
        names = mock.Mock(race_track="RaceTrack", monument_event="MonumentEvent",
                          movement_feedback="MovementFeedback")
        block = "<Values><Standard><GUID>1</GUID></Standard><Cost>2</Cost></Values>"
        for table in (feedback_state_1800.StateTable, lambda: feedback_state_117.StateTable(names),
                      lambda: region_ambients.Regions("1800"),
                      lambda: region_ambients.Regions("117"),
                      lambda: night_people.Table("1800"), lambda: night_people.Table("117")):
            for template in ("House", "MapTemplate", "Region", "SessionMap"):
                full, empty = table(), table()
                full.add(1, template, None, block)
                empty.add(1, template, None, "")
                self.assertEqual(self._said(full), self._said(empty))
                self.assertFalse([tag for tag in full.tags if tag in block])

    @staticmethod
    def _said(table):
        return {name: value for name, value in vars(table).items() if name != "names"}

    def test_a_table_gets_the_text_that_has_one_of_its_tags(self):
        class Table:
            def __init__(self, *tags):
                self.seen = []
                if tags:
                    self.tags = tags

            def add(self, guid, _template, _base, block):
                self.seen.append((guid, bool(block)))

        text = ("<Asset><Standard><GUID>1</GUID></Standard><Slot></Slot></Asset>"
                "<Asset><Standard><GUID>2</GUID></Standard><Walk>3</Walk></Asset>")
        slots, everything = Table("<Slot>"), Table()
        excerpt = asset_entries.Excerpt("<Slot>")
        split = anno_asset_browser._movement_asset_split(
            asset_entries.Document(text.encode()), "Walk", (slots, everything, excerpt))
        self.assertEqual(excerpt.text, text[:text.index("</Asset>")] + "</Asset>")
        self.assertEqual(split, {1: ("", None, ""), 2: ("", None, "<Walk>3</Walk>")})
        self.assertEqual(everything.seen, [(1, True), (2, True)])
        self.assertIn((1, True), slots.seen)
        if rust_library.load("files", asset_entries._VERSION):
            self.assertEqual(slots.seen, [(1, True), (2, False)])


if __name__ == "__main__":
    unittest.main()
