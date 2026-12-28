"""What a frame or a package walk repeats must not write a file each time."""
import os
import sys
import types
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import debug_tools  # noqa: E402
import gl_particles  # noqa: E402
import particle_playback  # noqa: E402
import rdm_skin  # noqa: E402
import scene_markers  # noqa: E402


class RepeatedLogTests(unittest.TestCase):
    def test_a_pose_warns_once_about_missing_wind(self):
        with mock.patch.object(rdm_skin, "_MOTION_LOGGED", set()), \
                mock.patch.object(debug_tools, "log") as log:
            for _frame in range(3):
                rdm_skin._align_rotation({"alignment": 2}, [0.0, 0.0, 0.0, 1.0], None, {})
            rdm_skin._align_rotation({"alignment": 3}, [0.0, 0.0, 0.0, 1.0], None, {})
        self.assertEqual([call.kwargs["mode"] for call in log.call_args_list], [2, 3])

    def test_particles_log_only_when_they_start_or_stop(self):
        drawer = gl_particles.ParticlePass.__new__(gl_particles.ParticlePass)
        drawer.steps = gl_particles.particle_steps.Keeper()
        smoke = types.SimpleNamespace(textures={0: "smoke"}, effect=types.SimpleNamespace(
            materials=[types.SimpleNamespace(bends_scene=False)]))
        drawer.effects = types.SimpleNamespace(emitters=[smoke], game="1800")
        drawer.sheets, drawer.last_counts = {}, None
        drawer.emitter_trails = lambda: None
        drawer._ensure_program = lambda game: True
        drawer._draw_batches = lambda *args: None
        log = mock.Mock()
        with mock.patch.object(particle_playback, "camera_axes"), \
                mock.patch.object(particle_playback, "frame_draws", return_value=[]):
            for count in (0, 0, 5, 7, 0, 0):
                drawer.uploaded = lambda batches, log, count=count: [("quad", count)] if count else []
                drawer.draw(None, None, 0.0, None, log=log)
        self.assertEqual([call.kwargs["particles"] for call in log.call_args_list], [0, 5, 0])

    def test_a_file_the_game_hides_is_no_problem(self):
        hidden = ("<Files><Config><ConfigType>FILE</ConfigType>"
                  "<FileName>data/b/ruin.cfg</FileName></Config></Files>")
        with mock.patch.object(scene_markers.cfg_text, "damage_hidden_reason",
                               return_value="damage state"), \
                mock.patch.object(scene_markers, "_dbg") as log:
            scene_markers.collect_scene_markers(
                "data/b/root.cfg", read_entry=lambda path: hidden,
                engine_cfg_path=lambda path: path)
        self.assertEqual(log.call_args.kwargs["level"], "INFO")


if __name__ == "__main__":
    unittest.main()
