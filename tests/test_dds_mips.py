"""Shipped DDS blocks and mip chains (dds_mips) reach the OpenGL viewer.

Game data: both games ship model textures as DDS with prefiltered mip chains.
The engine copies the compressed block stream and every mip level verbatim to
the GPU (ANNO1800-05-TEXTURES-DDS-PNG.md §4.1) and samples it with hardware
trilinear + 8x anisotropic filtering.  The viewer now carries the original DDS
payload in image extras so the GL uploader can do the same; decoded PNGs stay
the glTF / Blender / software fallback.
"""
import io
import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from PIL import Image  # noqa: E402

import cfg_text  # noqa: E402
import dds_mips  # noqa: E402
import glb_io  # noqa: E402
import glb_materials  # noqa: E402
import mesh_viewer  # noqa: E402
import package_glb  # noqa: E402
import rdm_glb  # noqa: E402


def make_dds(width=8, height=8, mips=4, dxgi=98, fourcc=b"DX10",
             dimension=3, misc=0, array_size=1, caps2=0,
             payload=None, truncate=0):
    """A minimal single-surface DDS with a block payload per mip."""
    header = bytearray(128)
    header[0:4] = b"DDS "
    struct.pack_into("<I", header, 4, 124)       # dwSize
    struct.pack_into("<II", header, 12, height, width)
    struct.pack_into("<I", header, 28, mips)
    struct.pack_into("<I", header, 76, 32)       # ddspf.dwSize
    struct.pack_into("<I", header, 80, 0x4)      # DDPF_FOURCC
    header[84:88] = fourcc
    struct.pack_into("<I", header, 112, caps2)
    if fourcc == b"DX10":
        header += struct.pack("<IIIII", dxgi, dimension, misc, array_size, 0)
    if payload is None:
        fmt = dds_mips._LEGACY_FORMATS.get(fourcc) or dds_mips._DX10_FORMATS.get(dxgi)
        block = dds_mips._BLOCK_BYTES[fmt[0] if fmt else "bc7"]
        payload = bytearray()
        w, h = width, height
        for level in range(mips):
            size = dds_mips._mip_size(w, h, block)
            payload.extend(bytes([level + 1]) * size)
            w, h = max(1, w // 2), max(1, h // 2)
    data = bytes(header) + bytes(payload)
    return data[:-truncate] if truncate else data


class DdsMipParseTests(unittest.TestCase):
    def test_bc7_dx10_keeps_every_shipped_level(self):
        raw = make_dds(8, 8, 4, dxgi=98)
        parsed = dds_mips.parse_compressed_dds(raw)
        self.assertEqual(parsed["format"], "bc7")
        self.assertFalse(parsed["srgb"])
        self.assertEqual(parsed["gl_format"], 0x8E8C)
        self.assertTrue(parsed["complete"])
        self.assertEqual([(w, h) for w, h, _p in parsed["levels"]],
                         [(8, 8), (4, 4), (2, 2), (1, 1)])
        self.assertEqual([len(p) for _w, _h, p in parsed["levels"]],
                         [64, 16, 16, 16])
        self.assertTrue(parsed["levels"][1][2].startswith(b"\x02"))

    def test_srgb_and_legacy_formats_map_to_engine_gl_formats(self):
        self.assertEqual(dds_mips.parse_compressed_dds(
            make_dds(dxgi=99))["gl_format"], 0x8E8D)
        self.assertEqual(dds_mips.parse_compressed_dds(
            make_dds(8, 8, 4, fourcc=b"DXT1"))["gl_format"], 0x83F1)
        self.assertEqual(dds_mips.parse_compressed_dds(
            make_dds(8, 8, 4, fourcc=b"DXT5"))["gl_format"], 0x83F3)
        self.assertEqual(dds_mips.parse_compressed_dds(
            make_dds(8, 8, 4, fourcc=b"BC4U"))["gl_format"], 0x8DBB)
        self.assertEqual(dds_mips.parse_compressed_dds(
            make_dds(8, 8, 4, fourcc=b"ATI2"))["gl_format"], 0x8DBD)

    def test_incomplete_mip_chain_is_marked_not_mipmapped(self):
        parsed = dds_mips.parse_compressed_dds(make_dds(8, 8, 3))
        self.assertFalse(parsed["complete"])
        self.assertEqual([(w, h) for w, h, _p in parsed["levels"]],
                         [(8, 8), (4, 4), (2, 2)])

    def test_short_shipped_chain_keeps_its_mips(self):
        """Anno1800.exe ZFE::vfunc16 creates the texture with the file's own
        mip count, so a short chain ends at its last level (GL_TEXTURE_MAX_LEVEL)
        instead of losing every mip."""
        import gl_viewer

        class FakeGL:
            def __init__(self):
                self.calls = []

            def __getattr__(self, name):
                return lambda *args: self.calls.append((name, args))

        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl = FakeGL()
        configured = []
        renderer._configure_texture = lambda tex, mipmapped: configured.append(mipmapped)
        renderer._upload_compressed_dds(dds_mips.parse_compressed_dds(make_dds(8, 8, 3)))
        uploads = [args[1] for name, args in renderer.gl.calls if name == "glCompressedTexImage2D"]
        limits = [args[2] for name, args in renderer.gl.calls
                  if name == "glTexParameteri" and args[1] == gl_viewer.GL_TEXTURE_MAX_LEVEL]
        self.assertEqual(uploads, [0, 1, 2])
        self.assertEqual(limits, [2])
        self.assertEqual(configured, [True])

    def test_a_small_picture_takes_the_smallest_shipped_level_that_is_enough(self):
        data = make_dds(64, 32, mips=7)
        small = dds_mips.parse_compressed_dds(dds_mips.small_copy(data, 12))
        self.assertEqual([level[:2] for level in small["levels"]], [(16, 8)])
        self.assertEqual(small["levels"][0][2], dds_mips.parse_compressed_dds(data)["levels"][2][2])
        self.assertIsNone(dds_mips.small_copy(data, 64))        # only the picture itself
        self.assertIsNone(dds_mips.small_copy(make_dds(64, 32, mips=1), 12))
        self.assertIsNone(dds_mips.small_copy(b"no dds", 12))

    def test_rejects_non_2d_unsupported_and_broken_dds(self):
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(caps2=0x200)))                    # legacy cube
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(caps2=0x200000)))                 # volume
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(array_size=6)))                   # array
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(dimension=4)))                    # 3D texture
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(misc=4)))                         # DX10 cubemap flag
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(dxgi=95)))                        # BC6H not a model map
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(6, 8, 1, dxgi=98)))               # top level not % 4
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(8, 8, 4, dxgi=98, truncate=1)))   # short mip payload
        self.assertIsNone(dds_mips.parse_compressed_dds(
            make_dds(8, 8, 1, fourcc=b"DXT2")))        # engine refuses DXT2
        self.assertIsNone(dds_mips.parse_compressed_dds(b"not a dds"))


class TextureQualitySliceTests(unittest.TestCase):
    def test_high_quality_prefers_full_0_slice_over_smaller_unsuffixed_file(self):
        # 117 ships 12 textures as both <stem>.dds (e.g. quad0 512px) and
        # <stem>_0.dds (1024px); EngineQuality High must open the _0 slice.
        import anno_rda_extract as core
        from game_archive import GameArchive

        entries = {
            "data/x/quad0.dds": (0, None),
            "data/x/quad0_0.dds": (0, None),
            "data/x/quad0_1.dds": (0, None),
            "data/x/quad0_2.dds": (0, None),
        }
        self.assertEqual(
            core._deps_pick_all(entries, "data/x/quad0.tga", "tga", "high"),
            ["data/x/quad0_0.dds"])
        self.assertEqual(
            core._deps_pick_all(entries, "data/x/quad0.tga", "tga", "medium"),
            ["data/x/quad0_1.dds"])
        self.assertEqual(
            core._deps_pick_all(entries, "data/x/quad0.tga", "tga", "low"),
            ["data/x/quad0_2.dds"])
        archive = GameArchive(entries=entries, game_source=lambda: "117")
        self.assertEqual(archive.pick_ref("data/x/quad0.tga", "tga"),
                         "data/x/quad0_0.dds")

    def test_unsuffixed_file_is_still_used_when_no_slice_exists(self):
        import anno_rda_extract as core
        entries = {"data/x/only.dds": (0, None)}
        self.assertEqual(
            core._deps_pick_all(entries, "data/x/only.tga", "tga", "high"),
            ["data/x/only.dds"])


class GlbDdsCarryTests(unittest.TestCase):
    """A preview's GLB holds the shipped DDS itself as the picture."""

    def assert_picture(self, doc, binary, want, mime):
        image = doc["images"][0]
        view = doc["bufferViews"][image["bufferView"]]
        start = view.get("byteOffset", 0)
        self.assertEqual(image["mimeType"], mime)
        self.assertNotIn("extras", image)
        self.assertEqual(bytes(binary[start:start + view["byteLength"]]), want)

    def test_material_map_is_the_payload_the_loader_gives(self):
        records = cfg_text.material_records(
            "<Config><Models><Config><ConfigType>MODEL</ConfigType>"
            "<FileName>data/x/rdm/a.rdm</FileName><Materials><Config>"
            "<ConfigType>MATERIAL</ConfigType><Name>m</Name><ShaderID>8</ShaderID>"
            "<DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>"
            "<cModelDiffTex>data/x/maps/a_diff.psd</cModelDiffTex>"
            "<NORMAL_ENABLED>1</NORMAL_ENABLED>"
            "<cModelNormalTex>data/x/maps/a_norm.psd</cModelNormalTex>"
            "</Config></Materials></Config></Models></Config>",
            "data/x/rdm/a.rdm")
        for payload, mime in PAYLOADS:
            doc = {"asset": {"version": "2.0"}, "materials": [{}]}
            doc, binary = glb_materials.patch_glb_document(
                doc, b"", records, model_path="data/x/rdm/a.rdm", cfg_path="data/x/a.cfg",
                texture_loader=lambda _raw, _cfg, payload=payload: payload, standard_maps=False)
            self.assert_picture(doc, binary, payload, mime)

    def test_base_colour_is_the_payload_given(self):
        from test_rdm_in_memory import static_rdm
        for payload, mime in PAYLOADS:
            doc, binary = rdm_glb.build(static_rdm(), [payload])
            self.assert_picture(doc, binary, payload, mime)

    def test_package_keeps_one_copy_of_a_shared_dds(self):
        raw_dds = make_dds(8, 8, 4)
        package = package_glb._MergedPackage(doc=package_glb._new_package_doc({}, {}))
        for _part in range(2):
            part = {
                "asset": {"version": "2.0"},
                "materials": [{}], "meshes": [], "nodes": [], "scenes": [{"nodes": []}],
                "images": [{"bufferView": 0, "mimeType": "image/vnd-ms.dds"}],
                "textures": [{"source": 0}], "samplers": [{}],
                "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": len(raw_dds)}],
            }
            package_glb._append_part(package, part, raw_dds)
        binary = bytes(package.binary)
        self.assertEqual(len(package.doc["images"]), 1)
        self.assertEqual(binary.count(b"DDS "), 1)
        self.assert_picture(package.doc, binary, raw_dds, "image/vnd-ms.dds")

    def test_loader_keeps_the_dds_packed(self):
        raw_dds = make_dds(4, 4, 3)
        doc = {"images": [{"bufferView": 0, "mimeType": "image/vnd-ms.dds"}],
               "textures": [{"source": 0}],
               "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}]}
        base, _maps = mesh_viewer.GlbModel._load_embedded_textures(
            doc, [{"buffer": 0, "byteOffset": 0, "byteLength": len(raw_dds)}], raw_dds)
        self.assertEqual((base[0].anno_dds, base[0].size), (raw_dds, (4, 4)))


def _png():
    out = io.BytesIO()
    Image.new("RGBA", (8, 8), (1, 2, 3, 255)).save(out, "PNG")
    return out.getvalue()


PAYLOADS = ((make_dds(8, 8, 4), "image/vnd-ms.dds"), (_png(), "image/png"))


if __name__ == "__main__":
    unittest.main()
