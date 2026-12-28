"""Plant effects switch off the sky reflection and fade highlights at zero gloss, read from the shipped shaders."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import shader_sources  # noqa: E402

PLANT = """#define BRDF_DISABLE_ENVMAP_REFLECTION // look
#define BRDF_DISABLE_SPEC_ON_ZERO_GLOSS
#ifdef DISABLE_PLANT_GLOSSINESS
    #define BRDF_DISABLE_SPEC_LIGHTING
#endif
// #define COMMENTED_OUT
"""
LIGHTING = """#ifndef BRDF_DISABLE_ENVMAP_REFLECTION
    specular *= LinearStep(0.0, 0.25, 1.0 - roughness);
#endif
"""
FILES = {"data/shaders/fx/prop_plant.fx": PLANT, "data/shaders/include/functions_pbr_lighting.fxh": LIGHTING}


class PlantSpecularTests(unittest.TestCase):
    def setUp(self):
        shader_sources.uninstall()      # another test may have read the shipped files
        self.addCleanup(shader_sources.uninstall)

    def read(self, path):
        return FILES.get(path)

    def test_only_unconditional_switches_count(self):
        names = shader_sources.effect_defines("1800", "data/shaders/fx/prop_plant.fx", read=self.read)
        self.assertEqual(names, {"BRDF_DISABLE_ENVMAP_REFLECTION", "BRDF_DISABLE_SPEC_ON_ZERO_GLOSS"})

    def test_the_fade_width_comes_from_the_lighting_include(self):
        path = "data/shaders/include/functions_pbr_lighting.fxh"
        self.assertEqual(shader_sources.source_number(
            "1800", path, r"LinearStep\(\s*0\.0\s*,\s*([0-9.]+)f?\s*,\s*1\.0\s*-\s*roughness\s*\)", "fade",
            read=self.read), 0.25)

    def test_the_shader_scales_highlights_and_reflection(self):
        import gl_viewer
        source = gl_viewer.FRAG_SRC if hasattr(gl_viewer, "FRAG_SRC") else ""
        if not source:
            source = next(v for k, v in vars(gl_viewer).items() if isinstance(v, str) and "u_zero_gloss_fade" in v)
        self.assertIn("clamp((1.0 - roughness) / u_zero_gloss_fade, 0.0, 1.0)", source)
        self.assertIn("reflections *= env_scale;", source)


if __name__ == "__main__":
    unittest.main()
