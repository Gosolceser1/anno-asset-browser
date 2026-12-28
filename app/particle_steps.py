"""The effects of a package in one picture, worked out by the compiled library (rust/picture,
sprites.rs): which of them run, where they stand, their colour, their order, and the rows for the
graphics card (gl_particle_rows).

``particle_playback.frame_draws`` is the rule. It still works out the effects that leave their
particles behind, streams, and those whose owner the library does not know (owner_steps); all
effects without the library.
"""
from __future__ import annotations

import math
import struct
import weakref
from array import array

import figure_steps
import gl_particle_rows
import live_ground
import owner_steps
import particle_lamps_117
import particle_playback
import particle_scene
import rust_library
from figure_steps import address
from rdm_skin import IDENTITY

_GIVEN = 1 + 4 + 1 + 16         # rust/picture sprite_calls.rs: there is one, tint, size, matrix
_LIVE, _SHOWS = 1, 2
_RUNS = {particle_playback.RUN_OWN: 0.0, particle_playback.RUN_CLIP: 1.0}
_OFF = 2.0
_NONE = -1.0
_ALONE = 0xFFFFFFFF             # the row of a batch that the library does not know
_STATES = ("daySlice", "fileGates", "conditionClock")   # live_tint asks a clock for these


def _place_of(name):
    """Where the value *name* begins in a row, in numbers of 4 bytes."""
    at = 0
    for kind, own in gl_particle_rows.FIELDS:
        if own == name:
            return at
        at += gl_particle_rows._SIZES[kind]
    raise KeyError(name)


_CHANGES = array("Q", map(_place_of, ("u_model", "u_tint", "u_time", "u_frame", "u_wind",
                                      "u_size")))
_LAMP_COUNT, _LAMPS = (4 * _place_of(name) for name in ("u_lamp_count", "u_lamp_place"))
_LAMP_ROWS = struct.Struct(f"<{8 * gl_particle_rows._LAMPS}f")


class Keeper:
    """The Steps of the effects that one pass draws again and again. A list of effects that is
    made anew for every picture is not worth them."""

    def __init__(self):
        self._last = self._made = None

    def draws(self, emitters, belongs_to, elapsed, camera, sheets, **around):
        """``frame_draws``; *belongs_to*: what is another one when *emitters* are others."""
        last, self._last = self._last, (belongs_to, len(emitters))
        same = last is not None and last[0] is belongs_to and last[1] == len(emitters)
        if not same:
            self._made = None
        elif self._made is None and around.get("scene") is not None:
            self._made = steps_of(emitters, sheets, around["scene"]) or False
        if not self._made:
            return particle_playback.frame_draws(emitters, elapsed, camera, sheets, **around)
        return self._made.draws(elapsed, camera, **around)


def steps_of(emitters, sheets, scene):
    """The Steps of *emitters*, or None when the library is not there or knows none of them."""
    calls = figure_steps.library_calls()
    if calls is None:
        return None
    made = Steps(calls, emitters, sheets, scene)
    return made if made.plain else None


class Steps:
    def __init__(self, calls, emitters, sheets, scene):
        """*scene*: a particle_scene.Scene of the game; its wind and lamps come anew."""
        self._calls, self._sheets = calls, sheets
        self._handle = calls["sprites_new"]()
        self._end = weakref.finalize(self, calls["sprites_free"], self._handle)
        self.plain, self._others, self._batches = [], [], []
        self._numbers, self._tinted, self._hangs = [], [], []
        still = particle_scene.Scene(scene.found)
        self._fade = scene.found.fade if scene.found is not None else None
        owners, places = owner_steps.owners_of(emitters)
        self.owners = owners
        for number, (emitter, owner) in enumerate(zip(emitters, places)):
            batches = self._add(emitter, owner, still) if owner is not None else None
            if batches is None:
                self._others.append((number, emitter))
                continue
            at = len(self.plain)
            self.plain.append(emitter)
            self._numbers.append(number)
            self._batches += [(at, batch) for batch in batches]
            if any(emitter.record.get(name) for name in _STATES) or (
                    emitter.record.get("daySlice") is not None):
                self._tinted.append(at)
            if getattr(emitter, "follow", None) is not None:
                self._hangs.append(at)
        for number, (_at, batch) in enumerate(self._batches):
            batch.steps = self, number
        count = len(self.plain)
        self._owner_places = [places[number] for number in self._numbers]
        self._lit_by_lamps = [number for number, (_at, batch) in enumerate(self._batches)
                              if batch.game == particle_lamps_117.GAME and "rtbk" in batch.maps]
        self._found = array("B", bytes(count))
        self._given = array("d", bytes(8 * _GIVEN * count))
        self._places = array("d", bytes(8 * 3 * count))
        self._middles = array("d", bytes(8 * 3 * count))
        self._depths = array("d", bytes(8 * count))
        self._order = array("I", bytes(4 * max(1, len(self._batches))))
        self._drawn = array("I", (0,))
        self._wind = array("d", (0.0, 0.0))
        self._rows = {}             # what the light and the shadow do -> the rows without motion

    def _add(self, emitter, owner, scene):
        """Hand *emitter* over; its SpriteBatches, None for one that stays with Python."""
        record, effect = emitter.record, emitter.effect
        if not record.get("bound", True) or any(
                effect.materials[k].line_type for k in emitter.textures):
            return None
        run = record.get("run") or {}
        hangs = getattr(emitter, "follow", None) is not None
        matrix = IDENTITY if hangs else record["matrix"]
        here = particle_playback.stands_with(
            emitter, matrix, record.get("tint") or (1.0,) * 4, 0.0)
        here.update(scene.around(emitter, matrix))
        view = {"view": IDENTITY}
        batches = particle_playback.material_batches(effect, here, view, self._sheets)
        found = scene.found
        steady = (found is not None and found.wind_step is not None
                  and found.wind_limit is not None)
        packed = array("d", (_NONE if owner == owner_steps.STANDS else owner,
                             _RUNS.get(run.get("mode"), _OFF)))
        if packed[1] == 1.0:
            windows = run.get("windows", ())
            packed.extend((run.get("length", 0.0), float(run.get("speed") or 1.0),
                           run.get("looped", True), len(windows)))
            packed.extend(value for window in windows for value in window)
        duration = effect.duration if effect.starts else 0.0
        packed.extend((
            run.get("replay") or 0.0, record.get("timeScale", 1.0), effect.looped,
            particle_playback.phase(record.get("index", 0), effect.duration), duration,
            float(effect.frame_count), *effect.center,
            record.get(live_ground.EXTRA, 0.0),
            effect.frame_time * record.get("timeScale", 1.0) * record.get("windImpact", 0.0)
            if steady else 0.0,
            *(record.get("tint") or (1.0,) * 4), *matrix, hangs, len(batches)))
        for batch in batches:
            packed.extend((batch.additive, batch.order, batch.game == "117" and
                           effect.materials[batch.material_index].distance_fade))
        if self._calls["sprites_add"](self._handle, address(packed), len(packed)):
            return None
        return batches

    def draws(self, elapsed, camera, bones=None, night=False, eye=None, ground=0.0, carry=None,
              thins=None, scene=None, trails=None, context=None):
        """``frame_draws`` of all of them."""
        answers, owned = (self.owners.answers(elapsed, eye, context) if self.owners is not None
                          else (None, 0))
        seen = answers and address(answers), owned
        self._ask("begin", elapsed, *seen, address(self._found))
        self._say(elapsed, answers, bones, night)
        self._ask("stand", *seen, address(self._given), ground, address(self._places))
        carried = self._carry(carry, thins) if carry is not None or thins is not None else None
        view, there = camera["view"], particle_scene.camera_place(camera["view"])
        fade = self._fade if scene is not None and scene.eye is not None else None
        given = array("d", (*view, *(scene.eye if fade else there), fade is not None,
                            *(fade or (0.0,) * 4)))
        self._ask("order", carried and address(carried), address(given), address(self._middles),
                  address(self._depths), address(self._order), address(self._drawn))
        self._blow(scene)
        found = [self._batches[number] for number in self._order[:self._drawn[0]]]
        self._shine(scene)
        if not self._others:
            return [batch for _at, batch in found]
        # Among equals the first effect of the package comes first.
        numbered = [(number, batch) for number, emitter in self._others
                    for batch in particle_playback.frame_draws(
                        [emitter], elapsed, camera, self._sheets, bones=bones, night=night,
                        eye=eye, ground=ground, carry=carry, thins=thins, scene=scene,
                        trails=trails, context=context)]
        for at, batch in found:
            batch.depth = self._depths[at]
            numbered.append((self._numbers[at], batch))
        numbered.sort(key=lambda one: one[0])
        return particle_playback.ordered([batch for _number, batch in numbered])

    def _ask(self, name, *given):
        done = self._calls["sprites_" + name](self._handle, *given)
        if done != rust_library.DONE:
            raise RuntimeError(f"the effects cannot be worked out ({name}: {done})")

    def _say(self, elapsed, answers, bones, night):
        """Tell the library what only Python knows of some: a colour that keeps a state of its
        own, and where a joint is."""
        for at in self._tinted:
            if not self._found[at] & _LIVE:
                continue
            emitter, owner = self.plain[at], self._owner_places[at]
            local = elapsed if owner == owner_steps.STANDS else answers[
                owner * owner_steps.ANSWER + 1]
            tint = particle_playback.live_tint(emitter, local, night) or (0.0,) * 4
            share = getattr(emitter, "share_run", None)
            self._give(at, tint, share.scale if share is not None else 1.0, None)
        for at in self._hangs:
            if self._found[at] & _SHOWS:
                self._give(at, None, None, self.plain[at].follow.now(bones))

    def _give(self, at, tint, size, matrix):
        given, first = self._given, at * _GIVEN
        if not given[first]:
            given[first:first + 6] = array("d", (
                1.0, *(self.plain[at].record.get("tint") or (1.0,) * 4), 1.0))
        if tint is not None:
            given[first + 1:first + 6] = array("d", (*tint, size))
        if matrix is not None:
            given[first + 6:first + _GIVEN] = array("d", matrix)

    def _carry(self, carry, thins):
        """How far each one is moved by the viewer, and what is left of it."""
        places, carried = self._places, array("d", bytes(32 * len(self.plain)))
        for at, emitter in enumerate(self.plain):
            x, y, z = places[3 * at:3 * at + 3]
            if x != x:                  # not drawn
                continue
            record, way = emitter.record, (0.0, 0.0, 0.0)
            if carry is not None:
                way = carry(record, [x, y, z])
                if way is None:
                    way = (math.nan,) * 3
            left = thins(record) if thins is not None and way[0] == way[0] else 1.0
            carried[4 * at:4 * at + 4] = array("d", (*way, left))
        return carried

    def _blow(self, scene):
        """The wind of this picture (particle_scene.wind_reach)."""
        found, wind = (scene.found, scene.wind) if scene is not None else (None, None)
        self._wind[0] = self._wind[1] = 0.0
        if found and wind and None not in (wind[1], found.wind_step, found.wind_limit):
            (x, z), strength = wind
            amount = min(strength, found.wind_limit) * found.wind_step
            self._wind[0], self._wind[1] = x * amount, z * amount

    def _shine(self, scene):
        """The lamps on each smoke that they light."""
        lamps = scene.lamps if scene is not None else None
        drawn = set(self._order[:self._drawn[0]]) if self._lit_by_lamps else ()
        smoke = {}
        for number in self._lit_by_lamps:
            if number in drawn:
                at, batch = self._batches[number]
                smoke.setdefault(at, []).append(batch)
        if not smoke:
            return
        found = lamps.at([tuple(self._middles[3 * at:3 * at + 3]) for at in smoke]) if (
            lamps is not None) else [()] * len(smoke)
        for batches, own in zip(smoke.values(), found):
            for batch in batches:
                batch.lamps = own

    def _still(self, light, soft, shaded, bends):
        """The row of each batch, but for what changes from picture to picture."""
        light_key = light and (light.get("exposure"), *sorted(
            (light.get("night_sprites") or {}).items()))
        key = light_key, soft, shaded, bends
        found = self._rows.get(key)
        if found is None:
            if len(self._rows) > 8:         # a day goes by
                self._rows.clear()
            found = array("f")
            for _at, batch in self._batches:
                lamps, batch.lamps = batch.lamps, ()
                found.frombytes(gl_particle_rows.ROW.pack(
                    *gl_particle_rows.row_of(batch, light, soft, shaded, bends)))
                batch.lamps = lamps
            self._rows[key] = found
        return found

    def fill(self, table, stride, batches, light, soft, shaded, bends):
        """Write the rows of *batches* into the bytearray *table*, *stride* bytes from one to
        the next."""
        numbers = array("I", (batch.steps[1] if batch.steps and batch.steps[0] is self
                              else _ALONE for batch in batches))
        still, where = self._still(light, soft, shaded, bends), array("f", bytes(len(table)))
        self._ask("rows", address(numbers), len(numbers), address(still),
                  gl_particle_rows.ROW.size // 4, address(_CHANGES), address(self._wind),
                  address(where), stride // 4)
        table[:] = where.tobytes()
        for row, (number, batch) in enumerate(zip(numbers, batches)):
            if number == _ALONE:
                gl_particle_rows.ROW.pack_into(
                    table, row * stride,
                    *gl_particle_rows.row_of(batch, light, soft, shaded, bends))
            elif batch.lamps and batch.game == particle_lamps_117.GAME:
                struct.pack_into("<i", table, row * stride + _LAMP_COUNT, len(batch.lamps))
                _LAMP_ROWS.pack_into(table, row * stride + _LAMPS,
                                     *gl_particle_rows.lamp_values(batch.lamps))
