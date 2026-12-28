import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import package_debug


class _Browser:
    def __init__(self):
        self.app = type("App", (), {"game": "117"})()
        self.entries = {"data/example/building.cfg": ("a.rda", object())}
        self.calls = []
        self._last_dep_counts = {"instances": 1, "missing": 0}
        self._last_dep_trace = [("model", "model.rdm", 0, "ok")]
        self._last_package_components = [{"kind": "model"}]

    def _collect_cfg_package_nodes(self, cfg_path, include_props=True,
                                   trace_id=""):
        self.calls.append(cfg_path)
        return [("data/example/rdm/model.rdm", cfg_path,
                 [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1],
                 (), ())]

    def _read_entry(self, path):
        return """<Config><ConfigType>MAIN</ConfigType>
        <Models><Config><ConfigType>MODEL</ConfigType>
        <FileName>data/example/rdm/model.rdm</FileName></Config></Models>
        </Config>"""

    def _material_records_for(self, cfg_path, rdm_path, trace_id=""):
        return [{
            "name": "cloth", "shader": 0, "vertex_format": "P4h_C4b",
            "uninterpreted_prp_fields": ("cWindColorBoost", "cAlphaRef"),
            "texture_references": (("cModelNormalTex", "normal.psd", ""),),
        }]

    def _pick_ref(self, target, ext, with_confidence=False):
        return ("", "") if with_confidence else ""


class PackageDebugTests(unittest.TestCase):
    def test_report_collects_unmapped_material_state(self):
        report = package_debug.build_report(
            _Browser(), "data/example/building.cfg")
        self.assertEqual(report["placements"], 1)
        self.assertEqual(report["unmapped_shader_ids"], [])
        self.assertEqual(report["c4b_materials"][0]["shaderName"], "cloth")
        self.assertEqual(report["prp_fields"][0]["count"], 2)
        self.assertEqual(
            report["unbound_texture_refs"][0]["field"], "cModelNormalTex")
        text = package_debug.format_report(report)
        self.assertIn("C4b", text)
        self.assertIn("cModelNormalTex", text)


if __name__ == "__main__":
    unittest.main()
