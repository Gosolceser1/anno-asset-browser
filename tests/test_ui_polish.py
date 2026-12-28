"""Small UI polish contracts testable without launching the full app."""
import os
import sys
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module  # noqa: E402
import anno_rda_gui as gui_module  # noqa: E402
import outliner_panel  # noqa: E402
import report_dialog  # noqa: E402


class _Tree:
    def __init__(self):
        self.n = 0
        self.items = {}
        self.children = {}

    def delete(self, *items):
        for item in items:
            self.children.pop(item, None)
            self.items.pop(item, None)
            for kids in self.children.values():
                if item in kids:
                    kids.remove(item)

    def get_children(self, item=""):
        return list(self.children.get(item, ()))

    def insert(self, parent, index, text="", values=(), open=False):
        self.n += 1
        item = f"I{self.n}"
        self.items[item] = {"text": text, "values": list(values),
                            "parent": parent, "open": open}
        self.children.setdefault(parent, []).append(item)
        return item

    def set(self, item, column, value=None):
        if value is None:
            return self.items[item]["values"][("eye", "tris").index(column)]
        self.items[item][column] = value

    def item(self, item, **options):
        self.items[item].update(options)


class OutlinerFilterTests(unittest.TestCase):
    def _panel(self, query=""):
        panel = object.__new__(outliner_panel.OutlinerPanel)
        panel.tree = _Tree()
        panel.viewer = SimpleNamespace(
            hidden_materials=set(),
            show_ifo=SimpleNamespace(get=lambda: False),
            selected_material=None,
            model=SimpleNamespace(
                materials=[0, 1, 2],
                material_names={},
                material_info={
                    0: {"material_name": "Wood", "model_path": "a.rdm",
                        "shader_name": "default"},
                    1: {"material_name": "Glass", "model_path": "a.rdm",
                        "shader_name": "glass"},
                    2: {"material_name": "Stone", "model_path": "b.rdm",
                        "shader_name": "pbr"},
                },
                triangles=[((0, 0, 0), (1, 0, 0), (0, 1, 0)),
                           ((0, 0, 0), (1, 0, 0), (0, 1, 0)),
                           ((0, 0, 0), (1, 0, 0), (0, 1, 0))],
                anno_ifo=None,
            ),
        )
        panel._filter_var = SimpleNamespace(get=lambda: query)
        panel._filter_clear_btn = None
        panel._item_material = {}
        panel._material_item = {}
        panel._file_items = {}
        panel._item_ifo = {}
        panel._ifo_root = None
        panel._tris = {}
        panel.sync_selection = mock.Mock()
        panel.refresh()
        return panel

    def test_empty_filter_shows_every_file_and_material(self):
        panel = self._panel("")
        self.assertEqual(len(panel._material_item), 3)
        self.assertEqual(len(panel._file_items), 2)

    def test_filter_matches_material_and_shader_names(self):
        panel = self._panel("glass")
        names = [panel.tree.items[item]["text"]
                 for item in panel._material_item.values()]
        self.assertEqual(names, ["Glass"])
        file_items = [panel.tree.items[item] for item in panel._file_items]
        self.assertEqual([item["text"] for item in file_items], ["a"])
        self.assertTrue(file_items[0]["open"])

        panel = self._panel("default")
        self.assertEqual(
            [panel.tree.items[item]["text"]
             for item in panel._material_item.values()],
            ["Wood"])

    def test_filter_with_no_match_empties_the_tree(self):
        panel = self._panel("no-such-material")
        self.assertEqual(panel._material_item, {})
        self.assertEqual(panel._file_items, {})


class PartsPanelTests(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        self.root.withdraw()
        files = ("a/lamp_01.rdm", "a/lamp_02.rdm",
                 "a/a_very_long_name_of_a_module_nobody_can_read_here_roof.rdm")
        self.viewer = SimpleNamespace(
            hidden_materials=set(), selected_material=None, render=lambda: None,
            model=SimpleNamespace(
                materials=[0, 1, 2], material_names={}, anno_ifo=None,
                material_info={at: {"model_path": path} for at, path in enumerate(files)},
                triangles=[(0, 0, 1)] * 2 + [(0, 0, 0), (0, 0, 2), (0, 0, 2), (0, 0, 2)]))
        self.panel = outliner_panel.OutlinerPanel(self.root, self.viewer)

        def hide(hidden):
            self.viewer.hidden_materials = set(hidden)
            self.panel.hidden_changed()

        def select(material):
            self.viewer.selected_material = material
            self.panel.sync_selection()
        self.viewer.set_hidden, self.viewer.select_material = hide, select

    def rows(self):
        tree = self.panel.tree
        return [tree.item(item, "text") for item in tree.get_children()]

    def off(self, button):
        return button.instate(["disabled"])

    def test_names_say_what_differs_and_long_ones_keep_their_end(self):
        self.assertEqual(self.rows()[:2], ["lamp 01", "lamp 02"])
        self.assertRegex(self.rows()[2], "^very.*….*roof$|^a very.*….*roof$")
        self.assertEqual(outliner_panel.file_titles(["a/roof_lod0.rdm", "b/roof_lod1.rdm", ""]),
                         ["roof (1)", "roof (2)", ""])

    def test_the_decal_under_an_object_is_its_ground(self):
        self.viewer.model.material_info[2] = {"cfg_path": "a/lamp_01.cfg",
                                              "material_name": "anno_decal"}
        self.panel.refresh()
        self.assertEqual(self.rows(), ["lamp 01", "lamp 02", "ground"])
        self.assertEqual([outliner_panel.row_name(self.viewer.model, at) for at in (0, 2)],
                         ["lamp", "ground"])

    def test_a_heading_sorts_and_a_second_click_goes_back(self):
        plain = self.rows()
        self.panel._sort_by("tris")
        self.assertEqual([row[-2:] for row in self.rows()], ["of", "02", "01"])
        self.panel._sort_by("tris")
        self.assertEqual(self.rows(), plain)

    def test_buttons_and_count_follow_what_can_be_done(self):
        panel = self.panel
        self.assertEqual(panel._count.cget("text"), "3 parts")
        self.assertTrue(self.off(panel._only_button) and self.off(panel._all_button))
        self.viewer.select_material(1)
        self.assertFalse(self.off(panel._only_button))
        panel.isolate_selected()
        self.assertEqual(self.viewer.hidden_materials, {0, 2})
        self.assertFalse(self.off(panel._all_button))
        tree = panel.tree
        self.assertEqual([bool(tree.item(item, "tags")) for item in tree.get_children()],
                         [True, False, True])
        panel.isolate_selected()
        self.assertEqual(self.viewer.hidden_materials, set())
        panel._toggle_selected()
        self.assertEqual(self.viewer.hidden_materials, {1})
        panel._filter_var.set("lamp")
        panel.refresh()
        self.assertEqual(panel._count.cget("text"), "2 of 3 parts")
        panel._filter_var.set("zzz")
        panel.refresh()
        self.assertEqual(panel._count.cget("text"), "No part matches")


class CheckMarkTests(unittest.TestCase):
    LOOK = dict(size=20, fill="#000000", line="#888888", accent="#0000ff", mark="#ffffff",
                off_fill="#111111", off_mark="#555555", track="#777777", off_track="#333333")

    def test_a_chosen_box_has_the_accent_and_a_mark_and_others_not(self):
        import check_marks
        look = check_marks.Look(**self.LOOK)
        for box in (True, False):
            for chosen in (True, False):
                mark = check_marks.picture(look, box=box, chosen=chosen)
                self.assertEqual(mark.size, (20, 20))
                red, _green, blue, _alpha = mark.getpixel((10, 3))
                self.assertLess(red, 9)
                self.assertEqual(blue > 240, chosen)
                white = any(colour[:3] > (200, 200, 200) for _n, colour in mark.getcolors(400))
                self.assertEqual(white, chosen)

    def test_the_marks_can_be_set_again_and_changed(self):
        import check_marks
        from tkinter import ttk
        try:
            root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(root.destroy)
        root.withdraw()
        style = ttk.Style(root)
        style.theme_use("clam")
        widths = []
        for size in (20, 20, 40):
            check_marks.apply(root, style, check_marks.Look(**{**self.LOOK, "size": size}), gap=5)
            box = ttk.Checkbutton(root, text="Ag")
            widths.append(box.winfo_reqwidth())
        self.assertEqual(widths[0], widths[1])
        self.assertEqual(widths[2] - widths[0], 20)
        # ttk drags a scale by its knob, which it knows by the element's name.
        scale = ttk.Scale(root, from_=0, to=1, value=0.5, length=200)
        scale.pack()
        root.geometry("-3000-3000")
        root.deiconify()
        root.update()
        height = scale.winfo_height() // 2
        self.assertTrue(scale.identify(100, height).endswith("slider"))
        self.assertTrue(scale.identify(10, height).endswith("trough"))


class ThemePolishTests(unittest.TestCase):
    def test_asset_row_palettes_follow_the_app_theme(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(theme="light")
        self.assertIs(browser._row_palette(), browser.ROW_COLORS_LIGHT)
        browser.app.theme = "contrast"
        self.assertIs(browser._row_palette(), browser.ROW_COLORS_CONTRAST)
        browser.app.theme = "dark"
        self.assertIs(browser._row_palette(), browser.ROW_COLORS)

    def test_report_dialog_palette_uses_the_theme(self):
        colors = {"bg": "#ffffff", "log_bg": "#f4f4f4", "fg": "#111111",
                  "soft": "#555555", "ok": "#0a0", "warn": "#a60"}
        palette = report_dialog._palette(colors)
        self.assertEqual(palette["bg"], "#ffffff")
        self.assertEqual(palette["panel"], "#f4f4f4")
        self.assertEqual(palette["fg"], "#111111")
        self.assertEqual(palette["ok"], "#0a0")

    def test_report_dialog_open_path_reports_failure_instead_of_raising(self):
        with mock.patch.object(report_dialog.os, "startfile",
                               side_effect=OSError("denied"), create=True):
            message = report_dialog._open_path("missing-report.txt")
        self.assertIn("Could not open", message)

    def test_tooltip_hide_tolerates_a_tip_already_destroyed(self):
        tip = object.__new__(gui_module.ToolTip)
        tip.tip = mock.Mock()
        tip.tip.destroy.side_effect = tk.TclError("gone")
        tip.hide()
        self.assertIsNone(tip.tip)

    def test_log_line_tags_classify_errors_and_warnings(self):
        self.assertEqual(gui_module.App._log_line_tag("12:00 ERROR boom"),
                         ("log_err",))
        self.assertEqual(gui_module.App._log_line_tag("Traceback (most recent call last):"),
                         ("log_err",))
        self.assertEqual(gui_module.App._log_line_tag("12:00 WARN slow"),
                         ("log_warn",))
        self.assertEqual(gui_module.App._log_line_tag("12:00 INFO done"), ())

    def test_xml_previews_are_detected_by_extension_or_content(self):
        self.assertTrue(browser_module._is_xml_preview("a/b/building.cfg",
                                                       "<Config/>"))
        self.assertTrue(browser_module._is_xml_preview("a/b/effect.rdp",
                                                       "  <Effect/>"))
        self.assertTrue(browser_module._is_xml_preview("unknown.txt",
                                                       "<?xml version='1.0'?>"))
        self.assertFalse(browser_module._is_xml_preview("a/b/notes.txt",
                                                        "plain text"))
        self.assertFalse(browser_module._is_xml_preview(
            "a/b/out.txt", "Dependency summary for: x"))
        self.assertFalse(browser_module._is_xml_preview("a/b/a.cfg", ""))

    def test_dependency_text_uses_line_column_tag_indices(self):
        class FakeText:
            def __init__(self):
                self.tags = {}

            def tag_configure(self, *args, **kwargs):
                pass

            def tag_add(self, tag, *indices):
                self.tags.setdefault(tag, []).extend(indices)

        text = ("Dependency summary for: /x.cfg\n"
                "Scope: direct cfg references only\n"
                "Resolved entries (1):\n"
                "[cfg] data/x.cfg\n"
                "    Archive: data.rda  ·  Size: 10 B\n")
        widget = FakeText()
        browser_module.AssetBrowser._format_dependency_text(
            widget, text, dark=True)
        indices = [i for spans in widget.tags.values() for i in spans]
        self.assertTrue(indices)
        self.assertTrue(all("+" not in index for index in indices))
        self.assertIn("dep_title", widget.tags)

    def test_log_flusher_uses_a_real_thread_even_when_thread_is_patched(self):
        import debug_tools

        class FakeThread:
            def __init__(self, target=None, daemon=None):
                self.target = target
                self.daemon = daemon
                self.started = False

            def start(self):
                self.started = True

        saved_flusher = list(debug_tools._FLUSHER)
        saved_thread = debug_tools._REAL_THREAD
        try:
            debug_tools._FLUSHER.clear()
            debug_tools._REAL_THREAD = FakeThread
            with mock.patch.object(debug_tools.threading, "Thread",
                                   side_effect=AssertionError("patched Thread must not run the flusher")):
                debug_tools._ensure_flusher()
            self.assertEqual(len(debug_tools._FLUSHER), 1)
            self.assertTrue(debug_tools._FLUSHER[0].started)
            self.assertTrue(debug_tools._FLUSHER[0].daemon)
        finally:
            debug_tools._FLUSHER[:] = saved_flusher
            debug_tools._REAL_THREAD = saved_thread


class CleanBarTests(unittest.TestCase):
    def test_info_bar_leaves_out_what_needs_no_attention(self):
        text, notes = browser_module.AssetBrowser._format_preview_info_bar(
            "54,010 triangles\nPARTIAL 32/33 placed · 1 missing · 0 unsupported\n"
            "Asset identity · 2 asset GUID links; see Dependencies")
        self.assertEqual(text, "54,010 triangles  |  PARTIAL 32/33 placed · 1 missing")
        self.assertEqual(notes, 0)

    def test_selected_part_is_short_with_the_rest_as_detail(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.mesh_viewer = SimpleNamespace(model=SimpleNamespace(material_info={0: {
            "material_name": "&lt;Default&gt;", "shader_id": 8,
            "model_path": "a/ship.rdm", "diffuse_path": "a/ship_diff.psd"}}))
        browser.action_hint = mock.Mock()
        browser._mesh_part(0)
        shown = browser.action_hint.configure.call_args.kwargs
        self.assertEqual(shown["text"], "Selected: <Default> · ship")
        self.assertIn("ShaderID 8", shown["detail"])

    def test_view_menu_part_actions_need_a_part(self):
        import viewer_menu
        try:
            root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(root.destroy)
        root.withdraw()
        viewer = mock.Mock(selected_material=None, hidden_materials=set(),
                           colors={"fg": "#eeeeee", "dis_fg": "#111111"})
        for name in ("perspective", "wireframe", "show_overlays", "show_outliner",
                     "back_faces", "face_orientation"):
            setattr(viewer, name, tk.BooleanVar(root))
        viewer.grid_look = tk.StringVar(root)
        menu = tk.Menu(root, tearoff=False)
        viewer_menu.fill_view(menu, viewer, levels=(), plays=False, markers=False, plot=False,
                              ground=False, apart=False, paint=lambda _menu: None)

        def states():
            root.tk.call(menu.cget("postcommand"))
            return [str(menu.entrycget(label, "foreground"))
                    for label in ("Hide the selected part", "Show all parts")]

        self.assertEqual(states(), ["#111111", "#111111"])
        viewer.selected_material, viewer.hidden_materials = 1, {2}
        self.assertEqual(states(), ["#eeeeee", "#eeeeee"])

    def test_light_menu_names_the_studio_light_in_use(self):
        import viewer_menu
        try:
            root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(root.destroy)
        root.withdraw()
        viewer = mock.Mock(studio_world=tk.StringVar(root, "Game"),
                           shading_mode=tk.StringVar(root, "rendered"),
                           edge_smoothing=tk.BooleanVar(root), post_fx=tk.BooleanVar(root))
        menu = tk.Menu(root, tearoff=False)
        viewer_menu.fill_light(menu, viewer, worlds=(("Game", "Game Night"), ("City", "Night")),
                               night_note="", paint=lambda _menu: None)

        def labels():
            root.tk.call(menu.cget("postcommand"))
            return [menu.entrycget(index, "label") for index in range(3, 6)]

        self.assertEqual(labels(), ["Game day", "Game night", "Studio light"])
        viewer.studio_world.set("City")
        self.assertEqual(labels()[2], "Studio light: City")

    def test_a_click_beside_the_simple_drawing_deselects(self):
        import mesh_viewer
        viewer = object.__new__(mesh_viewer.MeshViewer)
        viewer._gl, viewer._hit_map = None, (1, 1, 1, 1, [-1])
        viewer.selected_material, viewer.select_material = 3, mock.Mock()
        viewer._click(0, 0)
        viewer.select_material.assert_called_once_with(None)

    def test_a_click_beside_the_asset_deselects(self):
        import mesh_viewer
        viewer = object.__new__(mesh_viewer.MeshViewer)
        viewer.selected_material, viewer.outliner, viewer.exploded = 3, None, mock.Mock()
        viewer._gl = mock.Mock(pick=mock.Mock(return_value=None))
        viewer.exploded = mock.Mock()
        viewer.render = viewer.on_select = mock.Mock()
        viewer.on_deselect = mock.Mock()
        viewer._click(1, 1)
        self.assertIsNone(viewer.selected_material)
        viewer.on_deselect.assert_called_once_with()

    def test_full_screen_bar_goes_only_when_the_mouse_rests_on_the_picture(self):
        from auto_hide_bar import REST_SECONDS, should_hide
        self.assertTrue(should_hide(REST_SECONDS, True))
        self.assertFalse(should_hide(REST_SECONDS, False))
        self.assertFalse(should_hide(REST_SECONDS / 2, True))

    def test_changed_extract_options_are_named(self):
        import extract_options
        usual = dict(overwrite="always (overwrite)", convert="keep .dds", alpha="none",
                     delete_dds=False, verify=False, unpack_a7m=False, dry_run=False)
        self.assertEqual(extract_options.changed_options(**usual), [])
        # Without a conversion .dds files are never deleted.
        self.assertEqual(extract_options.changed_options(**{**usual, "delete_dds": True}), [])
        self.assertEqual(
            extract_options.changed_options(**{**usual, "convert": "png", "delete_dds": True}),
            ["textures to png", "deletes .dds"])

    def test_no_font_is_asked_for_by_a_name_only_tk_knows(self):
        # ("TkDefaultFont", 9) is read as a family and drawn in Arial.
        folder = os.path.join(ROOT, "app")
        for name in os.listdir(folder):
            if name.endswith(".py") and name != "ui_fonts.py":
                with open(os.path.join(folder, name), encoding="utf-8") as source:
                    self.assertNotRegex(source.read(), r'font=\("Tk\w+Font",', name)

    def test_hidden_filters_are_counted_on_their_check_box(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.folder_var = SimpleNamespace(get=lambda: "data/base")
        browser.archive_var = SimpleNamespace(get=lambda: "(all archives)")
        browser.advanced_check = mock.Mock()
        browser._count_filters()
        browser.advanced_check.configure.assert_called_once_with(text="Filters (1)")

    def test_a_folded_filter_can_be_ended_by_its_tag(self):
        root = self._root()
        browser = object.__new__(browser_module.AssetBrowser)
        browser.colors = {}
        browser.filter_tags = tk.Frame(root)
        browser.folder_var = tk.StringVar(root, "data/base/graphics/roman/buildings/production")
        browser.archive_var = tk.StringVar(root, browser_module.ALL_ARCHIVES_LABEL)
        browser.advanced_var = tk.BooleanVar(root, False)
        browser._apply_folder = mock.Mock()
        browser._show_filter_tags()
        tag, = browser.filter_tags.winfo_children()
        self.assertEqual(str(tag.cget("text")), "Folder: …/roman/buildings/production  ×")
        tag.invoke()
        self.assertEqual(browser.folder_var.get(), browser_module.ALL_FOLDERS_LABEL)
        browser._apply_folder.assert_called_once_with()
        browser._show_filter_tags()
        self.assertEqual(browser.filter_tags.winfo_children(), [])

    def test_a_copied_picture_has_transparency_and_a_plain_form(self):
        import io
        import struct
        import clip_image
        from PIL import Image
        image = Image.new("RGBA", (3, 2), (10, 20, 30, 0))
        image.putpixel((0, 0), (200, 100, 50, 255))
        (name, png), (kind, dib) = clip_image.formats(image)
        self.assertEqual((name, kind), ("PNG", clip_image.CF_DIB))
        self.assertEqual(Image.open(io.BytesIO(png)).getpixel((1, 1))[3], 0)
        size, bits = struct.unpack("<I", dib[:4])[0], struct.unpack("<H", dib[14:16])[0]
        self.assertEqual((size, bits), (40, 24))
        plain = Image.open(io.BytesIO(b"BM" + struct.pack("<IHHI", 14 + len(dib), 0, 0, 54) + dib))
        self.assertEqual([plain.getpixel(at) for at in ((0, 0), (1, 1))],
                         [(200, 100, 50), (255, 255, 255)])

    def test_every_shortcut_group_is_shown_once(self):
        import shortcuts_dialog
        shown = sorted(index for column in shortcuts_dialog.COLUMNS for index in column)
        self.assertEqual(shown, list(range(len(shortcuts_dialog.GROUPS))))

    def test_game_texts_are_read_as_xml_writes_them(self):
        texts = browser_module.game_texts_from_xml(
            b"<Text><GUID>12</GUID><Text>Food &amp; Drink Venue</Text></Text>")
        self.assertEqual(texts, {"12": "Food & Drink Venue"})

    def test_missing_game_offers_to_choose_its_folder(self):
        app = SimpleNamespace(install_path=None)
        app.browse_install = lambda: setattr(app, "install_path", "C:/Anno")
        with mock.patch.object(gui_module.ask, "choose", return_value=None):
            self.assertFalse(gui_module.App.need_install(app))
        with mock.patch.object(gui_module.ask, "choose", return_value=True):
            self.assertTrue(gui_module.App.need_install(app))

    def test_scene_places_are_never_minus_zero(self):
        import scene_panel
        self.assertEqual([scene_panel.shown_metres(v) for v in (-0.0, -0.0001, 6.0, -2.5)],
                         ["0", "0", "6", "-2.5"])

    def test_recent_objects_are_listed_once_and_per_game(self):
        import recent_assets
        settings = {"recent": "damaged"}
        for path in ("a.cfg", "b.cfg", "A.cfg"):
            recent_assets.add(settings, "117", path, path.upper())
        self.assertEqual(recent_assets.listed(settings, "117"),
                         [("A.cfg", "A.CFG"), ("b.cfg", "B.CFG")])
        self.assertEqual(recent_assets.listed(settings, "1800"), [])
        for number in range(20):
            recent_assets.add(settings, "117", f"{number}.cfg", "x")
        self.assertEqual(len(recent_assets.listed(settings, "117")), recent_assets.KEPT)

    def test_quick_find_ranks_names_that_begin_with_the_query(self):
        import quick_find
        entries = [quick_find.Entry(name, where, None) for name, where in (
            ("Big bakery", "Kitchen"), ("Bakery", "Kitchen"), ("Dark", "Theme"))]
        self.assertEqual([e.name for e in quick_find.find("bak", entries)], ["Bakery", "Big bakery"])
        self.assertEqual([e.name for e in quick_find.find("theme dark", entries)], ["Dark"])
        self.assertEqual(quick_find.find("nothing", entries), [])

    def test_job_bar_says_how_far_and_how_it_ended(self):
        import job_bar
        self.assertEqual(job_bar.progress_text("Extract Bakery", 13, 18, 5),
                         "Extract Bakery · 13 of 18 files · 72 % · 5 s left")
        self.assertEqual(job_bar.progress_text("Dry run", 1200, 0), "Dry run · 1,200 files")
        self.assertEqual([job_bar.time_left(s) for s in (59, 150, 5400)],
                         ["59 s left", "2 min left", "1 h 30 min left"])
        self.assertEqual(job_bar.end_text("Check", 0, False, " · 2 files"), "Done: Check · 2 files")
        self.assertEqual(job_bar.end_text("Check", 1, True), "Stopped: Check")
        self.assertEqual(job_bar.end_text("Check", 1, False), "Ended with problems: Check")

    def test_icon_files_are_found_as_each_game_ships_them(self):
        import asset_icons
        index = {"data/a.cfg": [{"template": ""}, {"template": "X", "icon": "data/ui/Beer.png"}],
                 "data/b.cfg": [{"template": "X", "icon": ""}]}
        self.assertEqual(asset_icons.names(index), {
            "data/a.cfg": "data/ui/Beer.png", "shared/a.cfg": "data/ui/Beer.png"})
        for held in ("data/ui/beer.png", "data/ui/beer_0.dds", "data/ui/beer.dds"):
            self.assertEqual(asset_icons.shipped("data/ui/Beer.png", {held: 1}), held)
        self.assertEqual(asset_icons.shipped("data/ui/Beer.png", {"data/ui/beer_1.dds": 1}), "")
        files = {"data/ui/4k/base/a/beer_0.dds": 1, "data/ui/4k/base/wine_0.dds": 1,
                 "data/ui/8k/base/wine_0.dds": 1}
        found = asset_icons.by_resolution(files)
        self.assertEqual(asset_icons.shipped_117("data/ui/fhd/base/a/Beer.png", files, found),
                         "data/ui/4k/base/a/beer_0.dds")
        self.assertEqual(asset_icons.shipped_117("data/ui/fhd/base/wine.png", files, found), "")

    def test_list_icons_are_for_objects_and_only_while_the_row_stands(self):
        import anno_asset_browser as browser
        import list_icons
        asked = []
        rows = [browser.LIST_HEADER_PREFIX + "0:Kitchen", "data/a.cfg", "data/a_part.rdm"]
        fake = SimpleNamespace(
            _path_at=rows.__getitem__, _member_of={"data/a_part.rdm": "data/a.cfg"},
            give_icon=lambda path, done, size: asked.append(path))
        for index in range(3):
            browser.AssetBrowser._row_icon(fake, index, None)
        self.assertEqual(asked, ["data/a.cfg"])
        drawn = []
        column = SimpleNamespace(_drawing=2, winfo_exists=lambda: True,
                                 create_image=lambda x, y, image: drawn.append((y, image)))
        list_icons.ListIcons._put(column, 1, 10, "late")
        list_icons.ListIcons._put(column, 2, 20, "now")
        self.assertEqual(drawn, [(20, "now")])

    def test_picture_zooms_under_the_pointer_and_stays_in_view(self):
        import image_view
        zoom, left, top = image_view.zoomed(1.0, 10.0, 20.0, 110, 70, 2.0, 0.1)
        self.assertEqual((zoom, left, top), (2.0, -90.0, -30.0))
        self.assertEqual(image_view.zoomed(1.0, 0, 0, 0, 0, 0.01, 0.5)[0], 0.5)
        self.assertEqual(image_view.kept_in_view(-900, 1000, 400), -600)
        self.assertEqual(image_view.kept_in_view(50, 1000, 400), 0)
        self.assertEqual(image_view.kept_in_view(-900, 200, 400), 100)
        self.assertEqual(image_view.fitted(4096, 2048, 1024, 1024), 0.25)
        self.assertEqual(image_view.fitted(16, 16, 1024, 1024), 4.0)

    def test_alpha_is_offered_only_when_it_says_something(self):
        import image_view
        from PIL import Image
        self.assertEqual(image_view.channels(Image.new("RGB", (2, 2))), ["All", "R", "G", "B"])
        self.assertNotIn("A", image_view.channels(Image.new("RGBA", (2, 2), (0, 0, 0, 255))))
        self.assertIn("A", image_view.channels(Image.new("RGBA", (2, 2), (0, 0, 0, 9))))

    def test_pictures_of_one_surface_stand_together_colour_first(self):
        import anno_asset_browser as browser
        names = ["m/roof_metal_0.dds", "m/wall_metal_0.dds", "m/roof_norm_0.dds",
                 "m/roof_diff_0.dds", "m/wall_diff_0.dds"]
        ordered = browser._by_texture_set([(name, None, "", name) for name in names])
        self.assertEqual([item[3] for item in ordered], [
            "m/roof_diff_0.dds", "m/roof_norm_0.dds", "m/roof_metal_0.dds",
            "m/wall_diff_0.dds", "m/wall_metal_0.dds"])
        self.assertEqual(browser.fit_middle("Roman food bread roof", 21, len), "Roman food bread roof")
        self.assertEqual(len(browser.fit_middle("Roman food bread roof", 12, len)), 12)

    def test_thumbnail_of_a_data_map_ignores_its_alpha(self):
        import io
        import anno_asset_browser as browser
        from PIL import Image
        held = io.BytesIO()
        Image.new("RGBA", (8, 8), (200, 100, 0, 0)).save(held, "PNG")
        solid = browser._decode_thumbnail(held.getvalue(), "m/wall_norm_0.png", (1, 2, 3))
        self.assertEqual(solid.getpixel((0, 0)), (200, 100, 0))
        self.assertEqual(solid.anno_source, (8, 8))
        clear = browser._decode_thumbnail(held.getvalue(), "m/wall_diff_0.png", (1, 2, 3))
        self.assertEqual(clear.getpixel((0, 0)), (1, 2, 3))
        small = browser._decode_thumbnail(held.getvalue(), "m/wall_diff_0.png", side=4)
        self.assertEqual((small.size, small.getpixel((0, 0))[3]), ((4, 4), 0))

    def test_internal_names_read_as_words(self):
        import anno_asset_browser as browser
        self.assertEqual(browser._readable_name("tree_beech_02_light"), "Tree beech 02 light")
        self.assertEqual(browser._readable_name("Production Roman_Timber"), "Production Roman_Timber")

    def test_pictures_step_in_the_order_of_the_images_view_and_wrap(self):
        import anno_asset_browser as browser
        b = browser.AssetBrowser.__new__(browser.AssetBrowser)
        b.current_cfg_path = "m/house.cfg"
        b.current_bundle_items = [(n, None, "", n) for n in ("m/a_norm_0.dds", "m/a_diff_0.dds", "m/b_diff_0.dds")]
        self.assertEqual(b._pictures_beside("m/a_diff_0.dds"),
                         ("m/b_diff_0.dds", "m/a_norm_0.dds", "1 of 3"))
        self.assertIsNone(b._pictures_beside("m/other.dds"))

    def test_messages_are_sentences_and_only_work_in_progress_lasts(self):
        import status_line
        self.assertEqual(status_line.sentence("open a 3D model first"), "Open a 3D model first")
        self.assertEqual(status_line.sentence("assets.xml not found"), "assets.xml not found")
        self.assertEqual(status_line.sentence("indexing…"), "Indexing…")
        self.assertTrue(status_line.lasts("Indexing…"))
        self.assertTrue(status_line.lasts("Loading model 2 of 5"))
        self.assertFalse(status_line.lasts("Command copied"))
        self.assertTrue(status_line.problem("Blender did not start: x"))
        self.assertFalse(status_line.problem("Copied path: a/b.cfg"))

    def test_a_message_can_be_clicked_only_while_it_shows(self):
        import status_line
        try:
            root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(root.destroy)
        root.withdraw()
        line, done = status_line.StatusLine(root), mock.Mock()
        line.configure(text="some parts are missing")
        line.act(done)
        self.assertEqual(str(line.cget("style")), "MenuBarWarn.TLabel")
        line._clicked()
        line.configure(text="copied path")
        line._clicked()
        done.assert_called_once_with()
        self.assertEqual((str(line.cget("style")), str(line.cget("cursor"))),
                         ("MenuBarSoft.TLabel", ""))

    def test_a_right_click_offers_what_fits_the_place(self):
        import viewer_menu
        try:
            root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(root.destroy)
        root.withdraw()
        root.colors, root.hidden_materials = {"soft": "#999999"}, set()
        root.show_outliner = tk.BooleanVar(root)
        for name in ("frame_selected", "hide_selected", "isolate_selected", "reset",
                     "show_all_parts", "_on_outliner", "save_render"):
            setattr(root, name, mock.Mock())

        def labels(name):
            menu = viewer_menu.part_menu(root, name, lambda _menu: None)
            return [menu.entrycget(at, "label") for at in range(menu.index("end") + 1)
                    if menu.type(at) != "separator"]
        usual = ["Parts and materials", "Copy picture", "Save picture (PNG)"]
        self.assertEqual(labels("roof"),
                         ["roof", "Zoom to it", "Hide it", "Show only it", *usual])
        root.hidden_materials = {1}
        self.assertEqual(labels(""), ["Reset camera", "Show all parts", *usual])

    def test_opening_a_file_never_hides_it_behind_the_type_filter(self):
        import anno_asset_browser as browser
        self.assertEqual(browser._preset_listing("a/house.cfg"), "All asset files")
        self.assertEqual(browser._preset_listing("a/song.WEM"), "Everything (*)")

    def _root(self):
        try:
            root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(root.destroy)
        root.withdraw()
        return root

    def test_popup_menu_reads_the_menu_as_it_stands(self):
        import popup_menu
        root = self._root()
        menu, child, on = tk.Menu(root, tearoff=0), None, tk.BooleanVar(root, True)
        child = tk.Menu(menu, tearoff=0)
        size = tk.StringVar(root, "b")
        menu.add_command(label="Off", state="disabled")
        menu.add_checkbutton(label="Grid", variable=on, accelerator="G")
        menu.add_separator()
        menu.add_radiobutton(label="A", value="a", variable=size)
        menu.add_radiobutton(label="B", value="b", variable=size)
        menu.add_cascade(label="More", menu=child)
        rows = popup_menu.rows_of(menu)
        self.assertEqual([(row.label, row.key, row.mark, row.usable) for row in rows], [
            ("Off", "", "", False), ("Grid", "G", "✓", True), ("", "", "", False),
            ("A", "", "", True), ("B", "", "●", True), ("More", "", "", True)])
        self.assertIs(rows[5].child, child)
        self.assertEqual(popup_menu.step(rows, None, 1), 1)
        self.assertEqual(popup_menu.step(rows, 1, 1), 3)        # over the separator
        self.assertEqual(popup_menu.step(rows, 5, 1), 1)        # round the end
        self.assertEqual(popup_menu.step(rows, None, -1), 5)

    def test_popup_menu_invokes_and_closes(self):
        import popup_menu
        root = self._root()
        done, closed = [], []
        menu = tk.Menu(root, tearoff=0)
        menu.add_command(label="Go", command=lambda: done.append(1))
        shown = popup_menu.show(menu, 10, 10, on_close=lambda: closed.append(1))
        shown.choose(0)
        shown.use(shown)
        root.update()
        self.assertEqual((done, closed, popup_menu._open), ([1], [1], None))

    def test_popup_menu_stays_on_the_screen(self):
        import popup_menu
        room = (0, 0, 1000, 800)
        self.assertEqual(popup_menu.placed(950, 100, 200, 300, room, 80), (800, 100))
        self.assertEqual(popup_menu.placed(10, 700, 200, 300, room, 680), (10, 380))
        self.assertEqual(popup_menu.placed(10, 200, 200, 700, room, 180), (10, 100))

    def test_sound_file_plays_from_any_place_and_ends_in_silence(self):
        import array
        import sound_output
        import sound_view
        clip = sound_output.Clip(4, array.array("h", [1, 1, 2, 2, 3, 3, 4, 4]))
        feed = sound_view.ClipFeed(clip)
        self.assertEqual(list(feed.render(3)), [1, 1, 2, 2, 3, 3])
        self.assertEqual(list(feed.render(3)), [4, 4, 0, 0, 0, 0])
        self.assertTrue(feed.ended)
        feed.seek(0)
        self.assertFalse(feed.ended)
        from scrub_bar import position
        self.assertEqual([position(0.5, 2.53), position(5, 65), position(65, 3725)],
                         ["0.5 / 2.5 s", "0:05 / 1:05", "1:05 / 1:02:05"])

    def test_text_search_finds_any_case_and_says_when_it_saw_a_part(self):
        import text_find
        self.assertEqual(text_find.places("Tree tree\nTREE", "tree"), [0, 5, 10])
        self.assertEqual(text_find.places("abc", ""), [])
        root = self._root()
        colors = {"hover": "#111111", "accent": "#222222", "accent_fg": "#ffffff"}
        widget = tk.Text(root)
        widget.insert("1.0", "one\ntwo one")
        bar = text_find.FindBar(root, widget, "one\ntwo one", colors, partial=True)
        bar.query.set("ONE")
        bar._search()
        bar.step(1)
        self.assertEqual(bar.count.cget("text"), "2 of 2")
        self.assertEqual([str(i) for i in widget.tag_ranges("found-now")], ["2.4", "2.7"])
        bar.query.set("three")
        bar._search()
        self.assertEqual(bar.count.cget("text"), "Not in the part shown")

    def test_questions_answer_with_the_button_and_none_when_left(self):
        import ask
        root = self._root()
        root.colors = {"bg": "#111111", "fg": "#eeeeee", "soft": "#999999"}

        def answer(do):
            def act():
                window = next(w for w in root.winfo_children() if isinstance(w, tk.Toplevel))
                do(window)
            root.after(50, act)

        def press(label):
            def do(window):
                row = window.winfo_children()[-1]
                next(b for b in row.winfo_children() if b.cget("text") == label).invoke()
            return do

        buttons = (("Go", 1), ("Other", 2), ask.CANCEL)
        for label, value in buttons:
            answer(press(label))
            self.assertEqual(ask.choose(root, "Go?", "", buttons), value)
        answer(lambda window: window.destroy())
        self.assertIsNone(ask.choose(root, "Go?", "", buttons))
        answer(press("Find"))
        self.assertEqual(ask.text(root, "Name", button="Find", initial=" oak "), "oak")
        answer(press("Cancel"))
        self.assertEqual(ask.text(root, "Name", initial="oak"), "")

    def test_extract_names_the_row_not_its_files(self):
        import anno_asset_browser as browser
        b = browser.AssetBrowser.__new__(browser.AssetBrowser)
        b.paths = [browser.LIST_HEADER_PREFIX + "0:Kitchen", "a/bakery_01.cfg", "a/mill.cfg"]
        b._path_at = b.paths.__getitem__
        b._game_identity = {"a/bakery_01.cfg": ("", "", "", "Bakery", "Kitchen", 0)}
        for picked, name in (((1,), "Bakery"), ((0,), "Kitchen"), ((1, 2), "2 objects")):
            b.listbox = mock.Mock(curselection=lambda rows=picked: rows)
            self.assertEqual(b._picked_name(), name)

    def test_long_section_title_is_cut_before_its_count(self):
        import anno_asset_browser as browser
        b = browser.AssetBrowser.__new__(browser.AssetBrowser)
        header = browser.LIST_HEADER_PREFIX + "0:Quest Object Collectible After Building"
        b._sections, b._list_chars = {header: [1, 2]}, 24
        row = b._format_list_row(header)
        self.assertTrue(row.endswith("…  · 2"), row)
        self.assertLessEqual(len(row), 24)

    def test_search_words_reach_display_spellings_and_nothing_else(self):
        import anno_asset_browser as browser
        paths = ("a/pirateoutpost_01.cfg", "a/pirate_ship.cfg", "a/outpost.cfg", "b/warehouse.cfg")
        for query, hits in (("pirate outpost", [True, False, False, False]),
                            ("ware", [False, False, False, True]), ("zzz", [False] * 4)):
            match = browser.asset_query_matcher(query, "1800")
            self.assertEqual([bool(match(path)) for path in paths], hits, query)

    def test_a_file_with_one_part_is_one_row_in_plain_words(self):
        self.assertEqual(outliner_panel.file_title("x/food_bread_mixer_lod0.rdm"),
                         "food bread mixer")
        rows = [("Index", "0"), ("Triangles", "82"), ("Model file", "a/b/c.rdm"),
                ("CFG", "a/b.cfg"), ("Diffuse", "t/wood_diff.dds")]
        self.assertEqual(outliner_panel.usual_properties(rows),
                         [("Triangles", "82"), ("Model", "c.rdm"), ("Texture", "wood_diff.dds")])

    def test_material_names_drop_what_all_of_a_file_share(self):
        self.assertEqual(outliner_panel.part_labels(
            ["pbr_ut_walls_248b7a7e_5", "pbr_ut_props_248b7a7e_2"]), ["walls", "props"])
        self.assertEqual(outliner_panel.part_labels(["a_wood_1", "a_wood_2"]), ["1", "2"])
        self.assertEqual(outliner_panel.part_labels(["wood_1", "wood_2", "tile_1"]),
                         ["wood 1", "wood 2", "tile"])
        self.assertEqual(outliner_panel.part_labels(["<Default>"]), ["<Default>"])

    def test_arrange_shows_changes_by_itself_and_once(self):
        import scene_layout
        import scene_panel
        shown = []
        entries = [scene_layout.SceneEntry("a.cfg", 0.0, 0.0),
                   scene_layout.SceneEntry("b.cfg", 6.0, 0.0)]
        with mock.patch.object(scene_panel, "PAUSE_MS", 1):
            panel = scene_panel.ScenePanel(self._root(), entries, lambda _cfg, _yaw: (-1, 1),
                                           shown.append)
            panel.apply()
            self.assertEqual(shown, [])             # nothing changed yet
            panel._rows[1]["x"].set("8.2")
            panel._rows[1]["z"].set("3")
            panel.after(30, panel.quit)
            panel.mainloop()
            self.assertEqual([(e.x, e.z) for e in shown[0]], [(0.0, 0.0), (8.0, 3.0)])
            self.assertEqual(len(shown), 1)
            panel._rows[0]["x"].set("20")
            panel.close()                           # a waiting change is not lost
        self.assertEqual((len(shown), shown[1][0].x), (2, 20.0))

    def test_focus_ring_stands_around_the_control(self):
        import focus_ring
        self.assertEqual(focus_ring.sides(10, 10, 20, 5),
                         ((7, 7, 26, 2), (7, 16, 26, 2), (7, 7, 2, 11), (31, 7, 2, 11)))

    def test_flat_xml_is_indented_and_otherwise_unchanged(self):
        import re
        import xml_indent
        flat = ('<Config><Type>MAIN</Type>\n<Files><Config a="1"><Name></Name>\n'
                '<Empty/><!-- a <b> -->\n</Config>\n</Files>\n</Config>')
        self.assertTrue(xml_indent.needs_indent(flat))
        text = xml_indent.indented(flat)
        self.assertEqual(text.split("\n"), [
            "<Config>", "  <Type>MAIN</Type>", "  <Files>", '    <Config a="1">',
            "      <Name></Name>", "      <Empty/>", "      <!-- a <b> -->", "    </Config>",
            "  </Files>", "</Config>"])
        self.assertEqual(re.sub(r">\s+<", "><", text), re.sub(r">\s+<", "><", flat))
        self.assertFalse(xml_indent.needs_indent(text))
        self.assertFalse(xml_indent.needs_indent("float4 main() { return 0; }"))

    def test_stored_index_reads_the_same_in_pieces_and_whole(self):
        import pickle
        import zlib
        import index_store
        winner = {f"data/f{n}.cfg": (f"a{n % 3}.rda", n) for n in range(9)}
        with mock.patch.object(index_store, "PIECE", 4):
            self.assertEqual(index_store.unpacked(index_store.packed(winner)), (winner, True))
            whole = zlib.compress(pickle.dumps(winner, protocol=5))
            self.assertEqual(index_store.unpacked(whole), (winner, False))
        self.assertEqual(index_store.suffixes({"a/b.CFG": 1, "a.b/c": 2}), {"cfg"})

    def test_1800_ships_are_named_by_their_own_asset(self):
        import asset_icons
        import ships_1800
        from anno_asset_browser import game_identity_map
        first = {"guid": "101574", "name": "ship_static", "template": "VisualObject",
                 "variation": 9}
        clipper = {"guid": "100441", "name": "Clipper (Trade)", "template": "TradeShip",
                   "variation": 0, "icon": "clipper.png"}
        quest = {"guid": "5", "name": "Skiff", "template": "QuestObject",
                 "variation": 0, "icon": "q.png"}
        index = {"data/clipper.cfg": [first, clipper], "data/boat.cfg": [first, quest]}
        groups = {"TradeShip": "Objects / Vehicles", "QuestObject": "Objects / QuestObjects",
                  "VisualObject": "Objects"}
        own = ships_1800.own_records(index, groups, "1800")
        self.assertEqual(own, {"data/clipper.cfg": clipper})
        self.assertEqual(ships_1800.own_records(index, groups, "117"), {})
        idents = game_identity_map(index, groups, {"100441": "Clipper"}, own)
        self.assertEqual(idents["shared/clipper.cfg"][3], "Clipper")
        self.assertEqual(idents["data/boat.cfg"][3], "Ship static")
        self.assertEqual(asset_icons.names(index, own)["data/clipper.cfg"], "clipper.png")

    def test_misspelled_names_are_guessed(self):
        from near_names import near
        names = ["Bakery", "Brewery", "Ship-of-the-line", "Clipper", "Skin Type01 Clipper",
                 "Fishery", "Small Warehouse"]
        self.assertEqual(near("bakrey", names)[0], "Bakery")
        self.assertEqual(near("cliper", names), ["Clipper", "Skin Type01 Clipper"])
        self.assertEqual(near("smal warehose", names), ["Small Warehouse"])
        self.assertEqual(near("zzzz", names), [])
        self.assertEqual(near("", names), [])

    def test_timeline_keys(self):
        from scrub_bar import key_step
        self.assertEqual(key_step("Right", 10, 100), 11)
        self.assertEqual(key_step("Left", 0.2, 100), 0)
        self.assertAlmostEqual(key_step("Right", 1, 2), 1.1)
        self.assertEqual(key_step("Next", 95, 100), 100)
        self.assertEqual((key_step("Home", 50, 100), key_step("End", 50, 100)), (0, 100))
        self.assertIsNone(key_step("space", 50, 100))

    def test_every_theme_is_readable(self):
        def light(colour):
            parts = [int(colour[at:at + 2], 16) / 255 for at in (1, 3, 5)]
            red, green, blue = (part / 12.92 if part <= 0.04045
                                else ((part + 0.055) / 1.055) ** 2.4 for part in parts)
            return 0.2126 * red + 0.7152 * green + 0.0722 * blue

        def contrast(one, two):
            dark, bright = sorted((light(one), light(two)))
            return (bright + 0.05) / (dark + 0.05)
        for name, colors in gui_module.THEMES.items():
            for text in ("fg", "soft", "ok", "err", "warn"):
                for ground in ("bg", "panel", "log_bg"):
                    with self.subTest(theme=name, text=text, ground=ground):
                        self.assertGreaterEqual(contrast(colors[text], colors[ground]), 4.5)
            self.assertGreaterEqual(contrast(colors["fg"], colors["selected"]), 4.5)
        colors = gui_module.THEMES["contrast"]
        self.assertGreaterEqual(contrast(colors["selected"], colors["log_bg"]), 3)

    def test_extraction_opens_the_folder_of_the_object(self):
        import tempfile
        from result_folder import folder_of
        with tempfile.TemporaryDirectory() as out:
            bread = os.path.join(out, "data", "food", "bread")
            os.makedirs(os.path.join(bread, "maps"))
            self.assertEqual(folder_of(out, ["data/food/bread/bakery.cfg"]), bread)
            self.assertEqual(folder_of(out, ["shared/food/bread/bakery.cfg"]), bread)
            self.assertEqual(folder_of(out, ["data/food/bread/a.cfg", "data/food/bread/maps"]),
                             bread)
            self.assertEqual(folder_of(out, ["data/other/x.cfg"]), out)
            self.assertEqual(folder_of(out, []), out)

    def test_failed_job_says_why(self):
        import job_bar
        why = job_bar.problem_in("error: D:/out is full")
        self.assertEqual(job_bar.end_text("Extract Bakery", 1, False, " · 2 s", why),
                         "Extract Bakery did not finish: D:/out is full")
        self.assertEqual(job_bar.end_text("Extract Bakery", 1, True, "", why),
                         "Stopped: Extract Bakery")
        self.assertEqual(job_bar.problem_in("  [1/2] graphics.rda"), "")

    def test_patched_file_counts_once(self):
        import contextlib
        import io
        import anno_rda_extract as core
        progress = core.Progress("json")
        progress.seen = set()
        with contextlib.redirect_stdout(io.StringIO()):
            for path in ("data/a.dds", "data/b.dds", "data/A.dds"):
                progress.tick(1, 10, path=path)
        self.assertEqual((progress._done, progress.bytes_done), (2, 30))

    def test_settings_survive_a_failed_save(self):
        import tempfile
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "sub", "gui.json")
            with mock.patch.object(gui_module, "settings_path", return_value=path), \
                    mock.patch.object(gui_module.debug_tools, "log"):
                gui_module.save_settings({"theme": "light"})
                gui_module.save_settings({"theme": object()})       # breaks off halfway
                self.assertEqual(gui_module.load_settings(), {"theme": "light"})
            self.assertEqual(os.listdir(os.path.dirname(path)), ["gui.json"])

    def test_without_a_game_nothing_is_read(self):
        from anno_asset_browser import AssetBrowser
        browser = object.__new__(AssetBrowser)
        browser.app = SimpleNamespace(installs=[], install_path=None, game="117")
        browser.scanning = browser.loaded = False
        browser._scan_gen = 0
        browser.show_no_game = mock.Mock()
        browser.scan()
        browser.show_no_game.assert_called_once_with()
        self.assertFalse(browser.scanning)

    def test_menu_and_shortcut_list_use_the_same_words(self):
        import inspect
        import shortcuts_dialog
        import viewer_menu
        menu, keys = inspect.getsource(viewer_menu), inspect.getsource(shortcuts_dialog)
        for words in ("Zoom to the selected part", "Hide the selected part",
                      "Show only the selected part", "Show all parts"):
            self.assertIn(words, menu)
            self.assertIn(words, keys)

    def test_a_sound_names_its_language(self):
        import sound_view
        german = "data/sound/generatedsoundbanks/windows/media/de_de/1.wem"     # 117
        self.assertIn(sound_view.spoken_in(german), ("German", "de_de"))
        french = "data/sound/generatedsoundbanks/windows/fr_fr/1.wem"           # 1800
        self.assertIn(sound_view.spoken_in(french), ("French", "fr_fr"))
        self.assertEqual(sound_view.spoken_in("data/sound/generatedsoundbanks/windows/1.wem"), "")

    def test_favorites_are_kept_per_game(self):
        import favorite_assets as fav
        settings = {"favorites": "damaged"}
        self.assertEqual(fav.listed(settings, "117"), [])
        self.assertTrue(fav.toggle(settings, "117", "b.cfg", "Mill"))
        self.assertTrue(fav.toggle(settings, "117", "a.cfg", "bakery"))
        self.assertEqual(fav.listed(settings, "117"), [("a.cfg", "bakery"), ("b.cfg", "Mill")])
        self.assertEqual(fav.listed(settings, "1800"), [])
        self.assertFalse(fav.toggle(settings, "117", "B.CFG", "Mill"))
        self.assertFalse(fav.holds(settings, "117", "b.cfg"))

    def test_a_favorite_is_the_listed_file_and_not_recent_too(self):
        from anno_asset_browser import AssetBrowser
        import recent_assets
        browser = object.__new__(AssetBrowser)
        browser.app = SimpleNamespace(settings={}, game="117", status=mock.Mock(),
                                      _save_current_settings=mock.Mock())
        browser._recent_box = None
        browser._last_select_path = "data/beer.cfg"
        browser.current_cfg_path = "shared/beer.cfg"
        recent_assets.add(browser.app.settings, "117", "data/beer.cfg", "Brewery")
        self.assertEqual(len(browser._recent()), 1)
        browser._shown_name = lambda _path: "Brewery"
        browser.toggle_favorite()
        self.assertEqual(browser._favorites(), [("data/beer.cfg", "Brewery")])
        self.assertEqual(browser._recent(), [])
        browser.app._save_current_settings.assert_called_once_with()

    def test_a_long_load_says_its_step(self):
        import load_steps as steps
        self.assertEqual(steps.words(steps.CONVERT, 34, 161),
                         "Step 2 of 5 · Preparing models: 34 of 161")
        order = [steps.share(steps.FIND), steps.share(steps.CONVERT, 80, 161),
                 steps.share(steps.CONVERT, 161, 161), steps.share(steps.DRAW)]
        self.assertEqual(order, sorted(order))
        self.assertLess(order[-1], 1)
        root = self._root()
        card, now = tk.Frame(root), browser_module.time.monotonic()
        bar = browser_module.ttk.Progressbar(card, mode="indeterminate")
        bar.pack()
        label = tk.Label(card)
        browser = object.__new__(browser_module.AssetBrowser)
        browser._message_card = card
        card.waiting = (now, bar, label)
        browser.after = mock.Mock()
        browser._show_load_step(steps.CONVERT, 1, 2)            # still a short wait
        self.assertEqual(str(bar.cget("mode")), "indeterminate")
        card.waiting = (now - 9, bar, label)
        _ms, later, *what = browser.after.call_args.args
        later(*what)                                            # shown by itself after it
        self.assertEqual(str(bar.cget("mode")), "determinate")
        self.assertIn("1 of 2", label.cget("text"))
        browser._message_card = tk.Frame(root)                  # a page that waits for nothing
        browser._show_load_step(steps.JOIN)

    def test_start_screen_icons_are_kept_for_next_time(self):
        import tempfile
        import kept_icons
        from PIL import Image
        with tempfile.TemporaryDirectory() as folder:
            self.assertIsNone(kept_icons.last(folder, "117", "a.cfg"))
            red = Image.new("RGBA", (28, 28), "red")
            kept_icons.keep(folder, "117", "A.cfg", red)
            self.assertEqual(kept_icons.last(folder, "117", "a.cfg").tobytes(), red.tobytes())
            self.assertIsNone(kept_icons.last(folder, "1800", "a.cfg"))     # another game's object
            kept_icons.keep(folder, "117", "a.cfg", Image.new("RGBA", (28, 28), "blue"))
            self.assertEqual(kept_icons.last(folder, "117", "a.cfg").getpixel((0, 0)), (0, 0, 255, 255))
            for number in range(kept_icons.KEPT + 5):
                kept_icons.keep(folder, "117", f"{number}.cfg", red)
            files = os.listdir(os.path.join(folder, "icons"))
            self.assertEqual(len(files), kept_icons.KEPT)
        self.assertIsNone(kept_icons.last("", "117", "a.cfg"))

    def test_a_view_is_kept_apart_from_the_icon(self):
        import tempfile
        import kept_icons
        from PIL import Image
        wide = Image.new("RGBA", (1600, 500), "blue")           # the object stands in the middle
        wide.paste("red", (500, 0, 1100, 500))
        small = kept_icons.small_view(wide)
        self.assertEqual((small.size, small.mode), (kept_icons.VIEW_SIZE, "RGB"))
        self.assertEqual(small.getpixel((240, 150)), (255, 0, 0))
        with tempfile.TemporaryDirectory() as folder:
            kept_icons.keep(folder, "117", "a.cfg", small, kept_icons.VIEWS)
            self.assertIsNone(kept_icons.last(folder, "117", "a.cfg"))
            self.assertEqual(
                kept_icons.last(folder, "117", "a.cfg", kept_icons.VIEWS).size, small.size)
            other = os.path.join(folder, kept_icons.VIEWS, "note.txt")
            open(other, "w").close()
            count, size = kept_icons.clear(folder)
            self.assertEqual(count, 1)
            self.assertGreater(size, 0)
            self.assertIsNone(kept_icons.last(folder, "117", "a.cfg", kept_icons.VIEWS))
            self.assertTrue(os.path.exists(other))              # not one of the app's pictures

    def test_the_view_is_kept_with_the_recent_object(self):
        import tempfile
        import kept_icons
        from PIL import Image
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(settings={}, game="117")
        browser._last_select_path, browser._shown_name = "a.cfg", lambda _path: "Mill"
        renderer = mock.Mock()
        renderer.capture.return_value = Image.new("RGBA", (800, 600), "red")
        browser.mesh_viewer = SimpleNamespace(_gl=renderer)
        with tempfile.TemporaryDirectory() as folder, \
                mock.patch.object(browser_module, "_cache_folder", return_value=folder):
            browser._remember_recent("b.cfg")                   # only passed by
            self.assertIsNone(kept_icons.last(folder, "117", "b.cfg", kept_icons.VIEWS))
            browser._remember_recent("a.cfg")
            self.assertIsNotNone(kept_icons.last(folder, "117", "a.cfg", kept_icons.VIEWS))
            renderer.capture.side_effect = RuntimeError("no picture")
            browser._remember_recent("a.cfg")                   # still remembered
        self.assertEqual(browser._recent(), [("a.cfg", "Mill")])

    def test_the_object_bar_is_there_only_with_an_object(self):
        root = self._root()
        browser = object.__new__(browser_module.AssetBrowser)
        browser._show_object_bar(False)                         # before the page is built
        browser._object_strip = tk.Frame(root)
        browser._object_strip.pack()
        holder = tk.Frame(root)
        browser.bottom_actions = tk.Frame(holder)
        browser.bottom_actions.grid()
        browser.full_view = False
        table = tk.Frame(root)
        browser.toolbar_frame, browser._toolbar_line = tk.Frame(table), tk.Frame(table)
        for on in (False, False, True, True):
            browser._show_object_bar(on)
            self.assertEqual(bool(browser._object_strip.winfo_manager()), on)
            self.assertEqual(bool(browser.bottom_actions.winfo_manager()), on)
            self.assertEqual(bool(browser.toolbar_frame.winfo_manager()), on)

    def test_the_images_page_names_the_kinds_of_picture(self):
        import picture_grid as grid
        found = grid.kinds(["Texture", "Normal", "Color", "Color"], ("Color", "Normal"))
        self.assertEqual(found, [("Color", 2), ("Normal", 1), ("Texture", 1)])
        self.assertEqual(grid.label(grid.ALL, found), "All 4")
        self.assertEqual(grid.label("Color", found), "Color · 2 of 4")
        self.assertEqual(grid.label("Texture", found), "Other · 1 of 4")
        self.assertEqual(grid.wanted("Glow", found), grid.ALL)      # this object has none
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = "m/house.cfg"
        browser.current_bundle_items = [(n, None, "", n) for n in (
            "m/a_norm_0.dds", "m/a_diff_0.dds", "m/b_diff_0.dds")]
        browser._picture_role = "Color"                 # stepping stays in the chosen kind
        self.assertEqual(browser._pictures_beside("m/a_diff_0.dds"),
                         ("m/b_diff_0.dds", "m/b_diff_0.dds", "1 of 2"))
        browser._picture_role = "Glow"
        self.assertEqual(len(browser._pictures_shown()), 3)

    def test_arrow_keys_in_the_pictures(self):
        from picture_grid import moved
        # three a row, eight pictures
        self.assertEqual([moved(4, key, 3, 8) for key in (
            "Left", "Right", "Up", "Down", "Home", "End")], [3, 5, 1, 7, 3, 5])
        self.assertEqual(moved(5, "Down", 3, 8), 7)     # the last row is shorter
        self.assertEqual([moved(0, "Left", 3, 8), moved(1, "Up", 3, 8), moved(7, "Down", 3, 8),
                          moved(7, "Right", 3, 8), moved(7, "End", 3, 8)], [0, 1, 7, 7, 7])

    def test_a_page_of_pictures_is_not_cut_to_the_window(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.canvas, browser.gallery, browser.canvas_window = mock.Mock(), mock.Mock(), 1
        browser.mesh_viewer, browser._refresh_scrollregion = None, mock.Mock()
        browser.after = mock.Mock()
        browser._canvas_size(SimpleNamespace(width=900, height=600))
        browser.gallery.configure.assert_called_with(height=600)
        browser._rows_height, browser._laid_width = 1500, 910
        browser._gallery_again = mock.Mock()
        browser._canvas_size(SimpleNamespace(width=905, height=600))    # the scroll bar came
        browser.gallery.configure.assert_called_with(height=1500)
        browser.after.assert_not_called()
        browser._canvas_size(SimpleNamespace(width=700, height=600))
        browser.after.assert_called_once()
        browser.canvas.winfo_width.return_value = 700
        browser.canvas.yview.return_value = (0.4, 0.8)
        browser._lay_out_again()
        browser._gallery_again.assert_called_once()
        browser.canvas.yview_moveto.assert_called_once_with(0.4)

    def test_used_files_are_grouped_with_the_missing_ones_first(self):
        import used_files as used
        found = used.groups(
            [("asset", "m/wall_diff_0.dds", "a.rda", 10), ("model", "m/House.rdm", "b.rda", 5),
             ("cfg", "m/house.cfg", "b.rda", 1), ("asset", "m/smoke.rdp", "a.rda", 2),
             ("asset", "m/readme.txt", "a.rda", 3), ("asset", "m/arch.rdm", "a.rda", 4)],
            [("gone.dds", "m/gone.dds"), ("Gone.dds", "M/gone.dds"), ("plain.png", "")])
        self.assertEqual([(title, [row[0] for row in rows]) for title, rows in found], [
            (used.NOT_FOUND, ["M/gone.dds", "plain.png"]),
            ("Models", ["m/arch.rdm", "m/House.rdm"]), ("Textures", ["m/wall_diff_0.dds"]),
            ("Effects", ["m/smoke.rdp"]), ("Objects and settings", ["m/house.cfg"]),
            (used.OTHER, ["m/readme.txt"])])
        self.assertEqual(used.summary(found), "6 files · 2 not found")
        self.assertEqual(used.summary(used.narrowed(found, "WALL m/")), "1 file")
        self.assertEqual(used.narrowed(found, "nothing like it"), [])

    def test_the_table_of_used_files_opens_files_but_not_missing_ones(self):
        import used_files as used
        root = self._root()
        opened, copied = [], []
        view = used.FilesView(
            root, used.groups([("model", "m/house.rdm", "b.rda", 5)], [("gone.dds", "m/gone.dds")]),
            __import__("anno_rda_gui").THEMES["dark"],
            str, opened.append, lambda: None, copied.append)
        key = SimpleNamespace(type=tk.EventType.KeyPress, y=0)
        view.select("m/gone.dds")
        self.assertEqual(view._chosen(key), "break")
        self.assertEqual(opened, [])
        view.select("M/House.rdm")
        view._chosen(key)
        view._copied(None)
        self.assertEqual((opened, copied), (["m/house.rdm"], [["m/house.rdm"]]))
        view.query.set("zzz")
        view._fill()
        self.assertEqual(view._facts.cget("text"), "Nothing found")

    def test_a_used_model_opens_as_one_model_of_the_object(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_models = ["m/House.rdm"]
        browser.selected_cfg_model, browser._preview_cfg_model = mock.Mock(), mock.Mock()
        browser._find_in_list, browser._inspect_bundle_image = mock.Mock(), mock.Mock()
        browser._files_again = mock.Mock()
        browser._open_used_file("m/house.rdm")
        browser.selected_cfg_model.set.assert_called_once_with("m/House.rdm")
        browser._open_used_file("m/tree.cfg")
        browser._find_in_list.assert_called_once_with("m/tree.cfg")
        browser._open_used_file("m/wall_diff_0.dds")
        browser._leave_picture()                                # back to the table it came from
        browser._files_again.assert_called_once()

    def test_the_shortcut_list_can_be_searched_in_every_layout(self):
        import shortcuts_dialog as keys
        for layout in (keys.COLUMNS, *keys.NARROWER):
            self.assertEqual(sorted(index for column in layout for index in column),
                             list(range(len(keys.GROUPS))))
        self.assertTrue(keys.fits("ctrl k", "App", "Ctrl+K", "Find any object or command"))
        self.assertTrue(keys.fits("3d turn", "3D view", "Drag", "Turn"))
        self.assertFalse(keys.fits("ctrl zoom", "3D view", "Wheel", "Zoom"))
        root = self._root()
        window = keys.show_shortcuts(root, __import__("anno_rda_gui").THEMES["dark"])
        self.assertIs(keys.show_shortcuts(root, {}), window)        # one window only
        window.query.set("copy")
        shown = [key for _title, key, _action, labels in window._rows if labels[0].winfo_manager()]
        self.assertEqual(shown, ["Ctrl+C"])
        window._escape(None)                                        # first the search
        self.assertEqual(window.query.get(), "")
        self.assertTrue(all(row[3][0].winfo_manager() for row in window._rows))
        window._escape(None)
        self.assertFalse(window.winfo_exists())

    def test_an_added_object_stays_when_the_open_panel_changes_something(self):
        import scene_layout
        import scene_panel
        browser = browser_module.AssetBrowser.__new__(browser_module.AssetBrowser)
        browser.app = mock.Mock(game="117")
        browser._game_id = lambda: "117"
        browser._scene_name = lambda cfg: cfg
        browser.scene_extent = lambda _cfg, _yaw=0.0: (-1.0, 1.0)
        browser.status_var, browser.open_scene = mock.Mock(), mock.Mock()
        browser.current_cfg_path = ""
        browser._scene = ("117", [scene_layout.SceneEntry("a.cfg", 0.0)])
        panel = browser._scene_panel = scene_panel.ScenePanel(
            self._root(), browser._scene_entries(), browser.scene_extent,
            browser.set_scene_entries, on_add=lambda: None)
        browser.add_to_scene("b.cfg")
        panel._rows[0]["z"].set("3")
        panel.close()
        self.assertEqual([entry.cfg for entry in browser._scene_entries()], ["a.cfg", "b.cfg"])
        self.assertEqual(browser._scene_entries()[0].z, 3.0)

    def test_the_arrange_panel_scrolls_only_when_it_must_and_cuts_long_names(self):
        import scene_layout
        import scene_panel
        long = "Campaign Monument Colosseum Phase One"
        self.assertEqual(scene_panel.short_name("Bakery"), "Bakery")
        self.assertEqual(len(scene_panel.short_name(long)), scene_panel.NAME_LETTERS)
        entries = [scene_layout.SceneEntry(f"{n}.cfg", float(n))
                   for n in range(scene_panel.LIST_ROWS + 1)]
        panel = scene_panel.ScenePanel(self._root(), entries, None, lambda _entries: None)
        self.assertTrue(panel._scroll.winfo_manager())
        panel.load(entries[:2])
        self.assertFalse(panel._scroll.winfo_manager())
        self.assertEqual(panel._status.cget("text"), scene_panel.RESTING)

    def test_an_added_object_is_framed_from_the_same_side(self):
        import view_state
        state = view_state.ViewState(
            camera={"yaw": 1.0, "pitch": 0.4, "zoom": 3.0, "center": [0, 0, 0]}, moved=True,
            switches={}, speed=None, playing=True, seconds=2.0, hidden={"roof"},
            selected=None, focused=False)
        anew = state.framed_anew()
        self.assertEqual((anew.camera, anew.moved), ({"yaw": 1.0, "pitch": 0.4}, False))
        self.assertEqual((anew.hidden, anew.seconds), ({"roof"}, 2.0))
        self.assertEqual(state.camera["zoom"], 3.0)

    def test_a_page_scrolls_only_when_it_is_too_high(self):
        import tkinter as tk
        import scroll_page
        root = self._root()
        page = scroll_page.ScrollPage(root)
        page.place(x=0, y=0, width=200, height=100)
        content = tk.Frame(page.inside, height=60, width=50)
        content.pack()
        root.update_idletasks()
        root.update()
        self.assertFalse(page.scrolls())
        content.configure(height=400)
        root.update()
        self.assertTrue(page.scrolls())
        content.configure(height=700)               # grows while it scrolls
        root.update()
        self.assertEqual(page._canvas.cget("scrollregion").split()[3], "700")
        page._canvas.yview_scroll(80, "units")
        content.configure(height=60)
        root.update()
        self.assertFalse(page.scrolls())
        self.assertEqual(page._canvas.yview()[0], 0.0)
        content.configure(height=101)               # just too high, then much
        root.update()
        content.configure(height=900)
        root.update()
        self.assertEqual(page._canvas.cget("scrollregion").split()[3], "900")

    def test_a_saved_file_can_be_shown_in_its_folder(self):
        import tempfile
        import job_bar
        import result_folder
        bar = job_bar.JobBar(self._root(), *[lambda: None] * 4)
        bar.saved("Picture saved: a.png")
        self.assertEqual([name for name, button in bar._buttons.items()
                          if button.winfo_manager()], ["show", "close"])
        bar.end("Done", True)
        self.assertFalse(bar._buttons["show"].winfo_manager())
        with tempfile.TemporaryDirectory() as folder, \
                mock.patch.object(result_folder.subprocess, "Popen") as opened:
            path = os.path.join(folder, "a, b.png")
            self.assertFalse(result_folder.show_file(path))     # gone: nothing opens
            opened.assert_not_called()
            open(path, "wb").close()
            self.assertTrue(result_folder.show_file(path))
            self.assertEqual(opened.call_args[0][0], f'explorer /select,"{path}"')

    def test_the_self_test_names_only_packages_the_app_uses(self):
        import inspect
        import debug_tools
        self.assertNotIn("PyOpenGL", inspect.getsource(debug_tools.system_health_check))

    def test_one_loading_page_from_the_click_to_the_first_picture(self):
        import tkinter as tk
        root = self._root()
        browser = browser_module.AssetBrowser.__new__(browser_module.AssetBrowser)
        browser._shown_name = lambda path: {"a.cfg": "Bakery"}.get(path, "Mill")
        shown = []

        def show(title, _detail):
            shown.append(title)
            browser._message_card = tk.Frame(root)
            browser._message_card.waiting = (0, None, None)
        browser._message_card, browser._show_message = None, show
        browser._show_loading("a.cfg")
        browser._show_loading("a.cfg")              # the same page stays
        browser._show_loading("b.cfg")
        self.assertEqual(shown, ["Loading Bakery…", "Loading Mill…"])
        page = browser._keep_loading_page()
        self.assertIsNone(browser._message_card)    # out of the way of clearing
        later = []
        browser.after = lambda _ms, *call: later.append(call)
        viewer = browser.mesh_viewer = mock.Mock(_gl=None, _gl_failed=False)
        browser._uncover(page, viewer)
        self.assertTrue(page.winfo_exists())        # nothing drawn yet
        viewer._gl = object()
        later[0][0](*later[0][1:])
        self.assertFalse(page.winfo_exists())
        for end in ("failed", "replaced"):          # never left standing
            card = tk.Frame(root)
            viewer._gl, viewer._gl_failed = None, end == "failed"
            browser._uncover(card, viewer if end == "failed" else mock.Mock())
            self.assertFalse(card.winfo_exists())

    def test_every_scene_change_can_be_undone(self):
        import scene_layout
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="117", status=mock.Mock())
        browser.current_cfg_path = ""
        browser.status_var = mock.Mock()
        browser._scene, browser._scene_panel = None, None
        browser._scene_name = lambda cfg: cfg
        browser.open_scene = mock.Mock()
        browser.undo_scene_change()                         # nothing to undo
        browser.open_scene.assert_not_called()
        first = [scene_layout.SceneEntry("a.cfg", 0.0), scene_layout.SceneEntry("b.cfg", 9.0)]
        browser.set_scene_entries(first, "Load scene")
        browser.set_scene_entries(first)                    # no change, no step
        browser.set_scene_entries(first[:1])
        self.assertEqual(browser.scene_undo(), "Remove from scene")
        browser.clear_scene()
        self.assertEqual(browser._scene_entries(), [])
        browser.undo_scene_change()
        self.assertEqual(browser._scene_entries(), first[:1])
        browser.undo_scene_change()
        self.assertEqual(browser._scene_entries(), first)
        browser.app.game = "1800"                           # another game's scene is not touched
        self.assertEqual(browser.scene_undo(), "")
        browser.app.game = "117"
        browser.undo_scene_change()
        self.assertEqual((browser._scene_entries(), browser.scene_undo()), ([], ""))

    def test_low_controls_are_made_high_enough_to_hit(self):
        import target_size
        root = self._root()
        style = browser_module.ttk.Style(root)
        style.theme_use("clam")
        style.configure("Seg.TButton", padding=(8, 0))
        style.configure("TButton", padding=(9, 40))
        high = browser_module.ttk.Button(root, text="A", style="TButton")
        before = high.winfo_reqheight()
        target_size.ensure(root, style)
        root.update_idletasks()
        for widget, kind, names in target_size.STYLES:
            for name in names:
                self.assertGreaterEqual(widget(root, style=name + kind).winfo_reqheight(),
                                        target_size.pixels(root), name + kind)
        self.assertEqual(high.winfo_reqheight(), before)            # high ones stay as they are
        self.assertEqual(target_size.sides(root, "3"), (3, 3, 3, 3))
        self.assertEqual(target_size.sides(root, "3 5"), (3, 5, 3, 5))

    def test_closing_asks_while_a_job_runs(self):
        app = object.__new__(gui_module.App)
        app.proc, app._job_name, app.full_view = object(), "Extract Bakery", False
        app.geometry = mock.Mock(side_effect=RuntimeError("closing goes on"))
        with mock.patch.object(gui_module.ask, "choose", return_value=None) as choose:
            app.on_close()                                  # stays open
            self.assertIn("Extract Bakery", choose.call_args.args[2])
            choose.return_value = True
            self.assertRaises(RuntimeError, app.on_close)
            app.proc = None
            choose.reset_mock()
            self.assertRaises(RuntimeError, app.on_close)
            choose.assert_not_called()

    @unittest.skipUnless(os.name == "nt", "Windows only")
    def test_windows_takes_the_progress_and_stays_awake(self):
        import long_job
        root = self._root()
        root.update_idletasks()
        button = long_job.TaskbarButton(root)
        self.assertTrue(button.state(long_job.UNKNOWN))
        self.assertTrue(button.share(42.5))
        self.assertTrue(button.state(long_job.NO_PROGRESS))
        self.assertTrue(long_job.keep_awake(True))
        self.assertTrue(long_job.keep_awake(False))

    def test_arrow_keys_walk_the_list_and_open_what_they_stand_on(self):
        header = browser_module.LIST_HEADER_PREFIX + "0:Farms"
        root = self._root()
        browser = object.__new__(browser_module.AssetBrowser)
        browser.listbox = browser_module.tk.Listbox(root, selectmode="extended")
        browser._collapsed_sections, browser._expanded_groups = set(), set()
        browser._group_members, browser._member_of = {"a": ("a", "a2")}, {}
        browser._show_selected_count = browser.primary_button = mock.Mock()
        done = []

        def rows(paths):
            browser.paths = paths
            browser.listbox.delete(0, "end")
            browser.listbox.insert("end", *paths)

        def group(low):
            done.append(low)
            browser._expanded_groups.symmetric_difference_update({low})
            browser._member_of = {"a2": "a"} if browser._expanded_groups else {}
            rows([header, "a", "a2", "b"] if browser._expanded_groups else [header, "a", "b"])
            browser.listbox.selection_set(1)

        browser._toggle_section, browser._toggle_group = done.append, group
        rows([header, "a", "b"])
        browser.listbox.selection_set(0)
        browser._list_by_key = True
        browser._on_select()                                # passing over it
        self.assertEqual(done, [])
        browser._list_sideways(True)                        # open: into it
        self.assertEqual(browser.listbox.curselection(), (1,))
        browser._list_sideways(True)
        browser._list_sideways(True)
        self.assertEqual((done, browser.listbox.curselection()), (["a"], (2,)))
        browser._list_sideways(False)                       # a file: to its group
        self.assertEqual(browser.listbox.curselection(), (1,))
        browser._list_sideways(False)
        browser._list_sideways(False)                       # closed: to the section
        self.assertEqual((done, browser.listbox.curselection()), (["a", "a"], (0,)))
        browser._list_sideways(False)
        browser._toggle_group_at_event(SimpleNamespace(keysym="Return", y=0))
        self.assertEqual(done[2:], [header, header])
        browser._list_by_key = False
        browser._on_select()                                # a click
        self.assertEqual(done[2:], [header] * 3)

    def test_shortcuts_work_in_the_asset_list_but_not_in_text(self):
        root = self._root()
        listbox, entry = browser_module.tk.Listbox(root), browser_module.ttk.Entry(root)
        box = browser_module.ttk.Combobox(root, values=("a",))
        self.assertFalse(gui_module._is_text_input(listbox))
        self.assertTrue(gui_module._is_text_input(entry))
        self.assertTrue(gui_module._is_text_input(box))
        self.assertTrue(gui_module._is_text_input(f"{box}.popdown.f.l"))

    def test_a_redraw_leaves_the_keyboard_on_its_row(self):
        root = self._root()
        browser = object.__new__(browser_module.AssetBrowser)
        browser.listbox = browser_module.tk.Listbox(root)
        browser.paths = [f"{n}.cfg" for n in range(9)]
        browser._format_list_row, browser._color_rows = str, mock.Mock()
        browser._refresh_list_labels()
        browser.listbox.activate(3)
        browser._refresh_list_labels()
        self.assertEqual(browser.listbox.index("active"), 3)

    def test_hints_wait_can_be_dismissed_and_stay_on_their_screen(self):
        import tooltip
        root = self._root()
        root.deiconify()
        button = browser_module.ttk.Button(root, text="A")
        button.pack()
        root.update()
        tip = tooltip.ToolTip(button, "What it does", {})
        tooltip._State.gone_at = float("-inf")
        self.assertFalse(tooltip.dismiss())
        tip._rest()
        self.assertIsNone(tip.tip)                          # only passing over
        tip._left()
        self.assertIsNone(tip._job)
        tip.show()
        tip._typed(SimpleNamespace(keysym="Escape"))
        self.assertTrue(tooltip.dismiss())
        self.assertIsNone(tip.tip)
        root._focus_ring = SimpleNamespace(by_key=False)
        tip._focused()
        self.assertIsNone(tip._job)                         # focus by mouse
        root._focus_ring.by_key = True
        tip._focused()
        self.assertIsNotNone(tip._job)
        tip.hide()
        second = (1920, 0, 3840, 1040)
        self.assertEqual(tooltip.beside(2000, 10, 40, 200, 50, second), (2018, 46))
        self.assertEqual(tooltip.beside(3800, 1000, 1030, 200, 50, second), (3628, 944))

    def test_system_errors_are_told_in_plain_words(self):
        import job_bar
        import plain_error
        self.assertEqual(plain_error.words(PermissionError(13, "Permission denied", "C:\\a\\b.txt")),
                         "Windows does not allow access to C:\\a\\b.txt. Choose another folder, "
                         "or close the program that uses it.")
        self.assertEqual(plain_error.words("Blender did not start: [WinError 2] The system cannot "
                                           "find the file specified"),
                         "Blender did not start: The file was not found.")
        self.assertEqual(plain_error.words("[Errno 5] Input/output error"),
                         "Input/output error (error 5)")
        self.assertEqual(plain_error.words("2 [of 3] files"), "2 [of 3] files")
        self.assertEqual(job_bar.problem_in("error: [Errno 28] No space left on device"),
                         "The disk is full. Free some space or choose another drive.")

    def test_a_hint_makes_no_tab_stop_of_a_label(self):
        import tooltip
        root = self._root()
        label, button = (browser_module.ttk.Label(root, text="A"),
                         browser_module.ttk.Button(root, text="B"))
        for widget in (label, button):
            tooltip.ToolTip(widget, "What it is", {})
        self.assertFalse([s for s in label.bind() if "Key" in s or "Focus" in s])
        self.assertIn("<FocusIn>", button.bind())

    def test_history_goes_back_and_on(self):
        from open_history import KEPT, OpenHistory
        history = OpenHistory()
        self.assertEqual(history.go(-1), "")
        for path in ("a", "b", "b", "c"):
            history.visit(path)
        self.assertEqual([history.go(-1), history.go(-1), history.go(-1)], ["b", "a", ""])
        history.visit("a")              # arriving is no new visit
        self.assertEqual(history.go(1), "b")
        history.visit("d")              # a new one ends what lay ahead
        self.assertEqual((history.can(1), history.go(-1)), (False, "b"))
        for number in range(KEPT + 9):
            history.visit(str(number))
        self.assertEqual(len(history._paths), KEPT)

    def test_app_icon_has_every_size(self):
        import app_icon
        for size in app_icon.SIZES:
            self.assertEqual(app_icon.draw(size).size, (size, size))

    def test_slider_ends_are_reached_at_the_knob(self):
        import scrub_bar
        self.assertEqual(scrub_bar.share_at(0, 212), 0.0)
        self.assertEqual(scrub_bar.share_at(106, 212), 0.5)
        self.assertEqual(scrub_bar.share_at(212, 212), 1.0)

    def test_a_playing_clip_plays_on_after_the_knob_is_let_go(self):
        import mesh_viewer
        for playing in (True, False):
            viewer = object.__new__(mesh_viewer.MeshViewer)
            state = [playing]
            viewer.play = mock.Mock(get=lambda now=state: now[0],
                                    set=lambda value, now=state: now.__setitem__(0, value))
            viewer._on_play = mock.Mock()
            viewer._scrub_held(True)
            state[0] = False            # a seek pauses
            viewer._scrub_held(False)
            self.assertEqual(state[0], playing)
            self.assertEqual(viewer._on_play.called, playing)

    def test_title_uses_the_in_game_name(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._game_identity = {"a/ship_02.cfg": (0, 0, 0, "Aba (Nile Galley)", "Naval Unit")}
        self.assertEqual(browser._shown_name("a/Ship_02.cfg"), "Aba (Nile Galley)")
        self.assertEqual(browser._shown_name("a/ship_02.cfg\nb/sail.rdm"), "Aba (Nile Galley)")

    def test_escape_leaves_full_screen_before_it_stops_a_job(self):
        app = mock.Mock(full_view=True)
        gui_module.App.escape(app)
        app.toggle_full_view.assert_called_once_with()
        app.stop.assert_not_called()
        app.full_view = False
        gui_module.App.escape(app)
        app.stop.assert_called_once_with()


if __name__ == "__main__":
    unittest.main()
