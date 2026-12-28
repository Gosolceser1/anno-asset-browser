"""Who of a building's people stays out at night (app/night_people.py)."""
import os
import sys
import types
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import actor_effects  # noqa: E402
import day_fade  # noqa: E402
import daytime  # noqa: E402
import feedback_actors  # noqa: E402
import mesh_viewer  # noqa: E402
import night_people  # noqa: E402
import package_glb  # noqa: E402
from tests.test_actor_effects import placed, smoke, walker  # noqa: E402

NUMBERS = night_people.Numbers(37, 1.7)
PROPERTIES = """<FeedbackController><NightBehavior>HideRand</NightBehavior></FeedbackController>
<Performers><NightBehavior>AlwaysShow</NightBehavior></Performers>
<DayNightReaction><UnitNightBehavior>Default</UnitNightBehavior></DayNightReaction>
<FeedbackSessionDescription><NightPopulationFactorPersons>0.2</NightPopulationFactorPersons>
<NightPopulationFactorPersonsLocalFeedack>0.4</NightPopulationFactorPersonsLocalFeedack>
</FeedbackSessionDescription>"""
HOUSE, PARK, PIER, PARK_TWIN, WORKER, GULL, BAT, LAMP = range(1, 9)


def controller(behavior):
    return ("<FeedbackController><NightBehavior>" + behavior
            + "</NightBehavior></FeedbackController>")


def own(behavior):
    return f"<DayNightReaction><UnitNightBehavior>{behavior}</UnitNightBehavior></DayNightReaction>"


def table(game):
    found = night_people.Table(game)
    for guid, template, base, block in (
            (HOUSE, "House", None, "<Item><NightBehavior>HideAll</NightBehavior></Item>"),
            (PARK, "Ornament", None, ""), (PIER, "House", None, controller("HideNone")),
            (PARK_TWIN, "", PARK, ""), (WORKER, "Person", None, ""),
            (GULL, "Bird", None, own("OnlyShowAtDay")),
            (BAT, "Bird", None, own("OnlyShowAtNight")), (LAMP, "Bird", None, own("AlwaysShow"))):
        found.add(guid, template, base, block)
    found.add_templates([("House", ""), ("Ornament", controller("HideAll")), ("Person", ""),
                         ("Bird", "")], PROPERTIES)
    return found


class RuleTest(unittest.TestCase):
    """The same questions to both games: each has its own share that stays out."""

    STAY = {"117": 15, "1800": 8}       # of the 37 lots, those below 0.4 and 0.2

    def setUp(self):
        patch = mock.patch.object(night_people, "constants", return_value=NUMBERS)
        patch.start()
        self.addCleanup(patch.stop)

    def out(self, game, owner, unit, day):
        nights = [table(game).night(owner, unit, lot) for lot in range(NUMBERS.parts)]
        return sum(night is None or night.out(day) for night in nights)

    def test_some_stay_out_where_the_building_says_nothing(self):
        for game, stay in self.STAY.items():
            with self.subTest(game=game):
                self.assertEqual(self.out(game, HOUSE, WORKER, 0.0), stay)
                self.assertEqual(self.out(game, None, WORKER, 0.0), stay)
                self.assertEqual(self.out(game, HOUSE, WORKER, 1.0), NUMBERS.parts)
                between = self.out(game, HOUSE, WORKER, 0.5)
                self.assertTrue(stay < between < NUMBERS.parts)

    def test_everybody_leaves_a_park_and_nobody_a_pier(self):
        for game in self.STAY:
            with self.subTest(game=game):
                self.assertEqual(self.out(game, PARK, WORKER, 0.0), 0)
                self.assertEqual(self.out(game, PARK_TWIN, WORKER, 0.0), 0)     # inherited
                # The day counts double there: all are back when half of it has come.
                self.assertEqual(self.out(game, PARK, WORKER, 0.5), NUMBERS.parts)
                self.assertEqual(self.out(game, PIER, WORKER, 0.0), NUMBERS.parts)

    def test_an_actor_with_a_setting_of_its_own_does_not_ask_the_building(self):
        for game in self.STAY:
            with self.subTest(game=game):
                self.assertEqual(self.out(game, PIER, GULL, 0.0), 0)
                self.assertEqual(self.out(game, PIER, GULL, 1.0), NUMBERS.parts)
                self.assertEqual(self.out(game, PARK, BAT, 0.0), NUMBERS.parts)
                self.assertEqual(self.out(game, PARK, BAT, 1.0), 0)
                self.assertEqual(self.out(game, PARK, LAMP, 0.0), NUMBERS.parts)

    def test_without_the_numbers_all_stay_out(self):
        with mock.patch.object(night_people, "constants", return_value=None):
            self.assertIsNone(table("117").night(PARK, WORKER, 5))


class DayShareTest(unittest.TestCase):
    def test_it_grows_with_the_sunrise_and_falls_with_the_sunset(self):
        hours = (6.0, 8.0, 18.0, 21.0, 6.0, 15.0)
        shares = [daytime.day_share(hour, hours) for hour in (0, 5.68, 6, 7, 8, 13, 18, 19.5, 21)]
        self.assertEqual(shares, [0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 0.5, 0.0])


class ShownTest(unittest.TestCase):
    NIGHT = night_people.Night(0.3, False, 1.7)

    def setUp(self):
        self.now = 100.0
        for patch in (mock.patch.object(day_fade, "clock", lambda: self.now),
                      mock.patch.object(day_fade, "_drawn_until", 0.0)):
            patch.start()
            self.addCleanup(patch.stop)

    def test_a_person_fades_away_in_the_evening(self):
        people = night_people.People([None, self.NIGHT])
        self.assertEqual(people.out(1.0), {self.NIGHT: 1.0})
        self.now += 1.0
        self.assertEqual(people.out(0.0), {self.NIGHT: 1.0})
        self.now += 0.85
        self.assertAlmostEqual(people.out(0.0)[self.NIGHT], 0.5)
        self.assertTrue(day_fade.busy())
        self.now += 5.0
        self.assertEqual(people.out(0.0), {self.NIGHT: 0.0})

    def test_who_has_faded_away_is_not_heard_either(self):
        early, late = (night_people.Night(above, False, 1.7) for above in (0.6, 0.1))
        people = night_people.People([early, late, None])
        with mock.patch.object(day_fade, "clock", side_effect=[0.0, 0.0, 1.0, 1.0, 3.0, 3.0]):
            for day, gone in ((1.0, set()), (0.4, set()), (0.4, {early})):
                people.out(day)
                self.assertEqual(people.gone(), gone)

    def test_the_user_is_told(self):
        people = night_people.People([None, self.NIGHT, self.NIGHT])
        self.assertEqual(people.note(1.0), "")
        self.assertIn("most people", people.note(0.0))
        self.assertIn("all people", night_people.People([self.NIGHT]).note(0.0))
        self.assertIn("some people", night_people.People([None, self.NIGHT]).note(0.0))
        self.assertEqual(night_people.People([]).note(0.0), "")

    def test_a_package_tells_the_viewer(self):
        entry = feedback_actors.ActorPlayback(1000, None, None, None, self.NIGHT)
        extras = package_glb.actor_node_extras(entry)
        self.assertEqual(night_people.of_extras(extras), self.NIGHT)
        self.assertIsNone(night_people.of_extras(
            package_glb.actor_node_extras(feedback_actors.ActorPlayback(1000))))

    def test_who_is_at_home_is_not_asked_where_he_walks(self):
        timeline = mock.Mock()
        timeline.moment.return_value = (0.5, None)
        self.assertEqual(mesh_viewer._whereabouts(timeline, 1.0, 0.0), (0.0, [0.0] * 16))
        timeline.moment.assert_not_called()
        self.assertEqual(mesh_viewer._whereabouts(timeline, 1.0, 0.5), (0.25, None))
        self.assertEqual(mesh_viewer._whereabouts(None, 1.0, 1.0), (1.0, None))

    def test_a_lamp_goes_home_with_its_bearer(self):
        actor = placed()._replace(playback=feedback_actors.ActorPlayback(
            None, walker(), None, None, self.NIGHT))
        record, = actor_effects.collect(actor, smoke)
        lamp = types.SimpleNamespace(record=record)

        def opacity(**context):
            seen = actor_effects.seen_at(lamp, 3.0, context=context)
            return seen and seen.opacity
        self.assertEqual((opacity(), opacity(day=1.0), opacity(day=0.0)), (1.0, 1.0, 1.0))
        self.now += 0.85
        self.assertAlmostEqual(opacity(day=0.0), 0.5)
        self.now += 0.86
        self.assertIsNone(opacity(day=0.0))


if __name__ == "__main__":
    unittest.main()
