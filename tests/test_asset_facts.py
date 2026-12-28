"""What assets.xml says about an object, read for each game by its own rules."""
import os
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import asset_facts  # noqa: E402
import asset_variations  # noqa: E402
import asset_facts_117  # noqa: E402
import asset_facts_1800  # noqa: E402
import asset_facts_shelf  # noqa: E402
import cfg_hosts  # noqa: E402
import cfg_twins  # noqa: E402

TEMPLATES = b"""<Templates><Group><Template><Name>Factory</Name><Properties>
<Cost /><Maintenance /><FactoryBase /></Properties></Template>
<Template><Name>Statue</Name><Properties><Cost /></Properties></Template></Group></Templates>"""
PROPERTIES = b"""<Properties><Groups><Group><DefaultContainerValues><FactoryBase>
<CycleTime>1</CycleTime></FactoryBase></DefaultContainerValues><DefaultValues>
<Cost><Costs><Item><Ingredient>1</Ingredient></Item></Costs></Cost>
<FactoryBase><CycleTime>30</CycleTime></FactoryBase>
<PublicService><FullSatisfactionDistance>50</FullSatisfactionDistance>
<NoSatisfactionDistance>100</NoSatisfactionDistance></PublicService>
</DefaultValues></Group></Groups></Properties>"""


def asset(guid, template, values, base=""):
    head = f"<BaseAssetGUID>{base}</BaseAssetGUID>" if base else f"<Template>{template}</Template>"
    return (f"<Asset>{head}<Values><Standard><GUID>{guid}</GUID></Standard>{values}"
            "<Object><Variations><Item><Filename>a.cfg</Filename></Item></Variations>"
            f"{SKINS if guid == 10 else ''}</Object></Values></Asset>")


SKINS = "<Skins><SkinList><Item><SkinAssetGuid>12</SkinAssetGuid></Item></SkinList></Skins>"
COST = ("<Cost><Costs><Item><Ingredient>1</Ingredient><Amount>1500</Amount></Item>"
        "<Item><Ingredient>2</Ingredient></Item></Costs></Cost>")
MAKES = ("<FactoryBase><FactoryOutputs><Item><Product>2</Product><Amount>1</Amount></Item>"
         "</FactoryOutputs></FactoryBase>")
CHEAPER = ("<Cost><Costs><Item><VectorElement><InheritedIndex>0</InheritedIndex></VectorElement>"
           "</Item><Item><Ingredient>2</Ingredient><Amount>3</Amount></Item></Costs></Cost>")


def book(rules, text_of):
    names = {1: "Coins", 2: "Bricks", 10: "Brick &amp;lt;b&amp;gt;Factory&amp;lt;/b&amp;gt;",
             11: "Better Factory", 13: "Statue"}
    parts = [asset(10, "Factory", text_of(10) + COST + MAKES),
             asset(11, "", text_of(11) + CHEAPER, base=10),
             asset(12, "Skin", ""), asset(13, "Statue", text_of(13) + COST)]
    parts += [f"<Asset><Template>Product</Template><Values><Standard><GUID>{guid}</GUID>"
              f"</Standard>{text_of(guid)}</Values></Asset>" for guid in (1, 2)]
    tag, shift = ("GUID", 0) if rules is asset_facts_1800 else ("LineId", -100)
    texts = "".join(f"<Text><{tag}>{guid + shift}</{tag}><Text>{name}</Text></Text>"
                    for guid, name in names.items())
    files = asset_facts.Files(f"<Assets>{''.join(parts)}</Assets>".encode(), TEMPLATES,
                              PROPERTIES, f"<Texts>{texts}</Texts>".encode())
    return asset_facts.Reader(files, rules).book()


BOOKS = {"1800": lambda: book(asset_facts_1800, lambda guid: "<Text />"),
         "117": lambda: book(asset_facts_117,
                             lambda guid: f"<Text><OasisId>{guid - 100}</OasisId></Text>")}


class FactsTests(unittest.TestCase):
    def test_both_games_name_things_and_leave_out_what_costs_nothing(self):
        for game, make in BOOKS.items():
            with self.subTest(game=game):
                facts = make()["10"]
                self.assertEqual(facts.name, "Brick Factory")
                self.assertEqual(facts.lines, (("Build cost", "1,500 Coins"),
                                               ("Makes", "1 Bricks every 30 s")))

    def test_an_item_goes_on_from_the_one_it_inherits(self):
        for game, make in BOOKS.items():
            with self.subTest(game=game):
                facts = make()["11"]
                self.assertEqual(facts.name, "Better Factory")
                self.assertEqual(dict(facts.lines)["Build cost"], "1,500 Coins, 3 Bricks")
                self.assertIn("Makes", dict(facts.lines))

    def test_an_empty_list_takes_away_what_the_entry_inherits(self):
        for game, rules in (("1800", asset_facts_1800), ("117", asset_facts_117)):
            with self.subTest(game=game):
                parts = (asset(10, "Factory", COST),
                         asset(11, "", "<Cost><Costs /></Cost>", base=10),
                         asset(12, "", "<Cost />", base=10))
                files = asset_facts.Files(f"<Assets>{''.join(parts)}</Assets>".encode(),
                                          TEMPLATES, PROPERTIES, b"<Texts />")
                reader = asset_facts.Reader(files, rules)
                counts = [len(reader.entry(guid).items("Cost/Costs"))
                          for guid in ("10", "11", "12")]
                self.assertEqual((counts[1], counts[2]), (0, counts[0]))

    def test_the_entry_says_where_to_find_the_asset(self):
        for game, make in BOOKS.items():
            with self.subTest(game=game):
                found = make()
                self.assertEqual({guid: dict(facts.entry)["GUID"]
                                  for guid, facts in found.items()}, {guid: guid for guid in found})
                self.assertIn("Template", dict(found["10"].entry))

    def test_defaults_count_only_for_what_an_object_has(self):
        self.assertEqual([label for label, _text in BOOKS["1800"]()["13"].lines], ["Build cost"])

    def test_a_skin_has_the_lines_of_its_building(self):
        for game, make in BOOKS.items():
            with self.subTest(game=game):
                found = make()
                self.assertEqual(found["12"].lines,
                                 (("Skin of", "Brick Factory"),) + found["10"].lines)

    def test_a_kept_book_is_read_again_only_for_other_files(self):
        with tempfile.TemporaryDirectory() as folder:
            path, made = os.path.join(folder, "facts.pkl"), []

            def make():
                made.append(1)
                return {"10": asset_facts.Facts("A", "", (("Storage", "5"),))}
            first = asset_facts.kept(path, "v1", make)
            self.assertEqual(asset_facts.kept(path, "v1", make), first)
            self.assertEqual(len(made), 1)
            asset_facts.kept(path, "v2", make)
            self.assertEqual(len(made), 2)
            with open(path, "wb") as file:
                file.write(b"broken")
            self.assertEqual(asset_facts.kept(path, "v2", make), first)

    def test_a_cfg_is_told_which_variation_it_is_and_how_to_replace_it(self):
        for game, made in BOOKS.items():
            with self.subTest(game):
                found = made()
                records = [{"guid": "13", "template": "Statue"}]
                (label, text, patch), = [line for line in asset_facts.of_records(
                    found, records, "A.cfg").entry if line[0] == "Variation"]
                self.assertEqual((label, text), ("Variation", "1 of 1"))
                node = ET.fromstring(patch)
                self.assertEqual((node.get("GUID"), node.get("Path")),
                                 ("13", "/Values/Object/Variations/Item[1]/Filename"))
                self.assertEqual(node.findtext("Filename"), "a.cfg")
                other = asset_facts.of_records(found, records, "b.cfg")
                self.assertNotIn("Variation", [line[0] for line in other.entry])

    def test_the_copy_that_117_opens_is_the_variation_its_assets_name(self):
        shared, listed = "shared/base/graphics/x/x.cfg", "data/base/graphics/x/x.cfg"
        self.assertEqual(asset_variations.lines(
            "1", (listed,), cfg_twins.source_name(shared, "117"))[0][1], "1 of 1")
        self.assertEqual(asset_variations.lines(
            "1", (listed,), cfg_twins.source_name(shared, "1800")), ())

    def test_only_the_variations_an_entry_lists_itself_can_be_patched(self):
        entry = asset_facts.Entry("1", [ET.fromstring("<Values />"), ET.fromstring(
            "<Values><Object><Variations><Item><Filename>a.cfg</Filename></Item>"
            "</Variations></Object></Values>")], [], str, str)
        self.assertEqual(asset_variations.files(entry), ())
        listed = asset_variations.lines("1", ("a.cfg", "", "c.cfg"), "c.cfg")
        self.assertEqual(listed[0][1], "3 of 3")
        self.assertIn("Item[3]/", listed[0][2])

    def test_a_cfg_that_assets_xml_does_not_name_has_the_facts_of_its_object(self):
        texts = {"data/a.cfg": "<Config><FileName>data/part.cfg</FileName></Config>",
                 "data/b.cfg": "<FileName>data\\Part.cfg</FileName><FileName>x.rdm</FileName>"}
        facts = asset_facts.Facts("House", "", (("Residents", "Patricians"),))
        for game, opened in (("117", "shared/part.cfg"), ("1800", "data/part.cfg")):
            with self.subTest(game):
                known = cfg_hosts.index(texts, lambda file: texts.get(file, ""), game)
                hosts = cfg_hosts.of(known, opened, game)
                self.assertEqual(hosts, ["data/a.cfg", "data/b.cfg"])
                self.assertEqual(cfg_hosts.of(known, "data/other.cfg", game), [])
                found = asset_facts_shelf._of_hosts({"1": facts._replace(lines=()), "2": facts}, [
                    (host, [{"guid": guid, "template": "T"}])
                    for host, guid in zip(hosts, ("1", "2"))])
                self.assertEqual((found.name, found.lines), ("", (
                    ("Part of", "House and 1 more", "House"),
                    ("Placed by", "b.cfg", "data/b.cfg")) + facts.lines))
        self.assertIsNone(asset_facts_shelf._of_hosts({}, [("data/a.cfg", [])]))
        self.assertEqual(cfg_hosts.lines("data/a.cfg", "", 0), (("Part of", "a.cfg", "data/a.cfg"),))

    def test_a_cfg_placed_through_others_belongs_to_the_nearest_objects(self):
        def placing(*files):
            return "".join(f"<FileName>data/{file}.cfg</FileName>" for file in files)
        texts = {"data/a.cfg": placing("room"), "data/b.cfg": placing("room", "chair"),
                 "data/room.cfg": placing("chair", "lamp"), "data/lamp.cfg": placing("room")}
        for game in ("117", "1800"):
            with self.subTest(game):
                known = cfg_hosts.index(["data/a.cfg", "data/b.cfg"],
                                        lambda file: texts.get(file, ""), game)
                self.assertEqual(cfg_hosts.of(known, "data/lamp.cfg", game),
                                 ["data/a.cfg", "data/b.cfg"])
                self.assertEqual(cfg_hosts.of(known, "data/chair.cfg", game), ["data/b.cfg"])

    def test_the_asset_that_names_the_object_comes_first(self):
        bare = asset_facts.Facts("bare", "", (), (("GUID", "3"),))
        five, six = (bare._replace(name=name, description="said", entry=())
                     for name in ("five", "six"))
        known = {"3": bare, "5": five, "6": six}
        records = [{"guid": "4", "template": "Prop"}, {"guid": "6", "template": "X"},
                   {"guid": "5", "template": "Y"}]
        chosen = asset_facts.of_records(known, [{"guid": "3", "template": "Z"}, *records])
        self.assertEqual((chosen.name, chosen.entry), ("six", (("Same CFG", "3, 5", "3, 5"),)))
        self.assertEqual(asset_facts.of_records(known, [{"guid": "3", "template": "Z"}]), bare)
        self.assertIsNone(asset_facts.of_records(known, None))


if __name__ == "__main__":
    unittest.main()
