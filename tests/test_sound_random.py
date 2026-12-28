"""The sound engine's random picks: the common rules on made-up numbers, and
each game's own numbers read from its installed program."""
import array
import collections
import os
import struct
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
import engine_runtime  # noqa: E402
import sound_common  # noqa: E402
import sound_output  # noqa: E402
import sound_random  # noqa: E402
import sound_random_117  # noqa: E402
import sound_random_1800  # noqa: E402
import wwise_bank  # noqa: E402

NUMBERS = dict(factor=6364136223846793005, step=1, shift=33, scale=1.0 / 2 ** 31,
               percent_scale=100.0 / 2 ** 31, half=0.5, plain_weight=50000,
               trigger_minimum=0.001)


def session(seed=7, skips_missing=True, picks_ahead=False):
    return sound_random.Session(
        sound_random.Numbers(skips_missing=skips_missing, picks_ahead=picks_ahead,
                             **NUMBERS), seed)


def container(items, weights=None, **changes):
    node = {"id": 5, "props": {}, "ranged": {}, "loop": 1, "loop_mod": (0, 0),
            "transition": 0.0, "transition_mod": (0.0, 0.0), "transition_mode": 0,
            "avoid_repeat": 0, "random_mode": 0, "mode": 0, "flags": 16 | 2,
            "continuous": False}
    node.update(changes)
    return wwise_bank.Sequence(node, list(zip(weights or [50000] * len(items), items)))


def run(engine, sequence, most=1000, owner=None):
    play, played = engine.play(sequence, owner), []
    while not play.done and len(played) < most:
        item = play.next()
        if item is not None:
            played.append(item)
    return played


def steps(engine, sequence, count, owner=None):
    return [run(engine, sequence, owner=owner)[0] for _ in range(count)]


class DiceTest(unittest.TestCase):
    def test_the_first_numbers_follow_the_formula(self):
        dice = session(seed=1).dice
        state = (NUMBERS["factor"] + 1) % 2 ** 64
        self.assertEqual(dice.number(), state >> 33)
        self.assertEqual(dice.number(), (state * NUMBERS["factor"] + 1) % 2 ** 64 >> 33)

    def test_an_empty_range_draws_nothing(self):
        dice = session().dice
        before = dice.state
        self.assertEqual((dice.between(2.5, 2.5), dice.whole(3, 3)), (2.5, 3))
        self.assertEqual(dice.state, before)

    def test_whole_numbers_reach_both_ends(self):
        dice = session().dice
        self.assertEqual({dice.whole(-2, 1) for _ in range(500)}, {-2, -1, 0, 1})

    def test_never_and_always(self):
        dice = session().dice
        self.assertFalse(any(dice.happens(0.0) for _ in range(100)))
        self.assertTrue(all(dice.happens(100.0) for _ in range(100)))


class StepContainerTest(unittest.TestCase):
    """A container that plays one child each time it is started."""

    def test_it_remembers_its_last_picks_between_plays(self):
        engine, sequence = session(), container("abcd", avoid_repeat=2)
        picks = steps(engine, sequence, 400)
        self.assertTrue(all(len(set(picks[i:i + 3])) == 3 for i in range(398)))

    def test_a_shuffle_plays_all_before_one_comes_again(self):
        engine, sequence = session(), container("abcde", avoid_repeat=1, random_mode=1)
        picks = steps(engine, sequence, 500)
        for at in range(0, 500, 5):
            self.assertEqual(sorted(picks[at:at + 5]), list("abcde"))
        self.assertTrue(all(a != b for a, b in zip(picks, picks[1:])))

    def test_weights_count_only_when_they_are_not_all_plain(self):
        share = collections.Counter(steps(session(), container("ab", [75000, 25000]), 4000))
        self.assertTrue(2850 < share["a"] < 3150, share)
        share = collections.Counter(steps(session(), container("ab"), 4000))
        self.assertTrue(1850 < share["a"] < 2150, share)

    def test_an_object_has_its_own_memory_unless_it_is_global(self):
        order = container("abc", mode=1, flags=2)
        engine = session()
        self.assertEqual(steps(engine, order, 4, "one"), list("abca"))
        self.assertEqual(steps(engine, order, 2, "two"), list("ab"))
        shared = container("abc", mode=1, flags=2 | 16, id=6)
        self.assertEqual(steps(engine, shared, 2, "one") + steps(engine, shared, 2, "two"),
                         list("abca"))

    def test_a_child_that_cannot_play_is_passed_over(self):
        for changes in ({"mode": 1}, {}, {"random_mode": 1}):
            picks = steps(session(), container(["a", None, "c"], **changes), 30)
            self.assertEqual(set(picks), {"a", "c"})


class ContinuousContainerTest(unittest.TestCase):
    """A container that plays on by itself."""

    def test_a_shuffle_plays_each_child_once_per_pass(self):
        sequence = container("abcd", continuous=True, random_mode=1, loop=3)
        picks = run(session(), sequence)
        self.assertEqual(len(picks), 12)
        for at in (0, 4, 8):
            self.assertEqual(sorted(picks[at:at + 4]), list("abcd"))

    def test_a_plain_random_pass_lasts_until_each_child_has_played(self):
        for seed in range(30):
            picks = run(session(seed), container("abcd", continuous=True, avoid_repeat=1))
            self.assertEqual(set(picks), set("abcd"))
            self.assertEqual(picks.count(picks[-1]), 1)

    def test_the_loop_count_varies_and_is_at_least_one(self):
        lengths = {len(run(session(seed), container("ab", continuous=True, mode=1, loop=1,
                                                    loop_mod=(-2, 1))))
                   for seed in range(60)}
        self.assertEqual(lengths, {2, 4})

    def test_a_sequence_can_turn_back(self):
        sequence = container("abc", continuous=True, mode=1, flags=16 | 2 | 4, loop=2)
        self.assertEqual("".join(run(session(), sequence)), "abcbabcba")

    def test_a_sequence_without_reset_goes_on_where_it_stopped(self):
        engine = session()
        sequence = container("abcd", continuous=True, mode=1, flags=16)
        play = engine.play(sequence)
        self.assertEqual([play.next(), play.next()], ["a", "b"])
        self.assertEqual("".join(run(engine, sequence)), "cd")
        self.assertEqual("".join(run(engine, sequence)), "abcd")

    def test_endless_and_single(self):
        self.assertEqual(len(run(session(), container("ab", continuous=True, loop=0), 50)), 50)
        self.assertEqual(run(session(), container("a", continuous=True, loop=3)), ["a"] * 3)
        self.assertEqual(run(session(), container("", continuous=True)), [])

    def test_where_a_kept_sequence_goes_on_after_turning_back_depends_on_the_game(self):
        for picks_ahead, second in ((True, "bcba"), (False, "abcba")):
            engine = session(picks_ahead=picks_ahead)
            sequence = container("abc", continuous=True, mode=1, flags=16 | 4)
            self.assertEqual("".join(run(engine, sequence)), "abcba")
            self.assertEqual("".join(run(engine, sequence)), second)

    def test_a_kept_sequence_goes_on_behind_a_missing_last_child(self):
        engine = session(skips_missing=True)
        sequence = container(["a", "b", None], continuous=True, mode=1, flags=16)
        self.assertEqual([run(engine, sequence) for _ in range(3)], [["a", "b"], ["b"], ["b"]])

    def test_a_missing_child_ends_it_only_in_the_game_that_says_so(self):
        sequence = container(["a", None, "c"], continuous=True, mode=1)
        self.assertEqual(run(session(skips_missing=True), sequence), ["a", "c"])
        self.assertEqual(run(session(skips_missing=False), sequence), ["a"])


def voice(sound_id=1, **extra):
    return wwise_bank.Voice({"id": sound_id, "source_id": sound_id, "stream_type": 0,
                             "plugin": 0}, **extra)


def clip(seconds=0.1):
    frames = int(seconds * sound_output.OUTPUT_RATE)
    return sound_output.Clip(frames, array.array("h", bytes(4 * frames)))


def starts(engine, node, until=100.0, seconds=0.1):
    timeline = sound_output.EventTimeline([(0.0, node)], lambda _v: clip(seconds),
                                          session=engine)
    return [p.start for p in timeline.pull(until)], timeline


class TimelineDrawTest(unittest.TestCase):
    def test_each_node_draws_its_own_range(self):
        engine, wide = session(), voice(volume_ranges=[(-3.0, 3.0), (-3.0, 3.0)])
        levels = []
        for _ in range(3000):
            timeline = sound_output.EventTimeline([(0.0, wide)], lambda _v: clip(),
                                                  session=engine)
            levels.append(timeline.tracks[0].gain)
        near = sum(10 ** (-1 / 20) < level < 10 ** (1 / 20) for level in levels)
        # Two draws of width 6 fall within 1 dB of the middle 30.6 % of the
        # time; one draw over the summed range would do so 16.7 %.
        self.assertTrue(0.27 < near / 3000 < 0.34, near / 3000)

    def test_containers_layers_and_actions_wait_their_drawn_delay(self):
        engine = session()
        late = [starts(engine, node)[0][0] for node in (
            container([voice()], props={"initial_delay": 2.0},
                      ranged={"initial_delay": (0.0, 3.0)}),
            wwise_bank.Layer([voice()], 2.0, (0.0, 3.0)),
            voice(delay=2.0, delay_range=(0.0, 3.0)),
            wwise_bank.Late([voice()], 2000, 5000)) for _ in range(20)]
        self.assertTrue(all(2.0 <= at <= 5.0 for at in late))
        self.assertGreater(len(set(late)), 40)

    def test_a_trigger_rate_keeps_the_earlier_child_sounding(self):
        inner = container([voice(1), voice(1)], continuous=True, mode=1, id=8)
        outer = container([inner, voice(2)], continuous=True, mode=1, transition=300.0,
                          transition_mode=sound_output.TRANSITION_TRIGGER_RATE)
        found, timeline = starts(session(), outer, seconds=0.5)
        self.assertEqual([round(at, 3) for at in found], [0.0, 0.3, 0.5])
        self.assertEqual(round(timeline.end(), 3), 1.0)

    def test_a_container_ends_with_its_last_child(self):
        sequence = container([voice(1), voice(2)], continuous=True, mode=1, transition=5000.0,
                             transition_mode=sound_output.TRANSITION_DELAY)
        found, timeline = starts(session(), sequence, until=6.0)
        self.assertEqual([round(at, 3) for at in found], [0.0, 5.1])
        self.assertEqual(round(timeline.end(), 3), 5.2)

    def test_what_was_made_ahead_is_what_plays(self):
        items = [(0.0, container([voice(n) for n in range(1, 9)]))]
        asked = []

        def clip_for(node):
            asked.append(node.sound_id)
            return clip()

        event = sound_common.PreparedEvent(
            guid=1, name="x", event=2, looping=False, items=items, clips={},
            clip_for=clip_for, session=session())
        for _ in range(20):
            made = event.pick()
            opening = [node.sound_id for node in made.opening(0.05)]
            made.make_ahead(0.05)
            event.keep(made)
            asked.clear()
            placed = event.timeline(3.0).pull(4.0)
            self.assertEqual([p.start for p in placed], [3.0])
            self.assertEqual(asked, [])                # nothing left to decode
            self.assertEqual(len(opening), 1)

    def test_a_tree_without_choices_needs_no_engine(self):
        plain = [(0.0, wwise_bank.Layer([voice(), voice(delay=1.0)]))]
        self.assertFalse(wwise_bank.draws(plain))
        self.assertEqual(len(sound_output.EventTimeline(plain, lambda _v: clip()).pull(2.0)), 2)
        for node in (container([voice()]), wwise_bank.Chance([voice()], 50.0),
                     wwise_bank.Late([voice()], 0, 5), voice(pitch_ranges=[(0.0, 1.0)]),
                     wwise_bank.Layer([voice(delay_range=(0.0, 1.0))])):
            self.assertTrue(wwise_bank.draws([(0.0, node)]))


class ReplayTest(unittest.TestCase):
    """A sound that comes again: picked ahead, in order, for each object."""

    def _event(self, items, clip_for=None):
        return sound_common.PreparedEvent(
            guid=1, name="x", event=2, looping=False, items=[(0.0, items)], clips={},
            clip_for=clip_for or (lambda v: clip(v.sound_id / 100.0)), session=session())

    def _heard(self, event, owner=None):
        placed, = event.replay(2.0, owner).pull(3.0)
        self.assertEqual(placed.start, 2.0)
        return round(placed.clip.seconds * 100.0)

    def test_no_pick_is_lost_or_out_of_order(self):
        event = self._event(container([voice(n) for n in (10, 20, 30, 40)], mode=1))
        self.assertEqual([self._heard(event) for _ in range(9)],
                         [10, 20, 30, 40, 10, 20, 30, 40, 10])

    def test_each_object_goes_on_by_itself(self):
        event = self._event(container([voice(n) for n in (10, 20, 30, 40)], mode=1, flags=2))
        sound_common.warm_events([(event, "a"), (event, "b")], 0.05)
        heard = [(self._heard(event, "a"), self._heard(event, "b")) for _ in range(4)]
        self.assertEqual(heard, [(10, 10), (20, 20), (30, 30), (40, 40)])

    def test_a_media_that_is_not_ready_delays_the_sound_or_skips_a_step(self):
        ready = []
        event = self._event(voice(), lambda _v: clip() if ready else sound_output.PENDING)
        ambient, step = event.timeline(0.0), event.timeline(0.0).on_time()
        self.assertEqual(ambient.pull(0.05) + step.pull(0.05), [])
        ready.append(True)
        self.assertEqual([p.start for p in ambient.pull(0.1)], [0.05])
        self.assertEqual(step.pull(0.1), [])

    def test_a_later_sound_is_asked_for_before_it_starts(self):
        asked = []

        def clip_for(node):
            asked.append(node.sound_id)
            return clip()

        event = self._event(container([voice(1), voice(2)], continuous=True, mode=1,
                                      transition=5000.0,
                                      transition_mode=sound_output.TRANSITION_DELAY), clip_for)
        play = event.timeline(0.0)
        self.assertEqual([p.start for p in play.pull(1.0)], [0.0])
        self.assertEqual(asked, [1])
        self.assertEqual(play.pull(3.0), [])
        self.assertEqual(asked, [1, 2])
        self.assertEqual([round(p.start, 3) for p in play.pull(6.0)], [5.1])


class NodeGainTest(unittest.TestCase):
    def test_117_adds_the_make_up_gain_and_the_output_bus_volume(self):
        node = {"id": 1, "parent": 0, "ranged": {},
                "props": {prop: struct.unpack("<I", struct.pack("<f", value))[0]
                          for prop, value in ((0x00, -3.0), (0x05, 9.0), (0x0D, -2.0))}}
        wwise_bank._name_props(node, wwise_bank.BANK_V172)
        self.assertEqual(wwise_bank._inherited_volume({}, node), (4.0, []))


class GameNumbersTest(unittest.TestCase):
    """Each game's numbers come from its own program, instruction checked."""

    def _check(self, module):
        reader = engine_runtime.open_reader(
            module.GAME, engine_runtime.installed_root(module.GAME))
        if reader.executable is None:
            self.skipTest(f"Anno {module.GAME} is not installed")
        found = module.numbers(reader)
        self.assertIsNotNone(found)
        self.assertAlmostEqual(found.scale * 2 ** 31, 1.0, places=6)
        self.assertAlmostEqual(found.percent_scale, found.scale * 100.0)
        self.assertEqual(64 - found.shift, 31)
        self.assertGreater(found.trigger_minimum, 0.0)

    def test_anno_1800(self):
        self._check(sound_random_1800)

    def test_anno_117(self):
        self._check(sound_random_117)

    def test_a_changed_program_gives_no_numbers(self):
        for module in (sound_random_1800, sound_random_117):
            reader = engine_runtime.open_reader(module.GAME, os.path.dirname(__file__))
            self.assertIsNone(module.numbers(reader))


class RangeDecodingTest(unittest.TestCase):
    def test_whole_and_real_ranges_are_told_apart_per_version(self):
        node = {"props": {}, "ranged": {0x0F: struct.pack("<ii", -5, 300),
                                        0x00: struct.pack("<ff", -2.0, 1.5)}}
        wwise_bank._name_props(node, wwise_bank.BANK_V135)
        self.assertEqual(node["ranged"], {"delay_ms": (-5, 300), "volume": (-2.0, 1.5)})
        node = {"props": {}, "ranged": {0x3A: struct.pack("<ii", 0, 1000)}}
        wwise_bank._name_props(node, wwise_bank.BANK_V172)
        self.assertEqual(node["ranged"], {"delay_ms": (0, 1000)})


if __name__ == "__main__":
    unittest.main()
