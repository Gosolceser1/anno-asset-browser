"""rust/files reads the materials of Anno 1800's effects as material_params does."""
import random
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import material_params  # noqa: E402
import rust_effects  # noqa: E402
import rust_library  # noqa: E402
import rust_names  # noqa: E402

KEYWORDS = {"material": "material", "category": "category", "define": "define",
            "types": frozenset(("float", "color"))}
LINES = (
    "#define A", "#define A 1", "#define B 2 // two", "#define C \\", "#define A(x) x", "#undef A",
    "#ifdef A", "#ifndef B", "#if A", "#if defined(A) && B == 2", "#if !defined A || (B < 3)",
    "#if A >= ", "#if (A", "# if 0", "#elif B", "#elif defined C", "#else", "#else", "#endif",
    "#endif", "#endif // done", "#include \"b.fxh\"", "  #include <c.fxh>", "#include \"gone.fxh\"",
    "#include c.fxh", "/* #endif", "*/", "/* x */", "// material Q { category R }", "",
    "material M {", "}", "category Glass;", "float f { min = -1.5, max = 2 }", "odd - 3",
    "color c { default = color(1, 2, .5), name = \"a // b\", flag }", "define D { value = \"1\" }",
    "float g", "\"open", "a-1 b - 2 // c", "material N { float h { x = ((1), 2) }; }", "\f x",
)


@unittest.skipIf(rust_library.load("files", rust_names.VERSION) is None, "no Rust library")
class SameAnswerTests(unittest.TestCase):
    def _of(self, files):
        def resolve(_path, target):
            return target
        return list(material_params._fx_materials_of(["a.fx", "d.fx"], files.get, resolve, KEYWORDS))

    def _python(self, files):
        with mock.patch.object(rust_effects, "read", return_value=None):
            return self._of(files)

    @staticmethod
    def _source(chance, name):
        """A file that includes only later ones: a circle would double with each round."""
        lines = [line for line in chance.choices(LINES, k=25)
                 if "#include" not in line or name.endswith(".fx") or name < "c" and "c.fxh" in line]
        return chance.choice(("\n", "\r\n")).join(lines)

    def test_made_up_sources(self):
        chance = random.Random(5)
        entries = problems = 0
        for _ in range(600):
            files = {name: self._source(chance, name) for name in ("a.fx", "b.fxh", "c.fxh", "d.fx")}
            found = self._of(files)
            self.assertEqual(found, self._python(files))
            entries += sum(len(one[1]) for one in found)
            problems += sum(len(one[2]) for one in found)
        self.assertGreater(min(entries, problems), 500)

    def test_the_common_text_is_not_left_to_python(self):
        files = {"a.fx": "\n".join(LINES) + "// \xe4", "b.fxh": "", "c.fxh": "#define E 1"}
        with mock.patch.object(material_params, "_fx_preprocess") as python:
            self.assertEqual(len(self._of(files)), 1)
        python.assert_not_called()

    def test_a_letter_that_python_has_to_judge(self):
        files = {"a.fx": "material M\xe4 { category X }"}
        self.assertEqual(self._of(files), [("a.fx", [("category", "X", {}, "M\xe4")], [])])

    def test_an_endless_include(self):
        files = {"a.fx": "#include \"a.fx\""}
        self.assertEqual(self._of(files), self._python(files))


if __name__ == "__main__":
    unittest.main()
