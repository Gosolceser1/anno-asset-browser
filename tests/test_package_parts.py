"""The parts of a package convert once, and its building before its people."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.join(ROOT, "tests"))

import anno_asset_browser as browser_module  # noqa: E402
import package_parts  # noqa: E402
from test_first_stage import WORLD  # noqa: E402

OWNER = "data/x.cfg"


def _placed(name, owner=OWNER):
    return f"data/{name}.rdm", owner, list(WORLD), (), ()


class PackagePartsTests(unittest.TestCase):
    def setUp(self):
        self.made = []          # (mesh, whether with its skeleton)
        self.moving = set()     # the meshes that move
        self.bad = set()        # the meshes that do not convert
        self.said = []
        names = ("house", "person", "door")
        self.browser = SimpleNamespace(
            entries={f"data/{name}.rdm": ("x.rda", name) for name in names},
            _package_decal_specs={"__decal__:1": {"diffuse": "a"}}, _package_rigs={},
            _write_decal_glb=lambda spec, folder, number: f"decal {number}".encode(),
            _actor_part_sequences=lambda instances: {},
            _part_model_numbers=lambda instances: {
                package_parts.key_of(one): {None} for one in instances},
            _moves_in_sequence=lambda rdm, owner, sequence, model: rdm in self.moving,
            _convert_rdm_in_memory=self.convert, _verify_submodel_glb=lambda *_a, **_k: None)
        self.cancelled = False
        self.parts = package_parts.PackageParts(
            self.browser, OWNER, None, "", lambda: self.cancelled,
            lambda *step: self.said.append(step), lambda *_a, **_k: None, lambda *_a, **_k: None)

    def convert(self, rdm, _archive, _entry, skinned, **_kwargs):
        if rdm in self.bad:
            raise ValueError("no mesh in it")
        self.made.append((rdm, skinned))
        return b"glb of " + rdm.encode(), 0

    def test_a_part_converts_once_for_the_building_and_for_the_whole(self):
        house, person = _placed("house"), _placed("person", "data/man.cfg")
        self.parts.look_for([house, house])
        self.parts.convert({package_parts.key_of(house)})
        self.parts.look_for([house, house, person, person])
        self.parts.convert()
        self.assertEqual(self.made, [("data/house.rdm", False), ("data/person.rdm", False)])
        self.assertEqual(set(self.parts.converted), {
            package_parts.key_of(house), package_parts.key_of(person)})
        self.assertEqual(self.parts.wanted, 2)

    def test_only_the_named_parts_convert_first(self):
        house, door = _placed("house"), _placed("door")
        self.moving.add("data/door.rdm")
        self.parts.look_for([house, door])
        self.assertEqual(self.parts.skinned, {package_parts.key_of(door)})
        self.parts.convert({package_parts.key_of(house)})
        self.assertEqual(self.made, [("data/house.rdm", False)])
        self.parts.convert()
        self.assertEqual(self.made[1:], [("data/door.rdm", True)])

    def test_a_part_that_moves_only_with_the_people_gets_its_skeleton_then(self):
        house = _placed("house")
        self.parts.look_for([house])
        self.parts.convert()
        self.moving.add("data/house.rdm")
        self.parts.look_for([house])
        self.parts.convert()
        self.parts.convert()
        self.assertEqual(self.made, [("data/house.rdm", False), ("data/house.rdm", True)])

    def test_what_a_joint_carries_needs_that_joint(self):
        house, door = _placed("house"), _placed("door")
        self.browser._package_rigs = {2: {"chain": [{"kind": "bone", "host": 1}]}}
        self.parts.look_for([house, door])
        self.assertEqual(self.parts.skinned, {package_parts.key_of(house)})

    def test_a_part_that_fails_is_named_and_not_tried_again(self):
        self.bad.add("data/house.rdm")
        house, person = _placed("house"), _placed("person")
        self.parts.look_for([house, person])
        self.parts.convert()
        self.parts.convert()
        key = package_parts.key_of(house)
        self.assertEqual(self.parts.errors, {key: "ValueError: no mesh in it"})
        self.assertEqual(self.parts.outcomes[key], "failed")
        self.assertNotIn(key, self.parts.converted)
        self.assertEqual([step[1:] for step in self.said], [(1, 2), (2, 2)])

    def test_a_decal_is_written_once(self):
        decal = "__decal__:1", OWNER, list(WORLD), (), ()
        self.parts.look_for([_placed("house"), decal, decal])
        self.parts.look_for([_placed("house"), decal, decal])
        self.assertEqual(self.parts.converted, {package_parts.key_of(decal): b"decal 1"})
        self.assertEqual(self.parts.wanted, 2)

    def test_nothing_converts_after_another_object_was_chosen(self):
        self.cancelled = True
        self.parts.look_for([_placed("house")])
        self.parts.convert()
        self.assertEqual((self.made, self.parts.converted, self.parts.errors), ([], {}, {}))


class BeforePeopleTests(unittest.TestCase):
    """The gathering tells what stands there before it walks the people."""

    HOUSE, MAN = "data/a/house.cfg", "data/a/man.cfg"
    TEXTS = {path: ("<Config><Models><Config><ConfigType>MODEL</ConfigType>"
                    f"<FileName>{path[:-4]}.rdm</FileName></Config></Models></Config>")
             for path in (HOUSE, MAN)}

    def gather(self, people=3, **options):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="117")
        browser.entries = {path[:-4] + ".rdm": ("x.rda", object()) for path in self.TEXTS}
        browser._read_entry = lambda path: self.TEXTS.get(path, "")
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._engine_cfg_path = lambda path: path
        browser._dep_reports, browser._sequence_choice = {}, None
        actor = SimpleNamespace(matrix=list(WORLD), on_ground=True, clip_sequence=0, config=0,
                                index=0, timeline=None)
        self.planned = []

        def plan(owner, *_rest):
            self.planned.append(owner)
            return [(self.MAN, actor, "a man")] * people + [(None, actor, "SKIPPED")]
        browser._feedback_actor_cfgs = plan
        with mock.patch.object(browser_module, "_dbg"), \
                mock.patch("shader_sources.current_game", lambda: "117"), \
                mock.patch.object(browser_module.feedback_spawn_1800, "moves_as_one",
                                  return_value=True), \
                mock.patch.object(browser_module.feedback_actors, "played_sequences",
                                  return_value=()), \
                mock.patch.object(browser_module.actor_sounds, "script_runs",
                                  return_value=((), 0.0, 0.0)):
            return browser._collect_cfg_package_nodes(self.HOUSE, **options), browser

    def test_the_building_comes_first_with_the_number_of_people(self):
        told = []

        def before(instances, people):
            told.append((instances, people))
        whole, browser = self.gather(before_people=before)
        (building, people), = told
        self.assertEqual(([row[0] for row in building], people), (["data/a/house.rdm"], 3))
        self.assertEqual(whole[:1], building)       # it keeps its number
        self.assertEqual([row[0] for row in whole[1:]], ["data/a/man.rdm"] * 3)
        self.assertEqual(browser._last_dep_counts["instances"], 4)

    def test_what_was_told_does_not_change_while_the_people_come(self):
        seen = {}

        def before(_instances, _people):
            for name in ("_last_package_components", "_last_dep_trace", "_package_model_numbers",
                         "_package_model_people", "_package_actors"):
                value = getattr(browser_box[0], name)
                seen[name] = value, len(value)
        browser_box = []
        real = browser_module.AssetBrowser._collect_cfg_package_nodes

        def keep(browser, *args, **kwargs):
            browser_box.append(browser)
            return real(browser, *args, **kwargs)
        with mock.patch.object(browser_module.AssetBrowser, "_collect_cfg_package_nodes", keep):
            _whole, browser = self.gather(before_people=before)
        for name, (value, size) in seen.items():
            self.assertEqual(len(value), size, name)
            self.assertGreater(len(getattr(browser, name)), size, name)

    def test_nobody_is_told_of_a_package_without_props(self):
        told = []
        self.gather(before_people=lambda *args: told.append(args), include_props=False)
        self.assertEqual((told, self.planned), ([], []))

    def test_it_ends_among_the_people_when_another_object_was_chosen(self):
        asked = []

        def cancelled():
            asked.append(1)
            return len(asked) > 2
        whole, _browser = self.gather(people=5, cancel_check=cancelled)
        self.assertEqual(len(whole), 3)         # the house and two of five


if __name__ == "__main__":
    unittest.main()
