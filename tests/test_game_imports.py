"""One game's module does not import the other game's (AGENTS.md section 6).

A module named after a game holds that game's rules, so editing it must not
change the other game. The crossings below existed when this guard was added
(2026-12-22). None may be added; one that is resolved must leave the list.
"""
import ast
import os
import unittest

APP = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "app")
GAMES = ("117", "1800")

# importing module -> the other game's module; what both use belongs in a
# neutral module instead.
KNOWN_CROSSINGS = {
    ("building_floor_1800", "building_floor_117"),
    ("feedback_compile_117", "feedback_compile_1800"),
    ("feedback_sources_117", "feedback_sources_1800"),
    ("feedback_spawn_117", "feedback_spawn_1800"),
    ("plant_wind_1800", "plant_wind_117"),
    ("water_gradients_1800", "water_ripples_117"),
    ("water_reflections_117", "water_reflections_1800"),
}


def game_of(module):
    """The one game *module* is named after, or None for a shared module."""
    named = [game for game in GAMES if game in module.split("_")]
    return named[0] if len(named) == 1 else None


def imported(source):
    """Every module name *source* imports, also inside functions."""
    names = set()
    for node in ast.walk(ast.parse(source)):
        if isinstance(node, ast.Import):
            names.update(alias.name.split(".")[0] for alias in node.names)
        elif isinstance(node, ast.ImportFrom) and node.module:
            names.add(node.module.split(".")[0])
    return names


def crossings(sources):
    """``{(module, other game's module)}`` of ``{module: source text}``."""
    return {(module, name) for module, source in sources.items() if game_of(module)
            for name in imported(source) if game_of(name) not in (None, game_of(module))}


def app_sources():
    found = {}
    for name in os.listdir(APP):
        if name.endswith(".py"):
            with open(os.path.join(APP, name), encoding="utf-8") as handle:
                found[name[:-3]] = handle.read()
    return found


class GameImportsTest(unittest.TestCase):
    def test_no_new_crossing(self):
        new = crossings(app_sources()) - KNOWN_CROSSINGS
        self.assertFalse(new, "one game's module imports the other game's; put what both "
                              f"use in a module named after neither: {sorted(new)}")

    def test_a_resolved_crossing_leaves_the_list(self):
        gone = KNOWN_CROSSINGS - crossings(app_sources())
        self.assertFalse(gone, f"resolved: remove from KNOWN_CROSSINGS: {sorted(gone)}")

    def test_every_kind_of_import_is_seen(self):
        for line in ("import wind_1800", "from wind_1800 import gust",
                     "def late():\n    import wind_1800 as shared"):
            self.assertEqual(crossings({"rain_117": line}), {("rain_117", "wind_1800")})

    def test_shared_and_own_modules_are_free(self):
        self.assertEqual(crossings({"rain_117": "import wind_117, wind",
                                    "wind": "import wind_117, wind_1800"}), set())


if __name__ == "__main__":
    unittest.main()
