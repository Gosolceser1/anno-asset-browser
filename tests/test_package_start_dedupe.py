import os, sys, types, unittest
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
import anno_asset_browser as ab


class PackageStartDedupeTests(unittest.TestCase):
    def _browser(self):
        b = ab.AssetBrowser.__new__(ab.AssetBrowser)
        b.preview_token = 0
        b.entries = {}  # start returns right after recording the key/token
        return b

    def test_repeat_start_suppressed_while_build_is_current(self):
        b = self._browser()
        b.entries = {"x.cfg": None}
        b._pkg_start_key = b._package_start_key("x.cfg", None)
        b._pkg_start_time = ab.time.monotonic()
        b._pkg_start_token = b.preview_token
        logged = []
        orig = ab._dbg
        ab._dbg = lambda *a, **k: logged.append(a[1])
        try:
            b._start_cfg_package_preview("x.cfg")
        finally:
            ab._dbg = orig
        self.assertIn("duplicate start suppressed", logged)

    def test_repeat_start_runs_when_reselect_canceled_the_build(self):
        b = self._browser()
        b._pkg_start_key = b._package_start_key("x.cfg", None)
        b._pkg_start_time = ab.time.monotonic()
        b._pkg_start_token = 1
        b.preview_token = 2  # a second row select invalidated build 1
        logged = []
        orig = ab._dbg
        ab._dbg = lambda *a, **k: logged.append(a[1])
        try:
            b._start_cfg_package_preview("x.cfg")
        finally:
            ab._dbg = orig
        self.assertNotIn("duplicate start suppressed", logged)

    def test_another_choice_or_scene_layout_is_a_new_request(self):
        scene = ab.scene_layout.SCENE_CFG
        for cfg, name, value in (
                ("x.cfg", "_package_lod_choice", ("x.cfg", 2)),
                ("x.cfg", "_sequence_choice", ("x.cfg", 1000)),
                ("x.cfg", "_feedback_state_choice", ("x.cfg", 1)),
                (scene, "_scene", ("1800", ["first", "second"]))):
            with self.subTest(choice=name):
                b = self._browser()
                b._scene = ("1800", ["first"])
                before = b._package_start_key(cfg, None)
                self.assertEqual(before, b._package_start_key(cfg, None))
                setattr(b, name, value)
                self.assertNotEqual(before, b._package_start_key(cfg, None))


if __name__ == "__main__":
    unittest.main()


class GuidSummarySharedPathTests(unittest.TestCase):
    def test_shared_cfg_finds_data_registry_record(self):
        b = ab.AssetBrowser.__new__(ab.AssetBrowser)
        b._game_id = lambda: "117"
        b._asset_guid_index = {"data/dlc03/x/r.cfg": [{"guid": 1, "name": "R"}]}
        b._asset_guid_index_status = "ready"
        self.assertNotIn("no direct GUID link", b._asset_guid_summary("shared/dlc03/x/r.cfg"))


class MaterialBindingPassThroughTests(unittest.TestCase):
    def test_viewer_material_info_keeps_binding_result(self):
        import inspect, mesh_viewer
        src = inspect.getsource(mesh_viewer)
        self.assertIn('"boundMaterialTextures"', src)
        self.assertIn('"unboundMaterialTextures"', src)


class ModelBlockFilenameTests(unittest.TestCase):
    def test_empty_model_filename_does_not_take_animation_clip(self):
        blk = ("<Config><ConfigType>MODEL</ConfigType><FileName></FileName>"
               "<Animations><Config><ConfigType>ANIMATION</ConfigType>"
               "<FileName>data/a/anim/flag_anim.rdm</FileName></Config></Animations>")
        self.assertEqual(ab.model_block_filename(blk), "")

    def test_model_filename_is_read(self):
        blk = "<ConfigType>MODEL</ConfigType><FileName> data/m/x_lod0.rdm </FileName>"
        self.assertEqual(ab.model_block_filename(blk), "data/m/x_lod0.rdm")


class ResolverGuessTests(unittest.TestCase):
    def test_dev_paths_are_never_guessed(self):
        self.assertTrue(ab._is_engine_dev_path("data/dev/graphics/dummy/cube.rdm"))
        self.assertFalse(ab._is_engine_dev_path("data/base/graphics/x.rdm"))

    def test_generic_dirs_are_not_evidence(self):
        self.assertEqual(ab._specific_dirs("data/base/graphics/dlc03/x.cfg"), set())
        self.assertEqual(ab._specific_dirs("data/base/graphics/celtic/arena/a.cfg"),
                         {"celtic", "arena"})


class SkinAndClosestPathTests(unittest.TestCase):
    def test_skin_texture_falls_back_to_base_path(self):
        self.assertEqual(
            ab.skin_base_paths("data/base/graphics/skins/skin_07_celtic/roman/units/ships/f/maps/a.psd"),
            ["data/base/graphics/roman/units/ships/f/maps/a.psd"])
        self.assertEqual(ab.skin_base_paths("data/base/graphics/roman/a.psd"), [])

    def test_closest_path_prefers_renamed_sibling_folder(self):
        target = "data/dlc03/graphics/egypt/buildings/production/household/ivory_casket/maps/a.tga"
        self.assertEqual(ab.closest_path_candidate(target, [
            "data/dlc03/graphics/roman_egypt/buildings/production/household/ivory_casket/maps/a_0.dds",
            "data/base/graphics/celtic/buildings/production/food/x/maps/a_0.dds"]),
            "data/dlc03/graphics/roman_egypt/buildings/production/household/ivory_casket/maps/a_0.dds")

    def test_closest_path_rejects_ties_and_prefers_current_over_old(self):
        self.assertEqual(ab.closest_path_candidate("data/x/wildlife/wolf/anim/w.rdm", [
            "data/base/graphics/library/wildlife/_old/wolf/anim/w.rdm",
            "data/base/graphics/library/wildlife/wolf/anim/w.rdm"]),
            "data/base/graphics/library/wildlife/wolf/anim/w.rdm")
        self.assertEqual(ab.closest_path_candidate("data/a/q/z.rdm", [
            "data/b/r/z.rdm", "data/c/s/z.rdm"]), "")

    def test_closest_path_prefers_base_over_skin_and_same_dlc(self):
        self.assertEqual(ab.closest_path_candidate(
            "data/base/graphics/roman/units/flagship_01/maps/d.tga", [
                "data/base/graphics/skins/skin_03_gold/roman/units/ships/flagship_01/maps/d_0.dds",
                "data/base/graphics/roman/units/ships/flagship_01/maps/d_0.dds"]),
            "data/base/graphics/roman/units/ships/flagship_01/maps/d_0.dds")
        self.assertEqual(ab.closest_path_candidate(
            "data/dlc05/graphics/production/tractor_modules/m_2x1/maps/t.psd", [
                "data/dlc06/graphics/production/tractor_modules/maps/t_0.dds",
                "data/dlc05/graphics/production/tractor_modules/m_2x3/maps/t_0.dds"]),
            "data/dlc05/graphics/production/tractor_modules/m_2x3/maps/t_0.dds")


class MaterialTextureCacheTests(unittest.TestCase):
    def _browser(self, entries):
        b = ab.AssetBrowser.__new__(ab.AssetBrowser)
        b.entries = entries
        b.texconv = ""
        b._pick_ref = lambda target, ext: target if target in entries else ""
        b.reads = 0

        def read(_a, _e):
            b.reads += 1
            from PIL import Image
            import io as _io
            out = _io.BytesIO()
            Image.new("RGBA", (8, 8), (10, 20, 30, 255)).save(out, format="PNG")
            return out.getvalue()
        b._read_bytes = read
        return b

    def test_shared_texture_is_decoded_once_across_cfgs(self):
        tex = "data/shared/maps/n.png"
        b = self._browser({tex: ("a", "e")})
        orig = ab.core._resolve_blender_ref
        ab.core._resolve_blender_ref = lambda cfg, raw: raw
        try:
            p1 = b._load_material_texture_png(tex, "data/a/one.cfg")
            p2 = b._load_material_texture_png(tex, "data/b/two.cfg")
        finally:
            ab.core._resolve_blender_ref = orig
        self.assertTrue(p1.startswith(b"\x89PNG"))
        self.assertEqual(p1, p2)
        self.assertEqual(b.reads, 1)

    def test_cache_is_size_capped(self):
        from collections import OrderedDict
        saved = ab.MATERIAL_TEXTURE_CACHE_LIMIT
        ab.MATERIAL_TEXTURE_CACHE_LIMIT = 25
        try:
            lru = OrderedDict()
            for n in range(5):
                ab._remember_texture(lru, f"t{n}", b"x" * 10)
            self.assertLessEqual(sum(len(v) for v in lru.values()), 25)
            self.assertIn("t4", lru)
            self.assertNotIn("t0", lru)
        finally:
            ab.MATERIAL_TEXTURE_CACHE_LIMIT = saved


class CancellableConversionTests(unittest.TestCase):
    def test_cancel_kills_running_tool_quickly(self):
        import time as _t
        started = _t.monotonic()
        with self.assertRaises(ab.ConversionCanceled):
            ab.run_cancellable(
                [sys.executable, "-c", "import time; time.sleep(30)"],
                cancel_check=lambda: _t.monotonic() - started > 0.3, timeout=60)
        self.assertLess(_t.monotonic() - started, 5)

    def test_completed_tool_returns_output(self):
        result = ab.run_cancellable(
            [sys.executable, "-c", "print('ok')"], cancel_check=lambda: False)
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout.strip(), "ok")


class ToolModelDoesNotBorrowBodyClipTests(unittest.TestCase):
    CFG = (
        "<Config><Models>"
        "<Config><ConfigType>MODEL</ConfigType><Name>hammer_02</Name>"
        "<FileName>data/t/hammer_02.rdm</FileName></Config>"
        "<Config><ConfigType>MODEL</ConfigType><Name>worker</Name>"
        "<FileName>data/w/worker.rdm</FileName>"
        "<Animations><Config><ConfigType>ANIMATION</ConfigType>"
        "<FileName>data/a/idle.rdm</FileName></Config></Animations></Config>"
        "</Models></Config>")

    def test_hand_tool_has_no_clip_and_body_keeps_it(self):
        self.assertEqual(ab.AssetBrowser._cfg_model_animation_entries(self.CFG, 0), [])
        body = ab.AssetBrowser._cfg_model_animation_entries(self.CFG, 1)
        self.assertTrue(body and body[0][1].endswith("idle.rdm"))

    def test_legacy_cfg_wide_animations_still_apply(self):
        legacy = ("<Models><Config><ConfigType>MODEL</ConfigType>"
                  "<FileName>data/m.rdm</FileName></Config></Models>"
                  "<Animations><Config><ConfigType>ANIMATION</ConfigType>"
                  "<FileName>data/a/idle.rdm</FileName></Config></Animations>")
        self.assertTrue(ab.AssetBrowser._cfg_model_animation_entries(legacy, 0))
