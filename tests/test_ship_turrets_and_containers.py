"""1800 battle cruiser: turrets from assets.xml on .ifo dummies, and a
PROPCONTAINER's own COLOR_TRANSFORM gating its floating boards."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import anno_asset_browser as browser_module  # noqa: E402
import cfg_text  # noqa: E402
import package_glb  # noqa: E402
import turret_mounts  # noqa: E402

SHIP = "data/graphics/vehicle/battle_cruiser/battle_cruiser.cfg"
TURRET = "data/graphics/vehicle/battle_cruiser/battle_cruiser_turret_01.cfg"


def dummy(name, x, y, z):
    return (f"<Dummy><Name>{name}</Name><Position><xf>{x}</xf><yf>{y}</yf><zf>{z}</zf>"
            "</Position><Rotation><xf>0</xf><yf>8.742278E-08</yf><zf>0</zf><wf>-1</wf>"
            "</Rotation><Extents><xf>0.1</xf><yf>0.1</yf><zf>0.1</zf></Extents></Dummy>")


# The shipped battle_cruiser.ifo's turret dummies, among others.
IFO = ("<Info>" + dummy("shootLeft_0", 0, 1, 1) + dummy("turret_0", 2.183117, 1.300817, 0.008972526)
       + dummy("turret_1", 3.467, 1.144, 0.009) + dummy("turret_2", -3.477, 1.299, 0.014)
       + dummy("FireDummy_0", 0, 2, 0) + "</Info>")


class TurretMountTests(unittest.TestCase):
    def test_each_turret_cfg_sits_on_its_dummy(self):
        found = turret_mounts.mounts(IFO, [TURRET] * 3)
        self.assertEqual([name for _cfg, _block, name in found],
                         ["turret_0", "turret_1", "turret_2"])
        world = package_glb.orient_matrix(found[0][1])
        self.assertAlmostEqual(world[12], 2.183117)
        self.assertAlmostEqual(world[13], 1.300817)

    def test_group_key_strips_trailing_digits_and_underscores(self):
        self.assertEqual(turret_mounts.dummy_group("turret_12"), "turret")
        self.assertEqual(turret_mounts.dummy_group("shootTurret_0"), "shootturret")

    def test_the_cfgs_own_turrets_win_over_a_campaign_reuse(self):
        records = [{"turrets": ("data/graphics/campaign/vehicle/pyro_ship_02/back.cfg",)},
                   {"turrets": (TURRET,) * 3}]
        self.assertEqual(turret_mounts.asset_turrets(SHIP, records), (TURRET,) * 3)

    def test_assets_xml_records_carry_turret_cfgs(self):
        xml = (b"<Assets><Asset><Template>WarShip</Template><Values><Standard><GUID>1</GUID>"
               b"<Name>Battle cruiser</Name></Standard><Object><Variations><Item><Filename>"
               + SHIP.encode() + b"</Filename></Item></Variations></Object><Attacker><Turrets>"
               + b"".join(b"<Item><TurretCfg>" + TURRET.encode() + b"</TurretCfg></Item>"
                          for _ in range(3))
               + b"</Turrets></Attacker></Values></Asset></Assets>")
        index, _stats = browser_module._asset_guid_index_from_xml(xml, [SHIP])
        self.assertEqual(index[SHIP][0]["turrets"], (TURRET,) * 3)


BOARDS = ("<Config><ConfigType>PROPCONTAINER</ConfigType><Transformer><Config>"
          "<ConfigType>COLOR_TRANSFORM</ConfigType><Conditions>16736</Conditions>"
          "<ApplyAlways>0</ApplyAlways><StartInvisible>1</StartInvisible>"
          "<State><Color.a>1</Color.a><Time>1</Time><Condition>16384</Condition></State>"
          "<State><Color.a>0</Color.a><Time>0</Time><Condition>64</Condition></State>"
          "<State><Color.a>0</Color.a><Time>0</Time><Condition>256</Condition></State>"
          "</Config></Transformer><Props><Config><ConfigType>PROP</ConfigType>"
          "<FileName>data\\graphics\\props\\boards.prp</FileName></Config></Props></Config>")
LAMPS = ("<Config><ConfigType>PROPCONTAINER</ConfigType><Props><Config>"
         "<ConfigType>PROP</ConfigType><FileName>data\\graphics\\props\\lamp.prp</FileName>"
         "</Config></Props></Config>")
IDLE = ("<Sequences><Config><ConfigType>SEQUENCE</ConfigType><SequenceID>1000</SequenceID>"
        "<Looped>1</Looped><Track><TrackElement><Type>2</Type><StartTime>0</StartTime>"
        "<EndTime>1000</EndTime><Condition>320</Condition></TrackElement></Track></Config>"
        "</Sequences>")
TURRET_CFG = ("<Models><Config><ConfigType>MODEL</ConfigType>"
              "<FileName>data\\graphics\\vehicle\\battle_cruiser\\turret.rdm</FileName>"
              "</Config></Models>")


class ShipPackageTests(unittest.TestCase):
    def _walk(self):
        ship = f"<PropContainers>{BOARDS}{LAMPS}</PropContainers>{IDLE}"
        texts = {SHIP: ship, TURRET: TURRET_CFG}
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="1800")
        browser.entries = {}
        browser._read_entry = lambda path: texts.get(path, "")
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._prop_assets = lambda prp: [(prp.replace(".prp", ".rdm"), (), ())]
        browser._prop_mesh_status = {}
        browser._dep_reports = {}
        browser._sequence_choice = None
        browser._package_turret_mounts = lambda cfg, _trace="": (
            turret_mounts.mounts(IFO, [TURRET] * 3) if cfg == SHIP else [])
        with patch.object(browser_module, "_dbg"):
            instances = browser._collect_cfg_package_nodes(SHIP)
        return instances

    def test_idle_ship_hides_its_wreck_boards_and_mounts_three_turrets(self):
        self.assertIsNotNone(cfg_text.playing_sequence(f"{IDLE}"))
        placed = [row[0] for row in self._walk()]
        self.assertNotIn("data/graphics/props/boards.rdm", placed)
        self.assertIn("data/graphics/props/lamp.rdm", placed)
        turrets = [row for row in self._walk() if row[0].endswith("turret.rdm")]
        self.assertEqual(len(turrets), 3)
        self.assertAlmostEqual(turrets[2][2][12], -3.477)


if __name__ == "__main__":
    unittest.main()
