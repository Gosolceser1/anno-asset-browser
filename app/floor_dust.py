"""Dust where a floor of the exploded view breaks loose, and where a piece lands again.

It is made of the open game's own dust cloud, one that is thick in the middle and churns all the
time: that of the works of Anno 117 and that of the large dust of Anno 1800; and it moves as the
dust of an impact and of a collapsing building does in that game (billows). The dust that both
blow out from under a new building is a ring round it, and several of those side by side are a
pattern of rings; only its colour is used here (dust_colour). When dust comes, how many clouds,
how large and their colour are the viewer's.
"""
from __future__ import annotations

import math
import random
import threading
from typing import NamedTuple

import billows
import burn_fire
import debris
import ground_marks
import gun_smoke
import dust_cloud
import dust_colour
import dust_trails
import particle_playback
import rust_billows
import rust_debris
import session_winds
import small_feedback
from exploded_layout import LAYERS, box_around

RING, CLOUD = "ring", "churns"
_FEEDBACK = {"1800": "data/graphics/effects/feedback/",
             "117": "data/base/graphics/engine/feedback/"}
# Seen themselves are only the first of these, the impacts just show how their game's dust goes.
_CLOUDS = {"1800": ("data/dlc09/graphics/quest/quest_effects/big_dust_01.cfg",
                    "fog_vehicle_track_dust_01_loop"),
           "117": ("data/base/graphics/library/effects/air/dust_production_01.cfg",
                   "dust_production_01")}
_IMPACTS = {"1800": ("data/graphics/effects/military/explosions/impact_brick.cfg",
                     "hit_brick_base_smoke"),
            "117": ("data/base/graphics/library/effects/air/dust_construction_small_01.cfg",
                    "dust_construction_small_01")}
SOURCES = {game: {RING: ((folder + "construct_dust.cfg", ""),), CLOUD: (_CLOUDS[game],),
                  billows.IMPACT: (_IMPACTS[game],),
                  **small_feedback.SOURCES[game], **gun_smoke.SOURCES[game]}
           for game, folder in _FEEDBACK.items()}

# The viewer's own sizes, of the model's diagonal:
TOUCHES = 0.002         # nearer than this to its place, something stands on it
OFF = 0.035             # further than this it has left; between the two nothing changes
LARGE = 0.12            # what is smaller lands without dust
MOST = 24               # things that raise dust, the largest
TOGETHER, WAVES = 80, 72        # clouds at once, each costs a moment in every picture: those of
#                                 the pieces, and those along the foot of the building
# The clouds that a floor of the open view raises, as shares of the hardest hit's: where it
# leaves, where it lands, and where it bursts in the air.
LEAVES, FLOOR, POPS = 0.3, 0.5, 0.6
# What falls within the walls raises dust that nobody sees: a hit as hard as this share of the
# show's hardest one, not higher than so much of the building, lets dust roll out along its
# whole foot, so many seconds after the last time at least. The foot is that of all that is so
# large and rises so high, of the model's diagonal; the clouds begin so much further out.
ROLLS, ROLLS_LOW, ROLLS_APART = 0.5, 0.5, 1.6
FOOT, RISES, OUTSIDE = 0.3, 0.05, 0.95
SINKING = 0.2           # seconds that it takes dust to follow what falls away under it
ARRIVED = 0.02          # of the diagonal: a piece that is nearer to its place than that stands
# One collapse is one push of dust and not one for each piece: only a hit as hard as this share of
# the hardest pushes, and not again within so many seconds; all others only feed what is there.
PUSHES, CALMS = 0.6, 3.0
WIDE = 0.45             # of the building: a piece as wide presses the air out under it all round
SHUT = 0.4              # how hard a floor that falls shut shakes dust out at the foot
HOME = 0.15             # and what has come home after it was taken apart
DOWN = 0.8              # of the way to the ground at most: so far below a joint its dust comes out
SINKS = 2.5             # of its size a cloud sinks at most in its time, towards the ground
RISEN = 0.3             # of the hardness of a hit: what comes up out of the ground slams nothing
PRESSED = 0.55          # of the building's height: up to there the air is pressed out of its walls
# How thick the dust is: bricks break into lumps and timber floors into splinters, lime plaster
# and soft stone go to powder.
THICK = {"1800": 0.8, "117": 1.0}
# What breaks must be seen: dust between it and the camera is thinner, by so much at the most, and
# fully so from this share of the building's half width in front of its middle on. Dust low at the
# ground hides little: of that this share is taken away.
VEIL, BEFORE, LOW, BANK = 0.6, 0.7, 0.35, 0.3
OVER = 0.85             # of its size: so high over what it lies on stands its middle. It is not cut
#                         off there, and the game thins out what comes close to a surface


class Body(NamedTuple):
    """Something that leaves its place in one: its *pieces*, its *box* at home, and the
    piece *on* whose floor it stands, None for the ground; *hard*: how hard it hits when it
    flew, 0 to 1."""
    pieces: tuple
    box: object
    on: int | None
    hard: float = 0.0


def records(game, read_text):
    """The particle records of *game*'s dust, see burn_fire.records."""
    return burn_fire.records(game, read_text, SOURCES)


def _seconds(own):
    """How long the particle_assets.Emitter *own* plays in the game."""
    return own.effect.duration * own.record.get("timeScale", 1.0)


def _ground(explosion):
    """How high the ground is: a foundation reaches far below it."""
    scene = getattr(explosion.flight, "scene", None)
    return box_around(explosion.split.boxes).low[1] if scene is None else scene.ground


def _course(own):
    """The billows.Course of the particle_assets.Emitter *own*."""
    return billows.course(own.effect, own.record.get("timeScale", 1.0))


def _lasts(fires):
    """The seconds of the first of *fires*, for ever while they are not read yet."""
    return _seconds(fires[0][0]) if fires else math.inf


def _smooth(share):
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


def bodies(explosion):
    """The Bodies that raise dust in *explosion* as it moves now, the largest first."""
    boxes, flight = explosion.split.boxes, explosion.flight
    group, found = explosion.way.group, []
    if flight is not None:
        found = [Body(tuple(own), box_around(boxes[piece] for piece in own), None)
                 for own in flight.together]
    else:
        for part, units in enumerate(group.units):
            if part in group.ground:
                continue
            below = None
            for number, unit in enumerate(units):
                # First what moves as the floor does, not what comes off its walls.
                unit = sorted(unit, key=explosion.way.fronts.ways.__contains__)
                if explosion.direction != LAYERS or below is not None:
                    found.append(Body(tuple(unit), group.boxes[part][number], below))
                below = unit[0] if explosion.direction == LAYERS else None
    least = LARGE * box_around(boxes).diagonal
    found = [body for body in found if body.box.diagonal >= least]
    return sorted(found, key=lambda body: -body.box.diagonal)[:MOST]


def floors(explosion):
    """The piece that stays -> the Body of its floor, of each floor that bursts in the air."""
    group, found = explosion.way.group, {}
    for piece, _outermost in explosion.way.fronts.clouds:
        part, unit = explosion.place_of(piece)
        found[piece] = Body(tuple(group.units[part][unit]), group.boxes[part][unit], None)
    return found


def foot(boxes, diagonal, ground):
    """``(the middle on the ground, half of the width and depth)`` of all large ones among the
    *boxes* of the pieces that rise from the *ground*, None without any."""
    large = [box for box in boxes if box.diagonal >= FOOT * diagonal
             and box.high[1] - max(box.low[1], ground) >= RISES * diagonal]
    if not large:
        return None
    box = box_around(large)
    return ((box.middle[0], ground, box.middle[2]),
            tuple(0.5 * (box.high[axis] - box.low[axis]) for axis in (0, 2)))


def _many(piece, floor, share):
    """How many bits fly: *piece* for what is light, *floor* for all of the building."""
    return round(piece + (floor - piece) * share)


def sunk(puff, place, offsets, ground):
    """Where *puff*, a billows.Billow that would be at *place*, is: it goes down with what raised
    it, but not below the *ground*, or it would hang in the air over what sinks."""
    if puff.carried is None:
        return place
    x, y, z = place
    down = max(0.0, puff.carried - offsets[puff.pieces[0]][1])
    return x, max(min(y, ground), y - down), z


def gap(body, offsets):
    """How far *body* is from where it stands."""
    way = offsets[body.pieces[0]]
    under = (0.0, 0.0, 0.0) if body.on is None else offsets[body.on]
    return math.dist(way, under)


class FloorDust:
    """The dust of one viewer's exploded view, asked for every frame."""

    def __init__(self, viewer):
        self.viewer = viewer
        self.effects = None         # particle_assets.EffectSet; None: not there (yet)
        self.puffs, self.chips = [], []     # billows.Billows and debris.Chips
        self._bits = rust_debris.Bits()
        self.smalls = []            # small_feedback.Smalls
        self._shots = []            # gun_smoke.Fired
        self._strongest = None, 0.0     # a flight and small_feedback.hardest of it
        self._falls = []            # the boxes at home of what comes down in that flight
        self._rolled = -math.inf        # when dust last rolled out along the building's foot
        self._chance = random.Random(1)
        self.clock = 0.0            # seconds
        self._kinds = {}            # of SOURCES -> its fires, see burn_fire.loaded
        self._courses = {}          # billows.IMPACT and COLLAPSE -> its billows.Course
        self._cloud = None          # a dust_cloud.Cloud
        self._pictures = {}         # kind -> dust_colour.picture of its first fire
        self._found = None
        self._loading = False
        self._debris = None         # the debris.Kinds; None: not asked for yet
        self.marks, self.pictures = ground_marks.Marks(), {}    # and ground_marks.load
        self._stuff = None          # dust_colour.Stuff
        self._key = None            # what the bodies were found for
        self._bodies = []
        self._floors = {}           # the piece that stays -> the Body of its whole floor
        self._off = []              # whether each has left its place
        self._flown = {}            # Explosion.bursting in the last frame
        self._played = 0.0          # Explosion.flown in the last frame
        self._blows = None          # the way the wind blows all this dust, x and z
        self._sunk = {}             # number of a Billow -> (the clock, how far it has sunk)
        self._trails = dust_trails.Trails()
        self._pushed = -math.inf        # the clock at the last push of dust
        self._came = {}             # piece -> how high over its place it was, on its way there
        self.popped = []            # the Bodies that burst in this frame
        self._fresh = True          # nothing has hit the ground in this show
        self._home = 0.0            # the share of the way home in the last frame

    def load(self):
        """Read the game's dust beside the drawing; once."""
        loader = getattr(self.viewer.model, "load_dust", None)
        if loader is None or self._loading:
            return
        self._loading = True

        def work():
            kinds, effects = loader() or ({}, None)
            self._pictures = {kind: dust_colour.picture(fires[0][0], effects.images)
                              for kind, fires in kinds.items()} if effects else {}
            self._courses = {like: found for like, kind in (
                (billows.IMPACT, billows.IMPACT), (billows.COLLAPSE, small_feedback.CLOUD))
                if kind in kinds and (found := _course(kinds[kind][0][0])) is not None}
            if CLOUD in kinds:
                self._cloud = dust_cloud.of(kinds[CLOUD][0][0].effect)
            self._found = kinds, effects
        threading.Thread(target=work, name="dust", daemon=True).start()

    def step(self, explosion, seconds):
        """Go on by *seconds* after the pieces have moved. The Bodies that have just landed."""
        flight = explosion.flight
        if flight is not None:          # in slow motion, and in a large building, it is slow too
            seconds *= flight.runs(explosion.flown) / flight.longer
        self.clock += seconds
        self.popped, flown, self._flown = [], self._flown, explosion.bursting()
        if explosion.rise is None:
            self._load_debris()
        if self._found is not None:
            (self._kinds, self.effects), self._found = self._found, None
        self.puffs = [puff for puff in self.puffs if not puff.over(self.clock)]
        shows = getattr(getattr(self.viewer, "exploded", None), "shows", None)
        if getattr(shows, "scan", None) is not None:        # no dust from before in a hologram
            self._clear()
        if not self.puffs:          # one wind for all that is in the air: turning, it swung it
            self._blows, self._sunk = self._wind(), {}
        self.chips = debris.left(self.chips, self.clock)
        self.smalls = [small for small in self.smalls
                       if self.clock - small.starts < _lasts(self._kinds.get(small.kind))]
        key = explosion, explosion.way.group, explosion.flight
        alone = explosion.part is not None
        if self._key is None or any(a is not b for a, b in zip(key, self._key)):
            if self._key is None or key[0] is not self._key[0]:
                self._stuff = dust_colour.Stuff(self.viewer, explosion.split)
            if explosion.flight is not None:    # its dust is its own, not that from before
                self._clear()
            # What has gone with the way home does not come back when that is over.
            self.chips = ([] if self._home >= ground_marks.GOES
                          else debris.released(self.chips, self.clock))
            self._home = 0.0
            self._key, self._bodies, self._came = key, bodies(explosion), {}
            self._floors = floors(explosion)
            self._stuff.find([(body.pieces, body.box)
                              for body in [*self._bodies, *self._floors.values()]])
            self._off = [self._gap(body) > OFF for body in self._bodies]
            self._played, self._trails = 0.0, dust_trails.Trails()
            self._pushed = -math.inf
            self.marks.end(self.clock)
            self._fresh = True
            return []
        self._home = self._gone()
        self._pop(explosion, flown)
        landed = self._fall(explosion)
        self._shed(explosion, seconds)
        for number, body in enumerate(self._bodies):
            away, was = self._gap(body), self._off[number]
            self._off[number] = away > TOUCHES if was else away > OFF
            if self._off[number] == was or alone or explosion.is_hidden(body.pieces):
                continue
            if explosion.flight is not None and (
                    was or not explosion.flight.bursts(body.pieces[0])):
                continue                # the flight itself says what it hits
            self._blow(body, explosion, was)
            if was:
                landed.append(body)
                if explosion.flight is None:        # a floor falls shut: the house shakes
                    self._rolls(body, explosion, SHUT)
        self._follow(explosion)
        return landed

    def _clear(self):
        """All the dust that is in the air goes, softly."""
        self.puffs = [puff._replace(goes=min(puff.goes, self.clock)) for puff in self.puffs
                      if puff.starts <= self.clock]

    def _fall(self, explosion):
        """Dust where pieces that fly slam into their places or on the ground. Their Bodies."""
        if explosion.flight is None:
            return []
        before, self._played, fallen = self._played, explosion.flown, []
        if self._strongest[0] is not explosion.flight:
            self._strongest = explosion.flight, small_feedback.hardest(
                explosion.flight, [body.pieces[0] for body in self._bodies])
            self._falls = [body.box for body in self._bodies if explosion.flight.landings(
                body.pieces[0], 0.0, explosion.flight.calm)]
            self._shots = []
        for shot in gun_smoke.fired(explosion.flight, before, self._played, self.clock):
            self._shots.append(shot)
            x, _y, z = shot.muzzle
            self._raise(billows.LANDS, (), (x, _ground(explosion), z), (0.3 * shot.size,) * 2,
                        gun_smoke.DUST)
        for body in self._bodies:
            self._gather(explosion, body, before)
            for hit in explosion.flight.landings(body.pieces[0], before, self._played):
                if not explosion.is_hidden(body.pieces):
                    if self._home:      # all is back in its place: nothing has fallen down
                        fallen.append(body._replace(hard=hit.hard))
                        self._rolls(body, explosion, HOME)
                        continue
                    if self._came.get(body.pieces[0], 0.0) < 0.0:
                        hit = hit._replace(hard=RISEN * hit.hard)
                    fallen.append(body._replace(hard=hit.hard))
                    self._blow(fallen[-1], explosion, True, hit)
                    if self._came.get(body.pieces[0], 0.0) >= 0.0:
                        self._roll(fallen[-1], explosion, hit)
                    if self._low(body, explosion, hit) and hasattr(explosion.flight, "pushes"):
                        self._mark(explosion, hit)
                    if self._pushed == self.clock:      # it throws up the earth too
                        self.smalls += small_feedback.thrown(
                            self.smalls, body, hit, self._strongest[1],
                            box_around(explosion.split.boxes).diagonal, self.clock, self._chance)
        return fallen

    def _gather(self, explosion, body, before):
        """While a building is put together: the bits that go into the joint of *body* set off
        before it is there."""
        flight, ahead = explosion.flight, debris.COMES
        if hasattr(flight, "pushes") or self.game not in debris.FEELS:
            return
        for hit in flight.landings(body.pieces[0], before + ahead, self._played + ahead):
            if self._came.get(body.pieces[0], 0.0) >= 0.0 and hit.hard >= small_feedback.LIGHT:
                kinds = self._debris or []
                self.chips = self.chips + debris.coming(debris.thrown(
                    self._stuff.walls(body.pieces),
                    debris.fitting(kinds, self._stuff.names(body.pieces)),
                    _many(debris.PIECE, debris.FLOOR // 2, hit.dusty * hit.hard), body.box.low[1],
                    (0.0, 0.0, 0.0), box_around(explosion.split.boxes).diagonal,
                    self.clock + ahead * flight.runs(explosion.flown) / flight.longer,
                    self._chance, debris.FEELS[self.game]))

    def _mark(self, explosion, hit):
        if self._fresh:                 # those of the show before have had their time
            self.marks, self._fresh = ground_marks.Marks(), False
        self.marks.hit(hit, self._strongest[1], box_around(explosion.split.boxes).diagonal,
                       self.clock, self._chance, self.pictures)

    def _pushes(self, hard):
        """Whether a hit so *hard* pushes dust out, or only feeds what the last one has raised."""
        if hard < PUSHES or self.clock - self._pushed < CALMS:
            return False
        self._pushed = self.clock
        return True

    def _shed(self, explosion, seconds):
        """Dust behind the pieces that fly off, so that it is seen where it comes from."""
        like = self._courses.get(billows.IMPACT)
        if like is None or not hasattr(explosion.flight, "pushes"):
            return
        ground, room = _ground(explosion), TOGETHER - sum(not puff.wave for puff in self.puffs)
        shed = self._trails.shed(
            [body for body in self._bodies if explosion.flight.bursts(body.pieces[0])
             and not explosion.is_hidden(body.pieces)],
            explosion, box_around(explosion.split.boxes).diagonal, self.clock, seconds, like,
            self._chance)
        for body, one in shed[:max(0, room)]:
            self.puffs.append(one._replace(pieces=body.pieces, sinks=min(
                max(0.0, one.place[1] - ground), SINKS * one.size)))

    def _follow(self, explosion):
        """Keep where the pieces that are put together come from: up out of the ground or not."""
        if hasattr(explosion.flight, "pushes"):     # taken apart
            self._came = {}
            return
        far = ARRIVED * box_around(explosion.split.boxes).diagonal
        for body in self._bodies:
            way = explosion.offsets[body.pieces[0]]
            if math.hypot(*way) > far:
                self._came[body.pieces[0]] = way[1]

    def _standing(self, explosion, body):
        """The boxes of what stands there when *body* lands: while a building is put together
        only of that part of it can dust come."""
        boxes = explosion.split.boxes
        if hasattr(explosion.flight, "pushes"):
            return boxes
        far = ARRIVED * box_around(boxes).diagonal
        return [box for number, box in enumerate(boxes) if number in body.pieces
                or explosion.faded[number] < 0.5 and math.hypot(*explosion.offsets[number]) <= far]

    def _pop(self, explosion, flown):
        """Dust in the middle of each floor whose pieces fly off since *flown*."""
        off = {piece for piece, share in self._flown.items()
               if share > 0.0 and flown.get(piece) == 0.0}
        for piece, body in self._floors.items() if off else ():
            if piece not in off or explosion.is_hidden(body.pieces):
                continue
            half = tuple(0.5 * (body.box.high[axis] - body.box.low[axis]) for axis in (0, 2))
            self._raise(billows.LANDS, body.pieces, body.box.at(explosion.offsets[piece]).middle,
                        half, POPS)
            self.popped.append(body)

    def _gap(self, body):
        explosion = self._key[0]
        return gap(body, explosion.offsets) / box_around(explosion.split.boxes).diagonal

    def _blow(self, body, explosion, lands, hit=None):
        """*hit*: the falling.Landing of what flew."""
        flies, hard = explosion.flight is not None, LEAVES
        if lands and not flies:
            hard = FLOOR
        elif hit is not None:
            hard = hit.dusty * hit.hard / max(self._strongest[1], hit.hard, small_feedback.LIGHT)
        x, _y, z = body.box.middle
        base = x, body.box.low[1], z
        under = (0.0, 0.0, 0.0) if body.on is None else explosion.offsets[body.on]
        half = tuple(0.5 * (body.box.high[axis] - body.box.low[axis]) for axis in (0, 2))
        if hit is not None:
            under, half = tuple(a - b for a, b in zip(hit.place, base)), hit.half
        place = tuple(a + b for a, b in zip(base, under))
        if hit is None or hit.hard >= small_feedback.LIGHT:
            kind = billows.LANDS if lands else billows.BREAKS
            if hit is not None and not hasattr(explosion.flight, "pushes"):
                kind = billows.JOINTS
            elif hit is not None and not (self._low(body, explosion, hit) and self._pushes(hard)):
                kind = billows.FEEDS
            self._raise(kind, body.pieces, place, half, hard,
                        explosion.offsets[body.pieces[0]][1] if flies else None)
        if lands and self.game in debris.FEELS:
            # A light piece bursts off a few bits, the whole building as many as a floor.
            share = hit.dusty * hit.hard if hit is not None else 1.0
            where = (body.box.low[1], under, box_around(explosion.split.boxes).diagonal,
                     self.clock, self._chance)
            kinds = self._debris or []
            self.chips = self.chips + debris.one_by_one(debris.thrown(
                self._stuff.walls(body.pieces),
                debris.fitting(kinds, self._stuff.names(body.pieces)),
                _many(debris.PIECE, debris.FLOOR, share), *where, debris.FEELS[self.game],
                hasattr(explosion.flight, "pushes")), kinds, self._chance)

    def _raise(self, kind, pieces, place, half, hard, carried=None, tall=0.0, mound=0.0):
        """Clouds of the billows.Kind *kind* from under something in the middle *place*, as
        many as there is room for. None before the game's is read."""
        like = self._courses.get(kind.like)
        if like is None:
            return
        diagonal = box_around(self._key[0].split.boxes).diagonal
        found = billows.raised(kind, like, place, half, min(1.0, hard), diagonal, self.clock,
                               self._chance, tall, mound)
        wave = kind in (billows.ROLLS, billows.BURSTS, billows.HANGS)
        there = sum(puff.wave == wave for puff in self.puffs)
        ground = _ground(self._key[0])
        if kind is billows.BREAKS and self._key[0].flight is not None:
            # Down the walls, or it is a disc in the air.
            found = [one._replace(place=(
                one.place[0], one.place[1] - DOWN * self._chance.random() ** 2
                * max(0.0, one.place[1] - ground), one.place[2])) for one in found]
        for one in found[:max(0, (WAVES if wave else TOGETHER) - there)]:
            x, y, z = one.place
            sinks = min(max(0.0, y - ground), SINKS * one.size)
            self.puffs.append(one._replace(
                place=(x, y + OVER * one.size, z), pieces=pieces, carried=carried, sinks=sinks,
                wave=wave))

    def _low(self, body, explosion, hit):
        """Whether *hit* of *body* is so near the ground that dust rolls out from it."""
        ground = _ground(explosion)
        high = box_around(self._standing(explosion, body)).high[1]
        return hit.place[1] <= ground + ROLLS_LOW * (high - ground)

    def _roll(self, body, explosion, hit):
        """Let the dust of the whole collapse well up from under the building if the *hit* of
        *body* pushes it out (_blow), burst out where that is wide, and a haze hang over it."""
        strongest, ground = self._strongest[1], _ground(explosion)
        # What is put together raises none: wider than the piece it would look like a blast.
        if (not hasattr(explosion.flight, "pushes") or self._pushed != self.clock
                or hit.hard < max(small_feedback.LIGHT, ROLLS * strongest)):
            return
        hard = hit.dusty * hit.hard / strongest
        half = tuple(OUTSIDE * own for own in hit.half)
        whole = box_around(explosion.split.boxes)
        # From under all that comes down: of a corner that breaks off, there alone.
        # There it is as thick as all of that raises, however hard this one piece of it hits.
        middle, around = foot(self._falls, whole.diagonal, ground) or (hit.place, half)
        full = around is not half
        if any(abs(hit.place[axis] - middle[axis]) > own for axis, own in zip((0, 2), around)):
            middle, around, full = hit.place, half, False   # it has fallen over: there it dusts
        self._raise(billows.ROLLS, body.pieces, middle, around, 1.0 if full else hard,
                    mound=whole.high[1] - ground)
        if max(half) >= 0.5 * WIDE * max(whole.high[axis] - whole.low[axis] for axis in (0, 2)):
            tall = PRESSED * (body.box.high[1] - body.box.low[1])
            self._raise(billows.BURSTS, body.pieces, hit.place, half, hard, tall=tall)
        self._raise(billows.HANGS, body.pieces, hit.place, half, hard, mound=whole.high[1] - ground)

    def _rolls(self, body, explosion, hard):
        """The whole house shakes, *hard*: 0 to 1: a little dust comes out along its foot, not
        twice in one moment. It has not fallen down: no cloud wells up."""
        if 0.0 <= self.clock - self._rolled < ROLLS_APART:
            return
        ground, boxes = _ground(explosion), self._standing(explosion, body)
        around = foot(boxes, box_around(explosion.split.boxes).diagonal, ground)
        if around is None:
            return
        self._rolled = self.clock
        place, half = around
        self._raise(billows.LANDS, body.pieces, place, [OUTSIDE * own for own in half], hard)

    def chips_now(self):
        """The debris in this frame for gl_figures, empty for none."""
        if not self._debris or not self.viewer.show_dust.get():
            return []
        explosion = self._key[0]
        return debris.drawn(self.chips, self._debris, self.clock,
                            box_around(explosion.split.boxes).diagonal, self._gone(), self._bits)

    def _gone(self):
        """The share of the way home that is over."""
        explosion = self._key[0]
        return (explosion.flight.gone_home(explosion.flown)
                if hasattr(explosion.flight, "gone_home") else 0.0)

    def lies_now(self):
        """The ground_marks.Lies in this frame, None for nothing."""
        if self._key is None or not self.viewer.show_dust.get():
            return None
        return self.marks.now(self.clock, self._gone(), box_around(self._key[0].split.boxes),
                              self._stuff.of(()))

    def debris_to_come(self):
        """The figures of the debris that may fly, while the floors lie still."""
        return [kind.figure for kind in self._debris or ()] if not self.chips else []

    def _load_debris(self):
        """Read the game's debris beside the drawing, once, when the floors lie still."""
        loader = getattr(self.viewer.model, "load_debris", None)
        if loader is None or self._debris is not None:
            return
        self._debris = []
        pictures = getattr(self.viewer.model, "load_ground_marks", None)

        def work():
            self._debris = loader() or []
            self.pictures = pictures() if pictures is not None else {}
        threading.Thread(target=work, name="debris", daemon=True).start()

    @property
    def game(self):
        """The game whose dust it is, None before that is read."""
        return next((own.game for own in self.all_emitters()), None)

    @property
    def busy(self):
        return bool(self.chips) or (bool(self.puffs or self.smalls or self._shots)
                                    and self.effects is not None)

    def all_emitters(self):
        return [own for fires in self._kinds.values() for fire in fires for own in fire]

    def now(self):
        """``(the effects, the seconds they have played)`` in this frame, None for none."""
        if (not (self.puffs or self.smalls or self._shots) or self.effects is None
                or not self.viewer.show_dust.get()):
            return None, 0.0
        self.effects.clouds, self.effects.ground = [], _ground(self._key[0])
        self.effects.emitters = [
            own for puff, seen in zip(self.puffs, rust_billows.now(
                self.puffs, self.clock, self._blows or (0.0, 0.0)))
            for own in self._emitters(puff, seen)]
        for number, small in enumerate(self.smalls, len(self.puffs)):
            self.effects.emitters += self._small(number, small)
        self.effects.emitters += self._guns(len(self.puffs) + len(self.smalls))
        return self.effects, self.clock

    def _guns(self, first):
        """The emitters of the guns' fire and smoke, numbered from *first* on."""
        import particle_assets
        explosion = self._key[0]
        if not self._shots or explosion.flight is not self._strongest[0]:
            return []
        flying = explosion.flight.shots(explosion.flown) or ()
        return [particle_assets.Emitter(
            {**own.record, "index": 8 * number, "matrix": gun_smoke.matrix(place, scale, turn),
             "run": {"mode": particle_playback.RUN_CLIP, "reason": "a gun of an effect",
                     "windows": ((max(0.0, starts), math.inf),)}},
            own.effect, own.textures, game=own.game, maps=own.maps)
            for number, (own, place, scale, turn, starts) in enumerate(
                gun_smoke.placed(self._kinds, self._shots, flying, self.clock), first)]

    def _small(self, number, small):
        import particle_assets
        fires = self._kinds.get(small.kind)
        if not fires:
            return []
        own = fires[0][0]
        scale = small_feedback.size(small, own.effect.extents, own.record["ownScale"])
        tint = own.record.get("tint") or (1.0, 1.0, 1.0, 1.0)
        colour = self._coloured(small.kind, self._stuff.of(small.pieces))
        return [particle_assets.Emitter(
            {**own.record, "index": 8 * number,
             "matrix": burn_fire.placed(small.place, scale * own.record["ownScale"], small.turn),
             "tint": (*colour, tint[3]),
             "run": {"mode": particle_playback.RUN_CLIP, "reason": "a small thing of an effect",
                     "windows": ((small.starts, math.inf),)}},
            own.effect, own.textures, game=own.game, maps=own.maps)]

    def _clear_view(self, place, size, explosion):
        """How thick a cloud is at most that stands before the building, seen from the camera."""
        whole, yaw = box_around(explosion.split.boxes), getattr(self.viewer, "yaw", None)
        if yaw is None:
            return 1.0
        half = max(1e-6, 0.5 * math.hypot(*(whole.high[axis] - whole.low[axis]
                                            for axis in (0, 2))))
        x, z = (place[axis] - 0.5 * (whole.low[axis] + whole.high[axis]) for axis in (0, 2))
        before = _smooth((z * math.cos(yaw) + x * math.sin(yaw)) / (BEFORE * half))
        ground = _ground(explosion)
        high = _smooth((place[1] - OVER * size - ground)
                       / max(1e-6, LOW * (whole.high[1] - ground)))
        return 1.0 - VEIL * before * (BANK + (1.0 - BANK) * high)

    def _coloured(self, kind, wanted):
        """The tint for dust of that *kind*: all looks as the game's construct dust would."""
        def own(name):
            return (self._kinds[name][0][0].record.get("tint") or (1.0, 1.0, 1.0, 1.0))[:3]
        wanted = dust_colour.paler(wanted, self.game)
        shows, other = self._pictures.get(RING), self._pictures.get(kind)
        if RING not in self._kinds or shows is None or other is None:
            return dust_colour.tint(own(kind), wanted)
        return dust_colour.like(dust_colour.tint(own(RING), wanted), shows, other)

    def _wind(self):
        """Which way the open game's wind blows in the viewer's space, x and z."""
        session = session_winds.WINDS.get(self.game)
        (x, z), _strength = session.wind(self.clock, 1.0) if session else ((0.0, 0.0), 0.0)
        if getattr(self.viewer.model, "mirror_x", False):
            x = -x
        long = math.hypot(x, z)
        return (x / long, z / long) if long else (0.0, 0.0)

    def _lowered(self, puff, place, explosion):
        """Where ``sunk`` puts it, softly and never up again when the piece bounces."""
        x, y, z = place
        wanted = y - sunk(puff, place, explosion.offsets, _ground(explosion))[1]
        if puff.carried is None:
            return place
        before, down = self._sunk.get(puff.number, (self.clock, 0.0))
        follows = 1.0 - math.exp(-max(0.0, self.clock - before) / SINKING)
        down += max(0.0, wanted - down) * follows
        self._sunk[puff.number] = self.clock, down
        return x, y - down, z

    def _emitters(self, puff, seen):
        """*seen*: what billows.now says of it."""
        import particle_assets
        if seen is None or CLOUD not in self._kinds or self._cloud is None:
            return []
        place, size, thick, turn, tall = seen
        explosion, own = self._key[0], self._kinds[CLOUD][0][0]
        record, cloud = own.record, self._cloud
        place = self._lowered(puff, place, explosion)
        thick *= THICK.get(self.game, 1.0) * self._clear_view(place, size, explosion)
        self.effects.clouds.append((place, size, dust_cloud.DENSE * min(1.0, thick)))
        matrix = burn_fire.placed(place, size / cloud.half, turn, tall)
        for axis in (0, 1, 2):          # it turns about its own middle
            matrix[12 + axis] -= sum(matrix[4 * own + axis] * cloud.middle[own]
                                     for own in range(3))
        return [particle_assets.Emitter(
            {**record, "index": puff.number, "matrix": matrix,
             "tint": (*self._coloured(CLOUD, self._stuff.of(puff.pieces)),
                      min(1.0, cloud.denser * thick)),
             # It thins out before a wall in both games, and the shadow of the house falls on it.
             "soft": True, "shadows": True,
             "run": {"mode": particle_playback.RUN_CLIP, "reason": "dust of a floor",
                     "windows": ((puff.starts, math.inf),)}},
            cloud.effect, own.textures, game=own.game, maps=own.maps)]
