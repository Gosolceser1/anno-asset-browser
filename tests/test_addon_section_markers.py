"""io_annocfg writes Anno 117's [Suffix] section markers back on export."""
import importlib.util
import os
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PATH = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "section_markers.py")
spec = importlib.util.spec_from_file_location("section_markers", PATH)
section_markers = importlib.util.module_from_spec(spec)
spec.loader.exec_module(section_markers)

SOURCE = ("<Config><ConfigType>MATERIAL</ConfigType><ShaderID>8</ShaderID>"
          "<Common [ModelCommon]>Common [ModelCommon]</Common [ModelCommon]>"
          "<DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>"
          "<Normal [ModelCommon]></Normal [ModelCommon]><NORMAL_ENABLED>1</NORMAL_ENABLED>"
          "</Config><Config><ConfigType>MATERIAL</ConfigType><ShaderID>0</ShaderID>"
          "<Common [Cloth]></Common [Cloth]><DIFFUSE_ENABLED>1</DIFFUSE_ENABLED></Config>")
# What the addon exported before: suffixes stripped, empty markers self-closed.
EXPORTED = ("<Config><ConfigType>MATERIAL</ConfigType><ShaderID>8</ShaderID>"
            "<Common>Common [ModelCommon]</Common>"
            "<DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>"
            "<Normal /><NORMAL_ENABLED>1</NORMAL_ENABLED>"
            "</Config><Config><ConfigType>MATERIAL</ConfigType><ShaderID>0</ShaderID>"
            "<Common /><DIFFUSE_ENABLED>1</DIFFUSE_ENABLED></Config>")


class SectionMarkerTests(unittest.TestCase):
    def test_117_file_is_detected_by_its_markers(self):
        self.assertEqual(section_markers.detect_game(SOURCE), "117")
        plain = "<Config><ConfigType>MATERIAL</ConfigType><ShaderID>8</ShaderID></Config>"
        self.assertEqual(section_markers.detect_game(plain), "1800")
        self.assertEqual(section_markers.detect_game(""), "1800")

    def test_a_marker_less_cfg_falls_back_to_its_path(self):
        plain = "<Config><ConfigType>MAIN</ConfigType></Config>"
        self.assertEqual(
            section_markers.detect_game(plain, r"C:\rda\shared\base\a.cfg"), "117")
        self.assertEqual(
            section_markers.detect_game(plain, r"C:\rda\data\base\graphics\a.cfg"), "117")
        self.assertEqual(
            section_markers.detect_game(plain, r"C:\rda\data\graphics\a.cfg"), "1800")

    def test_the_app_or_user_can_pin_the_game(self):
        plain = "<Config><ConfigType>MAIN</ConfigType></Config>"
        # A 117 feedback-only cfg under data/dlc has neither marker nor path hint.
        self.assertEqual(
            section_markers.detect_game(plain, r"C:\mods\data\dlc03\a.cfg", "117"), "117")
        self.assertEqual(
            section_markers.detect_game(plain, r"C:\mods\data\dlc03\a.cfg", "1800"), "1800")
        # A marker is stronger than a stale hint.
        self.assertEqual(section_markers.detect_game(SOURCE, "", "1800"), "117")

    def test_round_trip_restores_the_source_markers(self):
        own = section_markers.source_suffixes(SOURCE)
        self.assertEqual(section_markers.restore_suffixes(EXPORTED, own), SOURCE)

    def test_shipped_table_alone_picks_cloth_by_shader(self):
        self.assertEqual(section_markers.restore_suffixes(EXPORTED), SOURCE)

    def test_plain_empty_fields_stay_plain(self):
        text = "<Config><ShaderID>8</ShaderID><cModelDiffTex /><Foo /><Bar>1</Bar></Config>"
        self.assertEqual(section_markers.restore_suffixes(text), text)

    def test_file_with_only_named_markers_still_restores(self):
        # 117 flower_bed_01: every marker is the named kind, so there is no empty
        # one to record; "" made export skip the restore (19 markers lost).
        source = ("<Config><ShaderID>8</ShaderID>"
                  "<Common [ModelCommon]>Common [ModelCommon]</Common [ModelCommon]>"
                  "<DIFFUSE_ENABLED>1</DIFFUSE_ENABLED></Config>")
        own = section_markers.source_suffixes(source)
        self.assertTrue(own)
        exported = ("<Config><ShaderID>8</ShaderID><Common>Common [ModelCommon]</Common>"
                    "<DIFFUSE_ENABLED>1</DIFFUSE_ENABLED></Config>")
        self.assertEqual(section_markers.restore_suffixes(exported, own), source)

    def test_1800_file_has_no_markers(self):
        self.assertEqual(section_markers.source_suffixes("<Config><ShaderID>8</ShaderID></Config>"), "")


if __name__ == "__main__":
    unittest.main()
