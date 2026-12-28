import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import anno_asset_browser as aab  # noqa: E402
import feedback_actors  # noqa: E402
from feedback_state_117 import StateTable  # noqa: E402


class FeedbackStatePickerTest(unittest.TestCase):
    """The viewer's State picker lists the game states a package's feedback
    has loops for, and the pick decides which loops the actors plan."""

    def browser(self):
        b = object.__new__(aab.AssetBrowser)
        b.current_cfg_path = "data/x/fishery.cfg"
        return b

    def test_default_is_work(self):
        self.assertEqual(self.browser()._feedback_state_type(), feedback_actors.WORK)

    def test_a_shared_copy_has_the_asset_of_its_source(self):
        b = self.browser()
        index = {"data/x/track.cfg": [{"guid": "7"}], "shared/x/own.cfg": [{"guid": "8"}],
                 "data/x/own.cfg": [{"guid": "9"}]}
        b._asset_guid_index_for_game = lambda *_a, **_k: (index, "ready", "", "")
        b._game_id = lambda: "1800"
        self.assertEqual(b._cfg_guids("shared/x/Track.cfg"), [])
        b._game_id = lambda: "117"
        self.assertEqual(b._cfg_guids("shared/x/Track.cfg"), [7])
        self.assertEqual(b._cfg_guids("data/x/track.cfg"), [7])
        self.assertEqual(b._cfg_guids("shared/x/own.cfg"), [8])
        self.assertEqual(b._cfg_guids("shared/x/none.cfg"), [])

    def test_the_record_belongs_to_the_last_build(self):
        b = self.browser()
        scene = "scene/__scene__.cfg"
        b._set_feedback_record(scene, {0, 1}, feedback_actors.DEFAULT)
        kept = b._feedback_record(scene)
        self.assertEqual(b._viewer_feedback_states(scene)["current"], "Default")
        b._set_feedback_record(scene)       # the scene is built with something else
        self.assertIsNone(b._viewer_feedback_states(scene))
        b._set_feedback_record(scene, {0, 1}, feedback_actors.WORK)
        self.assertEqual(b._viewer_feedback_states(scene)["current"], "Work")
        b._set_feedback_record(scene, *kept)    # its kept model is shown again
        self.assertEqual(b._viewer_feedback_states(scene)["current"], "Default")

    def test_a_music_hall_opened_as_a_shared_copy_rests(self):
        b = self.browser()
        names = SimpleNamespace(race_track="RaceTrack", monument_event="MonumentEventBuilding",
                                movement_feedback="MovementFeedback", music_hall="MusicHall",
                                accepted_states=1)
        table = StateTable(names)
        table.add(7, "T", None, "<GUIType>MusicHall</GUIType>")
        b._game_id = lambda: "117"
        b._feedback_states = lambda: table
        b._asset_guid_index_for_game = lambda *_a, **_k: (
            {"data/x/hall.cfg": [{"guid": "7"}]}, "ready", "", "")
        document = SimpleNamespace(valid_sequence_ids=(0, 1))
        with mock.patch.object(aab.feedback_constants_117, "constants", return_value=names):
            self.assertEqual(b._feedback_state_type("shared/x/hall.cfg", document),
                             feedback_actors.DEFAULT)
            self.assertEqual(b._feedback_state_type("shared/x/other.cfg", document),
                             feedback_actors.WORK)

    def test_choices_follow_the_loops_seen(self):
        b = self.browser()
        b._feedback_states_seen = {"data/x/fishery.cfg": {0, 1, 3}}
        self.assertEqual(b._viewer_feedback_states(b.current_cfg_path),
                         {"choices": ["Default", "Work", "Cheer"], "current": "Work"})
        b._feedback_state_choice = (b.current_cfg_path, 3)
        self.assertEqual(b._feedback_state_type(), 3)
        self.assertEqual(b._viewer_feedback_states(b.current_cfg_path)["current"], "Cheer")

    def test_a_missing_state_reports_default(self):
        b = self.browser()
        b._feedback_states_seen = {"data/x/fishery.cfg": {0, 1}}
        b._feedback_state_choice = (b.current_cfg_path, 5)  # Riot: this package has none, so Default plays
        self.assertEqual(b._viewer_feedback_states(b.current_cfg_path)["current"], "Default")

    def test_a_pick_wins_over_the_state_shown_before(self):
        b = self.browser()
        b._feedback_states_seen = {b.current_cfg_path: {0, 1, 3}}
        b._feedback_states_played = {b.current_cfg_path: 1}
        b._feedback_state_choice = (b.current_cfg_path, 3)
        self.assertEqual(b._viewer_feedback_states(b.current_cfg_path)["current"], "Cheer")

    def test_a_pick_counts_for_its_own_package_only(self):
        b = self.browser()
        b._feedback_state_choice = ("data/x/church.cfg", 3)
        self.assertEqual(b._feedback_state_type(), feedback_actors.WORK)

    def test_one_state_shows_no_picker(self):
        b = self.browser()
        b._feedback_states_seen = {"data/x/fishery.cfg": {0}}
        self.assertIsNone(b._viewer_feedback_states(b.current_cfg_path))


if __name__ == "__main__":
    unittest.main()
