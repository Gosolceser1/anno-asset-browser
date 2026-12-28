"""Start-up guard of anno_rda_gui: failures before the window is up must be
logged and shown, because the Windows launcher runs pythonw (no console)."""
import os
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_gui as gui  # noqa: E402


def _exc_info(error):
    try:
        raise error
    except type(error):
        return sys.exc_info()


class VersionCheckTests(unittest.TestCase):
    def test_supported_python_has_no_problem(self):
        self.assertEqual(gui.python_version_problem(gui.MIN_PYTHON + (0,)), "")
        self.assertEqual(gui.python_version_problem((3, 99, 1)), "")

    def test_old_python_names_both_versions(self):
        problem = gui.python_version_problem((3, 9, 7))
        self.assertIn("Python 3.10 or newer is required", problem)
        self.assertIn("this is Python 3.9.7", problem)


class ReportStartupFailureTests(unittest.TestCase):
    def test_traceback_is_logged_and_dialog_names_error_and_log(self):
        show = mock.Mock()
        with tempfile.TemporaryDirectory() as tmp:
            log_dir = os.path.join(tmp, "logs")
            path = gui.report_startup_failure(
                "The GUI stopped with an error.", _exc_info(RuntimeError("boom")),
                log_dir=log_dir, show=show)
            self.assertEqual(path, os.path.join(log_dir, gui.STARTUP_LOG_NAME))
            with open(path, encoding="utf-8") as handle:
                text = handle.read()
        self.assertIn("The GUI stopped with an error.", text)
        self.assertIn("Traceback (most recent call last)", text)
        self.assertIn("RuntimeError: boom", text)
        show.assert_called_once()
        title, message = show.call_args.args
        self.assertEqual(title, gui.STARTUP_TITLE)
        self.assertIn("RuntimeError: boom", message)
        self.assertIn(path, message)

    def test_failures_are_appended(self):
        with tempfile.TemporaryDirectory() as tmp:
            gui.report_startup_failure("first", log_dir=tmp, show=mock.Mock())
            path = gui.report_startup_failure("second", log_dir=tmp, show=mock.Mock())
            with open(path, encoding="utf-8") as handle:
                text = handle.read()
        self.assertLess(text.index("first"), text.index("second"))

    def test_unwritable_log_is_reported_in_the_dialog(self):
        show = mock.Mock()
        with tempfile.TemporaryDirectory() as tmp:
            blocker = os.path.join(tmp, "not-a-dir")
            with open(blocker, "w", encoding="utf-8"):
                pass
            path = gui.report_startup_failure("broken", log_dir=blocker, show=show)
        self.assertEqual(path, "")
        self.assertIn("No log was written", show.call_args.args[1])


class ShowStartupErrorTests(unittest.TestCase):
    def test_tk_dialog_is_used_when_tk_works(self):
        fake_root = mock.Mock()
        with mock.patch("tkinter.Tk", return_value=fake_root), \
                mock.patch("tkinter.messagebox.showerror") as showerror, \
                mock.patch("sys.stderr"):
            how = gui.show_startup_error("title", "text")
        self.assertEqual(how, "tk")
        showerror.assert_called_once_with("title", "text", parent=fake_root)
        fake_root.destroy.assert_called_once()

    def test_without_tk_falls_back_and_says_why(self):
        import tkinter
        with mock.patch("tkinter.Tk", side_effect=tkinter.TclError("no display")), \
                mock.patch.object(gui.sys, "platform", "linux"), \
                mock.patch("sys.stderr") as stderr:
            how = gui.show_startup_error("title", "text")
        self.assertEqual(how, "stderr")
        written = "".join(call.args[0] for call in stderr.write.call_args_list)
        self.assertIn("text", written)
        self.assertIn("TclError: no display", written)


class RunGuardedTests(unittest.TestCase):
    def test_normal_exit_code_passes_through(self):
        show = mock.Mock()
        self.assertEqual(gui.run_guarded(entry=lambda: 0, show=show), 0)
        show.assert_not_called()

    def test_exception_from_app_construction_is_reported(self):
        show = mock.Mock()

        def failing_entry():
            raise ValueError("App() failed")

        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(gui, "startup_log_dir", return_value=(tmp, "")):
            code = gui.run_guarded(entry=failing_entry, show=show)
            with open(os.path.join(tmp, gui.STARTUP_LOG_NAME), encoding="utf-8") as handle:
                text = handle.read()
        self.assertEqual(code, 1)
        self.assertIn("ValueError: App() failed", text)
        self.assertIn("ValueError: App() failed", show.call_args.args[1])


class CleanDestroyTests(unittest.TestCase):
    def test_app_destroy_cancels_poll_and_drain_timers(self):
        import time
        import debug_tools

        with (
            mock.patch.object(debug_tools, "start", lambda *_a, **_k: ""),
            mock.patch.object(debug_tools, "log", lambda *_a, **_k: None),
            mock.patch.object(gui.App, "refresh_installs", lambda _self: None),
        ):
            app = gui.App()
            app.withdraw()
            app.update_idletasks()
            app.update()
            time.sleep(0.12)
            app.destroy()
            self.assertTrue(app._closing)
            self.assertIsNone(app._drain_id)
            self.assertTrue(app.browser._destroyed)
            self.assertIsNone(app.browser._poll_after_id)


if __name__ == "__main__":
    unittest.main()
