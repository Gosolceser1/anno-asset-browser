"""Anno 117: attached parts (OBJECTLINK) and the variants of one building."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import cfg_entry
import cfg_text
import object_links_117
import package_glb
import scene_markers
import shader_sources
import terrain_adapt
import variant_flags_117


def step(kind, fields="", conditions=0):
    return (f"<Config><ConfigType>{kind}_TRANSFORM</ConfigType>"
            f"<Conditions>{conditions}</Conditions>{fields}</Config>")


def at(x, y=0.0, conditions=0):
    return step("ORIENTATION", f"<Position.x>{x}</Position.x> <Position.y>{y}</Position.y> "
                "<Position.z>0</Position.z><Rotation.w>1</Rotation.w><Scale>1</Scale>",
                conditions)


def link(kind, number, conditions=0):
    return step("OBJECTLINK", f"<TargetType>{kind}</TargetType><TargetID>{number}</TargetID>",
                conditions)


TURN = step("ANIMATION", "<Rotation.y>1</Rotation.y><RotationSpeed>0.2</RotationSpeed>", 64)


def part(kind, steps, more=""):
    return (f"<Config><ConfigType>{kind}</ConfigType><Transformer>{steps}</Transformer>"
            f"{more}</Config>")


def cfg(models="", files="", more=""):
    return f"<Config><Models>{models}</Models><Files>{files}</Files>{more}</Config>"


def block_of(text, section, number):
    return cfg_text.config_blocks(cfg_text.cfg_section(text, section))[number]


def kinds(block):
    return [cfg_text.cfg_field(config, "ConfigType").split("_")[0]
            for config in cfg_text.transform_configs(block)]


class Anno117(unittest.TestCase):
    def setUp(self):
        self.addCleanup(setattr, shader_sources, "current_game", shader_sources.current_game)
        shader_sources.current_game = lambda: "117"


class AttachedParts(Anno117):
    def placed(self, text, section, number, terrain=terrain_adapt.Terrain()):
        block = block_of(object_links_117.expanded(text), section, number)
        owner = {"Models": "MODEL", "Files": "FILE"}[section]
        return package_glb.stood(package_glb.IDENTITY, block, owner, None, terrain)

    def test_a_link_stands_where_its_target_does(self):
        text = cfg(part("MODEL", at(5)), part("FILE", link("MODEL", 0) + at(2)))
        world, follows = self.placed(text, "Files", 0)
        self.assertAlmostEqual(world[12], 7.0)
        self.assertFalse(follows)

    def test_only_the_moving_steps_of_the_target_count(self):
        target = step("VISIBILITY", conditions=96) + step("COLOR") + step("ANIMATION") + at(1)
        text = object_links_117.expanded(cfg(
            part("MODEL", target) + part("MODEL", link("MODEL", 0))))
        self.assertEqual(kinds(block_of(text, "Models", 1)),
                         ["ANIMATION", "ORIENTATION", "FOLLOWEDLINK"])
        self.assertEqual(kinds(block_of(text, "Models", 0)),
                         ["VISIBILITY", "COLOR", "ANIMATION", "ORIENTATION"])

    def test_a_moving_target_runs_once_more_for_every_part_attached_to_it(self):
        # food_cheese: two men push a beam, which turns at three times its speed.
        text = object_links_117.expanded(cfg(
            part("MODEL", at(1) + TURN) + part("MODEL", link("MODEL", 0) + at(1))
            + part("MODEL", link("MODEL", 0) + at(2)) + part("MODEL", TURN)))
        speeds = [[motion["rotation_speed"] for _need, motion, _step in
                   package_glb.entry_motions(block_of(text, "Models", number))]
                  for number in range(4)]
        for found in speeds[:3]:
            self.assertAlmostEqual(found[0], 0.6)
        self.assertEqual(speeds[3], [0.2])

    def test_a_link_to_a_linked_part_runs_both(self):
        text = object_links_117.expanded(cfg(
            part("MODEL", TURN) + part("MODEL", link("MODEL", 0) + at(1)),
            part("FILE", link("MODEL", 1) + at(1))))
        (_need, motion, _step), = package_glb.entry_motions(block_of(text, "Files", 0))
        self.assertAlmostEqual(motion["rotation_speed"], 0.6)
        self.assertEqual(object_links_117.attached_to(block_of(text, "Files", 0)), "MODEL 1")

    def test_a_ring_of_links_ends(self):
        ring = object_links_117.expanded(cfg(
            part("MODEL", link("MODEL", 1) + at(1)) + part("MODEL", link("MODEL", 0) + at(1))))
        self.assertNotIn(object_links_117.LINK, ring)

    def test_a_target_that_is_not_there_does_nothing(self):
        world, _follows = self.placed(cfg(part("MODEL", link("MODEL", 4) + at(3))), "Models", 0)
        self.assertAlmostEqual(world[12], 3.0)

    def test_two_equal_entries_keep_their_places(self):
        twin = part("MODEL", at(1))
        text = cfg(twin + twin + part("MODEL", link("MODEL", 1)))
        found = object_links_117.expanded(text)
        self.assertTrue(found.startswith(text[:text.index("OBJECTLINK") - 80]))
        self.assertEqual(kinds(block_of(found, "Models", 2)), ["ORIENTATION", "FOLLOWEDLINK"])

    def test_a_part_follows_the_ground_with_its_target(self):
        stands = "<AdaptTerrainHeight>1</AdaptTerrainHeight>"
        text = cfg(part("MODEL", at(0, 2.0), stands), part("FILE", link("MODEL", 0) + at(0, 0.5)))
        ground = terrain_adapt.Terrain(height=-3.0, lift=0.25)
        world, follows = self.placed(text, "Files", 0, ground)
        self.assertAlmostEqual(world[13], -3.0 + 0.25 + 2.0 + 0.5)
        self.assertTrue(follows)
        still = cfg(part("MODEL", at(0, 2.0)), part("FILE", link("MODEL", 0) + at(0, 0.5)))
        self.assertAlmostEqual(self.placed(still, "Files", 0, ground)[0][13], 2.5)

    def test_an_attached_part_has_no_height_of_its_own(self):
        # mini_institution_01: the bucket on the rope stands on the ground itself.
        stands = "<AdaptTerrainHeight>1</AdaptTerrainHeight>"
        text = cfg(part("MODEL", at(0, 0.9)),
                   part("FILE", link("MODEL", 0) + at(0, -0.81), stands))
        world, follows = self.placed(text, "Files", 0, terrain_adapt.Terrain(height=-1.0))
        self.assertAlmostEqual(world[13], -1.0)
        self.assertTrue(follows)

    def test_the_height_read_with_the_file_ignores_conditions(self):
        block = part("FILE", at(0, 1.0) + at(0, 0.5, conditions=64))
        self.assertAlmostEqual(package_glb.own_height(block, 0), 1.5)

    def test_a_click_names_the_part_and_the_place_in_the_file(self):
        text = object_links_117.expanded(cfg(
            part("MODEL", at(5)), part("FILE", link("MODEL", 0) + at(2))))
        entry = cfg_entry.of(block_of(text, "Files", 0))
        self.assertEqual(entry["attached"], "MODEL 0")
        self.assertEqual(entry["position"], ["2", "0.0", "0"])
        self.assertNotIn("attached", cfg_entry.of(block_of(text, "Models", 0)))


class Variants(Anno117):
    ASSETS = ("<Asset><Mesh><UseRandomVariationVisibleFlags>1</UseRandomVariationVisibleFlags>"
              "<UsableVariationVisibleFlags>two;three</UsableVariationVisibleFlags></Mesh>"
              "<Object><Variations><Item><Filename>data/x/house.cfg</Filename></Item>"
              "</Variations></Object></Asset>"
              "<Asset><Filename>data/x/other.cfg</Filename></Asset>")
    DATASETS = ("<DataSet><Name>VariationVisibleFlag</Name><Items>"
                "<Item><Name>one</Name><Id>0</Id></Item><Item><Name>two</Name><Id>1</Id></Item>"
                "<Item><Name>three</Name><Id>2</Id></Item></Items></DataSet>")
    TEXT = "".join(f"<Config><VisibleFlags>{flags}</VisibleFlags></Config>"
                   for flags in (0, 1, 3, 4, 512))

    def setUp(self):
        super().setUp()
        self.variants = variant_flags_117.Variants(self.ASSETS, self.DATASETS)

    def shown(self, whole):
        return [not variant_flags_117.hidden_reason(block, whole, self.variants.mask_of)
                for block in cfg_text.config_blocks(self.TEXT)]

    def test_the_first_usable_variant_is_shown(self):
        for path in ("data/x/house.cfg", "shared/x/house.cfg"):
            self.assertEqual(self.shown(path), [True, False, True, False, False])

    def test_a_building_without_the_setting_raises_nothing(self):
        self.assertEqual(self.shown("data/x/other.cfg"), [True, False, False, False, False])

    def test_a_file_that_no_asset_names_shows_the_first_of_all(self):
        self.assertEqual(self.shown("data/x/inner.cfg"), [True, True, True, False, False])

    def test_without_the_game_files_no_variant_is_shown(self):
        self.variants = variant_flags_117.Variants()
        self.assertEqual(self.shown("data/x/house.cfg"), [True, False, False, False, False])

    def test_the_parts_of_an_inner_house_show_the_variant_of_the_building(self):
        lamp = "<Config><ConfigType>LIGHT</ConfigType><Name>{0}</Name>{1}</Config>"
        flags = "<VisibleFlags>{0}</VisibleFlags>"
        texts = {
            "data/x/house.cfg": cfg(files=part(
                "FILE", at(0), "<FileName>data/x/inner.cfg</FileName>")),
            "data/x/inner.cfg": "<Config><Lights>" + "".join(
                lamp.format(name, flags.format(bits))
                for name, bits in (("both", 0), ("one", 1), ("two", 2))) + "</Lights></Config>"}
        found = {root: [light["name"] for light in scene_markers.collect_scene_markers(
            root, read_entry=texts.get, engine_cfg_path=str, game="117",
            variant_mask=self.variants.mask_of)["lights"]] for root in texts}
        self.assertEqual(found, {"data/x/house.cfg": ["both", "two"],
                                 "data/x/inner.cfg": ["both", "one"]})

    def test_anno_1800_hides_nothing(self):
        shader_sources.current_game = lambda: "1800"
        self.assertEqual(self.shown("data/x/house.cfg"), [True] * 5)


if __name__ == "__main__":
    unittest.main()
