import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

from package_debug import unshipped_models_reason  # noqa: E402

CFG = ("<Config><Models><Config><ConfigType>MODEL</ConfigType>"
       "<FileName>data\\base\\graphics\\a\\crowd_m.rdm</FileName></Config>"
       "<Config><ConfigType>MODEL</ConfigType>"
       "<FileName>data\\base\\graphics\\a\\crowd_f.rdm</FileName></Config></Models></Config>")


class UnshippedModelsTests(unittest.TestCase):
    def test_every_model_missing_is_named_as_a_game_data_gap(self):
        # 117 coliseum_crowd.cfg: six resident models no archive ships.
        reason = unshipped_models_reason(CFG, lambda path: False)
        self.assertIn("none of this CFG's 2 model file(s) ship", reason)
        self.assertIn("data/base/graphics/a/crowd_m.rdm", reason)

    def test_one_shipped_model_gives_no_reason(self):
        shipped = {"data/base/graphics/a/crowd_f.rdm"}
        self.assertEqual(unshipped_models_reason(CFG, shipped.__contains__), "")

    def test_an_empty_baked_copy_is_named_as_such(self):
        from package_debug import empty_copy_reason
        self.assertIn("ships empty", empty_copy_reason(CFG, "<Config></Config>"))
        self.assertEqual(empty_copy_reason(CFG, CFG), "")
        self.assertEqual(empty_copy_reason("<Config></Config>", "<Config></Config>"), "")

    def test_parts_that_all_miss_are_counted(self):
        from package_debug import missing_parts_reason
        lost = {"resolution_status": "MISSING", "requested_path": "a/hull.cfg"}
        self.assertIn("none of the 2 part(s)", missing_parts_reason([lost, lost]))
        self.assertIn("a/hull.cfg", missing_parts_reason([lost]))
        self.assertEqual(missing_parts_reason([lost, {"resolution_status": "a.rdm"}]), "")
        self.assertEqual(missing_parts_reason([]), "")

    def test_a_cfg_without_models_gives_no_reason(self):
        self.assertEqual(unshipped_models_reason("<Config></Config>", lambda path: False), "")

    def test_light_and_effect_only_children_report_nothing_to_draw(self):
        from package_debug import NOTHING_TO_DRAW, non_mesh_children_reason

        comps = [
            {"resolution_status": "SKIPPED as mesh: light-only CFG; its light is drawn as a scene marker"},
            {"resolution_status": "SKIPPED as mesh: particle effect; not a 3D mesh"},
        ]
        reason = non_mesh_children_reason(comps)
        self.assertTrue(reason.startswith(NOTHING_TO_DRAW))
        self.assertIn("1 light-only CFG(s)", reason)
        self.assertIn("1 particle/effect reference(s)", reason)
        self.assertEqual(non_mesh_children_reason([]), "")
        self.assertEqual(
            non_mesh_children_reason([{"resolution_status": "MISSING"}]), "")


if __name__ == "__main__":
    unittest.main()
