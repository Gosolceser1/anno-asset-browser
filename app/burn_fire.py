"""The fire on the edge of the burning hole: the open game's fire incident.

Each game burns its houses in its own way, and the hole burns like them: with the
effect files that game's incident lists, one kind for roofs and one for walls, with
its smoke, and grown and shrunk by the damage that goes from 0 to 255 and back
(docs: engine-work-plan.md, IncidentManager). Where it burns, how much of it there
is, how small it is drawn and how fast it comes and goes are the viewer's: the games
burn no holes. It burns while the hole opens; then it dies down and goes out (the
user's wish), so that nothing hides what is inside.
"""
from __future__ import annotations

import itertools
import math
import random
import re
import threading
import time
from typing import NamedTuple

import burn_bits
import burn_edge
import burn_loose
import burn_points
import cfg_text
import package_glb
import particle_playback
import volley

WALL, ROOF, SMOKE, SPARKS, HAZE = "wall", "roof", "smoke", "sparks", "haze"
ARROW = "arrow"         # of the archers' arrows (volley): its flame and its trail
_FIRE_1800 = "data/graphics/effects/city_incidents/fire/"
_LIBRARY_117 = "data/base/graphics/library/effects/"
# The files of the incident's own list, asset 2001025 (1800) and 23870 (117): one
# is picked where there are several, as the game does. An 1800 fire has no sparks
# and 117's have none either: those are of its burning ship and of its small fire,
# one effect of the file. So is the hot air (HAZE): 1800's of its steelworks,
# 117's of its fires.
SOURCES = {
    "1800": {WALL: ((_FIRE_1800 + "fire_vert_01.cfg", ""),),
             ROOF: ((_FIRE_1800 + "fire_01.cfg", ""),),
             SMOKE: ((_FIRE_1800 + "fire_smoke_01.cfg", ""),),
             SPARKS: (("data/graphics/campaign/vehicle/pyro_ship_02/pyro_ship_02.cfg",
                       "ship_smoke_sparks_01"),),
             HAZE: (("data/graphics/buildings/production/heavy_04/heavy_04.cfg",
                     "heat_fire_large_01_loop"),)},
    "117": {WALL: ((_LIBRARY_117 + "fire/fire_window_01.cfg", ""),
                   (_LIBRARY_117 + "fire/fire_window_damage_01.cfg", "")),
            ROOF: ((_LIBRARY_117 + "fire/fire_roof_damage_01.cfg", ""),
                   (_LIBRARY_117 + "fire/fire_mid_damage_01.cfg", "")),
            # Its fourth, smoke_burning_roof_04, only calls other files.
            SMOKE: ((_LIBRARY_117 + "air/smoke_burning_roof_01.cfg", ""),
                    (_LIBRARY_117 + "air/smoke_burning_roof_02.cfg", ""),
                    (_LIBRARY_117 + "air/smoke_burning_roof_03.cfg", "")),
            SPARKS: ((_LIBRARY_117 + "fire/fire_small_01.cfg", "sparks_small_01"),),
            HAZE: ((_LIBRARY_117 + "fire/heat_distortion_mid_01.cfg",
                    "heat_distortion_mid_01"),),
            ARROW: ((_LIBRARY_117 + "projectiles/projectile_arrow_burning_01.cfg", ""),)},
}
# 117 turns a wall's fire so that its x looks out of the house (its fire spots).
FACES_OUT = ("117",)
DAMAGES = 256           # an object's damage is one byte in both games

# Everything below is the viewer's. Of the hole's radius:
HEIGHT = {SMOKE: 2.6, SPARKS: 0.75, HAZE: 1.6}
                                        # at most, fully grown; never larger than in the game


class Look(NamedTuple):
    """How one game's flames stand on the edge."""
    tall: float         # as HEIGHT
    apart: float        # from each other
    most: int
    smallest: float     # of the largest flame; most are small, a few are large
    # (how far up, of its height; how large) of the same fire, one above the other, on
    # the edge itself; () for the file as it is.
    tongue: tuple = ()


# An 1800 flame is a round cloud, and its files spread two of them over a whole roof:
# beside a small edge, and far apart, they are balls in the air.
LOOKS = {"1800": Look(0.42, 0.09, 110, 0.5, ((0.0, 0.8), (0.5, 0.6), (0.9, 0.38))),
         "117": Look(0.60, 0.12, 80, 0.3)}
APART_INSIDE = 0.15
MOST_INSIDE = 160
SPARKS_EVERY = 12       # a flame with sparks
HAZE_EVERY = 7          # a flame with hot air above it
# The games move the picture behind hot air by a share of the screen, however small it
# is drawn. For a hole that is far too much: of its strength
HAZE_BENDS = 0.25
SMOKE_EVERY = 8         # a flame on the upper edge with smoke
LATER = 0.6             # of a lick more for what burns away last, till the edge burns
LICK = 1.3              # seconds a flame lasts where the edge only passes
GROWING = 0.5           # until a flame has its size
FULL = 0.4              # after the hole is open, until the flames begin to die down
DYING = 1.1             # until the last one is out
SECONDS = burn_edge.SECONDS + FULL + DYING
MOMENTS = 8             # at which an effect is measured
WORK = 0.009            # seconds a frame for finding the edge
WORK_AFTER = 0.016      # and, once its flames are there, what falls and what hangs
LONGEST_STEP = 0.1


def records(game, read_text, sources=None):
    """The particle records of *game*'s fire, or of other *sources* like SOURCES
    (scene_markers' form): kind -> its fires, each the records of one effect file, without
    what is not found.
    *read_text(path)*: the text of an effect file as the engine loads it."""
    found = {}
    for kind, files in (sources or SOURCES).get(game, {}).items():
        for path, only in files:
            fire = _fire(path, only, read_text)
            if fire:
                found.setdefault(kind, []).append(fire)
    return found


def _fire(path, only, read_text):
    text = cfg_text.normalize_cfg(read_text(path) or "")
    section = re.search(r"<Particles>(.*?)</Particles>", text, re.S | re.I)
    found = []
    for block in cfg_text.config_blocks(section.group(1), "PARTICLE") if section else ():
        file = (cfg_text.cfg_field(block, "FileName") or "").replace("\\", "/").lower()
        if only and not file.endswith(f"/{only}.rdp"):
            continue
        fields = particle_playback.particle_entry_fields(block)
        matrix = package_glb.orient_matrix(block)
        if only:        # its place and its turn are those on the ship, say
            matrix = placed((0.0, 0.0, 0.0), math.hypot(*matrix[4:7]), 0.0)
        growth = [cfg_text.damage_scale(block, damage) for damage in range(DAMAGES)]
        found.append({
            "file": file, "cfg": path, "index": len(found), "matrix": list(matrix),
            "ownScale": math.hypot(*matrix[4:7]),
            "growth": [1.0 if scale is None else scale for scale in growth],
            "run": {"mode": particle_playback.RUN_OWN, "reason": "the burning hole"},
            **{key: fields[key] for key in (
                "timeScale", "tint", "subImages", "emissiveIntensity", "bypassExposure",
                "darkenAtNight", "soft", "early", "depthBias", "strongDepthBias")
               if key in fields}})
        if only:
            break
    return found


def loaded(wanted, emitters):
    """*wanted* (records) with the particle_assets.Emitter of every record instead of
    it, without those that could not be loaded."""
    of = {id(emitter.record): emitter for emitter in emitters}
    found = {}
    for kind, fires in wanted.items():
        there = [[of[id(record)] for record in fire if id(record) in of] for fire in fires]
        if any(there):
            found[kind] = [fire for fire in there if fire]
    return found


class Flame(NamedTuple):
    place: tuple
    kind: str
    number: int         # which of its kind's fires
    size: float         # of its kind's
    turn: float
    lit: float          # seconds after the hole was lit
    ends: float         # when it is out


def height(effect):
    """How tall what *effect* shows is, its pictures' own size included."""
    ends = []
    for moment in range(MOMENTS):
        for particle in effect.frame(effect.duration * moment / MOMENTS):
            if particle.color[3] > 0.1:
                half = 0.5 * particle.scale[1]
                ends += (particle.position[1] - half, particle.position[1] + half)
    return max(ends) - min(ends) if ends else 0.0


def _fit(kind, fire):
    """What a fire of *kind* is to be made smaller by for a hole of radius 1 to be
    HEIGHT tall at most, 0 for a fire that cannot be measured: its first effect
    counts, the flames, not the smoke that goes with them."""
    first = fire[0]
    tall = height(first.effect) * first.record["ownScale"] * max(first.record["growth"])
    most = HEIGHT[kind] if kind in HEIGHT else LOOKS[first.game].tall
    return most / tall if tall > 0.0 else 0.0


def _is_flat(facing):
    """Whether a place is a roof's or a floor's rather than a wall's."""
    return abs(facing[1]) > math.hypot(facing[0], facing[2])


def placed(place, scale, turn, tall=1.0):
    """The matrix of something at *place*, *scale* times as large, *tall* of that upward,
    and turned by *turn*."""
    cos, sin = math.cos(turn) * scale, math.sin(turn) * scale
    return [cos, 0.0, -sin, 0.0, 0.0, scale * tall, 0.0, 0.0, sin, 0.0, cos, 0.0, *place, 1.0]


def strength(flame, seconds):
    """0 to 1: how much of *flame* burns *seconds* after the hole was lit."""
    if seconds < flame.lit or seconds >= flame.ends:
        return 0.0
    lasts = flame.ends - flame.lit
    return min(1.0, (seconds - flame.lit) / min(GROWING, lasts * 0.4),
               (flame.ends - seconds) / min(DYING, lasts * 0.6))


class BurnFire:
    """The fire of one viewer's burning hole."""

    def __init__(self, viewer):
        self.viewer = viewer
        self.effects = None         # particle_assets.EffectSet; None: not there (yet)
        self.clock = 0.0            # seconds the flames themselves have played
        self.flames = []
        self.ground = 0.0
        self.loose = []             # burn_loose.Loose: what else burns away
        self.bits = []              # burn_bits.Bit: what falls off
        self._kinds = {}            # kind -> its fires, each the Emitters of one file
        self._loading = False
        self._fits = {}             # kind -> _fit of each of them
        self._found = None          # those three from the loading thread
        self._key = None            # what the flames were laid out for
        self._search = None         # the rest of that work
        self._edge_found = False    # whether the flames of the edge are there
        self._last = 0.0            # the seconds of the last step

    def load(self):
        """Read the game's fire beside the drawing; once."""
        loader = getattr(self.viewer.model, "load_fire", None)
        if loader is None or self._loading:
            return
        self._loading = True

        def work():
            kinds, effects = loader() or ({}, None)
            fits = {kind: [_fit(kind, fire) for fire in fires] for kind, fires in kinds.items()
                    if kind != ARROW}
            self._found = kinds, effects, fits
        threading.Thread(target=work, name="burning hole", daemon=True).start()

    @property
    def lasts(self):
        """Seconds after the hole was lit until nothing burns any more; endless while
        it is not known yet what else will."""
        if self._search is not None:
            return math.inf
        return max((piece.starts + burn_loose.LASTS + LICK for piece in self.loose),
                   default=0.0)

    def put_out(self):
        self.flames, self.bits, self.loose = [], [], []
        self._key = self._search = None

    def step(self, hole, seconds, ground=0.0):
        """Go on to *seconds* after the hole was lit. *hole*: the slice_hole.Hole
        as it is once it is open; *ground*: the height on which the model stands."""
        self.ground = ground
        self.clock += min(max(seconds - self._last, 0.0), LONGEST_STEP)
        self._last = seconds
        self.load()
        if self._found is not None:
            self._kinds, self.effects, self._fits = self._found
            self._found = None
        if not self._kinds:
            return
        explosion, renderer = self.viewer.explosion, self.viewer._gl
        materials = renderer.solid_materials()
        key = (hole.centre, hole.radius, materials, explosion and explosion.version)
        if key != self._key:
            self._key, self.flames, self.bits, self.loose = key, [], [], []
            self._edge_found = False
            self._search = self._laid_out(hole, materials, explosion)
        until = time.perf_counter() + (WORK_AFTER if self._edge_found else WORK)
        while self._search is not None and time.perf_counter() < until:
            if next(self._search, "done") == "done":
                self._search = None

    def _laid_out(self, hole, materials, explosion):
        """Fill ``flames``, bit by bit, and then ``bits``."""
        chance, above, loose = random.Random(7), 0, []
        look = LOOKS[self.effects.game]
        edge = burn_points.Spread(look.apart * hole.radius, look.most)
        inside = burn_points.Spread(APART_INSIDE * hole.radius, MOST_INSIDE)
        # Wide enough for the flames, for where the bits land and for what hangs.
        side = burn_loose.REACH * hole.radius
        there, enough, whole = [], set(), explosion is None
        near = burn_points.triangles_near(
            self.viewer.model, self.viewer.bones_now(), materials, hole.centre,
            (side, max(side, 2.0 * (hole.centre[1] - self.ground) + side), side),
            explosion, moving=whole)
        for found in burn_points.places(burn_points.kept(near, there), hole, enough):
            if found is None:
                yield
                continue
            kind, place, facing, (corners, triangle) = found
            spread = edge if kind == "edge" else inside
            if not spread.offer(place):
                yield
                continue
            number = len(spread.points)
            if number >= spread.most:
                enough.add(kind)
            if kind == "edge":
                lit = burn_edge.reaches(chance.uniform(0.66, 0.92))
                ends = burn_edge.SECONDS + FULL + DYING * chance.uniform(0.5, 1.0)
            else:
                # It stands where the edge is: there half its time before and after.
                wave = burn_edge.ragged(place, hole.burn.cell)
                size = burn_edge.radius_at(math.dist(place, hole.centre), wave, hole.burn)
                lasts = LICK * chance.uniform(0.7, 1.3)
                share = min(size / hole.radius, 1.0)
                lit = burn_edge.reaches(share) - 0.5 * lasts
                ends = lit + lasts * (1.0 + LATER * share ** 3)
                loose.append(burn_bits.broken(
                    place, facing, corners, self.viewer.model.triangles[triangle],
                    hole.radius, lit + 0.5 * lasts, chance))
            flat = _is_flat(facing)
            self._light(ROOF if flat else WALL, place, chance, lit, ends, facing)
            if number % SPARKS_EVERY == 1:
                self._light(SPARKS, place, chance, lit, ends)
            if number % HAZE_EVERY == 3:
                self._light(HAZE, place, chance, lit, ends)
            if kind == "edge" and place[1] > hole.centre[1]:    # it leaves at the top
                if above % SMOKE_EVERY == 0:
                    self._light(SMOKE, place, chance, lit, ends)
                above += 1
            yield
        self._edge_found = True
        yield from self._breaks_off([bit for bit in loose if bit], hole, there)
        if whole:                   # taken apart, everything hangs in the air
            yield from self._left_hanging(hole, there, chance)

    def _left_hanging(self, hole, there, chance):
        """Find what the hole leaves in the air, and light it."""
        for pieces in burn_loose.left_hanging(there, hole, self.ground):
            if pieces is None:
                yield
                continue
            # One that is found late burns from now on: it must not vanish at once.
            self.loose = pieces = [
                piece._replace(starts=max(piece.starts, self._last)) for piece in pieces]
            self.flames = [flame._replace(ends=min(flame.ends, burn_loose.gone_at(
                pieces, flame.place) + 0.3 * LICK)) for flame in self.flames]
            for low, high, _radius, starts in pieces:
                for share in (0.2, 0.5, 0.8):
                    place = tuple(a + (b - a) * share for a, b in zip(low, high))
                    gone = starts + share * burn_loose.LASTS
                    self._light(ROOF, place, chance, gone - 0.7 * LICK, gone + 0.3 * LICK)

    def _breaks_off(self, loose, hole, there):
        """Find where the bits *loose* land, and let them fall."""
        for bits in burn_bits.landed(loose, there, hole, self.ground):
            if bits is None:
                yield
                continue
            # What has already burned away by now would appear in the air.
            self.bits = [bit for bit in bits if bit.starts > self._last]

    def _light(self, kind, place, chance, lit, ends, facing=None):
        fires = self._kinds.get(kind)
        if not fires:
            return
        smallest = LOOKS[self.effects.game].smallest
        turn = chance.uniform(0.0, math.tau)
        if kind == WALL and self.effects.game in FACES_OUT:
            turn = math.atan2(-facing[2], facing[0])
        self.flames.append(Flame(place, kind, chance.randrange(len(fires)),
                                 smallest + (1.0 - smallest) * chance.random() ** 2,
                                 turn, lit, ends))

    def all_emitters(self):
        """Everything that may burn, the flames and the smoke before the rest."""
        return [emitter for fires in self._kinds.values() for fire in fires for emitter in fire]

    def on_arrows(self, arrows):
        """The fire of the archers' arrows (volley.arrows_at). Its trail ends where it
        hits; its flame dies with the hole's."""
        import particle_assets
        found = []
        burning = [own for fire in self._kinds.get(ARROW, ()) for own in fire]
        for middle, way, sticks, number in arrows:
            # In the file, which is not mirrored as the model is, the tip is at +x.
            matrix = volley.pointed(middle, way, 1.0)
            left = min(1.0, (SECONDS - (sticks or 0.0)) / DYING)
            for part, own in enumerate(burning):
                is_trail = own.record["matrix"][12] < 0.0
                if left <= 0.0 or (is_trail and sticks is not None):
                    continue
                tint = own.record.get("tint") or (1.0, 1.0, 1.0, 1.0)
                record = {**own.record, "index": 8 * number + part,
                          "matrix": package_glb.mul_mat4(matrix, own.record["matrix"]),
                          "tint": (*tint[:3], tint[3] * left)}
                found.append(particle_assets.Emitter(record, own.effect, own.textures,
                                                     game=own.game, maps=own.maps))
        return found

    def emitters(self, seconds, radius):
        """What burns *seconds* after the hole was lit, as particle_playback draws it."""
        import particle_assets
        found = []
        for number, flame in enumerate(self.flames):
            share = strength(flame, seconds)
            if share <= 0.0:
                continue
            fit = min(1.0, self._fits[flame.kind][flame.number] * radius) or 1.0
            size = fit * flame.size
            fire = self._kinds[flame.kind][flame.number]
            parts = [(own, own.record["matrix"], flame.place, size) for own in fire]
            look = LOOKS[fire[0].game]
            if flame.kind in (WALL, ROOF) and look.tongue:
                tall = size * look.tall / (self._fits[flame.kind][flame.number] or 1.0)
                x, y, z = flame.place
                parts = [(own, [*own.record["matrix"][:12], 0.0, 0.0, 0.0, 1.0],
                          (x, y + up * share * tall, z), size * large)
                         for (up, large), own in zip(look.tongue, itertools.cycle(fire))]
            damage = round(share * (DAMAGES - 1))
            for part, (own, own_place, place, size) in enumerate(parts):
                grown = own.record["growth"][damage]
                if grown <= 0.0:
                    continue
                matrix = package_glb.mul_mat4(placed(place, size, flame.turn), own_place)
                tint = own.record.get("tint") or (1.0, 1.0, 1.0, 1.0)
                shown = min(1.0, 2.0 * share) * (HAZE_BENDS if flame.kind == HAZE else 1.0)
                # The index sets where in its run it starts: the same in every frame.
                record = {**own.record, "index": 8 * number + part,
                          "matrix": [value * grown for value in matrix[:12]] + matrix[12:],
                          "tint": (*tint[:3], tint[3] * shown)}
                found.append(particle_assets.Emitter(record, own.effect, own.textures,
                                                     game=own.game, maps=own.maps))
        return found
