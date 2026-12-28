"""Anno 1800: a link to a MODEL only takes that MODEL's step onto the ground."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import cfg_entry
import cfg_text
import object_links_1800
import package_glb
import shader_sources
import terrain_adapt


def step(kind, fields=""):
    return (f"<Config><ConfigType>{kind}_TRANSFORM</ConfigType>"
            f"<Conditions>0</Conditions>{fields}</Config>")


def up(y):
    return step("ORIENTATION", f"<Position.y>{y}</Position.y><Rotation.w>1</Rotation.w>")


def part(kind, steps):
    return f"<Config><ConfigType>{kind}</ConfigType><Transformer>{steps}</Transformer></Config>"


LINK = step("OBJECTLINK", "<ModelID>1</ModelID>")
GROUND = step("UNEVENTERRAIN", "<Flags>1</Flags>")


class ObjectLinks(unittest.TestCase):
    def setUp(self):
        self.addCleanup(setattr, shader_sources, "current_game", shader_sources.current_game)
        shader_sources.current_game = lambda: "1800"

    def smoke(self, target, steps=up(0.25) + LINK + up(1.0)):
        """``stood`` of a PARTICLE on ground 3 below its object."""
        text = object_links_1800.expanded(
            f"<Config><Models>{part('MODEL', up(9))}{part('MODEL', target)}</Models>"
            f"<Particles>{part('PARTICLE', steps)}</Particles></Config>")
        block, = cfg_text.config_blocks(cfg_text.cfg_section(text, "Particles"))
        return package_glb.stood(package_glb.IDENTITY, block, "PARTICLE", None,
                                 terrain_adapt.Terrain(height=-3.0))

    def test_it_stands_on_the_ground_where_its_model_does(self):
        world, follows = self.smoke(up(7) + GROUND)
        self.assertAlmostEqual(world[13], -3.0 + 1.0)
        self.assertTrue(follows)

    def test_a_model_whose_step_is_switched_off_hands_nothing_on(self):
        world, follows = self.smoke(up(7) + step("UNEVENTERRAIN", "<Flags>0</Flags>"))
        self.assertAlmostEqual(world[13], 1.25)
        self.assertFalse(follows)

    def test_it_is_not_carried_along(self):
        world, follows = self.smoke(up(7))
        self.assertAlmostEqual(world[13], 1.25)
        self.assertFalse(follows)

    def test_the_facts_of_a_part_name_nothing_it_would_hang_on(self):
        text = object_links_1800.expanded(
            f"<Config><Models>{part('MODEL', up(9))}{part('MODEL', GROUND)}</Models>"
            f"<Particles>{part('PARTICLE', LINK + up(1.0))}</Particles></Config>")
        block, = cfg_text.config_blocks(cfg_text.cfg_section(text, "Particles"))
        self.assertNotIn("attached", cfg_entry.of(block))

    def test_a_number_without_a_model_does_nothing(self):
        for number in ("7", "", "4294967295"):
            other = LINK.replace("<ModelID>1<", f"<ModelID>{number}<")
            world, follows = self.smoke(up(7) + GROUND, up(0.25) + other + up(1.0))
            self.assertAlmostEqual(world[13], 1.25)
            self.assertFalse(follows)

    def test_a_text_without_links_stays_the_same(self):
        text = part("MODEL", up(1) + GROUND)
        self.assertIs(object_links_1800.expanded(text), text)


if __name__ == "__main__":
    unittest.main()
