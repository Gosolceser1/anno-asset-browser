"""The objects looked at last, per game, kept in the app's settings."""
from __future__ import annotations

KEPT = 8


def listed(settings, game):
    """[(path, name)] for *game*, newest first; damaged settings give none."""
    saved = settings.get("recent")
    rows = saved.get(game) if isinstance(saved, dict) else None
    return [tuple(row) for row in rows or ()
            if isinstance(row, (list, tuple)) and len(row) == 2
            and all(isinstance(text, str) and text for text in row)][:KEPT]


def add(settings, game, path, name):
    """Put *path* first. An object is listed once, also when its name changed."""
    rows = [row for row in listed(settings, game) if row[0].lower() != path.lower()]
    saved = settings.get("recent")
    settings["recent"] = {**(saved if isinstance(saved, dict) else {}),
                          game: [[path, name], *map(list, rows)][:KEPT]}
