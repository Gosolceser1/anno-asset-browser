"""Large assets in Blender: nothing is converted, loaded or put together twice."""
import os
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADDON = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg")
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, ADDON)

import blender_glb_images  # noqa: E402
import texture_conversion  # noqa: E402

with mock.patch.dict(sys.modules, {"bpy": SimpleNamespace()}):
    import scene_waiting  # noqa: E402


class FillImage:
    def __init__(self, image, src_chan):
        self.image, self.src_chan = image, src_chan


def picture(name, *channels, calc=None):
    image = SimpleNamespace(name=name, name_full=name)
    return SimpleNamespace(numpy_calc=calc, original=None, stored={}, is_data=False,
                           fills={to: FillImage(image, source) for to, source in channels})


class Pictures(unittest.TestCase):
    def setUp(self):
        self.calls = []

        def encode(image, _mime_type, settings):
            self.calls.append(image)
            for fill in image.fills.values():
                settings["exported_images"][fill.image.name] = 2
            return b"picture %d" % len(self.calls), None

        self.encode = blender_glb_images.remembering(encode)

    def make(self, image, mime="image/png"):
        settings = {"exported_images": {}}
        return self.encode(image, mime, settings), settings["exported_images"]

    def test_the_same_recipe_is_made_once(self):
        first = self.make(picture("metal", (1, 0), (2, 0)))
        self.assertEqual(self.make(picture("metal", (2, 0), (1, 0))), first)
        self.assertEqual(first[1], {"metal": 2})
        self.assertEqual(len(self.calls), 1)

    def test_any_difference_makes_a_new_one(self):
        for image, mime in ((picture("metal", (1, 0)), "image/png"),
                            (picture("metal", (1, 2)), "image/png"),
                            (picture("metal", (2, 0)), "image/png"),
                            (picture("other", (1, 0)), "image/png"),
                            (picture("metal", (1, 0)), "image/jpeg")):
            self.make(image, mime)
        self.assertEqual(len(self.calls), 5)

    def test_a_calculated_picture_is_never_reused(self):
        for _time in range(2):
            self.make(picture("metal", (1, 0), calc=lambda: None))
        self.assertEqual(len(self.calls), 2)


class Textures(unittest.TestCase):
    def test_only_textures_that_are_not_ready_are_converted(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            tool = root / "texconv.exe"
            tool.write_bytes(b"tool")
            sources = [root / f"{name}.dds" for name in "abc"]
            for source in sources:
                source.write_bytes(b"dds")
            ready = texture_conversion.cached_png_path(sources[0], tool, root / "store")
            ready.parent.mkdir()
            ready.write_bytes(texture_conversion.PNG_SIGNATURE + b"x")
            with mock.patch.object(texture_conversion, "convert_dds_to_png",
                                   side_effect=RuntimeError("broken")) as convert:
                texture_conversion.convert_ahead(
                    [*sources, sources[1], root / "missing.dds"], tool, root / "store")
            self.assertEqual(sorted(call.args[0].name for call in convert.call_args_list),
                             ["b.dds", "c.dds"])

    def test_a_packed_image_is_not_packed_again(self):
        image = SimpleNamespace(packed_file=object(), pack=mock.Mock())
        self.assertTrue(texture_conversion.pack_cached_image(image, "x.png"))
        image.pack.assert_not_called()
        image.packed_file = None
        self.assertTrue(texture_conversion.pack_cached_image(image, "x.png"))
        image.pack.assert_called_once()


class Waiting(unittest.TestCase):
    def setUp(self):
        self.linked = []
        view = SimpleNamespace(selected=[], __contains__=None)
        scene = SimpleNamespace(collection=SimpleNamespace(
            objects=SimpleNamespace(link=self.linked.append)))
        bpy = SimpleNamespace(context=SimpleNamespace(
            scene=scene, view_layer=SimpleNamespace(objects=view)))
        patcher = mock.patch.object(scene_waiting, "bpy", bpy)
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_finished_objects_wait_for_the_end_in_order(self):
        a, b, c = (SimpleNamespace(users_collection=[]) for _ in range(3))
        with self.assertRaises(ValueError):
            with scene_waiting.while_importing():
                scene_waiting.place(a)
                scene_waiting.place(b)
                self.assertEqual(self.linked, [])
                raise ValueError("a broken file")
        self.assertEqual(self.linked, [a, b])
        scene_waiting.place(c)
        self.assertEqual(self.linked, [a, b, c])


if __name__ == "__main__":
    unittest.main()
