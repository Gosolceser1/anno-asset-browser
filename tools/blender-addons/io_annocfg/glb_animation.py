"""Merge an RDM animation onto an rdm4-exported skinned GLB.

rdm4 can export the skeleton and skin but cannot read Anno 117's
animation-only RDM files.  The animation container itself is simple (see
``rdm_animation``); this module appends its joint tracks to the glTF animation
array so Blender's normal glTF importer creates the armature action.

``pose_unnamed_joints`` then gives the joints the clip does not name the pose
the game gives them. rdm4 leaves them at rest, which glTF multiplies into
every joint below.
"""
from __future__ import annotations

import os
import struct

try:  # Blender add-on package imports these as siblings.
    from .glb_io import BIN_CHUNK, JSON_CHUNK, GlbFormatError, check_header, encode_glb, parse_glb
    from .rdm_animation import RdmAnimationError, parse_animation
except ImportError:
    from glb_io import BIN_CHUNK, JSON_CHUNK, GlbFormatError, check_header, encode_glb, parse_glb
    from rdm_animation import RdmAnimationError, parse_animation

FLOAT = 5126


class GlbAnimationError(ValueError):
    """The GLB cannot receive the animation."""


def read_glb(data):
    """``(doc, BIN payload, chunks)`` of GLB bytes; chunks past the declared length are ignored."""
    if len(data) < 20:
        raise GlbAnimationError("GLB is too short")
    try:
        length = check_header(data, exact_size=False)
    except GlbFormatError:
        raise GlbAnimationError("not a glTF 2.0 binary") from None
    glb = parse_glb(memoryview(data)[:length])
    if glb.doc is None:
        raise GlbAnimationError("GLB has no JSON chunk")
    return glb.doc, glb.binary, glb.chunks


def write_glb(doc, binary, extra_chunks=()):
    return encode_glb(doc, binary, extra_chunks)


def _append_floats(doc, binary, values, kind, count):
    if not values:
        raise GlbAnimationError(f"no {kind} values")
    data = struct.pack("<" + "f" * len(values), *values)
    buffer_views = doc.setdefault("bufferViews", [])
    at = len(binary)
    padding = (4 - at % 4) % 4
    if padding:
        binary.extend(b"\x00" * padding)
        at += padding
    binary.extend(data)
    buffer_views.append({
        "buffer": 0,
        "byteOffset": at,
        "byteLength": len(data),
    })
    accessor = {
        "bufferView": len(buffer_views) - 1,
        "componentType": FLOAT,
        "count": len(values) // count,
        "type": kind,
    }
    doc.setdefault("accessors", []).append(accessor)
    return len(doc["accessors"]) - 1


def _clean_keys(track):
    """Strictly increasing keys; a single key is held for one extra frame.

    glTF requires sampler input times to increase strictly and the output
    count to match the input count, so duplicate/backwards keys are dropped
    (with their values) and a lone key is padded on both sides.
    """
    times, rotations, translations = [], [], []
    for t, r, p in zip(track.times, track.rotations, track.translations):
        if times and t <= times[-1]:
            continue
        times.append(t)
        # rdm4/engine clip frame: stored key quaternion with w negated.
        rotations.append((r[0], r[1], r[2], -r[3]))
        translations.append(p)
    if len(times) == 1:
        times.append(times[0] + 1.0 / 30.0)
        rotations.append(rotations[0])
        translations.append(translations[0])
    return times, rotations, translations


def _append_times(doc, binary, times):
    index = _append_floats(doc, binary, times, "SCALAR", 1)
    doc["accessors"][index]["min"] = [min(times)]
    doc["accessors"][index]["max"] = [max(times)]
    return index


def _joint_parents(doc):
    """``{joint node: its parent node, or None}`` over every skin of ``doc``."""
    nodes = doc.get("nodes") or []
    joints = {joint for skin in doc.get("skins") or [] for joint in skin.get("joints", [])
              if 0 <= joint < len(nodes)}
    parents = dict.fromkeys(sorted(joints))
    for index, node in enumerate(nodes):
        for child in node.get("children") or ():
            if child in parents:
                parents[child] = index
    return parents


def _driven_joints(doc, animation, parents):
    """``{joint node: track}`` by the engine's name map.

    Names match byte for byte and the first of several equal names in one
    skeleton wins (1800 ``0x1423a90e0``); a name repeated in another tree
    drives that one too. ``rdm_skin.SkinRig`` applies the same map.
    """
    tracks = {}
    for track in animation.tracks:
        if track.name and track.times:
            tracks.setdefault(track.name, track)
    driven, taken = {}, set()
    for joint in parents:
        root = joint
        while parents.get(root) in parents:
            root = parents[root]
        key = (root, doc["nodes"][joint].get("name"))
        if key not in taken and key[1] in tracks:
            driven[joint] = tracks[key[1]]
        taken.add(key)
    return driven


def add_animation(doc, binary, animation, name="AnnoAnimation"):
    """Append ``animation``'s joint tracks to ``doc``; returns ``doc``."""
    if not doc.get("skins"):
        raise GlbAnimationError("static GLB has no skin/armature")
    parents = _joint_parents(doc)
    if not any(doc["nodes"][joint].get("name") for joint in parents):
        raise GlbAnimationError("skin has no named joints")

    samplers = []
    channels = []
    matched = 0
    for node, track in _driven_joints(doc, animation, parents).items():
        times, rotations, translations = _clean_keys(track)
        if not times:
            continue
        input_accessor = _append_times(doc, binary, times)
        rotation_values = [c for q in rotations for c in q]
        output_rot = _append_floats(doc, binary, rotation_values, "VEC4", 4)
        samplers.append({"input": input_accessor, "output": output_rot,
                         "interpolation": "LINEAR"})
        channels.append({"sampler": len(samplers) - 1,
                         "target": {"node": node, "path": "rotation"}})
        translation_values = [c for p in translations for c in p]
        output_pos = _append_floats(doc, binary, translation_values, "VEC3", 3)
        samplers.append({"input": input_accessor, "output": output_pos,
                         "interpolation": "LINEAR"})
        channels.append({"sampler": len(samplers) - 1,
                         "target": {"node": node, "path": "translation"}})
        matched += 1
    if not matched:
        raise GlbAnimationError("no animation track matched a skin joint")
    doc.setdefault("animations", []).append({
        "name": name, "channels": channels, "samplers": samplers,
    })
    return doc


def _rotate(q, v):
    """Vector ``v`` turned by the unit quaternion ``q`` (x, y, z, w)."""
    x, y, z, w = q
    tx = 2.0 * (y * v[2] - z * v[1])
    ty = 2.0 * (z * v[0] - x * v[2])
    tz = 2.0 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + y * tz - z * ty,
            v[1] + w * ty + z * tx - x * tz,
            v[2] + w * tz + x * ty - y * tx)


def _quat_mul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz)


def _bind_poses(nodes, parents):
    """``{joint: (rotation, translation)}`` relative to its skeleton's container."""
    poses = {}

    def pose(joint):
        if joint not in poses:
            node = nodes[joint]
            if "matrix" in node or "scale" in node:
                raise GlbAnimationError(f"joint {node.get('name')!r} is not a rigid transform")
            rotation = tuple(node.get("rotation") or (0.0, 0.0, 0.0, 1.0))
            translation = tuple(node.get("translation") or (0.0, 0.0, 0.0))
            if parents[joint] in parents:
                above_rotation, above_translation = pose(parents[joint])
                moved = _rotate(above_rotation, translation)
                translation = tuple(a + b for a, b in zip(above_translation, moved))
                rotation = _quat_mul(above_rotation, rotation)
            poses[joint] = (rotation, translation)
        return poses[joint]

    for joint in parents:
        pose(joint)
    return poses


def _detach_undriven(doc, parents, driven):
    """Make every undriven joint, and every child of one, a skeleton root."""
    nodes = doc["nodes"]
    poses = _bind_poses(nodes, parents)
    loose = [joint for joint in parents
             if parents[joint] in parents
             and (joint not in driven or parents[joint] not in driven)]
    containers = {}
    for joint in loose:
        container = parents[joint]
        while container in parents:
            container = parents[container]
        containers[joint] = container
    for joint in loose:
        above = nodes[parents[joint]]
        above["children"] = [child for child in above["children"] if child != joint]
        if not above["children"]:
            del above["children"]
        container = containers[joint]
        if container is None:
            doc["scenes"][doc.get("scene", 0)].setdefault("nodes", []).append(joint)
        else:
            nodes[container].setdefault("children", []).append(joint)
        rotation, translation = poses[joint]
        nodes[joint]["rotation"] = list(rotation)
        nodes[joint]["translation"] = list(translation)
    for skin in doc["skins"]:
        skin.pop("skeleton", None)  # optional; may name a joint that is no longer the root


def _hold_at_identity(doc, binary, clip, joints, duration):
    """Key ``joints`` with no rotation and no translation over the whole clip."""
    end = duration if duration > 0.0 else 1.0 / 30.0
    times = _append_times(doc, binary, [0.0, end])
    for path, kind, value in (("rotation", "VEC4", [0.0, 0.0, 0.0, 1.0]),
                              ("translation", "VEC3", [0.0, 0.0, 0.0])):
        output = _append_floats(doc, binary, value * 2, kind, len(value))
        clip["samplers"].append({"input": times, "output": output, "interpolation": "LINEAR"})
        sampler = len(clip["samplers"]) - 1
        clip["channels"].extend({"sampler": sampler, "target": {"node": joint, "path": path}}
                                for joint in joints)


def pose_unnamed_joints(doc, binary, animation, live_pose):
    """Pose the joints ``animation`` does not name as the game does.

    ``doc`` holds the skinned model with this one clip already merged (by rdm4
    or ``add_animation``). The two paths, decoded from Anno1800.exe, are
    described in ``docs/shared/engine/game-data-scan.md`` "Skeleton root renamed by the clip":

    - live: the joint has identity for its local pose, so it gets a constant
      identity track;
    - baked: the joint's vertices stay at bind and its children are posed as
      roots, so both leave their parent. The hierarchy then is the one the
      game multiplies through; no key is resampled.

    A clip that names no joint is not played: its animation is removed.
    Returns the number of joints the clip does not drive.
    """
    parents = _joint_parents(doc)
    driven = _driven_joints(doc, animation, parents)
    undriven = [joint for joint in parents if joint not in driven]
    if not driven:
        doc.pop("animations", None)
        return len(undriven)
    for clip in doc.get("animations") or ():
        clip["channels"] = [channel for channel in clip.get("channels", ())
                            if channel["target"].get("node") not in undriven]
    if undriven and live_pose:
        for clip in doc.get("animations") or ():
            _hold_at_identity(doc, binary, clip, undriven, animation.duration)
    elif undriven:
        _detach_undriven(doc, parents, driven)
    return len(undriven)


def animated_glb(static_glb, animation_rdm, name="AnnoAnimation"):
    """Return GLB bytes with the animation merged into a skinned static GLB."""
    try:
        animation = parse_animation(animation_rdm)
    except RdmAnimationError:
        raise
    doc, binary, chunks = read_glb(static_glb)
    extra = [(kind, payload) for kind, payload in chunks
             if kind not in (JSON_CHUNK, BIN_CHUNK)]
    binary = bytearray(binary)
    add_animation(doc, binary, animation, name=name)
    _set_buffer_length(doc, binary)
    return write_glb(doc, binary, extra), animation


def _set_buffer_length(doc, binary):
    buffers = doc.get("buffers") or [{}]
    buffers[0] = dict(buffers[0], byteLength=len(binary))
    doc["buffers"] = buffers


def pose_unnamed_joints_file(animated_path, animation_rdm_path, live_pose):
    """Apply ``pose_unnamed_joints`` to an animated GLB on disk; returns its count."""
    with open(animation_rdm_path, "rb") as fh:
        animation = parse_animation(fh.read())
    with open(animated_path, "rb") as fh:
        doc, binary, chunks = read_glb(fh.read())
    binary = bytearray(binary)
    count = pose_unnamed_joints(doc, binary, animation, live_pose)
    if count:
        extra = [(kind, payload) for kind, payload in chunks
                 if kind not in (JSON_CHUNK, BIN_CHUNK)]
        _set_buffer_length(doc, binary)
        with open(animated_path, "wb") as fh:
            fh.write(write_glb(doc, binary, extra))
    return count


def animated_glb_file(model_glb, animation_rdm_path, output_path,
                      name="AnnoAnimation"):
    with open(model_glb, "rb") as fh:
        static = fh.read()
    with open(animation_rdm_path, "rb") as fh:
        anim = fh.read()
    data, animation = animated_glb(static, anim, name=name)
    os.makedirs(os.path.dirname(os.path.abspath(output_path)), exist_ok=True)
    with open(output_path, "wb") as fh:
        fh.write(data)
    return output_path, animation
