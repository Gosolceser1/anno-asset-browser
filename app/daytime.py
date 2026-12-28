"""The game's clock: its named times of day and what each one shows.

Both games let the player hold the day at Dawn, Day, Dusk or Night (asset
142671, DayNightFeature/FixTimes) and turn that clock hour into the hour the
light is drawn for. Decoded in each game on its own, with the same result:

  hour for the light   117 0x14f5108b0 (analysed copy)   1800 0x14f4654e0
  day/night slices     117 0x1423266f0 (analysed copy)   1800 0x141c9c400

What differs (the sun's path, when it is day) is in daytime_117/daytime_1800.
"""
from __future__ import annotations

import re

ASSETS_XML = {"117": "data/base/config/export/assets.xml",
              "1800": "data/config/export/main/asset/assets.xml"}
FEATURE = "<GUID>142671</GUID>"
TIMES = ("Dawn", "Day", "Dusk", "Night")
MAP_TAGS = ("GametimeSunriseStart", "GametimeSunriseEnd", "GametimeSunsetStart",
            "GametimeSunsetEnd", "RendertimeSunriseStart", "RenderertimeSunsetStart")
HOURS = 24.0


def settings(assets_text):
    """``{"times": {name: hour}, "map": (six hours)}`` of the game's clock, or
    None when assets.xml has none.

    Night ships without a Time in both games: a number no file gives is 0,
    here midnight (INFERRED)."""
    at = assets_text.find(FEATURE)
    body = assets_text[at:assets_text.find("</Asset>", at)] if at >= 0 else ""
    hours = [_number(body, tag) for tag in MAP_TAGS]
    if None in hours:
        return None
    times = {}
    for name in TIMES:
        block = re.search(rf"<{name}>(.*?)</{name}>", body, re.S)
        if block:
            times[name] = _number(block.group(1), "Time") or 0.0
    return {"times": times, "map": tuple(hours)}


def _number(text, tag):
    match = re.search(rf"<{tag}>\s*([-+0-9.eE]+)\s*</{tag}>", text)
    return float(match.group(1)) if match else None


def light_fraction(hour, hours):
    """The part of the day (0 midnight, 0.5 noon) the light is drawn for at the
    clock's *hour*: sunrise and sunset keep their length and move to the hours
    the map gives, the rest is stretched between them."""
    rise, rise_end, set_, set_end, light_rise, light_set = hours
    points = ((0.0, 0.0), (rise, light_rise), (rise_end, light_rise + rise_end - rise),
              (set_, light_set), (set_end, light_set + set_end - set_), (HOURS, HOURS))
    hour %= HOURS
    for (start, light_start), (end, light_end) in zip(points, points[1:]):
        if hour <= end:
            share = (hour - start) / (end - start) if end > start else 0.0
            return (light_start + (light_end - light_start) * share) % HOURS / HOURS
    return 0.0


def day_share(hour, hours):
    """How far the day has come for the people (night_people) at the clock's *hour*: 0
    all night, 1 all day, and in between from the start of the sunrise or the sunset to
    its end. PROVEN: Anno1800.exe 0x14f466d40, Anno117.exe 0x14348aab0 (analysed copy)."""
    rise, rise_end, set_, set_end = (
        value + HOURS if value < hours[0] else value for value in hours[:4])
    if hour < rise:
        hour += HOURS
    if hour < rise_end:
        return (hour - rise) / (rise_end - rise)
    if hour < set_:
        return 1.0
    return 1.0 - (hour - set_) / (set_end - set_) if hour < set_end else 0.0


class Moment:
    """One time of day. True while it is night, so it can stand wherever the
    viewer asks "is it night?"; ``shown`` answers for a single slice."""

    def __init__(self, name, fraction, is_day, day_ratio, day_value, night_value):
        self.name = name
        self.fraction = fraction
        self.is_day = is_day
        self.day_ratio = day_ratio          # cDayNight.x
        self.night_ratio = 1.0 - day_ratio  # cDayNight.y
        self.day_value = day_value          # cDayNight.z
        self.night_value = night_value      # cDayNight.w

    def __bool__(self):
        return not self.is_day

    def shown(self, time_slice):
        """Whether a DAYNIGHT_TRANSFORM's TimeSlice shows now. The game also
        lets objects differ by up to 0.05 (ApplyRandomOffset, from the placed
        object's id); a file in the viewer has no such id, so none is added."""
        return {0: self.night_value >= 1.0,   # Night Begin to Night End
                1: self.night_value > 0.0,    # Sundown to Sunrise
                2: self.night_ratio > 0.0,    # Day End to Day Begin
                3: self.day_value >= 1.0,     # Day Begin to Day End
                4: self.day_value > 0.0,      # Sunrise to Sundown
                5: self.day_ratio > 0.0,      # Night End to Day End
                }.get(time_slice, True)
