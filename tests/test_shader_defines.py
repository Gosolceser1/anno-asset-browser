"""Shipped shader defines and renderer constant lookup (app/shader_defines.py)."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_viewer  # noqa: E402
import shader_defines  # noqa: E402


SAMPLE = """
#define PI 3.141592653589793
#define SHADER_QUALITY 2
#ifndef MAX_ANISOTROPY
    #define MAX_ANISOTROPY 8
#endif
#ifndef BRDF_SHADOW_RADIUS
    #define BRDF_SHADOW_RADIUS\t1.5 // comment
#endif
#ifndef BRDF_SHADOW_SAMPLES
    #define BRDF_SHADOW_SAMPLES\t6
#endif
#define PAREN_VALUE (0.25)
#define HEX_VALUE 0x10
/* #define COMMENTED_OUT 99 */
#define FUNCTION_LIKE(x) ((x) + 1)
#define BRDF_SHADOW_RADIUS 99
"""


class ParseTests(unittest.TestCase):
    def test_parse_and_numeric_lookup(self):
        defines = shader_defines.ShaderDefines.from_text(SAMPLE)
        self.assertEqual(defines.number("BRDF_SHADOW_RADIUS"), 1.5)
        self.assertEqual(defines.integer("BRDF_SHADOW_SAMPLES"), 6)
        self.assertEqual(defines.integer("MAX_ANISOTROPY"), 8)
        self.assertEqual(defines.number("PAREN_VALUE"), 0.25)
        self.assertEqual(defines.number("HEX_VALUE"), 16.0)
        self.assertEqual(defines.raw("PI"), "3.141592653589793")
        self.assertNotIn("COMMENTED_OUT", defines.values)
        self.assertIsNone(defines.raw("FUNCTION_LIKE"))

    def test_missing_or_non_numeric_defines_report_nf(self):
        defines = shader_defines.ShaderDefines.from_text(
            "#define TEXT hello\n#define FRACTION 1.5\n")
        logged = []
        with mock.patch.object(shader_defines, "_log",
                               side_effect=lambda *a, **k: logged.append((a, k))):
            self.assertIsNone(defines.raw("MISSING", report_missing=True))
            self.assertIsNone(defines.number("TEXT", report_missing=True))
            self.assertIsNone(defines.integer("FRACTION", report_missing=True))
        self.assertTrue(all(k.get("code") == "NF-SHADER-DEFINE" for _a, k in logged))
        self.assertEqual(len(logged), 3)

    def test_load_defines_reads_bytes_text_and_reports_missing(self):
        seen = []
        defines = shader_defines.load_defines(
            "117", lambda path: (seen.append(path), SAMPLE.encode("utf-8"))[1])
        self.assertEqual(seen, [shader_defines.DEFINES_PATH])
        self.assertEqual(defines.integer("BRDF_SHADOW_SAMPLES"), 6)
        self.assertEqual(shader_defines.load_defines(
            "117", lambda _path: SAMPLE).number("BRDF_SHADOW_RADIUS"), 1.5)
        logged = []
        with mock.patch.object(shader_defines, "_log",
                               side_effect=lambda *a, **k: logged.append((a, k))):
            self.assertEqual(shader_defines.load_defines("117", None).values, {})
            self.assertEqual(shader_defines.load_defines("117", lambda _p: b"").values, {})
            def broken(_path):
                raise OSError("archive entry missing")
            self.assertEqual(shader_defines.load_defines("117", broken).values, {})
        self.assertEqual(len(logged), 3)
        self.assertTrue(all(k.get("code") == "NF-SHADER-DEFINE" for _a, k in logged))


class RendererDefinesTests(unittest.TestCase):
    def test_renderer_reads_defines_once_per_viewer_source(self):
        calls = []

        def reader(path):
            calls.append(path)
            return SAMPLE.encode("utf-8")

        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        viewer = SimpleNamespace(engine_files=("117", reader))
        first = renderer._shader_defines(viewer)
        second = renderer._shader_defines(viewer)
        self.assertIs(first, second)
        self.assertEqual(calls, [shader_defines.DEFINES_PATH])
        self.assertEqual(first.number("BRDF_SHADOW_RADIUS"), 1.5)
        self.assertEqual(first.integer("BRDF_SHADOW_SAMPLES"), 6)


if __name__ == "__main__":
    unittest.main()
