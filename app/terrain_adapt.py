"""Which parts of an object follow the ground under it, per game.

An object keeps its own height; the ground below may lie lower or higher (the
viewer's ground is flat, at a height the user picks). Three things follow it:

* An entry with AdaptTerrainHeight is placed from the ground (``stand``).
* A material with ADJUST_TO_TERRAIN_HEIGHT moves its vertices by the ground's
  height minus the object's own (1800 functions_terrain.fxh:295, 117 :537:
  ``vertexPosWS.y + (h - objectPosY)``), each vertex by its weight
  (``stand_on_ground``). On ground at the root's height that takes back the
  height the object stands at: 1800 heavy_07 draws crates in a MODEL raised
  0.343, processing_08 coal heaps in FILEs raised 0.3 and 0.5.
* A terrain decal lies on the ground, whatever its object's height
  (decal_pbr.fx, 1800 :146, 117 :287; decal_terrain.fx).

Anno 1800 (Anno1800.exe): ``y = H(x, z) + (y - y of the parent)`` for FILE
0x141ca0d00, PARTICLE 0x141cb5920, CLOTH 0x141c90dc0, LIGHT 0x141ca1e40 and
COLLISION 0x141c94270. A PROPCONTAINER reads the tag but its runtime never uses
it; each PROP says for itself, in bit 0 of its <Flags> (``stand_prop``).
UNEVENTERRAIN_TRANSFORM (runtime 0x141cca700) sets the height to the ground's at
its place in the Transformer list (package_glb.uneven_ground); a part that is
linked to a MODEL takes that MODEL's step (object_links_1800). A building with a
<SlotType> in assets.xml stands on a slot of the island (a river's bed, a mine's
cliff), whose shape is in no file of the building: the viewer's own choice is to
keep the heights of its file there (the river under production_colony02_23, 1.44
below the building, and the wooden walls of 13 mines, up to 0.55).

Anno 117 (Anno117.exe, the analysed copy): ``y = H(x, z) + own Y + the Y of
every FILE entry above`` (0x1423240b0, 0x1423248f0), each Y taken from that
entry's Transformer alone. DeformToTerrainHeight on a MODEL or any FILE above
does the same to the MODEL (0x1424b2fc0) and switches the vertex rule on for all
its materials; the height its shader compares with is then the ground's own, so
its vertices do not move again (0x1424b3341). A part attached to one that stands
on the ground is set to that one's height (package_glb.linked_ground).

A cloth under either vertex rule hangs from the ground by the height of its own
Transformer alone, whatever the entries above it add (cloth.fx
AdaptClothToTerrainHeight in both games). 1800 0x141c91304 hands that height
over as it is, 117 0x14231b8be as an unsigned number.

The exemption (state bit 0x1000000 in both games) is set by no shipped file.
"""
from __future__ import annotations

import re
from dataclasses import dataclass, replace

import shader_sources

MATERIAL_KEY = "terrainAdapt"
# How a material's vertices follow the ground.
OBJECT, ABSOLUTE, WEIGHTED, PIVOTS = "object", "absolute", "weighted", "pivots"
COLOUR = "_ANNO_C4B_0"      # the vertex colour the weights are read from
PRPF_ADAPT_TERRAIN_HEIGHT = 1       # functions_prop.fxh UnpackAdaptTerrainHeight

# Owners whose AdaptTerrainHeight each exe applies (see above).
ADAPTING_OWNERS = {
    "1800": frozenset({"FILE", "PARTICLE", "CLOTH", "LIGHT", "COLLISION"}),
    "117": frozenset({"FILE", "MODEL", "PARTICLE", "CLOTH", "LIGHT", "COLLISION"}),
}


def _switched_on(block, tag):
    """A CFG switch: missing is 0, any text but "0" is set (1800 bool reader
    sub_140077d90 -> sub_14008be00)."""
    found = re.search(rf"<{tag}>([^<]*)</{tag}>", block or "", re.I)
    return found is not None and found.group(1).strip() != "0"


def adapts(block):
    return _switched_on(block, "AdaptTerrainHeight")


def deforms(block):
    return _switched_on(block, "DeformToTerrainHeight")


@dataclass(frozen=True)
class Terrain:
    """The flat ground under a root object, as an entry inside it meets it."""
    height: float = 0.0     # the ground's world height
    lift: float = 0.0       # 117: the Y of the FILE entries above, summed
    deform: bool = False    # 117: one of them has DeformToTerrainHeight
    carried: bool = False   # the entry's height hangs on the ground already
    share: float = 0.0      # how far the entry above moves with the picked ground
    moves: float = 1.0      # how far this ground does (0: an actor's own, on a floor)
    slot: bool = False      # 1800: the building stands on a slot of the island

    def share_of(self, follows):
        """How far an entry inside moves with the picked ground (live_ground)."""
        return self.moves if follows else self.share

    def below(self, block, own_y, follows):
        """The ground as the child of the FILE entry *block* meets it."""
        return replace(self, lift=self.lift + own_y, deform=self.deform or deforms(block),
                       carried=self.carried or follows, share=self.share_of(follows))


def stand(block, owner, game, world, parent_world, own_y, terrain):
    """``(world, follows)`` of an entry stood on *terrain* when its owner does
    so. *own_y*: the Y of its own Transformer. The terrain is flat, so only the
    height changes."""
    game = str(game)
    follows = owner in ADAPTING_OWNERS.get(game, ()) and adapts(block)
    height = terrain.height
    if game == "117" and owner == "CLOTH" and terrain.deform:
        follows = True
        height += cloth_height(own_y, game)
    elif game == "117":
        follows = follows or owner == "MODEL" and (deforms(block) or terrain.deform)
        height += terrain.lift + own_y
    else:
        height += world[13] - parent_world[13]
    if not follows:
        return world, False
    placed = list(world)
    placed[13] = height
    return placed, True


def stand_prop(block, game, world, own_y, terrain):
    """``(world, follows)`` of a PROP: with bit 0 of <Flags> an Anno 1800 prop
    stands on the ground by its own Position.y, whatever its container adds
    (reader 0x141cba7b0 +0x78, instance 0x141cbbc24, upload 0x141d83582, height
    0x141cbc937; prop_simple_pbr.fx AdaptPropToTerrainHeight). Anno 117 ships no
    PROPs."""
    found = re.search(r"<Flags>\s*(\d+)\s*</Flags>", block or "", re.I)
    if str(game) != "1800" or not found or not int(found.group(1)) & PRPF_ADAPT_TERRAIN_HEIGHT:
        return world, False
    placed = list(world)
    placed[13] = terrain.height + own_y
    return placed, True


def cloth_height(own_y, game):
    """A cloth's own height as its game's shader gets it."""
    return max(own_y, 0.0) if str(game) == "117" else own_y


def height_above(owner, game, world, own_y, terrain, follows):
    """How far the vertex rule lowers a placed part of *owner*."""
    if owner == "CLOTH":
        return world[13] - terrain.height - cloth_height(own_y, game)
    if follows and str(game) == "117":
        return 0.0
    return world[13] - terrain.height


def material_mode(field):
    """How a CFG material follows the terrain: the words of its rules, "" when
    it does not. *field* returns a tag's text."""
    def on(name):
        return (field(name) or "").strip() == "1"
    if not (on("ADJUST_TO_TERRAIN_HEIGHT") or on("cAdjustToTerrainHeight")):
        return ""
    words = [word for word, tag in ((ABSOLUTE, "ABSOLUTE_TERRAIN_ADAPTION"),
                                    (WEIGHTED, "VERTEX_COLORED_TERRAIN_ADAPTION"),
                                    (PIVOTS, "VERTEX_COLORED_LOCAL_PIVOTS")) if on(tag)]
    return " ".join(words) or OBJECT


def vertex_weights(colours, mode, game):
    """How much each vertex follows the ground, from its colour bytes (RGBA).

    1800 model_base.fxh:495: ``1 - red``. 117 model_base.fxh:616-680: all of it
    where green names a pivot, else ``1 - blue``.
    """
    words = mode.split()
    red, green, blue = colours[0::4], colours[1::4], colours[2::4]
    missing = [1.0 - value / 255.0 for value in range(256)].__getitem__
    if str(game) != "117":
        return list(map(missing, red))
    weights = list(map(missing, blue)) if WEIGHTED in words else [1.0] * len(blue)
    if PIVOTS in words:
        return [1.0 if turn else weight for turn, weight in zip(green, weights)]
    return weights


def absolute_lift(game):
    """How far ABSOLUTE_TERRAIN_ADAPTION lays a vertex above the ground."""
    return shader_sources.source_number(
        game, "data/shaders/include/model_base.fxh",
        r"SampleTerrainHeightMap\(\s*vertexPosWS\s*\)\s*\+\s*([0-9.]+)",
        "ABSOLUTE_TERRAIN_ADAPTION height")


def lowering(world, raised):
    """The model-space translation that lowers a part by *raised* world metres.
    *world* is column-major, a rotation with one scale."""
    scale = sum(world[k] ** 2 for k in range(3))
    if scale <= 0.0:
        return None
    return [-raised * world[column * 4 + 1] / scale for column in range(3)]


def moved_points(points, colours, world, raised, mode, game):
    """The flat x, y, z list *points* after the vertex rule, or None when a
    number of the shader is NOT FOUND."""
    words = mode.split()
    if WEIGHTED in words or PIVOTS in words:
        weights = vertex_weights(colours, mode, game)
    else:
        weights = [1.0] * (len(points) // 3)
    drops = [raised] * len(weights)
    if ABSOLUTE in words:
        lift = absolute_lift(game)
        if lift is None:
            return None
        ground = world[13] - raised + lift
        drops = [world[1] * points[at] + world[5] * points[at + 1] + world[9] * points[at + 2]
                 + world[13] - ground for at in range(0, len(points), 3)]
    down = lowering(world, 1.0)
    if down is None:
        return None
    moved = list(points)
    for number, (weight, drop) in enumerate(zip(weights, drops)):
        if weight * drop:
            for axis in range(3):
                moved[number * 3 + axis] += down[axis] * weight * drop
    return moved


def material_modes(doc):
    """material index -> its mode, for the materials that follow the ground."""
    found = {}
    for index, material in enumerate(doc.get("materials") or ()):
        mode = ((material.get("extras") or {}).get("annoRda") or {}).get(MATERIAL_KEY)
        if mode:
            found[index] = mode
    return found


def stand_on_ground(doc, node_indices, world, raised, points=None, game="", modes=None):
    """Move the primitives under *node_indices* that follow the ground, which
    lies *raised* below their object. Whole ones go onto a node of their own,
    weighted ones get points of their own through *points* (package_glb's
    PointStore). Returns ``(moved, left)`` primitive counts; ``left`` are those
    this cannot move (skinned, or without readable points)."""
    shift = lowering(world, raised)
    modes = material_modes(doc) if modes is None else modes
    moved = left = 0

    for index in list(node_indices):
        node = doc["nodes"][index]
        if "mesh" not in node:
            continue
        mesh = doc["meshes"][node["mesh"]]
        adapted = [p for p in mesh["primitives"] if p.get("material") in modes]
        if not adapted:
            continue
        whole, kept, changed = [], [], False
        for primitive in mesh["primitives"]:
            mode = modes.get(primitive.get("material"))
            if mode is None:
                kept.append(primitive)
            elif shift is None or "skin" in node:
                kept.append(primitive)
                left += 1
            elif mode == OBJECT:
                whole.append(primitive)
            else:
                own = points and points.moved(primitive, world, raised, mode, game)
                kept.append(own or primitive)
                if own:
                    moved, changed = moved + 1, True
                else:
                    left += 1
        if whole and raised:
            moved += len(whole)
            doc["meshes"].append(dict(mesh, primitives=whole))
            doc["nodes"].append({"name": f"{node.get('name', 'part')} on ground",
                                 "mesh": len(doc["meshes"]) - 1, "translation": shift})
            node["children"] = list(node.get("children") or ()) + [len(doc["nodes"]) - 1]
        else:
            kept += whole
        if not kept:
            del node["mesh"]
        elif changed or len(kept) < len(mesh["primitives"]):
            doc["meshes"].append(dict(mesh, primitives=kept))
            node["mesh"] = len(doc["meshes"]) - 1
    return moved, left
