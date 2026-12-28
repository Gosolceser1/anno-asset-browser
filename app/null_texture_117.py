"""What an Anno 117 material samples without a colour texture: its CFG names none,
or names one the game does not ship.

The game does not fall back to the default picture that model_common.fxm
declares. Its CFG reader replaces that default with the path it read, empty
when the tag is missing (0x142618250, case 0xe). An empty path binds no
texture, which is bindless slot 0 (0x14ae7bca0, 0x1426128e0), and slot 0 is
the engine's own "DefaultTexture": R8G8B8A8 made from zeroed memory
(0x1423873f0). Colour and alpha are both zero, so an effect with an alpha test
discards every pixel. Addresses are of the analysed Anno117.exe.

A name without a file makes a texture object of size 0 (0x142602b60), for which
nothing is read (0x1423917f0). It gets a slot of its own (0x142401cc0), and the
slot update 0x142400ae0 writes the same "DefaultTexture" into the slot of a
texture without a view (+0x140). A finished load makes the view only when it has
a resource (0x1423a1750, +0x128).

Anno 1800 has its own rule: null_texture_1800.
"""
from __future__ import annotations

import functools
import io

GAME = "117"
KEY = "colour_not_shipped_117"


def _colour_on(record):
    return record.get("enabled") == "1" and not record.get("prop_type")


def mark(game, records, is_shipped):
    """Mark the CFG records whose switched-on colour texture has no file.

    *is_shipped(record)* says whether the named file is among the game's."""
    if game != GAME:
        return
    for record in records:
        if _colour_on(record) and record.get("diffuse") and not is_shipped(record):
            record[KEY] = True


def samples_nothing(game, record):
    """True for a CFG material that switches its colour texture on but names
    none, or one that `mark` found to have no file."""
    return (game == GAME and _colour_on(record)
            and (not record.get("diffuse") or bool(record.get(KEY))))


def cloth_ripples_on_nothing(game, record):
    """True for a cloth material that switches its ripples on (cloth_ripples)
    but names no picture for them: they are the same zeros."""
    ripple = record.get("cloth_ripple")
    return game == GAME and bool(ripple) and not ripple["texture"]


@functools.cache
def picture():
    """The zeroed texel as PNG bytes."""
    from PIL import Image

    stream = io.BytesIO()
    Image.new("RGBA", (1, 1)).save(stream, format="PNG")
    return stream.getvalue()
