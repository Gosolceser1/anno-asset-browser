"""How far Anno 117 brightens a dark picture: its eye adaptation.

PROVEN: data/shaders/fx/eye_adaptation.fx (the rule), Anno117.exe 0x1426525f0
(the pass and its numbers) and 0x1425b3f80 (their start values), analysed copy;
the installed addresses are below. The goal is a middle grey times a factor for
day, twilight and night, and all three factors start at 1. The most it may
brighten is globals.xml's EyeAdaptionMaxExposure. INFERRED: that it is on; the
writer of its switch (bit 0 of the settings' +0x28) is NOT FOUND, but its limit
ships and the shaders speak of its work at night.

The viewer measures the building alone: the game's picture is full of land that
is not there. By day, where that land decides, it is therefore left out.
"""
from __future__ import annotations

import math
import re
from types import SimpleNamespace

import engine_runtime

GAME = "117"
GLOBALS_PATH = "data/base/config/engine/globals.xml"
BINS = 64                               # HISTOGRAM_NUM_BINS
LUMINANCE = (0.299, 0.587, 0.114)       # defines.fxh LUMINANCE_CHANNEL_WEIGHTS
# Installed exe: (instruction, its bytes before the number).
_STARTS = {"darkest": (0x1425B51D3, "c787380c0000"),    # log2 of the luminance
           "brightest": (0x1425B51DD, "c7873c0c0000"),
           "skip_dark": (0x1425B51E7, "c787400c0000"),  # shares of the pixels
           "skip_bright": (0x1425B51F1, "c787440c0000"),
           "least": (0x1425B51FB, "c787480c0000"),
           "speed_up": (0x1425B5216, "c787540c0000"),
           "speed_down": (0x1425B5220, "c787580c0000")}
_GOAL = (0x142653A39, "c5e25905")
_CACHE = {}


def constants(install_root=None):
    """The exe's numbers as attributes, or None when one is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        reader = engine_runtime.open_reader(GAME, root)
        values = {name: reader.immediate_float(at, form, "EyeAdaptation " + name)
                  for name, (at, form) in _STARTS.items()}
        values["goal"] = reader.rip_float(*_GOAL, "EyeAdaptation goal")
        _CACHE[root] = None if None in values.values() else SimpleNamespace(**values)
    return _CACHE[root]


def limit(globals_text):
    """The most the picture is brightened, or None."""
    match = re.search(r"<EyeAdaptionMaxExposure>\s*([0-9.]+)", globals_text or "")
    return float(match.group(1)) if match else None


def wanted(colours, numbers, most):
    """csCalculateExposure: how far to brighten *colours* (linear r, g, b)."""
    darkest, span = numbers.darkest, numbers.brightest - numbers.darkest
    bins, (by_red, by_green, by_blue) = [0] * BINS, LUMINANCE
    for red, green, blue in colours:
        light = by_red * red + by_green * green + by_blue * blue
        share = (math.log2(light) - darkest) / span if light > 0.0 else 0.0
        bins[0 if share <= 0.0 else BINS - 1 if share >= 1.0 else int(BINS * share)] += 1
    skip = round(sum(bins) * numbers.skip_dark)
    room = round(sum(bins) * numbers.skip_bright)
    total = used = 0
    for index, count in enumerate(bins):
        dark = min(count, skip)
        skip -= dark
        room -= dark
        count = min(count - dark, room)
        room -= count
        used += count
        total += (numbers.darkest + (index + 0.5) * span / BINS) * count
    if not used:
        return numbers.least
    return max(numbers.least, min(most, numbers.goal / 2.0 ** (total / used)))


def step(last, goal, seconds, numbers):
    """The brightening *seconds* after it was *last*, on its way to *goal*."""
    speed = numbers.speed_down if goal > last else numbers.speed_up
    apart = max(goal / last, last / goal)
    return last + (goal - last) * (1.0 - math.exp(-0.6 * (apart - 0.7) * seconds * speed))
