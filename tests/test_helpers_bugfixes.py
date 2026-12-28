"""Regression tests for helper-module bug fixes (no GPU or Blender needed)."""
import os
import sys
import tempfile
import types
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import blender_preview_utils
import blender_setup
import gl_viewer
import package_debug


class _Links(list):
    def remove(self, link):  # tree.links.remove
        pass

    def new(self, *_args):
        pass


class _Socket:
    def __init__(self):
        self.links = []
        self.default_value = 0.0


class _Inputs(dict):
    pass


class _Principled:
    type = "BSDF_PRINCIPLED"

    def __init__(self):
        self.inputs = _Inputs({"Alpha": _Socket(), "Base Color": _Socket()})


class _LegacyMaterial:
    """A pre-4.2 material: no surface_render_method, has blend_method."""

    __slots__ = ("node_tree", "blend_method", "alpha_threshold", "name", "_data")

    def __init__(self, mode):
        self.node_tree = types.SimpleNamespace(nodes=[_Principled()], links=_Links())
        self.blend_method = "UNSET"
        self.alpha_threshold = 0.0
        self.name = "mat"
        self._data = {"annoRda": {"alphaMode": mode}}

    def get(self, key, default=None):
        return self._data.get(key, default)


class PreviewAlphaFallbackTests(unittest.TestCase):
    def test_legacy_blender_keeps_opaque_materials_opaque(self):
        material = _LegacyMaterial("OPAQUE")
        blender_preview_utils.configure_anno_material_alpha(material)
        self.assertEqual(material.blend_method, "OPAQUE")

    def test_legacy_blender_mask_and_blend(self):
        mask = _LegacyMaterial("MASK")
        blender_preview_utils.configure_anno_material_alpha(mask)
        self.assertEqual(mask.blend_method, "CLIP")
        blend = _LegacyMaterial("BLEND")
        blender_preview_utils.configure_anno_material_alpha(blend)
        self.assertEqual(blend.blend_method, "BLEND")


class PackageDebugShaderTests(unittest.TestCase):
    def test_non_numeric_shader_does_not_abort_report(self):
        browser = types.SimpleNamespace(
            _collect_cfg_package_nodes=lambda *a, **k: [
                ("a.rdm", "owner", [1.0] + [0.0] * 15, (), None)],
            _read_entry=lambda _path: "",
            _collect_cfg_scene_markers=lambda _path: {},
            _material_records_for=lambda _cfg, _rdm: [{"shader": ""}, {"shader": None}],
            entries={},
        )
        report = package_debug.build_report(browser, "x.cfg")
        self.assertEqual(report["shader_ids"], {"-1": 2})

    def test_prp_fields_named_and_not_repeated_per_placement(self):
        node = ("dir/a.rdm", "owner", [1.0] + [0.0] * 15, (), None)
        browser = types.SimpleNamespace(
            _collect_cfg_package_nodes=lambda *a, **k: [node, node],
            _read_entry=lambda _path: "",
            _collect_cfg_scene_markers=lambda _path: {},
            _material_records_for=lambda _cfg, _rdm: [
                {"shader": 1, "uninterpreted_prp_fields": ["cOpacity"]}],
            entries={},
        )
        report = package_debug.build_report(browser, "x.cfg")
        self.assertEqual(len(report["prp_fields"]), 1)
        self.assertIn("a.rdm material 0: 1 raw field(s): cOpacity",
                      package_debug.format_report(report))


class BlenderSetupVersionProbeTests(unittest.TestCase):
    def test_unversioned_old_blender_is_left_untouched(self):
        with tempfile.TemporaryDirectory() as folder:
            blender = os.path.join(folder, "blender.exe")
            open(blender, "wb").close()
            with (
                mock.patch.object(blender_setup, "blender_version", return_value="3.6"),
                mock.patch.object(blender_setup, "_copy_tree") as copy_tree,
            ):
                ok, message = blender_setup.ensure(blender, os.path.join(folder, "app"))
            self.assertFalse(ok)
            self.assertIn("3.6", message)
            copy_tree.assert_not_called()


class _FakeGL:
    def __init__(self):
        self.calls = []
        self.ready = True

    def __getattr__(self, name):
        def record(*args):
            self.calls.append((name, args))
            return 0
        return record


def _renderer():
    renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
    renderer.gl = _FakeGL()
    renderer.program = renderer._base_program = 11
    renderer.loc = renderer._base_loc = {"base": 1}
    renderer.skin_program = 0
    renderer.skin_loc = {}
    for name in ("vao", "vbo", "_overlay_vao", "_overlay_vbo", "_post_vao"):
        setattr(renderer, name, gl_viewer.ctypes.c_uint())
    renderer._tex_ids = {}
    renderer._map_tex_ids = {}
    renderer._white = renderer._black = 0
    renderer._shadow_fbo = renderer._scene_fbo = renderer._fbo = None
    renderer.shadow_program = renderer.post_program = 0

    def build_skin():
        renderer.skin_program = 22
        renderer.skin_loc = {"skin": 2}
    renderer._build_skin_program = build_skin
    renderer.set_bones = lambda _m: None
    return renderer


def _model(skinned):
    tri = (((0, 0, 0), (1, 0, 0), (0, 1, 0)), None, 0)
    return types.SimpleNamespace(
        triangles=[tri], skin=object() if skinned else None,
        vertex_skin=[((0, 0, 0, 0), (1.0, 0, 0, 0))] * 3 if skinned else [])


class GLRendererProgramSwapTests(unittest.TestCase):
    def test_static_model_after_skinned_restores_static_program(self):
        renderer = _renderer()
        renderer.upload(_model(True))
        self.assertEqual(renderer.program, 22)
        renderer.gl.calls.clear()
        renderer.upload(_model(False))
        self.assertEqual(renderer.program, 11)
        self.assertEqual(renderer.loc, {"base": 1})
        disabled = [args[0] for name, args in renderer.gl.calls
                    if name == "glDisableVertexAttribArray"]
        # Joints/weights (2, 3), with no plants the wind streams (5-8), the
        # joint shift (9) and the fifth to sixteenth bone (10-15).
        self.assertEqual(sorted(disabled), [2, 3, *range(5, 16)])

    def test_destroy_deletes_each_program_once_and_dye_maps(self):
        renderer = _renderer()
        renderer.upload(_model(True))
        renderer._map_tex_ids = {"dye": {0: 77}}
        renderer.destroy()
        deleted = [args[0] for name, args in renderer.gl.calls
                   if name == "glDeleteProgram"]
        self.assertEqual(sorted(deleted), [11, 22])
        textures = [args for name, args in renderer.gl.calls
                    if name == "glDeleteTextures"]
        self.assertTrue(any(args[1]._obj.value == 77 for args in textures))


if __name__ == "__main__":
    unittest.main()
