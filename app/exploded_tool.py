"""The viewer's exploded view: its slider, its directions and its camera.

A tool of the viewer, not something the games do. It is off by default, and
nothing is worked out before it is switched on.
"""
from __future__ import annotations

import math
import sys
import threading
import time
from itertools import chain, product
from pathlib import PurePosixPath
from tkinter import TclError, ttk
from typing import NamedTuple

import clicked_facts
import clicked_place
import cut_edges
import exploded_card
import goods_line
import model_triangles
import piece_card
import exploded_hand
import exploded_hover
import exploded_labels
import exploded_room
import exploded_shows
import film_camera
import floor_dust
import ifo_facts
import object_files
import opening_shot
import part_facts
import picked_up
import part_ground
import part_titles
import parts_tree
import parts_worker
import same_piece
import quick_load
import slice_plane
import thud
from asset_facts import ASSET_NAME
from exploded_layout import DIRECTIONS, LAYERS, OUTWARD, box_around
from exploded_motion import LONGEST_STEP
from part_rows import PartRows
from thing_tracker import ThingTracker
from turntable import Turntable

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics
    debug_tools = None

SLIDER_LENGTH = 110
DIRECTION_TIP = """How the parts go apart:
Layers: the floors rise off each other
Floor plans: the upper floors stand beside the house
Outward: away from the largest part, no further than needed
Around: level, away from the upright axis
Every way: away from the middle, down too
Upward: one above the other
Spiral: up a winding stair
Sideways: in a row along the short side
Lengthways: in a row along the long side
Diagonal: up and sideways, like stairs
Laid out: every piece in rows on the ground"""
FINDING = "Finding the parts of this model…"
SAY_AFTER = 0.5         # seconds: finding them takes longer than that, so it is said
QUICK_SWITCH = 0.0002   # seconds between two threads while the parts are found
FINDING_MS = 60_000     # until what opens says something else
WAIT_MS = 20            # between two looks whether the parts are found
PICTURE_EDGE = math.tan(math.radians(22.5))     # half of perspective_camera's 45 degrees
FILLS = 0.88            # of the picture's height: the open model
FILLS_ACROSS = 0.94     # of the width that the card and the names leave free
NEAREST_SHARE = 0.1     # of the camera's distance: what is nearer counts as this near
SAME_SHARE = 1e-9       # of the camera's distance: that near to an edge is at it
MOST_STEPS = 20         # to the middle of the picture: a few do
# Of the framing: moved by, grown by, and by how many pixels to the right.
UNCHANGED = ((0.0, 0.0, 0.0), 1.0, 0.0)
SLIDER_TIP = ("Takes the model apart. Where it has several parts, they move apart "
              "first, then each opens into its floors or pieces. E opens and closes it.")
HOW_TO = ("Click anything to see its files, double-click to open it alone. "
          "On the card, a click copies a line and shows a texture large.")
PUSH_IT = "Shift+drag pushes a piece aside · Esc puts this one back"
HOW_BACK = "Esc, or a double-click beside it, goes back."
NOT_HERE = "The piece you picked does not exist here. Switch back and it is picked again."
FLOORS_OFF = "{} of {} floors taken off. Ctrl+Page Down takes one off, Ctrl+Page Up puts it back."
NO_FLOORS = "Only a building in the Layers direction has floors to take off."
FAILED = "The parts of this model could not be found. The log says why."
ONE_PIECE = "This model is one single piece: there is nothing to take apart."
NO_ENTRY = "assets.xml does not name this file"
# The bump when a piece that flew hits, times that of a building that closes: for the whole
# building, the power of its weight by which a lighter one's is less, and the lightest felt.
SLAMS, LIGHTER, FELT = 2.2, 1.1, 0.1
KICK = 0.35             # of the weight of a floor is felt when it bursts in the air
NO_CARD = "The exploded view needs the graphics card, and this view is drawn without it."


def _diag(message, **fields):
    if debug_tools is not None:
        debug_tools.log("viewer", message, **fields)


def _on_joints(model):
    """(key, record, its JointSeat) of each flame and lamp of *model* that hangs on a joint."""
    effects = getattr(getattr(model, "particle_effects", None), "emitters", None) or ()
    lights = getattr(model, "anno_lights", None) or ()
    return [*((id(emitter.record), emitter.record, getattr(emitter, "follow", None))
              for emitter in effects),
            *((light.get("_gate_key", id(light)), light, light.get("follow")) for light in lights)]


def picture_size(seen, away):
    """The larger share of the picture's two sides that the corners *seen* take
    from *away*; what stands beside the camera counts as very near."""
    return max(max(abs(across), abs(up)) / max(NEAREST_SHARE * away, away - nearer)
               for across, up, nearer in seen)


def box_edges(box):
    """The ``(from, to)`` lines of the twelve edges of *box*."""
    corners = list(product(*zip(box.low, box.high)))
    return [(a, b) for number, a in enumerate(corners) for b in corners[number + 1:]
            if sum(x != y for x, y in zip(a, b)) == 1]


def distance_for(seen, size):
    """From how far away the corners *seen* take the share *size*."""
    most = -math.inf
    for across, up, nearer in seen:         # hundreds of boxes in each frame of an opening
        side = across if across >= 0.0 else -across
        if up > side:
            side = up
        elif -up > side:
            side = -up
        far = side / size + nearer
        if far > most:
            most = far
    return most


def picture_middle(seen, size):
    """``(across, up)``: what is in the middle of the picture when the corners *seen* take the
    share *size* of it and are as far from its left as from its right, from above as from below."""
    sides = [[(one[side], one[2]) for one in seen] for side in (0, 1)]
    away = max(high - low for (high, _rise), (low, _fall) in (
        _at_the_edges(side, size) for side in sides)) / (2.0 * size)
    return tuple(_middle_from(away, side, size) for side in sides)


def _at_the_edges(side, share):
    """What reaches furthest to the two edges of a picture, of the corners ``(at, nearer)`` of
    *side*; the larger the *share*, the more so what is near: ``(how far, how much more)``."""
    return (max((at + share * nearer, nearer) for at, nearer in side),
            min((at - share * nearer, -nearer) for at, nearer in side))


def _middle_from(away, side, share):
    """The middle of *side* from *away*, where it takes the *share* at most. What is near
    looks larger, so its own share is looked for, along straight lines."""
    for _step in range(MOST_STEPS):
        (high, rise), (low, fall) = _at_the_edges(side, share)
        over = high - low - 2.0 * share * away
        if abs(over) <= SAME_SHARE * away:
            break
        share -= over / (rise - fall - 2.0 * away)
    return 0.5 * (high + low)


def _reaching(home, low, high):
    """*home*, the (centre, radius) of the closed model, for one that reaches further: its
    box has moved by *low* and *high* at its two ends."""
    centre, radius = home
    return ([at + (a + b) * 0.5 for at, a, b in zip(centre, low, high)],
            radius + max((b - a) * 0.5 for a, b in zip(low, high)))


class Kept(NamedTuple):
    """What a view hands on to the one that takes its place (``ExplodedTool.state``)."""
    amount: float           # how far all of it is open
    inside: float           # and what was opened alone, here or in the view before
    direction: str
    yaw: float | None       # the camera's, when that direction was chosen
    framing: tuple          # what the open model did to the camera
    frames_whole: bool
    told: tuple | None      # the facts of the object and who its people are, once read
    marks: tuple            # ``ExplodedTool._marks``


class ExplodeControl:
    """Label, slider, direction and the button that puts all together again."""

    def __init__(self, bar, choose, turn, put_together, label_style, button_style):
        self._choose = choose
        ttk.Label(bar, text="Explode", style=label_style).pack(side="left", padx=(8, 2))
        self.slider = ttk.Scale(bar, from_=0.0, to=1.0, length=SLIDER_LENGTH,
                                command=lambda _value: self._moved())
        self.slider.pack(side="left")
        self.button = ttk.Button(bar, text="0 %", width=6, style=button_style,
                                 command=put_together)
        self.button.pack(side="left", padx=(2, 2))
        self.directions = ttk.Combobox(bar, values=DIRECTIONS, width=11,
                                       height=len(DIRECTIONS), state="readonly")
        self.directions.set(LAYERS)
        self.directions.bind("<<ComboboxSelected>>",
                             lambda _event: turn(self.directions.get()), add="+")
        self.directions.pack(side="left")

    def show(self, amount, direction):
        """Set the slider and the direction without choosing them again."""
        self._choose, choose = (lambda _amount: None), self._choose
        self.slider.set(amount)
        self._choose = choose
        self.button.configure(text=f"{amount * 100:.0f} %")
        self.directions.set(direction)

    def _moved(self):
        self._choose(float(self.slider.get()))


class ExplodedTool:
    """The exploded view of one MeshViewer. The viewer asks it before and after
    each frame; the renderer reads ``viewer.explosion``."""

    def __init__(self, viewer):
        self.viewer = viewer
        self.control = self.frame = None
        self.amount, self.direction = 0.0, LAYERS
        self._yaw = None            # the camera's, when that direction was chosen
        self._found = None          # what the worker made, the arguments of _use
        self._numbers = None        # gl_exploded.Numbers of the model
        self._edges = {}            # cut_edges.of the model
        self._tracker = None, None  # the Explosion, the ThingTracker of its model
        self._cut_lines = None, ()  # (Explosion.version, slice), the edges' lines then
        self._name_lines = None, () # what the names' places depend on, their lines then
        self._worker = self._wait = None
        self._search = None         # parts_worker.Search: what the worker waits for
        self._say_at = None         # when to tell that it takes long
        self._opens_itself = self._at_once = False
        self._home = None           # the closed model's (centre, radius)
        self._laid_out = None       # the same of the model as its pieces are laid out
        self._frames_whole = False  # the camera frames the whole model
        self._moving = False
        self._rest = quick_load.Rest()      # for the time that pieces move
        self._framing = UNCHANGED   # what the open model did to the camera
        self._room = exploded_room.Room()       # beside it, for the card and the names
        self._beside = None         # (card, names) in pixels that it goes to
        self._before = 0.0          # the amount before one part was opened alone
        self._inside = 1.0          # that of the part that was open alone in the view before
        self.hand = exploded_hand.Hand(viewer)
        self.turntable = Turntable(viewer)
        self.shot = opening_shot.OpeningShot(viewer)
        self.film, self._films = film_camera.FilmCamera(viewer), False
        self.dust = floor_dust.FloorDust(viewer)
        self.thud, self._stepped = thud.Thud(viewer), None
        self.shows = exploded_shows.Shows(viewer, self.put_together)
        self.hover = exploded_hover.Hover(viewer, self._thing, box_edges, self._name_at)
        self.labels = exploded_labels.PartLabels(viewer, self._step)
        self.card = exploded_card.Card(viewer)
        self._clicked = None        # (part, unit) that the last click was on
        self._material = None       # and the material there
        self._piece = None          # the one piece that was chosen in the parts tree
        self._outlined = ()         # and all materials of what was chosen there
        self.tree = None            # parts_tree.PartsTree, once it was asked for
        self._small = None, ()      # the small thing there and its triangles, if it is one
        self._entry = {}            # and the CFG entry that places it
        self._slope = ()            # and part_ground.lines about it
        self._spot = (), None       # the placements it may be of, the point: clicked_place.hit
        self._sought = None         # _marks of the view before this one, until the next click
        self._content = None, None  # what the card is about, what it says then
        self._about = None          # asset_facts.Facts of the object, once read
        self._asked = self._heard = False       # whether the browser was, and answered

    def _first_direction(self):
        """Floors for buildings, which both games keep in folders of that name
        (and for a scene of several objects); anything else opens outward."""
        path = getattr(self.viewer.model, "source_path", "").replace("\\", "/").lower()
        return OUTWARD if "/graphics/" in path and "/buildings/" not in path else LAYERS

    def build(self, parent, frame_style, label_style, button_style, paint):
        """The control in *parent*; it takes no room until it is shown. *paint*:
        gives a menu the theme's colours."""
        holder = ttk.Frame(parent, style=frame_style)
        holder.pack(side="left")
        self.frame = ttk.Frame(holder, style=frame_style)
        ttk.Frame(holder, width=1, height=1, style=frame_style).pack(side="left")
        self.control = ExplodeControl(
            self.frame, self.choose, self.turn, self.put_together, label_style, button_style)
        self.direction = self._first_direction()
        self.control.show(0.0, self.direction)
        self.viewer._tip(self.control.slider, SLIDER_TIP)
        self.viewer._tip(self.control.directions, DIRECTION_TIP)
        self.viewer._tip(self.control.button, "Put the model together again")
        self.turntable.build(self.frame, button_style)
        self.shows.build(self.frame, button_style, paint)
        button = ttk.Button(self.frame, text="Parts", width=6, style=button_style,
                            command=self._switch_tree)
        button.pack(side="left", padx=(4, 0))
        self.viewer._tip(button, parts_tree.TIP)

    # -- what the user does ----------------------------------------------
    def shown(self):
        """The switch in the View menu, or E, was used."""
        viewer = self.viewer
        if not viewer.show_exploded.get():
            self.frame.pack_forget()
            self.turntable.switch(False)
            self.shows.stop()
            self._opens_itself = False
            self.put_together()
            self.show_card()
            self.show_tree()
            return
        if viewer._gl_failed:
            viewer.show_exploded.set(False)
            viewer._flash_hint(NO_CARD)
            return
        self.frame.pack(side="left")
        self._ask_facts()
        self.dust.load()
        self.show_card()
        self.show_tree()
        if viewer.explosion is not None:
            self.choose(viewer.explosion.opens_to)
        else:
            self._opens_itself = True
            self._prepare()

    def choose(self, amount):
        """Take the model apart by *amount*, 0 to 1."""
        self.amount = amount
        self.control.show(amount, self.direction)
        self.film.go_home()
        if amount:
            self._opens_itself = False
            self._prepare()
        if self.viewer.explosion is not None:
            self.viewer.explosion.open_to(amount)
            self._draw()

    def turn(self, direction):
        if direction != self.direction:
            self.direction, self._yaw = direction, self.viewer.yaw
        self._forget()              # the floors of one direction are not the other's
        _diag("exploded view turned", direction=direction)
        if self.viewer.explosion is not None:
            explosion = self.viewer.explosion
            alone = explosion.part is not None
            explosion.turn_to(direction, self._yaw)
            if alone:                   # it shows all parts again
                self.choose(self._before)
            self._draw()

    def put_together(self):
        """Close the model, with what was opened alone or moved by hand."""
        self._forget()
        if self.viewer.explosion is not None:
            self.viewer.explosion.open_alone(None)
            self.viewer.explosion.put_back()
            self.viewer.explosion.show_hidden()
            self.viewer.explosion.peel(0)
        self.choose(0.0)

    def peel(self, by):
        """Take one more floor off the building (*by* 1), or put one back (-1). False
        where there are no floors."""
        explosion = self.viewer.explosion
        if explosion is None or not self.viewer.show_exploded.get():
            return False
        if explosion.part is None and explosion.way.floors:
            explosion.peel(explosion.peeled.number + by)
        most = explosion.peeled.most if explosion.way.floors else 0
        self.viewer._flash_hint(FLOORS_OFF.format(explosion.peeled.number, most + 1)
                                if most else NO_FLOORS)
        self._draw()
        return bool(most)

    def let_go(self):
        """Nothing is clicked any more."""
        self._forget()
        self.viewer.select_material(None)
        self.show_card()
        self._draw()

    def open_there(self, *place):
        """Open the *place* that ``Explosion.open_alone`` takes, and tell how to
        get back."""
        explosion = self.viewer.explosion
        if explosion.part is None:
            self._before = explosion.target
        self._follow(*place[3:])
        explosion.open_alone(*place)
        self._opened_inside()

    def open_alone(self, x, y):
        """A double click: open the part or floor at (*x*, *y*) alone, or go back
        out. False when there is nothing to do."""
        explosion = self.viewer.explosion
        if explosion is None or not self.viewer.show_exploded.get():
            return False
        number = exploded_hand.number_at(self.viewer, x, y)
        if number is None:
            return self._back()
        inside = explosion.next_inside(number)
        if inside is not None:
            if explosion.part is None:
                self._before = explosion.target
            self._follow(*inside[3:])
            explosion.open_alone(*inside)
            return self._opened_inside()
        return self._back(explosion.place_of(explosion.split.piece_with(number)))

    def _back(self, place=None):
        """One step out of a piece or a small thing that is alone, else ``_step``."""
        return (self._opened_inside() if self.viewer.explosion.back_inside()
                else self._step(place))

    def _opened_inside(self):
        explosion = self.viewer.explosion
        self._forget()
        self.viewer.select_material(None)
        self.viewer._flash_hint(HOW_BACK)
        self.choose(1.0)
        _diag("exploded view inside a part", part=explosion.part, unit=explosion.unit,
              piece=explosion.piece, thing=sorted(explosion.shown_things))
        return True

    def _step(self, place):
        """Go to what is opened alone after *place* (part, unit) was chosen."""
        explosion = self.viewer.explosion
        part, unit = explosion.next_alone(place)
        if (part, unit) == (explosion.part, explosion.unit):
            return False
        if explosion.part is None:
            self._before = explosion.target
        explosion.open_alone(part, unit)
        self._forget()
        if part is not None:
            self.viewer.select_material(None)       # of the click before this one
            self.viewer._flash_hint(HOW_BACK)
        self.choose(self._before if part is None else 1.0)
        _diag("exploded view of one part", part=part, unit=unit)
        return True

    def go_back(self):
        """Esc: one step back out of what is open alone, or let go of what was
        clicked. False when there is nothing to go back from."""
        explosion = self.viewer.explosion
        if explosion is None or not self.viewer.show_exploded.get():
            return False
        if explosion.part is not None:
            return self._back()
        if self._clicked is None:
            return False
        self._forget()
        self.viewer.select_material(None)
        self.show_card()
        return True

    def clicked(self, material):
        """A click was on *material*, None beside the model: the card tells about
        the part or floor there. What the click selects: the material, or None
        when the same thing was clicked twice."""
        explosion, gl = self.viewer.explosion, self.viewer._gl
        before = self._clicked, self._entry, self._small[0], self._piece
        self._forget()
        again = material == self.viewer.selected_material
        if explosion is None or not self.viewer.show_exploded.get():
            return None if again else material
        # Before the first frame that numbers the pieces, a click tells none.
        if material is not None and gl.picked_piece is not None:
            number, point = gl.picked_piece, gl.picked_point
            self._spot = clicked_place.hit(
                self.viewer.model, explosion.split, number, material,
                point and explosion.home_point(number, point), self.viewer.bones_now())
            self._hit(number, material, self._spot[0])
            now = self._clicked, self._entry, self._small[0], self._piece
            # All of a small thing is one, and so is a wall in the air.
            again = again or now[2:] != (None, None)
            if again and now == before:
                self._forget()
            elif explosion.flying(number) is not None:
                self.viewer._flash_hint(PUSH_IT)
        self.show_card()
        return material if self._clicked else None

    def _forget(self):
        """What was clicked, here or in the view before this one, counts no more."""
        self._clicked = self._sought = self._piece = None
        self._entry, self._slope, self._outlined = {}, (), ()
        self._small, self._spot = (None, ()), ((), None)

    def _hit(self, number, material, places):
        """What is clicked is the *material* of *number*, a piece or a small thing, which is
        of one of *places* (clicked_place.hit)."""
        explosion, model = self.viewer.explosion, self.viewer.model
        split = explosion.split
        self._clicked, self._material = self._thing(split.piece_with(number)), material
        if split.piece_with(number) != number:
            self._small = number, split.things.triangles_of(number)
        else:
            self._piece = explosion.flying(number)
        self._entry = clicked_place.entry(model, places)
        self._slope = part_ground.lines(model, material, places)

    def _thing(self, piece):
        """The (part, unit) that a click on *piece* means: the whole part until
        the parts open, then the unit."""
        explosion = self.viewer.explosion
        part, unit = explosion.place_of(piece)
        whole = set(explosion.held_with(piece)) == set(explosion.way.group.parts[part])
        return part, None if whole or len(explosion.way.group.units[part]) == 1 else unit

    # -- the parts tree -----------------------------------------------------
    def _switch_tree(self):
        self.viewer.show_parts_tree.set(not self.viewer.show_parts_tree.get())
        self.show_tree()

    def show_tree(self):
        """Show the parts tree while it is switched on and the exploded view is, and let
        it follow the picture."""
        viewer = self.viewer
        if not (viewer.show_exploded.get() and viewer.show_parts_tree.get()):
            if self.tree is not None and self.tree.winfo_manager():
                self.hover.point(None)
                self.tree.grid_remove()
            return
        if self.tree is None:
            self.tree = parts_tree.PartsTree(viewer, self)
        if not self.tree.winfo_manager():
            self.tree.grid(row=0, column=2, rowspan=4, sticky="nsew")
        self.tree.sync()

    def chosen_key(self, rows):
        """The key in *rows* of what was clicked, else of what is open alone, or None."""
        explosion = self.viewer.explosion
        if self._clicked is None:
            return None if explosion.part is None else self._key_alone()
        if self.clicked_thing is not None:
            return rows.key_of(self.clicked_thing)
        if self.clicked_piece is not None:
            return rows.key_of(self.clicked_piece)
        return (*self._clicked, None, None)

    def _key_alone(self):
        """What is open alone, as ``Explosion.open_alone`` takes it."""
        explosion = self.viewer.explosion
        return (explosion.part, explosion.unit, explosion.piece,
                next(iter(explosion.shown_things), None))

    def choose_row(self, rows, key):
        """A row of the parts tree was chosen: like a click on all of it. Where something
        else is open alone, this is instead."""
        if self.viewer.explosion.part is not None and self._key_alone() not in rows.chain(key):
            self.open_there(*key)
            return
        self._forget()
        self._take_row(rows, key)
        self.viewer.select_material(self._material)
        self.show_card()
        self._draw()

    def _take_row(self, rows, key):
        """What is clicked is all of *key*, a row of the PartRows *rows*."""
        materials, (part, unit, piece, thing) = rows.materials(key), key
        self._clicked = part, unit
        self._material, self._outlined = materials[0], frozenset(materials)
        if thing is None:
            self._piece = piece
        else:
            self._small = thing, rows.explosion.split.things.triangles_of(thing)

    def open_row(self, key):
        """A row was double-clicked: open it alone, or go back when it is already."""
        if key == self._key_alone():
            self._back()
        else:
            self.open_there(*key)

    def show_row(self, rows, key, shown):
        """The eye of a row: draw it again (*shown*) or not."""
        explosion, numbers = self.viewer.explosion, rows.pieces(key)
        if shown:
            explosion.unhide(numbers)
        else:
            explosion.hide(numbers)
        self._draw()

    # -- the card -----------------------------------------------------------
    def _ask_facts(self):
        """Let the browser read what the game says about the object, once."""
        if not self._asked and self.viewer.on_facts is not None:
            self._asked = True
            self.viewer.on_facts(self._told)

    def _told(self, facts, people=None):
        self._about, self._heard = facts, True
        self.labels.people = people
        self._content = None, None      # the card may say that there is nothing
        self._call_object()
        if not self.viewer._destroyed:
            if not self._busy():
                self.show_card()
            if self.viewer.explosion is not None:
                self._frame_camera()
            self._draw()            # the names make room for it

    def show_card(self):
        """What was clicked, else what is open alone, else the whole object."""
        viewer, content = self.viewer, None
        if viewer.show_exploded.get() and viewer.show_part_facts.get():
            explosion, place = viewer.explosion, self._clicked
            if place is None and explosion is not None and explosion.part is not None:
                place = explosion.part, explosion.unit
            about = (place, self._clicked and (self._material, repr(self._entry), self._slope),
                     self.clicked_thing, self._piece_told(), self._outlined,
                     self._about, explosion,
                     explosion and explosion.direction)
            if about != self._content[0]:       # it is asked for every frame
                self._content = about, self._say(place)
            content = self._content[1]
        self.card.show(content)

    def _say(self, place):
        """The card's title, description and lines."""
        explosion, about = self.viewer.explosion, self._about
        if place is not None:
            return self._about_place(*place)
        if explosion is None and not self._heard:
            return None
        cfg = getattr(self.viewer.model, "source_path", "")
        found = [clicked_facts.file_line("CFG", cfg)] if cfg.lower().endswith(".cfg") else []
        room = ()
        if found:           # a scene has the areas of all its objects
            room = (*part_facts.build_area(self.viewer.model), *ifo_facts.lines(
                self.viewer.model, explosion.split.boxes if explosion else ()))
        more = ()
        if found and self.viewer.has_file is not None:
            game, read = self.viewer.engine_files
            more = object_files.lines(cfg, game, self.viewer.has_file, read)
        if about is None:
            description, told, entry = NO_ENTRY if self._heard else "", (), ()
        else:
            description, told, entry = about.description, goods_line.of(about), about.entry
        shape = *self._measured(part_facts.MEASURED if about else ()), *room
        if not told:            # not only shut sections
            told = [line for line in shape if line[0] in part_facts.AT_ONCE]
            shape = [line for line in shape if line not in told]
        sections = (("Asset", entry), ("Model", shape), ("Files", (*found, *more)))
        return self._called(), description, (*told, *chain.from_iterable(
            (exploded_card.GAP, exploded_card.Section(name), *lines)
            for name, lines in sections))

    def _called(self):
        """What the card calls the object: as the game does, else after its file."""
        return (self._about.name if self._about else "") or part_titles.headline(
            self.labels.object_title())

    def _measured(self, wanted=()):
        """What the whole model measures, only the lines *wanted* if any."""
        explosion = self.viewer.explosion
        if explosion is None:
            return ()
        return tuple(line for line in self.labels.facts(range(len(explosion.split.boxes)))
                     if not wanted or line[0] in wanted)

    def _piece_told(self):
        """The one piece that the card is about: chosen, or alone while nothing is."""
        explosion = self.viewer.explosion
        if self._clicked is not None or explosion is None:
            return self.clicked_piece
        return explosion.piece

    def _about_place(self, part, unit):
        group, split = self.viewer.explosion.way.group, self.viewer.explosion.split
        pieces = group.parts[part] if unit is None else group.units[part][unit]
        floor, piece = pieces, self._piece_told()
        if piece is not None:
            pieces = [piece]
        inside = unit is not None and len(group.parts) > 1
        walls = ()
        if unit is not None and (self.direction == LAYERS
                                 or self.viewer.explosion.way.by_floor):
            walls = part_facts.origin(split, pieces),
        title = self.labels.title((part, unit))
        within = self.labels.title((part, None)) if inside else ""
        places = title, within
        if piece is not None:
            title = self.labels.title_of_piece(piece, floor)
            within = part_titles.on(title, places)
        # Open alone or chosen in the parts tree, all of its materials are meant.
        if self._clicked is None or len(self._outlined) > 1 and self.clicked_thing is None:
            return title, self._whose(title, within), piece_card.lines_alone(
                self.labels.file_of(pieces), walls, self.labels.facts(pieces),
                clicked_facts.first_textures(self.viewer.model, self.labels.materials(pieces)))
        return self._about_clicked(pieces, title, within, places, walls)

    def _about_clicked(self, pieces, title, within, places, walls):
        """The very thing under the mouse, not only the *pieces* it is on, which are called
        *title*: a barrel, or one surface of a floor."""
        labels, viewer, material = self.labels, self.viewer, self._material
        path = clicked_facts.model_file(viewer.model, material)
        file = labels.short_name(path)
        here = 0 if labels.several_files(pieces) else labels.triangles_of(pieces)
        split = viewer.explosion.split
        box = box_around(split.boxes[piece] for piece in pieces) if here else None
        if self.clicked_thing is not None:
            title, walls = labels.title_of_small(self.clicked_thing, material), ()
            within = part_titles.on(title, places)
            here, box = len(self._small[1]), viewer.explosion.thing_box(self.clicked_thing)
        elif file and file != labels.file_of(pieces):
            title = labels.title_of_file(file)
            within = part_titles.on(title, places)
        surface = "" if self.clicked_thing is not None else (       # of which all is outlined
            labels.title_of_surface(material, pieces, title))
        if surface:
            here, box = part_facts.surface_triangles(viewer.model, split, pieces, material), None
            within = part_titles.on("", places if labels.is_object(title) else (title, *places))
            title = surface
        levels = viewer.lods_of(path) if viewer.lods_of and path else ()
        groups = clicked_facts.groups(
            viewer.model, material, self._entry, here, levels, viewer.bones_now(),
            (getattr(viewer, "engine_files", None) or (None, None))[1])
        measures = (part_facts.size(box, 2), *walls) if box else walls
        return title, self._whose(title, within), piece_card.lines(
            groups, measures, self._slope, clicked_facts.textures(viewer.model, material))

    def _whose(self, title, within):
        """*within*, or the object where that says no more than the *title* does:
        "heavy_06" alone tells little."""
        own = self._called() if self._about else ""
        return (f"part of {own}" if own and own != title and (not within or within in title)
                else within)

    def _call_object(self):
        """Let the names use the object's own, once that is known."""
        path = getattr(self.viewer.model, "source_path", "").replace("\\", "/")
        about = self._about
        others = [line[1] for line in about.entry if line[0] == ASSET_NAME] if about else ()
        self.labels.call(PurePosixPath(path).stem, about.name if about else "", others,
                         on_land=self._first_direction() == LAYERS, path=path)

    def moved_by_hand(self):
        """The hand let go: the shadows and the depth hold the part there too."""
        self._hold_scene()
        self._draw()

    def lines(self):
        """For the next frame: the lines from where the parts were to where they
        are, those to the names, the edges where walls were cut, and the frame of
        what was clicked."""
        explosion, on = self.viewer.explosion, self._names_on() and self.shows.scan is None
        if explosion is None:
            return (), (), (), ()
        cut = self.viewer.slicing.shape()
        names = self._arranged_names(explosion, on, cut)
        if not on:
            return (), names, (), ()
        cuts = {number for _cuts, own in explosion.split.stories.values() for number in own}
        shown = (explosion.stands if cuts.isdisjoint(explosion.turns)
                 else explosion.version), cut
        guides = edges = ()
        if not explosion.flies:     # else a line to every piece in the air, and on every wall
            guides = explosion.guides({*self.labels.named(), *self._marked()})
            if self._cut_lines[0] != shown:
                edges = cut_edges.lines(self._edges, explosion)
                self._cut_lines = shown, (edges if cut is None
                                          else slice_plane.rest_of(cut, edges))
            edges = self._cut_lines[1]
        frame, framed = [], {self.clicked_thing} - {None} or explosion.shown_things
        if explosion.lifted or explosion.flies:
            pass            # it stands out by itself, and an effect is no place for frames
        elif framed:        # a violin's bow alone is a dark line in a dark picture
            frame = [edge for one in framed for edge in box_edges(explosion.thing_box(one))]
        elif self.clicked_piece is not None:
            frame = box_edges(explosion.piece_box(self.clicked_piece))
        elif self._clicked is not None:
            frame = self._frame_of(*self._clicked)
        if cut is not None:
            guides, frame = (slice_plane.rest_of(cut, lines) for lines in (guides, frame))
        return guides, names, edges, frame

    def _arranged_names(self, explosion, on, cut):
        """The lines to the names. What hangs in the air has none: while only that moves,
        the names stay where they are."""
        viewer, things = self.viewer, {thing: material for thing, material in (
            (self.hover.thing, self.hover.material),
            (self.clicked_thing, self._material)) if thing is not None}
        projection, view, _scale = viewer._gl._camera(viewer)
        depends = (explosion, explosion.stands, explosion.target, on, cut, self.card.size(),
                   self._marked(), tuple(projection), tuple(view), viewer.canvas.winfo_width(),
                   viewer.canvas.winfo_height(), self.labels.changes, viewer.colors)
        if self._name_lines[0] != depends or things or explosion.lifted or self.labels.moving:
            found = self.labels.arrange(on, self.card.size(), self._marked(), cut, things)
            self._name_lines = (None if things else depends), found
        return self._name_lines[1]

    def _frame_of(self, part, unit):
        """The twelve edges around a part or unit where it is now."""
        return box_edges(self.viewer.explosion.box_of(part, unit))

    def chosen_pieces(self):
        """The pieces of what was clicked: its outline leaves out the same material
        on other floors. None for the whole material."""
        explosion = self.viewer.explosion
        if (self._clicked is None or explosion is None
                or self.viewer.selected_material != self._material):
            return None
        if self.clicked_thing is not None:
            return frozenset((self.clicked_thing,))
        if self.clicked_piece is not None:
            return frozenset((self.clicked_piece,))
        part, unit = self._clicked
        group = explosion.way.group
        return frozenset(group.parts[part] if unit is None else group.units[part][unit])

    def chosen_materials(self):
        """All materials of the small thing that was clicked or of what was chosen in the
        parts tree, () for the one clicked."""
        if self.chosen_pieces() is None:
            return ()
        if self._outlined:
            return self._outlined
        if self.clicked_thing is None:
            return ()
        return frozenset(model_triangles.materials_of(self.viewer.model.triangles, self._small[1]))

    @property
    def clicked_thing(self):
        """The number of the small thing that was clicked, None for a larger part."""
        return None if self._clicked is None else self._small[0]

    @property
    def clicked_piece(self):
        """The piece that was chosen in the parts tree, None for a larger part."""
        return None if self._clicked is None else self._piece

    def _names_on(self):
        viewer = self.viewer
        return bool(viewer.show_exploded.get() and viewer.show_part_names.get()
                    and not self._films)

    # -- one view after another (view_state) ------------------------------
    def state(self):
        """What another view of the same asset needs, None while it is off."""
        if self.control is None or not self.viewer.show_exploded.get():
            return None
        explosion = self.viewer.explosion
        alone = explosion is not None and explosion.part is not None
        return Kept(
            amount=self._before if alone else self.amount,
            inside=self.amount if alone else self._inside, direction=self.direction,
            yaw=self._yaw, framing=self._framing, frames_whole=self._frames_whole,
            told=(self._about, self.labels.people) if self._heard else None,
            marks=self._marks())

    def _marks(self):
        """What is open alone and what was clicked, a same_piece.Mark or None each. What this
        view got from the one before goes on as it was: a LOD without it does not lose it."""
        if self._sought is not None:
            return self._sought
        explosion, model, alone, clicked = self.viewer.explosion, self.viewer.model, None, None
        if explosion is not None and explosion.part is not None:
            alone = same_piece.mark(model, explosion, self._key_alone())
        if self._clicked is not None:
            key = *self._clicked, self.clicked_piece, self.clicked_thing
            clicked = same_piece.mark(model, explosion, key,
                                      None if self._outlined else self._material, *self._spot)
        return alone, clicked

    @staticmethod
    def _found_again(marks, model, explosion):
        """The same_piece.Found of each of *marks* in *explosion*, None for what is not there."""
        return [mark and same_piece.find(mark, model, explosion) for mark in marks]

    def restore(self, kept):
        """Go on as the view that gave *kept* (``state``): open at once, same camera, a row
        goes where it went there, also when the camera was turned since, the same is clicked."""
        if self.control is None:
            return
        self._forget()
        self.amount, self._inside, self._sought = kept.amount, kept.inside, kept.marks
        self.direction, self._yaw = kept.direction, kept.yaw
        self._framing, self._frames_whole = kept.framing, kept.frames_whole
        self.viewer.show_exploded.set(True)
        self.frame.pack(side="left")
        self.control.show(self.amount, self.direction)
        if kept.told is None:
            self._ask_facts()
        else:
            (self._about, self.labels.people), self._asked, self._heard = kept.told, True, True
        self._at_once = True
        explosion = self.viewer.explosion
        if explosion is None:
            self._prepare()
        else:                       # it was given the state of a moment ago before
            explosion.turn_to(self.direction, self._yaw)
            self._go_on(self._found_again(self._sought, self.viewer.model, explosion))

    def is_coming(self):
        """Whether this view goes on from another one and does not look like that yet."""
        return self._at_once

    def _go_on(self, found):
        """Look like the view before this one: open what was open alone there, and click on
        what was clicked; *found*: the same_piece.Found of ``_sought``, None for what is not
        here."""
        viewer, explosion, marks = self.viewer, self.viewer.explosion, self._sought
        alone, clicked = found
        if alone is not None:
            self._before, self.amount = self.amount, self._inside
            self.control.show(self.amount, self.direction)
            self._follow(alone.key[3])
        explosion.open_alone(*(alone.key if alone is not None else (None,)))
        explosion.open_to(self.amount, at_once=True)
        if clicked is not None and clicked.material is None:
            self._take_row(PartRows(explosion, self.labels, viewer.model.triangles), clicked.key)
        elif clicked is not None:
            self._hit(clicked.number, clicked.material, clicked.places)
        self.show_card()
        self._make_room(True)       # for the card, which stood there before
        self._frame_camera()
        if marks[1] is not None:
            viewer.select_material(None if clicked is None else self._material)
        if any(mark is not None and one is None for mark, one in zip(marks, found)):
            viewer._flash_hint(NOT_HERE)
        self._draw()

    # -- frames -----------------------------------------------------------
    def before_frame(self):
        """Move the pieces on to this moment, and the camera with them."""
        explosion, renderer = self.viewer.explosion, self.viewer._gl
        self.turntable.before_frame()
        self.shows.before_frame()
        if explosion is not None:
            out = self.clicked_piece if self.clicked_thing is None else self.clicked_thing
            projection, view, _scale = renderer._camera(self.viewer)
            explosion.lift(out, (view[2], view[6], view[10]), picked_up.eye_of(projection, view),
                           self._at_once)
        self._moving = explosion is not None and explosion.step(plays=self.viewer.play.get())
        if explosion is not None:
            rise = explosion.rise if explosion.rise and explosion.rise.opens else None
            if self.film.plays:
                self.shot.skip(rise)
            elif self.shot.step(rise):
                self._moving = True
        self._feel_weight()
        if self._make_room(self._moving):
            self._moving = True
        if explosion is not None and self._follow() or self._moving:
            self._frame_camera()
        self._films = (self.film.step(explosion.flight, explosion.flown)
                       if explosion is not None else self.film.step())
        if explosion is not None and not renderer.pieces_numbered():
            renderer.number_pieces(self._numbers)   # also after the card was lost

    def _feel_weight(self):
        """Dust where something breaks loose or lands, and a little bump for the latter."""
        now, explosion = time.perf_counter(), self.viewer.explosion
        flight = explosion.flight if explosion is not None else None
        moves = hasattr(flight, "pushes")       # it is taken apart
        self.thud.game = self.dust.game
        if explosion is not None and self.dust.game is not None:
            explosion.game = self.dust.game
        seconds = 0.0 if self._stepped is None else min(LONGEST_STEP, now - self._stepped)
        if explosion is not None:
            for body in self.dust.step(explosion, seconds):
                if not self.viewer.show_dust.get():
                    continue
                if explosion.flight is None:
                    self.thud.hit(body.box.diagonal / box_around(explosion.split.boxes).diagonal)
                elif body.hard >= FELT:
                    self.thud.slam(SLAMS * body.hard ** LIGHTER, moves)
            for body in self.dust.popped if self.viewer.show_dust.get() else ():
                self.thud.hit(KICK * body.box.diagonal / box_around(
                    explosion.split.boxes).diagonal)
        self.thud.rumble(flight.rumbles(explosion.flown)
                         if flight is not None and self.viewer.show_dust.get() else 0.0, moves)
        # While time stands after a large blow the picture does not swing either.
        bumps = self.thud.step(seconds * (flight.runs(explosion.flown) if flight else 1.0))
        self._stepped = now if self._moving or bumps or self.dust.busy else None

    def _follow(self, *more):
        """Look where the small things are now that the view tells of, and *more*; True
        when the camera has to move for that."""
        explosion = self.viewer.explosion
        if explosion.split.things is None:
            return False
        if self._tracker[0] is not explosion:
            self._tracker = explosion, ThingTracker(
                self.viewer.model, explosion.split.things, explosion.split.copies)
        wanted = {self.clicked_thing, self.hover.thing, *explosion.shown_things, *more}
        return explosion.follow(self._tracker[1].boxes(
            wanted - {None}, self.viewer.bones_now()))

    def _marked(self):
        """The (part, unit) that the mouse is over and that was clicked."""
        return [thing for thing in (self.hover.over, self._clicked) if thing]

    def name_tags(self):
        """The names for the next frame, after ``lines`` found their places."""
        return self.labels.tags(self._marked()) if self.viewer.explosion is not None else []

    def _name_at(self, x, y):
        return self.labels.at(x, y) if self.viewer.explosion is not None else None

    def pressed_name(self, event):
        """Whether the press was on the name of a part, which is then opened."""
        return (self.viewer.explosion is not None
                and self.labels.pressed(event.x, event.y, event.time))

    def after_frame(self):
        """Keep drawing until the pieces have arrived, and while it turns."""
        if self.viewer.explosion is not None:
            self._at_once = False
        if not self._busy():
            self.show_card()
        self.show_tree()
        self.turntable.after_frame()
        self.shows.after_frame()
        goes_on = (self._moving or self.labels.moving or self._stepped is not None or self._films
                   or self._card_has_come())
        self._rest.follow(goes_on)
        if self.hangs:
            self.viewer._schedule_anim()
        if goes_on and not self.viewer.is_moving():
            self._draw()

    @property
    def hangs(self):
        """Whether pieces hang in the air: they move all the time while the picture plays."""
        explosion = self.viewer.explosion
        return explosion is not None and explosion.hangs

    def _busy(self):
        """Whether the card has to wait: making its window takes longer than a frame, so
        not while the parts are looked for or fly."""
        return bool(self.viewer.show_exploded.get() and (self._moving or self._wait is not None))

    def framed(self, whole):
        """The camera was set to the closed model (*whole*), or to a part of it
        where that is now."""
        viewer, self._frames_whole = self.viewer, whole
        if whole:
            self._home = (list(viewer.scene_center), viewer.scene_radius)
            self._framing = UNCHANGED
            if viewer.explosion is not None:
                self._frame_camera()

    def _frame_camera(self):
        """Let the picture, its depth and its shadows hold the open model."""
        viewer = self.viewer
        low, high = viewer.explosion.grown()
        self._laid_out = _reaching(self._home, low, high)
        # The closed model need not stand around the camera's centre: nobody sees
        # that until the camera is close to one thing.
        close = viewer.explosion.looks_close
        stands = [now - moved for now, moved in zip(viewer.center, self._framing[0])]
        shift = tuple((a + b) * 0.5 + close * (home - at) for a, b, home, at in zip(
            low, high, viewer.explosion.home_middle, stands))
        self._hold_scene()
        if self._frames_whole:
            grown, shift = self._picture_growth(stands, shift)
            left, right = self._taken()
            aside = (left - right) / 2
            old_shift, old_grown, old_aside = self._framing
            viewer.pan[0] += aside - old_aside
            viewer.center = [value + new - old for value, new, old in zip(
                viewer.center, shift, old_shift)]
            viewer.radius *= grown / old_grown
            if viewer._projection_bounds:
                viewer._projection_bounds = tuple(
                    value * grown / old_grown for value in viewer._projection_bounds)
            self._framing = shift, grown, aside

    def _make_room(self, moving):
        """Let the room beside the model follow the card and the names. While no piece
        moves it goes on to where it was going, or a click would move the camera; only
        a card that comes where none was, as after an opening, gets its room."""
        explosion, width = self.viewer.explosion, self.viewer.canvas.winfo_width()
        if explosion is None or not explosion.amount:
            self._beside = None
        elif moving or self._beside is None:
            names = self.labels.room(explosion) if self._names_on() else 0
            self._beside = self.card.size()[0], names
        elif self._card_has_come():
            self._beside = self.card.size()[0], self._beside[1]
        return self._room.step(self._beside, width)

    def _card_has_come(self):
        """Whether the card stands there and the model has made no room for it yet."""
        return bool(self._beside and not self._beside[0] and self.card.size()[0])

    def _taken(self):
        """How many pixels the card takes on the left and the names on the right,
        as far as the model is open."""
        explosion = self.viewer.explosion
        opened = min(1.0, explosion.amount / explosion.opens_to)
        return tuple(side * opened for side in self._room.pixels(
            self.viewer.canvas.winfo_width()))

    def _hold_scene(self):
        """Let the depth and the shadows reach every piece where it is now. Not what bursts
        off the walls in Layers: the shadows of all the rest would get coarse for that."""
        viewer = self.viewer
        now = box_around(viewer.explosion.reaches())
        home = box_around(viewer.explosion.split.reaches)
        viewer.scene_center, viewer.scene_radius = _reaching(
            self._home, [a - b for a, b in zip(now.low, home.low)],
            [a - b for a, b in zip(now.high, home.high)])

    def laid_out(self):
        """(the middle, the radius) of the model as its pieces are laid out, for the ground
        under them: what flies in or was moved by hand does not count."""
        return self._laid_out or (self.viewer.scene_center, self.viewer.scene_radius)

    def _picture_growth(self, centre, shift):
        """``(how much further away, the shift)`` of the camera for the open model to fill
        the picture, as it looks at it now; the first is under 1 when it can go nearer.
        *shift*: what brings the middle of the boxes to the picture's middle; what is near
        looks larger, so the picture's own middle is beside it."""
        viewer, explosion = self.viewer, self.viewer.explosion
        middle = [a + b for a, b in zip(centre, shift)]
        closed = self._seen(explosion.split.reaches, centre)
        opened = self._seen(explosion.arranged_boxes(), middle)
        away = viewer.framing_distance(self._home[1])
        size = picture_size(closed, away)
        if not size or not explosion.amount:
            return 1.0, shift
        part = min(1.0, explosion.amount / explosion.opens_to)
        size += (FILLS * PICTURE_EDGE - size) * part
        across, up = (part * value for value in picture_middle(opened, size))
        opened = [(x - across, y - up, nearer) for x, y, nearer in opened]
        return distance_for(opened, size) / away, tuple(
            a + b for a, b in zip(shift, self._in_model(across, up)))

    def _seen(self, boxes, around):
        """``(across, up, nearer)`` of the corners of *boxes* from *around*, in
        the model's own units; *across* as if what is free were a square, and from
        its middle."""
        viewer, square = self.viewer, self._square()
        beside = self._steps_aside() * square
        cos_spin, sin_spin = math.cos(viewer.yaw), math.sin(viewer.yaw)
        cos_tilt, sin_tilt = math.cos(viewer.pitch), math.sin(viewer.pitch)
        found, (at_x, at_y, at_z) = [], around
        for box in boxes:
            (low_x, low_y, low_z), (high_x, high_y, high_z) = box.low, box.high
            heights = [(y * cos_tilt, y * sin_tilt) for y in (low_y - at_y, high_y - at_y)]
            for x in (low_x - at_x, high_x - at_x):
                for z in (low_z - at_z, high_z - at_z):
                    across = (x * cos_spin - z * sin_spin) * square
                    depth = x * sin_spin + z * cos_spin
                    down, near = depth * sin_tilt, depth * cos_tilt
                    for up, nearer in heights:
                        nearer += near
                        found.append((across + beside * nearer, up - down, nearer))
        return found

    def _steps_aside(self):
        """How far the camera steps aside for the card and the names, as a share of its
        distance: what is nearer goes further across the picture by that."""
        perspective = getattr(self.viewer, "perspective", None)
        if perspective is not None and not perspective.get():
            return 0.0
        left, right = self._taken()
        return (left - right) * PICTURE_EDGE / max(1, self.viewer.canvas.winfo_height())

    def _square(self):
        """What makes the width that is free as wide as the picture is high."""
        canvas = self.viewer.canvas
        width = max(1, canvas.winfo_width() - sum(self._taken()))
        return max(1, canvas.winfo_height()) / width * FILLS / FILLS_ACROSS

    def _in_model(self, across, up):
        """The way in the model that ``_seen`` sees as *across* and *up*."""
        viewer, across = self.viewer, across / self._square()
        cos_spin, sin_spin = math.cos(viewer.yaw), math.sin(viewer.yaw)
        cos_tilt, sin_tilt = math.cos(viewer.pitch), math.sin(viewer.pitch)
        return (across * cos_spin - up * sin_tilt * sin_spin, up * cos_tilt,
                -across * sin_spin - up * sin_tilt * cos_spin)

    def _draw(self):
        self.viewer._note_input()       # waves and wind that rest play on
        self.viewer._schedule_drag_render()

    # -- finding the parts --------------------------------------------------
    def _prepare(self):
        """Find the parts beside the drawing: a large scene takes seconds."""
        if self.viewer.explosion is None:
            self.expect()
            if self._wait is None:
                self._say_at = time.monotonic() + SAY_AFTER
                self._look()

    def takes_long(self):
        """True once, when it is time to tell that finding the parts takes long."""
        late = self._say_at is not None and time.monotonic() >= self._say_at
        if late:
            self._say_at = None
        return late

    def say_finding(self):
        """Tell it in this picture, of its own parts or of those of the view behind it."""
        self.viewer._flash_hint(FINDING, FINDING_MS)

    def expect(self):
        """The View menu is open: begin already, the exploded view may be next. What
        is found waits for it; nothing changes in the picture."""
        if (self._worker is not None or self.viewer.explosion is not None
                or self.viewer._destroyed):
            return
        model, bones, marks = self.viewer.model, self.viewer.bones_now(), self._sought
        direction, yaw = self.direction, self.viewer.yaw if self._yaw is None else self._yaw
        bones = [list(matrix) for matrix in bones] if bones else None
        lights = self.viewer.posed_lights()
        search = self._search = parts_worker.Search()

        def failed(exc):
            if debug_tools is not None:
                debug_tools.exception("viewer", (type(exc), exc, exc.__traceback__),
                                      stage="exploded view",
                                      path=getattr(model, "source_path", ""))

        def work():
            # The drawing hands Python over with every call to the card, and
            # would get it back after 5 ms each time.
            interval = sys.getswitchinterval()
            sys.setswitchinterval(QUICK_SWITCH)
            try:
                with quick_load.undisturbed():
                    found = search.find(model, bones, direction, yaw, failed)
                    if found is None:
                        return          # the view is gone
                    explosion = found[0]
                    if explosion is None:
                        self._found = (None,) * 5
                        return
                    explosion.hang(model, _on_joints(model))
                    explosion.place(lights)
                    self._found = (*found,
                                   marks and (marks, self._found_again(marks, model, explosion)))
            except Exception as exc:  # noqa: BLE001 - the model stays together
                failed(exc)
                self._found = (None,) * 5
            finally:
                sys.setswitchinterval(interval)

        self._worker = threading.Thread(target=work, name="exploded view", daemon=True)
        self._worker.start()

    def _look(self):
        self._wait = None
        if self.viewer._destroyed:
            return
        if self.viewer._gl_failed:
            self.viewer._flash_hint(NO_CARD)
            return
        if self._found is None or self.viewer._gl is None:
            if not self.viewer._covered and self.takes_long():
                self.say_finding()
            self._wait = self.viewer.after(WAIT_MS, self._look)
            return
        found, self._found, self._worker = self._found, None, None
        if self._say_at is None and not self.viewer._covered:       # in the place of FINDING
            self.viewer._flash_hint(HOW_TO)
        self._use(*found)

    def _use(self, explosion, numbers, names, edges, again):
        """Take what the worker made; *again*: the ``_marks`` it looked for, what it found."""
        if explosion is None or not explosion.opens:
            self._at_once = False
            self.viewer._flash_hint(FAILED if explosion is None else ONE_PIECE)
            return
        viewer = self.viewer
        self._numbers, self._edges = numbers, edges
        self.labels.name(names)
        self._call_object()
        viewer.explosion = explosion
        if self._yaw is not None:           # chosen while the parts were looked for
            explosion.plans.look_from(self._yaw)
        explosion.direction = self.direction
        _diag("exploded view", parts=len(explosion.split.parts),
              pieces=len(explosion.split.boxes))
        if self._opens_itself:
            viewer._flash_hint(HOW_TO)
            self.choose(explosion.opens_to)
        elif self._at_once and self._sought is not None:
            marks, found = again or (None, None)
            self._go_on(found if marks is self._sought else self._found_again(
                self._sought, viewer.model, explosion))
        else:
            explosion.open_to(self.amount, self._at_once)
            self._frame_camera()
            self._draw()

    def close(self):
        """The view is destroyed."""
        if self._search is not None:
            self._search.stop()
        self._rest.close()
        self.turntable.close()
        self.hover.close()
        if self._wait is not None:
            try:
                self.viewer.after_cancel(self._wait)
            except TclError:
                pass
            self._wait = None
