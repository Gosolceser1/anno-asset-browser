"""What a sequence fades: decals blend, 117 meshes are dithered, the rest switches."""
import json
import os
import re
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import rdm_skin  # noqa: E402
import shader_sources  # noqa: E402
from mesh_viewer import GlbModel  # noqa: E402

HIDDEN = [0.0] * 16
# As 117 impact_ground_big_01: whole while 32 is up, then gone in 6 s of 64.
CRATER = ("<Transformer><Config><ConfigType>COLOR_TRANSFORM</ConfigType>"
          "<Conditions>96</Conditions>"
          "<State><Color.a>1</Color.a><Time>0.1</Time><Condition>32</Condition></State>"
          "<State><Color.a>0</Color.a><Time>6</Time><Condition>64</Condition></State>"
          "</Config></Transformer>")
SEQUENCE = {"length": 14.0, "looped": False, "conditions": 96, "condition_windows": [
    {"bits": 32, "start": 0.0, "end": 7.0}, {"bits": 64, "start": 7.0, "end": 14.0}]}


def crater_rig(slots=1, fading=(0,)):
    gate = json.loads(json.dumps(cfg_text.gate_record(
        cfg_text.condition_gate(CRATER, SEQUENCE))))
    rig = rdm_skin.CompositeRig([], [([], False, [gate])] * slots)
    rig.fading_slots = frozenset(fading)
    return rig


def play(rig, until, step=0.1):
    """Sample every *step* up to *until*: ``{tenth: (matrices, opacities)}``."""
    package = rdm_skin.PackageAnimation({})
    return {tick: (rig.sample(package, tick * step), rig.opacities())
            for tick in range(round(until / step) + 1)}


class DecalFadeTest(unittest.TestCase):
    def test_a_fading_slot_fades_evenly_and_another_switches_at_half(self):
        frames = play(crater_rig(2), 14.0)
        self.assertEqual(frames[60][1], {})                         # whole
        for tick, expected in ((85, 0.75), (100, 0.5), (115, 0.25), (125, 1 / 12)):
            matrices, opacities = frames[tick]
            self.assertEqual(matrices[0], rdm_skin.IDENTITY, tick)
            self.assertEqual(list(opacities), [0])                  # never the other
            self.assertAlmostEqual(opacities[0], expected, delta=0.02)
        self.assertEqual([frames[tick][0][1] == HIDDEN for tick in (85, 115)], [False, True])
        self.assertEqual((frames[135][0][0], frames[135][1]), (HIDDEN, {}))

    def test_scrubbing_back_shows_it_whole(self):
        rig = crater_rig()
        play(rig, 10.0)
        self.assertTrue(rig.opacities())
        rig.sample(rdm_skin.PackageAnimation({}), 1.0)
        self.assertEqual(rig.opacities(), {})

    def test_a_fading_actor_and_its_gate_multiply(self):
        rig = crater_rig()
        rig.fades = {0: 0.5, 9: 0.25}
        opacities = play(rig, 10.0)[100][1]
        self.assertAlmostEqual(opacities[0], 0.25, delta=0.01)
        self.assertEqual(opacities[9], 0.25)
        self.assertEqual(rig.fades, {0: 0.5, 9: 0.25})


DITHERS = "#define ENABLE_USE_ALPHA_DITHERING\t///< Needed for distance fade-out\n"
SOURCES = {"data/shaders/model_pbr.fx": DITHERS,
           "data/shaders/model_glass.fx": "// " + DITHERS}


class FadingSlotTest(unittest.TestCase):
    MATERIALS = [("decal", "data/shaders/decal_pbr.fx"), ("pbr", "data/shaders/model_pbr.fx"),
                 ("glass", "data/shaders/model_glass.fx")]
    # The materials of each slot's mesh: decal, dithered, both, one with glass, none.
    USED = ((0, 0), (1,), (0, 1), (1, 2), (None,))

    def slots(self, game, node_slot=None, skin_parts=None, rig=None):
        doc = {"materials": [{"extras": {"annoRda": {"shaderName": name, "shaderEffectPath": fx}}}
                             for name, fx in self.MATERIALS],
               "meshes": [{"primitives": [{} if m is None else {"material": m} for m in used]}
                          for used in self.USED],
               "nodes": [{"mesh": mesh, "skin": mesh} for mesh in range(len(self.USED))]}
        rig = rig or crater_rig(7, ())
        if node_slot is None:
            node_slot = {node: rig.rigid_base + node for node in range(len(self.USED))}

        def text(_game, path, read=None):
            return SOURCES.get(path)
        with mock.patch.object(shader_sources, "source_text", text), \
                mock.patch.object(shader_sources, "current_game", return_value=game):
            return GlbModel._fading_slots(doc, rig, node_slot, skin_parts or {})

    def test_117_fades_decals_and_dithered_meshes(self):
        self.assertEqual(self.slots("117"), {0, 1, 2})

    def test_1800_fades_decals_only(self):
        self.assertEqual(self.slots("1800"), {0})
        self.assertEqual(self.slots(""), {0})

    def test_a_skeleton_fades_with_the_slot_that_carries_it(self):
        bones = [rdm_skin.mat_translation(0.0, 0.0, 0.0)] * 2
        rigs = [rdm_skin.SkinRig(["a", "b"], [-1, 0], bones, bones) for _ in range(2)]
        rig = rdm_skin.CompositeRig(rigs, crater_rig(2).rigid, moved_rigs=[(0, 0), (1, 1)])
        rig.fading_slots = self.slots("117", {}, {1: 0, 3: 1}, rig)
        self.assertEqual(rig.fading_slots, {0})             # part 1 holds glass
        opacities = play(rig, 10.0)[100][1]
        self.assertEqual(sorted(opacities), [0, 1, rig.rigid_base])
        for own in ({}, {0: 0.5, rig.rigid_base: 0.25}):    # asked one by one it is the same
            rig.fades = own
            whole = rig.opacities()
            self.assertTrue(rig.fades_now())
            self.assertEqual([rig.opacity_of_part(part) for part in range(len(rig.rigs))],
                             [whole.get(at) for at in rig.offsets])
            self.assertEqual([rig.opacity_behind(number) for number in range(len(rig.rigid))],
                             [whole.get(rig.rigid_base + number)
                              for number in range(len(rig.rigid))])
        self.assertAlmostEqual(opacities[1], 0.5, delta=0.02)


class ShaderTest(unittest.TestCase):
    def test_a_decal_blends_and_is_not_dithered(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("alpha = c.a * v_opacity;", source)
        self.assertRegex(source, r"u_kind != 3 && v_opacity < 1\.0")

    def test_each_game_multiplies_the_decal_alpha_by_the_instance_alpha(self):
        import anno_rda_extract as core
        rules = {"117": ("functions_pbr.fxh", "output.Alpha"),
                 "1800": ("model_common.fxh", "output.Color0.a")}
        for game, (name, target) in rules.items():
            with self.subTest(game=game):
                install = core.Install.detect(game, None)
                if install is None:
                    self.skipTest(f"Anno {game} is not installed")
                text, common, mesh = shipped(core, install, "data/shaders/include/" + name,
                                             "data/shaders/include/model_common.fxh",
                                             "data/shaders/fx/model_pbr.fx")
                self.assertRegex(text, re.escape(target)
                                 + r"\s*=\s*psBase\.Alpha \* psBase\.ObjectColor\.a;")
                # 117's meshes clip by the same alpha; 1800's have no such rule.
                clip = "DitheredClip(input.Position.xy, input.Color.a, true);"
                self.assertEqual(clip in common, game == "117")
                self.assertEqual("ENABLE_USE_ALPHA_DITHERING" in mesh, game == "117")


def shipped(core, install, *paths):
    refs = core.load_order(install, "index", lambda _message: None)
    readers = {ref.name: core.Reader(path=ref.path, name=ref.name) for ref in refs}
    try:
        archives = {name: core.parse_rda(reader, name) for name, reader in readers.items()}
        winner, *_rest = core.merged_view(refs, lambda ref: archives[ref.name])
        return [core.entry_bytes(readers[winner[path][0]], winner[path][1]).decode(
            "utf-8", "replace") for path in paths]
    finally:
        for reader in readers.values():
            reader.close()


if __name__ == "__main__":
    unittest.main()
