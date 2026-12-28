"""Parts the engine does not draw in the playing sequence stay out of the package.

User report (1800 Airship, GUID 133416): "why do we have 2 airships". Its two
destruction hulls fade in only during the destruction sequence (COLOR_TRANSFORM
alpha 0 otherwise) but were placed over the intact ship. Rules from
anno-editor src/model/playback.rs and formats/src/model.rs (ColorStates::pick).
"""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser  # noqa: E402
import cfg_text  # noqa: E402
import shader_sources  # noqa: E402


def model(name, transforms, anims=True):
    animations = ("<Animations><Config><ConfigType>ANIMATION</ConfigType>"
                  f"<FileName>data\\a\\{name}_idle.rdm</FileName></Config></Animations>"
                  if anims else "")
    return ("<Config><ConfigType>MODEL</ConfigType><Transformer>" + transforms
            + f"</Transformer><Name>{name}</Name><FileName>data\\a\\{name}.rdm</FileName>"
            + animations + "</Config>")


def visibility(bits):
    return ("<Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
            f"<Conditions>{bits}</Conditions></Config>")


def color(listens, states, start_invisible=False):
    body = "".join(f"<State><Color.a>{alpha}</Color.a><Condition>{need}</Condition></State>"
                   for need, alpha in states)
    return ("<Config><ConfigType>COLOR_TRANSFORM</ConfigType>"
            f"<Conditions>{listens}</Conditions>"
            f"<StartInvisible>{int(start_invisible)}</StartInvisible>{body}</Config>")


def sequence(ident, model_id, condition):
    return ("<Config><ConfigType>SEQUENCE</ConfigType>"
            f"<SequenceID>{ident}</SequenceID><Looped>1</Looped>"
            "<Track><TrackElement><Type>0</Type><StartTime>0</StartTime><EndTime>1000</EndTime>"
            f"<ModelID>{model_id}</ModelID><AnimationID>0</AnimationID></TrackElement></Track>"
            "<Track><TrackElement><Type>2</Type><StartTime>0</StartTime><EndTime>1000</EndTime>"
            f"<Condition>{condition}</Condition></TrackElement></Track></Config>")


AIRSHIP_HULL = model("airship", visibility(96))
DESTRUCTION = model("destruction", color(9312, [(32, 0), (64, 0), (1024, 1), (8192, 0), (0, 0)],
                                         start_invisible=True), anims=False)
DESTRUCTION_START = model("destruction_start", color(16384, [(16384, 1), (0, 0)]), anims=False)
AIRSHIP = ("<Models>" + AIRSHIP_HULL + DESTRUCTION + DESTRUCTION_START + "</Models>"
           "<Sequences>" + sequence(1000, 0, 32) + sequence(1005, 0, 1024) + "</Sequences>")


class PlacedStateTests(unittest.TestCase):
    """0x8000000 is a placed 1800 building's state, and a hand item's own bit in 117."""

    BRUSH = model("hand_broom", visibility(cfg_text.PLACED_CONDITIONS), anims=False)
    PERSON = ("<Models>" + model("person", "") + BRUSH + "</Models><Sequences>"
              + sequence(1000, 0, 32) + sequence(3000, 0, cfg_text.PLACED_CONDITIONS)
              + "</Sequences>")

    def hidden(self, game, sequence_id):
        with mock.patch.object(shader_sources, "current_game", return_value=game):
            played, raised = cfg_text.playing_conditions(self.PERSON, sequence_id)
        return bool(cfg_text.model_hidden_reason(self.BRUSH, played, raised))

    def test_117_person_holds_the_brush_only_while_scrubbing(self):
        self.assertTrue(self.hidden("117", 1000))
        self.assertFalse(self.hidden("117", 3000))

    def test_1800_object_keeps_its_intact_state(self):
        self.assertFalse(self.hidden("1800", 1000))


class SequenceVisibilityTests(unittest.TestCase):
    def test_sequences_carry_their_raised_conditions(self):
        found = {s["id"]: s["conditions"] for s in cfg_text.cfg_sequences(AIRSHIP)}
        self.assertEqual(found, {1000: 32, 1005: 1024})

    def test_airship_default_play_hides_both_destruction_hulls(self):
        sequence_id, raised = cfg_text.playing_conditions(AIRSHIP)
        self.assertEqual((sequence_id, raised), (1000, 32 | cfg_text.PLACED_CONDITIONS))
        self.assertEqual(cfg_text.model_hidden_reason(AIRSHIP_HULL, sequence_id, raised), "")
        self.assertIn("COLOR_TRANSFORM alpha 0",
                      cfg_text.model_hidden_reason(DESTRUCTION, sequence_id, raised))
        self.assertIn("COLOR_TRANSFORM alpha 0",
                      cfg_text.model_hidden_reason(DESTRUCTION_START, sequence_id, raised))

    def test_destruction_sequence_shows_the_destruction_hull(self):
        sequence_id, raised = cfg_text.playing_conditions(AIRSHIP, 1005)
        self.assertEqual((sequence_id, raised), (1005, 1024 | cfg_text.PLACED_CONDITIONS))
        self.assertEqual(cfg_text.model_hidden_reason(DESTRUCTION, sequence_id, raised), "")
        self.assertIn("VISIBILITY_TRANSFORM needs conditions 96",
                      cfg_text.model_hidden_reason(AIRSHIP_HULL, sequence_id, raised))

    def test_no_playing_sequence_ignores_visibility_but_not_colour(self):
        self.assertEqual(cfg_text.model_hidden_reason(AIRSHIP_HULL, None, None), "")
        self.assertIn("no playing sequence",
                      cfg_text.model_hidden_reason(DESTRUCTION, None, None))

    def test_colour_without_a_fitting_state_follows_start_invisible(self):
        shown = model("a", color(8, [(8, 0)]))
        hidden = model("b", color(8, [(8, 1)], start_invisible=True))
        self.assertEqual(cfg_text.model_hidden_reason(shown, 1, 0), "")
        self.assertIn("alpha 0", cfg_text.model_hidden_reason(hidden, 1, 0))

    def test_unparseable_bits_count_as_none(self):
        block = model("a", "<Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
                           "<Conditions>x</Conditions></Config>")
        self.assertEqual(cfg_text.model_hidden_reason(block, 1000, 32), "")


class PackageWalkVisibilityTests(unittest.TestCase):
    CFG = "data/a/airship.cfg"

    def _walk(self, text, sequence_choice=None):
        from unittest.mock import patch

        import anno_asset_browser as browser_module
        browser = object.__new__(browser_module.AssetBrowser)
        rdms = ("airship", "destruction", "destruction_start", "a", "b")
        browser.entries = {f"data/a/{name}.rdm": ("x.rda", object()) for name in rdms}
        browser._read_entry = lambda path: text if path == self.CFG else ""
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._dep_reports = {}
        browser._sequence_choice = sequence_choice
        with patch.object(browser_module, "_dbg"):
            instances = browser._collect_cfg_package_nodes(self.CFG)
        return [row[0] for row in instances], browser

    def test_airship_package_places_one_hull(self):
        placed, browser = self._walk(AIRSHIP)
        self.assertEqual(placed, ["data/a/airship.rdm"])
        statuses = [c["resolution_status"] for c in browser._last_package_components]
        self.assertEqual(sum(s.startswith("HIDDEN by sequence") for s in statuses), 2)

    def test_a_decal_is_hidden_like_a_model(self):
        # 1800 park tiles carry one ground decal per state, 0x8000000 and
        # 0x10000000; Voada's town hall (117) holds its decal at alpha 0.
        def decal(steps):
            return ("<Config><ConfigType>DECAL</ConfigType><Transformer>" + steps
                    + "</Transformer><Type>Terrain</Type></Config>")
        text = AIRSHIP + ("<Decals>" + decal(visibility(32)) + decal(visibility(0x10000000))
                          + decal(color(0, [(0, 0)])) + "</Decals>")
        placed, browser = self._walk(text)
        self.assertEqual(sum(name.startswith("__decal__") for name in placed), 1)
        hidden = [c for c in browser._last_package_components
                  if c["resolution_status"].startswith("HIDDEN by sequence")]
        self.assertEqual(len(hidden), 4)        # two hulls, two decals

    def test_a_decal_its_sequence_toggles_is_gated_per_frame(self):
        # 117 impact_ground_big_01: the crater shows, then fades while it plays.
        fade = color(96, [(32, 1), (64, 0), (0, 0)])
        text = ("<Models>" + model("rock", "") + "</Models><Decals><Config><ConfigType>DECAL"
                "</ConfigType><Transformer>" + fade + "</Transformer><Type>Terrain</Type>"
                "</Config></Decals><Sequences>" + sequence(1000, 0, 32).replace(
                    "<EndTime>1000</EndTime><Condition>", "<EndTime>500</EndTime><Condition>")
                + "</Sequences>")
        placed, browser = self._walk(text)
        self.assertTrue(placed[1].startswith("__decal__"), placed)
        self.assertEqual(list(browser._package_rigs), [2])
        gate, = browser._package_rigs[2]["chain"]
        self.assertEqual((gate["kind"], gate["color"]["listens"]), ("gate", 96))

    def test_picking_the_destruction_sequence_shows_its_hull(self):
        placed, _browser = self._walk(AIRSHIP, (self.CFG, 1005))
        self.assertIn("data/a/destruction.rdm", placed)

    def test_package_that_would_be_empty_keeps_its_parts(self):
        text = ("<Models>" + model("a", color(8, [(8, 1)], start_invisible=True), anims=False)
                + model("b", color(8, [(8, 1)], start_invisible=True), anims=False) + "</Models>")
        placed, browser = self._walk(text)
        self.assertEqual(placed, ["data/a/a.rdm", "data/a/b.rdm"])
        self.assertTrue(any(row[0] == "visibility" and row[3].startswith("SHOWN")
                            for row in browser._last_dep_trace))


class FallbackStateTests(unittest.TestCase):
    """roman_tower_02: every part waits on a 117 wall-tower state bit."""

    @staticmethod
    def gated(bits):
        return ("<Transformer><Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
                f"<Conditions>{bits}</Conditions></Config></Transformer>")

    def test_visibility_need_reads_the_bits(self):
        self.assertEqual(cfg_text.visibility_need(self.gated(224)), 224)
        self.assertEqual(cfg_text.visibility_need("<Transformer></Transformer>"), 0)

    def test_lowest_bit_is_the_intact_state(self):
        tower = [32, 96, 224, 96, 224, 32, 32, 64, 128, 256]
        state = cfg_text.fallback_state(tower)
        self.assertEqual(state, 32)
        wrecks = [need for need in tower if not need & state]
        self.assertEqual(wrecks, [64, 128, 256])

    def test_no_needs_gives_no_state(self):
        self.assertEqual(cfg_text.fallback_state([0, 0]), 0)

    def models(self, *needs):
        return "<Models>" + "".join(
            "<Config><ConfigType>MODEL</ConfigType>" + (self.gated(need) if need else "")
            + "</Config>" for need in needs) + "</Models>"

    def test_a_sequence_that_shows_no_model_leaves_the_intact_state_in_117_only(self):
        # governors_villa_02: 100691457 raises nothing.
        villa, playing = self.models(32, 64, 128, 256), {"conditions": 0}
        self.assertEqual(cfg_text.standing_state(villa, playing, "117"), 32)
        self.assertEqual(cfg_text.standing_state(villa, playing, "1800"), 0)

    def test_no_state_is_added_when_a_model_shows(self):
        for needs, raised in (((0, 32), 0), ((32, 64), 64), ((), 0)):
            self.assertEqual(cfg_text.standing_state(
                self.models(*needs), {"conditions": raised}, "117"), 0, (needs, raised))


class VillaPackageTests(unittest.TestCase):
    """governors_villa_02_skin_01: its ground decal kept the package from
    being empty, so the villa stayed hidden and only its grass was drawn."""

    CFG = "data/a/villa.cfg"

    def _placed(self, game):
        def model(name, bits):
            return ("<Config><ConfigType>MODEL</ConfigType>"
                    f"<FileName>data/a/{name}.rdm</FileName>{FallbackStateTests.gated(bits)}</Config>")
        text = ("<Models>" + model("villa", 32) + model("wreck", 64) + "</Models>"
                "<Decals><Config><ConfigType>DECAL</ConfigType><Extents.x>4</Extents.x>"
                "<Extents.z>4</Extents.z></Config></Decals>"
                "<Sequences><Config><ConfigType>SEQUENCE</ConfigType>"
                "<SequenceID>100691457</SequenceID><Looped>1</Looped></Config></Sequences>")
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser.app = SimpleNamespace(game=game)
        browser.entries = {f"data/a/{name}.rdm": ("archive.rda", object())
                           for name in ("villa", "wreck")}
        browser._read_entry = lambda path: text if path == self.CFG else ""
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._dep_reports = {}
        browser._sequence_choice = None
        browser._package_turret_mounts = lambda _cfg, _trace="": []
        with mock.patch.object(anno_asset_browser, "_dbg"), \
                mock.patch("shader_sources.current_game", lambda: game):
            browser._collect_cfg_package_nodes(self.CFG)
        return [part["resolved_path"] for part in browser._last_package_components
                if part["kind"] == "model" and part["placement_index"] is not None]

    def test_the_villa_stands_and_its_wreck_does_not(self):
        self.assertEqual(self._placed("117"), ["data/a/villa.rdm"])



class ActorPropTests(unittest.TestCase):
    """institution_advanced_03: seated residents carried protest signs."""

    CFG = ("<Sequences>"
           "<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>5500</SequenceID>"
           "<Looped>1</Looped><Track><TrackID>0</TrackID><TrackElement><Type>0</Type>"
           "<ModelID>0</ModelID><AnimationID>0</AnimationID><StartTime>0</StartTime>"
           "<EndTime>1000</EndTime></TrackElement></Track></Config>"
           "<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>2200</SequenceID>"
           "<Looped>1</Looped><Track><TrackID>0</TrackID><TrackElement><Type>0</Type>"
           "<ModelID>2</ModelID><AnimationID>0</AnimationID><StartTime>0</StartTime>"
           "<EndTime>1000</EndTime></TrackElement></Track></Config>"
           "</Sequences>")

    def test_only_models_the_played_sequences_animate(self):
        self.assertEqual(cfg_text.sequence_models(self.CFG, {5500}), {0})
        self.assertEqual(cfg_text.sequence_models(self.CFG, {5500, 2200}), {0, 2})
        self.assertEqual(cfg_text.sequence_models(self.CFG, {9}), set())


class SequenceTypeTests(unittest.TestCase):
    """assets.xml Mesh/DefaultSequence names -> CFG sequence ids via the
    game's own <SequenceIDs> table (1800)."""

    XML = ("<Values><SequenceIDs><default>0</default><idle01>1000</idle01>"
           "<idle05>1003</idle05><riotspecial01>5350</riotspecial01>"
           "<work11>3020</work11></SequenceIDs></Values>")

    def test_reads_the_game_table(self):
        table = cfg_text.parse_sequence_ids(self.XML)
        self.assertEqual(table["idle05"], 1003)
        self.assertEqual(cfg_text.sequence_type_id("RiotSpecial01", table), 5350)
        self.assertEqual(cfg_text.sequence_type_id("work11", table), 3020)

    def test_default_and_unknown_play_the_cfg_default(self):
        table = cfg_text.parse_sequence_ids(self.XML)
        self.assertIsNone(cfg_text.sequence_type_id("default", table))
        self.assertIsNone(cfg_text.sequence_type_id("hitwood", table))
        self.assertEqual(cfg_text.parse_sequence_ids("<Values/>"), {})

if __name__ == "__main__":
    unittest.main()
