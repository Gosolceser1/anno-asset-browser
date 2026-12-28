"""What the mouse is over in an open exploded view: a thin frame shows what a
click would tell about, before it is clicked."""
from __future__ import annotations

from tkinter import TclError

import exploded_hand

REST_MS = 40            # the mouse rests this long before the view looks under it
BUTTONS = 0x1F00        # of a Tk event's state: a button is held


class Hover:
    """The mouse over one MeshViewer. *thing_of*(piece) is the (part, unit) that
    a click there means, *edges_of*(box) the lines of a frame, *name_at*(x, y) the
    (part, unit) whose name is there or None."""

    def __init__(self, viewer, thing_of, edges_of, name_at):
        self.viewer = viewer
        self._thing_of, self._edges_of, self._name_at = thing_of, edges_of, name_at
        self._on_name = False
        self._wait = None
        self._over = None           # (part, unit)
        self.material = None        # that of the small thing, where the mouse is
        self._thing = None          # the small thing in there, if it is one
        self._piece = None          # one piece, that a row of the parts tree means

    def moved(self, event):
        self._stop()
        if event.state & BUTTONS:
            return
        named = self._name_at(event.x, event.y) if self._open() else None
        self._hand(named is not None)
        if named is not None:
            self._point_at(named)
        elif self._open():
            self._wait = self.viewer.after(REST_MS, lambda: self._look(event.x, event.y))

    def left(self, _event=None):
        self._stop()
        self._hand(False)
        self._point_at(None)

    def _hand(self, on_name):
        """A name can be clicked, and the mouse says so."""
        if on_name != self._on_name:
            self._on_name = on_name
            self.viewer.canvas.configure(cursor="hand2" if on_name else "")

    @property
    def over(self):
        """The (part, unit) that the mouse is over, or None."""
        return self._over if self._open() else None

    @property
    def thing(self):
        """The small thing that the mouse is over, or None."""
        return self._thing if self._open() else None

    def lines(self):
        """The frame around what the mouse is over."""
        if self._over is None or not self._open() or self.viewer.explosion.flies:
            return ()               # no frame in a film: a Show effect plays
        if self._thing is not None:
            return self._edges_of(self.viewer.explosion.thing_box(self._thing))
        if self._piece is not None:
            return self._edges_of(self.viewer.explosion.piece_box(self._piece))
        part, unit = self._over
        units = self.viewer.explosion.way.group.units
        if part >= len(units) or (unit is not None and unit >= len(units[part])):
            return ()               # another direction has other units
        return self._edges_of(self.viewer.explosion.box_of(part, unit))

    def point(self, key):
        """The mouse is on the row *key* (part_rows) of the parts tree, None: on none."""
        self._stop()
        if key is None or not self._open():
            self._point_at(None)
        else:
            self._point_at(key[:2], key[3], piece=key[2] if key[3] is None else None)

    def close(self):
        self._stop()

    def _open(self):
        explosion = self.viewer.explosion
        return (explosion is not None and explosion.target > 0.0
                and self.viewer.show_exploded.get() and self.viewer.show_part_names.get())

    def _look(self, x, y):
        self._wait = None
        if self.viewer._destroyed or not self._open():
            return
        number, material = exploded_hand.drawn_at(self.viewer, x, y)
        if number is None:
            self._point_at(None)
            return
        piece = self.viewer.explosion.split.piece_with(number)
        self._point_at(self._thing_of(piece), *((number, material) if number != piece else ()))

    def _point_at(self, thing, small=None, material=None, piece=None):
        now = thing, small, material, piece
        if now != (self._over, self._thing, self.material, self._piece):
            self._over, self._thing, self.material, self._piece = now
            self.viewer._schedule_drag_render()

    def _stop(self):
        if self._wait is not None:
            try:
                self.viewer.after_cancel(self._wait)
            except TclError:
                pass
            self._wait = None
