"""Smoke, steam, fire and sparks of the games on Blender's timeline, without a simulation.

The games keep the whole way of each particle in the file of an effect. The GLB brings these rows
(``rust/export/src/smoke.rs``), and here a mesh of loose points holds them: first the particles,
then a point for each frame of each life. Geometry nodes work out from the time alone where each
particle is and how it looks, by the steps of the games' vertex shader
(``rust/render/shaders/particles.vert``), and put a picture there. So every frame can be shown at
once, forward and backward. All pictures face the camera of the scene.

Falling water, sparks and tall flames are lines: each particle is a ribbon back along its way, by the
steps of ``rust/render/shaders/streams.vert``. Its mesh is made here, and the nodes place its corners.
"""
import sys

import bpy
from blender_nodes import told_by_file
from blender_preview_utils import _glb_texture_image
from blender_wind import DIRECTION, STRENGTH, WIND, _shared
from mathutils import Matrix

SMOKE, NIGHT = "Anno smoke", "Anno smoke by night"
BY_NIGHT = "By night"                   # as `rust/export/src/lib.rs` calls its scene and node
MARK = "anno_smoke"                     # an object made here: no part of the model
SAME = 1e-6
PLACE, NEXT, LIGHT, COVER = "anno_place", "anno_next", "anno_light", "anno_cover"
STANDS, ALONG = "anno_stands", "anno_along"
_GAMMA = 2.2                            # GammaToLinear of both games


def configure_anno_smoke(glb, is_native=False):
    """Lets what smokes and burns in *glb* do so. How many effects it made, and how many it could not."""
    told = told_by_file(glb, "smoke")
    if not told:
        return 0, 0
    images, meshes, materials = {}, {}, {}
    wind = told_by_file(glb, "wind")
    if wind and WIND not in bpy.data.node_groups:
        _shared(wind)
    made = failed = 0
    for number, runs in _nodes(glb):
        stand = _stand(glb, number, is_native)
        for run in runs:
            effect = told["effects"][run["effect"]]
            run["limit"] = (wind or {}).get("limit", 0.0)
            for at, part in enumerate(effect["parts"]):
                key = run["effect"], at
                try:
                    if key not in meshes:
                        meshes[key] = _mesh(glb, effect, part)
                        materials[key] = _material(glb, effect, part, run, images)
                    kind = _Lines if "line" in part else _Tree
                    tree = kind(effect, part, run, stand, materials[key], told["leastAlpha"])
                    _puts(effect["name"], meshes[key], tree.tree, run["isNight"])
                    made += 1
                except (KeyError, LookupError, TypeError, ValueError, RuntimeError) as exc:
                    failed += 1
                    print(f"PREVIEW_SMOKE_WARNING: {effect['name']}: {type(exc).__name__}: {exc}",
                          file=sys.stderr)
    return made, failed


def by_night():
    """What the GLB has in its second scene goes into a collection that is off by day. Their names."""
    root = next((own for own in bpy.data.objects
                 if own.parent is None and own.name.startswith(BY_NIGHT)), None)
    # What hangs on something that is there by day, too: the file gives it no size.
    hangs = [own for own in bpy.data.objects
             if (own.get("annoRda") or {}).get("byNight")]
    for own in hangs:
        own.scale = (1.0, 1.0, 1.0)
    found = [part for own in filter(None, [root, *hangs]) for part in (own, *own.children_recursive)]
    if not found:
        return set()
    here = bpy.context.scene
    for own in found:
        for other in list(own.users_collection):
            other.objects.unlink(own)
        _collection(BY_NIGHT).objects.link(own)
    for other in list(bpy.data.scenes):
        if other != here and other.name.startswith(BY_NIGHT):
            bpy.data.scenes.remove(other)
    return {own.name for own in found}


def _nodes(glb):
    for number, node in enumerate(glb.doc.get("nodes") or ()):
        runs = ((node.get("extras") or {}).get("annoRda") or {}).get("smoke")
        if runs:
            yield number, runs


def _stand(glb, number, is_native):
    """The empty where an effect stands: that of the importer, which moves with what holds it."""
    name = glb.doc["nodes"][number].get("name", "")
    if not is_native:
        for own in bpy.data.objects:
            if own.type == "EMPTY" and number_of(own) == number:
                return own
    empty = bpy.data.objects.new(name, None)
    empty.empty_display_size = 0.2
    empty.matrix_world = _where(glb.doc["nodes"], number)
    _collection(SMOKE).objects.link(empty)
    return empty


def number_of(own):
    """The number of the GLB's node that this object is, if the file says it."""
    said = own.get("annoRda")
    try:
        return int(said["node"])
    except (KeyError, TypeError, ValueError):
        return None


def _where(nodes, number):
    """The matrix of a node of the GLB in Blender's space, before anything moves."""
    above = {child: at for at, node in enumerate(nodes) for child in node.get("children") or ()}
    found = Matrix.Identity(4)
    while number is not None:
        found = _own_matrix(nodes[number]) @ found
        number = above.get(number)
    up = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
    return up @ found @ up.inverted()


def _own_matrix(node):
    from mathutils import Quaternion, Vector
    if "matrix" in node:
        own = node["matrix"]
        return Matrix([own[row::4] for row in range(4)])
    x, y, z, w = node.get("rotation", (0, 0, 0, 1))
    return Matrix.LocRotScale(Vector(node.get("translation", (0, 0, 0))), Quaternion((w, x, y, z)),
                              Vector(node.get("scale", (1, 1, 1))))


def _collection(name):
    own = bpy.data.collections.get(name)
    if own is None:
        own = bpy.data.collections.new(name)
        bpy.context.scene.collection.children.link(own)
        if name in (NIGHT, BY_NIGHT):   # by day it is not there
            own.hide_render = own.hide_viewport = True
    return own


def _puts(name, mesh, tree, is_night):
    own = bpy.data.objects.new(name, mesh)
    own[MARK] = True
    own.visible_shadow = False
    own.hide_select = True              # it stands at 0 and would only be in the way
    _collection(NIGHT if is_night else SMOKE).objects.link(own)
    own.modifiers.new(SMOKE, "NODES").node_group = tree


def _rows(glb, number, wide):
    import numpy
    own = glb.doc["accessors"][number]
    view = glb.doc["bufferViews"][own["bufferView"]]
    start = view.get("byteOffset", 0) + own.get("byteOffset", 0)
    return numpy.ndarray((own["count"], wide), "<f4", glb.binary, start)


def _mesh(glb, effect, part):
    """Its particles, then all rows of the effect: loose points, each with its numbers."""
    import numpy
    lives, others = _rows(glb, part["lives"], 4), _rows(glb, part["others"], 2)
    ticks = _rows(glb, effect["ticks"], 16)
    mesh = bpy.data.meshes.new(effect["name"])
    pieces = int(part["line"]["pieces"]) if "line" in part else None
    if pieces:                          # two corners at each end of each piece
        row = 2 * (pieces + 1)
        ends, particles = numpy.tile(numpy.arange(row), len(lives)), len(lives)
        lives, others = lives.repeat(row, axis=0), others.repeat(row, axis=0)
    many = len(lives)
    mesh.vertices.add(many + len(ticks))
    if pieces:
        first = (numpy.arange(particles)[:, None] * row + numpy.arange(pieces) * 2).ravel()
        corners = (first[:, None] + (0, 1, 3, 2)).astype(numpy.int32).ravel()
        mesh.loops.add(len(corners))
        mesh.loops.foreach_set("vertex_index", corners)
        mesh.polygons.add(len(first))
        mesh.polygons.foreach_set("loop_start", numpy.arange(len(first), dtype=numpy.int32) * 4)
        mesh.update(calc_edges=True)

    def give(name, kind, particles, rows):
        wide = 1 if kind == "FLOAT" else 3
        all_of = numpy.zeros((many + len(ticks), wide), numpy.float32)
        if particles is not None:
            all_of[:many] = particles
        if rows is not None:
            all_of[many:] = rows
        own = mesh.attributes.new(name, kind, "POINT")
        own.data.foreach_set("value" if wide == 1 else "vector", all_of.ravel())

    give("lives", "FLOAT_VECTOR", lives[:, :3], None)       # start, life, span
    give("first", "FLOAT", lives[:, 3:] + many, None)       # its first row in this mesh
    give("late", "FLOAT", others[:, :1], None)
    give("number", "FLOAT", others[:, 1:], None)
    give("at", "FLOAT_VECTOR", None, ticks[:, :3])
    give("turn", "FLOAT_VECTOR", None, ticks[:, 4:7])
    give("turn_w", "FLOAT", None, ticks[:, 7:8])
    give("size", "FLOAT_VECTOR", None, ticks[:, 8:11])
    give("color", "FLOAT_VECTOR", None, ticks[:, 12:15])
    give("alpha", "FLOAT", None, ticks[:, 15:])
    if pieces:
        give("piece", "FLOAT", (ends // 2)[:, None], None)
        give("side", "FLOAT", (ends % 2 * 2 - 1)[:, None], None)
    mesh["particles"] = many
    return mesh


class _Nodes:
    """Nodes in a row, each made by one call."""

    def __init__(self, tree):
        self.tree, self._many = tree, 0

    def node(self, kind, *inputs, **settings):
        own = self.tree.nodes.new(kind)
        for name, value in settings.items():
            setattr(own, name, value)
        for at, value in enumerate(inputs):
            if value is not None:
                self.put(value, own.inputs[at])
        own.location = (self._many // 12 * 220.0, -(self._many % 12) * 60.0)
        own.hide = True
        self._many += 1
        return own

    def put(self, value, socket):
        if isinstance(value, bpy.types.NodeSocket):
            self.tree.links.new(value, socket)
        else:
            socket.default_value = value

    def math(self, operation, *values):
        if not any(isinstance(own, bpy.types.NodeSocket) for own in values):
            raise TypeError("only numbers")
        return self.node("ShaderNodeMath", *values, operation=operation).outputs[0]

    def vector(self, operation, *values):
        out = 1 if operation in ("DOT_PRODUCT", "LENGTH", "DISTANCE") else 0
        return self.node("ShaderNodeVectorMath", *values, operation=operation).outputs[out]

    def scaled(self, own, by):
        return self.node("ShaderNodeVectorMath", own, None, None, by,
                         operation="SCALE").outputs[0]

    def parts(self, own):
        return self.node("ShaderNodeSeparateXYZ", own).outputs

    def whole(self, *parts):
        return self.node("ShaderNodeCombineXYZ", *parts).outputs[0]

    def mixed(self, one, other, share):
        """Of two vectors."""
        return self.vector("ADD", one, self.scaled(self.vector("SUBTRACT", other, one), share))

    def mixed_number(self, one, other, share):
        return self.math("MULTIPLY_ADD", self.math("SUBTRACT", other, one), share, one)


class _Tree(_Nodes):
    """The geometry nodes of one part of an effect."""

    def __init__(self, effect, part, run, stand, material, least_alpha):
        super().__init__(bpy.data.node_groups.new(f"{SMOKE}: {effect['name']}",
                                                  "GeometryNodeTree"))
        self.effect, self.part, self.run, self.stand = effect, part, run, stand
        self.tree.interface.new_socket(name="Geometry", in_out="INPUT",
                                       socket_type="NodeSocketGeometry")
        self.tree.interface.new_socket(name="Geometry", in_out="OUTPUT",
                                       socket_type="NodeSocketGeometry")
        self.all = self.node("NodeGroupInput").outputs[0]
        self._times()
        self._row()
        self._places()
        self._pictures()
        self._ends(material, least_alpha)

    def _of(self, name, kind="FLOAT_VECTOR"):
        return self.node("GeometryNodeInputNamedAttribute", name, data_type=kind).outputs[0]

    def _at(self, name, row, kind="FLOAT_VECTOR"):
        """What another point of the mesh says."""
        own = self.node("GeometryNodeSampleIndex", data_type=kind, domain="POINT")
        self.put(self.all, own.inputs["Geometry"])
        self.put(self._of(name, kind), own.inputs["Value"])
        self.put(row, own.inputs["Index"])
        return own.outputs[0]

    def _times(self):
        """Which frame of its life each particle is in, and whether it is there."""
        run, frames = self.run, float(self.effect["frames"])
        seconds = self.node("GeometryNodeInputSceneTime").outputs["Seconds"]
        now = self.math("FLOORED_MODULO", seconds, run["round"]) if run["round"] else seconds
        since = seconds if run["goesOn"] else self.math("SUBTRACT", now, run["from"])
        self.since = self.math("ADD", since, run["later"])
        gone = self.math("DIVIDE", self.since, run["period"])
        self.gone = gone
        there = [self.math("GREATER_THAN", since, -SAME)]
        if self.effect["isLooped"]:
            gone = self.gone = self.math("FRACT", gone)
        else:
            there.append(self.math("LESS_THAN", gone, 1.0))
        frame = self.math("MULTIPLY", gone, frames)
        start, self.life, self.span = self.parts(self._of("lives"))[:3]
        self.moment = self.math("SUBTRACT", frame, self.math("SUBTRACT", 1.0,
                                                             self._of("late", "FLOAT")))
        self.age = self.math("FLOORED_MODULO", self.math("SUBTRACT", self.moment, start), frames)
        if "line" not in self.part:     # what is left of a line fades behind its particle
            there.append(self.math("LESS_THAN", self.age, self.span))
        born = self.math("SUBTRACT", now, self.math("MULTIPLY", self.age, run["period"] / frames))
        if not run["isFull"]:
            there.append(self.math("GREATER_THAN", born, run["from"] - SAME))
        if run["to"] is not False:
            there.append(self.math("LESS_THAN", born if run["stays"] else now, run["to"] - SAME))
        self.there = there

    def _row(self):
        """What its rows say of this moment, between two of them."""
        first = self.math("MINIMUM", self.math("FLOOR", self.age),
                          self.math("SUBTRACT", self.life, 1.0))
        then = self.math("FLOORED_MODULO", self.math("ADD", first, 1.0),
                         float(self.effect["frames"]))
        lives = self.math("LESS_THAN", then, self.life)
        begins = self._of("first", "FLOAT")
        one = self.math("ADD", begins, first)
        # Behind its last row it is gone: where it was, without a size and a colour.
        other = self.math("ADD", begins, self.mixed_number(first, then, lives))
        share = self.math("FRACT", self.moment)

        def between(name):
            return self.mixed(self._at(name, one), self.scaled(self._at(name, other), lives), share)

        def number(name):
            last = self.math("MULTIPLY", self._at(name, other, "FLOAT"), lives)
            return self.mixed_number(self._at(name, one, "FLOAT"), last, share)

        self.at = self.mixed(self._at("at", one), self._at("at", other), share)
        self.size, self.color, self.alpha = between("size"), between("color"), number("alpha")
        turn, next_turn = self._at("turn", one), self._at("turn", other)
        w, next_w = self._at("turn_w", one, "FLOAT"), self._at("turn_w", other, "FLOAT")
        # The short way round, asked by x, y and z alone as the games do.
        back = self.math("LESS_THAN", self.vector("DOT_PRODUCT", turn, next_turn), 0.0)
        side = self.math("MULTIPLY_ADD", back, -2.0, 1.0)
        turn = self.mixed(turn, self.scaled(next_turn, side), share)
        w = self.mixed_number(w, self.math("MULTIPLY", next_w, side), share)
        long = self.math("SQRT", self.math("ADD", self.vector("DOT_PRODUCT", turn, turn),
                                           self.math("MULTIPLY", w, w)))
        none = self.math("LESS_THAN", long, 1e-9)
        by = self.math("DIVIDE", 1.0, self.math("ADD", long, none))
        self.turn = self.scaled(turn, by)
        self.turn_w = self.math("MULTIPLY_ADD", w, by, none)

    def _turned(self, way):
        twice = self.scaled(self.vector("CROSS_PRODUCT", self.turn, way), 2.0)
        own = self.vector("ADD", way, self.scaled(twice, self.turn_w))
        return self.vector("ADD", own, self.vector("CROSS_PRODUCT", self.turn, twice))

    def _to_blender(self, own):
        x, y, z = self.parts(own)[:3]
        return self.whole(x, self.math("MULTIPLY", z, -1.0), y)

    def _places(self):
        """Where the picture lies: its middle, and the ways along it and up."""
        part = self.part
        info = self.node("GeometryNodeObjectInfo", self.stand, transform_space="ORIGINAL")
        stands = info.outputs["Transform"]
        camera = self.node("GeometryNodeInputActiveCamera").outputs[0]
        sees = self.node("GeometryNodeObjectInfo", camera, transform_space="ORIGINAL")

        def goes(way):
            own = self._to_blender(way)
            return self.node("FunctionNodeTransformDirection", own, stands).outputs[0]

        def looks(way):
            own = self.node("FunctionNodeTransformDirection", way, sees.outputs["Transform"])
            return self.vector("NORMALIZE", own.outputs[0])

        at = self.node("FunctionNodeTransformPoint", self._to_blender(self.at), stands).outputs[0]
        size = None                     # what faces the camera keeps the size of its place
        for way in ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)):
            long = self.vector("LENGTH", goes(way))
            size = long if size is None else self.math("MAXIMUM", size, long)
        right, up = looks((1.0, 0.0, 0.0)), looks((0.0, 1.0, 0.0))
        if part["faces"] == "upright":
            up = self.whole(0.0, 0.0, 1.0)

        def laid(way):
            if part["faces"] == "turns":
                return goes(way)
            x, _y, z = self.parts(way)[:3]
            flat = self.vector("ADD", self.scaled(right, x), self.scaled(up, z))
            return self.scaled(flat, size)

        along, higher = (self.vector("MULTIPLY", self._turned(way), self.size)
                         for way in ((1.0, 0.0, 0.0), (0.0, 0.0, 1.0)))
        x, y = part["offset"]
        self.along, self.higher = laid(along), laid(higher)
        self.middle = at
        if x or y:
            if part["offsetFirst"]:
                off = self.vector("ADD", self.scaled(self.along, x), self.scaled(self.higher, y))
            else:
                off = laid(self.vector("MULTIPLY", (x, y, 0.0), self.size))
            self.middle = self.vector("ADD", at, off)
        self.edge = None
        if part["faces"] == "turns" and part["fadesAtEdge"]:
            faces = self.vector("NORMALIZE", goes(self._turned((0.0, 1.0, 0.0))))
            toward = self.vector("NORMALIZE",
                                 self.vector("SUBTRACT", sees.outputs["Location"], at))
            own = self.vector("DOT_PRODUCT", faces, toward)
            own = self.math("MULTIPLY", self.math("MULTIPLY", own, own), 8.0)
            self.edge = self.math("MINIMUM", own, 1.0)
        self._blown()

    def _blown(self):
        """The wind of the scene, if there is one, carries it: by the square of how old it is."""
        shared = bpy.data.node_groups.get(WIND)
        by = self.run.get("wind") or 0.0
        if shared is None or not by:
            return
        wind = self.node("GeometryNodeGroup", node_tree=shared)
        old = self.math("DIVIDE", self.age, self.span)
        far = self.math("MULTIPLY", self.math("MULTIPLY", old, old), self.span)
        strong = self.math("MINIMUM", wind.outputs[STRENGTH], self.run["limit"])
        far = self.math("MULTIPLY", self.math("MULTIPLY", far, by), strong)
        x, z = self.parts(wind.outputs[DIRECTION])[:2]
        way = self.whole(self.math("MULTIPLY", x, -1.0), self.math("MULTIPLY", z, -1.0), 0.0)
        self.middle = self.vector("ADD", self.middle, self.scaled(way, far))

    def _pictures(self):
        """Which picture of its film it shows, where that lies, and how much of the next one."""
        part = self.part
        across, _down, many = part["grid"]
        if part["film"] == "still":
            left, top = part["crop"][:2]
            self.shown = self.whole(left, top, 0.0)
            self.next = self.whole(left, top, 0.0)
            return
        if part["film"] == "rounds":
            own = self.math("MULTIPLY", self.since, part["fps"] / self.run["speed"])
            own = self.math("MULTIPLY_ADD", self._of("number", "FLOAT"), 0.27 * many, own)
            own = self.math("MAXIMUM", own, 0.0)
        else:
            own = self.math("DIVIDE", self.age, self.math("MAXIMUM", self.span, 1.0))
            own = self.math("MULTIPLY", own, many - 1.0)
        first = self.math("FLOOR", own)

        def cell(number):
            number = self.math("FLOORED_MODULO", number, many)
            row = self.math("FLOOR", self.math("DIVIDE", self.math("ADD", number, 0.01), across))
            column = self.math("SUBTRACT", number, self.math("MULTIPLY", row, across))
            return (self.math("DIVIDE", column, across),
                    self.math("DIVIDE", row, part["grid"][1]))

        self.shown = self.whole(*cell(first), 0.0)
        self.next = self.whole(*cell(self.math("ADD", first, 1.0)), self.math("FRACT", own))

    def _keeps(self, geometry, name, value, kind="FLOAT_VECTOR"):
        own = self.node("GeometryNodeStoreNamedAttribute", data_type=kind, domain="POINT")
        self.put(geometry, own.inputs["Geometry"])
        self.put(name, own.inputs["Name"])
        self.put(value, own.inputs["Value"])
        return own.outputs[0]

    def _ends(self, material, least_alpha):
        red, green, blue, alpha = self.run["tint"]
        cover = self.math("MULTIPLY", self.alpha, alpha)
        if self.edge is not None:
            cover = self.math("MULTIPLY", cover, self.edge)
        cover = self.math("MINIMUM", self.math("MAXIMUM", cover, 0.0), 1.0)
        boost = self.part["boost"]
        light = self.vector("MULTIPLY", self.color, (red * boost, green * boost, blue * boost))
        there = self.there + [self.math("GREATER_THAN", cover, max(least_alpha - SAME, 0.0))]
        # The rows behind the particles are none themselves.
        there.append(self.math("GREATER_THAN", self.life, 0.5))
        shown = there[0]
        for own in there[1:]:
            shown = self.math("MULTIPLY", shown, own)
        parts = []
        for way in (self.along, self.higher):
            parts.extend((*self.parts(way)[:3], 0.0))
        ahead = self.vector("CROSS_PRODUCT", self.along, self.higher)
        parts.extend((*self.parts(self.vector("NORMALIZE", ahead))[:3], 0.0))
        parts.extend((*self.parts(self.middle)[:3], 1.0))
        stands = self.node("FunctionNodeCombineMatrix", *parts).outputs[0]
        keep = self.node("GeometryNodeSeparateGeometry", self.all,
                         self.math("GREATER_THAN", shown, 0.5), domain="POINT").outputs[0]
        for name, value, kind in ((STANDS, stands, "FLOAT4X4"), (PLACE, self.shown, "FLOAT_VECTOR"),
                                  (NEXT, self.next, "FLOAT_VECTOR"), (LIGHT, light, "FLOAT_VECTOR"),
                                  (COVER, cover, "FLOAT")):
            keep = self._keeps(keep, name, value, kind)
        square = self.node("GeometryNodeMeshGrid", 1.0, 1.0, 2, 2)
        flat = self.node("GeometryNodeStoreNamedAttribute", data_type="FLOAT2", domain="CORNER")
        self.put(square.outputs["Mesh"], flat.inputs["Geometry"])
        self.put("UVMap", flat.inputs["Name"])
        self.put(square.outputs["UV Map"], flat.inputs["Value"])
        dressed = self.node("GeometryNodeSetMaterial")
        self.put(flat.outputs[0], dressed.inputs["Geometry"])
        self.put(material, dressed.inputs["Material"])
        each = self.node("GeometryNodeInstanceOnPoints")
        self.put(keep, each.inputs["Points"])
        self.put(dressed.outputs[0], each.inputs["Instance"])
        placed = self.node("GeometryNodeSetInstanceTransform")
        self.put(each.outputs[0], placed.inputs["Instances"])
        self.put(self._of(STANDS, "FLOAT4X4"), placed.inputs["Transform"])
        end = self.node("NodeGroupOutput")
        self.put(placed.outputs[0], end.inputs[0])


class _Lines(_Tree):
    """The same for a part whose particles are lines."""

    def _row(self):
        """The two moments between which this end of a piece lies, as shares of the run."""
        line = self.part["line"]
        step = line["step"]
        piece = self._of("piece", "FLOAT")
        base = self.math("MULTIPLY", self.math("FLOOR", self.math("DIVIDE", self.gone, step)), step)
        now = self.math("SUBTRACT", base, self.math("MULTIPLY", self.math("SUBTRACT", piece, 1.0),
                                                    step))
        now = self.mixed_number(now, self.gone, self.math("LESS_THAN", piece, 0.5))
        behind = self.math("SUBTRACT", base, self.math("MULTIPLY", piece, step))
        far = self.math("ABSOLUTE", self.math("SUBTRACT", self.gone, now))
        far = self.math("DIVIDE", far, (line["pieces"] - 1) * step)
        self.far = self.math("MINIMUM", far, 1.0)
        self.at, size, self.color, self.alpha = self._between(now, True)
        self.wide = self.parts(size)[0]
        self.behind = self._between(behind, False)

    def _column(self, frame, is_whole):
        """What a frame says of its particle; outside its life the nearer end of its way."""
        frames = float(self.effect["frames"])
        start = self.parts(self._of("lives"))[0]
        away = self.math("FLOORED_MODULO", self.math("SUBTRACT", frame, start), frames)
        lives = self.math("LESS_THAN", away, self.math("SUBTRACT", self.life, 0.5))
        last = self.math("SUBTRACT", self.life, 1.0)
        is_late = self.math("GREATER_THAN", self.math("SUBTRACT", frames, away),
                            self.math("SUBTRACT", self.math("SUBTRACT", away, last), 0.5))
        row = self.mixed_number(self.math("MULTIPLY", last, is_late), away, lives)
        row = self.math("ADD", self._of("first", "FLOAT"), row)
        place = self._at("at", row)
        if not is_whole:
            return place
        return (place, self.scaled(self._at("size", row), lives),
                self.scaled(self._at("color", row), lives),
                self.math("MULTIPLY", self._at("alpha", row, "FLOAT"), lives))

    def _between(self, share, is_whole):
        frame = self.math("MULTIPLY", share, float(self.effect["frames"]))
        first, between = self.math("FLOOR", frame), self.math("FRACT", frame)
        one = self._column(first, is_whole)
        other = self._column(self.math("ADD", first, 1.0), is_whole)
        if not is_whole:
            return self.mixed(one, other, between)
        vectors = [self.mixed(a, b, between) for a, b in zip(one[:3], other[:3])]
        return (*vectors, self.mixed_number(one[3], other[3], between))

    def _places(self):
        info = self.node("GeometryNodeObjectInfo", self.stand, transform_space="ORIGINAL")
        stands = info.outputs["Transform"]
        camera = self.node("GeometryNodeInputActiveCamera").outputs[0]
        sees = self.node("GeometryNodeObjectInfo", camera, transform_space="ORIGINAL")

        def goes(own):
            return self.node("FunctionNodeTransformPoint", self._to_blender(own), stands).outputs[0]

        def looks(way):
            own = self.node("FunctionNodeTransformDirection", way, sees.outputs["Transform"])
            return self.vector("NORMALIZE", own.outputs[0])

        size = None
        for way in ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)):
            own = self.node("FunctionNodeTransformDirection", way, stands).outputs[0]
            long = self.vector("LENGTH", own)
            size = long if size is None else self.math("MAXIMUM", size, long)
        middle = goes(self.at)
        way = self.vector("SUBTRACT", middle, goes(self.behind))
        self.moves = self.math("GREATER_THAN", self.vector("LENGTH", way), 1e-9)
        ahead = self.vector("NORMALIZE", way)
        right, up = looks((1.0, 0.0, 0.0)), looks((0.0, 1.0, 0.0))
        across = self.vector("SUBTRACT",
                             self.scaled(right, self.vector("DOT_PRODUCT", ahead, up)),
                             self.scaled(up, self.vector("DOT_PRODUCT", ahead, right)))
        side = self.math("MULTIPLY", self._of("side", "FLOAT"), self.math("MULTIPLY", self.wide,
                                                                          size))
        self.middle = self.vector("ADD", middle, self.scaled(across, side))

    def _pictures(self):
        """How far along its picture this corner lies, which begins again and again, and across."""
        along = self.math("MULTIPLY", self.far, -self.part["line"]["tiling"])
        across = self.math("MULTIPLY_ADD", self._of("side", "FLOAT"), -0.5, 0.5)
        self.shown = self.whole(along, across, 0.0)

    def _ends(self, material, least_alpha):
        brightest = self.part["line"]["brightest"]
        comes = self.math("DIVIDE", self.far, brightest)
        goes = self.math("DIVIDE", self.math("SUBTRACT", 1.0, self.far), 1.0 - brightest)
        red, green, blue, alpha = self.run["tint"]
        cover = self.math("MULTIPLY", self.alpha, alpha)
        cover = self.math("MINIMUM", self.math("MAXIMUM", cover, 0.0), 1.0)
        cover = self.math("MULTIPLY", cover, self.math("MINIMUM", comes, goes))
        boost = self.part["boost"]
        light = self.vector("MULTIPLY", self.color, (red * boost, green * boost, blue * boost))
        shown = self.moves
        # The rows behind the ribbons are none themselves.
        for own in (*self.there, self.math("GREATER_THAN", self.life, 0.5)):
            shown = self.math("MULTIPLY", shown, own)
        keep = self.all
        for name, value, kind in ((ALONG, self.shown, "FLOAT_VECTOR"),
                                  (LIGHT, light, "FLOAT_VECTOR"), (COVER, cover, "FLOAT"),
                                  (PLACE, self.middle, "FLOAT_VECTOR"), (NEXT, shown, "FLOAT")):
            keep = self._keeps(keep, name, value, kind)
        # A piece is there when both of its ends are.
        keep = self.node("GeometryNodeSeparateGeometry", keep,
                         self.math("GREATER_THAN", self._of(NEXT, "FLOAT"), 0.5),
                         domain="POINT").outputs[0]
        moved = self.node("GeometryNodeSetPosition")
        self.put(keep, moved.inputs["Geometry"])
        self.put(self._of(PLACE), moved.inputs["Position"])
        dressed = self.node("GeometryNodeSetMaterial")
        self.put(moved.outputs[0], dressed.inputs["Geometry"])
        self.put(material, dressed.inputs["Material"])
        end = self.node("NodeGroupOutput")
        self.put(dressed.outputs[0], end.inputs[0])


def _material(glb, effect, part, run, images):
    """How its picture is drawn: it covers what is behind it, or adds its light to it."""
    own = bpy.data.materials.new(f"{SMOKE}: {effect['name']}")
    own.use_nodes = True
    own.node_tree.nodes.clear()
    own.surface_render_method = "BLENDED"
    make = _Nodes(own.node_tree)

    def said(name):
        kind = "GEOMETRY" if is_line else "INSTANCER"
        return make.node("ShaderNodeAttribute", attribute_name=name, attribute_type=kind)

    is_line = "line" in part
    if is_line:
        along, across = make.parts(said(ALONG).outputs["Vector"])[:2]
        corner = make.whole(make.math("FRACT", along), make.math("SUBTRACT", 1.0, across), 0.0)
        begins = make.whole(*part["crop"][:2], 0.0)
        after = None
    else:
        corner = make.node("ShaderNodeUVMap", uv_map="UVMap").outputs[0]
        begins, after = said(PLACE).outputs["Vector"], said(NEXT).outputs["Vector"]
    if part["film"] == "still":
        wide, high = part["crop"][2:]
        inset = 0.0, 0.0
    else:
        wide, high = 1.0 / part["grid"][0], 1.0 / part["grid"][1]
        size = _glb_texture_image(glb, int(part["texture"]), images).size
        inset = 0.5 / size[0], 0.5 / size[1]
    share = make.parts(after)[2] if after is not None else None

    def picture(number, place):
        """Its colour as light, and how much it covers. The games count a picture's rows from above."""
        image = _glb_texture_image(glb, int(number), images)
        if image is None:
            raise LookupError(f"picture {number}")
        x, y = make.parts(place)[:2]
        u, v = make.parts(corner)[:2]
        at = make.whole(
            make.math("ADD", x, make.math("MULTIPLY_ADD", u, wide - 2 * inset[0], inset[0])),
            make.math("SUBTRACT", 1.0, make.math("ADD", y, make.math(
                "MULTIPLY_ADD", make.math("SUBTRACT", 1.0, v), high - 2 * inset[1], inset[1]))),
            0.0)
        found = make.node("ShaderNodeTexImage", at, image=image, extension="EXTEND").outputs
        return _light(make, found["Color"]), found["Alpha"]

    color, cover = picture(part["texture"], begins)
    if part["film"] != "still":
        other, other_cover = picture(part["texture"], after)
        mixed = make.mixed_number(cover, other_cover, share)
        if part["offsetFirst"]:         # Anno 1800 mixes the colours as they are
            color = make.mixed(color, other, share)
        else:
            color = make.mixed(make.scaled(color, cover), make.scaled(other, other_cover), share)
            color = make.scaled(color, make.math("DIVIDE", 1.0, make.math("MAXIMUM", mixed, 1e-6)))
        cover = mixed
    glow = None
    stored = make.parts(color)          # the strips are read by the colour as it is stored
    if "glowRamp" in part:
        glow, bright = _strip(make, glb, part["glowRamp"], stored[1], images)
        glow = make.scaled(glow, make.math("MULTIPLY", make.math("MULTIPLY", bright, bright),
                                           run["glow"]))
    if "ramp" in part:
        color, _alpha = _strip(make, glb, part["ramp"], stored[0], images)
    color = make.vector("MULTIPLY", color, said(LIGHT).outputs["Vector"])
    cover = make.math("MULTIPLY", cover, said(COVER).outputs["Fac"])
    if is_line:
        cover = make.math("MULTIPLY", cover, _over_the_ground(make))
    clear = make.node("ShaderNodeBsdfTransparent").outputs[0]
    if part["adds"]:
        shine = make.scaled(color, part["light"])
        if glow is not None:
            shine = make.vector("ADD", shine, glow)
        shine = make.node("ShaderNodeEmission", make.scaled(shine, cover), 1.0).outputs[0]
        shown = make.node("ShaderNodeAddShader", clear, shine).outputs[0]
    else:
        if effect["isLit"]:             # light comes through it from all sides
            front = make.node("ShaderNodeBsdfDiffuse", color).outputs[0]
            back = make.node("ShaderNodeBsdfTranslucent", color).outputs[0]
            body = make.node("ShaderNodeMixShader", 0.5, front, back).outputs[0]
        else:
            body = make.node("ShaderNodeEmission", make.scaled(color, part["light"]),
                             1.0).outputs[0]
        if glow is not None:
            shine = make.node("ShaderNodeEmission", glow, 1.0).outputs[0]
            body = make.node("ShaderNodeAddShader", body, shine).outputs[0]
        shown = make.node("ShaderNodeMixShader", cover, clear, body).outputs[0]
    make.node("ShaderNodeOutputMaterial", shown)
    return own


def _over_the_ground(make):
    """1, or 0 for what is lower than the object while one looks from above. Water falls on into the
    ground; in the games the terrain hides that part, and there is none here (particles.rs)."""
    here = make.node("ShaderNodeNewGeometry").outputs
    height = make.parts(here["Position"])[2]
    away = make.node("ShaderNodeCameraData").outputs["View Distance"]
    eye = make.math("MULTIPLY_ADD", make.parts(here["Incoming"])[2], away, height)
    return make.math("MAXIMUM", make.math("GREATER_THAN", height, 0.0),
                     make.math("LESS_THAN", eye, 0.0))


def _light(make, color):
    return make.node("ShaderNodeGamma", color, _GAMMA).outputs[0]


def _strip(make, glb, number, stored_as_light, images):
    """The colour of a strip at a share of its length; FastLinearToGamma is the square root."""
    image = _glb_texture_image(glb, int(number), images)
    if image is None:
        raise LookupError(f"picture {number}")
    at = make.whole(make.math("SQRT", stored_as_light), 0.5, 0.0)
    found = make.node("ShaderNodeTexImage", at, image=image, extension="EXTEND",
                      interpolation="Closest").outputs
    return _light(make, found["Color"]), found["Alpha"]
