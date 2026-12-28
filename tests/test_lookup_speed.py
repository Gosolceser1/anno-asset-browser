"""The speed fixes keep the old answers: the movement section reader and the
shader file-name index."""
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402,F401

import anno_asset_browser  # noqa: E402
import material_params  # noqa: E402
import shader_sources  # noqa: E402

FX_SAMPLES = (
    'material mModelCommon { define DIFFUSE_ENABLED { Default = 1, Min = -0.5 }; }',
    'float4 cColor = float4(1.0,-2,3.5e-1, .5); // tail comment\nx',
    '/* block\n comment */ a/b /*/ still comment */ c',
    '"string with // and /* inside" "unterminated',
    'a-b - -1 -x _under.score 9lives \t\r\n end // no newline',
    '/* unterminated block',
    '',
)


class FxTokenizerTest(unittest.TestCase):
    def test_regex_scanner_matches_the_character_loop(self):
        for text in FX_SAMPLES:
            self.assertEqual(material_params._fx_tokenize(text),
                             material_params._fx_tokenize_chars(text), text)

    def test_prepared_lines_give_the_same_preprocessed_output(self):
        sources = {"a.fx": '#include "b.fxh"\n#include "b.fxh"\nA /* x\n y */ B\n',
                   "b.fxh": "#ifdef X\nno\n#else\nyes \\\n  joined\n#endif\n"}
        def run(prepared):
            output, problems = [], []
            material_params._fx_preprocess("a.fx", sources["a.fx"], sources.get,
                                           lambda _f, target: target, {}, output,
                                           problems, prepared=prepared)
            return output, problems
        self.assertEqual(run(None), run({}))

BLOCKS = (
    "<Walking><Speed>2.5</Speed></Walking>",
    "<Other><Speed>9</Speed></Other><Walking><Speed> 3 </Speed></Walking>",
    "<Walking><Rest>1</Rest></Walking><Walking><Speed>4</Speed></Walking>",
    "<Walking><Rest>1</Rest></Walking><Speed>7</Speed>",
    "<Walking><Rest>1</Rest><Speed>5</Speed>",
    "<Speed>6</Speed>",
    "",
)


class SectionReaderTest(unittest.TestCase):
    def test_same_answer_as_the_tempered_regex(self):
        old = re.compile(r"<Walking>(?:(?!</Walking>).)*?<Speed>\s*([^<\s]+)\s*<", re.S)
        new = anno_asset_browser._section_value_reader("Walking", "Speed")
        for block in BLOCKS:
            found = old.search(block)
            self.assertEqual(new(block), found.group(1) if found else None, block)


class NameIndexTest(unittest.TestCase):
    def tearDown(self):
        shader_sources.uninstall()

    def test_first_path_wins_and_a_new_index_is_read(self):
        entries = ["data/shaders/fx/A.fx", "data/other/a.fx", "data/shaders/include/b.fxh"]
        shader_sources.install(lambda path: "", entries=entries, game="1800")
        self.assertEqual(shader_sources.effect_path_for_basename("a.fx"), "data/shaders/fx/a.fx")
        self.assertEqual(shader_sources.effect_path_for_basename("B.FXH"),
                         "data/shaders/include/b.fxh")
        self.assertEqual(shader_sources.effect_path_for_basename("missing.fx"), "")
        shader_sources.install(lambda path: "", entries=["x/c.fx"], game="117")
        self.assertEqual(shader_sources.effect_path_for_basename("a.fx"), "")
        self.assertEqual(shader_sources.effect_path_for_basename("c.fx"), "x/c.fx")


if __name__ == "__main__":
    unittest.main()
