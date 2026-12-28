import os
import struct
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import phase_effects_117  # noqa: E402
import region_ambients  # noqa: E402

NAME = "GlobalAmbientName"


def document_1800(ambient):
    """Version 1: node 2 with a long value 0x8004 and the ambient 0x8002."""
    text = ambient.encode("utf-16-le")
    body = (struct.pack("<HB", 0x8001, 4) + bytes(4) + struct.pack("<H", 2)
            + struct.pack("<HBB", 0x8004, 0x80 | 200 & 0x7F, 200 >> 7) + b"\x02\x80" * 100
            + struct.pack("<HB", 0x8002, len(text)) + text + struct.pack("<H", 0) + bytes(8))
    return body + b"\x01" + NAME.encode() + b"\0" + struct.pack("<Hi", 0x8002, len(body))


def document_117(ambient):
    """Version 3: the same tree with u32 records padded to 8."""
    def value(number, data):
        return struct.pack("<II", len(data), number) + data + bytes(-len(data) % 8)
    body = (value(0x8001, bytes(4)) + struct.pack("<II", 0, 2)
            + value(0x8002, ambient.encode("utf-16-le")) + struct.pack("<II", 0, 0))
    nodes = struct.pack("<IH", 1, 2) + b"Session\0"
    values = struct.pack("<I2H", 2, 0x8001, 0x8002) + b"Version\0" + NAME.encode() + b"\0"
    tail = struct.pack("<6i", 0, 0, len(body), len(body) + len(nodes), 8, -3)
    return body + nodes + values + tail


class DocumentTests(unittest.TestCase):
    def test_each_game_writes_the_ambient_in_its_own_format(self):
        for document in (document_1800, document_117):
            with self.subTest(document.__name__):
                value = region_ambients._first_value(document("Some_Sky"), NAME)
                self.assertEqual(value.decode("utf-16-le"), "Some_Sky")

    def test_a_document_without_the_field_has_no_ambient(self):
        for document in (document_1800, document_117):
            with self.subTest(document.__name__):
                self.assertEqual(region_ambients._first_value(document("x"), "Missing"), b"")


def table(game="117"):
    regions = region_ambients.Regions(game)

    def add_map(guid, region, path):
        regions.add(guid, "MapTemplate", None,
                    f"<TemplateFilename>{path}</TemplateFilename>"
                    f"<TemplateRegion>{region}</TemplateRegion>")
    add_map(1, "North", "data/base/maps/north/a.a7t")
    add_map(2, "South", "data/base/maps/south/b.a7t")
    add_map(3, "South", "data/dlc9/maps/south/c.a7t")
    regions.add(4, "Region", None, "<RegionID>South</RegionID>")
    regions.add(5, "Region", None, "<Name>no id</Name>")
    for guid, region, piece in ((6, 4, "token_summer_01"), (7, 5, "token_winter_02")):
        regions.add(guid, "SessionModerate", None, f"<Session><Region>{region}</Region>"
                    f"<WorldMapAsset>data/ui/{piece}.cfg</WorldMapAsset></Session>")
    regions.add(10, "House", None, "<AssociatedRegions>South</AssociatedRegions>")
    regions.add(11, "", 10, "")
    regions.add(12, "Ruin", None, "")
    regions.add(13, "Wall", None, "")
    regions.add(14, "Prop", None, "")
    regions.add_templates(
        [("Ruin", "<AssociatedRegions>Meta;South</AssociatedRegions>"), ("Wall", "<Building />"),
         ("Prop", "<Mesh />")], "<AssociatedRegions>South;North</AssociatedRegions>")
    return regions


class RegionTests(unittest.TestCase):
    def test_a_region_comes_from_the_asset_its_parent_template_or_the_default(self):
        regions = table()
        self.assertEqual([regions.of_asset(guid) for guid in (10, 11, 12, 13, 14, 99)],
                         [["South"], ["South"], ["South"], ["South", "North"], [], []])

    def test_the_asset_decides_before_its_folder(self):
        self.assertEqual(table().choose([10], "data/base/graphics/north/a.cfg")[0], "South")

    def test_the_path_picks_one_of_several_regions(self):
        regions = table()
        for path, expected in (("data/base/graphics/south/a.cfg", "South"),
                               ("data/dlc9/graphics/props/a.cfg", "North"),
                               ("data/base/graphics/north_south/a.cfg", "North"),
                               ("data/base/graphics/skin_south/north/a.cfg", "South"),
                               ("data/base/graphics/fence_summer/a_01.cfg", "South"),
                               ("data/base/graphics/north/house_south_01.cfg", "North"),
                               ("data/base/graphics/props/house_south_01.cfg", "South"),
                               ("data/base/graphics/props/a.cfg", "North")):
            for guids in ([13], []):
                with self.subTest(path=path, guids=guids):
                    self.assertEqual(regions.choose(guids, path)[0], expected)

    def test_world_map_pieces_name_a_region_in_117_only(self):
        path = "data/base/graphics/fence_summer/a_01.cfg"
        self.assertEqual(table("117").choose([], path)[0], "South")
        self.assertEqual(table("1800").choose([], path)[0], "North")
        # "token" is on both pieces, so it names neither.
        self.assertEqual(table("117").choose([], "data/base/graphics/token/a.cfg")[0], "North")

    def test_the_reason_says_when_the_data_has_no_region(self):
        regions = table()
        self.assertIn("INFERRED", regions.choose([], "data/base/graphics/south/a.cfg")[1])
        self.assertIn("no region in the data", regions.choose([14], "a/b.cfg")[1])
        self.assertEqual(region_ambients.Regions("117").choose([], "a/b.cfg")[0], "")

    def test_a_missing_map_leaves_the_region_to_its_next_one(self):
        def ambient(data, _path):
            return data or ""
        with mock.patch.object(region_ambients, "template_ambient", ambient):
            files = {"data/dlc9/maps/south/c.a7t": "south_sky"}
            self.assertEqual(table().ambients(files.get), {"North": "", "South": "south_sky"})


class PhaseTests(unittest.TestCase):
    def test_a_phase_shows_the_ambient_in_force_when_its_sequence_starts(self):
        tables = phase_effects_117.Tables()
        tables.add(5, "VolcanoPhase", None, """<PhaseSequence><Action>Work</Action>
            <Info>Idle</Info><Variant>1</Variant><StartTime>8000</StartTime></PhaseSequence>
            <PhaseFadeInAmbient><Ambient>before</Ambient></PhaseFadeInAmbient><Ambients>
            <Item><Config><Ambient>Fire</Ambient><BlendStartTime>5000</BlendStartTime></Config></Item>
            <Item><Config><Ambient>ash</Ambient><BlendStartTime>9000</BlendStartTime></Config></Item>
            </Ambients>""")
        tables.add(6, "VolcanoEruptionManagerBalancing", None, "<VolcanoAsset>7</VolcanoAsset>")
        self.assertEqual(tables.playing("Work Idle 1")[1].ambient, "fire")
        self.assertEqual(tables.volcanoes, {7})


if __name__ == "__main__":
    unittest.main()
