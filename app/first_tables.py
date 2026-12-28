"""What the first building after a start would wait for, read before one is chosen.

The games read their assets and materials once, when they start. The browser fills
the same tables when something first asks for them, which made its first building
one to four seconds slower than all later ones. ``read`` asks for them as soon as
the list of files is there. Whoever opens a building sooner waits for the rest only:
each table is made once, and the others wait for it.
"""
from __future__ import annotations

import effect_lookup


def read(browser, still_open, failed):
    """Fill the tables of the game that *browser* has open, until *still_open*
    says that it has another one. *failed* gets the name of a table that could not
    be read and why; the first building then meets the same and reports it."""
    game = browser._game_id()
    install_root = getattr(browser.app, "install_path", "") or None
    kinds = browser._MOVEMENT_FIELDS[game][2] if game in browser._MOVEMENT_FIELDS else ()
    steps = (("assets", lambda: browser._asset_movement_values("speed")),
             ("effects", lambda: effect_lookup.load_lookup(game, install_root)),
             ("materials", lambda: browser.archive.material_schema(install_root)),
             ("sequences", browser._sequence_id_table),
             ("movement", lambda: [browser._movement_numbers_cached(kind) for kind in kinds]))
    for name, step in steps:
        if not still_open():
            return
        try:
            step()
        except Exception as exc:  # noqa: BLE001 - whoever needs the table gets it too
            failed(name, exc)
