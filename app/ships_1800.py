"""Anno 1800: which asset a ship's .cfg belongs to.

assets.xml lists the clipper, the frigate and others first as variations of one
nameless VisualObject ("ship_static", GUID 101574) and later as the main model
of the ship itself. By the first asset, as for every other file, the list read
"Ship static" for all of them and a search for "Ship-of-the-Line" found nothing.
"""
from __future__ import annotations

GAME = "1800"
COLLECTION = "VisualObject"
SHIPS = "Vehicles"      # the group in templates.xml; quest objects have their own


def own_records(guid_index, categories, game):
    """{cfg path: record of the ship}, for files an unnamed collection comes first in."""
    if str(game) != GAME:
        return {}
    found = {}
    for path, records in (guid_index or {}).items():
        named = [record for record in records if record.get("template")]
        if not named or named[0]["template"] != COLLECTION or not named[0].get("variation"):
            continue
        ship = next((
            record for record in named
            if record.get("icon") and record.get("variation") == 0
            and categories.get(record["template"], "").rsplit(" / ", 1)[-1] == SHIPS), None)
        if ship is not None:
            found[path.lower()] = ship
    return found
