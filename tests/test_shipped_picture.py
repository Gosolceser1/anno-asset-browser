"""app/shipped_picture.py: textures that go to the graphics card as shipped."""
import io
import os
import struct
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import dds_mips
import anno_asset_browser
import cfg_text
import glb_io
import mesh_viewer
import shipped_picture


def bc1_dds(side, mips, colour565):
    """A one-colour BC1 texture with *mips* levels."""
    header = bytearray(128)
    header[:4] = b"DDS "
    struct.pack_into("<IIII", header, 4, 124, 0x1007, side, side)
    struct.pack_into("<I", header, 28, mips)
    struct.pack_into("<II4s", header, 76, 32, 4, b"DXT1")
    struct.pack_into("<I", header, 108, 0x1000)
    body = b""
    for level in range(mips):
        width = max(1, side >> level)
        body += struct.pack("<HHI", colour565, 0, 0) * max(1, (width + 3) // 4) ** 2
    return bytes(header) + body


def whole(glb):
    """The bytes of the file that *glb* would be."""
    return glb_io.encode_glb(glb.doc, glb.binary)


def png(side, colour):
    out = io.BytesIO()
    Image.new("RGBA", (side, side), colour).save(out, "PNG")
    return out.getvalue()


GREEN565 = 0x07E0


class ShippedPictureTests(unittest.TestCase):
    def setUp(self):
        self.dds = bc1_dds(256, 9, GREEN565)
        self.picture = shipped_picture.ShippedPicture(self.dds)

    def test_size_and_shipped_data_need_no_unpacking(self):
        self.assertEqual((self.picture.size, self.picture.width, self.picture.height,
                          self.picture.mode), ((256, 256), 256, 256, "RGBA"))
        self.assertEqual(self.picture.anno_dds, self.dds)
        self.assertIsNone(getattr(self.picture, "anno_source", None))

    def test_acts_as_the_image_when_pixels_are_asked_for(self):
        want = Image.open(io.BytesIO(self.dds)).convert("RGBA")
        self.assertEqual(self.picture.tobytes(), want.tobytes())
        self.assertEqual(self.picture.convert("RGB").getpixel((3, 4)), (0, 255, 0))
        self.assertEqual(self.picture.resize((8, 8)).size, (8, 8))

    def test_unpacked_pixels_are_not_kept(self):
        held = set(vars(self.picture))
        self.picture.tobytes()
        self.assertEqual(set(vars(self.picture)), held)
        self.assertEqual(self.picture.stored_bytes, len(self.dds))

    def test_small_copy_ignores_bytes_after_the_last_level(self):
        for extra in (1, 4, 9):
            picture = shipped_picture.ShippedPicture(self.dds + bytes(extra))
            self.assertEqual(picture.small_copy(64).getpixel((0, 0)), (0, 255, 0, 255))

    def test_small_copy_is_a_shipped_level(self):
        small = self.picture.small_copy(64)
        self.assertEqual((small.size, small.getpixel((1, 1))), ((64, 64), (0, 255, 0, 255)))
        single = shipped_picture.ShippedPicture(bc1_dds(256, 1, GREEN565))
        self.assertIsNone(single.small_copy(64))

    def test_only_a_dds_the_card_takes_goes_as_shipped(self):
        self.assertTrue(shipped_picture.goes_as_shipped(self.dds))
        self.assertFalse(shipped_picture.goes_as_shipped(b"DDS nothing"))
        self.assertFalse(shipped_picture.goes_as_shipped(png(8, (0, 0, 0, 255))))
        self.assertFalse(shipped_picture.goes_as_shipped(b""))


class LoadedMapTests(unittest.TestCase):
    def load(self, payload, extras=None):
        """The surface the normal map *payload* gives, and the map."""
        doc = {"images": [{"bufferView": 0}],
               "textures": [{"source": 0}],
               "materials": [{"normalTexture": {"index": 0},
                              "extras": ({"annoRda": {"prpSettings": {}}}
                                         if extras is None else extras)}] * 2}
        views = [{"byteOffset": 0, "byteLength": len(payload)}]
        _base, maps = mesh_viewer.GlbModel._load_embedded_textures(doc, views, payload)
        return mesh_viewer.GlbModel._material_surfaces(doc, maps)[0], maps["normal"][0]

    def test_a_shipped_normal_map_is_judged_without_unpacking(self):
        surface, image = self.load(bc1_dds(256, 9, GREEN565))
        self.assertEqual((surface["has_normal"], surface["normal_alpha_gloss"]), (1, 1))
        self.assertIsInstance(image, shipped_picture.ShippedPicture)

    def test_only_a_clear_small_level_is_believed(self):
        # The full size is black. A small level of 0x0040 decodes to green 8 of
        # 255: too near the limit, so the full size decides; 0x0060 to 12: clear.
        full = bc1_dds(256, 9, 0)[:128 + 64 * 64 * 8]
        for green, found in ((0x0040, 0), (0x0060, 1)):
            small = bc1_dds(256, 9, green)[len(full):]
            self.assertEqual(self.load(full + small)[0]["has_normal"], found)

    def test_a_foreign_normal_map_is_always_measured(self):
        surface, _image = self.load(bc1_dds(256, 9, GREEN565), extras={})
        self.assertEqual((surface["has_normal"], surface["normal_alpha_gloss"]), (1, 0))

    def test_a_map_that_cannot_be_read_is_left_out(self):
        image = shipped_picture.ShippedPicture(bc1_dds(256, 1, GREEN565))
        document = {"materials": [{"extras": {"annoRda": {"prpSettings": {}}}}]}
        with mock.patch.object(image, "unpack", side_effect=OSError("damaged")):
            surface = mesh_viewer.GlbModel._material_surfaces(
                document, {"normal": {0: image}, "occlusion": {0: image}})[0]
        self.assertEqual((surface["has_normal"], surface["has_ao"]), (0, 0))

    def test_an_occlusion_map_is_measured_without_its_alpha(self):
        ramp = Image.new("RGBA", (256, 256))
        ramp.putdata([(x, x, x, 0) for _y in range(256) for x in range(256)])
        surface = mesh_viewer.GlbModel._material_surfaces(
            {"materials": [{}]}, {"occlusion": {0: ramp}})[0]
        self.assertEqual(surface["has_ao"], 1)

    def test_a_black_map_is_still_refused(self):
        for mips in (1, 9):
            self.assertEqual(self.load(bc1_dds(256, mips, 0))[0]["has_normal"], 0)

    def test_a_matt_normal_map_keeps_its_bumps(self):
        # Gloss 0 everywhere: 117 coast_sea_shells material 13, 1800
        # institution_advanced_colony01_01 material 6.
        self.assertEqual(self.load(png(256, (0, 255, 0, 0)))[0]["has_normal"], 1)

    def test_a_file_without_small_levels_is_measured(self):
        self.assertEqual(self.load(bc1_dds(256, 1, GREEN565))[0]["has_normal"], 1)


class PreviewTextureTests(unittest.TestCase):
    """Previews take the shipped DDS; exports have PNG copies made."""
    SHIPPED, OTHER = "data/x/a_diff_0.dds", "data/x/b_diff_0.dds"

    def setUp(self):
        self.files = {self.SHIPPED: bc1_dds(64, 7, GREEN565),
                      self.OTHER: bc1_dds(6, 1, GREEN565)}      # 6 is no multiple of 4
        self.browser = browser = anno_asset_browser.AssetBrowser.__new__(
            anno_asset_browser.AssetBrowser)
        browser.texconv = ""
        browser.entries = {name: ("archive", name) for name in self.files}
        browser._read_bytes = lambda _archive, name: self.files[name]
        browser._pick_ref = lambda target, _ext: target if target in self.files else ""
        for target, name, value in (
                (anno_asset_browser.core, "_resolve_blender_ref", lambda _cfg, raw: raw),
                (anno_asset_browser, "_SHIPPED_TEXTURES",
                 anno_asset_browser.rdm4_textures.PngCache()),
                (anno_asset_browser, "_DIFFUSE_PNGS", anno_asset_browser.rdm4_textures.PngCache())):
            patcher = mock.patch.object(target, name, value)
            patcher.start()
            self.addCleanup(patcher.stop)

    def test_material_texture(self):
        self.assertEqual(self.browser._load_material_texture(self.SHIPPED, "a.cfg"),
                         self.files[self.SHIPPED])
        for name in (self.SHIPPED, self.OTHER):
            self.assertTrue(self.browser._load_material_texture_png(
                name, "a.cfg").startswith(b"\x89PNG"))
        self.assertTrue(self.browser._load_material_texture(
            self.OTHER, "a.cfg").startswith(b"\x89PNG"))
        self.assertEqual(self.browser._load_material_texture("data/x/none.dds", "a.cfg"), b"")

    def converted(self, for_preview):
        from test_rdm_in_memory import static_rdm
        self.files["m.rdm"] = static_rdm()
        glb, slots = self.browser._convert_rdm_in_memory(
            "m.rdm", "archive", "m.rdm", diffuse_override=[self.SHIPPED],
            for_preview=for_preview)
        self.assertEqual(slots, 1)
        return whole(glb)

    def test_a_model_with_very_many_materials_keeps_all_its_pictures(self):
        """The Egyptian apothecary has 175; those after the 128th were drawn white."""
        many = [self.SHIPPED] * 175
        self.files["m.rdm"] = b""
        with mock.patch.object(anno_asset_browser.rdm_mesh, "parse"), \
                mock.patch.object(anno_asset_browser.rdm_glb, "material_slots", return_value=175), \
                mock.patch.object(self.browser, "_part_glb",
                                  return_value=(glb_io.Glb({}, b""), [])) as part:
            _glb, slots = self.browser._convert_rdm_in_memory(
                "m.rdm", "archive", "m.rdm", diffuse_override=many, for_preview=True)
        self.assertEqual((slots, len(part.call_args.args[3])), (175, 175))
        self.assertEqual(len(self.browser._mesh_textures("m.rdm", diffuses=many)), 175)

    def test_part_of_a_preview_and_of_an_export(self):
        preview, export = self.converted(True), self.converted(False)
        self.assertEqual((preview.count(b"DDS "), preview.count(b"\x89PNG")), (1, 0))
        self.assertEqual((export.count(b"DDS "), export.count(b"\x89PNG")), (0, 1))
        with mock.patch.object(self.browser, "_diffuse_png") as decode:
            self.converted(True)
        decode.assert_not_called()

    def test_decal_of_a_preview_and_of_an_export(self):
        spec = {"diffuse": self.SHIPPED, "owner_cfg": "a.cfg"}
        preview = whole(self.browser._write_decal_glb(spec, None, 0))
        with tempfile.TemporaryDirectory() as folder:
            with open(self.browser._write_decal_glb(spec, folder, 0), "rb") as handle:
                export = handle.read()
        self.assertEqual((preview.count(b"DDS "), preview.count(b"\x89PNG")), (1, 0))
        self.assertEqual((export.count(b"DDS "), export.count(b"\x89PNG")), (0, 1))
        for glb in (preview, export):
            self.assertIn(b'"BLEND"', glb)

    NORMAL = "data/x/a_norm_0.dds"

    def records(self):
        return cfg_text.material_records(
            "<Config><Models><Config><ConfigType>MODEL</ConfigType>"
            "<FileName>m.rdm</FileName><Materials><Config>"
            "<ConfigType>MATERIAL</ConfigType><Name>m</Name><ShaderID>8</ShaderID>"
            f"<DIFFUSE_ENABLED>1</DIFFUSE_ENABLED><cModelDiffTex>{self.SHIPPED}</cModelDiffTex>"
            f"<NORMAL_ENABLED>1</NORMAL_ENABLED><cModelNormalTex>{self.NORMAL}</cModelNormalTex>"
            "</Config></Materials></Config></Models></Config>", "m.rdm")

    def package(self, folder):
        """The GLB of a package of one part with a colour and a normal map."""
        from test_rdm_in_memory import static_rdm
        self.files.update({"m.rdm": static_rdm(), self.NORMAL: bc1_dds(64, 7, 0x001F)})
        browser = self.browser
        browser.entries = {name: ("archive", name) for name in self.files}
        identity = [float(k % 5 == 0) for k in range(16)]
        browser._collect_cfg_package_nodes = lambda *_a, **_k: [
            ("m.rdm", "a.cfg", identity, [self.SHIPPED], ())]
        browser._collect_cfg_scene_markers = lambda *_a, **_k: {"lights": [], "particles": []}
        browser._converted_material_records = lambda *_a, **_k: self.records()
        browser._last_dep_trace, browser._dep_reports = [], {}
        browser._last_dep_counts = dict.fromkeys(
            ("cfg", "targets", "missing", "instances", "capped", "unsupported", "unverified"), 0)
        glb = browser._build_cfg_package_glb("a.cfg", folder)[0]
        if folder is None:
            return whole(glb)
        with open(glb, "rb") as handle:
            return handle.read()

    def test_whole_package_of_a_preview_and_of_an_export(self):
        preview = self.package(None)
        with tempfile.TemporaryDirectory() as folder:
            export = self.package(folder)
        for name in (self.SHIPPED, self.NORMAL):
            self.assertIn(self.files[name], preview)
        self.assertNotIn(b"\x89PNG", preview)
        self.assertNotIn(b"DDS ", export)
        self.assertNotIn(b"image/vnd-ms.dds", export)
        self.assertGreaterEqual(export.count(b"\x89PNG"), 2)

    def test_decal_maps_of_a_preview_and_of_an_export(self):
        self.files[self.NORMAL] = bc1_dds(64, 7, 0x001F)
        self.browser.entries[self.NORMAL] = ("archive", self.NORMAL)
        spec = {"diffuse": self.SHIPPED, "owner_cfg": "a.cfg", "records": self.records()}
        preview = whole(self.browser._write_decal_glb(spec, None, 0))
        with tempfile.TemporaryDirectory() as folder:
            with open(self.browser._write_decal_glb(spec, folder, 0), "rb") as handle:
                export = handle.read()
        self.assertIn(self.files[self.NORMAL], preview)
        self.assertNotIn(b"\x89PNG", preview)       # the maps that only other tools read
        self.assertNotIn(b"DDS ", export)

    def count_reads(self, read):
        reads = []
        self.browser._read_bytes = lambda _archive, name: (reads.append(name), read(name))[1]
        return reads

    def test_changed_archives_are_read_again(self):
        load = lambda: self.browser._load_material_texture(self.SHIPPED, "a.cfg")  # noqa: E731
        before = load()
        self.files[self.SHIPPED] = changed = bc1_dds(64, 7, 0xF800)
        self.assertEqual(load(), before)
        anno_asset_browser._clear_texture_caches()
        self.assertEqual(load(), changed)

    def test_an_unreadable_texture_is_tried_once(self):
        def fail(_name):
            raise OSError("damaged archive")
        reads = self.count_reads(fail)
        for _ask in range(5):
            self.assertEqual(self.browser._load_material_texture(self.SHIPPED, "a.cfg"), b"")
        # Once as shipped, once by the PNG loader, which remembers it too.
        self.assertEqual(len(reads), 2)

    def test_parts_built_at_the_same_time_share_one_read(self):
        def slow(name):
            time.sleep(0.05)
            return self.files[name]
        reads = self.count_reads(slow)
        threads = [threading.Thread(target=self.browser._load_material_texture,
                                    args=(self.SHIPPED, "a.cfg")) for _part in range(6)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        self.assertEqual(reads, [self.SHIPPED])

    def test_the_app_starts_without_pillow(self):
        app = os.path.dirname(anno_asset_browser.__file__)
        code = ("import sys; sys.modules['PIL'] = None; sys.path.insert(0, sys.argv[1]); "
                "import anno_asset_browser as b; assert b.GlbModel is None; "
                "import anno_rda_gui, check_marks, drop_lists; "
                "assert check_marks.apply(None, None, None, 0) is None; "
                "assert drop_lists.style_arrow(None, None, 1, '', '', '') is None")
        done = subprocess.run([sys.executable, "-c", code, app], capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stderr)


if __name__ == "__main__":
    unittest.main()
