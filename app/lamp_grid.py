"""Every lamp of a scene lights it: the games' clustered shading.

Both games keep all lamps in constant buffers and give each point only the lamps
near it (shipped data/shaders/include/constants_light.fxh and functions_light.fxh:
NUM_LIGHT_CLUSTERS_X/Y/Z cells that list the lamps reaching them). The number of
cells is read from the loaded game's own shader.

One difference that does not change the picture: the games cut the camera's view
into cells, every frame, for moving players and a whole island. Here the cells cut
the box around the lamps, so turning the camera costs nothing. The shader still
tests a lamp's reach itself, so any grid gives the same light.

While the exploded view moves them all, that is in every frame, the cells are larger: a
new grid is made faster than the light in it is drawn.

A lamp that moves by itself (it hangs on a bone) is *loose*: tested everywhere.
"""
from __future__ import annotations

import ctypes
import math
from array import array

import figure_steps
import rust_library
import lamp_steps
import scene_markers
import shader_sources

_SOURCE = "data/shaders/include/functions_light.fxh"
GL_UNIFORM_BUFFER = 0x8A11
GL_DYNAMIC_DRAW = 0x88E8
_BLOCK_BYTES = 65536        # constants_light.fxh: 4096 float4, the largest block of DX11
_FLOATS = 16                # of one lamp: four vec4
MAX_LAMPS = _BLOCK_BYTES // (_FLOATS * 4)
MAX_CELLS = _BLOCK_BYTES // 4
MAX_LISTED = _BLOCK_BYTES // 2
_COUNT_BITS = 16
_BLOCKS = ("LampData", "LampCells", "LampLists")
NO_MAP = (0.0, 0.0, 0.0)    # a lamp without a shadow map
_STILL = 1e-4               # metres: rounding, not movement
SLACK = 0.5             # metres a lamp that is carried about may go until its cells are found anew
MOVING = 2                  # times fewer cells a side while the exploded view moves the lamps
UNIFORMS = ("u_lamp_loose", "u_lamp_low", "u_lamp_cells_per_metre", "u_lamp_cells")

GLSL = """
layout(std140) uniform LampData { vec4 u_lamp[%d]; };    // position, reach; colour, falloff;
                                                           // direction, Phi (cos outer); Delta,
                                                           // corner and size of its shadow map
layout(std140) uniform LampCells { uvec4 u_lamp_cell[%d]; };   // first listed lamp << 16 | count
layout(std140) uniform LampLists { uvec4 u_lamp_list[%d]; };   // two lamps in each uint
uniform int u_lamp_loose;            // lamps tested everywhere; they come first
uniform vec3 u_lamp_low;             // the grid's low corner
uniform vec3 u_lamp_cells_per_metre;
uniform vec3 u_lamp_cells;           // cells along each axis; 0: no lamps

// First listed lamp and number of lamps of the cell around *p*.
ivec2 lamp_cell(vec3 p) {
    if (u_lamp_cells.x < 1.0) return ivec2(0);
    ivec3 size = ivec3(u_lamp_cells);
    ivec3 at = clamp(ivec3(floor((p - u_lamp_low) * u_lamp_cells_per_metre)), ivec3(0), size - 1);
    int cell = at.x + size.x * (at.y + size.y * at.z);
    uint listed = u_lamp_cell[cell >> 2][cell & 3];
    return ivec2(int(listed >> 16), int(listed & 0xffffu));
}

int listed_lamp(int index) {
    uint pair = u_lamp_list[index >> 3][(index >> 1) & 3];
    return int((index & 1) == 0 ? pair & 0xffffu : pair >> 16);
}
""" % (MAX_LAMPS * 4, MAX_CELLS // 4, MAX_LISTED // 8)


def cell_counts(game):
    """The loaded *game*'s cells along X, Y and Z; one single cell when its shader
    does not say (every lamp is then tested everywhere, with the same picture)."""
    counts = [shader_sources.source_constant(
        game, _SOURCE, r"#define\s+NUM_LIGHT_CLUSTERS_%s\s+(\d+)" % axis,
        "NUM_LIGHT_CLUSTERS_" + axis, parse=int) for axis in "XYZ"]
    return tuple(counts) if all(counts) else (1, 1, 1)


class Grid:
    """The cells around *spheres* ((position, reach) or None, by lamp): ``low``,
    ``scale`` (cells per metre), ``counts``, and what the shader reads of them (``packed``):
    ``cells`` and ``pairs``, with ``many`` lamps listed."""

    def __init__(self, spheres, counts):
        spheres = [(slot, *sphere) for slot, sphere in enumerate(spheres) if sphere]
        self.low, self.scale, self.counts = (0.0,) * 3, (0.0,) * 3, (0, 0, 0)
        self.cells, self.pairs, self.many = array("I"), array("I"), 0
        if not spheres:
            return
        low = [min(at[i] - reach for _slot, at, reach in spheres) for i in range(3)]
        high = [max(at[i] + reach for _slot, at, reach in spheres) for i in range(3)]
        size = [max(high[i] - low[i], _STILL) for i in range(3)]
        # The most cells along the longest side.
        longest = sorted(range(3), key=lambda i: -size[i])
        counts = [count for _axis, count in sorted(zip(longest, sorted(counts, reverse=True)))]
        while True:
            self.low, self.counts = tuple(low), tuple(counts)
            self.scale = tuple(counts[i] / size[i] for i in range(3))
            if math.prod(counts) <= MAX_CELLS:
                if not self._compiled(spheres):
                    self._pack(self._fill(spheres))
                if self.many <= MAX_LISTED or max(counts) == 1:
                    break
            counts = [max(1, count // 2) for count in counts]

    def _compiled(self, spheres):
        """``_fill`` and ``_pack`` by the compiled library (rust/picture lamp_cells.rs)."""
        calls = figure_steps.library_calls()
        if calls is None:
            return False
        lamps = array("d", (value for _slot, at, reach in spheres for value in (*at, reach)))
        slots = array("I", (slot for slot, _at, _reach in spheres))
        most = max(MAX_LISTED, len(spheres) + len(spheres) % 2)     # all of them in one cell fit
        frame, counts = array("d", (*self.low, *self.scale)), array("Q", self.counts)
        cells, pairs = (array("I", bytes(4 * size)) for size in (math.prod(counts), most // 2))
        many, address = array("Q", (0,)), figure_steps.address
        if calls["lamp_cells"](address(lamps), address(slots), len(slots), address(frame),
                               address(counts), most, address(cells), address(pairs),
                               address(many)) != rust_library.DONE:
            return False
        self.many, = many
        self.cells, self.pairs = cells, pairs[:(self.many + 1) // 2]
        return True

    def _fill(self, spheres):
        width, height, depth = self.counts
        cells = [[] for _ in range(width * height * depth)]
        for slot, at, reach in spheres:
            for z, away_z in self._along(2, at, reach):
                for y, away_y in self._along(1, at, math.sqrt(reach * reach - away_z)):
                    left = math.sqrt(max(reach * reach - away_z - away_y, 0.0))
                    row = width * (y + height * z)
                    first, last = self._span(0, at, left)
                    for cell in cells[row + first:row + last + 1]:
                        cell.append(slot)
        return cells

    def _span(self, axis, at, reach):
        """First and last cell within *reach*, one hundredth of a cell to spare."""
        middle = (at[axis] - self.low[axis]) * self.scale[axis]
        half = reach * self.scale[axis] + 0.01
        last = self.counts[axis] - 1
        return max(0, min(last, int(middle - half))), max(0, min(last, int(middle + half)))

    def _along(self, axis, at, reach):
        """(cell, squared distance from the lamp to it) of the cells within *reach*."""
        first, last = self._span(axis, at, reach)
        for cell in range(first, last + 1):
            start = self.low[axis] + cell / self.scale[axis]
            away = max(start - at[axis], at[axis] - start - 1.0 / self.scale[axis], 0.0)
            yield cell, min(away * away, reach * reach)

    def _pack(self, lamps_of):
        """The cells and the lists as the shader reads them. *lamps_of*: the lamps by cell."""
        self.many = sum(map(len, lamps_of))
        if self.many > MAX_LISTED:
            return
        self.cells, slots = array("I"), []
        for own in lamps_of:
            self.cells.append(len(slots) << _COUNT_BITS | len(own))
            slots += own
        slots += [0] * (len(slots) % 2)
        self.pairs = array("I", (low | high << 16
                                 for low, high in zip(slots[::2], slots[1::2])))

    def packed(self):
        """The shader's two blocks."""
        return self.cells, self.pairs


class LampGrid:
    """The lamps of one renderer on the graphics card."""

    def __init__(self, gl):
        self.gl = gl
        self.buffers = [self._buffer() for _ in _BLOCKS]
        self._bound = set()         # programs that know the blocks
        self._model = self._key = None
        self._loose, self._still, self._slots = set(), [], []
        self.grid = Grid((), (1, 1, 1))
        self._rough = False         # its cells are the larger ones
        self._carried = False       # the lamps went on since, by less than SLACK
        self.dropped = 0

    def _buffer(self):
        gl, handle = self.gl, ctypes.c_uint()
        gl.glGenBuffers(1, ctypes.byref(handle))
        gl.glBindBuffer(GL_UNIFORM_BUFFER, handle)
        gl.glBufferData(GL_UNIFORM_BUFFER, _BLOCK_BYTES, None, GL_DYNAMIC_DRAW)
        gl.glBindBuffer(GL_UNIFORM_BUFFER, 0)
        return handle

    def attach(self, program):
        """Give *program*'s blocks their buffers (needed even without lamps)."""
        if program in self._bound:
            return
        gl = self.gl
        for index, name in enumerate(_BLOCKS):
            gl.glUniformBlockBinding(program, gl.glGetUniformBlockIndex(program, name.encode()),
                                     index)
            gl.glBindBufferBase(GL_UNIFORM_BUFFER, index, self.buffers[index])
        self._bound.add(program)

    def update(self, model, lamps, lit, game, seconds, height, maps=()):
        """Upload *lamps* as they are at *seconds*. *lit*: ids of the shining
        ones; *height*: how far the ground and the exploded view have moved the lamps;
        *maps*: ``{id(lamp): (x, y, size)}`` of the shadow maps, 0..1."""
        self.dropped = max(0, len(lamps) - MAX_LAMPS)
        lamps = lamps[:MAX_LAMPS]
        self._arrange(model, lamps, game, height)
        data = array("f", bytes(len(lamps) * _FLOATS * 4))
        shining = [(lamp, slot) for lamp, slot in zip(lamps, self._slots) if id(lamp) in lit]
        rows = lamp_steps.rows_of([lamp for lamp, _slot in shining], game, seconds)
        for number, (lamp, slot) in enumerate(shining):
            data[slot * _FLOATS:(slot + 1) * _FLOATS] = _packed(
                rows, number, maps.get(id(lamp), NO_MAP) if maps else NO_MAP)
        self._upload(0, data)

    def _arrange(self, model, lamps, game, height):
        """New cells when the scene is new or a lamp started to move by itself."""
        # With the reach: the camera sizes the lamps of people too.
        places = [(*(lamp.get("pos") or (0.0, 0.0, 0.0)),
                   scene_markers.light_reach(lamp, game)) for lamp in lamps]
        if model is not self._model:
            self._model, self._key, self._loose = model, None, set()
        key = (game, height, len(lamps))
        moved = set()
        if key == self._key and not self._carried:
            moved = {index for index, (now, then) in enumerate(zip(places, self._still))
                     if now != then and index not in self._loose
                     and max(abs(a - b) for a, b in zip(now, then)) > _STILL}
            if not moved and not self._rough:
                return
        elif key != self._key and self._rough and self._near(places, key):
            self._key, self._carried = key, True
            return
        self._loose |= moved
        # All of them were carried away since the last frame: they may be in the next.
        self._rough = (self._key is not None and height != self._key[1]
                       and (game, len(lamps)) == self._key[::2])
        self._key, self._still, self._carried = key, places, False
        order = sorted(range(len(lamps)), key=lambda index: index not in self._loose)
        self._slots = [0] * len(lamps)
        spheres = []
        for slot, index in enumerate(order):
            self._slots[index] = slot
            *place, reach = places[index]
            reach += _swing(lamps[index]) + (SLACK if self._rough else 0.0)
            spheres.append((tuple(place), reach)
                           if index not in self._loose and reach > 0.0 else None)
        self.grid = Grid(spheres, [max(1, count // (MOVING if self._rough else 1))
                                   for count in cell_counts(game)])
        for block, data in enumerate(self.grid.packed(), 1):
            self._upload(block, data)

    def _near(self, places, key):
        """Whether the cells still fit lamps that hang in the air and are at *places* now."""
        return (key[0], key[2]) == (self._key[0], self._key[2]) and all(
            now[3] == then[3] and math.dist(now[:3], then[:3]) <= SLACK
            for now, then in zip(places, self._still))

    def _upload(self, block, data):
        if not data:
            return
        gl = self.gl
        gl.glBindBuffer(GL_UNIFORM_BUFFER, self.buffers[block])
        gl.glBufferSubData(GL_UNIFORM_BUFFER, 0, len(data) * data.itemsize,
                           ctypes.c_void_p(data.buffer_info()[0]))
        gl.glBindBuffer(GL_UNIFORM_BUFFER, 0)

    def set_uniforms(self, loc, shining):
        """Point the current program at the cells; none unless *shining*."""
        gl, grid = self.gl, self.grid
        gl.glUniform1i(loc["u_lamp_loose"], len(self._loose) if shining else 0)
        gl.glUniform3f(loc["u_lamp_low"], *grid.low)
        gl.glUniform3f(loc["u_lamp_cells_per_metre"], *grid.scale)
        gl.glUniform3f(loc["u_lamp_cells"], *(grid.counts if shining else (0, 0, 0)))

    def destroy(self):
        for handle in self.buffers:
            self.gl.glDeleteBuffers(1, ctypes.byref(handle))
        self.buffers = []


def _swing(lamp):
    """How far AnimateOffset carries *lamp* from its place at most."""
    animate = lamp.get("animate")
    return math.hypot(*(animate.get("offset") or (0.0,))) if isinstance(animate, dict) else 0.0


def _packed(rows, number, shadow_map=NO_MAP):
    """The four vec4 of the shader's ``u_lamp`` for lamp *number* of *rows* (lamp_steps)."""
    first = number * lamp_steps.ROW
    return array("f", (*rows.numbers[first:first + lamp_steps.ROW], *shadow_map))
