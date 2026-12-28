"""Feedback actors sound like what they are doing, not like their CFG's default."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import actor_sounds  # noqa: E402
import sequence_sounds  # noqa: E402

HAMMER, CART = 239298, 700


def sequence(ident, length_ms, sounds, speed=1.0, looped_sequence=1):
    elements = "".join(
        f"<TrackElement><Type>3</Type><StartTime>{start}</StartTime><EndTime>{length_ms}</EndTime>"
        f"<GUID>{guid}</GUID><Looped>{looped}</Looped></TrackElement>"
        for guid, start, looped in sounds)
    return (f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{ident}</SequenceID>"
            f"<Looped>{looped_sequence}</Looped><Speed>{speed}</Speed><Track><TrackID>1</TrackID>"
            f"<TrackElement><Type>2</Type><StartTime>0</StartTime>"
            f"<EndTime>{length_ms}</EndTime></TrackElement>{elements}</Track></Config>")


WORKER = ("<Sequences>" + sequence(1000, 1000, ()) + sequence(2000, 1000, [(CART, 0, 1)])
          + sequence(3000, 2000, [(HAMMER, 500, 0)])
          + sequence(4000, 2000, [(HAMMER, 500, 0)], looped_sequence=0) + "</Sequences>")


def step(at, duration, sequence_id, visible=True):
    return {"at": at, "duration": duration, "sequence": sequence_id, "visible": visible}


def cues(*steps):
    return actor_sounds.actor_cues([("worker.cfg", list(steps))], {"worker.cfg": WORKER})


class ActorCuesTest(unittest.TestCase):
    def test_a_walking_worker_does_not_hammer(self):
        self.assertEqual(cues(step(0.0, 10.0, 1000)), [])

    def test_each_blow_falls_in_its_own_step(self):
        found = cues(step(0.0, 10.0, 1000), step(10.0, 5.0, 3000))
        self.assertEqual([(cue.guid, cue.start) for cue in found],
                         [(HAMMER, 10.5), (HAMMER, 12.5), (HAMMER, 14.5)])
        self.assertEqual({cue.length for cue in found}, {15.0})

    def test_a_hidden_worker_is_silent(self):
        self.assertEqual(cues(step(0.0, 5.0, 3000, visible=False)), [])

    def test_a_worker_who_waits_goes_on_hammering(self):
        # A wait plays no sequence: the arm keeps swinging, so it is heard.
        found = cues(step(0.0, 2.0, 3000), step(2.0, 2.0, -1), step(4.0, 1.0, 1000))
        self.assertEqual([cue.start for cue in found], [0.5, 2.5])

    def test_a_sequence_that_plays_once_sounds_once(self):
        self.assertEqual([cue.start for cue in cues(step(0.0, 10.0, 4000))], [0.5])

    def test_a_looped_sound_stops_with_its_step(self):
        schedule = sequence_sounds.CueSchedule(
            cues(step(0.0, 1.0, 1000), step(1.0, 1.0, 2000), step(2.0, 1.0, 1000)),
            lambda cue: cue.looped)
        self.assertEqual([(at, starts) for at, _cue, starts in schedule.between(0.0, 4.5)],
                         [(1.0, True), (2.0, False), (4.0, True)])


class PackageCuesTest(unittest.TestCase):
    def test_the_body_and_the_tool_are_one_actor(self):
        class Model:
            skin_parts = [{"cfg": "worker.cfg", "steps": [step(0.0, 2.0, 3000)]},
                          {"cfg": "worker.cfg", "steps": [step(0.0, 2.0, 3000)]},
                          {"cfg": "door.cfg", "steps": ()}]
            rigid_actors = [{"cfg": "cart.cfg", "steps": [step(0.0, 2.0, 2000)]}]

        self.assertEqual([actor.cfg for actor in actor_sounds.package_actors(Model())],
                         ["worker.cfg", "cart.cfg"])

    def test_two_people_who_go_home_at_other_times_are_two(self):
        work = [step(0.0, 2.0, 3000)]

        class Model:
            skin_parts = [{"cfg": "worker.cfg", "steps": work, "night": "early"},
                          {"cfg": "worker.cfg", "steps": work, "night": "late"}]

        found = actor_sounds.actor_cues(actor_sounds.package_actors(Model()),
                                        {"worker.cfg": WORKER})
        self.assertEqual([cue.night for cue in found], ["early", "late"])

    def test_actors_do_not_also_play_their_default(self):
        texts = [("top.cfg", ""), ("worker.cfg", WORKER)]
        self.assertTrue(sequence_sounds.sequence_cues(texts))      # the old hammering
        actors = [("worker.cfg", [step(0.0, 10.0, 1000)])]
        self.assertEqual(sequence_sounds.package_cues(texts, actors=actors), [])

    def test_assets_of_a_scene_keep_separate_cue_numbers(self):
        import sound_common
        one = sound_common.SoundSet(cues=cues(step(0.0, 2.0, 3000)))
        merged = sequence_sounds.scene_sound_set([("a.cfg", one), ("b.cfg", one)])
        self.assertEqual([cue.index for cue in merged.cues], [0, 1])


if __name__ == "__main__":
    unittest.main()
