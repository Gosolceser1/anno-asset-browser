"""The owner's colour on flags, sails and other dyed parts, from assets.xml.

A preview has no owner, so it shows the first colour of the open game's own
list. Anno 1800 writes the colour in the list (ParticipantColors/Color1); Anno
117 lists assets, and ParticipantInGameColor/None is the one without a
colour-blind mode.

Both games' GetObjectDyeColor reads four bits per channel and squares them
(1800 model_base.fxh, 117 functions_model.fxh). INFERRED: the program rounds
to four bits; the code that writes them is not decoded.
"""
from __future__ import annotations

import re

LIST = "<ParticipantColors>"
_LIST = re.compile(LIST + r".*?</ParticipantColors>", re.S)
_FIRST_1800 = re.compile(r"<Color1>\s*<ParticipantColor>\s*(-?\d+)")
_FIRST_117 = re.compile(r"<Item>\s*<Color>\s*(\d+)")
_IN_GAME_117 = re.compile(
    r"<ParticipantInGameColor>(?:(?!</ParticipantInGameColor>).)*?<None>\s*(-?\d+)", re.S)

_colours = {}               # {game: (r, g, b) or None}
_SOURCE = {"fill": None}    # makes the browser read the open game's assets.xml


def install(fill):
    """*fill*() has ``add`` called for the open game."""
    _SOURCE["fill"] = fill


def add(game, assets_xml):
    """Take the first owner colour from the text of *game*'s assets.xml."""
    _colours[game] = _first_colour(game, assets_xml)


def colour(game):
    """Scene-linear (r, g, b) of *game*'s first owner; None: NOT FOUND."""
    if game not in _colours and game and _SOURCE["fill"] is not None:
        _SOURCE["fill"]()
    return _colours.get(game)


def _first_colour(game, text):
    listed = _LIST.search(text)
    if listed is None:
        return None
    if game == "1800":
        found = _FIRST_1800.search(listed.group(0))
    elif game == "117":
        found = _asset_colour_117(text, _FIRST_117.search(listed.group(0)))
    else:
        found = None
    return _linear(int(found.group(1))) if found else None


def _asset_colour_117(text, reference):
    at = text.find(f"<GUID>{reference.group(1)}</GUID>") if reference else -1
    if at < 0:
        return None
    return _IN_GAME_117.search(text, at, text.find("</Asset>", at))


def _linear(argb):
    channels = ((argb >> shift) & 0xFF for shift in (16, 8, 0))
    return tuple((round(value * 15 / 255) / 15) ** 2 for value in channels)
