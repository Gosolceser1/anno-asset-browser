"""What a click copies out of the CFG: a material's block and a mesh's clips."""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import cfg_blocks  # noqa: E402
import clicked_facts  # noqa: E402


def wood(shader):
    return (f"        <Config>\n          <ConfigType>MATERIAL</ConfigType>\n"
            f"          <Name>wood &amp; tar</Name>\n          <ShaderID>{shader}</ShaderID>\n"
            f"        </Config>\n")


def entry(file, materials, clips=""):
    return (f"    <Config>\n      <ConfigType>MODEL</ConfigType>\n"
            f"      <FileName>{file}</FileName>\n      <Materials>\n{materials}"
            f"      </Materials>\n{clips}    </Config>\n")


CLIPS = ("<Animations><Config><ConfigType>ANIMATION</ConfigType>"
         "<FileName>data\\mill\\turn.rdm</FileName></Config></Animations>")


def cfg(*entries):
    return "<Config>\n  <Models>\n" + "".join(entries) + "  </Models>\n</Config>"


class CfgBlockTests(unittest.TestCase):
    def test_the_whole_material_from_the_margin(self):
        block, clips = cfg_blocks.of(
            cfg(entry("data\\mill_lod0.rdm", wood(8), CLIPS), entry("data\\oven.rdm", wood(3))),
            "data/mill_lod0.rdm", "wood & tar")
        self.assertEqual(block.splitlines()[0], "<Config>")
        self.assertEqual(block.splitlines()[3], "  <ShaderID>8</ShaderID>")
        self.assertEqual(block.splitlines()[-1], "</Config>")
        self.assertEqual(clips, ("data/mill/turn.rdm",))

    def test_two_that_differ_are_not_guessed_between(self):
        one, other = (entry("mill.rdm", wood(shader)) for shader in (8, 3))
        self.assertEqual(cfg_blocks.of(cfg(one, other), "mill.rdm", "wood & tar"), ("", ()))
        self.assertTrue(cfg_blocks.of(cfg(one, one), "mill.rdm", "wood & tar")[0])

    def test_what_the_file_does_not_have_gives_nothing(self):
        self.assertEqual(cfg_blocks.of(cfg(), "mill.rdm", "wood"), ("", ()))
        self.assertEqual(cfg_blocks.of(cfg(entry("", wood(8))), "", "wood & tar"), ("", ()))

    def test_the_lines_of_the_card(self):
        text = cfg(entry("mill.rdm", wood(8), CLIPS)).encode()
        info = {"cfg_path": "data\\mill.cfg", "model_path": "mill.rdm",
                "material_name": "wood &amp; tar"}
        block, clips = clicked_facts._from_the_cfg(info, {"data/mill.cfg": text}.get)
        self.assertEqual(block.text, "copy this material, 5 lines")
        self.assertEqual((clips.text, clips.copied), ("turn.rdm", "data/mill/turn.rdm"))
        self.assertEqual(list(clicked_facts._from_the_cfg(info, None)), [])
        self.assertEqual(list(clicked_facts._from_the_cfg(info, {}.get)), [])

    def pictures(self, more="", **info):
        """What the card says of the pictures of a material with the lines *more*."""
        text = cfg(entry("mill.rdm", wood(18).replace("</Name>\n", f"</Name>\n{more}"))).encode()
        model = SimpleNamespace(material_info={1: {
            "cfg_path": "data/mill.cfg", "model_path": "mill.rdm",
            "material_name": "wood &amp; tar", **info}})
        return [line.text for line in clicked_facts.groups(
            model, 1, read={"data/mill.cfg": text}.get)[-1]]

    def test_a_part_without_pictures_says_that_the_file_has_none(self):
        self.assertEqual(self.pictures(), ["none in the game's file, only a colour"])
        # One that this card does not list is no reason to say so.
        self.assertEqual(self.pictures("<cFoamTex>data\\sea.psd</cFoamTex>\n"), [])

    def test_a_picture_that_the_game_does_not_have_is_marked(self):
        named = {"diffuse_path": "data\\wood.psd",
                 "prp_texture_references": [("cNormalTex", "data/wood_norm.psd", "")]}
        more = "<cModelDiffTex>data\\wood.psd</cModelDiffTex>\n"
        self.assertEqual(self.pictures(more, **named), ["wood.psd\nwood_norm.psd"])
        self.assertEqual(self.pictures(more, colour_not_shipped=True, **named),
                         ["wood.psd (not in the game's files)\nwood_norm.psd"])


if __name__ == "__main__":
    unittest.main()
