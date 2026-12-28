"""Anno 1800's gun for the Show menu: the monster gun of the harbour, whose shell the game itself
calls "Big_Bertha_Shell", on its tower and with its crew.

Which gun it is, is the viewer's choice. What it fires, when and at what angle is in the
assets (artillery_assets); where the shell leaves it, in the .ifo files: the tower's dummy
``turret_0`` carries the turret (turret_mounts), the turret's ``shootTurret_0`` is the muzzle and
looks along its x.
"""
from __future__ import annotations

import math

import artillery
import artillery_assets
import cfg_text
import figure_loading
import figures
import gun_ground
import ifo_markers
import turret_mounts

GAME = "1800"
ASSETS = "data/config/export/main/asset/assets.xml"
TURRET = "data/graphics/buildings/special/harbor_06/harbor_06_turret.cfg"
FIRES, WAITS = "fight01", "idle01"      # their names in the assets' <SequenceIDs>
MUZZLE = "shootturret"                  # the group of dummies at the muzzles


def _sequences(data):
    """The assets' own numbers for the names of the sequences."""
    at = artillery_assets.find(data, b"<SequenceIDs>")
    if at < 0:
        return {}
    end = data.find(b"</SequenceIDs>", at, at + artillery_assets.LONGEST)
    return cfg_text.parse_sequence_ids(data[at:end + 14].decode("utf-8", "replace"))


def muzzle(tower_ifo, turret_ifo):
    """``(place, unit way)`` of the muzzle as the program shows the tower: x is mirrored. None
    without the dummies."""
    mounts = turret_mounts.turret_dummies(tower_ifo)
    ends = [box for box in ifo_markers.parse_ifo(turret_ifo)["boxes"]
            if box["kind"] == "Dummy" and turret_mounts.dummy_group(box["name"]) == MUZZLE]
    if not mounts or not ends:
        return None
    mount, end = mounts[0], ends[0]
    place = [a + b for a, b in zip(mount["pos"], ifo_markers._rotate(mount["rot"], end["pos"]))]
    way = ifo_markers._rotate(mount["rot"], ifo_markers._rotate(end["rot"], (1.0, 0.0, 0.0)))
    long = math.hypot(*way) or 1.0
    return ((-place[0], place[1], place[2]), (-way[0] / long, way[1] / long, way[2] / long))


def load(browser, data, log):
    """The Artillery out of the open game, whose assets are the bytes *data*; None, and the log
    says why, when a part of it is NOT FOUND."""
    def missing(what):
        log("artillery", level="WARN", reason=f"NOT FOUND: {what}")

    fires = artillery_assets.fires_1800(data, TURRET)
    if fires is None or fires.stands is None:
        return missing("the shell of the monster gun")
    numbers = _sequences(data)
    if FIRES not in numbers or WAITS not in numbers:
        return missing("its sequences")
    ends = muzzle(*(browser._read_entry(path[:-4] + ".ifo") or "<Info/>"
                    for path in (fires.stands, TURRET)))
    if ends is None:
        return missing("its muzzle")
    both = []
    for name in (WAITS, FIRES):
        own, model = figure_loading.model(browser, fires.stands, numbers[name])
        moves = own._package_animation(model, fires.stands)
        if moves is None:
            return missing(f"how it moves in {name}")
        see_through = {material for material, kind in (model.material_alpha or {}).items()
                       if kind == "BLEND"}
        whole = figures.figure(model)
        clip = figures.clip(model, moves, min(artillery.CLIP, moves.duration))
        both.append(artillery.parts_of(artillery.without(whole, see_through), clip))
        # What is see-through of it is painted on the ground, and the same in both.
        painted = artillery.parts_of(artillery.only(whole, see_through), clip)
    shell = artillery.shell_of(figure_loading.model(browser, fires.model)[1], False)
    log("artillery", reason="loaded", gun=fires.stands, shell=fires.model, parts=len(both[1]),
        leaves=fires.after, angle=fires.angle, muzzle=ends[0])
    return artillery.Artillery(*both, shell, fires.after, *ends, math.radians(fires.angle),
                               artillery.box_of(both[0]),
                               gun_ground.load(browser, GAME, fires.stands, painted, log))
