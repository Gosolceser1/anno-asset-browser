import os
import queue
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module
import anno_rda_gui as gui_module
import anno_rda_gui as gui_module


class _Value:
    def __init__(self, value=""):
        self.value = value

    def get(self):
        return self.value

    def set(self, value):
        self.value = value


class _Widget:
    def __init__(self):
        self.calls = []

    def configure(self, **kwargs):
        self.calls.append(("configure", kwargs))

    def state(self, values):
        self.calls.append(("state", tuple(values)))

    def pack(self, **kwargs):
        self.calls.append(("pack", kwargs))

    def pack_forget(self):
        self.calls.append(("pack_forget", {}))

    def grid(self, **kwargs):
        self.calls.append(("grid", kwargs))

    def grid_remove(self):
        self.calls.append(("grid_remove", {}))

    def place(self, **kwargs):
        self.calls.append(("place", kwargs))

    def place_forget(self):
        self.calls.append(("place_forget", {}))

    def lift(self):
        self.calls.append(("lift", {}))


class _Notebook:
    def __init__(self):
        self._tabs = {
            "browser": "normal",
            "extract": "normal",
            "tools": "normal",
        }
        self._selected = "extract"

    def tabs(self):
        return tuple(self._tabs)

    def tab(self, tab, option=None, **kwargs):
        if option == "state" and not kwargs:
            return self._tabs[tab]
        if "state" in kwargs:
            self._tabs[tab] = kwargs["state"]
        return self._tabs[tab]

    def select(self, tab=None):
        if tab is not None:
            self._selected = str(tab)
        return self._selected


class _Listbox(_Widget):
    def __init__(self):
        super().__init__()
        self.items = []

    def delete(self, *_args):
        self.items.clear()

    def insert(self, _index, *items):
        self.calls.append(("insert", items))
        self.items.extend(items)

    def selection_clear(self, *_args):
        self.calls.append(("selection_clear", _args))

    def selection_set(self, *_args):
        self.calls.append(("selection_set", _args))

    def activate(self, *_args):
        pass

    def see(self, *_args):
        pass


class _PreviewWidget:
    def __init__(self, parent=None, **options):
        self.parent = parent
        self.options = options
        self.children = []
        self.calls = []
        self.current_index = -1
        if parent is not None:
            parent.children.append(self)

    def bind(self, *_args, **_kwargs):
        pass

    def pack(self, **kwargs):
        self.calls.append(("pack", kwargs))

    def grid(self, **kwargs):
        self.calls.append(("grid", kwargs))

    def grid_remove(self):
        self.calls.append(("grid_remove", {}))

    def destroy(self):
        if self.parent is not None and self in self.parent.children:
            self.parent.children.remove(self)

    def winfo_children(self):
        return list(self.children)

    def winfo_width(self):
        return 0

    def current(self, index):
        self.current_index = index

    def configure(self, **kwargs):
        self.calls.append(("configure", kwargs))

    def winfo_reqwidth(self):
        return 0


class _ImmediateThread:
    """Run filter workers inline to make queue results deterministic in tests."""

    def __init__(self, target, daemon=True):
        self.target = target

    def start(self):
        self.target()


class AssetBrowserFilteringTests(unittest.TestCase):
    def test_leaving_asset_workspace_closes_the_browse_drawer(self):
        browser = SimpleNamespace(
            asset_drawer_open=True, close_asset_drawer=mock.Mock())
        app = SimpleNamespace(browser=browser, notebook=_Notebook())

        gui_module.App.on_tab_changed(app)

        browser.close_asset_drawer.assert_called_once_with()

    def test_single_asset_pick_closes_drawer_but_multi_select_keeps_it(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.asset_drawer_open = True
        browser.listbox = SimpleNamespace(curselection=lambda: (0,))
        browser.close_asset_drawer = mock.Mock()

        browser._close_after_single_pick()

        browser.close_asset_drawer.assert_called_once_with()
        browser.listbox = SimpleNamespace(curselection=lambda: (0, 1))
        browser.close_asset_drawer.reset_mock()
        browser._close_after_single_pick()
        browser.close_asset_drawer.assert_not_called()

    def test_ctrl_b_browser_action_opens_asset_drawer(self):
        browser = SimpleNamespace(
            ensure_scan=mock.Mock(), open_asset_drawer=mock.Mock())
        app = SimpleNamespace(
            browser=browser,
            need_install=mock.Mock(return_value=True),
            notebook=SimpleNamespace(select=mock.Mock()),
        )

        gui_module.App.browse_assets(app)

        app.notebook.select.assert_called_once_with(browser)
        browser.ensure_scan.assert_called_once_with()
        browser.open_asset_drawer.assert_called_once_with()

    def test_browse_drawer_opens_and_closes_over_the_preview(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.asset_drawer_open = False
        browser.left_pane = _Widget()
        browser.browse_button = _Widget()
        browser.search_entry = SimpleNamespace(focus_set=mock.Mock())
        browser.mesh_viewer = None
        browser.canvas = SimpleNamespace(
            winfo_width=lambda: 1200, winfo_height=lambda: 700)

        with mock.patch.object(
                browser_module, "_dbg", lambda *_args, **_kwargs: None):
            self.assertEqual(browser._toggle_asset_drawer(), "break")
            self.assertTrue(browser.asset_drawer_open)
            self.assertIn(("grid", {}), browser.left_pane.calls)
            browser.search_entry.focus_set.assert_called_once_with()

            self.assertTrue(browser.close_asset_drawer())

        self.assertFalse(browser.asset_drawer_open)
        self.assertIn(("grid_remove", {}), browser.left_pane.calls)
        focus_texts = [
            kwargs.get("text") for kind, kwargs in browser.browse_button.calls
            if kind == "configure"
        ]
        self.assertEqual(focus_texts, ["Asset list", "Asset list"])

    def test_cfg_preview_bar_rebuild_is_idempotent(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.preview_bar = _PreviewWidget()
        browser.current_cfg_path = "data/example/building.cfg"
        browser.current_cfg_models = ["data/example/model.rdm"]
        browser.last_images = []
        browser.current_model_path = ""
        browser.model_view_mode = "orbit"
        browser.selected_cfg_model = _Value("")
        browser._preview_nav_row = None
        browser._preview_modes_row = None
        browser._cfg_model_combo = None
        browser._cfg_model_combo_width = None
        browser._pack_3d_mode_buttons = lambda _row: None

        with (
            mock.patch.object(browser_module.ttk, "Frame", _PreviewWidget),
            mock.patch.object(browser_module.ttk, "Button", _PreviewWidget),
            mock.patch.object(browser_module.ttk, "Combobox", _PreviewWidget),
            mock.patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None),
        ):
            browser._show_cfg_bar(active="model")
            first_rows = browser.preview_bar.winfo_children()
            browser._show_cfg_bar(active="model")

        self.assertEqual(len(first_rows), 1)
        self.assertEqual(browser.preview_bar.winfo_children(), first_rows)

    def _filter_browser(self, entries, *, query="", extensions="",
                        archive=browser_module.ALL_ARCHIVES_LABEL, hide_lods=False):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.search_var = _Value(query)
        browser.ext_var = _Value(extensions)
        browser.archive_var = _Value(archive)
        browser.hide_lods_var = _Value(hide_lods)
        browser.winner = entries
        browser.queue = queue.Queue()
        browser._scan_gen = 0
        browser.preview_token = 0
        browser._last_select_path = "old-selection"
        browser.scanning = False
        browser.scan_button = _Widget()
        browser.status_var = _Value()
        return browser

    def test_filter_keeps_all_matches_and_collects_folder_ancestors(self):
        entries = {}
        result_count = 100_005
        for index in range(result_count):
            path = f"data/base/graphics/item-{index:04d}/meshes/part.rdm"
            entries[path.lower()] = (
                f"graphics_{index}.rda", SimpleNamespace(path=path))
        browser = self._filter_browser(entries)

        with mock.patch.object(browser_module.threading, "Thread", _ImmediateThread):
            browser._filter_loaded()
        event = browser.queue.get_nowait()

        self.assertEqual(event[0], "filtered")
        self.assertEqual(event[3], result_count)
        self.assertEqual(len(event[2]), result_count)
        self.assertEqual(event[1], 1)
        self.assertEqual(browser.preview_token, 1)
        self.assertEqual(browser._last_select_path, "")
        self.assertEqual(event[4][0], browser_module.ALL_FOLDERS_LABEL)
        self.assertIn("data", event[4])
        self.assertIn("data/base", event[4])
        self.assertIn("data/base/graphics", event[4])

    def test_game_switch_drops_the_other_games_template_sections(self):
        # 1800 -> 117 kept the 1800 CFG -> template map: it was not empty, so
        # no 117 load started and every 117 asset fell into "Other files".
        path = "data/base/graphics/buildings/villa.cfg"
        browser = self._filter_browser({path: ("data0.rda", SimpleNamespace(path=path))})
        browser.app = SimpleNamespace(game="117")
        browser._asset_cache_fingerprint = "117-archives"
        browser._game_identity_key = ("1800", "1800-archives")
        browser._game_identity = {"data/graphics/buildings/1800.cfg": ("x",) * 5}
        browser._guid_paths = {1: ["data/graphics/buildings/1800.cfg"]}
        started = []
        browser._start_game_identity_load = lambda: started.append(
            browser._game_identity_wanted_key())

        with mock.patch.object(browser_module.threading, "Thread", _ImmediateThread):
            browser._filter_loaded()

        self.assertEqual(browser._game_identity, {})
        self.assertEqual(browser._guid_paths, {})
        self.assertEqual(started, [("117", "117-archives")])
        self.assertEqual(browser._section_of(path), browser_module.OTHER_FILES_SECTION)

    def test_current_game_identity_is_kept(self):
        path = "data/base/graphics/buildings/villa.cfg"
        browser = self._filter_browser({path: ("data0.rda", SimpleNamespace(path=path))})
        browser.app = SimpleNamespace(game="117")
        browser._asset_cache_fingerprint = "117-archives"
        browser._game_identity_key = ("117", "117-archives")
        identity = {path: ("", "", "", "Villa", "Residence")}
        browser._game_identity = identity
        browser._start_game_identity_load = mock.Mock()

        with mock.patch.object(browser_module.threading, "Thread", _ImmediateThread):
            browser._filter_loaded()

        self.assertIs(browser._game_identity, identity)
        browser._start_game_identity_load.assert_not_called()
        self.assertEqual(browser._section_of(path), "Residence")

    def test_search_extension_archive_and_lod_filters_compose(self):
        paths = (
            ("data/base/graphics/buildings/roof_wanted.rdm", "data33.rda"),
            ("data/base/graphics/buildings/roof_wanted_lod1.rdm", "data33.rda"),
            ("data/base/graphics/buildings/roof_wanted.cfg", "data33.rda"),
            ("data/base/graphics/buildings/other_wanted.rdm", "graphics.rda"),
        )
        entries = {
            path.lower(): (archive, SimpleNamespace(path=path))
            for path, archive in paths
        }
        browser = self._filter_browser(
            entries, query="wanted", extensions="rdm",
            archive="data*.rda", hide_lods=True)

        with mock.patch.object(browser_module.threading, "Thread", _ImmediateThread):
            browser._filter_loaded()
        event = browser.queue.get_nowait()

        self.assertEqual(event[3], 1)
        self.assertEqual(
            [entry.path for _key, _archive, entry in event[2]],
            ["data/base/graphics/buildings/roof_wanted.rdm"])

    def test_listbox_paginates_in_bounded_batches_until_every_result_is_reachable(self):
        browser = object.__new__(browser_module.AssetBrowser)
        rows = [
            (str(index), "graphics.rda", SimpleNamespace(path=f"data/file-{index}.rdm"))
            for index in range(2_500)
        ]
        browser.paths = []
        browser.rows = []
        browser.listbox = _Listbox()
        browser.count_label = _Widget()
        browser.more_button = _Widget()
        browser.status_var = _Value()
        browser._populate_gen = 0
        browser._populate_done = mock.Mock()
        callbacks = []
        browser.after = lambda _delay, callback, *args: callbacks.append((callback, args))

        def drain_callbacks():
            while callbacks:
                callback, args = callbacks.pop(0)
                callback(*args)

        browser.queue = queue.Queue()       # the labels of equal names come later
        browser._populate(rows, len(rows))
        kind, leads, _labels = browser.queue.get(timeout=10)
        self.assertEqual(kind, "name_clash")
        self.assertIs(leads, browser._group_leads)
        drain_callbacks()
        self.assertEqual(len(browser.listbox.items), browser_module.PAGE_SIZE)
        self.assertLessEqual(
            max(len(call[1]) for call in browser.listbox.calls
                if call[0] == "insert"),
            browser_module.LIST_INSERT_BATCH)

        browser.load_more()
        drain_callbacks()
        self.assertEqual(len(browser.listbox.items), 2 * browser_module.PAGE_SIZE)

        browser.load_more()
        drain_callbacks()
        self.assertEqual(len(browser.listbox.items), 2_500)
        self.assertTrue(any(call[0] == "pack_forget" for call in browser.more_button.calls))

    def test_large_result_set_does_not_auto_select_or_start_a_preview(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.paths = [f"data/file-{index}.rdm" for index in range(1_000)]
        browser._matched = 20_000
        browser._shown = browser_module.PAGE_SIZE
        browser.scanning = True
        browser.scan_button = _Widget()
        browser.listbox = _Listbox()
        browser.count_label = _Widget()
        browser.more_button = _Widget()
        browser.status_var = _Value()
        browser._clear_preview_bar = mock.Mock()
        browser._show_welcome = mock.Mock()
        browser._set_preview_title = mock.Mock()
        browser.preview_info = _Widget()
        browser.action_hint = _Widget()
        browser.blender_button = _Widget()
        browser._on_select = mock.Mock()
        browser.after = mock.Mock()
        browser.current_cfg_path = "stale.cfg"
        browser.current_cfg_models = ["stale.rdm"]
        browser.current_model_path = "stale.rdm"
        browser.current_model_cfg_hint = "stale.cfg"
        browser.current_bundle_items = ["old"]
        browser.current_bundle_detail = "old"
        browser.current_bundle_total = 1
        browser.last_images = ["old.dds"]

        browser._populate_done(20_000)

        self.assertIn(("selection_clear", (0, "end")), browser.listbox.calls)
        browser._on_select.assert_not_called()
        browser._set_preview_title.assert_called_once_with("No asset selected")
        browser._show_welcome.assert_called_once()
        self.assertEqual(browser.current_cfg_path, "")
        self.assertEqual(browser.current_cfg_models, [])
        self.assertEqual(browser.current_model_path, "")
        self.assertEqual(browser.current_bundle_items, [])
        self.assertEqual(browser.last_images, [])
        self.assertEqual(browser.status_var.get(), "ready")

    def test_typed_folder_prefix_matches_descendants_after_normalization(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.folder_var = _Value("\\DATA\\base\\graphics\\buildings\\")
        browser.all_rows = [
            ("a", "graphics.rda", SimpleNamespace(
                path="data/base/graphics/buildings/house.cfg")),
            ("b", "graphics.rda", SimpleNamespace(
                path="data/base/graphics/streets/road.cfg")),
        ]
        browser._populate = mock.Mock()

        browser._apply_folder()

        rows, count = browser._populate.call_args.args
        self.assertEqual(count, 1)
        self.assertEqual([row[2].path for row in rows],
                         ["data/base/graphics/buildings/house.cfg"])

    def test_preview_header_wraps_to_full_viewport_without_reconfiguring_unchanged_size(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._preview_header_wrap = None
        browser.preview_title = mock.Mock()
        browser.preview_info = mock.Mock()
        browser.preview_pane = SimpleNamespace(winfo_width=lambda: 1_500)
        browser.browse_button = SimpleNamespace(winfo_reqwidth=lambda: 40)

        browser._update_preview_header_wrap(SimpleNamespace(width=1_500))
        browser._update_preview_header_wrap(SimpleNamespace(width=1_500))

        self.assertEqual(browser._preview_header_wrap, (1_420, 1_476))
        browser.preview_info.configure.assert_called_once_with(wraplength=1_476)

    def test_action_hint_wraps_to_window_width_instead_of_competing_with_buttons(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._action_hint_wrap = None
        browser.action_hint = mock.Mock()

        browser._update_action_hint_wrap(SimpleNamespace(width=1_100))

        self.assertEqual(browser._action_hint_wrap, 526)
        browser.action_hint.configure.assert_called_once_with(wraplength=526)

    def test_preview_model_selector_shrinks_to_preserve_navigation_controls(self):
        narrow = browser_module.AssetBrowser._preview_combo_columns(
            row_width=674, fixed_width=380, char_width=8)
        wide = browser_module.AssetBrowser._preview_combo_columns(
            row_width=934, fixed_width=380, char_width=8)

        self.assertEqual(narrow, 31)
        self.assertEqual(wide, 32)

    def test_text_preview_mouse_wheel_scrolls_the_text_widget(self):
        text_widget = mock.Mock()

        result = browser_module.AssetBrowser._scroll_text_preview(
            SimpleNamespace(delta=-120, num=None), text_widget)

        self.assertEqual(result, "break")
        text_widget.yview_scroll.assert_called_once_with(3, "units")

        browser_module.AssetBrowser._scroll_text_preview(
            SimpleNamespace(delta=0, num=4), text_widget)
        text_widget.yview_scroll.assert_called_with(-3, "units")

    def test_clearing_preview_resets_stale_canvas_scroll_and_gallery_size(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.mesh_viewer = object()
        browser.gallery_photos = [object()]
        browser.photo = object()
        browser.canvas_window = 3
        browser.gallery = SimpleNamespace(
            winfo_children=mock.Mock(return_value=[]),
            configure=mock.Mock(),
        )
        browser.canvas = SimpleNamespace(
            winfo_width=mock.Mock(return_value=900),
            winfo_height=mock.Mock(return_value=600),
            itemconfigure=mock.Mock(),
            configure=mock.Mock(),
            yview_moveto=mock.Mock(),
        )

        browser._clear_gallery()

        self.assertIsNone(browser.mesh_viewer)
        self.assertEqual(browser.gallery_photos, [])
        self.assertIsNone(browser.photo)
        browser.gallery.configure.assert_called_once_with(width=900, height=600)
        browser.canvas.itemconfigure.assert_called_once_with(3, width=900)
        browser.canvas.configure.assert_called_once_with(scrollregion=(0, 0, 900, 600))
        browser.canvas.yview_moveto.assert_called_once_with(0)


    def test_polished_asset_names_are_readable_and_distinguish_folders_and_packs(self):
        cfg_117 = "data/base/graphics/celtic/buildings/institution/institution_01/institution_01.cfg"
        roman_117 = "data/base/graphics/roman/buildings/institution/institution_01/institution_01.cfg"
        shared_117 = "shared/base/graphics/celtic/buildings/institution/institution_01/institution_01.cfg"
        canal_1800 = "data/cdlc05/graphics/buildings/ornamental/canal/irrigation_channel_end_01.cfg"
        tex_117 = "data/base/graphics/celtic/buildings/institution/institution_01/maps/groundplane_diff_0.dds"
        rdm_lod1 = "data/base/graphics/celtic/buildings/institution/institution_01/rdm/institution_01_lod1.rdm"
        prop_tree = "data/base/graphics/props/trees/tree_beech_02_a.prp"

        self.assertEqual(
            browser_module.format_asset_display_name(cfg_117, game="117"),
            "Institution 01")
        self.assertEqual(
            browser_module.format_asset_display_name(tex_117, game="117"),
            "Ground plane (diff)")
        self.assertEqual(
            browser_module.format_asset_display_name(rdm_lod1, game="117"),
            "Institution 01 [LOD1]")
        self.assertEqual(
            browser_module.format_asset_display_name(prop_tree, game="117"),
            "Tree beech 02a")
        self.assertEqual(
            browser_module.format_asset_list_row(cfg_117, game="117"),
            "CFG  Institution 01  · Celtic / institution")
        self.assertEqual(
            browser_module.format_asset_list_row(roman_117, game="117"),
            "CFG  Institution 01  · Roman / institution")
        self.assertEqual(
            browser_module.format_asset_list_row(shared_117, game="117"),
            "CFG  Institution 01  · shared · Celtic / institution")
        self.assertEqual(
            browser_module.format_asset_list_row(canal_1800, game="1800"),
            "CFG  Irrigation channel end 01  · CDLC 5 · ornamental / canal")
        self.assertEqual(
            browser_module.format_asset_list_row(cfg_117, raw=True, game="117"),
            cfg_117)
        self.assertEqual(
            browser_module.format_asset_display_name(
                "data/base/graphics/celtic/buildings/ornaments/maps/"
                "pbr_ornament_4x4_burial_mount_hill_01_lod_4_diff_0.dds",
                game="117"),
            "Ornament 4x4 burial mount hill 01 (diff) [LOD4]")
        dds_row = browser_module.format_asset_list_row(
            "data/base/graphics/celtic/buildings/ornaments/maps/"
            "pbr_ornament_4x4_burial_mount_hill_01_lod_4_diff_0.dds",
            game="117")
        self.assertIn("(diff) [LOD4]", dds_row)
        self.assertLessEqual(dds_row.index("[LOD4]") + len("[LOD4]"), 44)
        self.assertEqual(
            browser_module.format_asset_list_row(
                "data/base/graphics/celtic/buildings/institution/institution_01/rdm/"
                "institution_01_main_lod0.rdm",
                game="117"),
            "RDM  Institution 01 main  · Celtic / institution")
        elided = browser_module.elide_middle("Institution Roman firestation 01", 20)
        self.assertLessEqual(len(elided), 20)
        self.assertTrue(elided.startswith("Inst"))
        self.assertTrue(elided.endswith("01"))
        self.assertIn("…", elided)


if __name__ == "__main__":
    unittest.main()
