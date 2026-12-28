"""What an Anno 1800 material samples when its CFG names a colour texture the
game does not ship (test_data/, a developer's own drive).

The game puts nothing in its place: the failure and test-data pictures are
debugging options that start switched off (EnableFailureHighlighting and
EnableTestDataHighlighting, both set to 0 by 0x140a6d1a0). A texture that never
loaded has no view, and the binder 0x141d42eb0 then takes the effect manager's
default view for that kind of texture, made by 0x141d54590 from no resource at
all. Direct3D reads such a view as zero in every channel, so an effect with an
alpha test discards every pixel. Addresses are of the analysed Anno1800.exe.

Anno 117 has its own rule: null_texture_117.
"""
from __future__ import annotations

GAME = "1800"
KEY = "colour_not_shipped"


def mark(game, records, is_shipped):
    """Mark the CFG records whose switched-on colour texture has no file.

    *is_shipped(record)* says whether the named file is among the game's."""
    if game != GAME:
        return
    for record in records:
        if (record.get("enabled") == "1" and record.get("diffuse")
                and not record.get("prop_type") and not is_shipped(record)):
            record[KEY] = True


def cloth_ripples_on_nothing(game, record):
    """True for a cloth material that switches its ripples on (cloth_ripples) but
    names no picture for them. cloth.fx declares no default for cClothRippleTex, so
    the variable has no texture and gets the same zeros from the binder."""
    ripple = record.get("cloth_ripple")
    return game == GAME and bool(ripple) and not ripple["texture"]


def samples_nothing(game, record):
    """True for a record `mark` found to name a colour texture without a file."""
    return game == GAME and bool(record.get(KEY))
