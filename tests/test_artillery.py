"""The guns of both games in the Show menu: what the assets say, how a gun stands and is split."""
import math
import os
import sys
import unittest
from array import array
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import artillery  # noqa: E402
import artillery_1800  # noqa: E402
import artillery_117  # noqa: E402
import artillery_assets  # noqa: E402
import figures  # noqa: E402
import gun_crew  # noqa: E402
import shots  # noqa: E402

ASSETS_1800 = f"""<Asset><Values><Standard><GUID>7</GUID></Standard><Projectile>
<ShotAngle>30</ShotAngle></Projectile><Filename>data\\\\shell.CFG</Filename></Values></Asset>
<Asset><Values><Standard><GUID>9</GUID></Standard><Filename>data/tower.cfg</Filename>
<TurretCfg>{artillery_1800.TURRET}</TurretCfg><ProjectileAsset>7</ProjectileAsset>
<EmitProjectileTimeAfterStartAnimation>0.35</EmitProjectileTimeAfterStartAnimation>
</Values></Asset>""".replace("\\\\", "\\").encode()
ASSETS_117 = f"""<Asset><GUID>1</GUID><ShotAngle>25</ShotAngle><Filename>a.cfg</Filename></Asset>
<Asset><BaseAssetGUID>1</BaseAssetGUID><Values><GUID>2</GUID><Filename>b.cfg</Filename></Values>
</Asset><Asset><ModelPath>{artillery_117.ONAGER}</ModelPath><ProjectileGUID>2</ProjectileGUID>
</Asset>""".encode()
IFO = """<Info><Dummy><Name>{}</Name><Position><xf>{}</xf><yf>{}</yf><zf>0</zf></Position>
<Rotation><xf>0</xf><yf>0</yf><zf>{}</zf><wf>{}</wf></Rotation></Dummy></Info>"""


class AssetsTests(unittest.TestCase):
    def test_1800_says_the_shell_the_angle_and_when(self):
        self.assertEqual(artillery_assets.fires_1800(ASSETS_1800, artillery_1800.TURRET),
                         ("data/shell.cfg", 30.0, 0.35, "data/tower.cfg"))

    def test_117_takes_from_the_base_what_the_projectile_leaves_out(self):
        self.assertEqual(artillery_assets.fires_117(ASSETS_117, artillery_117.ONAGER),
                         ("b.cfg", 25.0, None, None))

    def test_what_is_missing_is_not_made_up(self):
        for wrong in (b"", ASSETS_1800.replace(b"0.35", b""), ASSETS_1800.replace(b"30", b"")):
            self.assertIsNone(artillery_assets.fires_1800(wrong, artillery_1800.TURRET))
        self.assertIsNone(artillery_assets.fires_117(ASSETS_1800, artillery_117.ONAGER))

    def test_it_finds_what_lies_across_two_steps(self):
        data = b"x" * (artillery_assets.STEP - 3) + b"wanted" + b"x" * 10
        self.assertEqual(artillery_assets.find(data, b"wanted"), artillery_assets.STEP - 3)
        self.assertEqual(artillery_assets.find(data, b"other"), -1)

    def test_the_muzzle_is_on_the_turret_on_its_tower(self):
        half = math.sqrt(0.5)
        place, way = artillery_1800.muzzle(IFO.format("turret_0", 2, 1, 0, 1),
                                           IFO.format("shootTurret_0", 3, 4, half, half))
        self.assertEqual(place, (-5.0, 5.0, 0.0))
        for a, b in zip(way, (0.0, 1.0, 0.0)):
            self.assertAlmostEqual(a, b)
        self.assertIsNone(artillery_1800.muzzle("<Info/>", "<Info/>"))


class GunTests(unittest.TestCase):
    def test_it_turns_to_what_it_fires_at(self):
        gun = artillery.Artillery((), (), None, 0.0, (-2.0, 1.0, 0.5), (-0.6, 0.8, 0.0), 0.5,
                                  ((-2, 0, -1), (2, 1, 1)))
        for toward in ((0.0, 1.0), (1.0, 0.0), (-0.6, 0.8)):
            way = gun.way_at(toward)
            for a, b in zip(way, (0.6 * toward[0], 0.8, 0.6 * toward[1])):
                self.assertAlmostEqual(a, b)
            x, y, z = gun.muzzle_at((10.0, 0.0, 0.0), toward)
            self.assertAlmostEqual((x - 10.0) * toward[0] + z * toward[1], 2.0)
            self.assertAlmostEqual(y, 1.0)

    def test_many_joints_are_split_and_every_corner_stays_where_it_was(self):
        corners, pose = array("f"), array("f")
        for joint in range(300):
            for corner in range(3):
                corners.extend((corner, 0, 0, 0, 0, 0, 1, 0, joint, 0, 0, 0, 1, 0, 0, 0))
            pose.extend((1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, joint, 0, 0, 1))
        whole = figures.Figure(corners, (("a", 0, 600), ("b", 600, 300)), {"a": 1, "b": 2}, {},
                               frozenset(), 300)
        parts = artillery.parts_of(whole, figures.Clip((pose,), 1.0))
        self.assertEqual(sorted(part.figure.joints for part in parts), [44, 128, 128])
        found = sorted(place for part in parts for place in figures.posed(
            part.figure.corners, part.clip.poses[0]))
        self.assertEqual(found, sorted(figures.posed(corners, pose)))

    def test_the_tip_of_the_shell_is_ahead_and_a_stone_stays_around_its_place(self):
        shot = shots.Shot((5.0, 6.0, 7.0), (0.6, 0.0, 0.8), 3.0, 0.4)
        for tip in (1.0, -1.0):
            shell = artillery.Shell(None, None, (0.5 * tip, 0.0, 0.0), 2.0, 0.2, tip, False)
            matrix = gun_crew.placed(shell, shot, 2.0)
            end = artillery.moved(matrix, (1.5 * tip, 0.0, 0.0))
            for a, b in zip(end, shot.place):
                self.assertAlmostEqual(a, b)
            x, y, z = (matrix[at:at + 3] for at in (0, 4, 8))
            for a, b in ((x, y), (y, z), (x, z)):
                self.assertAlmostEqual(sum(p * q for p, q in zip(a, b)), 0.0)
        stone = artillery.Shell(None, None, (0.1, 0.2, 0.3), 0.4, 0.2, -1.0, True)
        middles = [artillery.moved(gun_crew.placed(stone, shot._replace(flown=flown), 2.0),
                                   stone.middle) for flown in (0.0, 1.0, 2.0)]
        self.assertLess(max(math.dist(middles[0], other) for other in middles), 1e-6)


class CrewTests(unittest.TestCase):
    def test_the_guns_wait_fire_and_go(self):
        still = figures.STILL
        wait, fire = (artillery.Part(SimpleNamespace(name=name), still) for name in "wf")
        crew = gun_crew.GunCrew(SimpleNamespace())
        crew.gun = artillery.Artillery((wait,), (fire,), None, 0.5, (0, 1, 0), (1, 0, 0), 0.5,
                                       ((0, 0, 0), (1, 1, 1)))
        whole = artillery.limits([(0, 0, 0), (4, 4, 4)])
        whole = SimpleNamespace(middle=(2, 2, 2), diagonal=7.0, low=whole[0], high=whole[1])

        def drawn(played, back, now):
            flight = SimpleNamespace(fires=(2.0, 3.0), moment=lambda _at: played,
                                     gone_home=lambda _at: back)
            return {figure.name: (len(stands), shown) for figure, stands, shown in crew.drawn(
                whole, 0.0, (0.0, 1.0), flight, 0.0, now)}
        self.assertEqual(crew.drawn(whole, 0.0, (0.0, 1.0), None, 0.0, 10.0), [])
        self.assertEqual(drawn(1.0, 0.0, 20.0), {"w": (5, 1.0), "f": (0, 1.0)})
        self.assertEqual(drawn(1.6, 0.0, 20.0), {"w": (4, 1.0), "f": (1, 1.0)})
        self.assertEqual(drawn(9.0, 0.0, 20.0), {"w": (3, 1.0), "f": (2, 1.0)})
        self.assertEqual(drawn(1.6, 0.0, 20.0), {"w": (4, 1.0), "f": (1, 1.0)})
        self.assertEqual([len(crew.lies.stands), crew.lies.shown], [5, 1.0])    # all on ground
        for matrix in crew.lies.stands:
            self.assertEqual(matrix[13], 0.0)
            self.assertTrue(any(at is matrix for _f, stands, _s in crew.lies.standing
                                for at, _pose in stands))
        self.assertEqual(drawn(9.0, 0.5, 20.0), {})
        self.assertIsNone(crew.lies)


if __name__ == "__main__":
    unittest.main()
