"""The simpler meshes of people on the graphics card.

The rest of the viewer knows the finest mesh alone. Where a figure has simpler meshes
(``model.place_levels``, for example crowd_levels_117.Chooser), it is drawn with the mesh
the game would take for the camera of the frame: an audience (model_places) with one for
all places of a figure, somebody who walks (``walkers``) with his own.

A block keeps its stretch of the copies' buffer whatever its people are drawn with; only
the order within it changes. So a draw list names every level of a block for good, and
``version`` tells when their numbers (``numbers``) are others: people who walk change
their mesh all the time, and to make all lists anew took longer than drawing them.
"""
from __future__ import annotations

import bisect
import ctypes
import math
from array import array

import gl_corners

ATTRIBUTES = ((0, 3), (1, 2), (4, 3), (2, 4), (3, 4))   # place, floats: position ... weights
CORNER_FLOATS = 16
GL_ARRAY_BUFFER, GL_DYNAMIC_DRAW, GL_FLOAT = 0x8892, 0x88E8, 0x1406
ROUND = 8       # in so many pictures all who walk are looked at once: the viewer's own choice


def vertices(model):
    """``(corners, {material: (figure, {level: (first corner, corners)})})`` of
    the people of *model*; empty without simpler meshes."""
    data, found = array("f"), {}
    chooser = getattr(model, "place_levels", None)
    if chooser is None:
        return data, found
    for material, (offset, turned) in sources(model).items():
        info = model.material_info.get(material, {})
        name, slot = info.get("model_path", "").lower(), info.get("rdm_material_index")
        if name not in chooser.figures or slot is None:
            continue
        ranges = {}
        for level, slots in chooser.figures[name].meshes.items():
            own = array("f", slots.get(int(slot), ()))
            for joint in range(8, 12):
                own[joint::CORNER_FLOATS] = array(
                    "f", (value + offset for value in own[joint::CORNER_FLOATS]))
            if turned:
                own = _other_way_round(own)
            ranges[level] = len(data) // CORNER_FLOATS, len(own) // CORNER_FLOATS
            data.extend(own)
        found[material] = name, ranges
    return data, found


def sources(model):
    """material -> (joint offset, turned over) of the first copy, for all that is drawn at
    places and all people who walk."""
    return {**walkers(model), **model.place_sources}


def walkers(model):
    """The ``sources`` of the people with a skeleton that a feedback moves."""
    skin = getattr(model, "skin", None)
    offsets = getattr(skin, "offsets", None)
    people = {part for part, *_rest in getattr(model, "_feedback_parts", None) or ()}
    if not offsets or not people:
        return {}
    first = {offsets[part] for part in people}
    # Its texture is turned or moved: the simpler meshes have the coordinates of the file.
    return {material: source for material, source in model.mesh_sources.items()
            if source[0] in first
            and not (model.material_info.get(material) or {}).get("uv_matrix")}


def _other_way_round(corners):
    """*corners* with the last two of each triangle swapped."""
    size = CORNER_FLOATS
    turned = array("f")
    for at in range(0, len(corners), 3 * size):
        turned += (corners[at:at + size] + corners[at + 2 * size:at + 3 * size]
                   + corners[at + size:at + 2 * size])
    return turned


class _Block:
    """A material's copies: whose each is, and the stretch of the buffer that they share."""

    __slots__ = ("first", "levels", "whose", "copies")

    def __init__(self, first, levels, whose, copies):
        self.first = first          # its first float in the buffer
        self.levels = levels        # the finest one and those that its figure has
        self.whose = whose          # per copy the key of the person or stand, or None
        self.copies = copies        # the numbers of each


class PlaceLevels:
    """The simpler meshes of one renderer's model, and which are in use."""

    def __init__(self, gl):
        self.gl = gl
        self._array = self._corners = self._sorted = 0
        self._shared = gl_corners.Corners()
        self._parts = {}        # material -> (figure, {level: (first corner, corners)})
        self._sources = {}      # material -> joint offset of its first copy
        self._offsets = ()      # of the model's skeletons
        self._chooser = None
        self.version = 0
        self.forget()

    def upload(self, model):
        """Take over *model*'s; leaves its own vertex array bound."""
        data, self._parts = vertices(model)
        self._chooser = getattr(model, "place_levels", None)
        self.forget()
        if not data:
            self._parts = {}
            return
        self._sources = {material: offset for material, (offset, _turned) in
                         sources(model).items()}
        self._offsets = getattr(model.skin, "offsets", ())
        gl = self.gl
        if not self._array:
            made = ctypes.c_uint(), (ctypes.c_uint * 2)()
            gl.glGenVertexArrays(1, ctypes.byref(made[0]))
            gl.glGenBuffers(2, made[1])
            self._array, (self._corners, self._sorted) = made[0].value, made[1]
        gl.glBindVertexArray(self._array)
        self._fill(self._corners, data)
        self._shared.upload(gl, gl_corners.first_like(len(data) // CORNER_FLOATS, (data,)))
        before = 0
        for location, floats in ATTRIBUTES:
            gl.glEnableVertexAttribArray(location)
            gl.glVertexAttribPointer(location, floats, GL_FLOAT, 0, CORNER_FLOATS * 4,
                                     ctypes.c_void_p(before * 4))
            before += floats

    def take_copies(self, blocks, copies, floats):
        """*copies*: what the *blocks* draw, *floats* numbers each."""
        self.forget()
        if not self._parts:
            return
        self._copies, self._floats = copies, floats
        for block in blocks:
            if "first_shift" not in block:
                continue
            first, material = block["first_shift"], block["material"]
            figure, ranges = self._parts.get(material, (None, {}))
            own = [copies[at:at + floats] for at in
                   range(first, first + block["copies"] * floats, floats)]
            whose = self._whose(figure, material, block, own)
            self._blocks[first] = _Block(first, (0, *sorted(ranges)), whose, own)
            for key in set(whose) - {None}:
                self._shown_by.setdefault(key, []).append(first)

    def _whose(self, figure, material, block, copies):
        """Per copy the key of who it is; notes them."""
        if figure is None:
            return [None] * len(copies)
        whose = []
        for places, times in block.get("placed") or [(None, 1)] * len(copies):
            key = None
            if places is not None:
                key = figure, id(places)
                self._stands[key] = places
            else:
                joint = self._sources[material] + int(copies[len(whose)][0])
                part = bisect.bisect_left(self._offsets, joint)
                if part < len(self._offsets) and self._offsets[part] == joint:
                    key = figure, "part", part
                    self._walkers[key] = part
            whose += [key] * times
        return whose

    def forget(self):
        self._copies, self._floats = array("f"), 0
        self._blocks = {}       # first float -> _Block
        self._shown_by = {}     # key -> the first floats of the blocks that show it
        self._stands = {}       # key -> model_places.Places
        self._walkers = {}      # key -> the skeleton of who walks
        self._people = None     # (keys, crowd_levels_117.Rows) of the stands, of the walkers
        self._camera = None
        self._chosen = {}       # key -> level
        self._numbers = {}      # (first float of a block, level) -> (first float, copies)
        self._turn = 0          # whose turn it is among those who walk
        self.stands = object()  # another one whenever the draws of ``runs`` are others

    def look(self, proj, view, distance=None, stand=None, everybody=True):
        """Choose for the camera of the frame (Chooser.level); True when
        something is drawn with another mesh than before. *stand(part)*: the matrix that
        places a skeleton now, or None. Without *everybody* only some of those who walk
        are looked at, the others in the next pictures."""
        if not self._parts or not self._blocks:
            return False
        camera = tuple(proj), tuple(view), distance
        chosen, changed = self._chosen, set()

        def choose(keys, rows, looked_at):
            levels = rows.levels(view, proj, distance)
            for number in looked_at:
                key = keys[number]
                if chosen.get(key, 0) != levels[number]:
                    chosen[key] = levels[number]
                    changed.add(key)

        if self._people is None:
            self._people = tuple((keys, self._chooser.rows([key[0] for key in keys]))
                                 for keys in (list(self._stands), list(self._walkers)))
            for number, places in enumerate(self._stands.values()):
                self._people[0][1].place(number, places.world)
        if camera != self._camera and self._stands:
            choose(*self._people[0], range(len(self._stands)))
        if stand is not None and self._walkers:
            (keys, rows), there = self._people[1], []
            for number in self._next_walkers(everybody):
                world = stand(self._walkers[keys[number]])
                if world is not None and any(world):
                    rows.place(number, world)
                    there.append(number)
            choose(keys, rows, there)
        self._camera = camera
        if not self._numbers:           # the first picture
            self._fill(self._sorted, array("f", [value for block in self._blocks.values()
                                                 for value in self._sort(block)]))
            self.stands = object()
        elif changed:
            self.gl.glBindBuffer(GL_ARRAY_BUFFER, self._sorted)
            for first in {first for key in changed for first in self._shown_by.get(key, ())}:
                data = self._sort(self._blocks[first])
                self.gl.glBufferSubData(GL_ARRAY_BUFFER, first * 4, len(data) * 4,
                                        ctypes.c_void_p(data.buffer_info()[0]))
        else:
            return False
        self.version += 1
        return True

    def _next_walkers(self, everybody):
        """The numbers of those whose turn it is."""
        count = len(self._walkers)
        if everybody:
            return range(count)
        many = math.ceil(count / ROUND)
        first = self._turn if self._turn < count else 0
        self._turn = first + many
        return range(first, min(first + many, count))

    def _sort(self, block):
        """The copies of *block* level by level; notes the ``numbers`` of each."""
        sorts = {level: array("f") for level in block.levels}
        for key, copy in zip(block.whose, block.copies, strict=True):
            sorts[self._chosen.get(key, 0) if key else 0].extend(copy)
        out = array("f")
        for level, own in sorts.items():
            self._numbers[block.first, level] = (block.first + len(out),
                                                 len(own) // self._floats)
            out.extend(own)
        return out

    def _fill(self, buffer, data):
        self.gl.glBindBuffer(GL_ARRAY_BUFFER, buffer)
        self.gl.glBufferData(GL_ARRAY_BUFFER, len(data) * data.itemsize,
                             ctypes.c_void_p(data.buffer_info()[0]), GL_DYNAMIC_DRAW)

    def runs(self, block):
        """``[(level, first float, copies)]`` of *block* in ``buffer``, for every level
        that it has, or None: all its copies as they are."""
        own = self._blocks.get(block["first_shift"])
        if own is None or not self._numbers:
            return None
        return [(level, *self._numbers[own.first, level]) for level in own.levels]

    def numbers(self, run):
        """``(first float, copies)`` now of *run*: (first float of a block, level)."""
        return self._numbers[run]

    def bind(self):
        self.gl.glBindVertexArray(self._array)

    def range_of(self, block, level):
        """``corners`` without binding anything."""
        return self._parts[block["material"]][1][level]

    @property
    def buffer(self):
        return self._sorted

    def corners(self, block, level):
        """``(first corner, corners)`` of *level*'s mesh; binds its vertex array."""
        self.bind()
        return self.range_of(block, level)

    def counts(self):
        """Level -> how many figures are drawn with it."""
        levels = list(self._chosen.values())
        return {level: levels.count(level) for level in sorted(set(levels))}

    def destroy(self):
        if self._array:
            self.gl.glDeleteVertexArrays(1, ctypes.byref(ctypes.c_uint(self._array)))
            self.gl.glDeleteBuffers(2, (ctypes.c_uint * 2)(self._corners, self._sorted))
            self._shared.destroy(self.gl)
        self._array = self._corners = self._sorted = 0
        self._parts = {}
        self.forget()
