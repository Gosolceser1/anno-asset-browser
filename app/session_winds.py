"""The session's wind of each game, by game."""
from __future__ import annotations

import moved_air
import weather_117
import weather_1800

WINDS = {wind.game: wind for wind in (weather_117.SESSION, weather_1800.SESSION)}


def blow(gale, air=moved_air.STILL):
    """Put an effect_wind.Gale over the wind of the session on show, or None for its own, and
    the moved_air.Air of blasts."""
    for session in WINDS.values():
        session.gale, session.air = gale, air


def air():
    """The moved_air.Air of the effect that plays, in the view's space."""
    return weather_117.SESSION.air
