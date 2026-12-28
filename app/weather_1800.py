"""Anno 1800's wind: its heading and strength at any second.

One wind blows on everything: plants, cloth, things that turn with the wind and
the cloud shadows. PROVEN in Anno1800.exe:

* heading (0x1468c6cf0, 0x14028c950): the wind waits ChangeInterval, give or take
  ChangeIntervalRandomDeviation, then turns by up to MaxDirectionChange over
  BlendInterval. The four stand in the WeatherFeature asset of assets.xml.
* gust (0x141e73e00), of the session's clock: with t = milliseconds / 50000
  modulo 40 pi, (sin(t / 4) cos(t / 2) - sin(cos(t / 10) t / 10)) / 4. It is
  slow: the first minute adds 0.03.
* strength (0x141e73f10): the ambient document's <WindStrength> and the gust,
  kept between two limits. What events and items of a running game add
  (weather object +0x20) is 0 here.
* way (0x141e67fe1-0x141e68084): cAccumulatedWind.

When the exe cannot be read the wind stays even, along the heading the
constructor sets.
"""
from __future__ import annotations

import math
import re
from typing import NamedTuple

import engine_runtime
import weather

GAME = "1800"
FEATURE = "<Template>WeatherFeature</Template>"
CONSTRUCTED = (1.0, 0.0)        # 0x141e73650: +0x2c, +0x30
# (instruction, its bytes before the number's address)
_NUMBERS = {
    "clock": (0x141E73E39, "f30f5e05"), "loop": (0x141E73E22, "f30f100d"),
    "sine": (0x141E73E70, "f30f5905"), "cosine": (0x141E73E8A, "f3440f590d"),
    "slow": (0x141E73E78, "f30f5935"), "gust": (0x141E73EBD, "f30f593d"),
    "least": (0x141E73F5A, "f30f1005"), "most": (0x141E73F7E, "f30f1005"),
    "circle": (0x1468C6E16, "f30f1035"), "degree": (0x1468C6E89, "f30f5915")}
# minss with the strength as CParticleRenderer::FillParticleStructuredBuffers reads it.
_PARTICLE_LIMIT = (0x141D991C9, "f30f5d05")


class Numbers(NamedTuple):
    clock: float        # milliseconds in one unit of the gust's time
    loop: float
    sine: float
    cosine: float
    slow: float
    gust: float
    least: float
    most: float
    circle: float
    degree: float


class Turning(NamedTuple):
    """<Wind> of the WeatherFeature asset; milliseconds and degrees."""
    interval: int
    deviation: int
    blend: int
    most: float


def turning_in(assets_text):
    """The :class:`Turning` of the default weather, or None."""
    at = assets_text.find(FEATURE)
    body = assets_text[at:assets_text.find("</Asset>", at)] if at >= 0 else ""
    default = re.search(r"<Default>(.*?)</Default>", body, re.S)
    wind = re.search(r"<Wind>(.*?)</Wind>", default[1], re.S) if default else None
    found = [re.search(rf"<{tag}>\s*(-?[0-9.]+)\s*<", wind[1]) if wind else None for tag in
             ("ChangeInterval", "ChangeIntervalRandomDeviation", "BlendInterval",
              "MaxDirectionChange")]
    if None in found:
        return None
    interval, deviation, blend = (int(value[1]) for value in found[:3])
    return Turning(interval, deviation, blend, float(found[3][1]))


def load_numbers(reader=None):
    """The :class:`Numbers` of the installed exe, or None (reported)."""
    reader = reader or engine_runtime.open_reader(GAME, engine_runtime.installed_root(GAME))
    found = {name: reader.rip_float(*place, "Wind." + name) for name, place in _NUMBERS.items()}
    return None if None in found.values() else Numbers(**found)


def particle_wind_limit(reader=None):
    """The strongest wind that particles take, or None (reported)."""
    reader = reader or engine_runtime.open_reader(GAME, engine_runtime.installed_root(GAME))
    return reader.rip_float(*_PARTICLE_LIMIT, "Wind.particle limit")


class Weather(weather.Weather):
    """The wind of one session."""

    def __init__(self, numbers, turning, **source):
        self._numbers, self._turning = numbers, turning
        blend, most = (turning.blend, turning.most) if turning else (0, 0.0)
        super().__init__(numbers.circle, blend, most * numbers.degree, **source)

    def _wait(self, first):
        if self._turning is None:
            return None
        return self._turning.interval + self._source.randint(
            -self._turning.deviation, self._turning.deviation)

    def gust(self, seconds):
        n = self._numbers
        t = math.fmod(max(seconds, 0.0) * 1000.0 / n.clock, n.loop)
        slow = t * n.slow
        return (math.sin(t * n.sine) * math.cos(t * n.cosine)
                - math.sin(math.cos(slow) * slow)) * n.gust

    def _strength(self, seconds, ambient):
        return min(max(ambient + self.gust(seconds), self._numbers.least), self._numbers.most)


SESSION = weather.Session(GAME, CONSTRUCTED, load_numbers, Weather)


def add(assets_text):
    """Take the wind's numbers from the text of assets.xml."""
    SESSION.learn(turning_in(assets_text), "<Wind> of the WeatherFeature asset")
