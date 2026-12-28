"""The window that OpenGL draws the 3D picture into.

The names and cards over the picture are windows too. Where one of them moves
away, the window below has to paint: a tk.Canvas then painted its background over
the picture, in the whole area around all names that moved, and until the next
frame the model was gone. This one has no background: Tk leaves it alone, and only
tells (<Expose>) that a frame is due.
"""
from __future__ import annotations

import tkinter as tk


def over(canvas):
    """A Frame that fills *canvas* and passes on what happens on it: its events
    run the bindings of the canvas, with the same coordinates."""
    surface = tk.Frame(canvas, background="", borderwidth=0, highlightthickness=0)
    surface.bindtags((str(canvas), *surface.bindtags()))
    surface.place(x=0, y=0, relwidth=1.0, relheight=1.0)
    return surface


def remove(surface):
    """Take *surface* away without telling the canvas's bindings about it."""
    if surface is not None:
        surface.bindtags((str(surface),))
        surface.destroy()


def shows(canvas, widget):
    """Whether *widget* is *canvas* or the surface over it."""
    return widget is canvas or getattr(widget, "master", None) is canvas
