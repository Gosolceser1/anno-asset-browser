"""Anno 117's gun for the Show menu: the onager of the Roman army with its crew, and its burning
stone.

Which one it is, is the viewer's choice. What it throws and at what angle is in the assets
(artillery_assets). When: its sling holds the stone only while the attack raises that part's
condition, as with the archer's arrow (archers_117). Where: the stone is there until then.
"""
from __future__ import annotations

import math
import re

import archers_117
import artillery
import artillery_assets
import cfg_text
import figure_loading
import figures
import gun_ground
import sequence_names

GAME = "117"
ASSETS = archers_117.ASSETS
ONAGER = "data/base/graphics/roman/units/army/onager/onager.cfg"
STONE = "/stones/"      # the folder of what lies in the sling
WAITS = "Combat Idle"   # the name of the sequence in the game's tables


def leaves_sling(text, throwing):
    """The second of the sequence *throwing* at which the stone leaves the sling, None without."""
    return archers_117.leaves_bow(text, throwing, STONE)


def load(browser, data, log):
    """See artillery_1800.load."""
    def missing(what):
        log("artillery", level="WARN", reason=f"NOT FOUND: {what}")

    fires = artillery_assets.fires_117(data, ONAGER)
    if fires is None:
        return missing("the stone of the onager")
    text = cfg_text.normalize_cfg(browser._read_entry(ONAGER) or "")
    tables = browser._sequence_name_tables()

    def named(ident):
        return sequence_names.sequence_name(ident, *tables)

    throwing = archers_117.sequence(text, archers_117.SHOOTS, named)
    waiting = archers_117.sequence(text, WAITS, named)
    if throwing is None or waiting is None:
        return missing("the onager's sequences: " + ", ".join(sorted(
            {re.sub(r"\s*\d+$", "", named(item["id"])) for item in cfg_text.cfg_sequences(text)})))
    leaves = leaves_sling(text, throwing)
    if leaves is None:
        return missing("when the stone leaves the sling")
    both = []
    for own_sequence in (waiting, throwing):
        own, model = figure_loading.model(browser, ONAGER, own_sequence["id"])
        moves = own._package_animation(model, ONAGER)
        if moves is None:
            return missing("how the onager moves")
        whole = figures.figure(model)
        clip = figures.clip(model, moves, min(artillery.CLIP, moves.duration))
        both.append(artillery.parts_of(whole, clip))
    step = 1.0 / figures.STEPS
    before, now = (_middle(figures.vanishes(whole.corners, clip.at(at), clip.at(
        leaves + step))) for at in (leaves - 3.0 * step, leaves - step))
    if before is None or now is None:
        return missing("the stone in the sling")
    way = [b - a for a, b in zip(before, now)]
    flat = math.hypot(way[0], way[2])
    if not flat:
        return missing("where the onager throws to")
    # Over the ground as the stone goes, and up as the assets say.
    angle = math.radians(fires.angle)
    way = (way[0] / flat * math.cos(angle), math.sin(angle), way[2] / flat * math.cos(angle))
    shell = artillery.shell_of(figure_loading.model(browser, fires.model)[1], True)
    log("artillery", reason="loaded", gun=ONAGER, shell=fires.model, parts=len(both[1]),
        leaves=leaves, angle=fires.angle, muzzle=now)
    return artillery.Artillery(*both, shell, leaves, now, way, angle,
                               artillery.box_of(both[0]),
                               gun_ground.load(browser, GAME, ONAGER, (), log))


def _middle(places):
    return tuple(sum(place[axis] for place in places) / len(places)
                 for axis in range(3)) if places else None
