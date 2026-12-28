"""Build a part GLB from an ``.rdm`` in memory, laid out as rdm4 writes it.

The viewer used to write each mesh and its textures to a temporary folder
and run the external rdm4 converter (docs/shared/rules/AGENT_PRINCIPLES.md 2.7). This
builds the same document from ``rdm_mesh`` instead, so later passes
(materials, C4b colours, the package merge) see what they saw before:

* one node holding mesh 0, or with ``skinned`` an ``armature`` node with the
  skin and one child node per joint (bind pose relative to its parent, as
  rdm4's ``-s``);
* per Meta record, one primitive per material range, all of a record's
  ranges sharing its vertex accessors: POSITION (float VEC3, min/max),
  NORMAL, TANGENT, TEXCOORD_0, then JOINTS_n (u8) and WEIGHTS_n (float) when
  skinned; indices u32;
* one material per RDM material slot (rdm4's defaults); texture ``i`` binds
  as material ``i``'s base colour, for the first ``min(textures,
  materials)`` (rdm4_textures documents the rule);
* C4b colour streams as ``_ANNO_C4B_n`` attributes (rdm_glb_colors);
* for a preview's broken pieces, what they fly by (vertex_animation_117).

rdm4 rescales packed normals slightly differently (1e-4 after
normalising), always writes sixteen-influence skins as four weight sets
(this puts the heaviest influences first, omits sets no vertex uses, and
normalises a vertex's weights to sum 1 over all sets), and orders a
multi-Meta file's primitives with its widest-material record first (this
keeps file order).
"""
from __future__ import annotations

import sys
from array import array

import columns
import glb_io
import glb_pieces
import rdm_mesh
import shipped_picture
import vertex_animation_117
from rdm_glb_colors import RdmColorRecoveryError, extract_rdm_c4b_channels
from rdm_multimesh import split_meta_records

FLOAT, UBYTE, UINT = 5126, 5121, 5125
ARRAY_BUFFER = 34962
_REPEAT_SAMPLER = {"wrapS": 10497, "wrapT": 10497}


def _material():
    return {"alphaMode": "OPAQUE", "doubleSided": False,
            "pbrMetallicRoughness": {"baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                                     "metallicFactor": 1.0, "roughnessFactor": 1.0},
            "emissiveFactor": [0.0, 0.0, 0.0]}


class _Writer:
    """Accumulates buffer views and accessors over one binary buffer."""

    def __init__(self):
        self.doc = {"asset": {"version": "2.0"}, "accessors": [], "bufferViews": [],
                    "buffers": [{"byteLength": 0}], "scene": 0}
        self.binary = glb_pieces.Pieces()

    def view(self, payload, target=None):
        view = {"buffer": 0, "byteLength": len(payload), "byteOffset": self.binary.put(payload)}
        if target:
            view["target"] = target
        self.doc["bufferViews"].append(view)
        return len(self.doc["bufferViews"]) - 1

    def accessor(self, payload, component, kind, count, target=None, **extra):
        accessor = {"bufferView": self.view(payload, target), "count": count,
                    "componentType": component, "type": kind, **extra}
        self.doc["accessors"].append(accessor)
        return len(self.doc["accessors"]) - 1

    def finish(self):
        self.doc["buffers"][0]["byteLength"] = len(self.binary)
        return self.doc, self.binary


def _little(data):
    """An array's bytes in glTF's little-endian order."""
    if sys.byteorder != "little":
        data = array(data.typecode, data)
        data.byteswap()
    return data.tobytes()


def _floats(values):
    return _little(array("f", values))


def _uints(values):
    return _little(array("I", values))


def _normalized_weights(sets):
    """unorm8 weight sets, scaled so all of a vertex's weights sum to 1 (a
    vertex whose weights are all 0 binds fully to its first joint)."""
    out = [array("f") for _weights in sets]
    for k in range(0, len(sets[0]), 4):
        fours = [weights[k:k + 4] for weights in sets]
        total = sum(map(sum, fours))
        if not total:
            fours, total = [(1, 0, 0, 0)] + [(0, 0, 0, 0)] * (len(sets) - 1), 1
        for values, w in zip(out, fours):
            values.extend((w[0] / total, w[1] / total, w[2] / total, w[3] / total))
    return out


# ----------------------------------------------------------------- skeleton

def _quat_mul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz)


def _rotate(q, v):
    x, y, z, w = q
    vx, vy, vz = v
    # t = 2 * cross(q.xyz, v); v' = v + w * t + cross(q.xyz, t)
    tx, ty, tz = 2 * (y * vz - z * vy), 2 * (z * vx - x * vz), 2 * (x * vy - y * vx)
    return (vx + w * tx + (y * tz - z * ty),
            vy + w * ty + (z * tx - x * tz),
            vz + w * tz + (x * ty - y * tx))


def _inverse(pose):
    rotation, translation = pose
    conj = (-rotation[0], -rotation[1], -rotation[2], rotation[3])
    moved = _rotate(conj, translation)
    return conj, (-moved[0], -moved[1], -moved[2])


def _mul(a, b):
    """Pose ``a`` after ``b`` (apply b, then a)."""
    rotation = _quat_mul(a[0], b[0])
    moved = _rotate(a[0], b[1])
    return rotation, (moved[0] + a[1][0], moved[1] + a[1][1], moved[2] + a[1][2])


def _matrix(pose):
    """Column-major 4x4 of a rigid pose."""
    (x, y, z, w), (tx, ty, tz) = pose
    return [1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w), 0.0,
            2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w), 0.0,
            2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y), 0.0,
            tx, ty, tz, 1.0]


def _add_skeleton(writer, skeleton):
    """Joint nodes 0..n-1 (bind pose relative to the parent), the armature
    node after them, and skin 0. Returns the armature node index."""
    nodes = []
    for j, inverse in enumerate(skeleton.inverse_bind):
        bind = _inverse(inverse)
        parent = skeleton.parents[j]
        local = bind if parent == rdm_mesh.NO_PARENT else _mul(
            skeleton.inverse_bind[parent], bind)
        nodes.append({"name": skeleton.names[j],
                      "rotation": [float(v) for v in local[0]],
                      "translation": [float(v) for v in local[1]]})
    roots = []
    for j, parent in enumerate(skeleton.parents):
        if parent == rdm_mesh.NO_PARENT:
            roots.append(j)
        else:
            nodes[parent].setdefault("children", []).append(j)
    ibm = []
    for inverse in skeleton.inverse_bind:
        ibm.extend(_matrix(inverse))
    ibm_accessor = writer.accessor(_floats(ibm), FLOAT, "MAT4", len(skeleton))
    nodes.append({"children": roots, "mesh": 0, "name": "armature", "skin": 0})
    writer.doc["nodes"] = nodes
    writer.doc["skins"] = [{"inverseBindMatrices": ibm_accessor,
                            "joints": list(range(len(skeleton)))}]
    return len(nodes) - 1


# --------------------------------------------------------------------- mesh

def _mesh_primitives(writer, mesh, skinned, colors):
    count = len(mesh.positions) // 3
    if not count:
        return []
    positions = mesh.positions
    lo, hi = zip(*(columns.ends(axis) for axis in columns.split(positions, 3)))
    attributes = {"POSITION": writer.accessor(
        _floats(positions), FLOAT, "VEC3", count, ARRAY_BUFFER,
        min=[float(v) for v in lo], max=[float(v) for v in hi])}
    index_accessors = []
    indices = mesh.indices
    for _material, first, length in mesh.groups:
        index_accessors.append(writer.accessor(
            _uints(indices[first:first + length]), UINT, "SCALAR", length))
    if mesh.uvs is not None:
        attributes["TEXCOORD_0"] = writer.accessor(_floats(mesh.uvs), FLOAT, "VEC2", count)
    if mesh.normals is not None:
        attributes["NORMAL"] = writer.accessor(_floats(mesh.normals), FLOAT, "VEC3", count)
    if mesh.tangents is not None:
        # rdm4 writes every tangent's w as +1 (checked over both games); the
        # viewer's normal mapping was tuned on that, so the stored
        # handedness is not passed on.
        tangents = array("f", mesh.tangents)
        tangents[3::4] = array("f", [1.0]) * count
        attributes["TANGENT"] = writer.accessor(_floats(tangents), FLOAT, "VEC4", count)
    if skinned:
        # rdm.rs append: "A static mesh merged into a skinned one follows the
        # first joint" (joints 0,0,0,0 / weights 255,0,0,0). Emitting no
        # JOINTS_0/WEIGHTS_0 left that primitive unskinned in Blender while
        # its node still carried skin 0.
        if mesh.joints is not None and mesh.weights is not None:
            sets = [(mesh.joints, mesh.weights), *mesh.more_influences]
            joint_sets = [bytes(joints) for joints, _weights in sets]
            weight_sets = _normalized_weights([weights for _joints, weights in sets])
        else:
            joint_sets = [bytes(count * 4)]
            weight_sets = [array("f", [1.0, 0.0, 0.0, 0.0] * count)]
        for order, (joints, weights) in enumerate(zip(joint_sets, weight_sets)):
            attributes[f"WEIGHTS_{order}"] = writer.accessor(
                _floats(weights), FLOAT, "VEC4", count)
            attributes[f"JOINTS_{order}"] = writer.accessor(joints, UBYTE, "VEC4", count)
    flies_by = getattr(mesh, "second_uvs", None), getattr(mesh, "pivots", None)
    if None not in flies_by:        # broken pieces
        attributes[vertex_animation_117.SECOND_UV] = writer.accessor(
            _floats(flies_by[0]), FLOAT, "VEC2", count)
        attributes[vertex_animation_117.PIVOT] = writer.accessor(
            _floats(flies_by[1]), FLOAT, "VEC3", count)
    for channel_index, channel in enumerate(colors):
        attributes[f"_ANNO_C4B_{channel_index}"] = writer.accessor(
            channel["data"], channel["componentType"], "VEC4", count, ARRAY_BUFFER,
            normalized=channel["normalized"])
    return [{"attributes": dict(attributes), "indices": accessor, "material": material}
            for (material, _first, _length), accessor in zip(mesh.groups, index_accessors)]


def _c4b_channels(data, meshes):
    """Per mesh record, its C4b streams (rdm_glb_colors reads one record at a
    time, so a multi-Meta file is split in memory first)."""
    pieces = split_meta_records(data) if len(meshes) > 1 else [data]
    out, metadata = [], None
    for index, mesh in enumerate(meshes):
        channels = []
        if index < len(pieces) and mesh.colors is not None:
            try:
                count, channels = extract_rdm_c4b_channels(pieces[index])
                if count != len(mesh.positions) // 3:
                    channels = []
            except RdmColorRecoveryError:
                channels = []
        out.append(channels)
        if channels and metadata is None:
            metadata = channels
    return out, metadata


def material_slots(rdm):
    """How many materials the part GLB of ``rdm`` has: the RDM's material
    list, or more when a range names a later slot."""
    used = max((material + 1 for mesh in rdm.meshes for material, _f, _n in mesh.groups),
               default=0)
    return max(len(rdm.materials), used)


def build(data, pngs=(), skinned=False, rdm=None):
    """``(doc, glb_pieces.Pieces)`` of the part GLB for the rdm bytes ``data``.

    ``pngs`` are the base colour images of the first material slots, in slot
    order: PNG, or the shipped DDS for the viewer. ``skinned`` keeps the
    skeleton (rdm4 ``-s``); a mesh without one converts static. ``rdm`` is ``data`` already parsed by ``rdm_mesh``.
    Raises ``rdm_mesh.RdmError`` for what does not read.
    """
    if rdm is None:
        rdm = rdm_mesh.parse(data)
    writer = _Writer()
    skeleton = rdm.skeleton if skinned else None
    colors, color_metadata = _c4b_channels(data, rdm.meshes)
    primitives = []
    for mesh, channels in zip(rdm.meshes, colors):
        primitives.extend(_mesh_primitives(writer, mesh, skeleton is not None, channels))
    if not primitives:
        raise rdm_mesh.RdmError("rdm has no triangles")
    materials = [_material() for _ in range(material_slots(rdm))]
    textures = min(len(pngs), len(materials))
    if textures:
        writer.doc.update(images=[], samplers=[], textures=[])
        for index in range(textures):
            view = writer.view(pngs[index])
            writer.doc["images"].append(
                {"bufferView": view, "mimeType": shipped_picture.mime_type(pngs[index])})
            writer.doc["samplers"].append(dict(_REPEAT_SAMPLER))
            writer.doc["textures"].append({"sampler": index, "source": index})
            materials[index]["pbrMetallicRoughness"]["baseColorTexture"] = {
                "index": index, "texCoord": 0}
    writer.doc["materials"] = materials
    writer.doc["meshes"] = [{"primitives": primitives}]
    if skeleton is not None:
        root = _add_skeleton(writer, skeleton)
    else:
        writer.doc["nodes"] = [{"mesh": 0}]
        root = 0
    writer.doc["scenes"] = [{"nodes": [root]}]
    if color_metadata:
        names = sorted({name for p in primitives for name in p["attributes"]
                        if name.startswith("_ANNO_C4B_")})
        metadata = {"attributes": names,
                    "interpretations": [c["interpretation"] for c in color_metadata][:len(names)],
                    "sourceByteOrder": color_metadata[0]["sourceByteOrder"],
                    "rendered_by_preview": False, "shader_mapping": "unknown"}
        writer.doc["asset"]["extras"] = {"annoRdaC4bStreams": metadata}
        writer.doc["meshes"][0]["extras"] = {"annoRdaC4bStreams": metadata}
    return writer.finish()


def build_glb(data, pngs=(), skinned=False):
    """The part GLB's bytes (see ``build``)."""
    doc, binary = build(data, pngs, skinned)
    return glb_io.encode_glb(doc, binary)
