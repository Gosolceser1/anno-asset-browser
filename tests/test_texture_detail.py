"""Texture sampling follows the games' shader rules, not a guessed filter.

Game data (both Anno 1800 and Anno 117, data/shaders/include/defines.fxh):

* ``#define MAX_ANISOTROPY 8`` and ``DEFINESAMPLER`` sets
  ``MaxAnisotropy = MAX_ANISOTROPY`` on every ANISOTROPIC sampler
  (``cAnisoWrapSampler``, ``cAnisoClampSampler``, ...).
* Shaders sample with hardware filtering (``SampleBias(..., cUpscaleMipBias)``
  = plain trilinear + 8x anisotropic when upscaling is off); there is no
  custom bicubic magnification in the engine.

The texture-quality setting maps tier 2 (High) to ``_0.dds`` in Anno 1800
(texture manager +0x48 = 2 - tier; ``%ls_%u.dds``), the largest shipped map.
"""
import ctypes
import os
import sys
import unittest

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import gl_viewer  # noqa: E402


class FakeGL:
    def __init__(self, driver_max=16.0, stale_errors=1, query_error=False,
                 extensions=()):
        self.calls = []
        self.errors = [0x0500] * stale_errors
        self.driver_max = driver_max
        self.query_error = query_error
        self.extensions = list(extensions)
        self.extension_queries = 0

    def glGenTextures(self, count, ptr):
        ptr._obj.value = 42

    def glBindTexture(self, target, tex):
        self.calls.append(("glBindTexture", target, tex))

    def glTexImage2D(self, *args):
        self.calls.append(("glTexImage2D", args[2], args[3]))

    def glCompressedTexImage2D(self, *args):
        self.calls.append(("glCompressedTexImage2D", args[1], args[2],
                           args[3], args[4], args[6]))

    def glGenerateMipmap(self, target):
        self.calls.append(("glGenerateMipmap", target))

    def glTexParameteri(self, target, name, value):
        self.calls.append(("glTexParameteri", target, name, value))

    def glTexParameterf(self, target, name, value):
        self.calls.append(("glTexParameterf", target, name, value))

    def glGetError(self):
        if self.errors:
            return self.errors.pop(0)
        if self.query_error:
            self.query_error = False
            return 0x0500
        return 0

    def glGetFloatv(self, name, ptr):
        self.calls.append(("glGetFloatv", name))
        ptr._obj.value = self.driver_max

    def glGetIntegerv(self, name, ptr):
        if name == gl_viewer.GL_NUM_EXTENSIONS:
            self.extension_queries += 1
            ptr._obj.value = len(self.extensions)
            return
        ptr._obj.value = 0

    def glGetStringi(self, name, index):
        return self.extensions[index].encode("ascii")

    def glGetString(self, name):
        if name == gl_viewer.GL_EXTENSIONS:
            return " ".join(self.extensions).encode("ascii")
        return None


class EngineSamplerRuleTests(unittest.TestCase):
    def _upload(self, fake):
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl = fake
        renderer.max_anisotropy = 8.0
        image = Image.new("RGBA", (4, 4), (255, 0, 0, 255))
        return renderer._upload_texture(image)

    def test_max_anisotropy_is_the_games_8x(self):
        import engine_sampler
        self.assertEqual(engine_sampler.max_anisotropy("117"), 8.0)
        fake = FakeGL(driver_max=16.0, stale_errors=2)
        self.assertEqual(self._upload(fake), 42)
        aniso = [call for call in fake.calls if call[0] == "glTexParameterf"]
        self.assertEqual(aniso, [
            ("glTexParameterf", gl_viewer.GL_TEXTURE_2D,
             gl_viewer.GL_TEXTURE_MAX_ANISOTROPY_EXT, 8.0)])
        self.assertIn(("glTexParameteri", gl_viewer.GL_TEXTURE_2D,
                       gl_viewer.GL_TEXTURE_MIN_FILTER,
                       gl_viewer.GL_LINEAR_MIPMAP_LINEAR), fake.calls)
        self.assertIn(("glTexParameteri", gl_viewer.GL_TEXTURE_2D,
                       gl_viewer.GL_TEXTURE_MAG_FILTER,
                       gl_viewer.GL_LINEAR), fake.calls)

    def test_anisotropy_query_is_cached_and_clamped_to_driver_max(self):
        fake = FakeGL(driver_max=4.0, stale_errors=0)
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl = fake
        renderer.max_anisotropy = 8.0
        image = Image.new("RGBA", (4, 4), (0, 255, 0, 255))
        renderer._upload_texture(image)
        renderer._upload_texture(image)
        queries = [call for call in fake.calls if call[0] == "glGetFloatv"]
        self.assertEqual(len(queries), 1)
        aniso = [call for call in fake.calls if call[0] == "glTexParameterf"]
        self.assertEqual([call[3] for call in aniso], [4.0, 4.0])

    def test_unsupported_anisotropy_leaves_default_filtering(self):
        fake = FakeGL(driver_max=1.0, stale_errors=1, query_error=True)
        self._upload(fake)
        self.assertEqual([call for call in fake.calls
                          if call[0] == "glTexParameterf"], [])

    def test_shader_uses_hardware_sampling_not_a_guessed_bicubic_filter(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("u_color_detail == 1.0 ? texture(u_tex, uv)", source)
        self.assertIn(": textureGrad(u_tex, uv, dFdx(v_uv) * u_color_detail", source)
        self.assertIn("vec4 ntex = texture(u_normal_map, uv);", source)
        self.assertIn("vec4 mr = texture(u_mr_map, uv);", source)
        self.assertNotIn("sample_detail", source)
        self.assertNotIn("textureLod(tex,", source)

    def test_shipped_dds_uploads_every_level_compressed_without_gpu_mips(self):
        from test_dds_mips import make_dds
        fake = FakeGL(driver_max=16.0, stale_errors=1,
                      extensions=["GL_ARB_texture_compression_bptc"])
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl = fake
        image = Image.new("RGBA", (8, 8), (255, 0, 0, 255))
        image.anno_dds = make_dds(8, 8, 4, dxgi=98)
        self.assertEqual(renderer._upload_texture(image), 42)
        compressed = [call for call in fake.calls
                      if call[0] == "glCompressedTexImage2D"]
        self.assertEqual(compressed, [
            ("glCompressedTexImage2D", 0, 0x8E8C, 8, 8, 64),
            ("glCompressedTexImage2D", 1, 0x8E8C, 4, 4, 16),
            ("glCompressedTexImage2D", 2, 0x8E8C, 2, 2, 16),
            ("glCompressedTexImage2D", 3, 0x8E8C, 1, 1, 16),
        ])
        self.assertFalse(any(call[0] in ("glTexImage2D", "glGenerateMipmap")
                             for call in fake.calls))
        self.assertIn(("glTexParameteri", gl_viewer.GL_TEXTURE_2D,
                       gl_viewer.GL_TEXTURE_MIN_FILTER,
                       gl_viewer.GL_LINEAR_MIPMAP_LINEAR), fake.calls)
        # Extension query is cached on the renderer.
        renderer._upload_texture(image)
        self.assertEqual(fake.extension_queries, 1)

    def test_shipped_dds_falls_back_when_driver_lacks_format_extension(self):
        from test_dds_mips import make_dds
        fake = FakeGL(driver_max=16.0, stale_errors=1, extensions=[])
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl = fake
        image = Image.new("RGBA", (8, 8), (255, 0, 0, 255))
        image.anno_dds = make_dds(8, 8, 4, dxgi=98)
        self.assertEqual(renderer._upload_texture(image), 42)
        self.assertFalse(any(call[0] == "glCompressedTexImage2D"
                             for call in fake.calls))
        self.assertTrue(any(call[0] == "glTexImage2D" for call in fake.calls))
        self.assertTrue(any(call[0] == "glGenerateMipmap" for call in fake.calls))

    def test_short_shipped_chain_is_sampled_with_its_own_mips(self):
        """Anno1800.exe ZFE::vfunc16 0x141d67d10 creates the texture with the
        file's mip count (Anno117.exe sub_1424729e0 likewise), so a short chain
        stays mipmapped and ends at its last shipped level."""
        from test_dds_mips import make_dds
        fake = FakeGL(driver_max=16.0, stale_errors=1,
                      extensions=["GL_EXT_texture_compression_s3tc"])
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl = fake
        image = Image.new("RGBA", (8, 8), (255, 0, 0, 255))
        image.anno_dds = make_dds(8, 8, 3, fourcc=b"DXT1")
        renderer._upload_texture(image)
        self.assertIn(("glTexParameteri", gl_viewer.GL_TEXTURE_2D,
                       gl_viewer.GL_TEXTURE_MAX_LEVEL, 2), fake.calls)
        self.assertIn(("glTexParameteri", gl_viewer.GL_TEXTURE_2D,
                       gl_viewer.GL_TEXTURE_MIN_FILTER,
                       gl_viewer.GL_LINEAR_MIPMAP_LINEAR), fake.calls)
        self.assertEqual(
            len([call for call in fake.calls
                 if call[0] == "glCompressedTexImage2D"]), 3)


class MaterialTextureResolutionTests(unittest.TestCase):
    """Anno 117 ships 8192x8192 model maps; viewer decodes must not shrink them."""

    @staticmethod
    def _browser():
        import anno_asset_browser
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser.entries = {"x_diff_0.dds": (0, None), "x_norm_0.dds": (0, None)}
        browser._read_bytes = lambda _archive, _entry: b"not-a-dds"
        return browser, anno_asset_browser

    def test_material_normal_and_metal_decode_keep_8k(self):
        import collections
        import threading
        from unittest import mock
        browser, module = self._browser()
        seen = []

        def fake_decode(data, size, **kwargs):
            seen.append((size, kwargs))
            return Image.new("RGBA", (8, 8), (128, 128, 0, 160))

        with mock.patch.object(module, "decode_image", fake_decode):
            browser._decode_material_texture_png(
                "x_norm_0.dds", "x_norm_0.dds", threading.Lock(),
                collections.OrderedDict(), {}, ("cfg", "raw"), "cfg", "raw")
        self.assertEqual(seen[0][0], (module.MATERIAL_TEXTURE_MAX_SIDE,
                                      module.MATERIAL_TEXTURE_MAX_SIDE))
        self.assertGreaterEqual(module.MATERIAL_TEXTURE_MAX_SIDE, 8192)

    def test_standalone_diffuse_decode_keep_8k(self):
        from unittest import mock
        browser, module = self._browser()
        seen = []

        def fake_decode(data, size, **kwargs):
            seen.append(size)
            return Image.new("RGBA", (8, 8), (10, 20, 30, 255))

        with mock.patch.object(module, "decode_image", fake_decode):
            textures = browser._mesh_textures(
                "x.rdm", diffuses=["x_diff_0.dds"])
        self.assertEqual(len(textures), 1)
        self.assertEqual(seen, [(module.MATERIAL_TEXTURE_MAX_SIDE,
                                 module.MATERIAL_TEXTURE_MAX_SIDE)])


class EmbeddedTextureCapTests(unittest.TestCase):
    """Viewer material maps keep the engine's full texture size.

    The embedded-texture loader used to shrink dye/glow (1024), splat maps
    (2048), water maps (1024), plant wind noise (512) and the prop tint map
    (256) for speed; the engine samples the full shipped maps.
    """

    def test_embedded_engine_maps_are_not_downscaled(self):
        import io
        import mesh_viewer

        side = 2050  # above every old viewer cap, including splat 2048
        png = io.BytesIO()
        Image.new("RGBA", (side, side), (64, 128, 192, 255)).save(png, "PNG")
        payload = png.getvalue()
        doc = {
            "images": [{"bufferView": 0, "mimeType": "image/png"}],
            "textures": [{"source": 0}] * 7,
            "materials": [{
                "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}},
                "extras": {"annoRda": {
                    "dyeMaskTexture": 1,
                    "glowMaskTexture": 2,
                    "splat": {"mapTexture": 3,
                              "layers": [{"texture": 4, "channel": 0}]},
                    "water": {"flowTexture": 5, "foamTexture": 5,
                              "noiseTexture": 5},
                    "plantWind": {"noiseTexture": 5, "gustTexture": 6,
                                  "propTint": {"texture": 6}},
                }},
            }],
        }
        base, maps = mesh_viewer.GlbModel._load_embedded_textures(
            doc, [{"buffer": 0, "byteOffset": 0, "byteLength": len(payload)}],
            payload)
        self.assertEqual(base[0].size, (side, side))
        for role in ("dye", "glow", "splat_map", "splat_r", "water_flow",
                     "water_foam", "water_noise", "plant_wind_gust",
                     "prop_tint"):
            image = (maps.get(role) or {}).get(0)
            self.assertIsNotNone(image, role)
            self.assertEqual(image.size, (side, side), role)


if __name__ == "__main__":
    unittest.main()
