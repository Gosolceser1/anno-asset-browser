"""Read the mesh, materials and skeleton of an ``.rdm`` file in memory.

A Python port of anno-editor's ``formats/src/rdm.rs`` (``Rdm::parse``,
``vertex_format``, ``mesh``, ``decode_vertices``, ``Skeleton::read_part``),
which follows lukts30/rdm4's layout. The viewer builds its part GLBs from
this instead of writing the file to disk for the external rdm4 converter
(docs/shared/rules/AGENT_PRINCIPLES.md 2.7).

Every Meta (mesh) record is read: assembled models and characters hold
several (see rdm_multimesh). Each is kept as its own ``RdmMesh`` so the GLB
builder can emit one primitive set per record, as the rdm4 split-and-merge
path did; joint indices are rebased onto one merged skeleton.

Coordinates are the file's: Y up, metres, D3D texcoords.
"""
from __future__ import annotations

import struct
import sys
from array import array
from dataclasses import dataclass, field
from math import sqrt

import columns

# Semantic ids (Descriptor.SEMANTIC).
POSITION, NORMAL, TANGENT, BITANGENT, TEXCOORD, COLOR, WEIGHT, JOINT = 0, 1, 2, 3, 4, 5, 6, 7
# Storage codes and their byte sizes.
U16, U32, F16, F32 = 3, 5, 6, 7
_STORAGE_SIZE = {U16: 2, U32: 4, F16: 2, F32: 4}
_CODES = {U16: "H", U32: "I", F32: "f"}         # of struct
PACKED = 2.0 / 255.0, -1.0                      # a direction's byte times this, plus that
SHORTEST, UP = 1e-6, (0.0, 1.0, 0.0)            # a direction that is shorter points up
NO_PARENT = 0xFFFF

_PREAMBLE_LEN = 0x1C
_ROOT_META, _ROOT_MATERIALS, _ROOT_SKIN, _ROOT_ANIM = 4, 8, 12, 16
# Material record: name, texture path, colour (Anno1800.exe reader 0x144287560).
_MATERIAL_TEXTURE = 4
_MESH_MIN_STRIDE = 52
_RANGE_MIN_STRIDE = 12
_DESCRIPTOR_SIZE = 16
_JOINT_MIN_STRIDE = 36


class RdmError(ValueError):
    """The bytes are not a mesh this reader decodes."""


class AnimationOnly(RdmError):
    """The file holds an animation, not a mesh."""


@dataclass(frozen=True)
class Attribute:
    semantic: int
    storage: int
    interpretation: int
    count: int

    @property
    def size(self):
        return _STORAGE_SIZE[self.storage] * self.count


@dataclass
class RdmMesh:
    """One Meta record, flat per-vertex arrays; an absent attribute is ``None``."""
    name: str
    positions: array                       # float32, 3 per vertex
    normals: array | None = None           # float32, 3 per vertex, unit
    tangents: array | None = None          # float32, 4 per vertex, w = handedness
    uvs: array | None = None               # float32, 2 per vertex
    colors: bytes | None = None            # 4 bytes per vertex
    joints: bytes | None = None            # 4 bytes per vertex, merged-skeleton indices
    weights: bytes | None = None           # 4 bytes per vertex, unorm8 as stored
    more_influences: list = field(default_factory=list)  # (joints, weights) past the first four
    indices: array = field(default_factory=lambda: array("I"))
    groups: list = field(default_factory=list)   # (material, first index, index count)
    skinned: bool = False
    format: tuple = ()                     # Attribute per vertex element
    second_uvs: array | None = None        # float32, 2 per vertex; both only when asked for
    pivots: array | None = None            # float32, 3 per vertex: the colour as stored


@dataclass
class Skeleton:
    """Joints of every skeleton record a mesh uses, parents first. A 117
    horse's body, tail and mane each carry their own record; each becomes a
    part after the ones before it."""
    names: list = field(default_factory=list)
    hashes: list = field(default_factory=list)     # fnv1a of the stored name bytes
    parents: list = field(default_factory=list)    # index, or NO_PARENT
    # Inverse bind as stored, in the usual quaternion convention:
    # (rotation xyzw, translation xyz).
    inverse_bind: list = field(default_factory=list)

    def __len__(self):
        return len(self.parents)


@dataclass
class Rdm:
    meshes: list
    materials: list            # material slot names
    skeleton: Skeleton | None
    skinned: bool
    textures: list = field(default_factory=list)   # texture reference per material slot, "" = none

    @property
    def vertex_count(self):
        return sum(len(m.positions) // 3 for m in self.meshes)


class _Reader:
    def __init__(self, data):
        data = bytes(data)
        if len(data) < _PREAMBLE_LEN or data[:3] != b"RDM":
            raise RdmError("not an rdm")
        if data[3] not in (0, 1):
            raise RdmError(f"rdm byte order {data[3]}")
        self.data = data
        self.big = data[3] == 0
        self.end = ">" if self.big else "<"
        if self.u32(4) != 0x14:
            raise RdmError("bad rdm preamble")

    def bytes(self, at, length):
        if at < 0 or length < 0 or at + length > len(self.data):
            raise RdmError(f"rdm read {length} bytes at {at:#x} past end {len(self.data):#x}")
        return self.data[at:at + length]

    def u32(self, at):
        return struct.unpack(self.end + "I", self.bytes(at, 4))[0]

    def f32s(self, at, n):
        return struct.unpack(self.end + "%df" % n, self.bytes(at, 4 * n))

    def block(self, payload):
        if payload < 8:
            raise RdmError(f"rdm null or bad block offset {payload:#x}")
        count, stride = self.u32(payload - 8), self.u32(payload - 4)
        self.bytes(payload, count * stride)
        return payload, count, stride

    def raw_string(self, payload):
        if payload == 0:
            return b""
        start, count, stride = self.block(payload)
        if stride != 1:
            raise RdmError(f"rdm string stride {stride}")
        return self.bytes(start, count)

    def string(self, payload):
        return _text(self.raw_string(payload))

    def root(self):
        start, count, stride = self.block(self.u32(0x10))
        if count != 1 or stride < 20:
            raise RdmError("bad rdm root record")
        return start


def _text(raw):
    """UTF-8 when it is, else Latin-1 byte for char (3ds Max names)."""
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        return raw.decode("latin-1")


def fnv1a(raw):
    h = 0x811C9DC5
    for b in raw:
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h


def parse(data, pieces=False, tangents=True):
    """Every mesh record, the material names and the skeleton of an rdm.
    *pieces*: also what broken pieces fly by (vertex_animation_117).
    *tangents*: False for the viewer, which has its own from the picture."""
    r = _Reader(data)
    root = r.root()
    meta = r.u32(root + _ROOT_META)
    if meta == 0:
        if r.u32(root + _ROOT_ANIM):
            raise AnimationOnly("rdm holds an animation, not a mesh")
        raise RdmError("rdm has neither mesh nor animation")
    skin = r.u32(root + _ROOT_SKIN)
    start, count, stride = r.block(meta)
    if stride < _MESH_MIN_STRIDE:
        raise RdmError(f"rdm mesh meta is {stride} bytes")
    if count < 1:
        raise RdmError("rdm mesh meta block is empty")
    skeleton = Skeleton() if skin else None
    parts = {}
    meshes = []
    for k in range(count):
        rec = start + k * stride
        try:
            mesh = _mesh(r, rec, pieces, tangents)
        except (RdmError, KeyError, ValueError, struct.error):
            if k == 0:
                raise
            break  # a broken later mesh ends the merge, as in rdm.rs
        index = r.u32(rec + 24)
        if skeleton is not None and index != 0xFFFFFFFF:
            try:
                first = parts.get(index)
                if first is None:
                    first = _read_skeleton_part(r, skeleton, skin, index)
                    parts[index] = first
                if mesh.joints is not None and first:
                    used = mesh.joints + b"".join(
                        joints for joints, _weights in mesh.more_influences)
                    if max(used, default=0) + first > 255:
                        raise RdmError("joint past a byte")
                    mesh.joints = bytes(j + first for j in mesh.joints)
                    mesh.more_influences = [
                        (bytes(j + first for j in joints), weights)
                        for joints, weights in mesh.more_influences]
            except (RdmError, struct.error):
                skeleton = None
        meshes.append(mesh)
    materials, textures = [], []
    mats = r.u32(root + _ROOT_MATERIALS)
    if mats:
        mstart, mcount, mstride = r.block(mats)
        for i in range(mcount):
            rec = r.u32(mstart + i * mstride)
            materials.append(r.string(r.u32(rec)) if rec else "")
            textures.append(r.string(r.u32(rec + _MATERIAL_TEXTURE)) if rec else "")
    if skeleton is not None and not len(skeleton):
        skeleton = None
    skinned = bool(skin) or any(m.skinned for m in meshes)
    return Rdm(meshes=meshes, materials=materials, skeleton=skeleton, skinned=skinned,
               textures=textures)


def root_floats(data, field):
    """The list of numbers that the root record of an rdm has at *field*, or ()."""
    r = _Reader(data)
    start, _count, stride = r.block(r.u32(0x10))
    payload = r.u32(start + field) if stride >= field + 4 else 0
    if not payload:
        return ()
    first, count, _stride = r.block(payload)
    return r.f32s(first, count)


def _vertex_format(r, rec):
    fmt_rec = r.u32(rec + 4)
    if not fmt_rec:
        raise RdmError("rdm has no vertex format")
    start, count, stride = r.block(r.u32(fmt_rec))
    if stride != _DESCRIPTOR_SIZE:
        raise RdmError(f"vertex descriptor stride {stride}")
    attrs = []
    for i in range(count):
        at = start + i * _DESCRIPTOR_SIZE
        storage = r.u32(at + 4)
        if storage not in _STORAGE_SIZE:
            raise RdmError(f"vertex storage type {storage}")
        attrs.append(Attribute(r.u32(at), storage, r.u32(at + 8), r.u32(at + 12)))
    return tuple(attrs)


def _find_index(fmt, semantic):
    for k, a in enumerate(fmt):
        if a.semantic == semantic:
            return k
    return None


def _find(fmt, semantic):
    offset = 0
    for a in fmt:
        if a.semantic == semantic:
            return offset, a
        offset += a.size
    return None


def _mesh(r, rec, pieces=False, tangents=True):
    skeleton = struct.unpack(r.end + "i", r.bytes(rec + 24, 4))[0]
    name_ptr = r.u32(rec)
    name = r.string(r.u32(name_ptr)) if name_ptr else ""
    fmt = _vertex_format(r, rec)
    index_ptr = r.u32(rec + 8)
    index_storage = r.u32(index_ptr) if index_ptr else U16
    if index_storage not in (U16, U32):
        raise RdmError(f"index type {index_storage}")
    vstart, vcount, vstride = r.block(r.u32(rec + 12))
    fstride = sum(a.size for a in fmt)
    if vstride != fstride:
        raise RdmError(f"vertex stride {vstride} but format is {fstride} bytes")
    skinned = (skeleton >= 0 or _find(fmt, JOINT) is not None
               or _find(fmt, WEIGHT) is not None)
    raw = r.bytes(vstart, vstride * vcount)
    mesh = _decode_vertices(fmt, raw, vcount, r.big, tangents)
    if pieces:
        mesh.second_uvs, mesh.pivots = _piece_data(fmt, raw, vcount, r.big)
    istart, icount, istride = r.block(r.u32(rec + 16))
    if istride != _STORAGE_SIZE[index_storage]:
        raise RdmError(f"index stride {istride} for type {index_storage}")
    mesh.indices = _whole_numbers(r.bytes(istart, istride * icount), istride, r.big)
    n = len(mesh.positions) // 3
    highest = columns.ends(mesh.indices)[1] if mesh.indices else -1
    if highest >= n:
        raise RdmError(f"index {highest} out of {n} vertices")
    gstart, gcount, gstride = r.block(r.u32(rec + 20))
    if gstride < _RANGE_MIN_STRIDE:
        raise RdmError(f"mesh info stride {gstride}")
    for i in range(gcount):
        at = gstart + i * gstride
        first, num, material = r.u32(at), r.u32(at + 4), r.u32(at + 8)
        if first + num > len(mesh.indices):
            raise RdmError(f"material range {first}+{num} past {len(mesh.indices)} indices")
        mesh.groups.append((material, first, num))
    mesh.skinned = skinned
    mesh.name = name
    mesh.format = fmt
    return mesh


def _whole_numbers(raw, size, big):
    """The unsigned numbers of *size* bytes each in *raw* as an array of four byte ones."""
    if size == 2:
        wide = bytearray(2 * len(raw))
        wide[0::4], wide[1::4] = (raw[1::2], raw[0::2]) if big else (raw[0::2], raw[1::2])
        raw, big = wide, False
    found = array("I")
    found.frombytes(raw)
    if big != (sys.byteorder == "big"):
        found.byteswap()
    return found


class _Buffer:
    """The vertex buffer *raw* of a mesh, taken apart by the attributes *fmt*."""

    def __init__(self, fmt, raw, count, big):
        self._raw, self._count, self._big = raw, count, big
        self._stride = sum(a.size for a in fmt)
        self._starts, at = [], 0
        for a in fmt:
            self._starts.append(at)
            at += a.size

    def _stored(self, number, size, words):
        """The first *words* numbers of *size* bytes that each vertex has for attribute
        *number*, low byte first."""
        found, width = bytearray(size * words * self._count), size * words
        for word in range(words):
            for byte in range(size):
                at = word * size + (size - 1 - byte if self._big else byte)
                found[word * size + byte::width] = (
                    self._raw[self._starts[number] + at::self._stride])
        return found

    def packed(self, number):
        """A packed word's four bytes for each vertex, in x, y, z, w order."""
        return bytes(self._stored(number, 4, 1))

    def floats(self, number, a, width):
        """The first *width* numbers of attribute *a* for each vertex, as an array."""
        raw = self._stored(number, _STORAGE_SIZE[a.storage], width)
        if a.storage == F16:
            return columns.halves(raw)
        return array("f", struct.unpack(f"<{width * self._count}{_CODES[a.storage]}", raw))

    def directions(self, number, a):
        """``(x, y and z column of direction *a*, whether they are bytes)``: a byte is
        -1 to 1 by PACKED."""
        if a.storage == U32 and a.count == 1:
            packed = self.packed(number)
            return [packed[axis::4] for axis in range(3)], True
        if a.storage in (F16, F32) and a.count >= 3:
            return columns.split(self.floats(number, a, 3), 3), False
        raise RdmError(f"unsupported direction storage {a.storage}x{a.count}")


def _raw_vectors(buffer, number, a):
    """A direction attribute as stored (not normalized)."""
    axes, packed = buffer.directions(number, a)
    if not packed:
        return list(zip(*axes))
    s, more = PACKED
    return [(x * s + more, y * s + more, z * s + more) for x, y, z in zip(*axes)]


def _vectors(buffer, number, a):
    """Unit 3-vectors of a direction attribute (a zero vector points up)."""
    out = []
    for x, y, z in _raw_vectors(buffer, number, a):
        length = sqrt(x * x + y * y + z * z)
        out.append((x / length, y / length, z / length) if length >= SHORTEST else UP)
    return out


def _unit_directions(buffer, number, a):
    """``_vectors`` as one flat array, in single floats."""
    axes, packed = buffer.directions(number, a)
    if packed:
        axes = [axis for one in axes for axis in columns.linear([one], [PACKED])]
    return columns.joined(columns.unit(axes, SHORTEST, UP))


def _decode_vertices(fmt, raw, count, big, with_tangents=True):
    """*with_tangents*: for files; there the directions keep the last digit they had."""
    if sum(a.size for a in fmt) <= 0:
        raise RdmError("empty vertex format")
    pos = _find_index(fmt, POSITION)
    if pos is None:
        raise RdmError("vertex format has no position")
    if fmt[pos].count < 3:
        raise RdmError("position has fewer than 3 components")
    buffer = _Buffer(fmt, raw, count, big)
    mesh = RdmMesh(name="", positions=buffer.floats(pos, fmt[pos], 3))
    normals = None
    i = _find_index(fmt, NORMAL)
    if i is not None and not with_tangents:
        mesh.normals = _unit_directions(buffer, i, fmt[i])
    elif i is not None:
        normals = _vectors(buffer, i, fmt[i])
        mesh.normals = array("f", [v for n in normals for v in n])
    i = _find_index(fmt, TANGENT)
    if i is not None and with_tangents:
        tangents = _vectors(buffer, i, fmt[i])
        signs = [1.0] * count
        b = _find_index(fmt, BITANGENT)
        if b is not None and normals is not None:
            bits = _raw_vectors(buffer, b, fmt[b])
            for k, ((nx, ny, nz), (tx, ty, tz), (bx, by, bz)) in enumerate(
                    zip(normals, tangents, bits)):
                cx, cy, cz = ny * tz - nz * ty, nz * tx - nx * tz, nx * ty - ny * tx
                if cx * bx + cy * by + cz * bz < 0.0:
                    signs[k] = -1.0
        mesh.tangents = array("f", [v for t, w in zip(tangents, signs) for v in (*t, w)])
    i = _find_index(fmt, TEXCOORD)
    if i is not None:
        a = fmt[i]
        if a.count < 2 or a.storage == U32:
            raise RdmError("unsupported texcoord")
        mesh.uvs = buffer.floats(i, a, 2)
    i = _find_index(fmt, COLOR)
    if i is not None:
        a = fmt[i]
        if a.storage == U32 and a.count == 1:
            mesh.colors = buffer.packed(i)
        elif a.storage == F16 and a.count == 4:
            mesh.colors = bytes(int(round(min(1.0, max(0.0, v)) * 255.0))
                                for v in buffer.floats(i, a, 4))
        else:
            raise RdmError("unsupported color")
    joints, weights = ([buffer.packed(k) for k, a in enumerate(fmt)
                        if a.semantic == semantic and a.storage == U32 and a.count == 1]
                       for semantic in (JOINT, WEIGHT))
    if len(joints) == 1:
        mesh.joints = joints[0]
        mesh.weights = weights[0] if weights else bytes((255, 0, 0, 0)) * count
    elif len(joints) > 1:
        (mesh.joints, mesh.weights), *mesh.more_influences = _influence_sets(joints, weights)
    return mesh


def _piece_data(fmt, raw, count, big):
    """``(second UV set, first colour's three values)``, unrounded; None for
    one the format does not have."""
    buffer = _Buffer(fmt, raw, count, big)
    sets = [k for k, a in enumerate(fmt)
            if a.semantic == TEXCOORD and a.count >= 2 and a.storage != U32]
    uvs = buffer.floats(sets[1], fmt[sets[1]], 2) if len(sets) > 1 else None
    i = _find_index(fmt, COLOR)
    if i is None:
        return uvs, None
    if fmt[i].storage == U32:
        packed = buffer.packed(i)
        return uvs, array("f", [packed[at + k] / 255.0
                                for at in range(0, len(packed), 4) for k in range(3)])
    return uvs, buffer.floats(i, fmt[i], 3)


def _influence_sets(joints, weights):
    """Sixteen influences (1800 portraits, kraken) as (joints, weights) sets
    of four, heaviest first and equal weights in file order, so the first set
    is the four rdm.rs keeps. The game skins with all of them
    (``model_base.fxh``, CFG ``NumBonesPerVertex``); sets no vertex needs are
    left out. *joints*, *weights*: for each attribute four bytes a vertex."""
    slots = [(weight[k::4], joint[k::4]) for joint, weight in zip(joints, weights)
             for k in range(4)]
    ranked = [sorted(((weight, joint) for weight, joint in zip(*[iter(row)] * 2) if weight),
                     key=lambda pair: -pair[0])
              for row in zip(*(numbers for slot in slots for numbers in slot))]
    sets = max(1, (max(map(len, ranked), default=0) + 3) // 4)
    out = []
    for start in range(0, sets * 4, 4):
        joints, weights = bytearray(), bytearray()
        for pairs in ranked:
            four = pairs[start:start + 4]
            four += [(0, 0)] * (4 - len(four))
            joints += bytes(joint for _weight, joint in four)
            weights += bytes(weight for weight, _joint in four)
        out.append((bytes(joints), bytes(weights)))
    return out


def _quat_conj_norm(q):
    x, y, z, w = -q[0], -q[1], -q[2], q[3]
    n = (x * x + y * y + z * z + w * w) ** 0.5 or 1.0
    return (x / n, y / n, z / n, w / n)


def _read_skeleton_part(r, skeleton, skin, index):
    sstart, scount, sstride = r.block(skin)
    if sstride < 4 or index >= scount:
        raise RdmError(f"skeleton {index} of {scount}")
    jstart, jcount, jstride = r.block(r.u32(sstart + index * sstride))
    if jstride < _JOINT_MIN_STRIDE:
        raise RdmError(f"joint stride {jstride}")
    first = len(skeleton)
    if first + jcount >= NO_PARENT:
        raise RdmError("too many joints")
    for j in range(jcount):
        at = jstart + j * jstride
        raw = r.raw_string(r.u32(at))
        parent = r.u32(at + 32)
        if parent == 0xFFFFFFFF:
            parent = NO_PARENT
        else:
            if parent >= j:
                raise RdmError(f"joint {j} has parent {parent}")
            parent += first
        rotation = _quat_conj_norm(r.f32s(at + 16, 4))
        translation = r.f32s(at + 4, 3)
        skeleton.names.append(_text(raw))
        skeleton.hashes.append(fnv1a(raw))
        skeleton.parents.append(parent)
        skeleton.inverse_bind.append((rotation, translation))
    return first
