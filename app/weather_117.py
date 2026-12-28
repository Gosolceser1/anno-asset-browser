"""Anno 117's wind: its heading and strength at any second.

PROVEN in Anno117.exe (addresses of the analysed copy; the installed build has
the same instructions elsewhere, found by their bytes):

* start (0x14d65f880): the first turn comes after the middle of ChangeAfter_Min
  and ChangeAfter_Max of the WindFeature.
* turn (0x143bf91c0, 0x143bf9390): by up to MaxAngleChange over BlendDuration,
  the next one after a time drawn between the two limits. The four stand in
  the DefaultValues of properties.xml; the WeatherFeature asset leaves them out.
* gust (0x142570df0), of the session's clock: with u = (milliseconds / 50000
  modulo 40 pi) x 100 x pace, sin(u - sin(u) / 2) x reach, times a number made of
  two sines of constants. A wave of 7.9 seconds, a tenth to either side.
* strength (0x142572300): (1 + gust) x the ambient document's <WindStrength>,
  kept between 0 and a limit. What the running game adds (+0x40) is 0 here.
* way (0x14256459c-0x1425645c4): cAccumulatedWind.

The angle of +0x40c that is added to the heading is left out (its tag is
UNKNOWN): the first heading is even over the circle with it and without it.
"""
from __future__ import annotations

import math
import re
import struct
from typing import NamedTuple

import engine_runtime
import exe_instructions
import weather

GAME = "117"
_FEATURE = re.compile(r"<WindFeature>(.*?)</WindFeature>", re.S)
_TAGS = ("ChangeAfter_Min", "ChangeAfter_Max", "BlendDuration", "MaxAngleChange")
_ANY = "????????"
# Runs of code whose layouts name the ends of the loads that are read.
_LOADS = {
    ("loop", "clock", "speed", "half", "first_angle", "second_angle"): exe_instructions.Instruction(
        f"c5fa100d{_ANY}8983{_ANY}c5f857c0488b85{_ANY}8b88{_ANY}898b{_ANY}488b85{_ANY}"
        f"8b48??c4e1fa2ac1c5fa5e05{_ANY}e8{_ANY}c5fa590d{_ANY}c57a1005{_ANY}"
        f"c7433c0000000048b90000000040000000488b05{_ANY}488588{_ANY}7552c5f2597348"
        f"c5f828c6e8{_ANY}c4c17a59c8c5ca5cc1e8{_ANY}c5fa597b44c5fa1005{_ANY}e8{_ANY}"
        f"c4c17a59f0c5fa1005{_ANY}e8{_ANY}c5ca59c8c4c17258d0c5c259dac5fa115b3c",
        0x142571FEF, ((8, 4), (60, 4), (73, 4), (81, 4), (155, 4), (173, 4))),
    ("one", "most"): exe_instructions.Instruction(
        f"c5fa104f3cc5f2580d{_ANY}c5fa117f54c5fa114758c5f25993{_ANY}c5ea585f40"
        f"c5d857e4c5f82fe3c5f828e87606c5e057dbeb13c5fa100d{_ANY}",
        0x14257349F, ((13, 4), (64, 4))),
    ("degree", "circle"): exe_instructions.Instruction(
        f"c5f8297424??c5fa5935{_ANY}e8{_ANY}c5c8570d{_ANY}c5f828d6488bcf4c63f0"
        f"e8{_ANY}807e2800488bbc24{_ANY}7504c6462801c5fa104e38c5fa1035{_ANY}",
        0x143BFC949, ((14, 4), (73, 4)))}
# The constructor 0x14256fb80: +0x54, +0x58 (one store), +0x44, +0x48.
_CONSTRUCTOR = exe_instructions.Instruction(
    f"48c74754{_ANY}c74744{_ANY}c74748{_ANY}48c7475c{_ANY}", 0x14257124F, "<11xf3xf")
# The particles' share of the wind (0x1425a3208-0x1425a3221): the strength (+0x50),
# WindImpact (+0xf4), vminss with the limit.
_PARTICLE_LIMIT = exe_instructions.Instruction(
    f"c5fa104050c5f25997f4000000c5fa5d05{_ANY}c5ea59c8c4c17a114f78", 0x1425A4358, ((21, 4),))
CONSTRUCTED = (1.0, 0.0)


class Numbers(NamedTuple):
    loop: float
    clock: float        # milliseconds in one unit of the gust's time
    speed: float
    half: float
    first_angle: float
    second_angle: float
    one: float
    most: float
    degree: float
    circle: float
    reach: float
    pace: float


class Turning(NamedTuple):
    """The WindFeature of properties.xml; milliseconds and degrees."""
    least_wait: int
    most_wait: int
    blend: int
    most: float


def turning_in(properties_text):
    """The :class:`Turning` of the first WindFeature that is filled, or None."""
    for body in _FEATURE.findall(properties_text or ""):
        found = [re.search(rf"<{tag}>\s*(-?[0-9.]+)\s*<", body) for tag in _TAGS]
        if None not in found:
            return Turning(*(int(value[1]) for value in found[:3]), float(found[3][1]))
    return None


def load_numbers(install_root=None):
    """The :class:`Numbers` of the installed exe, or None (reported)."""
    path = engine_runtime.executable_path(GAME, engine_runtime.installed_root(GAME, install_root))
    executable = engine_runtime.GameExecutable.open(path)
    if executable is None:
        _not_found("Anno117.exe", path=path or "")
        return None
    pair = exe_instructions.operands(executable, "reach", _CONSTRUCTOR, _not_found)
    found = dict(zip(("reach", "pace"), pair or ()))
    for names, run in _LOADS.items():
        raw = exe_instructions.loads(executable, names[0], run, _not_found)
        found.update(zip(names, (struct.unpack("<f", value)[0] for value in raw or ())))
    return Numbers(**found) if len(found) == len(Numbers._fields) else None


def particle_wind_limit(install_root=None):
    """The strongest wind that particles take, or None (reported)."""
    path = engine_runtime.executable_path(GAME, engine_runtime.installed_root(GAME, install_root))
    executable = engine_runtime.GameExecutable.open(path)
    if executable is None:
        _not_found("Anno117.exe", path=path or "")
        return None
    raw = exe_instructions.loads(executable, "particle limit", _PARTICLE_LIMIT, _not_found)
    return struct.unpack("<f", raw[0])[0] if raw else None


def _not_found(name, **fields):
    engine_runtime._log("lighting", f"Anno 117 wind number {name} NOT FOUND; "
                        "no value substituted", level="WARN", code="NF-WIND-117",
                        name=name, **fields)


class Weather(weather.Weather):
    """The wind of one session."""

    def __init__(self, numbers, turning, **source):
        self._numbers, self._turning = numbers, turning
        blend, most = (turning.blend, turning.most) if turning else (0, 0.0)
        self._reach = numbers.reach * (math.sin(numbers.first_angle) * numbers.half
                                       * math.sin(numbers.second_angle) + numbers.half)
        super().__init__(numbers.circle, blend, most * numbers.degree, **source)

    def _wait(self, first):
        if self._turning is None:
            return None
        least, most = self._turning.least_wait, self._turning.most_wait
        return (least + most) // 2 if first else self._source.randint(least, most)

    def gust(self, seconds):
        n = self._numbers
        u = math.fmod(max(seconds, 0.0) * 1000.0 / n.clock, n.loop) * n.speed * n.pace
        return math.sin(u - math.sin(u) * n.half) * self._reach

    def _strength(self, seconds, ambient):
        n = self._numbers
        return min(max((self.gust(seconds) + n.one) * ambient, 0.0), n.most)


SESSION = weather.Session(GAME, CONSTRUCTED, load_numbers, Weather)


def add(properties_text):
    """Take the wind's numbers from the text of properties.xml."""
    SESSION.learn(turning_in(properties_text), "WindFeature of properties.xml")
