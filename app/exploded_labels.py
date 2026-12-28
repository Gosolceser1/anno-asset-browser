"""The names beside an open exploded view, each with a line to what it names.

They are small widgets over the picture, so they stay sharp and are not part of
a saved picture. They stand in a column on each side of the model and never
cover it as long as the picture has room; when a column is full, the smallest
parts go without.
"""
from __future__ import annotations

import html
import math
import re
import time
from collections import Counter
from dataclasses import dataclass, field
from itertools import chain, product
from pathlib import PurePosixPath
from tkinter import font as tkfont
from tkinter import ttk

import clicked_facts
import exploded_names
import floor_order
import label_places
import model_triangles
import name_tag
import named_surface
import part_facts
import part_titles
import people_names
import seen_surface
import surface_points
import triangle_faces
from exploded_hand import way_of
from exploded_layers import is_ground
from exploded_layout import Box, box_around
from name_outline import Outline

MOST_LABELS = 24
AWAY = 28               # pixels between the model and the names
EDGE = 8                # pixels between the names and the picture's edge
BETWEEN = 4             # pixels between two names
TO_THE_LEFT = 0.15      # of the model's width: what is this far left is named there
STAYS = 0.08            # of the model's width: so far past the middle a name changes sides
SWAPS = 12              # pixels a part has to be under the next one to change places
ROOF = "roof"           # in a material's name
LONGEST = 48            # characters
NUMBERED = " · "        # between the number of a floor and its name
ALIKE = 0.5             # of what most of a floor is of: so much makes another one its name
GLIDE = 0.2             # seconds a name takes to its new place in the column
DOUBLE_MS = 500         # a press this soon after one on a name belongs to that click
# What says nothing at the end of a name: a file's detail level, and the number
# the package gives a material.
HEAD = re.compile(r"^((pbr|prlx|ut|glw|wrpl|dcl|grss|\d+)_)+", re.IGNORECASE)  # kinds of shader
# The number is hexadecimal without zeros in front: of 117's, one in twenty is shorter.
TAIL = re.compile(r"(_lod\d+|_+([0-9a-f]{8}|(?=[a-f]*\d)[0-9a-f]{6,7})_\d+)$", re.IGNORECASE)


@dataclass(frozen=True)
class Names:
    """For each piece, how much of its surface each model file and each
    material covers."""
    files: list
    materials: list
    surface: list = field(default_factory=list)     # the materials by their number
    triangles: list = field(default_factory=list)   # how many each piece has
    names: dict = field(default_factory=dict)       # number -> what it is called
    seen: list = field(default_factory=list)        # what shows of them (seen_surface)
    plants: frozenset = frozenset()     # the numbers of the materials of plants
    points: list = field(default_factory=list)      # per piece, surface_points.points_of
    paths: dict = field(default_factory=dict)       # name of a model file -> its path
    exact: dict = field(default_factory=dict)       # number -> the name as the file has it

    def file_of(self, pieces):
        return _short(TAIL.sub("", _most(self.files, pieces)))

    def several_files(self, pieces):
        return len(set().union(*(self.files[piece] for piece in pieces))) > 1

    def material_of(self, pieces, lowest=False):
        """The first of ``materials_of``, "" without one."""
        return next(iter(self.materials_of(pieces, lowest)), "")

    def materials_of(self, pieces, lowest=False):
        """The names of what one sees most of *pieces* from outside, the most first,
        and of what is nearly as much; of most of their surface when nothing shows.
        Bushes do not name the floor they are on, unless there is nothing else, and
        neither does the roof of a hut the *lowest* floor."""
        shown, plants = Counter(), Counter()
        for piece in pieces if self.seen else ():
            for number, cells in self.seen[piece].items():
                (plants if number in self.plants else shown)[self.names[number]] += cells
        shown.pop("", None)
        plants.pop("", None)
        if lowest:
            shown = Counter({name: cells for name, cells in shown.items()
                             if ROOF not in name.lower().split()}) or shown
        shown = shown or plants
        if not shown:
            return [_most(self.materials, pieces)]
        ranked = shown.most_common()
        return [name for name, cells in ranked if cells >= ALIKE * ranked[0][1]]

    def exact_of(self, pieces):
        """The name in the file of the material that covers most of *pieces*."""
        found = Counter()
        for piece in pieces if self.surface else ():
            for number, size in self.surface[piece].items():
                found[self.exact.get(number, "")] += size
        found.pop("", None)
        return max(found, key=found.get, default="")

    def material_name(self, number):
        return self.names.get(number, "")


def names_of(model, split):
    """The Names in *model*: a part is called after its model file, what is in
    it after the material that covers most of it. A crowd says nothing of what it is on."""
    infos, around = getattr(model, "material_info", None) or {}, box_around(split.boxes)
    surface, triangles, clothes, shown = (
        named_surface.of(model, split, _stretches(model), around)
        or _looked_over(model, split, around))
    said = {material: _said_of(infos.get(material) or {})
            for material in dict.fromkeys(chain(*surface, clothes))}
    files, materials = ([_by_name(own, said, which) for own in surface] for which in (0, 1))
    return Names(files, materials, surface, triangles,
                 {material: name for material, (_file, name) in said.items()}, shown,
                 frozenset(number for number in said
                           if (infos.get(number) or {}).get("plant_wind")),
                 surface_points.points_of(model, split), _paths_of(infos),
                 {material: _exact(infos.get(material) or {}) for material in said})


def _looked_over(model, split, around):
    """What named_surface.of tells, without the library."""
    numbers = split.things.numbers if split.crowd else split.piece_of
    clothes = set()             # the materials of a crowd
    surface = [Counter() for _box in split.boxes]
    triangles = [0] * len(split.boxes)
    shapes, owners = [], []     # of the triangles that are no copies of others
    measured = {}               # (first triangle, count) of a mesh -> its _Mesh
    for start, count, source in _stretches(model):
        piece = split.piece_of[start]
        if source is not None and numbers[start] in split.crowd:
            clothes.update(triangle[2] for triangle in model.triangles[start:start + count])
            continue
        if source is not None and piece not in split.stories and (
                split.piece_of[start:start + count].count(piece) == count):
            mesh = measured.get((source, count))
            if mesh is None:
                mesh = measured[source, count] = _Mesh(model.triangles[source:source + count])
            own = surface[piece]
            for material, area in mesh.areas.items():
                own[material] = own.get(material, 0.0) + area
            triangles[piece] += count
            if source == start:     # a copy lies in the same place: it hides nothing
                shapes += mesh.shapes
                owners += [(piece, material) for material in mesh.materials]
            continue
        end = start + count
        for piece, number, (corners, _texture, material) in zip(
                split.piece_of[start:end], numbers[start:end], model.triangles[start:end]):
            if number in split.crowd:
                clothes.add(material)
                continue
            if piece in split.stories:
                piece = split.story_at(piece, (corners[0][1] + corners[1][1] + corners[2][1]) / 3)
            _upward, area = triangle_faces.facing(corners)
            own = surface[piece]
            own[material] = own.get(material, 0.0) + area
            shapes.append(corners)
            owners.append((piece, material))
            triangles[piece] += 1
    return surface, triangles, clothes, seen_surface.seen(
        shapes, owners, around, len(split.boxes))


def _paths_of(infos):
    paths = (info.get("model_path") or info.get("cfg_path") or "" for info in infos.values())
    return {PartLabels.short_name(path): path for path in paths if path}


class _Mesh:
    """What names_of wants to know of a mesh that is placed many times."""

    def __init__(self, triangles):
        self.shapes = [triangle[0] for triangle in triangles]
        self.materials = [triangle[2] for triangle in triangles]
        self.areas = {}
        for corners, material in zip(self.shapes, self.materials):
            _upward, area = triangle_faces.facing(corners)
            self.areas[material] = self.areas.get(material, 0.0) + area


def _stretches(model):
    """``(first triangle, count, first triangle of the mesh it is a copy of)`` of
    all of *model*, in order; None as the last where nothing is placed again."""
    at = 0
    for run in sorted(getattr(model, "shared_runs", None) or (), key=lambda run: run.start):
        if run.start > at:
            yield at, run.start - at, None
        yield run.start, run.count, run.source
        at = run.start + run.count
    if at < len(model.triangles):
        yield at, len(model.triangles) - at, None


def _said_of(info):
    """(the model file, the plain name) of a material with this *info*."""
    path = (info.get("model_path") or info.get("cfg_path") or "").replace("\\", "/")
    texture = PurePosixPath((info.get("diffuse_path") or "").replace("\\", "/")).stem
    return PurePosixPath(path).stem, part_titles.surface(
        _readable(html.unescape(info.get("material_name") or "")), texture)


def _exact(info):
    """The name of a material with this *info* as the files have it."""
    texture = PurePosixPath((info.get("diffuse_path") or "").replace("\\", "/")).stem
    return part_titles.as_in_the_file(
        TAIL.sub("", html.unescape(info.get("material_name") or "")), texture)


def _readable(name):
    """A material's name without its kind of shader and its number."""
    return HEAD.sub("", TAIL.sub("", name)).replace("_", " ").strip()


def _by_name(surface, said, which):
    """*surface*, by material, by one of the names that *said* has for each."""
    found = Counter()
    for material, size in surface.items():
        found[said[material][which]] += size
    return found


def _most(counters, pieces):
    total = sum((counters[piece] for piece in pieces), Counter())
    return max(total, key=total.get) if total else ""


def _of_people(path):
    """Whether the model file *path* is that of a man."""
    return people_names.WHERE in path.replace("\\", "/").lower()


def _spelt_alike(name):
    return name.lower().replace("_", " ")


def _short(name):
    return name if len(name) <= LONGEST else name[:LONGEST - 1] + "…"


def screen_point(projection, view, point, width, height):
    """Where *point* is in a picture of *width* x *height*, None behind the camera."""
    return on_screen(projection, view, width, height)(point)


def on_screen(projection, view, width, height):
    """``screen_point`` for many points of one picture: a function of the point."""
    view = [*view[:3], 0.0, *view[4:7], 0.0, *view[8:11], 0.0, *view[12:15], 1.0]
    (a, b, c, d), (e, f, g, h), (i, j, k, m) = (
        [sum(projection[row + 4 * axis] * view[axis + 4 * column] for axis in range(4))
         for column in range(4)] for row in (0, 1, 3))

    def place(point):
        x, y, z = point
        size = i * x + j * y + k * z + m
        if size <= 0.0:
            return None
        return ((0.5 + 0.5 * (a * x + b * y + c * z + d) / size) * width,
                (0.5 - 0.5 * (e * x + f * y + g * z + h) / size) * height)
    return place


def _left_by(cut, box):
    """What *cut* leaves of *box*, None for nothing."""
    if cut is None:
        return box
    left = cut.box_left(box.low, box.high)
    return left and Box(*left)


def _seen(place, box):
    """(its middle, its sides from left to right, the ends of its corners, its top and bottom,
    its corners) in the picture, None when some of it is behind the camera."""
    corners = [place(corner) for corner in product(*zip(box.low, box.high))]
    middle = place(box.middle)
    if middle is None or None in corners:
        return None
    across, down = zip(*(corner[:2] for corner in corners))
    return (middle, sorted(place(side) for side in surface_points.sides(box)),
            (min(across), max(across)), (min(down), max(down)), list(zip(across, down)))


def sides_of(ends_of, span, before):
    """``{key: whether its name goes left}`` of *ends_of* key -> its own left
    and right end, for ``layout_of``."""
    wide = span[1] - span[0]
    centre = (span[0] + span[1]) / 2 - TO_THE_LEFT * wide
    left = {}
    for key, ends in ends_of.items():
        stays = 0.0 if key not in before else STAYS if before[key][0] else -STAYS
        left[key] = (ends[0] + ends[1]) / 2 < centre + stays * wide
    return left


def beside_the_card(heights, sizes, span, room, before):
    """The keys whose names go right, as the card (*taken*) is where they would
    stand on the left: *heights* key -> where its line would start there. No
    keys when the right column has no place for all. *room*: ``(width, height,
    taken)`` of the picture."""
    _width, height, (wide, high) = room
    if (not sizes or _left_of(span, max(size[0] for size in sizes.values())) >= wide
            or sum(size[1] + BETWEEN for size in sizes.values()) > height - 2 * EDGE):
        return frozenset()
    top = height - EDGE - high
    return frozenset(key for key, y in heights.items() if y > top - (
        SWAPS if key in before and not before[key][0] else 0))


def layout_of(wanted, span, before=None, right=()):
    """``{key: (whether its name goes left, its rank from the top)}`` of
    *wanted*, see ``beside``, for a model that is *span* wide. What was so
    *before* stays while it is a close call: the names would flicker. Those in
    *right* do not go left."""
    before = before or {}
    height = {key: y for key, y, _ends, _size in wanted}
    left = sides_of({key: ends for key, _y, ends, _size in wanted}, span, before)
    left = {key: side and key not in right for key, side in left.items()}
    order = sorted((key for key in height if key in before), key=lambda key: before[key][1])
    swapped = True
    while swapped:
        swapped = False
        for at in range(len(order) - 1):
            if height[order[at]] > height[order[at + 1]] + SWAPS:
                order[at:at + 2] = order[at + 1], order[at]
                swapped = True
    for key in sorted((key for key in height if key not in before), key=height.get):
        at = next((at for at, other in enumerate(order) if height[other] > height[key]),
                  len(order))
        order.insert(at, key)
    return {key: (left[key], rank) for rank, key in enumerate(order)}


def uncrossed(layout, wanted, starts, place, above=None):
    """*layout* with names swapped until no two lines of a column cross where
    that can be had. *starts*: key -> where its line starts on the left and on
    the right; *place*(layout) is ``beside`` for it. *above*(key, other): whether a
    name has to stay over another (floor_order.stacked)."""
    sizes = {key: size for key, _y, _ends, size in wanted}
    for _again in range(len(layout) ** 2):
        places, lines = place(layout), {False: [], True: []}
        for key in sorted(places, key=lambda key: layout[key][1]):
            left_side, (left, top), (wide, high) = layout[key][0], places[key], sizes[key]
            end = left + wide if left_side else left, top + high / 2
            lines[left_side].append((key, (starts[key][0 if left_side else 1], end)))
        crossing = next(((a, b) for column in lines.values()
                         for (a, one), (b, two) in zip(column, column[1:])
                         if _cross(one, two) and not (above and above(a, b))),
                        None)
        if crossing is None:
            break
        a, b = crossing
        layout = {**layout, a: (layout[a][0], layout[b][1]), b: (layout[b][0], layout[a][1])}
    return layout


def _cross(one, two):
    def turn(a, b, c):
        return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    return (turn(*one, two[0]) * turn(*one, two[1]) < 0
            and turn(*two, one[0]) * turn(*two, one[1]) < 0)


def beside(wanted, span, width, height, taken=(0, 0), layout=None, outline=None):
    """``{key: (left, top)}`` of *wanted* ``(key, its height in the picture, its
    own left and right end there, (wide, high) of its name)``, the most important
    first, in a column on each side of the model, which is *span* wide. What
    is *taken* ``(wide, high)`` of the lower left corner stays free. *layout*:
    the ``layout_of`` where the parts are going, for their sides and order.
    *outline*: the name_outline.Outline that the names follow instead."""
    layout = layout or layout_of(wanted, span)
    columns = {False: [], True: []}
    for item in wanted[:MOST_LABELS]:
        columns[layout[item[0]][0]].append(item)
    found = {}
    for left_side, items in columns.items():
        lowest = height - EDGE
        if left_side and any(_left_of(span, item[3][0]) < taken[0] for item in items):
            lowest -= taken[1]
        room = lowest - EDGE
        while items and sum(item[3][1] + BETWEEN for item in items) - BETWEEN > room:
            items.pop()
        items.sort(key=lambda item: layout[item[0]][1])
        tops = exploded_names.tops([(y, high) for _key, y, _ends, (_wide, high) in items],
                                   EDGE, lowest, BETWEEN)
        for (key, _y, _ends, (wide, high)), top in zip(items, tops):
            ends = outline.reach(top - high, top + 2 * high) if outline else span
            if left_side:
                left = _left_of(ends, wide)
            else:
                left = round(ends[1]) + AWAY
                if top + high > height - taken[1]:
                    left = max(left, taken[0] + EDGE)
                left = min(width - EDGE - wide, left)
            found[key] = (left, top)
    return found


def _changed(before, layout):
    """Whether names came or went, or have another side or order than *before*."""
    kept = before.keys() & layout.keys()
    return (before.keys() != layout.keys()
            or any(before[key][0] != layout[key][0] for key in kept)
            or sorted(kept, key=lambda key: before[key][1])
            != sorted(kept, key=lambda key: layout[key][1]))


def _same(key, thing):
    """Whether the name of *key* is that of *thing*, or of what it is in."""
    return key[0] == thing[0] and (key[1] == thing[1] or None in (key[1], thing[1]))


def _left_of(span, wide):
    """Where a name *wide* pixels wide starts on the model's left side."""
    return max(EDGE, round(span[0]) - AWAY - wide)


class PartLabels:
    """The names in the picture of one MeshViewer. *chosen* is called with the
    (part, unit) whose name is clicked."""

    def __init__(self, viewer, chosen):
        self.viewer = viewer
        self._chosen = chosen
        self._names = None
        self.changes = 0            # counts what may have changed the titles
        self._object = "", ""       # the file and the game's name of the object
        self._own_names = ()        # those and its other names, in plain words
        self._region = ()           # words of the folder of its region
        self._on_land = True        # a flat part under it is its ground
        self.people = None          # people_names.People, once the game's data is read
        self._said = None, {}       # how the parts are grouped, key -> its text
        self._thing_said = {}       # (a small thing, its material) -> its text
        self._look = None           # the font and colours of the names
        self._made = {}             # (text, whether it stands out) -> its name_tag.Tag
        self._next = {}             # (part, unit) -> (tag, place), for this frame
        self._near = []             # the same without a key, of the small things
        self._layout = None, {}     # how the parts are grouped, layout_of the last frame
        self._seen = None           # what the layout was worked out for
        self._touches = None, {}    # the same, (key, side) -> where its line ends
        self._shown = {}            # (part, unit) -> its place in the last frame
        self._behind = {}           # the same -> how far it was from its new place
        self._since = -GLIDE        # when that was
        self._places = label_places.made()      # finds the places, None: it is done here
        self._told = None, ()       # what those that can have a name depend on, and they
        self._pressed = -DOUBLE_MS  # when a name was clicked last

    def name(self, names):
        """The Names of the viewer's model."""
        self._names = names
        self.changes += 1
        self._said, self._thing_said = (None, {}), {}

    def call(self, file, name, others=(), on_land=True, path=""):
        """The object is named *file* in the files and *name* in the game, and
        *others* elsewhere in its data. *on_land*: it stands on a ground. *path*:
        of its CFG, whose folder is the region it is from."""
        self._on_land = on_land
        self.changes += 1
        folders = path.lower().split("/graphics/")[-1].split("/")
        self._region = frozenset(folders[0].split("_")) if "/graphics/" in path.lower() else ()
        self._object = file, name
        self._own_names = tuple(part_titles.words(own) for own in (
            file, name, *others, *self._region) if own)
        self._said, self._thing_said = (None, {}), {}

    def object_title(self):
        return part_titles.title(self._object[0], *self._object)

    def title(self, key):
        """What the part or unit *key* is called."""
        return self._text(self.viewer.explosion, key)

    @property
    def object_names(self):
        """(the object's file, the game's name of it)."""
        return self._object

    def file_of(self, pieces):
        return self._names.file_of(pieces)

    def several_files(self, pieces):
        return self._names.several_files(pieces)

    def triangles_of(self, pieces):
        return sum(self._names.triangles[piece] for piece in pieces)

    def people_among(self, pieces):
        """The numbers of those of *pieces* that are people; none until the names are read."""
        if self._names is None:
            return frozenset()
        paths = self._names.paths
        return frozenset(piece for piece in pieces
                         if _of_people(paths.get(self._names.file_of([piece]), "")))

    @staticmethod
    def short_name(path):
        """The name of a model file as ``file_of`` gives it."""
        return _short(TAIL.sub("", PurePosixPath(path.replace("\\", "/")).stem))

    def title_of_file(self, file):
        """What the part of the model *file* is called; a person after who it is."""
        return self._said_by_file(file) or file

    def _said_by_file(self, file):
        """``title_of_file``, "" where the file's name says nothing of the part."""
        path = self._names.paths.get(file, "") if self._names else ""
        person = self.people.title(path) if self.people and path else ""
        title = part_titles.title(file, *self._object)
        if person or title == self._object[1]:
            return person or title
        house = self.people.house(path) if self.people and path else ""
        if house:
            return house
        said = part_titles.without_object(title, self._own_names)
        if part_titles.fits_anything(said):     # "post office main", "decal detail"
            return self._object[1] if self._object[1] and not said else (
                "" if self._object[0] else title)
        said = said if said[:1].isalpha() else title        # "Farm 2" is not the "2"
        return self._without_land(part_titles.out_of_kit(part_titles.without_folder(
            part_titles.without_region(said, self._region), path)))

    def _without_land(self, title):
        """Anno 1800 has its lands in the names of files; Anno 117 in the folders."""
        return part_titles.without_land(title) if self._region == {"buildings"} else title

    def _part_of(self, material, file, exact):
        """After the name of its *material*, else that as the file has it, *exact*, else
        after the model *file* it is in."""
        return _short(self._in_words(material) or exact or self.title_of_file(file)
                      or self._object[0])

    def _in_words(self, material):
        """What the name of a *material* says of it in this object, "" for nothing."""
        said = part_titles.without_object(material, self._own_names)
        if part_titles.fits_anything(said) or part_titles.nearly(said, self._own_names):
            return ""
        return part_titles.out_of_kit(self._without_land(said))

    def _title_on(self, material, pieces):
        """What a small thing of *material* on *pieces* is called: a man, a tree or a
        barrel after its own file, a bit of them after what it is made of."""
        file = self.short_name(clicked_facts.model_file(self.viewer.model, material))
        if file and file != self.file_of(pieces):
            return self.title_of_file(file)
        return self._part_of(self._without_shared(self._names.material_name(material), pieces),
                             self.file_of(pieces), self._names.exact.get(material, ""))

    def _without_shared(self, material, pieces):
        """The name of a *material* without the words that those of all *pieces*
        start with."""
        shared = part_titles.shared_start([self._names.material_of([piece]) for piece in pieces])
        return material.removeprefix(shared).strip() if shared else material

    def facts(self, pieces):
        """part_facts.lines about *pieces*."""
        return part_facts.lines(self.viewer.model, self.viewer.explosion.split,
                                self._names, pieces)

    def materials(self, pieces):
        """The numbers of the materials of *pieces*, the one with the most surface first;
        what only people have on comes last."""
        people = self.people_among(pieces)
        others = [piece for piece in pieces if piece not in people]
        return [*dict.fromkeys(part_facts.materials(self._names, others)
                               + part_facts.materials(self._names, people))]

    def room(self, explosion):
        """How wide the column of names beside the model is."""
        if self._names is None:
            return 0
        return AWAY + EDGE + max((tag.width for _key, tag, text, *_rest in self._nameable(
            explosion) if text is not None), default=0)

    def arrange(self, on, taken=(0, 0), marked=(), cut=None, things=None):
        """Find each name's place in the frame that is drawn next; the lines
        ``(from, to)`` in the world that lead there. The *marked* (part, unit)
        have a name in any case. What the slicing tool's *cut* takes has none. The
        small *things*, with the material that is meant, have theirs right above them,
        and nothing else moves for it."""
        explosion = self.viewer.explosion
        self._next, self._near = {}, []
        if not (on and self._names and explosion is not None and explosion.target > 0.0):
            return []
        viewer = self.viewer
        width, height = viewer.canvas.winfo_width(), viewer.canvas.winfo_height()
        projection, view, _scale = viewer._gl._camera(viewer)
        if self._places is not None:
            return self._arranged_there(explosion, (projection, view), (width, height), taken,
                                        marked, cut, things)
        place = on_screen(projection, view, width, height)
        middles, span = {}, []
        wide_then, starts, goal = [], {}, explosion.goal()
        heights = {}
        around, around_then = [], []    # corners now, and where the parts are going

        def left_of(box):
            return _left_by(cut, box)

        def seen(box):
            return _seen(place, box)

        self._name_near(place, things, (width, height))
        for key, box, text in self._named(explosion, marked):
            box = left_of(box)
            now = box and seen(box)
            if now is None:
                continue
            middle, sides, ends, _down, corners = now
            around += corners
            # Sides and order are those of the end: on the way the parts pass
            # each other, and the names would swap places again and again.
            lies = explosion.box_named(key, goal)
            heights[key] = lies.low[1], lies.middle[1]
            goes_to = left_of(lies)
            then = goes_to and seen(goes_to) or now
            span += ends
            wide_then += then[2]
            around_then += then[4]
            starts[key] = then[1][0], then[1][-1]
            middles[key] = (self._tag(text), box, middle, sides)
        if not middles:
            return []
        keys = [key for key, _box in explosion.named_boxes()]
        there = [box for key in keys if (box := seen(explosion.box_named(key, goal)))]
        # The names stand beside all of the model, also what has no name itself.
        for _middle, _sides, ends, _down, corners in filter(None, (
                seen(explosion.reach_named(key, goal)) for key in keys)):
            span += ends
            wide_then += ends
            around += corners
            around_then += corners
        group = explosion.way.group
        before = self._layout[1] if self._layout[0] is group else {}
        span_then = min(wide_then), max(wide_then)
        left = sides_of({key: (ends[0][0], ends[1][0]) for key, ends in starts.items()},
                        span_then, before)
        sizes = {key: tag.size for key, (tag, *_rest) in middles.items()}
        right = beside_the_card({key: ends[0][1] for key, ends in starts.items()}, sizes,
                                span_then, (width, height, taken), before)
        left = {key: side and key not in right for key, side in left.items()}
        # A name is as high as the end of its part where its line starts.
        wanted, going = [], []
        for key, (_tag, _point, _middle, sides) in middles.items():
            size = sizes[key]
            for found, (first, last) in ((wanted, (sides[0], sides[-1])), (going, starts[key])):
                found.append((key, (first if left[key] else last)[1], (first[0], last[0]), size))
        layout = self._arranged(group, before, going, starts, (span_then, width, height, taken),
                                right, {key for key in starts
                                        if any(_same(key, thing) for thing in marked)},
                                [(*box[2], *box[3]) for box in there], tuple(around_then),
                                floor_order.stacked(
                                    {key: self.land_of(explosion, key[0]) for key in starts},
                                    explosion.way.floors, heights),
                                {key for key in starts
                                 if explosion.way.by_floor and key[1] is not None})
        self._layout = group, layout
        places = self._gliding(
            beside([item for item in wanted if item[0] in layout], (min(span), max(span)),
                   width, height, taken, layout, Outline(around)),
            _changed(before, layout), time.perf_counter())
        lines = []
        for key, _y, ends, (wide, high) in wanted:
            if key not in places:
                continue
            tag, box, middle, sides = middles[key]
            left, top = places[key]
            self._next[key] = tag, (left, top)
            on_left = layout[key][0]
            start = sides[0 if on_left else -1]
            end = (left + wide if on_left else left), top + high / 2
            side = next(at for at in surface_points.sides(box) if place(at) == start)
            lines.append((self._touched(explosion, key, side, box),
                          self._in_the_world(projection, view, box.middle, middle, end, height)))
        return lines

    def _name_near(self, place, things, room):
        """The names of the small *things* go right above them."""
        explosion = self.viewer.explosion
        for thing, material in (things or {}).items() if not explosion.shown_things else ():
            now = _seen(place, explosion.thing_box(thing))
            if now is not None:
                tag = self._tag(self.title_of_small(thing, material), True)
                self._near.append((tag, exploded_names.above(
                    now[0][0], now[3][0], tag.size, room)))

    def _nameable(self, explosion, marked=()):
        """What can have a name, for label_places.LabelPlaces.tell, which knows it then."""
        way = explosion.way
        depends = (explosion, way, self._names, self._title_look(), self.changes,
                   explosion.target, explosion.part, explosion.unit, explosion.shown_things,
                   frozenset(explosion.gone), tuple(marked))
        if self._told[0] != depends:
            numbers, items = {}, []
            for key in explosion.named_keys():
                text = (self.title_of_small(min(explosion.shown_things))
                        if explosion.shown_things else self._text(explosion, key))
                items.append((
                    key, self._tag(text), numbers.setdefault(text, len(numbers)) if text else None,
                    self.land_of(explosion, key[0]), key in marked,
                    any(_same(key, thing) for thing in marked)))
            self._told = depends, items
            if self._places is not None:
                self._places.tell(explosion, items, self._names.points)
        return self._told[1]

    def _arranged_there(self, explosion, camera, size, taken, marked, cut, things):
        """``arrange`` by rust/crowd."""
        if things:
            self._name_near(on_screen(*camera, *size), things, size)
        items, given = self._nameable(explosion, marked), None
        if cut is not None or explosion.shown_things:
            given, goal = [], explosion.goal()
            for key, *_rest in items:
                lies = explosion.box_named(key, goal)
                given.append((_left_by(cut, explosion.box_named(key)), _left_by(cut, lies), lies,
                              explosion.reach_named(key, goal)))
        names, self._behind = self._places.arrange(
            camera, size, taken, time.perf_counter(), explosion, given)
        self._next = {items[number][0]: (items[number][1], at) for number, at, _line in names}
        return [line for _number, _at, line in names]

    def _touched(self, explosion, key, side, box):
        """Where the line of *key* touches the model: next to *side*, the middle
        of a side of its *box*. Looked for again only when something moved."""
        if explosion.shown_things:
            return side
        now = explosion.version, explosion.way.group
        if self._touches[0] != now:
            self._touches = now, {}
        found = self._touches[1]
        if (key, side) not in found:
            part, unit = key
            group = explosion.way.group
            pieces = group.parts[part] if unit is None else group.units[part][unit]
            found[key, side] = (surface_points.nearest(side, pieces, self._names.points,
                                                       explosion.offsets, box)
                                if self._names.points else side)
        return found[key, side]

    def _arranged(self, group, before, going, starts, room, right=(), always=(), others=(),
                  around=(), above=None, floors=frozenset()):
        """The sides and order of the names. While nothing moves they stay as
        they are: the two rules could overrule each other for ever. *floors* keep
        their name even when its line crosses the model: a gap in 1, 2, 3 looks wrong."""
        seen = group, going, starts, room, right, always, others, around
        if self._seen == seen:
            return before
        self._seen = seen
        layout = layout_of(going, room[0], before, right)
        if above:
            layout = floor_order.in_order(layout, above)
        far = exploded_names.across_the_model(
            frozenset(right) - floors, starts, room[0], before, SWAPS, others)
        order = [key for key, *_rest in going]
        items = dict(zip(order, going))

        def away(keys):
            places = beside([items[key] for key in keys], *room, layout)
            return {key: abs(top + items[key][3][1] / 2 - items[key][1]) / items[key][3][1]
                    for key, (_left, top) in places.items()}
        named = exploded_names.chosen(
            [key for key in order if key not in far or key in always] or order[:1],
            always, before, away)
        going = [item for item in going if item[0] in named]
        layout = {key: place for key, place in layout.items() if key in named}
        outline = Outline(around) if around else None
        return uncrossed(layout, going, starts,
                         lambda layout: beside(going, *room, layout, outline), above)

    def _gliding(self, places, changed, now):
        """*places* on the way there from the last frame's, when the names have
        *changed* their sides or order; a jump would look like a flicker."""
        if changed:
            self._behind = {key: (self._shown[key][0] - left, self._shown[key][1] - top)
                            for key, (left, top) in places.items() if key in self._shown}
            self._since = now
        share = min(1.0, (now - self._since) / GLIDE)
        if share >= 1.0:
            self._behind = {}
        rest = 1.0 - share * share * (3.0 - 2.0 * share)
        self._shown = {key: (round(left + self._behind.get(key, (0, 0))[0] * rest),
                             round(top + self._behind.get(key, (0, 0))[1] * rest))
                       for key, (left, top) in places.items()}
        return self._shown

    @property
    def moving(self):
        """Whether names are on their way to another place."""
        return bool(self._behind and self._next)

    def tags(self, marked=()):
        """``(tag, (left, top))`` of the names where ``arrange`` found their
        places; those of the *marked* (part, unit) stand out."""
        return [(self._tag(tag.text, True) if any(_same(key, thing) for thing in marked) else tag,
                 place) for key, (tag, place) in self._next.items()] + self._near

    def named(self):
        """The (part, unit) that have a name in the frame ``arrange`` was asked for."""
        return self._next.keys()

    def at(self, x, y):
        """The (part, unit) whose name is at (*x*, *y*) of the picture, or None."""
        for key, (tag, (left, top)) in self._next.items():
            if left <= x < left + tag.width and top <= y < top + tag.height:
                return key
        return None

    def pressed(self, x, y, moment):
        """Whether a press at (*x*, *y*) was on a name; it then counts as a click."""
        key = self.at(x, y)
        if key is None:
            return False
        self._press(key, moment)
        return True

    @staticmethod
    def _in_the_world(projection, view, point, middle, at, height):
        way = way_of(projection, view, point, at[0] - middle[0], at[1] - middle[1], height)
        return tuple(a + b for a, b in zip(point, way))

    def _named(self, explosion, marked=()):
        """``(key, box, text)`` of what can get a name: many parts can come from one
        file and many pieces share one material, so only the largest is named, or
        the one of them that is *marked*."""
        said = set()
        for key, box in sorted(explosion.named_boxes(), key=lambda item: item[0] not in marked):
            text = (self.title_of_small(min(explosion.shown_things)) if explosion.shown_things
                    else self._text(explosion, key))
            if text and text not in said:
                yield key, box, text
            said.add(text)

    def title_of_small(self, thing, material=None):
        """What the small *thing* is called where it is of *material*, or all of it:
        a man may hold a shovel."""
        key = thing, material
        if key not in self._thing_said:
            explosion = self.viewer.explosion
            numbered = explosion.split.things
            if material is None:
                material = self._most_of(numbered.triangles_of(thing))
            part, _unit = explosion.place_of(numbered.piece_of(thing))
            self._thing_said[key] = self._title_on(
                material, explosion.way.group.parts[part])
        return self._thing_said[key]

    def title_of_piece(self, piece, pieces):
        """What one *piece* of the floor or part *pieces* is called: after its own file or its
        material."""
        file = self._names.file_of([piece])
        if file != self._names.file_of(pieces):
            return self.title_of_file(file)
        return self._part_of(self._without_shared(self._names.material_of([piece]), pieces), file,
                             self._names.exact_of([piece]))

    def title_of_surface(self, material, pieces, title):
        """What the surface of *material* on *pieces*, or on a thing there, is called; "" where
        their *title* is its name. The name of a file says more of a man than what he wears, of
        a cage than what most of it is made of, and of a broom than "prop_atlas_4k"."""
        # Where a wall is cut, a surface can show on a floor that none of its triangles count for.
        surfaces = [*dict.fromkeys((*part_facts.materials(self._names, pieces), material))]
        if len(surfaces) < 2 or material in self._named_by(title, surfaces):
            return ""
        name, model = self._names.material_name(material), self.viewer.model
        said = self._in_words(self._without_shared(name, pieces))
        path = clicked_facts.model_file(model, material)
        if title == self.title_of_file(self.short_name(path)):
            most = next(each for each in surfaces if clicked_facts.model_file(model, each) == path)
            if (_of_people(path) or part_titles.fits_anything(name)
                    or material == most and not (said and self.is_object(title))):
                return ""
        return _short(said or self._names.exact.get(material, ""))

    def _named_by(self, title, surfaces):
        """Those of *surfaces* that *title* names: by all of their name, or by its end when
        the names of all floors start alike."""
        name, names = _spelt_alike(title.rpartition(NUMBERED)[2]), {}
        for each in surfaces:
            said = self._names.material_name(each)
            names[each] = [_spelt_alike(one) for one in (
                said, self._in_words(said), self._names.exact.get(each, ""))]
        return ([each for each, own in names.items() if name in own]
                or [each for each, own in names.items()
                    if any(said.endswith(f" {name}") for said in own)])

    def is_object(self, title):
        """Whether *title* is that of the whole object."""
        return title in (self._object[1], self.object_title())

    def materials_in(self, pieces):
        """The materials of *pieces*, what covers most of them first."""
        found = Counter()
        for piece in pieces:
            for material, size in self._names.surface[piece].items():
                found[material] += size
        return [material for material, _size in found.most_common()]

    def _most_of(self, triangles):
        """The material that most of *triangles* have."""
        used = model_triangles.materials_of(self.viewer.model.triangles, triangles)
        return max(used, key=used.get)

    def _text(self, explosion, key):
        """The text of (part, unit) *key*, worked out once for each grouping."""
        group = explosion.way.group
        if self._said[0] is not group:
            self._said = group, {}
        said = self._said[1]
        if key not in said:
            said[key] = self._make_text(explosion, group, *key)
        return said[key]

    def _make_text(self, explosion, group, part, unit):
        if unit is None:
            pieces = group.parts[part]
            name = self._names.file_of(pieces)
            title = self._said_by_file(name)
            if not title or (title == self._object[1]       # the house, and not what it is on
                             and self.land_of(explosion, part) is not None):
                return self._part_of(self._names.material_of(pieces), name,
                                     self._names.exact_of(pieces))
            return title
        if not explosion.way.by_floor:
            material = self._names.material_of(group.units[part][unit])
            return self._part_of(self._without_shared(material, group.parts[part]),
                                 self._names.file_of(group.parts[part]),
                                 self._names.exact_of(group.units[part][unit]))
        # Floors are counted from the ground up, as the files have no names for them; behind
        # the number stands what most of the floor is made of.
        pieces = group.units[part][unit]
        said = self._floor_names(group.units[part])[unit] or self._part_of(
            self._names.material_of(pieces, lowest=not unit), self._names.file_of(pieces),
            self._names.exact_of(pieces))
        return _short(f"{unit + 1}{NUMBERED}{said}")

    def land_of(self, explosion, part):
        """floor_order.GROUND or YARD for a *part* that a building stands on or that stays
        around it, else None."""
        boxes, group = explosion.split.boxes, explosion.way.group
        if self._on_land and is_ground(box_around(boxes[piece] for piece in group.parts[part]),
                                       box_around(boxes)):
            return floor_order.GROUND
        if part in group.ground and self._names.several_files(group.parts[part]):
            return floor_order.YARD
        return None

    def _floor_names(self, floors):
        """What the materials of each of the *floors* call it alone, "" for nothing."""
        names = [[part_titles.without_object(name, self._own_names) for name in
                  self._names.materials_of(pieces, lowest=number == 0 and len(floors) > 1)]
                 for number, pieces in enumerate(floors)]
        shared = part_titles.shared_start([own[0] for own in names if own])
        names = [[name.removeprefix(shared).strip() for name in own] for own in names]
        return floor_order.each_its_own(
            [[name for name in own if part_titles.suits_floor(name, number)]
             for number, own in enumerate(names)])

    def _title_look(self):
        """The font and the colours of the theme in use."""
        viewer = self.viewer
        style, named = ttk.Style(viewer), viewer._label_style
        return (str(style.lookup(named, "font") or "TkDefaultFont"),
                *(self._colour(style.lookup(named, part) or viewer.colors[other])
                  for part, other in (("foreground", "fg"), ("background", "bg"))),
                self._colour(viewer.colors["fg"]), self._colour(viewer.colors["bg"]))

    def _tag(self, text, bright=False):
        """The picture of the name *text*, made once for the theme in use."""
        look = self._title_look()
        if self._look != look:
            self._look, self._made = look, {}
        if (text, bright) not in self._made:
            font, ink, paper, bright_paper, bright_ink = look
            self._made[text, bright] = name_tag.Tag(
                exploded_names.shortened(text),
                tkfont.Font(root=self.viewer, font=font),
                *((bright_ink, bright_paper) if bright else (ink, paper)))
        return self._made[text, bright]

    def _colour(self, name):
        """The Tk colour *name* as #rrggbb."""
        return "#%02x%02x%02x" % tuple(part >> 8 for part in self.viewer.winfo_rgb(name))

    def _press(self, key, moment):
        """A name was pressed at *moment* (milliseconds). The second press of a
        double click would go back out of what the first one opened."""
        if 0 <= moment - self._pressed < DOUBLE_MS:
            return
        self._pressed = moment
        self._chosen(key)
