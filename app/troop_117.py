"""Loads Anno 117's archer and burning arrow for the volley (volley.Troop)."""
from __future__ import annotations

import math

import archers_117
import cfg_text
import figure_loading
import figures
import gun_ground
import sequence_names
import shipped_picture
import volley


EARTH = gun_ground.EARTH["117"]


def load(browser, log):
    """The Troop out of *browser*'s open game; None, and the log says why, when a
    part of it is NOT FOUND. Runs beside the drawing."""
    def missing(what):
        log("archers", level="WARN", reason=f"NOT FOUND: {what}")

    shot = archers_117.burning_shot(browser._asset_xml_text(archers_117.ASSETS))
    if shot is None:
        return missing("the archer's burning projectile")
    text = cfg_text.normalize_cfg(browser._read_entry(archers_117.ARCHER) or "")
    tables = browser._sequence_name_tables()

    def named(ident):
        return sequence_names.sequence_name(ident, *tables)

    shooting = archers_117.sequence(text, archers_117.SHOOTS, named)
    waiting = archers_117.sequence(text, archers_117.WAITS, named)
    if shooting is None or waiting is None:
        return missing("the archer's sequences")
    leaves = archers_117.leaves_bow(text, shooting)
    if leaves is None:
        return missing("when the arrow leaves the bow")
    archer, shoots = _with_clip(browser, archers_117.ARCHER, shooting)
    _again, waits = _with_clip(browser, archers_117.ARCHER, waiting)
    arrow = figure_loading.model(browser, shot.model)[1]
    body = figures.figure(archer)
    step = 1.0 / figures.STEPS
    held = figures.vanishes(body.corners, shoots.at(leaves - step), shoots.at(leaves + step))
    if not held:
        return missing("the arrow in the archer's hand")
    bow = tuple(sum(place[i] for place in held) / len(held) for i in range(3))
    # The arrow's long side is the way it points: its ends are farthest apart.
    one = max(held, key=lambda place: math.dist(place, bow))
    other = max(held, key=lambda place: math.dist(place, one))
    way = [a - b for a, b in zip(one, other)]
    if way[0] * bow[0] + way[2] * bow[2] < 0.0:     # the tip is the end away from him
        way = [-part for part in way]
    along = [place[0] for triangle in arrow.triangles for place in triangle[0]]
    tall = max(place[1] for place in figures.posed(body.corners, waits.at(0.0)))
    earth = shipped_picture.any_picture(
        browser._load_material_texture(EARTH, archers_117.ARCHER))
    if earth is None:
        missing(EARTH)          # they stand there without it
    log("archers", reason="loaded", triangles=len(archer.triangles), leaves=leaves,
        speed=shot.speed, angle=shot.angle, bow=bow, points=way, tall=tall)
    return volley.Troop(
        body, figures.figure(arrow), shoots, waits, leaves, bow, math.atan2(-way[2], way[0]),
        tall, shot.speed, shot.angle, (max(along) - min(along)) / 2.0,
        -1.0 if getattr(arrow, "mirror_x", False) else 1.0, earth)


def _with_clip(browser, path, sequence):
    own, model = figure_loading.model(browser, path, sequence["id"])
    seconds = sequence["length"] / sequence["speed"]
    return model, figures.clip(model, own._package_animation(model, path), seconds)
