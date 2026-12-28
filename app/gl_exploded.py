"""The exploded view on the graphics card.

Every corner carries the number of its piece, and a small texture holds how far
each piece is moved now. The vertex programs add that after skinning and wind
(live_ground.GLSL), so animations play on and the shadows, the occlusion, the
outline and the picking follow. A wall that is cut into stories is drawn once
for each: every story has its own such texture, and the card clips the wall at
the story's ends. Nothing of it exists until a model is first taken apart.
"""
from __future__ import annotations

import ctypes
import functools
from array import array
from collections import Counter
from contextlib import contextmanager
from dataclasses import dataclass, field
from types import SimpleNamespace

import live_ground
import model_triangles
import piece_rows
import shards
import shared_geometry
import tumbling

UNIT = 35               # the texture slot; gl_viewer.LAST_TEXTURE_UNIT counts it
ROW = live_ground.PIECES_PER_ROW
FAR = 1.0e30            # the ends of what is not cut
GL_TEXTURE0 = 0x84C0
GL_TEXTURE_2D = 0x0DE1
GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER = 0x2801, 0x2800
GL_NEAREST = 0x2600
GL_CLIP_DISTANCE0 = 0x3000
GL_RGBA, GL_RGBA32F, GL_FLOAT = 0x1908, 0x8814, 0x1406


@dataclass(frozen=True)
class Numbers:
    """What the vertex buffers need to know of the pieces: *corners*: per
    corner; *copies*: material -> per copy of a mesh that is drawn many times;
    *shares*: material -> {piece: its share of the triangles}; *shifts*: those of
    shared_geometry.material_shifts, which take a moment in a large model."""
    corners: array
    copies: dict
    shares: dict
    shifts: dict = field(default_factory=dict)


def numbers(model, piece_of, things=None, copies=None):
    """The Numbers of *model*, laid out as GLViewer.upload lays out its corners.
    It only reads, so it can be made beside the drawing. *things*: the small things on
    the pieces (small_things.Things), which have numbers of their own; *copies*: those of
    the copies of a mesh that are on several pieces (model_parts.Split.copies)."""
    own_numbers = piece_of if things is None else things.numbers
    skinned = getattr(model, "skin", None) is not None
    shifts = shared_geometry.material_shifts(model) if skinned else {}
    grounds = getattr(model, "corner_grounds", None) or None
    per_material, own_grounds, counts, in_piece = {}, {}, {}, {}
    for start, stop in shared_geometry.drawn_ranges(model, shifts):
        for material, first, last in model_triangles.between(model, start, stop):
            per_material.setdefault(material, array(own_numbers.typecode)).extend(
                own_numbers[first:last])
            in_piece.setdefault(material, Counter()).update(piece_of[first:last])
            if grounds:
                own_grounds.setdefault(material, array("f")).extend(
                    grounds[first * 3:last * 3])
    pieces, shares = array("f"), array("f")
    for material in sorted(per_material):
        own = per_material[material]
        counts[material] = {piece: count / len(own)
                            for piece, count in in_piece[material].items()}
        pieces.extend(array("f", own))
        shares.extend(own_grounds.get(material, ()))
    pieces = array("f", (piece + 1 for piece in pieces))        # 0: no piece
    corners = array("f", bytes(4 * live_ground.CORNER_FLOATS * 3 * len(pieces)))
    if grounds:
        corners[1::3] = shares
    for corner in range(3):
        corners[corner * 3 + 2::9] = pieces
    runs = {}                   # material -> its shared runs
    for run in model.shared_runs if shifts else ():
        runs.setdefault(model_triangles.material_at(model, run.source), []).append(run)
    found = {material: _copy_numbers(runs[material], own_numbers, copies)
             for material in shifts}
    on = {start: list(map(things.piece_of, each)) for start, each in (copies or {}).items()}
    for material in shifts:
        own = _copy_numbers(runs[material], piece_of, on)
        counts[material] = {piece: own.count(piece) / len(own) for piece in set(own)}
    return Numbers(corners, _uploaded(found), counts, shifts)


def _copy_numbers(runs, numbers, copies=None):
    """The number of each copy of the first mesh of *runs*, those of one material, in
    shared_geometry.material_shifts' order: what *copies* has for its mesh, else what
    *numbers* has for the triangles of that."""
    return [number for run in runs if run.source == runs[0].source
            for number in (copies or {}).get(run.start)
            or [numbers[run.start]] * shared_geometry.times(run.places)]


def _uploaded(copies):
    """The copies' pieces as the shaders count them, from 1."""
    return {material: [piece + 1 for piece in own] for material, own in copies.items()}


class PieceMoves:
    """The pieces' numbers and their moves for one renderer's model."""

    def __init__(self, gl):
        self.gl = gl
        self.numbers = None         # of the pieces the buffers have now
        self._moves = None          # the exploded_motion.Explosion shown
        self._version = None
        self._rows = {}             # story -> _Rows, without the library
        self._written = None        # the piece_rows.PieceRows of the split shown
        self._texels = []           # what it filled last, one a story
        self._counts = None, None, None, {}   # (numbers, split), material -> what ``stories`` says
        self._moved = None, False   # (version, the answer of ``moved`` for it)
        self._textures = []         # one a story
        self._only = None, []       # (version, pieces), the same for those pieces alone
        self._chosen = False        # those are bound now
        self._picking = False

    def forget(self):
        """Another model is in the buffers: nothing is apart."""
        self.numbers = self._moves = self._version = None
        self._rows, self._counts = {}, (None, None, None, {})
        self._written, self._texels = None, []
        self._moved = None, False
        self._only = None, self._only[1]    # it would keep the old model in memory

    def follow(self, explosion):
        """Show the pieces as *explosion* (None: together) has them; True when
        they moved since the last frame."""
        version = (explosion, explosion.version) if explosion is not None else None
        if version == self._version:
            return False
        self._moves, self._version = explosion, version
        if explosion is not None:
            self._upload(self._all_texels(explosion), self._textures)
        return True

    def _all_texels(self, explosion):
        """The _texels of every story now."""
        count = _most(explosion.split, getattr(explosion, "shards", None))
        self._texels = self._from_rust(explosion, count, self._texels)
        if self._texels:
            return self._texels
        for story in range(count):
            rows = self._rows.get(story)
            if rows is None or not rows.follow(explosion):
                self._rows[story] = _Rows(explosion, story)
        return [self._rows[story].texels for story in range(count)]

    def _from_rust(self, explosion, count, texels):
        """The same from rust/crowd, in *texels* where they fit; empty without it."""
        split = explosion.split
        if piece_rows.compiled() is None:
            return []
        if self._written is None or self._written.split is not split:
            self._written = piece_rows.PieceRows(split, shards.entries, shards.grid_row,
                                                 FAR, UNCUT, shards.CELLS)
        length = _length(explosion)
        if len(texels) != count or len(texels[0]) != length:
            texels = [array("f", bytes(4 * length)) for _story in range(count)]
        return texels if self._written.write(explosion, texels) else []

    @contextmanager
    def only(self, pieces):
        """What is drawn meanwhile leaves out all but *pieces* (None: nothing)."""
        if pieces is None or self._moves is None:
            yield
            return
        key, textures = self._only
        if key != (self._version, pieces):
            split = self._moves.split
            shown = SimpleNamespace(offsets=self._moves.offsets, split=split, faded=[
                0.0 if piece in pieces else 1.0 for piece in range(len(split.boxes))],
                things_moved=getattr(self._moves, "things_moved", {}),
                turns=getattr(self._moves, "turns", {}),
                hidden=getattr(self._moves, "hidden", ()),
                shown_things=pieces, shards=getattr(self._moves, "shards", None))
            count = _most(split, shown.shards)
            self._upload(self._from_rust(shown, count, []) or [
                _texels(shown, story) for story in range(count)], textures)
            self._only = (self._version, pieces), textures
        self._chosen = True
        self._bind_story(0)         # the program in use may not be bound again
        try:
            yield
        finally:
            self._chosen = False
            self._bind_story(0)

    @property
    def _bound(self):
        return self._only[1] if self._chosen else self._textures

    @property
    def moved(self):
        """Whether any piece is away from its place, or faded."""
        moves = self._moves
        if moves is None:
            return False
        if self._moved[0] != (moves, moves.version):
            self._moved = (moves, moves.version), (
                any(map(any, moves.offsets)) or any(moves.faded)
                or bool(getattr(moves, "hidden", ()))
                or bool(getattr(getattr(moves, "shards", None), "poses", ()))
                or any(map(any, moves.things_moved.values())))
        return self._moved[1]

    def centre(self, block):
        """The middle of a material's corners where its pieces are now."""
        home = block["centroid"]
        if not self.moved or self.numbers is None:
            return home
        shares = self.numbers.shares.get(block["material"], {})
        split, offsets = self._moves.split, list(self._moves.offsets)
        for piece, (_cuts, own) in split.stories.items():
            offsets[piece] = [sum(offsets[story][axis] for story in own) / len(own)
                              for axis in range(3)]
        return [home[axis] + sum(offsets[int(piece)][axis] * share
                                 for piece, share in shares.items()) for axis in range(3)]

    def bind(self, locations, picking=False):
        """Set the current program's uniforms (gl_viewer calls it for each).
        *picking*: the click asks for the piece, also while nothing is moved."""
        gl = self.gl
        self._picking = picking
        on = (self.numbers is not None
              and (self.moved or (picking and self._moves is not None)))
        gl.glUniform1i(locations[live_ground.PIECES_UNIFORM], int(on))
        # Its own slot also while off: two kinds of sampler may not share one.
        gl.glUniform1i(locations[live_ground.MOVES_UNIFORM], UNIT)
        if on:
            gl.glActiveTexture(GL_TEXTURE0 + UNIT)
            gl.glBindTexture(GL_TEXTURE_2D, self._bound[0])
            gl.glActiveTexture(GL_TEXTURE0)

    @property
    def cut(self):
        """What ``stories`` depends on besides the block; None: nothing is drawn twice."""
        if self.numbers is None or self._moves is None or not (self.moved or self._picking):
            return None
        return self.numbers, self._moves.split, getattr(self._moves, "shards", None)

    def stories(self, block):
        """How many times *block* has to be drawn, see ``each_story``."""
        if self.numbers is None or self._moves is None or not (self.moved or self._picking):
            return 1
        split, broken = self._moves.split, getattr(self._moves, "shards", None)
        if (self._counts[0] is not self.numbers or self._counts[1] is not split
                or self._counts[2] is not broken):
            self._counts = self.numbers, split, broken, {}
        counts, material = self._counts[3], block["material"]
        if material not in counts:      # asked for by every draw of every pass
            counts[material] = max((shards.draws(split, broken, piece)
                                    for piece in self.numbers.shares.get(material, ())),
                                   default=1)
        return counts[material]

    def each_story(self, count):
        """Go through the first *count* stories: what is drawn at each step is
        only what belongs to that one."""
        gl = self.gl
        for clip in live_ground.STORY_CLIPS:
            gl.glEnable(GL_CLIP_DISTANCE0 + clip)
        for story in range(count):
            self._bind_story(story)
            yield story
        self._bind_story(0)
        for clip in live_ground.STORY_CLIPS:
            gl.glDisable(GL_CLIP_DISTANCE0 + clip)

    def _bind_story(self, story):
        self.gl.glActiveTexture(GL_TEXTURE0 + UNIT)
        self.gl.glBindTexture(GL_TEXTURE_2D, self._bound[story])
        self.gl.glActiveTexture(GL_TEXTURE0)

    def destroy(self):
        for texture in self._textures + self._only[1]:
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(texture)))
        self._textures, self._only = [], (None, [])

    def _upload(self, stories, textures):
        gl = self.gl
        gl.glActiveTexture(GL_TEXTURE0 + UNIT)
        for number, texels in enumerate(stories):
            if number == len(textures):
                handle = ctypes.c_uint()
                gl.glGenTextures(1, ctypes.byref(handle))
                textures.append(handle.value)
            gl.glBindTexture(GL_TEXTURE_2D, textures[number])
            gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST)
            gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST)
            gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA32F, 2 * ROW, len(texels) // (8 * ROW), 0,
                            GL_RGBA, GL_FLOAT, ctypes.c_void_p(texels.buffer_info()[0]))
        gl.glActiveTexture(GL_TEXTURE0)


def _most(split, broken=None):
    """How often the piece that is drawn most often is: once for each story and each chunk."""
    more = {*split.stories, *(broken.cells if broken is not None else ())}
    return max((shards.draws(split, broken, piece) for piece in more), default=1)


class _Rows:
    """The _texels of one story, kept from frame to frame: while pieces hang in the air
    only they move, a few of thousands of rows."""

    def __init__(self, explosion, story):
        self.texels = _texels(explosion, story)
        self._made = self._key(explosion)
        split, turns = explosion.split, getattr(explosion, "turns", {})
        pieces, things = len(explosion.offsets), getattr(split, "things", None)
        self._first = pieces + (len(things.hosts) if things else 0) + 1     # of the turns
        self._pieces = []           # (where its move stands, the piece whose move it is)
        for piece in range(pieces):
            own = split.stories[piece][1] if piece in split.stories else (piece,)
            shown = own[story] if story < len(own) else None        # nothing of it is drawn
            if shown in turns:
                self._pieces.append((piece * 8 + 8, shown))
        self._things = [(number * 8 + 8, number, host) for number, host in enumerate(
            things.hosts, things.first) if number in turns or host in turns
                        ] if things and story == 0 else []

    @staticmethod
    def _key(explosion):
        return explosion, getattr(explosion, "stands", explosion.version), tuple(
            getattr(explosion, "turns", ()))

    def follow(self, explosion):
        """Take over what hangs in the air; False when more than that is different."""
        if self._made != self._key(explosion) or getattr(explosion, "shards", None) is not None:
            return False
        texels, offsets, moved = self.texels, explosion.offsets, explosion.things_moved
        for at, piece in self._pieces:
            texels[at:at + 3] = array("f", offsets[piece])
        for at, thing, host in self._things:
            x, y, z = offsets[host]
            if thing in moved:
                a, b, c = moved[thing]
                x, y, z = x + a, y + b, z + c
            texels[at:at + 3] = array("f", (x, y, z))
        turns = _turn_rows(explosion.turns)
        texels[self._first * 8:self._first * 8 + len(turns)] = turns
        return True


def _length(explosion):
    """How many floats the _texels of a story have."""
    things, broken = getattr(explosion.split, "things", None), getattr(explosion, "shards", None)
    turns = getattr(explosion, "turn_count", None)      # without fetching them (moving_pieces)
    rows = len(explosion.split.boxes) + (len(things.hosts) if things else 0) + 1 + (
        len(getattr(explosion, "turns", ())) if turns is None else turns)
    if broken is not None:
        rows += len(broken.parts) + 2 * sum(broken.parts.values())
    return (rows + ROW - 1) // ROW * ROW * 8


UNCUT = 0.25            # stands for the row of what is not turned, but has a minus


def _turn_rows(turns):
    """The rows of what is turned: ``(quaternion)`` and ``(its pivot, 0)`` of each."""
    rows = []
    for spin, angle in turns.values():
        rows += tumbling.quaternion(spin, angle)
        rows += spin.pivot
        rows.append(0.0)
    return array("f", rows)


def _texels(explosion, story):
    """For each number of a piece, counted from 1, what the *story*-th drawing
    shows of it: ``(its move, the faded share)`` and ``(lowest height, highest
    height, the piece it is, the row of its turn)``, 0 for one that is not turned. The
    turns come last: ``(quaternion)`` and ``(the point it turns about, 0)``. The row has a
    minus for what is drawn under the ground as well: that itself (Slice.floor)."""
    offsets, faded, stories = explosion.offsets, explosion.faded, explosion.split.stories
    things = getattr(explosion.split, "things", None)
    small = len(things.hosts) if things else 0
    turns = getattr(explosion, "turns", {})
    first = len(offsets) + small + 1                # with the first: no piece
    turn_of = {number: first + place for place, number in enumerate(turns)}
    for piece in getattr(getattr(explosion, "flight", None), "uncut", ()):
        turn_of[piece] = -turn_of.get(piece, UNCUT)
    broken = getattr(explosion, "shards", None)
    if broken is not None and not broken.poses:
        broken = None
    chunks, chunk_row, thing_row = (shards.rows(broken, first + len(turns)) if broken is not None
                                    else ((), {}, {}))
    texels = array("f", bytes(4 * _length(explosion)))
    drawn = _nowhere(first)
    if story == 0:                                          # all but the cut ones is drawn once
        drawn[4::8] = array("f", [-FAR]) * first
        drawn[5::8] = array("f", [FAR]) * first
    texels[:len(drawn)] = drawn
    often = stories if broken is None else {*stories, *broken.poses}
    for piece in range(len(offsets)) if story == 0 else often:
        ends, shown, chunk = (-FAR, FAR), piece, None
        if piece in often:
            drawn = shards.entries(explosion.split, broken, piece)
            if story >= len(drawn):
                texels[piece * 8 + 12:piece * 8 + 14] = array("f", (FAR, -FAR))
                continue
            shown, chunk, *ends = drawn[story]
            ends = max(-FAR, ends[0]), min(FAR, ends[1])
        way, turn = offsets[shown], turn_of.get(shown, 0.0)
        if chunk is not None:
            way, turn = broken.poses[shown][chunk][0], chunk_row[shown, chunk]
        texels[piece * 8 + 8:piece * 8 + 16] = array(
            "f", (*way, faded[shown], *ends, shown + 1, turn))
    if small and story == 0:
        _add_things(texels, explosion, things, turn_of)
        if broken is not None:
            for number, on in broken.things.items():
                if on in thing_row:
                    at = number * 8 + 8
                    texels[at:at + 3] = array("f", broken.poses[on[0]][on[1]][0])
                    texels[at + 7] = thing_row[on]
    if turns:
        texels[first * 8:(first + len(turns)) * 8] = _turn_rows(turns)
    if chunks:
        at = (first + len(turns)) * 8
        texels[at:at + len(chunks)] = array("f", chunks)
    return texels


@functools.lru_cache(maxsize=8)
def _numbered(count):
    rows = array("f", bytes(32 * count))
    rows[4::8] = array("f", [FAR]) * count
    rows[5::8] = array("f", [-FAR]) * count
    rows[6::8] = array("f", range(count))
    return rows


def _nowhere(count):
    """The rows of *count* numbers of which a story draws nothing."""
    return _numbered(count)[:]


def _add_things(texels, explosion, things, turn_of):
    """The rows of the small things: with their piece, and what they came off it."""
    offsets, faded, moved = explosion.offsets, explosion.faded, explosion.things_moved
    own_share = getattr(explosion, "things_faded", {})
    alone, gone = explosion.shown_things, getattr(explosion, "hidden", ())
    hosts, first = things.hosts, things.first
    start = first * 8 + 8
    stop = start + 8 * len(hosts)
    # Column by column: a crowd has thousands of them.
    for column, values in enumerate(zip(*[offsets[host] for host in hosts])):
        texels[start + column:stop:8] = array("f", values)
    texels[start + 3:stop:8] = array("f", [faded[host] for host in hosts])
    if turn_of:
        texels[start + 7:stop:8] = array("f", [
            turn_of.get(number) or turn_of.get(host, 0.0)
            for number, host in enumerate(hosts, first)])
    for number in {*alone, *gone, *moved}:
        if not first <= number < first + len(hosts):
            continue
        host, at = hosts[number - first], number * 8 + 8
        hidden = 1.0 if number in gone else 0.0 if number in alone else faded[host]
        if number in moved:
            (x, y, z), (a, b, c) = offsets[host], moved[number]
            texels[at:at + 3] = array("f", (x + a, y + b, z + c))
            hidden = max(hidden, own_share.get(number, 0.0))
        texels[at + 3] = hidden
