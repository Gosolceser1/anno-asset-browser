"""The viewer's slicing plane and round hole: slider, directions and switch."""
from __future__ import annotations

import math
import time
from dataclasses import replace
from tkinter import ttk

import burn_edge
import burn_fire
import burn_loose
import burn_points
import slice_plane
import volley
from exploded_layout import box_around
from slice_hole import HoleCut

SLIDER_LENGTH = 110
FIRST_AMOUNT = 0.5      # what is cut away when it is switched on: a look inside at once
HOLE, BURNING = "Round hole", "Burning hole"
HOLES = HOLE, BURNING
FIRST_HOLE = 0.4        # the same for the hole: about a sixth of the model's diagonal
COLD = burn_fire.SECONDS + burn_edge.COOLING     # seconds until nothing changes any more
CTRL, SHIFT = 0x4, 0x1  # of a Tk event's state
SLIDER_TIP = ("Cuts the model open so you can look inside. The orange line is where the "
              "cut meets a wall. C switches it on and off.")
DIRECTION_TIP = ("Where the cut comes from. \"Facing you\" takes the camera's direction now "
                 "and stays there when you turn; choose it again for a new one. "
                 "\"Round hole\" opens the model where you click, "
                 "\"Burning hole\" does it with fire.")
HOW_TO_PLACE = "Click where the hole should be. Ctrl+click moves it later."
MISSED = "There is nothing to open there. Click on the model."
NO_CARD = "Slicing needs the graphics card, and this view is drawn without it."


class SliceTool:
    """The slicing plane or round hole of one MeshViewer; off by default."""

    def __init__(self, viewer):
        self.viewer = viewer
        self.cut = slice_plane.Cut(amount=FIRST_AMOUNT)
        self.frame = self.slider = self.directions = None
        self._model_box = None      # the closed model's (low, high)
        self._placing = False       # the next click says where the hole is
        self._just_placed = False   # and the last one did
        self._lit = None            # when the hole began to burn open
        self._opened = 1.0          # the share of its size it has in this frame
        self._burnt = COLD          # the seconds since then
        self._loose = None, ()      # the cut that left them, burn_loose.Loose
        self.fire = burn_fire.BurnFire(viewer)
        self.archers = volley.Archers(viewer)

    def build(self, parent, frame_style, label_style, button_style):
        """The control in *parent*; it takes no room until it is shown."""
        holder = ttk.Frame(parent, style=frame_style)
        holder.pack(side="left")
        self.frame = ttk.Frame(holder, style=frame_style)
        ttk.Frame(holder, width=1, height=1, style=frame_style).pack(side="left")
        ttk.Label(self.frame, text="Slice", style=label_style).pack(side="left", padx=(8, 2))
        self.slider = ttk.Scale(self.frame, from_=0.0, to=1.0, length=SLIDER_LENGTH,
                                value=self.cut.amount, command=self._slid)
        self.slider.pack(side="left")
        flip = ttk.Button(self.frame, text="Flip", width=5, style=button_style,
                          command=self.flip)
        flip.pack(side="left", padx=(2, 2))
        self.directions = ttk.Combobox(self.frame, width=11, state="readonly",
                                       values=(*slice_plane.DIRECTIONS, *HOLES))
        self.directions.set(slice_plane.ABOVE)
        self.directions.bind("<<ComboboxSelected>>",
                             lambda _event: self.turn(self.directions.get()), add="+")
        self.directions.pack(side="left")
        self.viewer._tip(self.slider, SLIDER_TIP)
        self.viewer._tip(self.directions, DIRECTION_TIP)
        self.viewer._tip(flip, "Show the other side of the cut, or only what is in the hole")

    # -- what the user does ----------------------------------------------
    def shown(self):
        """The switch in the View menu, or C, was used."""
        viewer = self.viewer
        if not viewer.show_slice.get():
            self.frame.pack_forget()
            self._place_next(False)
        elif viewer._gl_failed:
            viewer.show_slice.set(False)
            viewer._flash_hint(NO_CARD)
            return
        else:
            self.frame.pack(side="left")
        self._draw()

    def _slid(self, value):
        self._set(self.cut.resized(float(value)))

    def turn(self, direction):
        """One of slice_plane.DIRECTIONS or HOLES was chosen."""
        was_hole = isinstance(self.cut, HoleCut)
        self._place_next(direction in HOLES)
        if direction not in HOLES:
            cut = slice_plane.Cut(amount=FIRST_AMOUNT) if was_hole else self.cut
            self._set(cut.turned(direction, self.viewer.toward_camera()))
            return
        self.viewer._flash_hint(HOW_TO_PLACE)
        if was_hole:
            self._open(replace(self.cut, burns=direction == BURNING))
        else:            # one to see at once, in the middle of the picture
            canvas = self.viewer.canvas
            low, high = self._closed_box()
            middle = tuple((a + b) * 0.5 for a, b in zip(low, high))
            centre = self._near_middle(canvas.winfo_width(), canvas.winfo_height())
            self._open(HoleCut(centre or middle, FIRST_HOLE, burns=direction == BURNING))

    def _open(self, cut):
        """Show the hole *cut*; one that burns starts small."""
        self.archers.dismiss()
        self._lit = time.perf_counter() if cut.burns else None
        self._set(cut)

    def clicked(self, event, again=False):
        """Whether the click placed the hole, instead of choosing a part.
        *again*: it is the second of a double click."""
        placed, self._just_placed = self._just_placed, False
        if again and placed:
            return True
        if (not isinstance(self.cut, HoleCut) or not self.viewer.show_slice.get()
                or not (self._placing or event.state & CTRL)):
            return False
        point = self._point_at(event.x, event.y)
        if point is None:
            self.viewer._flash_hint(MISSED)
            return True
        self._just_placed = True
        self._place_next(False)
        self._open(replace(self.cut, centre=point))
        if event.state & SHIFT and self.cut.burns and self.archers.can_come:
            self.archers.call(point)        # it burns when their first arrow hits
        return True

    def _place_next(self, on):
        self._placing = on
        self.viewer.canvas.configure(cursor="crosshair" if on else "")

    def _point_at(self, x, y):
        """The place in the world at (*x*, *y*) of the whole model, None beside it.
        Through the hole it would be the far wall, and the near one would close."""
        renderer = self.viewer._gl
        if renderer.pick_uncut(self.viewer, x, y) is None:
            return None
        return tuple(renderer.picked_point)

    def _near_middle(self, width, height):
        """The place on the model nearest to the middle of the picture: under a tent's
        cloth, say, there is nothing in the middle itself. None: none was found."""
        for ring in range(6):
            for turn in range(8 if ring else 1):    # up first: what stands above a gap
                way, angle = 0.07 * ring, turn * math.pi / 4.0
                found = self._point_at(int(width * (0.5 + way * math.sin(angle))),
                                       int(height * (0.5 - way * math.cos(angle))))
                if found is not None:
                    return found
        return None

    def flip(self):
        self._set(self.cut.flipped())

    def _set(self, cut):
        self.cut = cut
        if float(self.slider.get()) != cut.amount:
            self.slider.configure(value=cut.amount)
        self._draw()

    def _draw(self):
        self.viewer._schedule_drag_render()

    # -- for the next frame -----------------------------------------------
    def before_frame(self):
        """Let the fire go on to this moment."""
        self._opened, self._burnt = 1.0, COLD
        self._call_archers()
        if self._lit is not None:
            self._burnt = time.perf_counter() - self._lit
            self._opened = burn_edge.opened(self._burnt)
            if self._burnt >= max(COLD, self.fire.lasts):
                self._lit = None
        if self.burns and self._lit is not None:
            low, high = self._closed_box()
            self.fire.step(self.cut.shape(low, high), self._burnt, low[1])
            if self.fire.loose:
                self._loose = self.cut, self.fire.loose
        else:
            self.fire.put_out()

    def _call_archers(self):
        """Let the archers go on; the hole is lit when their first arrow hits."""
        if not self.burns:
            self.archers.dismiss()
            return
        whole = self.cut.shape(*self._closed_box())
        hits = self.archers.step(
            whole, *self._closed_box(), lambda reach: burn_points.triangles_near(
                self.viewer.model, self.viewer.bones_now(), self.viewer._gl.solid_materials(),
                whole.centre, reach, self.viewer.explosion, moving=True))
        if self.archers.waits:
            self._lit = time.perf_counter() + 1.0
        elif self.archers.busy and hits is not None:
            self._lit = hits

    def after_frame(self):
        """Keep drawing until the hole has burned open and its embers are dull."""
        if self.archers.busy or (self._lit is not None and self.shape() is not None):
            self._draw()

    @property
    def burns(self):
        """Whether a burning hole is shown."""
        return (isinstance(self.cut, HoleCut) and self.cut.burns and self.cut.amount > 0.0
                and self.frame is not None and bool(self.viewer.show_slice.get()))

    def fire_now(self):
        """``(the effects, the seconds they have played)`` of the hole's flames in
        this frame, None for no effects."""
        fire = self.fire
        if not self.burns or fire.effects is None or not (fire.flames or self.archers.volley):
            return None, 0.0
        whole = self.cut.shape(*self._closed_box())
        fire.effects.emitters = (fire.emitters(self._burnt, whole.radius)
                                 + fire.on_arrows(self._arrows()))
        return fire.effects, fire.clock

    def _arrows(self):
        """The archers' arrows in the air and in the wall (volley.arrows_at)."""
        flying = self.archers.volley
        if flying is None:
            return []
        gone = self.cut.shape(*self._closed_box(), self._opened).radius
        return flying.arrows_at(self.archers.seconds, gone if self._burnt > 0.0 else 0.0)

    def figures_now(self):
        """``(Figure, [(matrix, pose)], how much of it shows)`` of the archers and of
        their arrows in this frame; none while they are waited for, None without them."""
        flying = self.archers.volley
        if not self.burns or not (flying or self.archers.waits):
            return None
        if flying is None:
            return []
        seconds, troop = self.archers.seconds, flying.troop
        return [(troop.archer, flying.archers_at(seconds), flying.shown(seconds)),
                (troop.arrow, [(volley.pointed(middle, way, troop.tip), volley.STILL)
                               for middle, way, *_rest in self._arrows()], 1.0)]

    def bits_now(self):
        """``(bits, seconds since the hole was lit, its radius)`` of what falls off
        it (burn_bits), None without a fire."""
        if not self.burns or self._lit is None:
            return None
        return self.fire.bits, self._burnt, self.cut.shape(*self._closed_box()).radius

    def glow_now(self):
        """The burn_edge.Glow of the hole's edge in this frame."""
        low, high = self._closed_box()
        return burn_edge.glow(self._burnt, burn_fire.SECONDS, math.dist(low, high),
                              self.fire.clock)

    def shape(self):
        """The slice_plane.Plane or slice_hole.Hole now, None without a cut."""
        if self.frame is None or not self.viewer.show_slice.get() or self._burnt < 0.0:
            return None         # also until the archers have hit
        # A hole keeps its size while the model is taken apart.
        if isinstance(self.cut, HoleCut):
            hole = self.cut.shape(*self._closed_box(), self._opened)
            of, pieces = self._loose
            if (hole is not None and of == self.cut and not hole.only
                    and self.viewer.explosion is None):
                burnt = math.inf if self._lit is None else self._burnt
                hole = hole._replace(loose=burn_loose.now(pieces, burnt))
            return hole
        return self.cut.shape(*self._box())

    def outline(self):
        """The lines around the plane, to see where it is."""
        shape = self.shape()
        return shape.outline(*self._box()) if shape is not None else ()

    def _box(self):
        """The box of the model as it is now, also while it is taken apart."""
        explosion = self.viewer.explosion
        if explosion is not None:
            box = box_around(explosion.boxes())
            return box.low, box.high
        return self._closed_box()

    def _closed_box(self):
        if self._model_box is None:
            low, high = self.viewer.whole_extent()[:2]
            self._model_box = tuple(low), tuple(high)
        return self._model_box

    # -- one view after another (view_state) ------------------------------
    def state(self):
        """What another view of the same asset needs, None while it is off."""
        if self.frame is None or not self.viewer.show_slice.get():
            return None
        return self.cut, self.directions.get(), self._lit, self._loose

    def restore(self, state):
        """Go on as the view that gave *state*: a fire burns on, and what has burned
        away does not come back."""
        if self.frame is None:
            return
        self.cut, direction, lit, loose = state
        self.directions.set(direction)
        self.slider.configure(value=self.cut.amount)
        self.viewer.show_slice.set(True)
        self.shown()
        self._lit, self._loose = lit, loose
