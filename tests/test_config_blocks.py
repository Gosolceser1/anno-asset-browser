"""Depth-aware <Config> block reading in shipped and legacy CFG layouts.

Some Anno 1800 CFGs put <ConfigType> at the *end* of a <Config> block
(underwater_grasspatch01.cfg, fancy_fence.cfg), and nested <Materials> /
<Props> / <Transformer> configs must never be read as top-level entries.
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import anno_asset_browser  # noqa: E402
import cfg_text  # noqa: E402
import scene_markers  # noqa: E402


class ConfigBlocksTests(unittest.TestCase):
    def test_keeps_nested_configs_inside_their_parent(self):
        body = """
        preamble
        <Config><ConfigType>MODEL</ConfigType><FileName>a.rdm</FileName>
          <Transformer><Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>
            <Rotation.x>1</Rotation.x></Config></Transformer>
          <Materials><Config><ConfigType>MATERIAL</ConfigType>
            <ShaderID>8</ShaderID></Config></Materials>
        </Config>
        <Config><FileName>b.rdm</FileName>
          <Materials><Config><ConfigType>MATERIAL</ConfigType>
            <ShaderID>20</ShaderID></Config></Materials>
          <ConfigType>MODEL</ConfigType>
        </Config>
        """
        blocks = cfg_text.config_blocks(body)
        self.assertEqual(len(blocks), 2)
        self.assertTrue(blocks[0].startswith("<Config><ConfigType>MODEL"))
        self.assertIn("<ConfigType>MODEL</ConfigType>", blocks[1])
        self.assertGreater(blocks[1].rfind("<ConfigType>MODEL</ConfigType>"),
                           blocks[1].rfind("<Materials>"))
        self.assertEqual(len(cfg_text.config_blocks(body, "MODEL")), 2)
        self.assertEqual(cfg_text.config_blocks(body, "MATERIAL"), [])
        self.assertEqual(cfg_text.config_blocks(body, "ORIENTATION_TRANSFORM"), [])

    def test_non_first_config_type_and_props_nesting(self):
        body = """
        <Config><ConfigType>SEQUENCE</ConfigType><SequenceID>1000</SequenceID></Config>
        <Config><SequenceID>1010</SequenceID><ConfigType>SEQUENCE</ConfigType></Config>
        """
        blocks = cfg_text.config_blocks(body, "SEQUENCE")
        self.assertEqual([b.count("<SequenceID>") for b in blocks], [1, 1])
        self.assertIn("1010", blocks[1])

        props = """
        <Config><ConfigType>PROPCONTAINER</ConfigType><Props>
          <Config><ConfigType>PROP</ConfigType><FileName>a.prp</FileName></Config>
        </Props></Config>
        """
        self.assertEqual(len(cfg_text.config_blocks(props, "PROPCONTAINER")), 1)
        self.assertEqual(cfg_text.config_blocks(props, "PROP"), [])

    def test_incomplete_final_config_is_kept(self):
        blocks = cfg_text.config_blocks(
            '<Config><ConfigType>LIGHT</ConfigType><Name>one</Name>')
        self.assertEqual(len(blocks), 1)
        self.assertIn("one", blocks[0])

    def test_animation_and_sequence_readers_accept_trailing_config_type(self):
        animations = """
        <Config><ConfigType>ANIMATION</ConfigType><FileName>a.rdm</FileName></Config>
        <Config><FileName>b.rdm</FileName><ConfigType>ANIMATION</ConfigType></Config>
        <Config><ConfigType>ANIMATION</ConfigType><FileName></FileName></Config>
        """
        self.assertEqual(
            [entry[1] for entry in cfg_text.animation_entries(animations)],
            ["a.rdm", "b.rdm", ""])

        sequences = """
        <Sequences>
        <Config><ConfigType>SEQUENCE</ConfigType><SequenceID>1000</SequenceID></Config>
        <Config><SequenceID>1010</SequenceID><ConfigType>SEQUENCE</ConfigType></Config>
        </Sequences>
        """
        self.assertEqual(
            [sequence["id"] for sequence in cfg_text.cfg_sequences(sequences)],
            [1000, 1010])

    def test_transform_configs_accept_trailing_config_type(self):
        model = """
        <Config><ConfigType>MODEL</ConfigType><Transformer>
          <Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType></Config>
          <Config><Conditions>0</Conditions><ConfigType>ANIMATION_TRANSFORM</ConfigType>
          </Config>
        </Transformer></Config>
        """
        blocks = cfg_text.transform_configs(model)
        self.assertEqual(len(blocks), 2)
        self.assertIn("ANIMATION_TRANSFORM", blocks[1])

    def test_scene_marker_walk_uses_the_same_reader(self):
        lights = """
        <Config><Name>a</Name><ConfigType>LIGHT</ConfigType></Config>
        <Config><ConfigType>LIGHT</ConfigType><Name>b</Name></Config>
        """
        blocks = list(scene_markers._config_blocks(lights, "LIGHT"))
        self.assertEqual(len(blocks), 2)
        self.assertIn("a", blocks[0])
        self.assertIn("b", blocks[1])


class BrowserAnimationBlockTests(unittest.TestCase):
    def test_trailing_config_type_in_animation_lists(self):
        text = """
        <Animations>
          <Config><FileName>a.rdm</FileName><ConfigType>ANIMATION</ConfigType></Config>
        </Animations>
        <Models>
          <Config><FileName>body.rdm</FileName><ConfigType>MODEL</ConfigType>
            <Animations><Config><ConfigType>ANIMATION</ConfigType>
              <FileName>clip.rdm</FileName></Config></Animations>
          </Config>
        </Models>
        """
        self.assertEqual(anno_asset_browser.AssetBrowser._xml_animation_files(text),
                         ["a.rdm"])
        self.assertEqual(anno_asset_browser.AssetBrowser._cfg_model_animations(text),
                         [["clip.rdm"]])

    def test_trailing_config_type_in_instancing_and_decals(self):
        # The package walk reads these from a CFG whose ConfigType can sit at
        # the end of the block; both sections now use config_blocks().
        instancing = """
        <Config><InstancingModel>a.rdm</InstancingModel>
          <ConfigType>INSTANCING_MODEL</ConfigType></Config>
        """
        decals = """
        <Config><cModelDiffTex>a.dds</cModelDiffTex>
          <ConfigType>DECAL</ConfigType></Config>
        """
        self.assertEqual(len(cfg_text.config_blocks(instancing, "INSTANCING_MODEL")), 1)
        self.assertEqual(len(cfg_text.config_blocks(decals, "DECAL")), 1)


if __name__ == "__main__":
    unittest.main()
