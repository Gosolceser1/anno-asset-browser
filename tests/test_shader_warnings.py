"""Warnings about shaders say something: a wrong path or a wrong name, nothing else."""
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_probe_volume  # noqa: E402
import gl_viewer  # noqa: E402
import shader_sources  # noqa: E402


class IncludeTests(unittest.TestCase):
    def test_an_include_is_found_beside_the_file_that_names_it(self):
        self.assertEqual(shader_sources.included(
            "data/shaders/fx/model.fx", '#include "../include/global.fxh"\n#include "own.fxh"\n'),
            ["data/shaders/include/global.fxh", "data/shaders/fx/own.fxh"])

    def test_the_probe_volume_reads_what_an_effect_includes(self):
        files = {"data/shaders/fx/a.fx": '#include "../include/b.fxh"\n#define ONE\n',
                 "data/shaders/include/b.fxh": "#define TWO\n"}
        for game in ("117", "1800"):
            with self.subTest(game=game):
                self.addCleanup(shader_sources.uninstall)
                shader_sources.install(files.get, key=lambda name=game: (name, 1), game=game)
                self.assertEqual(gl_probe_volume._defines(game, "data/shaders/fx/a.fx"),
                                 {"ONE", "TWO"})


class UniformTests(unittest.TestCase):
    def reported(self, locations):
        viewer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        with mock.patch.object(gl_viewer, "_dbg_viewer") as log:
            viewer._report_uniforms("main", locations)
        return [(call.kwargs["level"], call.kwargs.get("missing")) for call in log.mock_calls]

    def test_only_a_name_in_no_shader_is_a_warning(self):
        self.assertEqual(self.reported({"u_proj": 3}), [])
        self.assertEqual(self.reported({"u_proj": -1}), [("INFO", None)])
        self.assertEqual(self.reported({"u_projj": -1, "u_proj": -1}),
                         [("WARN", ["u_projj"]), ("INFO", None)])


if __name__ == "__main__":
    unittest.main()
