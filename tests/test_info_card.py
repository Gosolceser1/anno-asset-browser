"""The card about an object: its goods with their pictures, and its folding sections."""
import os
import sys
import tkinter as tk
import unittest
from collections import Counter
from tkinter import ttk
from types import SimpleNamespace
from unittest import mock

sys.path[:0] = [os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"),
                os.path.dirname(os.path.abspath(__file__))]

import asset_facts  # noqa: E402
import asset_facts_117  # noqa: E402
import asset_facts_1800  # noqa: E402
import asset_icons  # noqa: E402
import clicked_facts  # noqa: E402
import exploded_card  # noqa: E402
import exploded_labels  # noqa: E402
import exploded_tool  # noqa: E402
import goods_line  # noqa: E402
import late_picture  # noqa: E402
import model_parts  # noqa: E402
import part_facts  # noqa: E402
import part_titles  # noqa: E402
import piece_card  # noqa: E402
import texture_strip  # noqa: E402
import tooltip  # noqa: E402
from clicked_facts import Line  # noqa: E402
from exploded_card import GAP, Section  # noqa: E402
from exploded_layout import LAYERS, Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from test_exploded_view import model  # noqa: E402

COST = (("20", "Timber", "wood.png"), ("40", "Bricks", ""), ("3", "Steel", "steel.png"))
LINES = (goods_line.GoodsLine("Build cost", asset_facts.in_words(COST), COST),
         GAP, Section("Asset"), ("GUID", "7"), ("Template", "Factory"),
         GAP, Section("Files"), ("CFG", "a.cfg", "data/a.cfg"), ("Sequences", "1000"))


def factory(rules):
    """The Facts of a factory of two goods, one of them without an icon."""
    def asset(guid, name, values):
        return (f"<Asset><Template>T</Template><Values><Standard><GUID>{guid}</GUID>{name}</Standard>"
                f"<Text><OasisId>{guid}</OasisId></Text>{values}</Values></Asset>")
    item = "<Item><{0}>{1}</{0}><Amount>{2}</Amount></Item>"
    assets = "<Assets>" + asset(9, "", (
        "<Object><Variations><Item><Filename>a.cfg</Filename></Item></Variations></Object><Cost><Costs>"
        + item.format("Ingredient", 1, 1500) + item.format("Ingredient", 2, 3) + "</Costs></Cost>"
        "<FactoryBase><CycleTime>30</CycleTime><FactoryOutputs>" + item.format("Product", 2, 1)
        + "</FactoryOutputs></FactoryBase>")) + asset(
            1, "<IconFilename>data/ui/coins.png</IconFilename>", "") + asset(2, "", "") + "</Assets>"
    tag = "GUID" if rules is asset_facts_1800 else "LineId"
    texts = "".join(f"<Text><{tag}>{guid}</{tag}><Text>{name}</Text></Text>"
                    for guid, name in ((1, "Coins"), (2, "Bricks"), (9, "Kiln")))
    return asset_facts.Reader(asset_facts.Files(
        assets.encode(), b"<Templates/>", b"<Properties/>", f"<T>{texts}</T>".encode()),
        rules).book()["9"]


class GoodsTests(unittest.TestCase):
    def test_each_game_gives_the_goods_with_their_icons(self):
        for rules in (asset_facts_117, asset_facts_1800):
            with self.subTest(rules.__name__):
                facts = factory(rules)
                self.assertEqual(dict(facts.goods), {
                    "Build cost": (("1,500", "Coins", "data/ui/coins.png"), ("3", "Bricks", "")),
                    "Makes": (("1", "Bricks", ""),)})
                for line in goods_line.of(facts):
                    self.assertTrue(line.text.startswith(asset_facts.in_words(line.goods)))

    def test_who_asks_for_an_icon_hears_that_there_is_none(self):
        store = asset_icons.IconStore(lambda _key: None, lambda _function: None)
        done, absent = mock.Mock(), mock.Mock()
        with mock.patch.object(asset_icons.threading, "Thread"):
            store.give("x", done, absent)
        store._ready("x", None)
        store.give("x", done, absent)
        self.assertEqual((done.call_count, absent.call_count), (0, 2))


class CardTests(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as error:
            self.skipTest(str(error))
        self.root.withdraw()
        self.addCleanup(self.root.destroy)
        opened = mock.patch.object(exploded_card.Card, "opened", [])
        opened.start()
        self.addCleanup(opened.stop)
        self.viewer = viewer = tk.Frame(self.root)
        viewer.canvas = canvas = tk.Canvas(viewer)
        canvas.winfo_width, canvas.winfo_height = lambda: 2000, lambda: self.high
        viewer.colors, viewer._label_style, viewer.on_icon = {"fg": "#ffffff"}, "TLabel", None
        viewer.on_texture, viewer.large_texture = None, mock.Mock()
        viewer.render, viewer._flash_hint = mock.Mock(), mock.Mock()
        viewer._auto_hide = mock.Mock(covers=lambda: self.covered)
        self.high, self.covered = 2000, 0
        self.card = exploded_card.Card(viewer)
        self.card._place = lambda: None

    def labels(self):
        def below(widget):
            for child in widget.winfo_children():
                if isinstance(child, ttk.Label) and (
                        child.winfo_manager() != "grid" or child.grid_info()):
                    yield child
                yield from below(child)
        return list(below(self.card._frame))

    def texts(self):
        return [text for label in self.labels() if (text := str(label.cget("text")).strip())]

    def test_a_shut_section_shows_its_first_line_and_a_click_opens_it(self):
        self.card.show(("Kiln", "", LINES))
        self.assertIn("GUID 7", self.texts())
        self.assertNotIn("Factory", self.texts())
        self.card._fold("Asset")
        self.assertIn("Factory", self.texts())
        self.assertNotIn("1000", self.texts())
        self.card._fold("Asset")
        self.assertNotIn("Factory", self.texts())

    def test_an_opened_section_stays_open_for_the_next_object(self):
        self.card.show(("Kiln", "", LINES))
        self.card._fold("Files")
        other = exploded_card.Card(self.viewer)
        other._place = lambda: None
        self.card = other
        other.show(("Mill", "", LINES))
        self.assertIn("1000", self.texts())

    def test_in_full_screen_it_stands_above_the_player_bar(self):
        del self.card._place
        content = "Kiln", "", LINES
        self.card.show(content)
        at, (wide, high) = int(self.card._frame.place_info()["y"]), self.card.size()
        self.covered = 45
        self.card.show(content)
        self.assertEqual(int(self.card._frame.place_info()["y"]), at - 45)
        self.assertEqual(self.card.size(), (wide, high + 45))
        with mock.patch.object(self.card._frame, "place") as place:
            self.card.show(content)         # as in every frame
        place.assert_not_called()

    def test_the_opened_sections_are_those_of_the_last_run(self):
        settings = {"card_sections": ["Files", 7, "Files"], "theme": "dark"}
        exploded_card.Card.remember_in(settings)
        self.card.show(("Kiln", "", LINES))
        self.assertIn("1000", self.texts())
        self.card._fold("Files")
        self.card._fold("Asset")
        self.assertEqual(settings, {"card_sections": ["Asset"], "theme": "dark"})
        for damaged in ({}, {"card_sections": "Files"}, {"card_sections": None}):
            exploded_card.Card.remember_in(damaged)
            self.assertEqual(damaged, {"card_sections": []})

    def test_a_low_picture_keeps_the_titles_and_says_why_nothing_opens(self):
        self.card.show(("Kiln", "", LINES))
        self.high = (self.card._frame.winfo_reqheight() + 2) / exploded_card.MOST_HIGH
        self.card._fold("Files")
        self.assertNotIn("1000", self.texts())
        self.assertIn("CFG a.cfg", self.texts())
        self.viewer._flash_hint.assert_called_once_with(exploded_card.TOO_LOW.format("Files"))

    def test_the_copy_of_a_shut_line_is_without_its_label(self):
        said = exploded_card._with_label
        self.assertEqual(said(("GUID", "7"), "Asset"), ("GUID", "GUID 7", "7"))
        self.assertEqual(said(("CFG", "a.cfg", "data/a.cfg"), "Files")[2], "data/a.cfg")
        self.assertEqual(said(("Model", "a.rdm"), "Model")[1], "a.rdm")     # not said twice

    def test_a_good_without_a_picture_is_named(self):
        self.viewer.on_icon = lambda icon, _done, absent, _size: icon == "steel.png" and absent()
        self.card.show(("Kiln", "", LINES))
        said = self.texts()
        self.assertIn("20", said)               # its picture is still being read
        self.assertIn("40 Bricks", said)        # the files name none
        self.assertIn("3 Steel", said)          # the archives do not have it

    def test_a_piece_shows_its_textures_and_offers_its_material(self):
        asked = []
        self.viewer.on_texture = lambda named, _done, absent, _size: (
            asked.append(named), named[1] == PATHS[2] and absent())
        self.card._copy = mock.Mock()
        self.card.show(("roof", "", PIECE))
        said = self.texts()
        self.assertEqual(asked, list(TEXTURES))
        self.assertEqual(said[1:5], ["diff", "norm", texture_strip.NOT_SHIPPED, "mask"])
        self.assertIn("Copy this material for a CFG (2 lines)", said)
        self.assertIn("roof.rdm", said)                 # beside "Model", shut
        self.assertNotIn("P4h", said)
        self.assertEqual(said.count("18"), 1)

    def test_without_pictures_the_textures_are_named(self):
        self.card.show(("roof", "", PIECE))
        self.assertIn("roof_diff.psd\nroof_norm.psd\nroof_mask.psd", self.texts())
        self.card.show(("roof", "", tuple(exploded_card._in_brief(PIECE))))
        self.assertIn("roof_diff.psd and 2 more", self.texts())

    def test_of_very_many_textures_the_first_are_shown_and_the_others_counted(self):
        self.viewer.on_texture, self.card._copy = mock.Mock(), mock.Mock()
        many = tuple(("a.cfg", f"data/x/wall{number}_diff.psd") for number in range(11))
        self.card.show(("roof", "", (texture_strip.TexturesLine("Textures", "", many),)))
        self.assertEqual(self.viewer.on_texture.call_count, texture_strip.MOST)
        rest = next(label for label in self.labels() if str(label.cget("text")) == "and 3 more")
        rest.event_generate("<Button-1>")
        self.card._copy.assert_called_once_with("\n".join(path for _cfg, path in many[8:]))

    def test_the_card_grows_with_the_scale_of_the_screen(self):
        self.viewer.on_texture, sides = mock.Mock(), []
        for scale in (1, 1.5):
            self.root.tk.call("tk", "scaling", scale * 96 / 72)
            card = exploded_card.Card(self.viewer)
            card._place = lambda: None
            card.show(("roof", "", PIECE))
            sides.append(self.viewer.on_texture.call_args[0][3])
        self.assertAlmostEqual(sides[1] / sides[0], 1.5, delta=0.03)

    def test_a_low_picture_has_no_room_for_a_single_texture_either(self):
        self.viewer.on_texture = mock.Mock()
        alone = texture_strip.TexturesLine("Textures", "roof_diff.psd", TEXTURES[:1])
        self.card.show(("roof", "", tuple(exploded_card._in_brief((alone,)))))
        self.assertIn("roof_diff.psd", self.texts())
        self.viewer.on_texture.assert_not_called()

    def test_a_click_shows_a_texture_large_and_one_on_its_name_copies_its_path(self):
        self.viewer.on_texture, self.card._copy = mock.Mock(), mock.Mock()
        tips = []
        with mock.patch.object(texture_strip, "ToolTip", side_effect=lambda *said: tips.append(
                tooltip.ToolTip(*said))):
            self.card.show(("roof", "", PIECE))
        for tip in tips[2:4]:               # of the second picture and of its name
            tip.tip = tk.Toplevel(self.root)
            tip.widget.event_generate("<ButtonPress-1>")
            self.assertIsNone(tip.tip)
        self.assertEqual([tip.text.splitlines() for tip in tips[2:4]], [
            [PATHS[1], texture_strip.ENLARGE], [PATHS[1], texture_strip.COPY]])
        self.viewer.large_texture.show.assert_called_once_with(PIECE[0], 1)
        self.card._copy.assert_called_once_with(PATHS[1])


PATHS = tuple(f"data/x/roof_{kind}.psd" for kind in ("diff", "norm", "mask"))
TEXTURES = tuple(("data/x/a.cfg", path) for path in PATHS)
PIECE = piece_card.lines((
    (Line("Model", "roof.rdm", "data/x/roof.rdm"), Line("Placed by", "a.cfg", "data/a.cfg")),
    (Line("Triangles", "18"), Line("Vertices", "P4h")),
    (Line("Material", "tiles"), Line("CFG block", "copy", "<Config>\n</Config>"),
     Line("Texture size", "64 × 64"), Line("Sharpness", "30 pixels per tile")),
    (Line("Textures", "roof_diff.psd\nroof_norm.psd\nroof_mask.psd", "\n".join(PATHS)),)),
    (("Size", "3 × 1"), ("Walls", "not cut")), (Line("On a slope", "bends"),), TEXTURES)


def named(*surfaces, file="", other=(), object_names=("farm_01", "Farm")):
    """PartLabels of one piece whose materials, from 1 up, are *surfaces*: ``(name, the
    name in the file)``, the largest first. They are on the model *file*, only those
    with a number in *other* are on a cage."""
    paths = {number: "x/cage.rdm" if number in other else file
             for number in range(1, len(surfaces) + 1)}
    viewer = SimpleNamespace(model=SimpleNamespace(
        material_info={number: {"model_path": path} for number, path in paths.items()}))
    labels = exploded_labels.PartLabels(viewer, None)
    labels.call(*object_names, path="data/graphics/buildings/farm_01.cfg")
    labels.name(exploded_labels.Names(
        [Counter({exploded_labels.PartLabels.short_name(file): 1})], [Counter()],
        [Counter({number: 100 - number for number in paths})],
        names={number: name for number, (name, _exact) in enumerate(surfaces, 1)},
        exact={number: exact for number, (_name, exact) in enumerate(surfaces, 1)},
        paths={exploded_labels.PartLabels.short_name(path): path for path in paths.values()}))
    return labels


class ClickedTests(unittest.TestCase):
    ROOF, WALL = ("roof shingles", "pbr_roof_shingles"), ("wall plaster", "pbr_wall_plaster")

    def test_a_surface_that_does_not_name_its_floor_has_its_own_name(self):
        for title, surfaces, clicked, said in (
                ("5 · roof shingles", (self.ROOF, self.WALL), 2, "wall plaster"),
                ("5 · roof shingles", (self.ROOF, self.WALL), 1, ""),
                ("5 · roof shingles", (self.WALL, self.ROOF), 2, ""),    # it is seen most
                ("6 · ceramic rooftiles", (("ceramic rooftiles", ""), ("roof", "")), 2, "roof"),
                ("1 · plnt_ut_sesame", (("sesame", "plnt_ut_sesame"), self.WALL), 1, ""),
                ("2 · production_03", (("cloth", "cloth_01"), self.WALL), 1, "cloth"),
                ("4 · wood", (("wood", ""), ("farm", "pbr_farm")), 2, "pbr_farm"),
                ("2 · barn t03", (("barn t03 colony", "barn_t03_colony01"), self.WALL), 1, ""),
                ("4 · wood", (("wood", ""), ("", "")), 2, ""),      # it has no name at all
                ("flag", (("cloth", ""),), 1, "")):                 # all of it is one
            with self.subTest(title, clicked=clicked):
                self.assertEqual(named(*surfaces).title_of_surface(clicked, [0], title), said)

    def test_floors_whose_names_all_start_alike_are_called_without_that(self):
        epona = ("epona roof", "epona_roof"), ("epona wall", "epona_wall")
        self.assertEqual(named(*epona).title_of_surface(1, [0], "3 · roof"), "")
        self.assertEqual(named(*epona, ("roof", "")).title_of_surface(1, [0], "3 · roof"),
                         "epona roof")

    def test_a_surface_that_reaches_into_a_floor_from_another_has_a_name_there(self):
        for walls in (1, 2):
            clicked, labels = 1 + walls, named(self.ROOF, *walls * [self.WALL])
            del labels._names.surface[0][clicked]       # its triangles count for the other floor
            self.assertEqual(labels.title_of_surface(clicked, [0], "5 · roof shingles"),
                             "wall plaster")
        labels = named(self.ROOF, self.ROOF)
        del labels._names.surface[0][2]
        self.assertEqual(labels.title_of_surface(2, [0], "5 · roof shingles"), "")

    def test_most_of_a_thing_with_its_own_file_is_called_after_that(self):
        atlas, beams = ("prop", "prop_atlas_4k"), ("heavy beams", "heavy_beams")
        cage = named(atlas, beams, file="x/cage.rdm")
        self.assertEqual([cage.title_of_surface(clicked, [0], "cage") for clicked in (1, 2)],
                         ["", "heavy beams"])
        broom = named(beams, atlas, file="x/broom.rdm")
        self.assertEqual(broom.title_of_surface(2, [0], "broom"), "")
        self.assertEqual(broom.title_of_surface(2, [0], "1 · heavy beams"), "prop_atlas_4k")
        yard = named(self.WALL, atlas, beams, file="x/yard.rdm", other=(2, 3))
        self.assertEqual([yard.title_of_surface(clicked, [0], "cage") for clicked in (2, 3)],
                         ["", "heavy beams"])
        meadow = named(("bush", "bush_02"), beams, file="x/farm_01.rdm")
        self.assertEqual(meadow.title_of_surface(1, [0], "Farm"), "bush")   # the whole object
        man = named(("skin", ""), ("trousers", ""), file="x/inhabitants/miner.rdm")
        self.assertEqual(man.title_of_surface(2, [0], "miner"), "")

    def test_the_card_tells_about_the_surface_and_where_it_is(self):
        floors = [((0, 0, 0), (4, 3, 4)), ((0, 3.01, 0), (4, 6, 4))]
        info = {number: {"material_name": name, "model_path": "x/farm_01_lod0.rdm"}
                for number, name in ((1, "old_stone"), (2, "window_frames"))}
        made = model((1, 1, floors), (1, 2, [((1, 1, 3.9), (2, 2, 4.1))]), material_info=info)
        split = model_parts.split(made)
        tool = exploded_tool.ExplodedTool(mock.Mock(
            model=made, explosion=Explosion(split, LAYERS), lods_of=None, engine_files=None))
        tool.direction = LAYERS
        tool.labels.call("farm_01", "Farm")
        tool.labels.name(exploded_labels.names_of(made, split))
        tool._clicked, tool._material = (0, 0), 1
        title, below, lines = tool._about_place(0, 0)
        self.assertEqual((title, below), ("1 · old stone", ""))
        self.assertIn("Size", [line[0] for line in lines if line])
        tool._material = 2
        title, below, lines = tool._about_place(0, 0)
        self.assertEqual((title, below), ("window frames", "on 1 · old stone"))
        said = {line[0]: line[1] for line in lines if line and not isinstance(line, Section)}
        self.assertEqual(said["Triangles"].split()[0], "12")
        self.assertNotIn("Size", said)          # that of the floor is not the surface's
        tool._outlined = frozenset((1, 2))      # a row of the parts tree: the whole floor
        title, _below, lines = tool._about_place(0, 0)
        self.assertEqual(title, "1 · old stone")
        self.assertIn(("Material", "old stone, window frames", "old stone\nwindow frames"), lines)

    def test_the_triangles_of_a_floor_are_those_of_its_surfaces(self):
        tower = [((0, 0, 0), (4, 12, 4))]
        windows = [((1, height, 3.9), (2, height + 1, 4.1)) for height in (1, 4, 7, 10)]
        made = model((1, 1, tower), (1, 2, windows), (2, 1, tower))
        split = model_parts.split(made)
        names = exploded_labels.names_of(made, split)
        for pieces in ([piece] for piece in range(len(split.boxes))):
            whole = sum(names.triangles[piece] for piece in pieces)
            self.assertEqual(whole, sum(part_facts.surface_triangles(made, split, pieces, each)
                                        for each in part_facts.materials(names, pieces)))


class ObjectTests(unittest.TestCase):
    ENTRY = ("GUID", "7"), ("Template", "House")

    def said(self, about, **ifo):
        made = model((1, 1, [((0, 0, 0), (4, 3, 4))]), source_path="data/x/farm_01.cfg",
                     material_info={1: {"material_name": "wall"}}, anno_ifo=ifo)
        split = model_parts.split(made)
        tool = exploded_tool.ExplodedTool(mock.Mock(
            model=made, explosion=Explosion(split, LAYERS), has_file=None))
        tool.labels.call("farm_01", about.name if about else "")
        tool.labels.name(exploded_labels.names_of(made, split))
        tool._about, tool._heard = about, True
        return tool._say(None)

    def groups(self, lines):
        return [[line.title if isinstance(line, Section) else line[0] for line in group]
                for group in exploded_card._groups(lines)]

    def test_without_facts_of_the_game_the_measures_are_seen_first(self):
        _title, _below, lines = self.said(asset_facts.Facts("Farm", "", (), self.ENTRY))
        self.assertEqual(self.groups(lines), [
            ["Size"], ["Asset", "GUID", "Template"], ["Model", "Triangles"], ["Files", "CFG"]])

    def test_facts_of_the_game_come_before_the_measures(self):
        facts = asset_facts.Facts("Farm", "", (("Workers", "20"),), self.ENTRY)
        self.assertEqual(self.groups(self.said(facts)[2])[::2],
                         [["Workers"], ["Model", "Size", "Triangles"]])

    def test_what_assets_xml_does_not_name_folds_like_the_others(self):
        title, below, lines = self.said(None)
        self.assertEqual((title, below), ("Farm", exploded_tool.NO_ENTRY))
        self.assertEqual(self.groups(lines), [
            ["Size"], ["Model", "Triangles", "Materials"], ["Files", "CFG"]])


class PieceTests(unittest.TestCase):
    def test_nothing_of_a_piece_is_lost_or_said_twice(self):
        labels = [line[0] for line in PIECE if line != GAP and not isinstance(
            line, (Section, exploded_card.Action))]
        self.assertEqual(sorted(labels), sorted((
            "Textures", "Texture", "Size", "Triangles", "Model", "Vertices", "Walls",
            "On a slope", "Material", "Placed by")))
        self.assertIn(("Texture", "64 × 64, 30 pixels per tile"), PIECE)

    def test_captions_are_what_tells_the_files_apart(self):
        self.assertEqual(texture_strip.captions(("a/wood_diff.psd", "a/wood_norm_0.dds")),
                         ["diff", "norm"])
        self.assertEqual(texture_strip.captions(("a/wood_diff.psd",)), ["wood_diff"])
        for names, said in (
                (("roof_01", "wall_01"), ["roof_01", "wall_01"]),
                (("farm_01_diff", "farm_01_norm", "clothripple01_1404"),    # 1800, cloth
                 ["diff", "norm", "clothripple01_1404"]),
                (("skin_dye_01", "skin_dye_02"), ["skin_dye_01", "skin_dye_02"]),
                (("wall_diff", "wall_norm", "dirt_diff", "dirt_norm"),
                 ["wall_diff", "wall_norm", "dirt_diff", "dirt_norm"])):
            self.assertEqual(texture_strip.captions([f"a/{name}.psd" for name in names]), said)

    def test_captions_of_the_colours_of_several_materials_are_without_their_end(self):
        for names, said in (
                (("egypt_roof_diff", "egypt_wall_diff", "man_diff"), ["roof", "wall", "man"]),
                (("floortile_01_diff",), ["floortile_01"]),
                (("wall_diff", "wall_diff"), ["wall", "wall"]),     # of two folders
                (("sail_diff_01", "sail_diff_02"), ["sail_diff_01", "sail_diff_02"]),
                (("zeus_a_diff", "zeus_b_diff", "zeus_skirt_diff"), ["zeus_a", "zeus_b", "skirt"]),
                (("worker_01_diff", "worker_02_diff", "heavy_06_diff", "garland_opc"),
                 ["worker_01", "worker_02", "heavy_06", "garland_opc"])):
            self.assertEqual(texture_strip.captions(
                [f"a/{name}.psd" for name in names], same_kind=True), said)

    def test_a_plate_that_the_cfg_makes_has_no_model_and_no_made_up_name(self):
        info = {3: {"material_name": "anno_decal", "cfg_path": "x/a.cfg", "vertex_format": "P3f",
                    "diffuse_path": "x/yard_ground_diff.psd"}}
        groups = clicked_facts.groups(mock.Mock(material_info=info, part_runs=()), 3)
        lines = piece_card.lines(groups, (), (), clicked_facts.textures(
            mock.Mock(material_info=info), 3))
        self.assertEqual([line[0] for line in lines if line], [
            "Textures", "Material", "Vertices", "Placement", "Placed by"])
        self.assertEqual(part_titles.surface("anno_decal", "yard_ground_diff"), "yard ground")
        self.assertEqual(part_titles.as_in_the_file("anno_decal", "yard_ground_diff"),
                         "yard_ground")

    def test_what_has_no_height_is_flat(self):
        self.assertEqual(part_facts.size(Box((0, 0, 0), (1, 0.001, 2)), 2)[1], "1.00 × 2.00, flat")
        self.assertEqual(part_facts.size(Box((0, 0, 0), (1, 0.5, 2)))[1], "1.0 × 2.0, 0.5 high")

    def test_what_people_have_on_comes_after_the_rest(self):
        names = mock.Mock(surface=[Counter({1: 5}), Counter({2: 1, 3: 2})], files=["man", "house"],
                          paths={"man": "data/graphics/inhabitants/man_lod0.rdm"})
        names.file_of = lambda pieces: names.files[pieces[0]]
        labels = exploded_labels.PartLabels.__new__(exploded_labels.PartLabels)
        labels._names = names
        self.assertEqual(labels.materials([0, 1]), [3, 2, 1])

    def test_a_picture_stands_in_the_middle_of_its_room_a_tiny_one_enlarged(self):
        root = tk.Tk()
        self.addCleanup(root.destroy)
        root.withdraw()
        label, tiny = ttk.Label(root), tk.PhotoImage(master=root, width=2, height=1)
        tiny.put("#ff0000", to=(0, 0, 2, 1))
        late_picture.fill(label, "a.png", 11, lambda _file, done, _absent, _size: done(tiny))
        room = label.kept
        self.assertEqual((room.width(), room.height()), (11, 11))
        seen = [y for y in range(11) if not room.transparency_get(5, y)]
        self.assertEqual(seen, [3, 4, 5, 6, 7])

    def test_a_long_caption_takes_two_lines_and_keeps_its_end(self):
        font = mock.Mock(measure=len)
        for name, said in (("diff", "diff"), ("roof_shingles_tier02", "roof_shingles_\ntier02"),
                           ("public_worker_06", "public_\nworker_06"),
                           ("clothripple_of_the_long_kind_1404", "…ipple_of_the_\nlong_kind_1404"),
                           ("averylongnamewithoutparts", "…ewithoutparts")):
            self.assertEqual(texture_strip._in_lines(name, font, 14), said)

    def test_a_part_alone_shows_the_first_texture_of_each_material(self):
        info = {number: {"cfg_path": cfg, "diffuse_path": path} for number, (cfg, path) in enumerate((
            ("a.cfg", "x/wall_diff.psd"), ("b.cfg", "x/roof_diff.psd"), ("b.cfg", "x/wall_diff.psd"),
            ("b.cfg", "data/engine/white.psd")))}
        model = mock.Mock(material_info=info)
        shown = clicked_facts.first_textures(model, (1, 0, 2, 3))
        self.assertEqual([path for _cfg, path in shown], ["x/roof_diff.psd", "x/wall_diff.psd"])
        lines = piece_card.lines_alone("kiln", (("Walls", "not cut"),), (
            ("Size", "3 × 1"), ("Starts at", "2.0 above the ground"), ("Triangles", "9"),
            ("Materials", "roof, wall", "roof\nwall"), ("Textures", "roof_diff, wall_diff", ""),
            ("Also", "cloth in the wind")), shown)
        self.assertEqual(lines[0].text, "roof_diff.psd\nwall_diff.psd")
        self.assertEqual([line[0] for line in lines[1:] if line], [
            "Size", "Triangles", "Model", "Model", "Starts at", "Walls", "Material", "Material",
            "Also"])

    def test_the_card_and_the_3d_view_find_the_same_file_of_a_texture(self):
        """A path that is no path of the archives counts from the CFG that names it."""
        import anno_asset_browser as browser
        tab = mock.Mock(_pick_ref=lambda target, ext: f"{target}|{ext}" if ext == "psd" else "")
        for path, found in (("Data/x/roof.psd", "data/x/roof.psd|psd"),
                            ("maps/roof.psd", "data/house/maps/roof.psd|psd")):
            self.assertEqual(browser.AssetBrowser._texture_file(tab, "data/house/a.cfg", path), found)


if __name__ == "__main__":
    unittest.main()
