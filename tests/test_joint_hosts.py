"""What hangs on a joint: without its model's scale, with the right copy of the
model, and not at all while that model is not drawn (joint_hosts, both games)."""
import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import joint_hosts  # noqa: E402
import package_glb  # noqa: E402
import particle_playback  # noqa: E402
import scene_markers  # noqa: E402
import shader_sources  # noqa: E402

GAMES = ("1800", "117")


def at(x, scale=1.0):
    return [scale, 0.0, 0.0, 0.0, 0.0, scale, 0.0, 0.0, 0.0, 0.0, scale, 0.0, x, 0.0, 0.0, 1.0]


def steps(x=0.0, scale=1.0, model=None):
    link = "" if model is None else (
        "<Config><ConfigType>BONELINK_TRANSFORM</ConfigType>"
        f"<ModelID>{model}</ModelID><BoneHash>7</BoneHash></Config>")
    return (f"<Transformer>{link}<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
            f"<Position.x>{x}</Position.x><Scale>{scale}</Scale></Config></Transformer>")


def entry(kind, transformer, name=""):
    return (f"<Config><ConfigType>{kind}</ConfigType><Name>{name}</Name>"
            f"<FileName>data/{name or 'a.rdm'}</FileName>{transformer}</Config>")


HOLDER = ("<Models>" + entry("MODEL", steps(5.0, 2.0)) + "</Models>"
          "<Lights>" + entry("LIGHT", steps(1.0, model=0), "lamp") + "</Lights>"
          "<Particles>" + entry("PARTICLE", steps(1.0, 3.0, model=0), "fire.rdp") + "</Particles>"
          "<Files>" + entry("FILE", steps(1.0, model=0), "torch.cfg") + "</Files>")
TORCH = ("<Lights>" + entry("LIGHT", steps(2.0), "flame") + "</Lights>"
         "<Particles>" + entry("PARTICLE", steps(2.0), "flame.rdp") + "</Particles>")
GROUP = "<Files>" + "".join(entry("FILE", steps(x), "holder.cfg") for x in (10.0, 20.0)) + "</Files>"
FILES = {"data/holder.cfg": HOLDER, "data/torch.cfg": TORCH, "data/group.cfg": GROUP}


def collect(cfg, game, **options):
    return scene_markers.collect_scene_markers(
        cfg, read_entry=lambda path: FILES.get(path, ""), engine_cfg_path=lambda path: path,
        effects=True, game=game, **options)


class JointHostTests(unittest.TestCase):
    def setUp(self):
        self.game = mock.patch.object(shader_sources, "current_game", lambda: self.now)
        self.game.start()
        self.addCleanup(self.game.stop)

    def each_game(self):
        for self.now in GAMES:
            with self.subTest(game=self.now):
                yield self.now

    def test_the_scale_of_the_model_is_taken_out(self):
        for game in self.each_game():
            found = collect("data/holder.cfg", game)
            pose = at(5.0, 2.0)     # the joint at the model's origin
            for kind, name, place, size in (("lights", "lamp", 6.0, 1.0),
                                            ("particles", "fire.rdp", 6.0, 3.0),
                                            ("lights", "flame", 8.0, 1.0),
                                            ("particles", "flame.rdp", 8.0, 1.0)):
                record = next(r for r in found[kind] if r["name"] == name)
                now = package_glb.mul_mat4(pose, record["local"])
                self.assertAlmostEqual(now[12], place, msg=name)
                self.assertAlmostEqual(now[0], size, msg=name)

    def test_a_model_without_size_changes_nothing(self):
        host = joint_hosts.Host((0.0, 0.0, 0.0), at(0.0))
        self.assertEqual(joint_hosts.unscaled(host, at(3.0)), at(3.0))
        self.assertEqual(joint_hosts.unscaled(None, at(3.0)), at(3.0))

    def hosts(self, hidden=()):
        worlds = {1: at(15.0, 2.0), 2: at(25.0, 2.0)}
        shown = {n: world for n, world in worlds.items() if n not in hidden}
        instances = [("a.rdm", "data/holder.cfg", worlds[n], None, ()) for n in shown]
        first = {("data/holder.cfg", 0): 1} if shown else {}
        return joint_hosts.Hosts(
            first, instances, {n: 0 for n in range(1, len(instances) + 1)},
            hidden=[("data/holder.cfg", 0, worlds[n]) for n in hidden])

    def hung(self, game, hosts):
        records = [record for record in collect("data/group.cfg", game)["particles"]
                   if record["name"] == "flame.rdp"]
        for record in records:
            record["run"] = {"mode": particle_playback.RUN_OWN}
        with mock.patch("package_glb.bone_hash", {"hand": 7}.get):
            particle_playback.hang_on_joints(records, hosts, lambda placement: ["hand"])
        return [(record.get("joint") or {}).get("placement") for record in records], [
            record["run"]["mode"] for record in records]

    def test_every_copy_holds_its_own(self):
        for game in self.each_game():
            self.assertEqual(self.hung(game, self.hosts())[0], [1, 2])

    def test_what_a_hidden_model_holds_is_off(self):
        on, off = particle_playback.RUN_OWN, particle_playback.RUN_OFF
        for game in self.each_game():
            self.assertEqual(self.hung(game, self.hosts(hidden=(2,))), ([1, None], [on, off]))
            self.assertEqual(self.hung(game, self.hosts(hidden=(1, 2))),
                             ([None, None], [off, off]))

    def test_a_model_on_a_hidden_model_hides_with_all_it_carries(self):
        blocks = {0: entry("MODEL", steps()), 1: entry("MODEL", steps(model=0)),
                  2: entry("MODEL", steps(model=1)), 3: entry("MODEL", steps())}
        for _game in self.each_game():
            found = joint_hosts.undrawn(blocks, {0: "no clip", 1: "", 2: "", 3: ""},
                                        lambda _block: 0)
            self.assertEqual(sorted(found), [0, 1, 2])
            self.assertEqual(found[0], "no clip")
            for model, why in ((2, "hangs on model 2, which is not drawn"), (3, "")):
                self.assertEqual(joint_hosts.away(
                    entry("FILE", steps(model=model)), found, lambda _block: 0), why)
            self.assertEqual(joint_hosts.undrawn(blocks, dict.fromkeys(blocks, ""),
                                                 lambda _block: 0), {})


if __name__ == "__main__":
    unittest.main()
