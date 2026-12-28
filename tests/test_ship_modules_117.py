"""Anno 117 modular ships: the hull CFG is invisible, the asset holds the ship.

User report: "many HOF skins are missing" (HoF Skin Ship 01 Syrah, GUID 90967).
"""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import anno_asset_browser as browser_module  # noqa: E402
import package_glb  # noqa: E402
import ship_modules_117  # noqa: E402

HULL = "data/s/hull.cfg"


def cfgs(*names):
    return "<CfgVariations>" + "".join(
        f"<Item><CfgFile>data/s/{name}.cfg</CfgFile></Item>" for name in names) + "</CfgVariations>"


def place(dummy, takes):
    return (f"<Item><CfgDummyName>{dummy}</CfgDummyName>"
            f"<SupportsModuleSlots>{takes}</SupportsModuleSlots></Item>")


def module(kind, dummy, *indexes, default=0, unit=""):
    items = "".join(f"<Item><AtHullIndex>{index}</AtHullIndex></Item>" if index else "<Item />"
                    for index in indexes)
    return (f"<{kind}><DefaultModuleCount>{default}</DefaultModuleCount>"
            f"<PreplacedVisualModules>{items}</PreplacedVisualModules>"
            f"<CfgPlacement><CfgSlotDummy>{dummy}</CfgSlotDummy></CfgPlacement>{unit}</{kind}>")


def crew(element, *dummies):
    return (f"<UnitElementPlacement><LinkedUnitElement>{element}</LinkedUnitElement>"
            "<LinkedUnitDummies>" + "".join(f"<Item>{dummy}</Item>" for dummy in dummies)
            + "</LinkedUnitDummies></UnitElementPlacement>")


PROPERTIES = ("<Properties><DefaultContainerValues><ShipModuleConfig><ModulePlacement>"
              "<PlacementType>FrontBackAlternating</PlacementType></ModulePlacement>"
              "</ShipModuleConfig></DefaultContainerValues></Properties>")


OWNER = ("<ShipModuleOwner><HullConfig><HullPlacements>"
         + place("front", "Mast;Archers") + place("middle_1", "Mast;Cosmetic")
         + place("middle_2", "Cosmetic") + place("back", "Cosmetic")
         + "</HullPlacements></HullConfig><ShipModulesConfig>"
         + module("Mast", "sail_slot", 1) + module("Cosmetic", "center_slot", 0, 1, 2, 3)
         + module("Archers", "center_slot", default=1, unit=crew(
             "8", "<UnitDummy>a_1</UnitDummy>", "<UnitDummy>a_2</UnitDummy>",
             "<UnitDummy>a_2</UnitDummy><AlwaysHide>1</AlwaysHide>",
             "<UnitDummy>gone</UnitDummy><AllowDynamicPlacement>1</AllowDynamicPlacement>",
             "<UnitDummy>lost</UnitDummy>"))
         + "</ShipModulesConfig></ShipModuleOwner>")


def look(name):
    return ("<ShipRenderConfiguration><Variations><Item><HullConfig><HullPlacements>"
            f"<Nose>{cfgs(name + '_front')}</Nose><Deck><ModuleTypeOverwrites><Item>"
            f"<RequiredModuleType>Mast;Archers</RequiredModuleType>{cfgs(name + '_mast_deck')}"
            f"</Item></ModuleTypeOverwrites>{cfgs(name + '_deck')}</Deck>"
            f"<Rear>{cfgs(name + '_back')}</Rear></HullPlacements></HullConfig>"
            f"<ModuleConfig><ModulesPlacement><Mast>{cfgs(name + '_sail')}</Mast>"
            f"<Archers>{cfgs(name + '_tower')}</Archers>"
            "<Cosmetic><HullTypeOverwrites><Item><ForHullTypes>Rear</ForHullTypes>"
            f"{cfgs(name + '_tent')}</Item></HullTypeOverwrites>{cfgs(name + '_cargo', 'other')}"
            "</Cosmetic></ModulesPlacement></ModuleConfig></Item></Variations>"
            "</ShipRenderConfiguration>")


ASSETS = ("<Assets><Asset><Template>NavalUnit</Template><Values><Standard><GUID>1</GUID>"
          "<Name>Flagship</Name></Standard><Object><Variations><Item>"
          f"<Filename>{HULL}</Filename></Item></Variations><Skins><SkinList><Item>"
          "<SkinAssetGuid>2</SkinAssetGuid></Item></SkinList></Skins></Object>"
          f"{look('own')}{OWNER}</Values></Asset>"
          "<Asset><Template>Skin</Template><Values><Standard><GUID>2</GUID><Name>Syrah</Name>"
          f"</Standard><Skin><SkinVariations><Item><FileName>{HULL}</FileName></Item>"
          f"</SkinVariations></Skin>{look('syrah')}</Values></Asset>"
          "<Asset><Template>Skin</Template><Values><Standard><GUID>3</GUID></Standard><Skin>"
          "<SkinVariations><Item><FileName>data/s/house.cfg</FileName></Item></SkinVariations>"
          "</Skin><ShipRenderConfiguration /></Values></Asset>"
          "<Asset><Values><Standard><GUID>7</GUID></Standard><LinkedElement /><BaseElement><Visual>"
          "<Models><Item><ModelPath>data/s/archer.cfg</ModelPath></Item></Models></Visual>"
          "</BaseElement></Values></Asset><Asset><BaseAssetGUID>7</BaseAssetGUID><Values><Standard>"
          "<GUID>8</GUID></Standard><LinkedElement /><BaseElement /></Values></Asset>"
          "<Asset><Values><Standard><GUID>9</GUID></Standard><ShipModuleConfig><ModulePlacement>"
          "<Mast><PlacementPriority>4</PlacementPriority></Mast>"
          "<Cosmetic><PlacementPriority>-100</PlacementPriority></Cosmetic>"
          "</ModulePlacement></ShipModuleConfig></Values></Asset></Assets>")


def ifo(**dummies):
    return "<Info>" + "".join(
        f"<Dummy><Name>{name}</Name><Position><xf>{x}</xf><yf>{y}</yf><zf>0</zf></Position>"
        "<Rotation><xf>0</xf><yf>0</yf><zf>0</zf><wf>1</wf></Rotation></Dummy>"
        for name, (x, y) in dummies.items()) + "</Info>"


IFOS = {HULL: ifo(front=(3, 0), middle_1=(1, 0), middle_2=(-1, 0), back=(-3, 0)),
        "data/s/syrah_front.cfg": ifo(center_slot=(0, 1), a_2=(0.25, 0)),
        "data/s/syrah_tower.cfg": ifo(a_1=(0, 2)),
        "data/s/syrah_mast_deck.cfg": ifo(sail_slot=(0.5, 2)),
        "data/s/syrah_deck.cfg": ifo(center_slot=(0, 1)),
        "data/s/syrah_back.cfg": ifo()}


def index():
    return browser_module._asset_guid_index_from_xml(
        ASSETS.encode(), [HULL, "data/s/house.cfg"])[0]


class ShipModuleTests(unittest.TestCase):
    def built(self, guid="2", properties=PROPERTIES):
        ships = ship_modules_117.ships(index()[HULL])
        ship = next(entry for entry in ships if entry["guid"] == guid)
        return ship_modules_117.assemble(HULL, ship, ships, lambda cfg: IFOS.get(cfg, ""),
                                         properties)

    def test_a_skin_is_built_from_its_own_files_on_the_places_of_its_ship(self):
        pieces, _notes = self.built()
        self.assertEqual([(piece.cfg[7:-4], piece.world[12:14]) for piece in pieces], [
            ("syrah_front", [3, 0]), ("syrah_tower", [3, 1]),
            ("archer", [3, 3]), ("archer", [3.25, 1]), ("syrah_mast_deck", [1, 0]), ("syrah_sail", [1.5, 2]),
            ("syrah_deck", [-1, 0]), ("syrah_cargo", [-1, 1]), ("syrah_back", [-3, 0])])

    def test_what_is_left_out_is_named(self):
        _pieces, notes = self.built()
        self.assertEqual(notes, ["Archers unit at front: no dummy lost",
                                 "Cosmetic at back: no dummy center_slot"])

    def test_without_the_games_rules_only_the_hull_is_shown(self):
        pieces, notes = self.built(properties="")
        self.assertEqual([piece.cfg[7:-4] for piece in pieces],
                         ["syrah_front", "syrah_deck", "syrah_deck", "syrah_back"])
        self.assertIn("NOT FOUND", notes[0])

    def test_only_ships_keep_a_ship_record(self):
        self.assertIsNone(index()["data/s/house.cfg"][0]["ship"])

    def test_a_skin_no_ship_lists_uses_the_first_ship_of_its_hull(self):
        ships = ship_modules_117.ships(index()[HULL])
        lone = dict(ships[1], guid="9")
        self.assertEqual(ship_modules_117.owner_of(lone, ships)["guid"], "1")


def ship_asset(guid, base="", owner="", render="", cfg=""):
    link = (f"<Object><Variations><Item><Filename>{cfg}</Filename></Item></Variations></Object>"
            if cfg else "")
    return (f"<Asset><BaseAssetGUID>{base}</BaseAssetGUID><Values><Standard><GUID>{guid}</GUID>"
            f"<Name>ship {guid}</Name></Standard>{link}<ShipModuleOwner>{owner}</ShipModuleOwner>"
            f"<ShipRenderConfiguration>{render}</ShipRenderConfiguration></Values></Asset>")


def kept(number, changes=""):
    return (f"<Item><VectorElement><InheritedIndex>{number}</InheritedIndex></VectorElement>"
            f"{changes}</Item>")


class InheritedShipTests(unittest.TestCase):
    """Most 117 ships name no hull of their own: it is their base asset's."""

    def ship(self, *assets, guid):
        data = ("<Assets>" + "".join(assets) + ship_asset("1", cfg=HULL, owner=(
            "<HullConfig><HullPlacements>" + place("front", "Mast") + place("back", "Rows")
            + "</HullPlacements></HullConfig>"), render=(
                "<Variations><Item><Hull>old</Hull><Sail>old</Sail></Item></Variations>"))
            + "</Assets>")
        found, _stats = browser_module._asset_guid_index_from_xml(data.encode(), [HULL])
        return {entry["guid"]: entry for entry in ship_modules_117.ships(found[HULL])}.get(guid)

    def test_a_ship_without_a_file_is_listed_under_its_base_ships_hull(self):
        found = self.ship(ship_asset("3", base="2"), ship_asset("2", base="1"), guid="3")
        self.assertEqual((found["name"], found["ship"]["owner"].count("CfgDummyName")),
                         ("ship 3", 4))

    def test_a_list_keeps_the_numbered_items_and_drops_the_others(self):
        owner = ("<HullConfig><HullPlacements>" + kept(1, "<ShipBoneLink>b</ShipBoneLink>")
                 + place("new", "Mast") + "</HullPlacements></HullConfig>")
        found = self.ship(ship_asset("2", base="1", owner=owner), guid="2")["ship"]["owner"]
        self.assertNotIn("front", found)
        self.assertLess(found.index("back"), found.index("<ShipBoneLink>b"))
        self.assertLess(found.index("<ShipBoneLink>b"), found.index("new"))

    def test_a_changed_part_leaves_its_neighbours_alone(self):
        render = "<Variations>" + kept(0, "<Sail>own</Sail>") + "</Variations>"
        found = self.ship(ship_asset("2", base="1", render=render), guid="2")["ship"]["render"]
        self.assertIn("<Hull>old</Hull><Sail>own</Sail>", found)

    def test_a_prebuilt_ship_is_not_put_together(self):
        empty = "<HullConfig><HullPlacements /></HullConfig>"
        self.assertIsNone(self.ship(ship_asset("2", base="1", owner=empty), guid="2"))

    def test_ships_based_on_each_other_end(self):
        self.assertIsNone(self.ship(ship_asset("2", base="3"), ship_asset("3", base="2"),
                                    guid="2"))


class ShipBoneTests(unittest.TestCase):
    def piece(self, bone):
        block = "<Position.x>2</Position.x>"
        world = package_glb.orient_matrix(block)
        return ship_modules_117.Piece("a.cfg", world, "Nose", bone, ((world, block),))

    def test_a_piece_moves_with_the_hulls_bone_and_stands_where_it_stood(self):
        names = {4: ["other"], 7: ["root", "half"]}.get
        chain = ship_modules_117.bone_chain(self.piece("half"), [(0, 4), (1, 7)], names)
        self.assertEqual((chain[0]["host"], chain[0]["link"].hash),
                         (7, package_glb.bone_hash("half")))
        self.assertEqual(package_glb.place_configs(chain[0]["parent"], chain[1]["configs"]),
                         self.piece("half").world)

    def test_its_lights_follow_the_same_bone(self):
        chain = ship_modules_117.bone_chain(self.piece("half"), [(1, 7)], lambda _p: ["half"])
        self.assertEqual(ship_modules_117.carrier(chain, "half"),
                         {"placement": 7, "name": "half", "carrier": True})
        self.assertIsNone(ship_modules_117.carrier((), "half"))

    def test_without_that_bone_it_stands_still(self):
        for bone in ("", "gone"):
            self.assertEqual(
                ship_modules_117.bone_chain(self.piece(bone), [(1, 7)], lambda _p: ["half"]), ())


class ShipPackageTests(unittest.TestCase):
    def browser(self, game):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game=game)
        texts = {HULL: "<Models></Models>"}
        for piece in ("front", "mast_deck", "sail", "deck", "cargo", "back"):
            for name in ("own", "syrah"):
                texts[f"data/s/{name}_{piece}.cfg"] = (
                    "<Models><Config><ConfigType>MODEL</ConfigType>"
                    f"<FileName>data/s/{name}_{piece}.rdm</FileName></Config></Models>")
        browser.entries = {path: ("x.rda", path) for path in texts}
        browser.entries.update({path[:-4] + ".rdm": ("x.rda", path) for path in texts})
        browser.entries.update({cfg[:-4] + ".ifo": ("x.rda", cfg) for cfg in IFOS})
        browser._read_bytes = lambda _archive, cfg: IFOS[cfg].encode()
        browser._read_entry = lambda path: texts.get(path, "")
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._dep_reports = {}
        browser._package_turret_mounts = lambda _cfg, _trace="": []
        browser._asset_guid_index_for_game = lambda *_a, **_k: (index(), "ready", "", "")
        return browser

    def placed(self, game, guid=None):
        browser = self.browser(game)
        if guid:
            browser._ship_choice = (HULL, guid)
        with mock.patch.object(browser_module, "_dbg"), \
                mock.patch("shader_sources.current_game", lambda: game):
            return [row[0][7:-4] for row in browser._collect_cfg_package_nodes(HULL)]

    def test_the_first_ship_shows_until_a_skin_is_picked(self):
        self.assertIn("own_front", self.placed("117"))
        self.assertEqual({name.split("_")[0] for name in self.placed("117", "2")}, {"syrah"})

    def test_1800_mounts_no_ship_pieces(self):
        self.assertEqual(self.placed("1800"), [])

    def test_the_picker_lists_the_ships_of_the_hull(self):
        browser = self.browser("117")
        self.assertEqual(browser._viewer_ship_choices(HULL), {
            "choices": [("Flagship (1)", "1"), ("Syrah (2)", "2")], "current": "1"})
        self.assertIsNone(browser._viewer_ship_choices("data/s/house.cfg"))

    def test_a_picked_ship_is_not_another_ships_cached_package(self):
        browser = self.browser("117")
        browser._asset_cache_fingerprint = "f"
        keys = set()
        for guid in ("1", "2"):
            browser._ship_choice = (HULL, guid)
            keys.add(browser._package_mesh_cache_key(HULL))
        self.assertEqual(len(keys), 2)


if __name__ == "__main__":
    unittest.main()
