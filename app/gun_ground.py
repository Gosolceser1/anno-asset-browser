"""The ground under the guns of the Show menu: far from the building there is none.

The earth is a picture of the open game, laid as a patch around each gun (gl_figure_ground); how
large it is, is the viewer's. What the game itself paints under a gun lies on it: Anno 1800's
harbour gun has two such pictures, Anno 117's onager none, it stands on the island.
"""
from __future__ import annotations

from typing import NamedTuple

import shipped_picture

EARTH = {"1800": "data/graphics/landscape/terrain/moderate/m_earth_01_diff_0.dds",
         "117": "data/base/graphics/library/environment/materials/dirt/dirt_01/dirt_01_diff_0.dds"}
AROUND = 0.62           # of the gun's size: gl_figure_ground.REACH times that is covered with earth
TILE = 0.8              # of the gun's size: how large the picture of the earth is laid
HIGH = 0.5              # the same: how high it is taken to be where its shadow falls


class Ground(NamedTuple):
    """What an artillery.Artillery stands on: the picture *earth*, None without, and the
    artillery.Parts *painted* on the ground by the game."""
    earth: object = None
    painted: tuple = ()


class Lies(NamedTuple):
    """The Ground in one picture: *guns* of that *size* at the matrices *stands*, so much of it
    *shown*; *standing*: what throws shadows on it, as gl_figures draws it."""
    ground: Ground
    size: float
    stands: tuple
    shown: float
    standing: tuple


def load(browser, game, gun, painted, log):
    """The Ground of the *gun* (its CFG path) with what the game *painted*; the log says so when
    there is no earth."""
    data = browser._load_material_texture(EARTH[game], gun)
    earth = shipped_picture.any_picture(data) if data else None
    if earth is None:
        log("artillery", level="WARN", reason=f"NOT FOUND: {EARTH[game]}")
    return Ground(earth, tuple(painted))
