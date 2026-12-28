"""The viewer's ground height control.

In the games an object keeps its own height while the ground under it may lie
lower: that is what its foundation and outer stairs are built for. The slider
moves the ground between the game's own limits where they are known, else as far
as the object's foundation reaches (package_glb _ground_record). The open view moves along with it (live_ground).
"""
from __future__ import annotations

import tkinter as tk
from itertools import pairwise
from tkinter import ttk

import model_triangles

SHOWN_DIGITS = 1        # of a height, in the games' units (one grid cell)
SLIDER_LENGTH = 90


def label_of(height):
    """*height* as the button shows it."""
    text = f"{height:+.{SHOWN_DIGITS}f}"
    return f"{0.0:.{SHOWN_DIGITS}f}" if float(text) == 0.0 else text


def reach_of(model):
    """How far the ground under *model* may move, 0.0 without a foundation or
    when all that reaches below the model's own height goes with the ground:
    then the whole object would move and nothing would change under it."""
    depth = (getattr(model, "ground", None) or {}).get("depth", 0.0)
    shares = getattr(model, "corner_grounds", None)
    if shares:
        kept = getattr(model, "kept_depth", None)
        depth = min(depth, _kept_depth(model, shares) if kept is None else kept)
    return depth if round(depth, SHOWN_DIGITS) > 0.0 else 0.0


def keep_reach(model):
    """Work out what ``reach_of`` needs of *model*'s triangles, once for good."""
    shares = getattr(model, "corner_grounds", None)
    if shares and getattr(model, "kept_depth", None) is None:
        model.kept_depth = _kept_depth(model, shares)


def _kept_depth(model, shares):
    """How deep the materials reach that keep their height at least somewhere.
    Weighted ones may follow the ground with every vertex (117 pasture_wool)."""
    lowest, keeps = {}, set()
    runs = getattr(model, "shared_runs", None) or ()
    repeats = {run.start: run.count for run in runs if run.repeats}
    edges = sorted({0, len(model.triangles), *repeats, *(
        start + count for start, count in repeats.items())})
    for start, stop in pairwise(edges):
        if start in repeats:        # as deep as what it repeats
            material = model_triangles.material_at(model, start)
            if material not in keeps and min(shares[start * 3:stop * 3]) < 1.0:
                keeps.add(material)
            continue
        for material, first, last, low in model_triangles.lowest_between(model, start, stop):
            lowest[material] = min(lowest.get(material, 0.0), low)
            if material not in keeps and min(shares[first * 3:last * 3]) < 1.0:
                keeps.add(material)
    return -min((lowest.get(material, 0.0) for material in keeps), default=0.0)


def limits_of(model):
    """``(lowest, highest)`` ground under *model*: the game's own where the
    package names them (ground_limits_117), else its foundation's reach."""
    reach = reach_of(model)
    known = model.ground.get("limits") or {} if reach else {}
    return -known.get("fall", reach), known.get("rise", reach)


class GroundControl:
    """Label, slider and reset button in *bar*. *preview* gets the height while
    the slider moves, *choose* once it is let go."""

    def __init__(self, bar, model, preview, choose, label_style, button_style):
        self._preview, self._choose = preview, choose
        self._chosen = model.ground["height"]
        self.held = False
        lowest, highest = limits_of(model)
        ttk.Label(bar, text="Ground", style=label_style).pack(side="left", padx=(8, 2))
        self._height = tk.DoubleVar(value=self._chosen)
        self._slider = ttk.Scale(bar, from_=lowest, to=highest, length=SLIDER_LENGTH,
                                 variable=self._height, command=self._moved)
        self._slider.pack(side="left")
        self._slider.bind("<ButtonPress-1>", lambda _event: self._hold(), add="+")
        for event in ("<ButtonRelease-1>", "<KeyRelease>"):
            self._slider.bind(event, lambda _event: self._let_go())
        self._button = ttk.Button(bar, text=label_of(self._chosen), width=5,
                                  style=button_style, command=self._reset)
        self._button.pack(side="left", padx=(2, 0))

    def _moved(self, _value):
        height = self._rounded()
        self._button.configure(text=label_of(height))
        self._preview(height)

    def _rounded(self):
        return round(self._height.get(), SHOWN_DIGITS)

    def _hold(self):
        self.held = True

    def _let_go(self):
        self.held = False
        height = self._rounded()
        if height != self._chosen:
            self._chosen = height
            self._choose(height)

    def _reset(self):
        self._height.set(0.0)
        self._moved(None)
        self._let_go()
