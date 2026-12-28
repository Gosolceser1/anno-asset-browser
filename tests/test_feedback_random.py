"""The feedback generator of both games: seeding, draws, one per session."""
import sys
import unittest
from collections import Counter
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import feedback_constants_117  # noqa: E402
import feedback_constants_1800  # noqa: E402
import feedback_random  # noqa: E402
import feedback_random_117  # noqa: E402
import feedback_random_1800  # noqa: E402
import feedback_sources_117  # noqa: E402
import feedback_sources_1800  # noqa: E402


def read(module):
    try:
        return module.constants()
    except Exception:  # noqa: BLE001 - no game on this machine
        return None


C117, C1800 = read(feedback_constants_117), read(feedback_constants_1800)
needs_117 = unittest.skipUnless(C117, "needs the installed Anno117.exe")
needs_1800 = unittest.skipUnless(C1800, "needs the installed Anno1800.exe")


class Listed:
    """A generator that gives listed numbers."""

    def __init__(self, *numbers):
        self.numbers = list(numbers)

    def getrandbits(self, _bits):
        return self.numbers.pop(0)


@needs_117
@needs_1800
class SeedingTest(unittest.TestCase):
    def test_it_is_the_standard_mersenne_twister(self):
        # The C++ standard gives the 10000th number of the default seed 5489.
        for constants in (C117, C1800):
            source = feedback_random.twister(5489, constants)
            for _number in range(9999):
                source.getrandbits(32)
            self.assertEqual(source.getrandbits(32), 4123659995)


@needs_1800
class Dice1800Test(unittest.TestCase):
    def dice(self, *numbers):
        return feedback_random_1800.Dice(Listed(*numbers), C1800)

    def test_a_whole_number_is_the_remainder(self):
        self.assertEqual(self.dice(205).below(100), 5)

    def test_the_last_incomplete_round_is_drawn_again(self):
        self.assertEqual(self.dice(2 ** 32 - 1, 7).below(100), 7)
        self.assertEqual(self.dice(2 ** 32 - 1).below(2), 1)

    def test_one_outcome_draws_nothing(self):
        self.assertEqual(self.dice().below(1), 0)

    def test_a_share(self):
        self.assertEqual(self.dice(2 ** 31).share(), 0.5)
        self.assertEqual(self.dice(2 ** 32 - 1).share(), 1.0)


@needs_117
class Dice117Test(unittest.TestCase):
    def dice(self, *numbers):
        return feedback_random_117.Dice(Listed(*numbers), C117)

    def test_a_whole_number_is_the_upper_half_of_the_product(self):
        self.assertEqual(self.dice(2 ** 31 + 1).below(100), 50)

    def test_a_short_lower_half_is_drawn_again(self):
        self.assertEqual(self.dice(0, 2 ** 31 + 1).below(100), 50)

    def test_one_outcome_draws_but_is_no_chance(self):
        dice = self.dice(123)
        self.assertEqual((dice.below(1), dice.count, dice.source.numbers), (0, 0, []))

    def test_a_share_keeps_24_bits(self):
        self.assertEqual(self.dice(2 ** 32 - 1).share(), 1.0 - 2.0 ** -24)

    def test_weights_decide_how_often(self):
        dice = feedback_random_117.Dice(feedback_random.twister(1, C117), C117)
        drawn = Counter(dice.weighted([10, 30, 60]) for _draw in range(6000))
        for position, share in enumerate((0.1, 0.3, 0.6)):
            self.assertAlmostEqual(drawn[position] / 6000, share, delta=0.03)

    def test_weights_of_nothing_choose_nothing(self):
        self.assertIsNone(self.dice(5 << 20).weighted([0.0, 0.0]))


@needs_1800
class SessionTest(unittest.TestCase):
    @staticmethod
    def drawn(session, key, count=3):
        with session.source(key) as source:
            return [source.getrandbits(32) for _draw in range(count)]

    def test_objects_draw_in_turn_and_keep_their_numbers(self):
        session = feedback_random.Session(C1800, seed=5)
        whole = feedback_random.twister(5, C1800)
        first, second = self.drawn(session, "a"), self.drawn(session, "b")
        self.assertEqual(first + second, [whole.getrandbits(32) for _draw in range(6)])
        self.assertEqual(self.drawn(session, "a"), first)
        self.assertEqual(self.drawn(session, "b"), second)

    def test_a_game_has_one_session_per_run(self):
        browser = SimpleNamespace()
        first = feedback_random.session(browser, "1800", C1800)
        self.assertIs(feedback_random.session(browser, "1800", C1800), first)
        self.assertIsNot(feedback_random.session(browser, "117", C1800), first)

    def first_numbers(self, module, constants, reader, **stubs):
        """What a plan of one object draws first, in two states."""
        def planned(_document, _state, _sources, _constants, source, *_args, **_options):
            return source.getrandbits(32)

        spawn = getattr(module, module.__name__.replace("sources", "spawn"))
        browser = SimpleNamespace(_feedback_states=mock.Mock(), _cfg_guids=mock.Mock())
        with (mock.patch.object(spawn, "plan", planned),
              mock.patch.object(spawn, "needs_floor", return_value=False),
              mock.patch.object(reader, "constants", return_value=constants),
              mock.patch.object(feedback_sources_1800, "sources"),
              mock.patch.multiple(module, **stubs)):
            return [module.plan(browser, None, state, "data/a/x.cfg", {}) for state in (1, 5)]

    def test_another_state_keeps_the_people_1800(self):
        first, second = self.first_numbers(
            feedback_sources_1800, C1800, feedback_constants_1800,
            _movement=mock.Mock())
        self.assertEqual(first, second)

    @needs_117
    def test_another_state_keeps_the_people_117(self):
        first, second = self.first_numbers(
            feedback_sources_117, C117, feedback_constants_117,
            _events=mock.Mock(return_value={1: 1}))
        self.assertEqual(first, second)


if __name__ == "__main__":
    unittest.main()
