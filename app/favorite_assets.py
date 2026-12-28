"""The objects the user starred, per game, kept in the app's settings."""
from __future__ import annotations


def listed(settings, game):
    """[(path, name)] for *game*, by name; damaged settings give none."""
    saved = settings.get("favorites")
    rows = saved.get(game) if isinstance(saved, dict) else None
    good = [tuple(row) for row in (rows if isinstance(rows, list) else ())
            if isinstance(row, (list, tuple)) and len(row) == 2
            and all(isinstance(text, str) and text for text in row)]
    return sorted(good, key=lambda row: (row[1].lower(), row[0].lower()))


def holds(settings, game, path):
    return any(row[0].lower() == path.lower() for row in listed(settings, game))


def toggle(settings, game, path, name):
    """Add *path*, or take it out. True when it is a favorite now."""
    rows = listed(settings, game)
    others = [row for row in rows if row[0].lower() != path.lower()]
    added = len(others) == len(rows)
    if added:
        others.append((path, name))
    saved = settings.get("favorites")
    settings["favorites"] = {**(saved if isinstance(saved, dict) else {}),
                             game: [list(row) for row in others]}
    return added
