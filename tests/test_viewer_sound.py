"""The viewer's Sound menu against a fake audio device (a real Tk root).

The browser hands it a loader that returns a sound_common.SoundSet; this
checks the menu path from that loader to the stream player without opening an
audio device: load, play, suggested gain, stop, close.
"""
import gc
import os
import sys
import time
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

try:
    import tkinter as tk
    from tkinter import ttk
except Exception:  # noqa: BLE001 - no Tk: the whole module is skipped
    tk = None

import sound_common  # noqa: E402
import sequence_sounds  # noqa: E402
import sound_output  # noqa: E402
import wwise_bank  # noqa: E402

if tk is not None:
    import viewer_sound  # noqa: E402


class FakePlayer:
    def __init__(self, mixer, label="", cues=None):
        self.mixer = mixer
        self.cues = cues
        self.label = label
        self.running = []
        self.volumes = []
        self.error = ""
        self.closed = False

    def set_running(self, running):
        self.running.append(bool(running))

    def set_volume(self, volume):
        self.volumes.append(volume)

    def close(self):
        self.closed = True


class FakeViewer:
    def __init__(self, root):
        self.root = root
        self.play = tk.BooleanVar(master=root, value=True)
        self.playback_clock = lambda: (0.0, 1.0)

    def after(self, milliseconds, callback):
        return self.root.after(milliseconds, callback)

    def after_cancel(self, identifier):
        self.root.after_cancel(identifier)


@unittest.skipIf(tk is None, "tkinter is not available")
class ViewerSoundTest(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:  # no display (headless CI)
            self.skipTest(f"no display: {exc}")
        self.root.withdraw()
        self.bar = ttk.Frame(self.root)
        self.viewer = FakeViewer(self.root)
        self.players = []

        def make_player(mixer, label="", cues=None):
            player = FakePlayer(mixer, label, cues)
            self.players.append(player)
            return player

        self.patcher = mock.patch.object(sound_output, "StreamPlayer", make_player)
        self.patcher.start()
        self._session = dict(viewer_sound._SESSION)
        viewer_sound._SESSION.update(enabled=False, gain=viewer_sound.DEFAULT_GAIN,
                                     gain_chosen=False)
        self.sound = viewer_sound.ViewerSound(self.viewer, self.bar, "TButton")

    def tearDown(self):
        self.sound.close()
        self.root.update()
        self.patcher.stop()
        viewer_sound._SESSION.update(self._session)
        self.root.destroy()
        # Tk variables freed on the next test's loader thread would each wait
        # a second there for a main loop that no test runs.
        self.sound = self.viewer = self.bar = self.root = None
        gc.collect()

    def _wait(self, predicate, timeout=3.0):
        deadline = time.time() + timeout
        while time.time() < deadline:
            self.root.update()
            if predicate():
                return True
            time.sleep(0.01)
        return False

    def _sound_set(self, gain_db=6.0, cues=(), events=None):
        voice = wwise_bank.Voice(
            {"id": 1, "source_id": 1, "stream_type": 0, "plugin": 0})
        timeline = sound_output.EventTimeline(
            [(0.0, voice)], lambda _voice: sound_output.Clip.silence(0.05))
        result = sound_common.SoundSet(
            ambient=[timeline],
            rows=[{"name": "evt_bld_test", "audio": 1, "kind": "OBJ_Active",
                   "voices": 1}],
            cues=list(cues), events=dict(events or {}), gain_db=gain_db)
        return result

    def test_a_sound_set_starts_the_player_and_stops_it(self):
        self.sound.set_source(lambda: self._sound_set(), "test sounds")
        self.viewer.sound_enabled.set(True)
        self.sound._on_toggle()
        self.assertTrue(self._wait(lambda: self.sound.player is not None))
        player = self.sound.player
        self.assertIn("evt_bld_test", player.label)
        self.assertEqual(player.running[-1], True)
        self.assertEqual(self.viewer.sound_gain.get(), "+6 dB")
        self.viewer.sound_enabled.set(False)
        self.sound._on_toggle()
        self.assertEqual(player.running[-1], False)
        self.assertIn("1 sound: ", self.sound.menu.entrycget(self.sound._status_index,
                                                          "label"))

    def test_only_so_much_is_heard_as_there_is_of_the_building(self):
        player = FakePlayer(None)
        self.sound.player = player
        self.viewer.sound_gain.set("+6 dB")
        full = viewer_sound.gain_factor("+6 dB")
        for share in (1.0, 0.5, 0.5, 0.0, 1.0):
            self.sound.hush(share)
        self.assertEqual(player.volumes, [0.5 * full, 0.0, full])

    def test_play_once_shows_only_with_something_to_play(self):
        def labels():
            menu = self.sound.menu
            return [menu.entrycget(index, "label") for index in range(menu.index("end") + 1)
                    if menu.type(index) != "separator"]
        self.sound.set_source(lambda: None)
        plain = ["Play sounds", "Volume", "They load when you turn them on"]
        self.assertEqual(labels(), plain)
        self.sound._show_extras([("Fire", lambda: [])])
        self.sound._show_extras([("Fire", lambda: []), ("Riot", lambda: [])])
        self.assertEqual(labels(), plain[:2] + ["Play once"] + plain[2:])
        self.assertEqual(self.sound.extras_menu.index("end"), 1)
        self.sound._show_extras([])
        self.assertEqual(labels(), plain)

    def test_an_empty_sound_set_says_why(self):
        self.sound.set_source(lambda: sound_common.SoundSet(
            notes=["Audio 7 is not in the assets"]), "test sounds")
        self.viewer.sound_enabled.set(True)
        self.sound._on_toggle()
        self.assertTrue(self._wait(lambda: "Nothing to play" in self.sound.menu.entrycget(
            self.sound._status_index, "label")))
        self.assertIsNone(self.sound.player)

    def test_a_failing_loader_is_shown(self):
        def broken():
            raise sound_common.SoundUnavailable("no sound banks under data/sound")
        self.sound.set_source(broken, "test sounds")
        self.viewer.sound_enabled.set(True)
        self.sound._on_toggle()
        self.assertTrue(self._wait(lambda: "No sound:" in self.sound.menu.entrycget(
            self.sound._status_index, "label")))
        self.assertIsNone(self.sound.player)

    def test_cues_follow_the_viewer_clock(self):
        cue = sequence_sounds.Cue(index=0, cfg="", guid=500, start=0.0, looped=False,
                                  length=1.0, sequence_looped=True)
        event = type("Event", (), {"looping": False})()
        shown = {"clock": (12.0, 0.5)}
        self.viewer.playback_clock = lambda: shown["clock"]
        self.sound.set_source(lambda: self._sound_set(cues=[cue], events={500: event}),
                              "test sounds")
        self.viewer.sound_enabled.set(True)
        self.sound._on_toggle()
        self.assertTrue(self._wait(lambda: self.sound.cue_player is not None
                                   and self.sound.cue_player.running[-1:] == [True]))
        self.assertEqual(self.sound.clock._state, (12.0, 0.5))
        self.assertIsNotNone(self.sound.cue_player.cues)
        self.assertIsNone(self.sound.player.cues)            # the ambience runs free
        shown["clock"] = None                                # hidden tab
        self.assertTrue(self._wait(lambda: self.sound.cue_player.running[-1] is False))
        shown["clock"] = (13.0, 1.0)
        self.assertTrue(self._wait(lambda: self.sound.cue_player.running[-1] is True))
        self.viewer.play.set(False)
        self.assertIs(self.sound.cue_player.running[-1], False)

    def test_an_object_with_cues_only_needs_one_player(self):
        cue = sequence_sounds.Cue(index=0, cfg="", guid=500, start=0.0, looped=False,
                                  length=1.0, sequence_looped=True)
        sound_set = self._sound_set(cues=[cue], events={500: object()})
        sound_set.ambient = []
        self.sound.set_source(lambda: sound_set, "test sounds")
        self.viewer.sound_enabled.set(True)
        self.sound._on_toggle()
        self.assertTrue(self._wait(lambda: self.sound.cue_player is not None))
        self.assertIsNone(self.sound.player)
        self.assertEqual(len(self.players), 1)


if __name__ == "__main__":
    unittest.main()

