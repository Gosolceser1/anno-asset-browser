"""How the lamps of a picture shine, worked out once for all who ask: the cells of the scene
shader (lamp_grid) and the smoke (particle_lamps_117).

``scene_markers`` (light_position_at, light_color_at, light_spot, light_reach) is the rule; the
compiled library (rust/picture, lamps.rs) does the same for all of them in one call.
"""
from __future__ import annotations

import weakref
from array import array
from operator import is_

import figure_steps
import lamp_rules_1800
import rust_library
import scene_markers
from figure_steps import address

ROW = 13            # place, reach, colour, falloff, aim, cos_outer, delta
_MANY = 4096        # lamps handed over: more come only from those made anew all the time
_DOWN, _HERE = (0.0, -1.0, 0.0), (0.0, 0.0, 0.0)
_SAME = ("diffuse", "graph", "animate")     # of a lamp and of its copies


class Rows:
    """The rows of *lamps*, one after another in ``numbers``."""

    def __init__(self, lamps, asked, numbers, calls):
        self.lamps, self.asked, self.numbers, self._calls = lamps, asked, numbers, calls

    def __len__(self):
        return len(self.lamps)

    def color(self, number):
        """What the surfaces get of lamp *number*."""
        return self.numbers[number * ROW + 4:number * ROW + 7].tolist()

    def strongest(self, share, places, most):
        """For each of *places* the *most* point lights that are strongest there:
        ``(place, reach, colour, radius)``; None without the library."""
        if self._calls is None:
            return None
        many = len(places)
        flat = array("d", [value for place in places for value in place])
        found = array("I", bytes(4 * max(1, many * most)))
        counts = array("I", bytes(4 * max(1, many)))
        done = self._calls["lamps_strongest"](
            address(self.numbers), len(self), share, address(flat), many, most,
            address(found), address(counts))
        if done != rust_library.DONE:
            raise RuntimeError(f"the lamps of the smoke cannot be worked out ({done})")
        told = {}
        return [tuple(self._told(number, share, told)
                      for number in found[at * most:at * most + counts[at]])
                for at in range(many)]

    def _told(self, number, share, told):
        if number not in told:
            x, y, z, reach, *color = self.numbers[number * ROW:number * ROW + 7]
            told[number] = (x, y, z), reach, tuple(color), share * reach
        return told[number]


class _Known:
    """The lamps of one game that the library knows."""

    def __init__(self, calls, game):
        self._calls, self._game, self.numbers, self.count = calls, game, {}, 0
        rules = lamp_rules_1800.read() if game == "1800" else None
        # Without its rules an Anno 1800 lamp lights nothing: no colour is brighter than this.
        given = array("d", (rules.power, rules.surface, rules.darkest) if rules
                      else (1.0, 0.0, float("inf")))
        self.handle = calls["lamps_new"](int(game) if game in ("117", "1800") else 0,
                                         address(given))
        self._end = weakref.finalize(self, calls["lamps_free"], self.handle)

    def number(self, lamp):
        key = lamp.get("_gate_key", id(lamp))
        said = tuple(map(lamp.get, _SAME))
        kept = self.numbers.get(key)
        if kept is None or not all(map(is_, kept[1], said)):
            packed = _packed(lamp, self._game)
            if self._calls["lamps_add"](self.handle, address(packed), len(packed)):
                raise RuntimeError("a lamp cannot be handed over")
            kept = self.numbers[key] = self.count, said
            self.count += 1
        return kept[0]


def _packed(lamp, game):
    """What the library keeps of *lamp* (lamp_calls.rs)."""
    diffuse = lamp.get("diffuse") or lamp.get("color") or (
        _HERE if game == "1800" else (1.0, 0.72, 0.42))
    _aim, *cone = scene_markers.light_spot(lamp) or (None, 0.0, 0.0)
    animate = lamp.get("animate")
    far = (animate.get("offset") or _HERE) if isinstance(animate, dict) else _HERE
    packed = array("d", (
        *diffuse[:3], lamp.get("intensity", 1.0), lamp.get("gain_117", 0.0),
        lamp.get("falloff", 2.0), lamp.get("lights_surfaces", True), *cone,
        any(far), *far[:3], animate.get("speed", 1.0) if any(far) else 1.0,
        lamp.get("graph_duration", 1.0) or 1.0))
    for when, color in lamp.get("graph") or ():
        packed.extend((when, *color[:3]))
    return packed


_known = {}         # game -> _Known
_last = None        # the Rows of this picture


def rows_of(lamps, game, seconds):
    """The Rows of the shining *lamps*, *seconds* in."""
    global _last
    asked, last = (game, seconds), _last
    if last is not None and last.asked == asked and len(last) == len(lamps) and all(
            map(is_, last.lamps, lamps)):
        return last
    calls = figure_steps.library_calls()
    numbers = _by_library(calls, lamps, game, seconds) if calls else _by_python(
        lamps, game, seconds)
    _last = Rows(list(lamps), asked, numbers, calls)
    return _last


def _by_library(calls, lamps, game, seconds):
    known = _known.get(game)
    if known is None or known.count > _MANY:
        known = _known[game] = _Known(calls, game)
    now = array("d")
    for lamp in lamps:
        now.extend((known.number(lamp), *(lamp.get("pos") or _HERE),
                    *((lamp.get("aim") or _DOWN) if lamp.get("type") == 2 else _HERE),
                    scene_markers.light_reach(lamp, game), lamp.get("opacity", 1.0)))
    numbers = array("d", bytes(8 * ROW * len(lamps)))
    done = calls["lamps_rows"](known.handle, address(now), len(lamps), seconds, address(numbers))
    if done != rust_library.DONE:
        raise RuntimeError(f"the lamps cannot be worked out ({done})")
    return numbers


def _by_python(lamps, game, seconds):
    numbers = array("d")
    for lamp in lamps:
        aim, cos_outer, delta = scene_markers.light_spot(lamp) or (_HERE, 0.0, 0.0)
        numbers.extend((*scene_markers.light_position_at(lamp, seconds),
                        scene_markers.light_reach(lamp, game),
                        *scene_markers.light_color_at(lamp, game, seconds),
                        lamp.get("falloff", 2.0), *aim, cos_outer, delta))
    return numbers
