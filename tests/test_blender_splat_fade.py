"""Blender previews build 117 splat grounds and decal edge fades from the GLB
extras (the node graphs themselves are checked by rendering in Blender)."""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

from blender_preview_utils import _plain, configure_anno_alpha_fade, configure_anno_splat  # noqa: E402


def material(anno_data, tree=object()):
    return SimpleNamespace(node_tree=tree,
                           get=lambda key, default=None: anno_data if key == "annoRda" else default)


class GuardTests(unittest.TestCase):
    def test_material_without_splat_is_left_alone(self):
        self.assertFalse(configure_anno_splat(material({}), None, {}))

    def test_splat_without_map_texture_is_left_alone(self):
        self.assertFalse(configure_anno_splat(material({"splat": {"layers": []}}), None, {}))

    def test_material_without_fade_is_left_alone(self):
        self.assertFalse(configure_anno_alpha_fade(material({}), None, {}))

    def test_no_node_tree_is_left_alone(self):
        self.assertFalse(configure_anno_alpha_fade(
            material({"alphaFade": {"alphaTexture": 0}}, tree=None), None, {}))


class PlainTests(unittest.TestCase):
    """Blender hands nested extras back as IDProperty wrappers."""

    def test_wrapped_group_becomes_a_dict(self):
        wrapped = SimpleNamespace(to_dict=lambda: {"mapTexture": 3})
        self.assertEqual(_plain(wrapped), {"mapTexture": 3})

    def test_nested_lists_and_dicts_are_converted(self):
        layer = SimpleNamespace(to_dict=lambda: {"channel": 1})
        self.assertEqual(_plain({"layers": [layer]}), {"layers": [{"channel": 1}]})

    def test_strings_stay_strings(self):
        self.assertEqual(_plain("abc"), "abc")


if __name__ == "__main__":
    unittest.main()
