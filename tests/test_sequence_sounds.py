"""Sequence sounds: which cues a CFG plays, when, and how the mixer starts them."""
import dataclasses
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import sequence_sounds  # noqa: E402
import sound_output  # noqa: E402
import wwise_bank  # noqa: E402

# One MODEL with one animation (so the CFG has a sequence to play) and a
# looped 1 s sequence with two sound elements: 500 at 0 s once, 501 at 0.5 s
# looped.
CFG = """<Models><Config><ConfigType>MODEL</ConfigType>
<FileName>data/graphics/door/door.rdm</FileName>
<Animations><Config><ConfigType>ANIMATION</ConfigType>
<FileName>data/graphics/door/open.rdm</FileName></Config></Animations>
</Config></Models>
<Sequences><Config><ConfigType>SEQUENCE</ConfigType>
<SequenceID>1000</SequenceID><Looped>1</Looped><Speed>1.000000</Speed>
<Track><TrackID>1</TrackID>
<TrackElement><Type>3</Type><StartTime>0</StartTime><EndTime>500</EndTime>
<GUID>500</GUID><Looped>0</Looped></TrackElement>
<TrackElement><Type>3</Type><StartTime>500</StartTime><EndTime>1000</EndTime>
<GUID>501</GUID><Looped>1</Looped></TrackElement>
</Track></Config></Sequences>"""


def cues():
    return sequence_sounds.sequence_cues([("door.cfg", CFG)], picked_sequence=1000)


class SequenceCuesTest(unittest.TestCase):
    def test_reads_the_sequences_sound_elements(self):
        found = cues()
        self.assertEqual([(cue.guid, cue.start, cue.looped) for cue in found],
                         [(500, 0.0, False), (501, 0.5, True)])
        self.assertEqual([cue.length for cue in found], [1.0, 1.0])
        self.assertTrue(all(cue.sequence_looped for cue in found))

    def test_a_cfg_without_sounds_has_no_cues(self):
        silent = CFG.replace("<Type>3</Type>", "<Type>2</Type>")
        self.assertEqual(sequence_sounds.sequence_cues([("door.cfg", silent)],
                                                       picked_sequence=1000), [])


class CueScheduleTest(unittest.TestCase):
    def setUp(self):
        self.schedule = sequence_sounds.CueSchedule(cues(), lambda cue: cue.looped)

    def heard(self, begin, end):
        return [(at, cue.guid, starts) for at, cue, starts in self.schedule.between(begin, end)]

    def test_each_cue_starts_at_its_own_time(self):
        self.assertEqual(self.heard(0.0, 0.9), [(0.0, 500, True), (0.5, 501, True)])

    def test_neighbouring_stretches_never_repeat_or_lose_a_cue(self):
        starts = [at for step in range(300)
                  for at, guid, _starts in self.heard(step * 0.01, (step + 1) * 0.01)
                  if guid == 500]
        self.assertEqual(starts, [0.0, 1.0, 2.0])

    def test_a_looping_cue_is_not_restarted_each_pass(self):
        self.assertEqual(self.heard(0.0, 3.0), [
            (0.0, 500, True), (0.5, 501, True), (1.0, 500, True), (2.0, 500, True)])

    def test_playback_from_the_middle_resumes_the_loops(self):
        self.assertEqual([cue.guid for cue in self.schedule.restart(0.2)], [])
        self.assertEqual([cue.guid for cue in self.schedule.restart(0.6)], [501])
        self.assertEqual([cue.guid for cue in self.schedule.restart(7.1)], [501])


class SequenceSpeedTest(unittest.TestCase):
    """A sequence's <Speed> is its clock's rate, for its animation
    (rdm_skin.sequence_pose) and so for its sounds."""

    def test_a_quarter_speed_sequence_sounds_four_times_slower(self):
        slow = CFG.replace("<Speed>1.000000</Speed>", "<Speed>0.250000</Speed>")
        found = sequence_sounds.sequence_cues([("door.cfg", slow)], picked_sequence=1000)
        self.assertEqual({cue.speed for cue in found}, {0.25})
        schedule = sequence_sounds.CueSchedule(found, lambda cue: False)
        self.assertEqual([(at, cue.guid) for at, cue, _starts in schedule.between(0.0, 8.0)],
                         [(0.0, 500), (2.0, 501), (4.0, 500), (6.0, 501)])


class FakeSoundSet:
    """Every cue plays a click: one full-scale sample, then silence."""

    def __init__(self, found, guids=(500, 501)):
        self.cues = found
        click = sound_output.Clip.silence(0.05)
        click.samples[0] = click.samples[1] = 20000
        voice = wwise_bank.Voice({"id": 1, "source_id": 1, "stream_type": 0, "plugin": 0})

        class Event:
            def replay(self, start, owner=None):
                return sound_output.EventTimeline([(0.0, voice)], lambda _voice: click, start)

        self.events = {guid: Event() for guid in guids}

    def loops(self, cue):
        return cue.looped


class Picture:
    """A viewer and a sound device on one hand-turned wall clock."""

    def __init__(self, sound_set, latency=2.5):
        self.wall = 100.0
        self.origin, self.speed = 100.0, 1.0
        self.latency = latency
        self.queue = []                  # samples written and not played
        self.heard = []                  # animation seconds at each click
        self.clock = sequence_sounds.PlaybackClock(now=lambda: self.wall)
        self.clock.publish(self.origin, self.speed)
        self.mixer = sound_output.Mixer([])
        self.cues = sequence_sounds.CuePlayer(self.mixer, sound_set, self.clock)
        self.flushes = 0

    def shown(self):
        return (self.wall - self.origin) * self.speed

    def play(self, seconds):
        """The StreamPlayer's loop, with the device playing 10 ms at a time."""
        for _ in range(round(seconds / 0.01)):
            while True:
                queued = len(self.queue) / sound_output.OUTPUT_RATE
                if not self.cues.fits(queued):
                    self.queue, queued = [], 0.0
                    self.flushes += 1
                    self.cues.restart(0.0)
                if queued >= self.latency:
                    break
                self.cues.place(queued, sound_output.BLOCK_FRAMES / sound_output.OUTPUT_RATE)
                self.queue.extend(self.mixer.render(sound_output.BLOCK_FRAMES)[0::2])
            played, self.queue = self.queue[:480], self.queue[480:]
            self.heard += [round(self.shown() + number / sound_output.OUTPUT_RATE * self.speed, 3)
                           for number, sample in enumerate(played) if sample > 10000]
            self.wall += 0.01

    def seek(self, seconds, speed=1.0):
        self.speed = speed
        self.origin = self.wall - seconds / speed
        self.clock.publish(self.origin, self.speed)


class HeardWithThePictureTest(unittest.TestCase):
    """A blow is heard when it is seen, however long the device's queue is."""

    def setUp(self):
        self.blow = [dataclasses.replace(cues()[0], start=0.4)]

    def assertHeardAt(self, heard, expected):
        self.assertEqual(len(heard), len(expected), heard)
        for got, wanted in zip(heard, expected):
            self.assertAlmostEqual(got, wanted, delta=0.002)

    def test_every_pass_is_heard_on_time_behind_a_long_queue(self):
        picture = Picture(FakeSoundSet(self.blow))
        picture.play(5.0)
        self.assertHeardAt(picture.heard, [0.4, 1.4, 2.4, 3.4, 4.4])
        self.assertEqual(picture.flushes, 1)

    def test_a_scrub_is_followed_at_once(self):
        picture = Picture(FakeSoundSet(self.blow))
        picture.play(1.0)
        picture.seek(10.2)
        picture.play(1.5)
        self.assertHeardAt(picture.heard, [0.4, 10.4, 11.4])

    def test_half_speed_playback_halves_the_beat(self):
        picture = Picture(FakeSoundSet(self.blow))
        picture.play(1.0)
        picture.seek(1.0, speed=0.5)
        picture.play(4.0)
        self.assertHeardAt(picture.heard, [0.4, 1.4, 2.4])

    def test_a_slow_drift_of_the_device_is_taken_up(self):
        picture = Picture(FakeSoundSet(self.blow))
        for _ in range(100):                       # 1 ms late every 100 ms
            picture.play(0.1)
            picture.wall += 0.001
        for heard in picture.heard:
            self.assertAlmostEqual(heard % 1.0, 0.4, delta=0.06)
        self.assertEqual(len(picture.heard), 10)

    def test_who_is_at_home_is_silent_until_they_come_out(self):
        picture = Picture(FakeSoundSet([dataclasses.replace(self.blow[0], night="late")]))
        picture.play(1.0)
        picture.clock.publish(picture.origin, 1.0, frozenset({"late"}))
        picture.play(2.0)
        picture.clock.publish(picture.origin, 1.0)
        picture.play(1.0)
        self.assertHeardAt(picture.heard, [0.4, 3.4])

    def test_a_missing_event_stays_silent(self):
        picture = Picture(FakeSoundSet(self.blow, guids=()))
        picture.play(2.0)
        self.assertEqual(picture.heard, [])


class FakeBrowser:
    def __init__(self, texts):
        self.current_cfg_path = "shared/build/top.cfg"
        self.texts = texts
        self.read = []

    def _read_entry(self, path):
        self.read.append(path)
        return self.texts.get(path, "")


class FakeViewer:
    class Model:
        skin_parts = [{"cfg": "shared/build/part.cfg"}, {"cfg": ""},
                      {"skin": 0, "source": "x.rdm"}]

    model = Model()


class PackageTest(unittest.TestCase):
    def test_package_cfgs_keeps_the_cfg_files_top_first(self):
        found = sequence_sounds.package_cfgs(
            FakeBrowser({}), FakeViewer(), "shared/build/top.cfg")
        self.assertEqual(found, ["shared/build/top.cfg", "shared/build/part.cfg"])

    def test_a_117_file_and_its_copy_sound_once(self):
        browser, viewer = FakeBrowser({}), FakeViewer()
        browser.current_cfg_path = "data/build/part.cfg"
        for game, found in (("117", ["data/build/part.cfg"]),
                            ("1800", ["data/build/part.cfg", "shared/build/part.cfg"])):
            browser.app = SimpleNamespace(game=game)
            self.assertEqual(sequence_sounds.package_cfgs(
                browser, viewer, "data/build/part.cfg"), found)

    def test_a_non_cfg_path_contributes_nothing(self):
        viewer = FakeViewer()
        viewer.model = None
        browser = FakeBrowser({})
        browser.current_cfg_path = ""
        self.assertEqual(sequence_sounds.package_cfgs(browser, viewer, "a.rdm"), [])

    def test_package_loader_reads_the_cfgs_and_resolves(self):
        class Library:
            def __init__(self):
                self.asked = []

            def sound_set(self, texts, picked, actors=()):
                self.asked.append((texts, picked))
                return "SET"

        library = Library()
        browser = FakeBrowser({"shared/build/top.cfg": "TOP",
                               "shared/build/part.cfg": "PART"})
        loader = sequence_sounds.package_loader(
            browser, ["shared/build/top.cfg", "shared/build/part.cfg"], library, 1000)
        self.assertEqual(loader(), "SET")
        self.assertEqual(library.asked, [([("shared/build/top.cfg", "TOP"),
                                           ("shared/build/part.cfg", "PART")], 1000)])


if __name__ == "__main__":
    unittest.main()
