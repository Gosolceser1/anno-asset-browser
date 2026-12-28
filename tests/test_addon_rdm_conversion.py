import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADDON_DIR = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg")
sys.path.insert(0, ADDON_DIR)

from rdm_conversion import run_rdm4_animation_to_glb, run_rdm4_to_glb


class RdmConversionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.converter = self.root / "rdm4-bin"
        self.converter.write_bytes(b"converter")
        self.model = self.root / "model.rdm"
        self.model.write_bytes(b"rdm data")
        self.animation = self.root / "animation.rdm"
        self.animation.write_bytes(b"animation data")
        self.output = self.root / "staging"
        self.output.mkdir()

    def test_runs_converter_with_argument_list_and_validates_output(self):
        def fake_run(command, **kwargs):
            generated = self.output / "model.glb"
            generated.write_bytes(b"glTF staged output")
            return SimpleNamespace(returncode=0, stdout="", stderr="")

        with mock.patch("rdm_conversion.subprocess.run", side_effect=fake_run) as run:
            result = run_rdm4_to_glb(
                self.converter, self.model, self.output, timeout=17)

        self.assertEqual(result, self.output / "model.glb")
        self.assertEqual(run.call_args.args[0][0], str(self.converter))
        self.assertIn("--input", run.call_args.args[0])
        self.assertIn(str(self.model), run.call_args.args[0])
        self.assertIn("-n", run.call_args.args[0])
        self.assertEqual(run.call_args.kwargs["cwd"], str(self.output))
        self.assertEqual(run.call_args.kwargs["timeout"], 17)
        self.assertFalse((self.root / "model.glb").exists())

    def test_missing_converter_has_path_context(self):
        with self.assertRaisesRegex(FileNotFoundError, "missing-rdm4"):
            run_rdm4_to_glb(self.root / "missing-rdm4", self.model, self.output)

    def test_timeout_has_model_context(self):
        timeout = subprocess.TimeoutExpired("rdm4", 17)
        with mock.patch("rdm_conversion.subprocess.run", side_effect=timeout):
            with self.assertRaisesRegex(RuntimeError, r"timed out after 17s.*model.rdm"):
                run_rdm4_to_glb(self.converter, self.model, self.output, timeout=17)

    def test_animation_conversion_stays_in_staging(self):
        def fake_run(command, **kwargs):
            output = Path(kwargs["cwd"]) / "out.glb"
            output.write_bytes(b"glTF animation")
            return SimpleNamespace(returncode=0, stdout="", stderr="")

        with mock.patch(
                "rdm_conversion.subprocess.run", side_effect=fake_run) as run:
            result = run_rdm4_animation_to_glb(
                self.converter, self.model, self.animation, self.output)

        self.assertEqual(result, self.output / "out.glb")
        self.assertTrue(result.is_file())
        adjacent = self.model.parent / f"{self.model.stem}_a_{self.animation.stem}.glb"
        self.assertFalse(adjacent.exists())
        command = run.call_args.args[0]
        self.assertIn("-sam", command)
        self.assertIn(str(self.animation), command)

    def test_nonzero_or_empty_output_is_rejected(self):
        with mock.patch(
                "rdm_conversion.subprocess.run",
                return_value=SimpleNamespace(returncode=4, stdout="", stderr="bad model")):
            with self.assertRaisesRegex(RuntimeError, "bad model"):
                run_rdm4_to_glb(self.converter, self.model, self.output)

        def empty_output(command, **_kwargs):
            (self.output / "model.glb").write_bytes(b"")
            return SimpleNamespace(returncode=0, stdout="", stderr="")

        with mock.patch("rdm_conversion.subprocess.run", side_effect=empty_output):
            with self.assertRaisesRegex(RuntimeError, "empty"):
                run_rdm4_to_glb(self.converter, self.model, self.output)


if __name__ == "__main__":
    unittest.main()
