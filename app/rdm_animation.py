"""Read Anno RDM animation-only files without rdm4.

The animation container stores one or more records (normally one per mesh /
skeleton), each with a track per joint.  Keys carry a parent-relative rotation
and translation plus a time in seconds.  This is the layout used by Anno 117,
1800 and 2070 animation RDMs; the geometry RDM parser is in rdm4 and is not
needed here.

The implementation follows the verified Rust parser in ``anno-editor``
(``formats/src/rdm.rs``, ``Animation::parse``) and the engine's own sampler
``0x142399210`` (binary search, w-negating conjugation, nlerp, normalise).
"""
from __future__ import annotations

import math
import struct
from dataclasses import dataclass, field

MAGIC = b"RDM"
PREAMBLE_LEN = 0x1C
BLOCK_HEAD = 8
ROOT_META_OFFSET = 4
ROOT_SKIN_OFFSET = 12
ROOT_ANIM_OFFSET = 16
ANIM_STRIDE = 48
TRACK_STRIDE = 24
KEY_STRIDE = 32
MESH_SKELETON_OFFSET = 24   # MeshRecord::SKELETON
SKELETON_JOINTS_OFFSET = 0  # SkeletonRecord::JOINTS
JOINT_NAME_OFFSET = 0       # JointRecord::NAME
JOINT_PARENT_OFFSET = 32    # JointRecord::PARENT
NO_PARENT = 0xFFFFFFFF

RDM_KIND_MESH = "mesh"
RDM_KIND_ANIMATION = "animation"
RDM_KIND_MESH_ANIMATION = "mesh+animation"
RDM_KIND_UNKNOWN = "unknown"
RDM_KIND_NOT_RDM = "not-rdm"


class RdmAnimationError(ValueError):
    """The file is not a readable animation RDM."""


def has_skeleton(data):
    """True when a mesh RDM names a readable skeleton.

    Many meshes are rigid (every ship tested: root SKIN pointer 0). Asking
    rdm4 to export a skeleton for those panics with `Option::unwrap()` on a
    `None` value, so the preview checks first.
    """
    names, _parents = skeleton_joints(data)
    return bool(names)


def skeleton_parts(data):
    """``[(joint names, parent indices)]`` of every skeleton part of a mesh RDM.

    Each mesh record names a skeleton record; a mesh with several parts (a
    117 horse's body, tail and mane) carries one skeleton record per part and
    a part's joints are numbered from 0 (anno-editor ``formats/src/rdm.rs``,
    ``Skeleton::read_part`` and the mesh loop that merges the parts). Returns
    ``[]`` for a mesh without a skeleton or an unreadable one.
    """
    parts = []
    if len(data) < PREAMBLE_LEN or not data.startswith(MAGIC):
        return parts
    order_byte = data[3]
    if order_byte not in (0, 1):
        return parts
    order = "<" if order_byte == 1 else ">"
    try:
        if struct.unpack_from(order + "I", data, 4)[0] != 0x14:
            return parts
        reader = _Reader(memoryview(data), order)
        root_ptr = reader.u32(0x10)
        _count, _stride, root = reader.block(root_ptr)
        skin = reader.u32(root + ROOT_SKIN_OFFSET)
        meta = reader.u32(root + ROOT_META_OFFSET)
        if not skin or not meta:
            return parts
        mesh_count, mesh_stride, mesh_start = reader.block(meta)
        skeleton_count, skeleton_stride, skeletons = reader.block(skin)
        seen = set()
        for index in range(mesh_count):
            at = mesh_start + index * mesh_stride
            skeleton = reader.u32(at + MESH_SKELETON_OFFSET)
            if skeleton == NO_PARENT or skeleton in seen or skeleton >= skeleton_count:
                continue
            seen.add(skeleton)
            record = skeletons + skeleton * skeleton_stride
            joints = reader.u32(record + SKELETON_JOINTS_OFFSET)
            joint_count, stride, start = reader.block(joints)
            names, parents = [], []
            for joint in range(joint_count):
                joint_at = start + joint * stride
                names.append(reader.string(reader.u32(joint_at + JOINT_NAME_OFFSET)))
                parents.append(reader.u32(joint_at + JOINT_PARENT_OFFSET))
            parts.append((names, parents))
    except (RdmAnimationError, struct.error, IndexError, ValueError):
        return []
    return parts


def skeleton_joints(data):
    """Joint names and parent indices of a mesh RDM's whole skeleton.

    Every skeleton part is concatenated in mesh-record order, so a clip's
    tracks can be matched against all of a multi-part mesh's joints (a
    three-part 117 horse used to expose only its body part). A joint the
    caller cannot read is left unnamed rather than failing the whole file.
    """
    names, parents = [], []
    for part_names, part_parents in skeleton_parts(data):
        base = len(names)
        names.extend(part_names)
        parents.extend(parent if parent == NO_PARENT else parent + base
                       for parent in part_parents)
    return names, parents


def rdm_kind(data):
    """Classify an RDM container without converting it.

    The root record's META pointer is non-zero only when the file holds mesh
    geometry, and its ANIM pointer is non-zero only when it holds animation
    records.  This mirrors the verified Rust parser in ``anno-editor``
    (``formats/src/rdm.rs``, ``Rdm::parse``), which refuses animation-only
    files with "rdm holds an animation, not a mesh".  rdm4 pairs that refusal
    with a panic, so the preview must know the kind before it converts.

    Returns one of ``mesh``, ``animation``, ``mesh+animation``, ``unknown``
    or ``not-rdm``.
    """
    if len(data) < PREAMBLE_LEN or not data.startswith(MAGIC):
        return RDM_KIND_NOT_RDM
    order_byte = data[3]
    if order_byte not in (0, 1):
        return RDM_KIND_UNKNOWN
    order = "<" if order_byte == 1 else ">"
    if struct.unpack_from(order + "I", data, 4)[0] != 0x14:
        return RDM_KIND_UNKNOWN
    root_ptr = struct.unpack_from(order + "I", data, 0x10)[0]
    if root_ptr < BLOCK_HEAD or root_ptr + ROOT_ANIM_OFFSET + 4 > len(data):
        return RDM_KIND_UNKNOWN
    meta = struct.unpack_from(order + "I", data, root_ptr + ROOT_META_OFFSET)[0]
    anim = struct.unpack_from(order + "I", data, root_ptr + ROOT_ANIM_OFFSET)[0]
    if meta and anim:
        return RDM_KIND_MESH_ANIMATION
    if meta:
        return RDM_KIND_MESH
    if anim:
        return RDM_KIND_ANIMATION
    return RDM_KIND_UNKNOWN


@dataclass
class AnimationTrack:
    name: str
    times: list[float] = field(default_factory=list)
    rotations: list[tuple[float, float, float, float]] = field(default_factory=list)
    translations: list[tuple[float, float, float]] = field(default_factory=list)
    aligned: bool = False       # mixed as they are, on whichever side they lie (clip_resample_117)

    def duration(self):
        return self.times[-1] if self.times else 0.0


@dataclass
class AnimationRecord:
    """One animation record: the tracks that drive one mesh's skeleton.

    A file normally holds one record. A few multi-mesh assets hold several
    (a bear's body plus a per-bone helper record, a scenario marker's pin and
    star, a hot-beam building's four beams). The game binds record 0 to the
    model's first skeleton and picks a later part's record by its mesh name
    (anno-editor ``formats/src/rdm.rs`` ``part_record``); records keep that
    split, while :attr:`RdmAnimation.tracks` is the union a name-keyed viewer
    can bind (see there).
    """
    name: str = ""
    duration: float = 0.0
    sample_rate: int = 0
    tracks: list = field(default_factory=list)


@dataclass
class RdmAnimation:
    duration: float
    sample_rate: int
    tracks: list[AnimationTrack]
    record_name: str = ""
    records: list = field(default_factory=list)

    def record_for(self, mesh_name=""):
        """The record that drives *mesh_name*: the named one, else the first.

        The engine's rule: part 0 takes record 0; a later part takes the
        record named like its mesh, falling back to the first.
        """
        wanted = str(mesh_name or "").strip().lower()
        if wanted:
            for record in self.records:
                if record.name.strip().lower() == wanted:
                    return record
        return self.records[0] if self.records else None

    def sample_track(self, track, seconds):
        """Sample one track as the engine's sampler 0x142399210 does.

        Binary search on key times; translation is linearly interpolated;
        each key quaternion has w negated (the conjugation rdm4 and the
        engine use for a clip frame), hemisphere-fixed, component-wise
        interpolated (nlerp), then normalised.  Returns (rotation xyzw,
        translation).  Before/after the key range the end key is held.
        """
        times = track.times
        keys = track.rotations
        translations = track.translations
        if not times:
            return (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0)
        last = len(times) - 1
        lo, hi = 0, last
        while lo < hi:
            mid = (lo + hi + 1) // 2
            if times[mid] <= seconds:
                lo = mid
            else:
                hi = mid - 1
        if last == 0:
            previous = next_index = 0
        elif seconds <= times[0]:
            previous, next_index = 0, 1
        elif seconds >= times[last]:
            previous, next_index = last - 1, last
        else:
            previous, next_index = lo, lo + 1
        t0, t1 = times[previous], times[next_index]
        span = t1 - t0
        f = 0.0 if span <= 0 else max(0.0, min(1.0, (seconds - t0) / span))
        (px, py, pz) = translations[previous]
        (rx, ry, rz) = translations[next_index]
        translation = (px + (rx - px) * f, py + (ry - py) * f, pz + (rz - pz) * f)
        ax, ay, az, aw = keys[previous]
        bx, by, bz, bw = keys[next_index]
        # Conjugate (x, y, z, -w) as the engine sampler does.
        ax, ay, az, aw = ax, ay, az, -aw
        bx, by, bz, bw = bx, by, bz, -bw
        if not track.aligned and ax * bx + ay * by + az * bz + aw * bw < 0.0:
            bx, by, bz, bw = -bx, -by, -bz, -bw
        qx = ax + (bx - ax) * f
        qy = ay + (by - ay) * f
        qz = az + (bz - az) * f
        qw = aw + (bw - aw) * f
        length = math.sqrt(qx * qx + qy * qy + qz * qz + qw * qw)
        if length <= 0.0:
            return (0.0, 0.0, 0.0, 1.0), translation
        return (qx / length, qy / length, qz / length, qw / length), translation


class _Reader:
    def __init__(self, data, order):
        self.data = data
        self.order = order

    def _slice(self, at, size):
        if at < 0 or at + size > len(self.data):
            raise RdmAnimationError(
                f"read {size} bytes at {at:#x} past end {len(self.data):#x}")
        return self.data[at:at + size]

    def u32(self, at):
        return struct.unpack_from(self.order + "I", self._slice(at, 4))[0]

    def f32(self, at):
        return struct.unpack_from(self.order + "f", self._slice(at, 4))[0]

    def vec3(self, at):
        return struct.unpack_from(self.order + "3f", self._slice(at, 12))

    def vec4(self, at):
        return struct.unpack_from(self.order + "4f", self._slice(at, 16))

    def block(self, payload):
        if payload < BLOCK_HEAD:
            raise RdmAnimationError(f"null or bad block offset {payload:#x}")
        count = self.u32(payload - BLOCK_HEAD)
        stride = self.u32(payload - BLOCK_HEAD + 4)
        size = count * stride
        self._slice(payload, size)
        return count, stride, payload

    def string(self, payload):
        # The engine's string readers skip a null/below-9 pointer and accept
        # a wrapper block whose single word points at the character block.
        if payload < 8:
            return ""
        count, stride, start = self.block(payload)
        if count == 1 and stride != 1:
            count, stride, start = self.block(self.u32(payload))
        if count <= 0 or stride != 1:
            raise RdmAnimationError(f"string stride {stride}")
        raw = bytes(self._slice(start, count))
        try:
            return raw.decode("utf-8").rstrip("\0")
        except UnicodeDecodeError:
            return raw.decode("latin-1").rstrip("\0")


def one_hemisphere(turns):
    """*turns*, each negated where its neighbour's dot product is below 0:
    q and -q are the same turn, but the way between two keys is not
    (sample_track's test)."""
    before, sign = None, 1.0
    for x, y, z, w in turns:
        if before is not None and (before[0] * x + before[1] * y + before[2] * z
                                   + before[3] * w) < 0.0:
            sign = -sign
        before = x, y, z, w
        yield (x, y, z, w) if sign > 0.0 else (-x, -y, -z, -w)


def _quat_conj(q):
    return (-q[0], -q[1], -q[2], q[3])


def _quat_normalize(q):
    length = sum(c * c for c in q) ** 0.5
    if length <= 1e-6:
        return (0.0, 0.0, 0.0, 1.0)
    return tuple(c / length for c in q)


def _track(name, order, keys, stride):
    """The AnimationTrack in the bytes *keys*, one key every *stride*: rotation,
    translation, time. Rotations are kept raw, as the engine's key record holds
    them; the sampler applies the w-negating conjugation."""
    rows = list(struct.iter_unpack(f"{order}8f{stride - KEY_STRIDE}x", keys))
    if not rows:
        return AnimationTrack(name)
    x, y, z, w, across, up, along, times = columns = list(zip(*rows))
    if not math.isfinite(sum(map(sum, columns))) or list(times) != sorted(times):
        _refuse(name, rows)
    return AnimationTrack(name, list(times), list(zip(x, y, z, w)), list(zip(across, up, along)))


def _refuse(name, rows):
    """Say which of the keys *rows* is not one."""
    last = float("-inf")
    for number, row in enumerate(rows):
        if not all(map(math.isfinite, row)):
            raise RdmAnimationError(f"{name}: key {number} is not finite")
        if row[-1] < last:
            raise RdmAnimationError(f"{name}: key {number} at {row[-1]} s goes back")
        last = row[-1]


def parse_animation(data: bytes) -> RdmAnimation:
    """Parse an animation-only RDM; raises RdmAnimationError when invalid."""
    if len(data) < PREAMBLE_LEN or not data.startswith(MAGIC):
        raise RdmAnimationError("not an rdm")
    order_byte = data[3]
    if order_byte not in (0, 1):
        raise RdmAnimationError(f"rdm byte order {order_byte}")
    order = "<" if order_byte == 1 else ">"
    reader = _Reader(memoryview(data), order)
    if reader.u32(4) != 0x14:
        raise RdmAnimationError("bad rdm preamble")
    root_ptr = reader.u32(0x10)
    count, stride, root = reader.block(root_ptr)
    if count != 1 or stride < 20:
        raise RdmAnimationError("bad rdm root record")
    anim_ptr = reader.u32(root + ROOT_ANIM_OFFSET)
    if anim_ptr == 0:
        raise RdmAnimationError("rdm holds no animation")
    rec_count, rec_stride, rec_start = reader.block(anim_ptr)
    if rec_stride < 16:
        raise RdmAnimationError(f"animation record of {rec_stride} bytes")
    duration_ms = 0
    records = []
    for rec in range(rec_count):
        at = rec_start + rec * rec_stride
        record_ms = reader.u32(at + 8)
        duration_ms = max(duration_ms, record_ms)
        sample_rate = reader.u32(at + 12)
        mesh_name = reader.string(reader.u32(at))
        tracks_ptr = reader.u32(at + 4)
        record_tracks = []
        if tracks_ptr:
            track_count, track_stride, track_start = reader.block(tracks_ptr)
            if track_stride < 8:
                raise RdmAnimationError(f"track stride {track_stride}")
            for k in range(track_count):
                tat = track_start + k * track_stride
                name = reader.string(reader.u32(tat))
                keys_ptr = reader.u32(tat + 4)
                if not keys_ptr:
                    continue
                key_count, key_stride, key_start = reader.block(keys_ptr)
                if key_stride < KEY_STRIDE:
                    raise RdmAnimationError(f"key stride {key_stride}")
                keys = reader.data[key_start:key_start + key_count * key_stride]
                record_tracks.append(_track(name, order, keys, key_stride))
        records.append(AnimationRecord(mesh_name, record_ms / 1000.0,
                                       sample_rate, record_tracks))
    first = records[0] if records else AnimationRecord()
    tracks, seen = [], set()
    for record in records:
        for track in record.tracks:
            # The viewer binds a track by joint name, not by skeleton part:
            # record 0 wins a name that several records repeat (a bear's body
            # and its per-bone helper records), while a distinct name from a
            # later record still drives its mesh (a hot-beam building's four
            # beams). The engine instead picks a record per part.
            if track.name in seen:
                continue
            seen.add(track.name)
            tracks.append(track)
    return RdmAnimation(duration_ms / 1000.0, first.sample_rate, tracks,
                        first.name, records)


# A clip "moves nothing" when no bone turns more than this or travels more than
# this from its first key. Measured over every shipped animation clip (see
# docs/shared/engine/game-data-scan.md, still clips): still clips hold their first key exactly.
STILL_TURN_DEGREES = 0.01
STILL_MOVE = 1e-5  # model units (metres): 0.01 mm


def clip_moves(clip: RdmAnimation) -> bool:
    """True when any bone of *clip* turns or travels away from its first key.

    1800 electricity_02's el_idle01 holds all six bones still for 0.333 s; its
    sequence plays but shows nothing. q and -q are the same turn.
    """
    for track in clip.tracks:
        if track.rotations:
            first = track.rotations[0]
            for rotation in track.rotations[1:]:
                dot = min(1.0, abs(sum(a * b for a, b in zip(first, rotation))))
                if math.degrees(2.0 * math.acos(dot)) > STILL_TURN_DEGREES:
                    return True
        if track.translations:
            first = track.translations[0]
            for position in track.translations[1:]:
                if math.dist(first, position) > STILL_MOVE:
                    return True
    return False
