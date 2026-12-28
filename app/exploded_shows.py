"""What the exploded view plays by itself: the hologram build-ups, the assembly
and what takes a building apart, both with all the weight that a house has; and what the film
camera plays, with these or alone.

Both are looks of the viewer, not something the games do, and only play when asked.
"""
from __future__ import annotations

import functools
import math
import threading
import time
import tkinter as tk
from tkinter import ttk

import assembly
import assembly_ways
import collisions
import debug_tools
import disassembly
import effect_wind
import film_camera
import film_shots
import flown_through
import front_side
import gun_crew
import held_people
import hologram
import loose_things
import manners
import moved_air
import open_middle
import passing_triangles
import rigid_bodies
import session_winds
import shelling
import subjects
from exploded_layers import ground_of
from exploded_layout import Box, box_around
from manner import PLAIN

HOLOGRAMS, ASSEMBLE, TAKE_APART = "Holograms", "Assemble", "Take apart"      # in the menu
CAMERA, FILMED = "Camera", "Film camera in the effects"
TIP = ("Plays an effect: the model appears as a hologram, is put together piece by piece, "
       "or is taken apart. A film camera goes along.")
# The pieces fly as far as the picture has room: this share of the way to the camera, that
# is the diagonal of a tall house. It stands much nearer to what is flat. Not under half the
# diagonal, or a look at one part alone would make them creep.
ROOM, LEAST_ROOM = 0.84, 0.5
_log = functools.partial(debug_tools.log, "viewer")
PICTURES, SPARE = 4, 0.08      # of the collisions in one picture, and seconds to spare
RAISED = 0.01           # of the model's diagonal over the ground: what starts higher is a floor
NOT_YET = "The parts are still being found. Try again in a moment."
FORGETS = 180.0         # seconds after which one wants to see all of the building again
NO_ROOM = "This building is not open from above: there is no way in."
LOOKS_INSIDE = "Still looking for a way in. Try again in a moment."
COMING = "The gun is on its way…"
SHOOTS = disassembly.SHELLED, disassembly.FIRE      # what needs a gun


class Shows:
    """The effects of one MeshViewer, asked before and after each frame."""

    filmed = True       # whether the film camera goes along, for the next model too

    def __init__(self, viewer, put_together):
        self.viewer, self._put_together = viewer, put_together
        self.button = None
        self._began = None          # when the hologram began to rise,
        self._build_up = hologram.BLUE      # and which one of hologram.STYLES it is
        self._order = None          # the name of the flight that waits until the model is closed
        self._held = False          # whether that waits until the camera is there
        self._holding = held_people.Holding()
        self._told = 0.0            # Explosion.flown when the game's own clock was last braked
        self._plays = None          # the name of the one that flies, and the way to the camera
        self._loose = None, []      # the Explosion whose loose_things were looked for, and they
        self._due = None            # the flight whose collisions are still to be worked out
        self._collider = None       # (the renderer, its program, what is still being made)
        self._bake = None           # (the flight, the rigid_bodies.Bake) that is under way
        self.guns = gun_crew.GunCrew(viewer)
        self._sides = None, None    # the split, and its front_side.Sides,
        self._seen = None, None, 0.0        # which model the camera went around, the room in it
                                    # that it flew through, and when it last filmed
        self._room_in = None, []    # the split, and [the open_middle.Room inside] once looked for
        self._awaits = None         # the name of the effect that waits until those are loaded
        self.scan = None            # hologram.Scan of this frame
        self._past = 0.0, 0.0       # how far small things reach below and above the pieces

    def build(self, bar, button_style, paint):
        """The button in *bar*; *paint* gives its menu the theme's colours."""
        self.button = ttk.Button(bar, text="Show ▾", width=7, style=button_style,
                                 command=lambda: self._open(paint))
        self.button.pack(side="left", padx=(4, 0))
        self.viewer._tip(self.button, TIP)

    def _open(self, paint):
        if self.viewer.explosion is not None:
            self._look_for_loose(self.viewer.explosion)
            self.guns.load(self.viewer.explosion.split, self.viewer.model.triangles)
        menu = tk.Menu(self.button, tearoff=False)
        for label, names, play in (
                (HOLOGRAMS, hologram.STYLES, lambda name: self.play_hologram(name=name)),
                (ASSEMBLE, assembly.STYLES, self.fly),
                (TAKE_APART, disassembly.STYLES, self.fly),
                (CAMERA, film_shots.ALONE, self.film)):
            own = tk.Menu(menu, tearoff=False)
            for name in names:
                own.add_command(label=name, command=lambda play=play, name=name: play(name))
            paint(own)
            menu.add_cascade(label=label, menu=own)
        menu.add_separator()
        menu.add_checkbutton(label=FILMED, variable=self.viewer.film_camera,
                             command=self.switch_film)
        paint(menu)
        menu.tk_popup(self.button.winfo_rootx(),
                      self.button.winfo_rooty() + self.button.winfo_height())

    def play_hologram(self, now=None, name=hologram.BLUE):
        self._build_up = name
        self._began = time.perf_counter() if now is None else now
        if self.viewer.explosion is not None:
            self._past = small_reach(self.viewer.explosion.split)
            if self.viewer.film_camera.get():
                self._film(film_shots.HOLOGRAMS[name]._replace(
                    seconds=hologram.STYLES[name].seconds))
        self.viewer._schedule_drag_render()

    def fly(self, name=assembly.MIDDLE_OUT):
        """Play the assembly or the taking apart *name*; an open model closes first."""
        if self.viewer.explosion is None:
            self.viewer._flash_hint(NOT_YET)
            return
        self._awaits = None
        if name in SHOOTS:
            self.guns.load(self.viewer.explosion.split, self.viewer.model.triangles)
            if self.guns.waits:
                self._awaits = name
                self.viewer._flash_hint(COMING)
                self.viewer._schedule_drag_render()
                return
        self.viewer.exploded.dust.load()
        self._put_together()
        self._order = name
        self._look_for_loose(self.viewer.explosion)
        self._have_collider()
        if self.viewer.film_camera.get():
            self._film_effect(name)
        self.guns.left()
        self.viewer._schedule_drag_render()

    def _film_effect(self, name, now=None):
        """The shot of that effect, from before the front of the building. The first time, and
        when nothing was filmed for a while, the camera goes once around it before that."""
        now = time.perf_counter() if now is None else now
        split = self.viewer.explosion.split
        room = self._inside(split)
        stage = stage_of(split)._replace(gun=self.guns.gun, room=room)
        sides = self._sides[1] if self._sides[0] is split else front_side.sides_of(
            (), stage.box, stage.ground)        # not known yet: the wide side in the sun
        seen, flown, last = self._seen
        self._seen = split, room, now
        self.viewer.exploded.film.play(
            film_shots.EFFECTS[name], stage,
            front=front_side.yaw(sides, self.viewer._gl._sun_dir),
            around=seen is not split or room is not flown or now - last > FORGETS)

    def _look_inside(self, explosion):
        """Find beside the drawing which side is the front of the model and whether it is open
        from above, once a model."""
        split = explosion.split
        if self._room_in[0] is split:
            return
        found, triangles = [], passing_triangles.Passing(self.viewer.model)
        self._room_in = split, found
        stage = stage_of(split)

        def look():
            room = None
            try:
                self._sides = split, front_side.sides_of(triangles, stage.box, stage.ground)
                room = open_middle.find(triangles, stage.box, stage.ground)
            finally:
                found.append(room)
        threading.Thread(target=look, name="open middle", daemon=True).start()

    def _inside(self, split):
        """The open_middle.Room in the model, None without one or while that is not known."""
        return self._room_in[1][0] if self._room_in[0] is split and self._room_in[1] else None

    def film(self, name):
        """Let the film camera play its shot *name* of the model as it is now."""
        if self.viewer.explosion is None:
            self.viewer._flash_hint(NOT_YET)
            return
        shot = film_shots.ALONE[name]
        if shot.inside and self._inside(self.viewer.explosion.split) is None:
            self._look_inside(self.viewer.explosion)
            self.viewer._flash_hint(NO_ROOM if self._room_in[1] else LOOKS_INSIDE)
            return
        self.viewer.exploded.turntable.switch(False)
        self._film(shot)
        if not self.viewer.explosion.amount:
            self.viewer.exploded.film.look_for_subject(self._subjects)
        self.viewer._schedule_drag_render()

    def _film(self, shot):
        """The film_shots.Shot *shot*, for its own time, of the model as it is now."""
        explosion = self.viewer.explosion
        opened = explosion.amount and not explosion.flies
        self.viewer.exploded.film.play(shot, stage_of(
            explosion.split, explosion.arranged_boxes() if opened else None)._replace(
                room=self._inside(explosion.split)), True)

    def _subjects(self):
        """The subjects.Subjects of the closed model."""
        split, model = self.viewer.explosion.split, self.viewer.model
        return subjects.find(
            split, model, self.viewer.exploded.labels.people_among(range(len(split.boxes))),
            [lamp["pos"] for lamp in getattr(model, "anno_lights", None) or ()])

    def switch_film(self):
        """The switch for the film camera was used."""
        Shows.filmed = bool(self.viewer.film_camera.get())
        if not Shows.filmed:
            self.viewer.exploded.film.go_home()
            self.viewer._schedule_drag_render()

    def stop(self):
        self._began = self._order = self._awaits = self.scan = None
        self.viewer.exploded.film.go_home()

    def _look_for_loose(self, explosion):
        """Find beside the drawing what hangs and what only stands there, once a model."""
        if self._loose[0] is explosion or explosion.split.things is None:
            return
        found = self._loose = explosion, []
        triangles = self.viewer.model.triangles

        def wanted():
            if self.viewer.explosion is not explosion:
                return None
            return not explosion.flies          # an effect needs all the time there is

        def look():
            found[1].append(loose_things.find(explosion.split, triangles, wanted=wanted))
        threading.Thread(target=look, name="loose things", daemon=True).start()

    def before_frame(self, now=None):
        """Go on to the moment *now*, before the pieces are moved."""
        if self._awaits is not None and not self.guns.waits:
            self.fly(self._awaits)
        explosion, film = self.viewer.explosion, self.viewer.exploded.film
        if explosion is not None:
            self._look_inside(explosion)
            self._have_collider()
            self._try_collider()
        if explosion is not None and explosion is self._loose[0] and self._loose[1]:
            explosion.loosen(self._loose[1].pop())
        if self._order is not None and explosion is not None:
            if explosion.target:            # the user opened it again meanwhile
                self._order = None
                film.go_home()
            # What is taken apart stands there until the camera is: it is worked out before that.
            elif not explosion.amount and (
                    self._order in disassembly.STYLES or not film.shows_round):
                toward = self._toward
                explosion.assemble(flight_of(
                    explosion.split, self._order, self.viewer.exploded.labels.people_among(
                        range(len(explosion.split.boxes))), self._room(), toward,
                    manners.of(getattr(self.viewer, "engine_files", None)), self.guns.gun,
                    self.guns.points(explosion.split)))
                self._plays, self._order = (self._order, toward), None
                self._due = getattr(explosion, "flight", None)
                if film.wants_way:
                    split, flown = explosion.split, explosion.flight
                    film.look_for_way(functools.partial(
                        flown_through.moved, self.viewer.model.triangles, split.piece_of, flown,
                        flown.stands, split.piece_with))
                self._held = explosion.waits = self._plays[0] in disassembly.STYLES
        flight = getattr(explosion, "flight", None) if self._plays else None
        if self._due is not None and (self._due is not flight or self._is_made()):
            if self._due is flight:
                self._collide(explosion)
            self._due = None
        if self._held and self._due is None and (film.there or flight is None):
            self._held = False
            if explosion is not None:
                explosion.waits = False
        if self._bake is not None:
            self._go_on(explosion, flight)
        session_winds.blow(effect_wind.gale(
            self._plays[0], explosion.flown, flight.calm, self._plays[1],
            getattr(self.viewer.model, "mirror_x", False)) if flight is not None else None,
            flight.air(explosion.flown) if flight is not None else moved_air.STILL)
        self._brake(explosion, flight)
        viewer = self.viewer
        self._holding.step(explosion, viewer.__dict__.get("_pose_steps_made"), viewer.model,
                           viewer.play.get(), viewer.exploded.labels.people_among)
        if getattr(self.viewer, "sound", None) is not None:
            self.viewer.sound.hush(1.0 if flight is None else there_of(explosion))
        self.scan = None
        if self._began is not None:
            now = time.perf_counter() if now is None else now
            self.scan = hologram.scan(max(0.0, now - self._began), *self._box(),
                                      self._build_up)
            if self.scan is None:
                self._began = None

    @property
    def _toward(self):
        """The unit level way (x, z) from the model to where it is filmed from."""
        side = self.viewer.exploded.film.side
        return math.sin(side), math.cos(side)

    def guns_now(self, now=None):
        """What gl_figures draws of the guns that shell the building, and of what they fire: the
        shells of the other effects too. *None* for these: the open game has none."""
        explosion = self.viewer.explosion
        flight = getattr(explosion, "flight", None)
        if explosion is None or self.guns.gun is None:
            return [], None
        flying = getattr(flight, "shots", None)
        shells = gun_crew.shells(self.guns.gun, (flying and flying(explosion.flown)) or ())
        self.guns.lies = None
        begins = self._order == disassembly.SHELLED and self.viewer.film_camera.get()
        fires = getattr(flight, "fires", ())
        if not begins and not (fires and self._plays):
            return [], shells
        toward = self._toward if flight is None else self._plays[1]
        stage = stage_of(explosion.split)
        return self.guns.drawn(*stage.shelled, toward, flight, explosion.flown,
                               time.perf_counter() if now is None else now), shells

    def gun_ground_now(self):
        """The gun_ground.Lies under the guns that guns_now gave last; None without guns."""
        return self.guns.lies

    def _have_collider(self):
        """Have the program for the collisions made beside the drawing, once for a renderer: it
        takes a third of a second, and the picture would stop for it at the first effect."""
        renderer = getattr(self.viewer, "_gl", None)
        if renderer is None or self._collider is not None and self._collider[0] is renderer:
            return
        gl = getattr(renderer, "gl", None)
        if gl is not None and gl.ready:
            gl.make_current()
            self._collider = renderer, None, rigid_bodies.begin_program(gl, _log)

    def _try_collider(self):
        """Use that program for the first time as soon as it is made."""
        if self._collider is None or self._collider[1] is not None or not self._is_made():
            return
        gl, begun = self._collider[0].gl, self._collider[2]
        program = begun and rigid_bodies.program_of(gl, _log, begun)
        if program:
            rigid_bodies.use_once(gl, program)
        self._collider = self._collider[0], program or 0, None

    def _is_made(self):
        """Whether the driver is done with that program, or there is none to wait for."""
        if self._collider is None or self._collider[2] is None:
            return True
        gl = self._collider[0].gl
        gl.make_current()
        return rigid_bodies.is_made(gl, self._collider[2])

    def _collide(self, explosion):
        """Have the card work out how the pieces hit each other, while the first still stand."""
        broken, renderer = getattr(explosion, "shards", None), getattr(self.viewer, "_gl", None)
        if broken is None or not hasattr(explosion.flight, "falls") or renderer is None:
            return
        self._have_collider()
        if self._collider is None:
            return
        gl = renderer.gl
        gl.make_current()
        self._try_collider()
        if not self._collider[1]:
            return
        hits = collisions.Collisions(explosion.split, explosion.flight, broken.cells,
                                     explosion.split.crowd)
        if hits.falls:
            broken.hits = hits
            self._drop_bake()
            self._bake = explosion.flight, rigid_bodies.Bake(
                gl, self._collider[1], hits.bodies, hits.keys, 0.0, assembly_ways.PULL,
                hits.seconds, hits.manner)

    def _go_on(self, explosion, flight):
        """Some more of it in this picture; all of it before the first one falls."""
        of, bake = self._bake
        if of is not flight:
            self._drop_bake()
            return
        self.viewer._gl.gl.make_current()
        hits = explosion.shards.hits
        # The building stands a moment longer rather than that the picture stops.
        explosion.waits = self._held or (
            flight.moment(explosion.flown) > min(hits.falls.values()) - SPARE)
        if bake.go_on(PICTURES):
            hits.ready(bake.film)
            self._bake, explosion.waits = None, self._held

    def _drop_bake(self):
        if self._bake is not None:
            self._bake[1].destroy()
            self._bake = None
            if self.viewer.explosion is not None:
                self.viewer.explosion.waits = self._held

    def _brake(self, explosion, flight):
        """In slow motion all that moves by itself is as slow as the pieces: who walks, smoke,
        flags, cloth, the sounds of events. Their clock counts from ``_anim_start``."""
        if flight is None:
            self._told = 0.0
            return
        now = explosion.flown
        went, self._told = max(0.0, now - self._told), now
        if went and self.viewer.play.get():
            self.viewer._anim_start += went * (1.0 - flight.runs(now))

    def after_frame(self):
        """Keep drawing while one plays, if the picture does not play anyway."""
        if ((self.scan is not None or self._order is not None or self._awaits is not None)
                and not self.viewer.is_moving()):
            self.viewer._schedule_drag_render()

    def _room(self):
        """The assembly_ways.Scene.size for the closed model as the camera frames it."""
        diagonal = box_around(self.viewer.explosion.split.boxes).diagonal
        away = (self.viewer.exploded.film.away
                or self.viewer.framing_distance(self.viewer._framed_radius))
        return min(diagonal, max(LEAST_ROOM * diagonal, ROOM * away))

    def _box(self):
        """The (low, high) of the model as it is now, open or closed."""
        if self.viewer.explosion is not None:
            box = box_around(self.viewer.explosion.boxes())
            down, up = self._past
            return ((box.low[0], box.low[1] - down, box.low[2]),
                    (box.high[0], box.high[1] + up, box.high[2]))
        return self.viewer.whole_extent()[:2]


def there_of(explosion):
    """The share of the building, by the size of its pieces, that has not faded now."""
    whole = left = 0.0
    for box, gone in zip(explosion.split.boxes, explosion.faded):
        size = box.diagonal ** 2
        whole, left = whole + size, left + size * (1.0 - gone)
    return left / whole if whole else 1.0


def small_reach(split):
    """How far the small things of *split* reach below and above its pieces: the
    spire of a tower is none of those."""
    pieces = box_around(split.boxes)
    whole = box_around([*split.boxes, *(split.things.boxes if split.things else ())])
    return pieces.low[1] - whole.low[1], whole.high[1] - pieces.high[1]


def reaches(split):
    """The box around each piece of *split* and all the small things that go with it, but for a
    crowd: people who walk about do not say how large a piece is."""
    found = [[box] for box in split.boxes]
    if split.things:
        for place, (host, box) in enumerate(zip(split.things.hosts, split.things.boxes)):
            if split.things.first + place not in split.crowd:
                found[host].append(box)
    return [box_around(own) for own in found]


def ground_in(split):
    """The numbers of the pieces of *split* (model_parts.Split) that are its ground."""
    boxes = split.boxes
    parts = [box_around(boxes[piece] for piece in own) for own in split.parts]
    ground = frozenset(piece for part in ground_of(parts) for piece in split.parts[part])
    ground |= ground_of(boxes)      # a ruin is one part with the rubble it stands on
    # The lowest floor of a house is as flat and wide, and all its walls are on it: it is over
    # the ground, not in it.
    step = RAISED * box_around(boxes).diagonal
    level = min((boxes[piece].high[1] for piece in ground if boxes[piece].high[1] >= -step),
                default=math.inf)
    return frozenset(piece for piece in ground if boxes[piece].low[1] <= level + step)


def stage_of(split, boxes=None):
    """The film_camera.Stage of *split*: the *boxes* that it fills now, None for the closed
    model. What reaches under the height 0, the ground of the games, stands in that."""
    scene, _ground = assembly.scene_of(split.boxes, box_around(split.boxes), ground_in(split))
    if boxes is None:
        x, _y, z = scene.stands.low
        boxes = Box((x, scene.whole.low[1], z), scene.stands.high),
    box = box_around(boxes)
    return film_camera.Stage(
        box, shelling.level(box, scene.ground), tuple(boxes), whole=scene.whole)


def flight_of(split, name, people=frozenset(), size=None, toward=(0.0, 1.0), manner=PLAIN,
              gun=None, points=None):
    """The Assembly or Disassembly *name* of all pieces of *split* (model_parts.Split);
    *people*: the numbers of those that are people; *size*, *toward*, *manner*: see
    assembly.scene_of; *gun*: the artillery.Artillery that fires at it, and the *points*
    (targets.on_walls) that it can meet, for the effects with shots."""
    kind = disassembly.Disassembly if name in disassembly.STYLES else assembly.Assembly
    shot_at = {"gun": gun, "points": points} if name in SHOOTS else {}
    return kind(split.boxes, box_around(split.boxes),
                [[piece] for piece in range(len(split.boxes))], ground_in(split), name,
                people | split.crowd, size, toward, reaches(split), manner, **shot_at)
