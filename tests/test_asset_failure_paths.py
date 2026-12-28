import os
import queue
import shutil
import subprocess
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock
import ctypes

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.join(ROOT, "tests"))

import anno_asset_browser as browser_module
import package_glb
import anno_rda_extract as core
import glb_materials
import glb_pieces
from test_rdm_in_memory import static_rdm


class AssetFailurePathTests(unittest.TestCase):
    def test_missing_archive_open_reports_its_path(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "missing.rda")

            with self.assertRaises(FileNotFoundError) as raised:
                core.Reader(path=path, name="missing.rda")

        self.assertIn("missing.rda", str(raised.exception))

    def test_corrupt_archive_fails_with_archive_name(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "broken.rda")
            with open(path, "wb") as fh:
                fh.write(b"not an archive")

            with core.Reader(path=path, name="broken.rda") as reader:
                with self.assertRaisesRegex(core.Corrupt, "broken.rda: not an RDA"):
                    core.parse_rda(reader, "broken.rda")

    def test_broken_archive_is_reported_and_skipped_in_diff_reader(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "broken.rda")
            with open(path, "wb") as fh:
                fh.write(b"not an archive")
            ref = SimpleNamespace(name="broken.rda", path=path)
            readers = {}
            warnings = []

            result = core._report_archive_entries(
                "broken.rda", {"broken.rda": ref}, readers, warnings.append,
                "content diff")

        self.assertEqual(result, (None, None))
        self.assertIsNone(readers["broken.rda"])
        self.assertIn("broken.rda", warnings[0])
        self.assertIn(path, warnings[0])
        self.assertIn("not an RDA", warnings[0])

    def test_report_write_error_includes_report_type_and_target(self):
        with tempfile.TemporaryDirectory() as folder:
            target = os.path.join(folder, "missing", "diffs.html")
            with self.assertRaises(core.ExtractError) as raised:
                core._write_text_report(target, "<html></html>", "content-diff report")

        self.assertIn("cannot write content-diff report", str(raised.exception))
        self.assertIn(target, str(raised.exception))

    @staticmethod
    def _standalone_browser(rdm_bytes):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.rdm4 = ""  # the viewer converts in memory: no rdm4 needed
        browser.app = SimpleNamespace(game="117")
        browser.queue = queue.Queue()
        browser._read_bytes = lambda *_args: rdm_bytes
        browser._mesh_textures = lambda *_args, **_kwargs: {}
        return browser

    def test_unreadable_rdm_queues_actionable_mesh_error(self):
        browser = self._standalone_browser(b"temporary RDM bytes")

        with (
            mock.patch.object(browser_module, "GlbModel", object),
            mock.patch.object(browser_module, "MeshViewer", object),
            mock.patch.object(browser_module, "_dbg_exception") as log_exception,
        ):
            browser._load_mesh(
                3, "data/model.rdm", "archive.rda", object(), trace_id="mesh-trace")

        event = browser.queue.get_nowait()
        self.assertEqual(event[:4], ("mesh", 3, "data/model.rdm", None))
        self.assertIn("does not read", event[4])
        self.assertIn("mesh-trace", event[4])
        self.assertEqual(log_exception.call_args.kwargs["stage"], "standalone mesh")

    def test_text_prp_preview_does_not_require_filedbreader(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.filedb = ""
        browser.queue = queue.Queue()
        browser._active_preview_trace = "text-prp-preview"
        browser._read_bytes = lambda *_args: b"<Prop><Type>Plant</Type></Prop>"

        with mock.patch.object(browser_module, "_dbg") as log:
            browser._load_prop(
                4, "data/graphics/props/plant.prp", "props.rda", object())

        event = browser.queue.get_nowait()
        self.assertEqual(event[:4], (
            "text", 4, "data/graphics/props/plant.prp",
            "<Prop>\n  <Type>Plant</Type>\n</Prop>"))
        self.assertEqual(event[4], "props.rda   31 B")
        log.assert_not_called()

    def test_standalone_mesh_converts_in_memory(self):
        browser = self._standalone_browser(static_rdm())
        browser.entries = {}
        browser._material_records_for = mock.Mock(return_value=[
            {"name": "mat0", "shader": 8, "enabled": "1", "diffuse": "",
             "color": None, "cutout": False}])
        converted_model = SimpleNamespace(triangles=[object()])
        refuse = mock.Mock(side_effect=AssertionError("viewing must not run a tool"))
        no_disk = mock.Mock(side_effect=AssertionError("viewing must not use temp folders"))

        with (
            mock.patch.object(browser_module.subprocess, "run", refuse),
            mock.patch.object(browser_module.subprocess, "Popen", refuse),
            mock.patch.object(browser_module.tempfile, "TemporaryDirectory", no_disk),
            mock.patch.object(browser_module.tempfile, "mkdtemp", no_disk),
            mock.patch.object(browser_module, "GlbModel",
                              return_value=converted_model) as glb_model,
            mock.patch.object(glb_materials, "patch_glb_document",
                              wraps=glb_materials.patch_glb_document) as patch_doc,
            mock.patch.object(browser_module, "_dbg",
                              lambda *_args, **_kwargs: None),
        ):
            browser._load_mesh(
                9, "data/model_lod1.rdm", "archive.rda", object(),
                cfg_hint="data/model.cfg", trace_id="mesh-lod-map")

        event = browser.queue.get_nowait()
        self.assertEqual(event[:4], (
            "mesh", 9, "data/model_lod1.rdm", converted_model))
        glb = glb_model.call_args.args[0]
        self.assertGreater(len(glb.binary), 0)
        # CFG materials are patched into the GLB before the viewer parses it.
        self.assertEqual(patch_doc.call_args.args[2][0]["name"], "mat0")
        self.assertEqual(patch_doc.call_args.kwargs["model_path"], "data/model_lod1.rdm")
        self.assertEqual(patch_doc.call_args.kwargs["cfg_path"], "data/model.cfg")
        browser._material_records_for.assert_called_once_with(
            "data/model.cfg", "data/model_lod1.rdm", trace_id="mesh-lod-map")

    @staticmethod
    def _minimal_converter():
        browser = object.__new__(browser_module.AssetBrowser)
        browser.rdm4 = "rdm4-bin"
        browser.entries = {}
        browser._read_bytes = lambda *_args: b"temporary RDM bytes"
        browser._model_diffuses = lambda *_args, **_kwargs: []
        browser._engine_texture_key = lambda _name: ""
        browser._rdm_env = lambda _folder: {}
        return browser

    def test_rdm4_converter_timeout_logs_command_context(self):
        browser = self._minimal_converter()
        timeout = subprocess.TimeoutExpired("rdm4-bin", 90)

        with (
            tempfile.TemporaryDirectory() as folder,
            mock.patch.object(browser_module.subprocess, "run", side_effect=timeout),
            mock.patch.object(browser_module, "_dbg") as log,
            mock.patch.object(browser_module, "_dbg_exception") as log_exception,
        ):
            with self.assertRaises(subprocess.TimeoutExpired):
                browser._convert_rdm_to_glb(
                    "data/model.rdm", "archive.rda", object(), folder,
                    trace_id="converter-timeout")

        start_call = next(
            call for call in log.call_args_list
            if call.args[:2] == ("rdm4", "convert start"))
        self.assertEqual(start_call.kwargs["trace_id"], "converter-timeout")
        self.assertEqual(start_call.kwargs["tool"], "rdm4-bin")
        self.assertEqual(start_call.kwargs["args"], [
            "-i", os.path.join(folder, "model.rdm"),
            "-o", os.path.join(folder, "model.glb"), "--force",
        ])
        self.assertEqual(start_call.kwargs["cwd"], folder)
        self.assertEqual(start_call.kwargs["timeout_s"], 90)
        log_exception.assert_called_once()
        self.assertEqual(log_exception.call_args.kwargs["trace_id"], "converter-timeout")
        self.assertEqual(log_exception.call_args.kwargs["stage"], "converter subprocess")
        self.assertEqual(log_exception.call_args.kwargs["expected_output"],
                         os.path.join(folder, "model.glb"))

    def test_rdm4_failure_reports_both_primary_and_geometry_fallback_reasons(self):
        browser = self._minimal_converter()
        primary = subprocess.CompletedProcess(
            args=["rdm4-bin"], returncode=5, stdout="", stderr="texture export failed")
        fallback = subprocess.CompletedProcess(
            args=["rdm4-bin"], returncode=3, stdout="", stderr="geometry decode failed")

        with (
            tempfile.TemporaryDirectory() as folder,
            mock.patch.object(
                browser_module.subprocess, "run", side_effect=[primary, fallback]),
            mock.patch.object(browser_module, "_dbg") as log,
        ):
            with self.assertRaises(ValueError) as raised:
                browser._convert_rdm_to_glb(
                    "data/model.rdm", "archive.rda", object(), folder,
                    trace_id="converter-fallback")

        message = str(raised.exception)
        self.assertIn("textured conversion exit 5: texture export failed", message)
        self.assertIn("geometry-only fallback exit 3: geometry decode failed", message)
        failure_call = next(
            call for call in log.call_args_list
            if call.args[:2] == ("rdm4", "convert failed"))
        self.assertEqual(failure_call.kwargs["trace_id"], "converter-fallback")
        self.assertEqual(failure_call.kwargs["code"], 5)
        self.assertEqual(failure_call.kwargs["output"], "texture export failed")
        self.assertEqual(failure_call.kwargs["expected_output"],
                         os.path.join(folder, "model.glb"))

    def test_blender_nonzero_exit_rejects_png_and_logs_full_render_context(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.blender = "blender.exe"

        with (
            tempfile.TemporaryDirectory() as folder,
            mock.patch.object(browser_module, "_dbg") as log,
            mock.patch.object(browser_module, "_dbg_exception") as log_exception,
        ):
            glb = os.path.join(folder, "package.glb")
            png = os.path.join(folder, "package.png")
            with open(glb, "wb") as fh:
                fh.write(b"temporary GLB")

            def failed_render(command, **_kwargs):
                with open(command[-3], "wb") as fh:
                    fh.write(b"partial PNG")
                return subprocess.CompletedProcess(
                    command, returncode=7,
                    stdout="renderer stdout details", stderr="renderer stderr details")

            with mock.patch.object(
                    browser_module.subprocess, "run",
                    side_effect=failed_render) as run:
                with self.assertRaisesRegex(ValueError, "exit code 7") as raised:
                    browser._render_glb_to_png(
                        glb, png, (960, 720), trace_id="render-nonzero",
                        asset_path="data/example/building.cfg", timeout=30,
                        render_kind="complete package")
            self.assertTrue(os.path.isfile(png))

        self.assertIn("produced a PNG but reported failure", str(raised.exception))
        self.assertIn("renderer stderr details", str(raised.exception))
        self.assertIn("renderer stdout details", str(raised.exception))
        log_exception.assert_not_called()
        failure_call = next(
            call for call in log.call_args_list
            if call.args[:2] == ("render", "Blender render failed"))
        self.assertEqual(failure_call.kwargs["trace_id"], "render-nonzero")
        self.assertEqual(failure_call.kwargs["asset"], "data/example/building.cfg")
        self.assertEqual(failure_call.kwargs["render_kind"], "complete package")
        self.assertEqual(failure_call.kwargs["tool"], "blender.exe")
        self.assertEqual(failure_call.kwargs["cwd"], os.getcwd())
        self.assertEqual(failure_call.kwargs["timeout_s"], 30)
        self.assertEqual(failure_call.kwargs["expected_output"], png)
        self.assertEqual(failure_call.kwargs["returncode"], 7)
        self.assertEqual(failure_call.kwargs["stderr_tail"], "renderer stderr details")
        self.assertEqual(failure_call.kwargs["stdout_tail"], "renderer stdout details")
        self.assertEqual(
            run.call_args.kwargs["env"]["ANNO_RDA_TRACE_ID"],
            "render-nonzero")
        self.assertEqual(
            run.call_args.kwargs["env"]["ANNO_RDA_RENDER_KIND"],
            "complete package")

    def test_blender_timeout_logs_render_command_and_expected_output(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.blender = "blender.exe"
        timeout = subprocess.TimeoutExpired("blender.exe", 120)

        with (
            tempfile.TemporaryDirectory() as folder,
            mock.patch.object(
                browser_module.subprocess, "run", side_effect=timeout) as run,
            mock.patch.object(browser_module, "_dbg"),
            mock.patch.object(browser_module, "_dbg_exception") as log_exception,
        ):
            glb = os.path.join(folder, "model.glb")
            png = os.path.join(folder, "model.png")
            with open(glb, "wb") as fh:
                fh.write(b"temporary GLB")
            with self.assertRaises(subprocess.TimeoutExpired):
                browser._render_glb_to_png(
                    glb, png, (800, 600), trace_id="render-timeout",
                    asset_path="data/model.rdm", timeout=120,
                    render_kind="standalone model")

        log_exception.assert_called_once()
        fields = log_exception.call_args.kwargs
        self.assertEqual(fields["trace_id"], "render-timeout")
        self.assertEqual(fields["asset"], "data/model.rdm")
        self.assertEqual(fields["render_kind"], "standalone model")
        self.assertEqual(fields["tool"], "blender.exe")
        self.assertEqual(fields["cwd"], os.getcwd())
        self.assertEqual(fields["timeout_s"], 120)
        self.assertEqual(fields["expected_output"], png)
        self.assertEqual(fields["stage"], "Blender subprocess")
        self.assertIn("render_model.py", " ".join(fields["args"]))
        self.assertEqual(
            run.call_args.kwargs["env"]["ANNO_RDA_TRACE_ID"],
            "render-timeout")

    def test_partial_package_render_failure_keeps_partial_label_and_reason(self):
        cfg_path = "data/example/building.cfg"
        browser = object.__new__(browser_module.AssetBrowser)
        browser.model_cache = {}
        browser.rdm4 = "rdm4-bin"
        browser.blender = "blender.exe"
        browser.queue = queue.Queue()
        browser.preview_token = 4
        browser._last_dep_trace = []
        browser._last_dep_counts = {}
        browser._last_package_components_cfg = ""
        browser._dep_reports = {}

        def fail_partial_build(cfg, _folder, **_kwargs):
            browser._last_dep_trace = [("cfg", cfg, 0, "ok")]
            browser._last_package_components_cfg = cfg.lower()
            browser._last_dep_counts = {
                "partial": True, "instances": 2, "placed": 1,
                "unique": 2, "converted_unique": 1,
            }
            browser._dep_reports[cfg.lower()] = dict(browser._last_dep_counts)
            raise ValueError("one component conversion failed")

        browser._build_cfg_package_glb = fail_partial_build

        with (
            mock.patch.object(browser_module, "_dbg"),
            mock.patch.object(browser_module, "_dbg_exception") as log_exception,
        ):
            browser._load_cfg_package_model(
                4, cfg_path, trace_id="partial-render-error")

        event = browser.queue.get_nowait()
        self.assertEqual(event[:4], ("model", 4, cfg_path, None))
        self.assertIn("PARTIAL package static render failed", event[4])
        self.assertIn("one component conversion failed", event[4])
        self.assertIn("partial-render-error", event[4])
        self.assertEqual(log_exception.call_args.kwargs["stage"],
                         "partial package static render")
        self.assertTrue(log_exception.call_args.kwargs["partial"])

    def test_partial_static_render_error_presentation_does_not_claim_complete(self):
        cfg_path = "data/example/building.cfg"
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = cfg_path
        browser._dep_reports = {cfg_path.lower(): {"partial": True}}
        browser._short_preview_path = lambda _path: "…/building.cfg"
        browser._set_preview_title = mock.Mock()
        browser.status_var = SimpleNamespace(set=mock.Mock())
        browser.action_hint = SimpleNamespace(configure=mock.Mock())
        browser._show_message = mock.Mock()

        with mock.patch.object(browser_module, "_dbg"):
            browser._present_render_failure(
                cfg_path, "PARTIAL package static render failed: Blender exit code 7")

        browser._set_preview_title.assert_called_once_with(
            "…/building.cfg  →  some parts missing (render failed)", cfg_path)
        self.assertIn("Live 3D", browser.status_var.set.call_args.args[0])
        self.assertIn("Live 3D", browser.action_hint.configure.call_args.kwargs["text"])
        browser._show_message.assert_called_once_with(
            "Blender could not render this",
            "PARTIAL package static render failed: Blender exit code 7")

    def test_complete_static_render_error_is_not_marked_partial(self):
        cfg_path = "data/example/building.cfg"
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = cfg_path
        browser._dep_reports = {cfg_path.lower(): {"partial": False}}
        browser._short_preview_path = lambda _path: "…/building.cfg"
        browser._set_preview_title = mock.Mock()
        browser.status_var = SimpleNamespace(set=mock.Mock())
        browser.action_hint = SimpleNamespace(configure=mock.Mock())
        browser._show_message = mock.Mock()

        with mock.patch.object(browser_module, "_dbg"):
            browser._present_render_failure(cfg_path, "Blender exited with code 7")

        browser._set_preview_title.assert_called_once_with(
            "…/building.cfg  →  whole object (render failed)", cfg_path)
        self.assertIn("could not render", browser.status_var.set.call_args.args[0])
        self.assertNotIn("PARTIAL", browser.status_var.set.call_args.args[0])
        browser._show_message.assert_called_once_with(
            "Blender could not render this", "Blender exited with code 7")

    def test_partial_glb_export_message_keeps_partial_status(self):
        cfg_path = "data/example/building.cfg"
        browser = object.__new__(browser_module.AssetBrowser)
        browser.rdm4 = "rdm4-bin"
        browser.queue = queue.Queue()
        browser.status_var = SimpleNamespace(set=mock.Mock())
        browser._resolve_3d_target = lambda: (True, "", cfg_path, None)

        def build(_cfg, folder, **_kwargs):
            output = os.path.join(folder, "package.glb")
            with open(output, "wb") as fh:
                fh.write(b"temporary partial GLB")
            browser._dep_reports = {
                cfg_path.lower(): {
                    "partial": True, "instances": 3, "placed": 2,
                    "unique": 2, "converted_unique": 1,
                    "convert_failed": 1, "failed_models": 1,
                    "missing": 0, "unsupported": 0,
                },
            }
            browser._last_dep_counts = dict(browser._dep_reports[cfg_path.lower()])
            return output, 2, 2, 4

        browser._build_cfg_package_glb = build

        class ImmediateThread:
            def __init__(self, target, daemon=True, args=(), kwargs=None):
                self.target = target
                self.args = args
                self.kwargs = kwargs or {}

            def start(self):
                self.target(*self.args, **self.kwargs)

        with (
            tempfile.TemporaryDirectory() as output_folder,
            mock.patch.object(
                browser_module.filedialog, "asksaveasfilename",
                return_value=os.path.join(output_folder, "partial.glb")),
            mock.patch.object(browser_module.threading, "Thread", ImmediateThread),
            mock.patch.object(browser_module, "_dbg"),
            mock.patch.object(browser_module, "_dbg_exception"),
        ):
            browser.export_glb()
            event = browser.queue.get_nowait()
            self.assertTrue(os.path.isfile(event[1]))

        self.assertEqual(event[0], "export_glb_ok")
        self.assertIn("Exported PARTIAL package", event[2])
        self.assertIn("Successful geometry was kept", event[2])

    def test_open_in_blender_queue_label_keeps_partial_status(self):
        cfg_path = "data/example/building.cfg"
        browser = object.__new__(browser_module.AssetBrowser)
        browser.blender = "blender.exe"
        browser.rdm4 = "rdm4-bin"
        browser.queue = queue.Queue()
        browser.status_var = SimpleNamespace(set=mock.Mock())
        browser.browser_tmp = []
        browser._resolve_3d_target = lambda: (True, "", cfg_path, None)

        def build(_cfg, folder, **_kwargs):
            output = os.path.join(folder, "package.glb")
            with open(output, "wb") as fh:
                fh.write(b"temporary partial GLB")
            browser._dep_reports = {
                cfg_path.lower(): {
                    "partial": True, "instances": 3, "placed": 2,
                    "unique": 2, "converted_unique": 1,
                },
            }
            browser._last_dep_counts = dict(browser._dep_reports[cfg_path.lower()])
            return output, 2, 2, 4

        browser._build_cfg_package_glb = build

        class ImmediateThread:
            def __init__(self, target, daemon=True):
                self.target = target

            def start(self):
                self.target()

        with (
            mock.patch.object(browser_module.threading, "Thread", ImmediateThread),
            mock.patch.object(browser_module, "_dbg"),
            mock.patch.object(browser_module, "_dbg_exception"),
        ):
            browser.open_in_blender()
            event = browser.queue.get_nowait()

        folder = event[1]
        try:
            self.assertEqual(event[0], "launch_blender")
            self.assertIn("PARTIAL package", event[3])
            self.assertIn("2/3 parts placed", event[3])
            self.assertTrue(os.path.isdir(folder))
        finally:
            if os.path.isdir(folder):
                shutil.rmtree(folder)

    def test_blender_user_preferences_are_found_without_a_version_probe(self):
        with tempfile.TemporaryDirectory() as folder:
            config_root = os.path.join(folder, "Blender")
            user_config = os.path.join(config_root, "5.3", "config")
            os.makedirs(user_config)
            userpref = os.path.join(user_config, "userpref.blend")
            with open(userpref, "wb") as fh:
                fh.write(b"test prefs")

            with (
                mock.patch.object(
                    browser_module._blender_setup, "version_from_path",
                    return_value="5.3"),
                mock.patch.object(
                    browser_module._blender_setup, "config_root",
                    return_value=config_root),
                mock.patch.object(
                    browser_module._blender_setup, "blender_version") as probe,
            ):
                found = browser_module._blender_userpref_path(
                    r"C:\Program Files\Blender Foundation\Blender 5.3\blender.exe",
                    environment={})

        self.assertEqual(found, userpref)
        probe.assert_not_called()

    def test_interactive_blender_nonzero_exit_is_reported_and_staging_is_removed(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.blender = "blender.exe"
        browser.viewer_proc = None
        browser.queue = queue.Queue()
        browser.status_var = SimpleNamespace(set=mock.Mock())
        browser._active_preview_trace = "viewer-exit-trace"

        class FakeProcess:
            pid = 12345

            @staticmethod
            def wait():
                return 9

        class ImmediateThread:
            def __init__(self, target, daemon=True, args=(), kwargs=None):
                self.target = target
                self.args = args
                self.kwargs = kwargs or {}

            def start(self):
                self.target(*self.args, **self.kwargs)

        with tempfile.TemporaryDirectory() as folder:
            glb = os.path.join(folder, "partial.glb")
            with open(glb, "wb") as fh:
                fh.write(b"temporary partial GLB")
            browser.browser_tmp = [folder]
            browser.canvas_frame = SimpleNamespace(
                winfo_rootx=lambda: 10, winfo_rooty=lambda: 20,
                winfo_width=lambda: 900, winfo_height=lambda: 600)
            browser._raise_viewer = mock.Mock()

            def fake_popen(command, *, env, **_kwargs):
                self.assertNotIn("--no-splash", command)  # Blender 5.3 reads it as a file name
                self.assertIn("--factory-startup", command)
                self.assertEqual(env["ANNO_RDA_PREVIEW_FOCUS"], "0")
                self.assertEqual(env["ANNO_RDA_TRACE_ID"], "viewer-exit-trace")
                self.assertEqual(
                    env["ANNO_RDA_ASSET"],
                    "PARTIAL package building.cfg (2/3 parts placed)")
                config = env["BLENDER_USER_CONFIG"]
                self.assertTrue(os.path.isdir(config))
                self.assertFalse(os.path.exists(
                    os.path.join(config, "userpref.blend")))
                scripts = env["BLENDER_USER_SCRIPTS"]
                self.assertTrue(os.path.isfile(os.path.join(
                    scripts, "addons", "io_annocfg", "__init__.py")))
                return FakeProcess()

            with (
                mock.patch.object(
                    browser_module.subprocess, "Popen", side_effect=fake_popen),
                mock.patch.object(browser_module.threading, "Thread", ImmediateThread),
                mock.patch.object(browser_module, "_dbg") as log,
                mock.patch.object(browser_module, "_dbg_exception"),
                mock.patch.object(browser_module, "_seed_blender_userpref"),
            ):
                browser._spawn_blender_viewer(
                    folder, glb, "PARTIAL package building.cfg (2/3 parts placed)",
                    4, "GLB texture objects", trace_id="viewer-exit-trace")

            event = browser.queue.get_nowait()
            self.assertEqual(event, (
                "blender_exit", "viewer-exit-trace",
                "PARTIAL package building.cfg (2/3 parts placed)",
                9, glb, FakeProcess.pid))
            self.assertIsNone(browser.viewer_proc)
            self.assertFalse(os.path.exists(folder))
            self.assertEqual(browser.browser_tmp, [folder])
            log.assert_any_call(
                "blender", "interactive viewer launched",
                trace_id="viewer-exit-trace", pid=FakeProcess.pid,
                tool="blender.exe", args=mock.ANY, cwd=os.getcwd(),
                folder=folder, path=glb,
                label="PARTIAL package building.cfg (2/3 parts placed)",
                user_config_mode="isolated add-on and config (user profile untouched)")
            log.assert_any_call(
                "blender", "interactive viewer exited nonzero",
                trace_id="viewer-exit-trace", pid=FakeProcess.pid,
                returncode=9, path=glb,
                label="PARTIAL package building.cfg (2/3 parts placed)")
            browser.readers = {}
            browser.cleanup_tmp()
            self.assertEqual(browser.browser_tmp, [])

    def test_interactive_blender_launch_failure_logs_command_and_cleans_temp(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.blender = "blender.exe"
        browser.viewer_proc = None
        browser.browser_tmp = []
        browser.status_var = SimpleNamespace(set=mock.Mock())
        browser.canvas_frame = SimpleNamespace(
            winfo_rootx=lambda: 1, winfo_rooty=lambda: 2,
            winfo_width=lambda: 800, winfo_height=lambda: 500)

        class ImmediateThread:
            def __init__(self, target, daemon=True):
                self.target = target

            def start(self):
                self.target()

        with tempfile.TemporaryDirectory() as parent:
            folder = os.path.join(parent, "viewer-work")
            os.makedirs(folder)
            glb = os.path.join(folder, "bad.glb")
            with open(glb, "wb") as fh:
                fh.write(b"temporary GLB")
            browser.browser_tmp.append(folder)
            with (
                mock.patch.object(
                    browser_module.subprocess, "Popen",
                    side_effect=OSError("injected Blender launch failure")),
                mock.patch.object(browser_module.threading, "Thread", ImmediateThread),
                mock.patch.object(browser_module, "_dbg"),
                mock.patch.object(browser_module, "_dbg_exception") as log_exception,
            ):
                browser._spawn_blender_viewer(
                    folder, glb, "PARTIAL package building.cfg", 4,
                    "GLB texture objects", trace_id="viewer-launch-trace")

            fields = log_exception.call_args.kwargs
            self.assertEqual(fields["trace_id"], "viewer-launch-trace")
            self.assertEqual(fields["tool"], "blender.exe")
            self.assertEqual(fields["cwd"], os.getcwd())
            self.assertEqual(fields["path"], glb)
            self.assertIn("open_model.py", " ".join(fields["args"]))
            self.assertNotIn("--no-splash", fields["args"])
            self.assertIn("Blender did not start", browser.status_var.set.call_args.args[0])
            self.assertEqual(browser.browser_tmp, [])
            self.assertFalse(os.path.exists(folder))

    def test_blender_exit_status_updates_only_the_current_preview(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.queue = queue.Queue()
        browser._active_preview_trace = "current-trace"
        browser.status_var = SimpleNamespace(set=mock.Mock())
        browser.after = mock.Mock()
        browser.queue.put((
            "blender_exit", "stale-trace", "old model", 3, "old.glb", 111))

        browser._poll()

        browser.status_var.set.assert_not_called()
        browser.queue.put((
            "blender_exit", "current-trace",
            "PARTIAL package building.cfg (2/3 parts placed)",
            9, "current.glb", 222))

        browser._poll()

        browser.status_var.set.assert_called_once_with(
            "Blender stopped with an error: PARTIAL package building.cfg "
            "(2/3 parts placed). ☰ > Help > Write a report has the details")

    def test_a_cfg_opens_on_its_whole_object(self):
        """Also with one moving model: its smoke, lights and decals belong to it."""
        browser = object.__new__(browser_module.AssetBrowser)
        browser.queue = queue.Queue()
        browser.after = mock.Mock()
        browser.preview_token = 7
        browser.model_view_mode = "orbit"
        browser.status_var = browser.selected_cfg_model = SimpleNamespace(set=mock.Mock())
        browser.blender_button = mock.Mock()
        browser._start_model_preview = mock.Mock()
        browser._start_cfg_package_preview = mock.Mock()
        browser.queue.put(("cfg_meta", 7, "data/bear.cfg", 0, "", ["data/bear.rdm"], []))

        with mock.patch.object(browser_module, "_dbg"):
            browser._poll()

        browser._start_model_preview.assert_not_called()
        browser._start_cfg_package_preview.assert_called_once_with("data/bear.cfg", mode="orbit")

    def test_launch_blender_ui_event_unpacks_and_forwards_trace_id(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.queue = queue.Queue()
        browser.after = mock.Mock()
        browser._spawn_blender_viewer = mock.Mock()
        event = (
            "launch_blender", "temp-folder", "package.glb",
            "PARTIAL package building.cfg", 4, "GLB texture objects",
            "launch-trace")
        browser.queue.put(event)

        with mock.patch.object(browser_module, "_dbg"):
            browser._poll()

        browser._spawn_blender_viewer.assert_called_once_with(
            "temp-folder", "package.glb", "PARTIAL package building.cfg",
            4, "GLB texture objects", trace_id="launch-trace")
        browser.after.assert_called_once_with(80, browser._poll)

    def test_viewer_window_focus_failure_is_logged_without_crashing(self):
        browser = object.__new__(browser_module.AssetBrowser)
        user32 = SimpleNamespace(
            EnumWindows=mock.Mock(side_effect=OSError("injected focus failure")))

        with (
            mock.patch.object(
                ctypes, "windll", SimpleNamespace(user32=user32)),
            mock.patch.object(browser_module, "_dbg_exception") as log_exception,
        ):
            browser._raise_viewer(4321)

        log_exception.assert_called_once()
        fields = log_exception.call_args.kwargs
        self.assertEqual(fields["action"], "raise interactive viewer window")
        self.assertEqual(fields["pid"], 4321)

    def test_partial_cfg_package_keeps_successful_geometry_and_reports_failed_model(self):
        cfg_path = "data/example/building.cfg"
        failed_rdm = "data/example/rdm/broken.rdm"
        good_rdm = "data/example/rdm/good.rdm"
        identity = [1.0, 0.0, 0.0, 0.0,
                    0.0, 1.0, 0.0, 0.0,
                    0.0, 0.0, 1.0, 0.0,
                    0.0, 0.0, 0.0, 1.0]
        instances = [
            (good_rdm, cfg_path, identity, None, ()),
            (failed_rdm, cfg_path, identity, None, ()),
            (failed_rdm, cfg_path, identity, None, ()),
        ]
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = {
            good_rdm.lower(): ("example.rda", object()),
            failed_rdm.lower(): ("example.rda", object()),
        }
        browser._collect_cfg_package_nodes = mock.Mock(return_value=instances)
        browser._collect_cfg_scene_markers = mock.Mock(
            return_value={"lights": [], "particles": []})
        browser._last_dep_trace = []
        browser._last_dep_counts = {
            "cfg": 1, "targets": 3, "missing": 0, "instances": len(instances),
            "capped": False, "unsupported": 0, "unverified": 0,
        }
        browser._dep_reports = {}

        merge_calls = []
        converted, merged = (glb_pieces.made({}, data) for data in (b"converted", b"merged"))

        def merge(unique_glbs, placed_instances, output, trace_id="",
                  scene_markers=None, mirror_1800=False):
            merge_calls.append((dict(unique_glbs), list(placed_instances), trace_id))
            self.assertIsNone(output)  # the viewer's build stays in memory
            return merged, 3

        def convert(path, _archive, _entry, **_kwargs):
            if path == failed_rdm:
                raise RuntimeError("converter unavailable")
            return converted, 0

        browser._convert_rdm_in_memory = convert

        with (
            mock.patch.object(browser_module.debug_tools, "log"),
            mock.patch.object(browser_module.debug_tools, "exception"),
            mock.patch.object(
                browser_module.debug_tools, "verify_glb",
                return_value={"ok": True, "triangles": 1},
            ) as verify,
            mock.patch.object(package_glb, "merge_glb_instances",
                              side_effect=merge) as merge_glb_instances,
        ):
            result = browser._build_cfg_package_glb(
                cfg_path, None, trace_id="partial-package-failure")

            self.assertIs(result[0], merged)
            self.assertEqual(verify.call_args_list, [mock.call(converted), mock.call(merged)])

        self.assertEqual(result[1:], (1, 2, 3))
        merge_glb_instances.assert_called_once()
        merged_glbs, merged_instances, _trace_id = merge_calls[0]
        self.assertEqual(len(merged_glbs), 1)
        self.assertEqual(next(iter(merged_glbs))[0], good_rdm.lower())
        self.assertEqual(len(merged_instances), 3)
        report = browser._dep_reports[cfg_path.lower()]
        self.assertEqual(report["instances"], 3)
        self.assertEqual(report["unique"], 2)
        self.assertEqual(report["converted_unique"], 1)
        self.assertEqual(report["placed"], 1)
        self.assertEqual(report["convert_failed"], 2)
        self.assertEqual(report["failed_models"], 1)
        self.assertFalse(report["conversions_complete"])
        self.assertTrue(report["partial"])
        self.assertTrue(any(
            item[1] == failed_rdm.lower()
            and item[3].startswith("CONVERT FAILED: RuntimeError: converter unavailable")
            for item in browser._last_dep_trace
        ))


if __name__ == "__main__":
    unittest.main()


class SeedBlenderUserprefTests(unittest.TestCase):
    def test_seed_copies_cached_generated_userpref(self):
        import tempfile
        import anno_asset_browser as browser_module
        with tempfile.TemporaryDirectory() as cache, tempfile.TemporaryDirectory() as config:
            def fake_run(cmd, *, env, **_kw):
                with open(os.path.join(env["BLENDER_USER_CONFIG"], "userpref.blend"), "wb") as fh:
                    fh.write(b"BLENDER")
            with (mock.patch.object(browser_module, "_cache_folder", return_value=cache),
                  mock.patch.object(browser_module.subprocess, "run", side_effect=fake_run) as run):
                browser_module._seed_blender_userpref("blender.exe", config)
                browser_module._seed_blender_userpref("blender.exe", config)
                other = os.path.join(config, "second")
                os.makedirs(other)
                browser_module._seed_blender_userpref("blender.exe", other)
            self.assertTrue(os.path.isfile(os.path.join(config, "userpref.blend")))
            self.assertTrue(os.path.isfile(os.path.join(other, "userpref.blend")))
            self.assertEqual(run.call_count, 1)  # generated once, then cached
