"""The add-on imports ShaderID 6 (model_decal.fx in both games) and ShaderID 1
decals as alpha-blended materials, like the engine's FORCE_ALPHA_BLEND; they
were dithered. The shader modules need Blender, so the source is parsed."""
import ast
import os
import types
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHADERS = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "shaders")


def _class(module, name):
    with open(os.path.join(SHADERS, module), encoding="utf-8") as fh:
        tree = ast.parse(fh.read())
    return next(node for node in tree.body
                if isinstance(node, ast.ClassDef) and node.name == name)


def _render_method(module, name):
    for node in _class(module, name).body:
        if isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") == "render_method":
            return ast.literal_eval(node.value)
    return None


def _apply_render_method():
    method = next(node for node in _class("shader_base.py", "AnnoBasicShader").body
                  if isinstance(node, ast.FunctionDef) and node.name == "apply_render_method")
    namespace = {}
    exec(compile(ast.Module([method], []), "shader_base.py", "exec"), namespace)
    return namespace["apply_render_method"]


class MissingColorTests(unittest.TestCase):
    """A material without cDiffuseColor has the effect's own white, not black."""

    def test_a_colour_the_material_leaves_out(self):
        class Base:
            def __init__(self, default_value, is_invalid):
                self.default_value = default_value

            def has_default_value(self):
                return self.default_value is not None

        names = {"AbstractLink": Base, "ET": types.SimpleNamespace(Element=None)}
        exec(compile(ast.Module([_class("shader_components.py", "ColorLink")], []),
                     "shader_components.py", "exec"), names)
        for missing, expected in ((True, (1.0, 0.5, 1.0, 1.0)), (False, (0.0, 0.5, 0.0, 1.0))):
            link = names["ColorLink"]("c", "cDiffuseColor", default_value=(1.0,) * 4,
                                      default_if_missing=missing)
            socket = types.SimpleNamespace(default_value=None)
            link.get_input = lambda _material, found=socket: found
            fields = {"cDiffuseColor.g": types.SimpleNamespace(text="0.5")}
            link.to_blender(None, types.SimpleNamespace(find=fields.get), None)
            self.assertEqual(socket.default_value, expected)


class DecalBlendTests(unittest.TestCase):
    def test_decal_shaders_blend_and_others_keep_the_default(self):
        self.assertEqual(_render_method("destruct_shader.py", "DestructShader"), "BLENDED")
        self.assertEqual(_render_method("decal_shader.py", "DecalShader"), "BLENDED")
        self.assertIsNone(_render_method("shader_base.py", "AnnoBasicShader"))

    def test_render_method_on_new_and_old_blender(self):
        apply = _apply_render_method()
        shader = types.SimpleNamespace(render_method="BLENDED")
        new = types.SimpleNamespace(surface_render_method="DITHERED")
        apply(shader, new)
        self.assertEqual(new.surface_render_method, "BLENDED")
        old = types.SimpleNamespace(blend_method="OPAQUE")
        apply(shader, old)
        self.assertEqual(old.blend_method, "BLEND")
        untouched = types.SimpleNamespace(surface_render_method="DITHERED")
        apply(types.SimpleNamespace(render_method=None), untouched)
        self.assertEqual(untouched.surface_render_method, "DITHERED")


if __name__ == "__main__":
    unittest.main()
