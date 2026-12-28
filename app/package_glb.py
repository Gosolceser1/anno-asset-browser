"""Placement math and GLB merging for CFG packages.

Pure helpers moved out of ``AssetBrowser``: they read CFG text blocks and GLB
files, and hold no Tk or browser state, so the package builder, the preview and
the tests can call them directly.
"""
from __future__ import annotations

import functools
import json
import math
import posixpath
import re
from array import array
from dataclasses import dataclass, field

import glb_io
import cfg_text
import feedback_timeline
import glb_pieces
import shared_parts
import shader_sources
import state_clock
import live_ground
import material_colour
import model_places
import model_random
import night_people
import object_links_117
import prop_colors_1800
import terrain_adapt
import transform_steps
import unit_scale

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics, mirrors anno_asset_browser
    debug_tools = None


def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


def _hashable(value):
    """Freeze dicts/lists inside a cache key (1800 parachute props carry
    material overrides as dicts, which crashed the package build)."""
    try:
        hash(value)
        return value        # nothing to freeze inside; the overrides of a part are long
    except TypeError:
        pass
    if isinstance(value, dict):
        return tuple(sorted((str(k), _hashable(v)) for k, v in value.items()))
    if isinstance(value, (list, tuple, set)):
        return tuple(_hashable(v) for v in value)
    return value


def instance_key(rdm_path, owner_cfg, diffs, material_overrides):
    """One package part's conversion key. Every lookup must build it the same
    way: a second unfrozen copy crashed 1800 firework_platform_01 (dict
    material overrides) after _hashable had fixed only the first."""
    return (rdm_path.lower(), owner_cfg.lower(), _hashable(tuple(diffs or ())),
            _hashable(material_overrides or ()))


def apply_anno_1800_mesh_mirror(doc):
    """Apply the Anno 1800 RDM-import X mirror as a scene-root transform."""
    nodes = doc.setdefault("nodes", [])
    if any((node.get("extras") or {}).get("annoRdaMirrorX")
           for node in nodes):
        return False
    scenes = doc.get("scenes")
    if not scenes:
        children = {
            child
            for node in nodes
            for child in node.get("children", ())
        }
        roots = [index for index in range(len(nodes)) if index not in children]
        if not roots:
            return False
        scenes = [{"nodes": roots}]
        doc["scenes"] = scenes
        doc["scene"] = 0
    scene_index = doc.get("scene", 0)
    if not isinstance(scene_index, int) or not 0 <= scene_index < len(scenes):
        return False
    scene = scenes[scene_index]
    roots = list(scene.get("nodes", ()))
    if not roots:
        return False
    mirror_index = len(nodes)
    nodes.append({
        "name": "Anno1800MirrorX",
        "scale": [-1.0, 1.0, 1.0],
        "children": roots,
        "extras": {"annoRdaMirrorX": True},
    })
    scene["nodes"] = [mirror_index]
    return True


def uses_anno_1800_mesh_mirror(game):
    """Anno's engine mirrors meshes along X (the io_annocfg convention).

    Verified with readable text: 1800 entrance_03 ("WELCOME") and 117
    misc/charles/c_sign_01 ("Carolus'") both read backwards unmirrored.
    """
    return str(game or "").strip() in ("1800", "117")


# Placement blocks whose parsed values are kept (a crowd shares a few files).
_KEPT_BLOCKS = 4096
_AXIS_SCALE = re.compile(r"<(NonUniformScale\.[xyz])>[^<]*</\1>", re.I)


def mul_mat4(a, b):
    rows = tuple(zip(a[:4], a[4:8], a[8:12], a[12:16]))
    # sum() of floats carries its rounding along (Python 3.12), a plain + does not.
    return [sum((p * x, q * y, r * z, s * w))
            for x, y, z, w in (b[:4], b[4:8], b[8:12], b[12:16]) for p, q, r, s in rows]


@dataclass(frozen=True)
class BoneLink:
    """A BONELINK_TRANSFORM: the host model and the joint it hangs on.

    Anno 117 names the joint by ``BoneHash`` (FNV-1a of its name); Anno 1800
    names it by ``BoneID`` (index into the host's skeleton, ``SkeletonID``
    selects the skeleton record, 0 in every shipped link).
    """
    model: int
    hash: int | None = None
    bone: int | None = None
    skeleton: int = 0


def entry_rig(block, raised=None):
    """``(bone link, motion)`` from an entry's own <Transformer>.

    The link is a :class:`BoneLink` from a BONELINK_TRANSFORM: the entry hangs
    on a joint of the CFG's model (a sword in a rider's hand, a 1800 crane
    platform on the crane's hook, a flag on a flagpole bone), while its own
    Conditions let it (transform_steps). A BONELINK
    without a usable joint field carries conditions only. The motion is an
    ANIMATION_TRANSFORM that turns or bobs (anno-editor ``rig``); one whose
    vectors are all zero (the units' exporter default) is None, and so is one
    whose ``Conditions`` the object's state (*raised*: the bits the playing
    sequence raises) does not meet: the engine runs it only when ``Conditions``
    is 0 or shares a bit with that state (gate ``sub_141cca420``,
    ANNO1800-ANIMATION-MAP.md 2b). The airship's player logo
    wobbles under 128, which its flight does not raise; object_movers turn one
    way under 64 and another under 128. *raised* None (no sequence plays in the
    entry's CFG, as for a child wheel that its parent drives) keeps every
    motion, like VISIBILITY_TRANSFORM.
    """
    link_config = transform_steps.bone_link(block, raised)
    link = (BoneLink(*transform_steps.bone_fields(link_config))
            if link_config is not None else None)
    running = [motion for conditions, motion, _step in entry_motions(block)
               if not conditions or raised is None or raised & conditions]
    return link, running[-1] if running else None


def entry_motions(block):
    """``[(Conditions, motion, number of its step)]`` of an entry's
    ANIMATION_TRANSFORMs, in file order, without the ones that never move it."""
    found_motions = []
    for step, config in enumerate(cfg_text.transform_configs(block)):
        if transform_steps.kind_of(config) != "ANIMATION_TRANSFORM":
            continue

        def num(tag, default=0.0, config=config):
            try:
                return float(cfg_text.cfg_field(config, tag))
            except (TypeError, ValueError):
                return default

        runs = num("Runs", 1.0)     # in each frame (object_links_117)
        found = {
            "offset": tuple(num(f"PositionOffset.{a}") for a in "xyz"),
            "offset_speed": num("PositionSpeed") * runs,
            "offset_turns": bool(re.search(r"<PositionRotate>\s*1\s*<", config)),
            "rotation": tuple(num(f"Rotation.{a}") for a in "xyz"),
            "rotation_speed": num("RotationSpeed") * runs,
            "oscillation": num("Oscillation"),
            # Reader 0x14f9141c0 (1800) / 0x14a477830 (117): spring and
            # alignment run even when Rotation.x/y/z are zero.
            "spring_enabled": bool(num("SpringEnabled")),
            "spring_min": num("SpringMin"),
            "spring_max": num("SpringMax"),
            "spring_offset": num("SpringOffset"),
            "alignment": int(num("Alignment")),
        }
        if (any(found["offset"]) or any(found["rotation"])
                or found["spring_enabled"] or found["alignment"]):
            found_motions.append((transform_steps.conditions_of(config), found, step))
    return found_motions


def motion_links(block, world, sequence, raised=None, measure=None):
    """The rig links of the steps that move an entry placed at *world*: a
    ``{"kind": "motion"}`` per ANIMATION_TRANSFORM, under the bits *sequence*
    raises, and a ``{"kind": "size"}`` per DISTANCESCALE_TRANSFORM (*measure*:
    unit_scale.Table.measure of the whole object, None: they do not count).
    *raised*: the bits *world* was placed under.

    Both games run the steps in file order (transform_steps), so a link's own
    ``world`` is the place reached before the ORIENTATIONs behind its step: what
    turns first and is shifted afterwards circles the point it was at.

    A step whose Conditions fail keeps the angle it has reached and still
    applies it; only its spring and alignment stop (Anno1800.exe 0x141c8c110,
    0x141c8c46f; Anno117.exe 0x14a304f27, 0x142317576). ``gate`` says when that
    is. Without a sequence (None) nothing says which of several conditional
    steps runs: the last one does, beside those that always run.
    """
    found = entry_motions(block)
    if sequence is None:
        waiting = [entry for entry in found if entry[0]]
        found = [(0, *entry[1:]) for entry in found if not entry[0] or entry is waiting[-1]]
    links = size_links(block, world, raised, measure)
    toggled = state_clock.toggled_bits(sequence) if sequence else 0
    for conditions, motion, step in found:
        behind = transform_steps.orientations_behind(block, step, raised)
        link = {"kind": "motion", "motion": motion,
                "world": _placed_before(world, behind) if behind else world}
        if conditions and conditions & toggled:
            link["gate"] = {"clock": state_clock.record(sequence), "need": conditions}
        elif conditions and not conditions & sequence["conditions"]:
            if not motion["offset"][1]:
                continue
            # Never runs, yet a bob starts at the top of its Y swing and stays there.
            link["gate"] = {"clock": state_clock.record(sequence), "need": conditions}
        links.append((step, link))
    return [link for _step, link in sorted(links, key=lambda entry: entry[0])]


def size_links(block, world, raised, measure):
    """``[(step, link)]`` of the DISTANCESCALE_TRANSFORMs of an entry: what each
    makes larger is the entry with the ORIENTATIONs behind it. A step whose
    Conditions fail does nothing (117 0x14232b190, 1800 0x141ca0770); no shipped
    one has any, so nothing asks again while a sequence plays."""
    if measure is None:
        return []
    links = []
    for step, config in enumerate(cfg_text.transform_configs(block)):
        if transform_steps.kind_of(config) != unit_scale.STEP or not transform_steps.runs(
                config, transform_steps.drawn_state(block, raised)):
            continue
        rule = unit_scale.rule_of(config)
        if rule is None:
            continue
        behind = transform_steps.orientations_behind(block, step, raised)
        links.append((step, {"kind": "size", "size": {**measure, "rule": list(rule)},
                             "world": _placed_before(world, behind) if behind else world}))
    return links


def _placed_before(world, behind):
    """Where an entry at *world* stood before the ORIENTATIONs *behind*."""
    from rdm_skin import mat_inverse
    return mul_mat4(world, mat_inverse(place_configs(IDENTITY, behind)))


def orientation_configs(block, raised=None):
    """The ORIENTATION_TRANSFORM configs that place an entry whose object has
    the condition bits *raised* up (transform_steps.orientations).

    A Transformer also holds ANIMATION_TRANSFORMs (their Rotation is a
    spin axis, not a placement) and a model block holds <Animations>
    (their Scale is a clip speed): reading the first <Rotation.x> or
    <Scale> of the whole block tilted wheels and plants by their spin.
    Blocks without a Transformer (props, decals, instancing) keep the flat
    read, minus their <Animations> (see _without_animation_clips).
    """
    configs = _orientation_configs(block, raised)
    return None if configs is None else list(configs)


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def _orientation_configs(block, raised):
    """orientation_configs as a tuple, shared by every caller."""
    if not re.search(r"<Transformer>.*?</Transformer>", block, re.S | re.I):
        return None
    return tuple(transform_steps.orientations(block, raised))


def prop_container_frame(header, raised=None):
    """The frame an Anno 1800 PROPCONTAINER's own <Transformer> gives its PROPs,
    or None when it has no orientation.

    Anno1800.exe runs the container's Transformer list like any other entry's
    (transform_steps; ZBJ::vfunc11 0x141cbcd20) and composes each PROP's own
    TRS inside it (sub_141cbbcf0). The bone pose itself comes from the
    container's bone link (framed).
    """
    return orient_matrix(header, raised) if orientation_configs(header or "", raised) else None


def _without_animation_clips(block: str) -> str:
    """*block* minus its <Animations>: an ANIMATION's <Scale> is a clip speed.

    The engine divides clip time by it (docs:
    ANNO1800-ANIMATION-SELECTION.md). A MODEL without a Transformer read it as
    its size: 1800 heavy_04's cannons (clip Scale 8) stood 8x too big, far off
    the building. Outside <Animations> such blocks hold no placement tag in
    shipped 1800 or 117 data (docs/shared/engine/game-data-scan.md).
    """
    stripped = re.sub(r"<Animations>.*?</Animations>", "", block, flags=re.S | re.I)
    if stripped == block or re.search(r"<Scale>", stripped, re.I):
        return stripped
    clip_scale = re.search(r"<Scale>\s*([^<\s]+)", block, re.I)
    if clip_scale:
        _dbg("package", "animation clip Scale ignored as placement",
             clip_scale=clip_scale.group(1))
    return stripped


def _quat_mul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz)


def _composed_components(configs):
    """Components of several ORIENTATION_TRANSFORMs composed outer-first.

    Matches orient_matrix, verified on the game's own baked shared/ meshes
    (docs/shared/engine/game-data-scan.md section 6): only outer-first puts every child
    vertex on the bake. Position comes from the composed matrix; rotation and
    scale compose like anno-editor's Transform::then.
    """
    parts = [orient_components(config) for config in configs]
    matrix = place_configs(IDENTITY, configs)
    rotation = parts[0]["rotation"]
    for part in parts[1:]:
        rotation = _quat_mul(rotation, part["rotation"])

    def product(key):
        values = [1.0, 1.0, 1.0]
        for part in parts:
            values = [v * s for v, s in zip(values, part[key])]
        return tuple(values)

    uniform = 1.0
    for part in parts:
        uniform *= part["uniform_scale"]
    return {
        "position": (matrix[12], matrix[13], matrix[14]),
        "rotation": rotation,
        "rotation_source": rotation,
        "uniform_scale": uniform,
        "scale_components": product("scale_components"),
        "nonuniform_scale": product("nonuniform_scale"),
        "scale": product("scale"),
        "explicit_position": any(part["explicit_position"] for part in parts),
        "explicit_rotation": any(part["explicit_rotation"] for part in parts),
        "explicit_scale": any(part["explicit_scale"] for part in parts),
        "stacked_orientations": len(parts),
    }


def orient_components(block, raised=None):
    """Position, rotation and scale of an entry's own placement while the
    condition bits *raised* are up (None: no sequence plays)."""
    return dict(_orient_components(block, raised, shader_sources.current_game()))


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def _orient_components(block, raised, _game):
    """orient_components, shared by every caller: never hand it out uncopied.
    *_game* only keeps the two games' answers apart."""
    configs = orientation_configs(block, raised)
    if configs is not None and len(configs) > 1:
        return _composed_components(configs)
    if configs is not None:
        block = configs[0] if configs else ""
    else:
        block = _without_animation_clips(block)

    def _num(pattern, default):
        m = re.search(pattern, block, re.I)
        if not m:
            return default
        try:
            return float(m.group(1))
        except ValueError:
            return default

    tx = _num(r"<Position\.x>\s*([^<\s]+)\s*</Position\.x>", 0.0)
    ty = _num(r"<Position\.y>\s*([^<\s]+)\s*</Position\.y>", 0.0)
    tz = _num(r"<Position\.z>\s*([^<\s]+)\s*</Position\.z>", 0.0)
    qx = _num(r"<Rotation\.x>\s*([^<\s]+)\s*</Rotation\.x>", 0.0)
    qy = _num(r"<Rotation\.y>\s*([^<\s]+)\s*</Rotation\.y>", 0.0)
    qz = _num(r"<Rotation\.z>\s*([^<\s]+)\s*</Rotation\.z>", 0.0)
    qw = _num(r"<Rotation\.w>\s*([^<\s]+)\s*</Rotation\.w>", 1.0)
    source_rotation = (qx, qy, qz, qw)
    norm = math.sqrt(qx * qx + qy * qy + qz * qz + qw * qw)
    if norm > 1e-8:
        qx, qy, qz, qw = qx / norm, qy / norm, qz / norm, qw / norm
    else:
        qx, qy, qz, qw = 0.0, 0.0, 0.0, 1.0
    uniform_scale = _num(r"<Scale>\s*([^<\s]+)\s*</Scale>", 1.0)
    has_axis_scale = bool(re.search(r"<Scale\.[xyz]>", block, re.I))
    axis_scale = tuple(
        _num(
            rf"<Scale\.{axis}>\s*([^<\s]+)\s*</Scale\.{axis}>",
            uniform_scale)
        for axis in "xyz"
    )
    nonuniform_scale = (
        _num(r"<NonUniformScale\.x>\s*([^<\s]+)\s*</NonUniformScale\.x>", 1.0),
        _num(r"<NonUniformScale\.y>\s*([^<\s]+)\s*</NonUniformScale\.y>", 1.0),
        _num(r"<NonUniformScale\.z>\s*([^<\s]+)\s*</NonUniformScale\.z>", 1.0),
    )
    scale_base = axis_scale if has_axis_scale else (
        uniform_scale, uniform_scale, uniform_scale)
    sx, sy, sz = (
        base * multiplier
        for base, multiplier in zip(scale_base, nonuniform_scale))
    return {
        "position": (tx, ty, tz),
        "rotation": (qx, qy, qz, qw),
        "rotation_source": source_rotation,
        "uniform_scale": uniform_scale,
        "scale_components": scale_base,
        "nonuniform_scale": nonuniform_scale,
        "scale": (sx, sy, sz),
        "explicit_position": bool(re.search(r"<Position\.[xyz]>", block, re.I)),
        "explicit_rotation": bool(re.search(r"<Rotation\.[xyzw]>", block, re.I)),
        "explicit_scale": bool(re.search(
            r"<Scale(?:\.[xyz])?>|<NonUniformScale\.[xyz]>", block, re.I)),
    }


def orient_matrix(block, raised=None):
    """An entry's own placement while the condition bits *raised* are up."""
    return list(_orient_matrix(block, raised, shader_sources.current_game()))


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def _orient_matrix(block, raised, _game):
    """orient_matrix, shared by every caller; *_game* as in _orient_components."""
    configs = orientation_configs(block, raised)
    if configs and len(configs) > 1:
        # Several ORIENTATION_TRANSFORMs compose outer-first (358 stacks in
        # 117, 59 in 1800); the game's baked shared/ meshes confirm the order.
        return place_configs(IDENTITY, configs)
    components = orient_components(block, raised)
    tx, ty, tz = components["position"]
    qx, qy, qz, qw = components["rotation"]
    sx, sy, sz = components["scale"]
    xx, yy, zz = qx * qx, qy * qy, qz * qz
    xy, xz, yz = qx * qy, qx * qz, qy * qz
    wx, wy, wz = qw * qx, qw * qy, qw * qz
    return [
        (1 - 2 * (yy + zz)) * sx, (2 * (xy + wz)) * sx, (2 * (xz - wy)) * sx, 0.0,
        (2 * (xy - wz)) * sy, (1 - 2 * (xx + zz)) * sy, (2 * (yz + wx)) * sy, 0.0,
        (2 * (xz + wy)) * sz, (2 * (yz - wx)) * sz, (1 - 2 * (xx + yy)) * sz, 0.0,
        tx, ty, tz, 1.0,
    ]


def place(parent, block, raised=None):
    """The world matrix of an entry whose CFG stands at *parent*."""
    return place_configs(parent, placing_configs(block, raised))


def placing_configs(block, raised=None):
    """The steps ``place`` runs for *block*; a block without a Transformer is one."""
    configs = orientation_configs(block, raised)
    return [block] if configs is None else configs


def place_configs(parent, configs):
    """*parent* after the ORIENTATION steps *configs*, in file order."""
    world, game = list(parent), shader_sources.current_game()
    for config in configs:
        own = _orient_matrix(config, None, game)
        world = (transform_steps.compose(world, own[12:15], own[:12])
                 or mul_mat4(world, own))
    return world


def uneven_ground(parent, block, raised, world, terrain):
    """``(world, follows)`` after Anno 1800's UNEVENTERRAIN_TRANSFORM: that step
    sets the height to the ground's, the steps behind it add to it. Its two ways
    of asking for the height (0x141cca700) agree on flat ground. On a slot the
    file's own height stands for that ground (terrain_adapt)."""
    step = transform_steps.before_ground(block, transform_steps.uneven_height, raised)
    if step is not None and terrain.slot:
        placed = list(world)
        if not terrain.carried:         # else the FILE above it has been moved already
            placed[13] += terrain.height
        return placed, True
    return _set_down(parent, world, terrain.height, step)


def linked_ground(parent, block, raised, world, terrain):
    """``(world, follows)`` of an Anno 117 entry attached to one that stands on
    the ground (object_links_117): the link sets it to that one's height."""
    return _set_down(parent, world, terrain.height + terrain.lift,
                     transform_steps.before_ground(
                         block, object_links_117.ground_height, raised))


def _set_down(parent, world, ground, step):
    """*world* with its height counted from *ground* at *step*
    (transform_steps.before_ground); the steps behind it add to it."""
    if step is None:
        return world, False
    before, height = step
    placed = list(world)
    placed[13] = ground + height + world[13] - place_configs(parent, before)[13]
    return placed, True


def own_height(block, raised):
    """The Y of an entry's own Transformer, of one that hangs on a joint 0."""
    if shader_sources.current_game() == object_links_117.GAME:
        return measured_height(block)
    if transform_steps.bone_link(block, raised) is not None:
        return 0.0
    return orient_components(block, raised)["position"][1]


@functools.lru_cache(maxsize=_KEPT_BLOCKS)
def measured_height(block):
    """own_height as Anno 117 works it out when it reads the file (0x1423257a0):
    from every ORIENTATION, whatever its Conditions, by its plain Scale alone. A
    joint or a link anywhere among the steps makes it 0."""
    configs = cfg_text.transform_configs(block)
    kinds = [transform_steps.kind_of(config) for config in configs]
    if not {transform_steps.BONELINK, object_links_117.LINK,
            object_links_117.FOLLOWED}.isdisjoint(kinds):
        return 0.0
    return place_configs(IDENTITY, [
        _AXIS_SCALE.sub("", config) for config, kind in zip(configs, kinds)
        if kind == transform_steps.ORIENTATION])[13]


def stood(parent, block, owner, raised, terrain, game=None):
    """``(world, follows)``: ``place`` for an entry of type *owner* on *terrain*
    (terrain_adapt.Terrain), and whether the ground decides its height. An entry
    hung on a joint is left as placed: the engines adapt the bone pose each
    frame, which a still placement does not hold."""
    world = place(parent, block, raised)
    if transform_steps.bone_link(block, raised) is not None:
        return world, False
    game = str(game or shader_sources.current_game())
    uneven = False
    if game == "1800":
        world, uneven = uneven_ground(parent, block, raised, world, terrain)
    elif game == object_links_117.GAME:
        world, uneven = linked_ground(parent, block, raised, world, terrain)
    world, follows = terrain_adapt.stand(block, owner, game, world, parent,
                                         own_height(block, raised), terrain)
    return world, follows or uneven


def ground_below(block, raised, terrain, follows):
    """*terrain* as the child of the FILE entry *block* meets it; *follows*:
    what ``stood`` said of the entry."""
    return terrain.below(block, own_height(block, raised), follows)


def stood_prop(parent, header, block, raised, terrain):
    """``(world, follows)`` of the Anno 1800 PROP *block* in the PROPCONTAINER
    whose head is *header*, placed in the container's frame *parent*. Props hung
    on a joint are left as placed (see stood)."""
    world = place(parent, block, raised)
    if transform_steps.bone_link(header, raised) is not None:
        return world, False
    return terrain_adapt.stand_prop(block, shader_sources.current_game(), world,
                                    own_height(block, raised), terrain)


def decal_type(block):
    """A DECAL's <Type> in lower case; a missing one is Terrain."""
    match = re.search(r"<Type>\s*([^<]*?)\s*</Type>", block, re.I)
    return match.group(1).lower() if match else "terrain"


def decal_on_terrain(block):
    """True for a DECAL that lies on the terrain (Vehicle and Projected decals
    stay with their object)."""
    return decal_type(block) in ("terrain", "terrain-baked")


def _decal_extent(block, axis, default=1.0):
    match = re.search(
        rf"<Extents\.{axis}>\s*([^<\s]+)\s*</Extents\.{axis}>", block, re.I)
    try:
        return abs(float(match.group(1))) if match else default
    except ValueError:
        return default


def decal_aspect(block):
    """The decal mesh's Aspect vertex value: size.x / size.z.

    Written at vertex +0x34 by the mesh builder (Anno1800.exe 0x141e6a490).
    """
    size_x, size_z = _decal_extent(block, "x"), _decal_extent(block, "z")
    return size_x / size_z if size_x > 0.0 and size_z > 0.0 else 1.0


def decal_matrix(block, raised=None):
    """Decal placement uses Extents for its plane scale, not Scale."""
    components = orient_components(block, raised)

    tx, ty, tz = components["position"]
    if ty and decal_on_terrain(block):
        # Terrain decals are projected onto the terrain: 870 of 901 shipped
        # 1800 terrain decals sit at y=0. The few raised ones (airship landing
        # platform +3.12, powerplant +2.80) floated as sheets above the ground.
        _dbg("package", "terrain decal laid on the ground", raised_by=round(ty, 4))
        ty = 0.0
    qx, qy, qz, qw = components["rotation"]
    sx, sy, sz = (_decal_extent(block, axis) for axis in "xyz")
    xx, yy, zz = qx * qx, qy * qy, qz * qz
    xy, xz, yz = qx * qy, qx * qz, qy * qz
    wx, wy, wz = qw * qx, qw * qy, qw * qz
    return [
        (1 - 2 * (yy + zz)) * sx, (2 * (xy + wz)) * sx, (2 * (xz - wy)) * sx, 0.0,
        (2 * (xy - wz)) * sy, (1 - 2 * (xx + zz)) * sy, (2 * (yz + wx)) * sy, 0.0,
        (2 * (xz + wy)) * sz, (2 * (yz - wx)) * sz, (1 - 2 * (xx + yy)) * sz, 0.0,
        tx, ty, tz, 1.0,
    ]


def decal_spec(cfg_path, block, schema=None, game="", install_root=None):
    """Material/texture description for a terrain DECAL plane."""
    def number(pattern, default=1.0):
        match = re.search(pattern, block, re.I)
        try:
            return float(match.group(1)) if match else default
        except (AttributeError, ValueError):
            return default

    diffuse = ""
    for pattern in (
            r"<cModelDiffTex>\s*([^<]+?)\s*</cModelDiffTex>",
            r"<cModelDiffuseTex>\s*([^<]+?)\s*</cModelDiffuseTex>",
            r"<cDiffuseTex>\s*([^<]+?)\s*</cDiffuseTex>",
            r"<DiffuseTex>\s*([^<]+?)\s*</DiffuseTex>"):
        match = re.search(pattern, block, re.I)
        if match:
            diffuse = match.group(1).strip()
            break
    color = material_colour.linear(game, (
        number(r"<cDiffuseColor\.r>\s*([^<]+)", 1.0),
        number(r"<cDiffuseColor\.g>\s*([^<]+)", 1.0),
        number(r"<cDiffuseColor\.b>\s*([^<]+)", 1.0),
    ))
    if (cfg_text.cfg_field(block, "DIFFUSE_ENABLED") or "").strip() == "0":
        # model_common.fxh: "No texture -> untinted and solid", diffuse =
        # float4(0.5, 0.5, 0.5, 1) (117 :554, 1800 :361), whatever is named.
        diffuse = ""
        color = tuple(value * 0.5 for value in color)
    kind = re.search(r"<Type>\s*([^<]+?)\s*</Type>", block, re.I)
    # terrain_baking.fx psBakeDecal (1800 :639, 117 :925): the decal's colour
    # alpha is diffuse.a * cDiffuseOpacity. 0 bakes height only (73 of 117's
    # 146 terrain decal materials): no colour reaches the ground.
    # decal_pbr.fx (ShaderID 1) has cOpacity instead and always blends by it
    # (FORCE_ALPHA_BLEND in both games). No shipped decal has both fields.
    baked_opacity = number(r"<cDiffuseOpacity>\s*([^<]+)", 1.0)
    pbr_opacity = number(r"<cOpacity>\s*([^<]+)", 1.0)
    opacity = baked_opacity * pbr_opacity
    return {
        "owner_cfg": cfg_path,
        "diffuse": diffuse,
        "color": tuple(min(1.0, max(0.0, value)) for value in color),
        "opacity": min(1.0, max(0.0, opacity)),
        "invisible": pbr_opacity <= 0.0,
        "type": kind.group(1).strip() if kind else "Terrain",
        "aspect": decal_aspect(block),
        # The decal's full CFG material (ShaderID 1 decal_pbr.fx): normal,
        # metallic and height/parallax maps, glow and gloss, not just the
        # diffuse texture. glb_materials.patch_glb_document binds them with
        # the same material contract the RDM parts use.
        "records": cfg_text.material_records(
            block, schema=schema, game=game, install_root=install_root),
    }


def decal_draws_nothing(spec):
    """True for a decal that is there for its details or its shape, not to
    paint the ground: its diffuse is the engine's transparent placeholder
    (``engine/default_model_transparent*_diff``), or its cOpacity is 0
    (117: 338 of 4,124 ShaderID 1 decals, 1800: 29 of 3,273)."""
    if spec.get("invisible"):
        return True
    name = posixpath.basename(str(spec.get("diffuse") or "").replace("\\", "/").lower())
    return name.startswith("default_model_transparent")


def mirror_scene_markers(scene_markers):
    """CFG lights/particles under the package's X mirror (x -> -x)."""
    def flip(record):
        x, y, z = record["pos"]
        flipped = {**record, "pos": [-x, y, z]}
        if "aim" in record:
            # Spot aim is a direction in the package's X-mirrored space.
            aim = record["aim"]
            flipped["aim"] = [-aim[0], aim[1], aim[2]]
        if "matrix" in record:
            # An effect's particles are in the entry's own (unmirrored)
            # space: M * W maps them into the mirrored package.
            matrix = list(record["matrix"])
            for row_x in (0, 4, 8, 12):
                matrix[row_x] = -matrix[row_x]
            flipped["matrix"] = matrix
            flipped["mirrored"] = True
        elif "local" in record:
            # A joint-hung light: its own transform is unmirrored like an
            # effect's, and the viewer applies M * W when binding the joint.
            flipped["mirrored"] = True
        elif "actor" in record or "unitScale" in record or "moves" in record:
            # A lamp of what moves: its script runs in unmirrored space.
            flipped["mirrored"] = True
        return flipped
    return {**scene_markers,
            "lights": [flip(r) for r in scene_markers.get("lights") or ()],
            "particles": [flip(r) for r in scene_markers.get("particles") or ()]}


IDENTITY = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
MIRROR_X = [-1.0, *IDENTITY[1:]]


def mirror_1800_world_matrix(world):
    """Conjugate a placement with the global Anno 1800 X mirror (M * P * M)."""
    return mul_mat4(MIRROR_X, mul_mat4(world, MIRROR_X))


def bone_hash(name):
    """FNV-1a of a joint name: the BoneHash a BONELINK_TRANSFORM names."""
    try:
        data = name.encode("latin-1")
    except UnicodeEncodeError:
        data = name.encode("utf-8")
    value = 0x811C9DC5
    for byte in data:
        value = ((value ^ byte) * 0x01000193) & 0xFFFFFFFF
    return value


def sub_joint_world(sub_nodes, roots, target_hash=None, skins=(), link=None):
    """``(joint name, rest world)`` of a linked joint, or None.

    *link* is a :class:`BoneLink`: a ``BoneHash`` match by FNV-1a of the node
    name (both games) or a ``BoneID`` index into the host's skeleton skin
    (1800; ``skins`` supplies the skin's joint nodes). *target_hash* alone is
    the hash-only form existing callers and tests use.

    The world is taken below the sub-GLB's ``Anno1800MirrorX`` root: the
    placement itself is conjugated by that mirror (``_place_instance``), so
    keeping it here put every held tool on the mirrored hand (117
    field_hemp brooms 0.21 m off the hand that holds them).
    """
    from rdm_skin import IDENTITY, _node_local, mat_mul
    target_node = None
    if link is not None and link.bone is not None:
        skin = None
        if skins and 0 <= link.skeleton < len(skins):
            skin = skins[link.skeleton]
        elif skins:
            skin = skins[0]
        joints = (skin or {}).get("joints") or ()
        if 0 <= link.bone < len(joints):
            target_node = joints[link.bone]
        elif 0 <= link.bone < len(sub_nodes):
            target_node = link.bone
    if link is not None and link.hash is not None:
        target_hash = link.hash
    if target_node is None and target_hash is None:
        return None
    stack = [(root, list(IDENTITY)) for root in roots]
    seen = set()
    while stack:
        index, parent = stack.pop()
        if index in seen or not (0 <= index < len(sub_nodes)):
            continue
        seen.add(index)
        node = sub_nodes[index]
        if (node.get("extras") or {}).get("annoRdaMirrorX"):
            world = list(parent)
        else:
            world = mat_mul(parent, _node_local(node))
        name = str(node.get("name") or "")
        if target_node is not None:
            if index == target_node:
                return name, world
        elif name and bone_hash(name) == target_hash:
            return name, world
        stack.extend((child, world) for child in node.get("children") or ())
    return None


def placement_switch(parent, block, world, sequence):
    """A ``{"kind": "switch"}`` rig link for an entry whose ORIENTATION steps
    change with the bits *sequence* raises, or None. *world* is where it was
    placed (transform_steps.first_shown); each case is the turn from there."""
    ways = transform_steps.placements(block, sequence)
    if len(ways) < 2:
        return None
    from rdm_skin import mat_inverse
    unplace = mat_inverse(place_configs(parent, ways[0][1]))
    listens = transform_steps.listened_bits(block)
    return {"kind": "switch", "world": world, "switch": {
        "clock": state_clock.record(sequence), "listens": listens,
        "cases": [[state & listens, mul_mat4(unplace, place_configs(parent, configs))]
                  for state, configs in ways]}}


def apply_package_rig(chain, world_mat, instances, key_roots, mirror_1800):
    """Hang a placement on its host joint; describe its links for the viewer.

    A bone-linked entry stands at ``host · joint bind · own`` (anno-editor
    ``Model::joint_placement``) where the walk placed it at
    ``parent · own``; the difference ``host · joint · parent⁻¹`` moves it
    (and every entry of a linked child CFG). Returns the corrected world
    and node extras: ``annoBoneLink`` (host placement + joint, so the
    viewer can make it follow the joint) and ``annoMotion`` (moving, switching
    and growing frames, still worlds in the merged space). Anno 117's ``steps``
    links run the ORIENTATION steps again from the bone: under a stretched
    state an offset does not turn along (transform_steps.compose).
    """
    from rdm_skin import mat_inverse, mat_mul, rigid_part
    extras = {}
    correction = None
    motions = []
    gates = []
    state = placed = None   # where the bone put the entry, and where the walk had it

    def settled(world):
        """*world* of the walk after the bone links above it."""
        if state is not None and world == placed:
            return state
        return list(world) if correction is None else mat_mul(correction, world)

    for link in chain:
        if link.get("kind") == "bone":
            host = link.get("host")
            if not host or not (0 < host <= len(instances)):
                continue
            rdm_path, owner_cfg, host_world, diffs, overrides = instances[host - 1]
            info = key_roots.get(instance_key(rdm_path, owner_cfg, diffs, overrides))
            bone_link = link.get("link")
            if bone_link is None and "hash" in link:
                bone_link = BoneLink(model=link.get("host_model", 0), hash=link["hash"])
            found = (sub_joint_world(info[0], info[2], skins=info[3], link=bone_link)
                     if info and bone_link is not None else None)
            if found is None:
                _dbg("anim", "bone link unresolved", host=host, host_rdm=rdm_path,
                     bone_hash=getattr(bone_link, "hash", None),
                     bone_id=getattr(bone_link, "bone", None),
                     reason="host not converted" if not info else "joint not in host")
                continue
            _dbg("anim", "bone link placed", host=host, host_rdm=rdm_path,
                 joint=found[0], bone_hash=getattr(bone_link, "hash", None),
                 bone_id=getattr(bone_link, "bone", None))
            name, joint = found
            # The link overwrites position and rotation with the bone's and
            # keeps the entry's own scale (transform_steps): the host model's
            # is not handed on.
            pose = rigid_part(mat_mul(host_world, rigid_part(joint)))
            step = mat_mul(transform_steps.with_scale_of(pose, link["parent"]),
                           mat_inverse(link["parent"]))
            # The host was itself moved by the links above it: theirs is outermost.
            correction = step if correction is None else mat_mul(correction, step)
            state, placed = mat_mul(correction, link["parent"]), link["parent"]
            # The host carries every motion above the link already; only the
            # ones after these belong to this part on top of the joint's.
            extras["annoBoneLink"] = {"host": host, "joint": name, "motionsAbove": len(motions)}
        elif link.get("kind") == "steps":
            if state is not None:
                state, placed = place_configs(state, link["configs"]), link["world"]
        elif link.get("kind") in ("motion", "switch", "size"):
            entry = {"world": settled(link["world"]),
                     **{key: link[key] for key in ("motion", "gate", "switch", "size")
                        if key in link}}
            if "size" in entry and mirror_1800:
                # It is measured where the package stands, on that side of the mirror.
                entry["size"] = unit_scale.mirrored(entry["size"])
            motions.append(entry)
        elif link.get("kind") == "gate":
            gates.append(cfg_text.gate_record(link))
    if correction is not None:
        world_mat = settled(world_mat)
    if motions:
        _dbg("anim", "moving part", links=len(motions),
             motions=[m.get("motion") or ("size" if "size" in m else "switch")
                      for m in motions], mirrored=bool(mirror_1800))
        extras["annoMotion"] = motions
        if mirror_1800:
            extras["annoMirror"] = True
    if gates:
        # Shown only while every gate above and at it is open (cfg_text.GateRun).
        extras["annoGate"] = gates
    return world_mat, extras


OMITTED_EXAMPLE_LIMIT = 32
# extras.annoRda fields that hold texture indices (no glTF slot for them).
ANNO_EXTRA_TEXTURE_SLOTS = ("dyeMaskTexture", "glowMaskTexture", "nightGlowTexture",
                            "heightMapTexture", "annoMetalTexture", "annoNormalTexture",
                            "secondDiffuseTexture", "secondNormalTexture",
                            "windRippleTexture")
# Texture indices inside nested Anno extras (glb_materials). water and
# plantWind were missing: in a package their flow/foam/noise maps pointed
# at whichever part texture took that index.
ANNO_NESTED_TEXTURE_SLOTS = (("alphaFade", ("alphaTexture", "heightTexture")),
                             ("water", ("flowTexture", "foamTexture", "noiseTexture",
                                        "diffuseTexture", "detailTexture",
                                        "detailNormalTexture")),
                             ("plantWind", ("noiseTexture", "gustTexture")),
                             ("windowInterior", ("wallTexture", "maskTexture")),
                             ("terrainStone", ("diffuseTexture", "normalTexture",
                                               "specTexture", "iceTexture")),
                             ("vertexAnimation", ("positionTexture", "rotationTexture")))


@dataclass
class _PartRoots:
    """Where one converted part landed in the merged document."""
    nodes: list
    mesh_base: int
    roots: list
    skins: list
    accessor_base: int


@dataclass
class _MergedPackage:
    """The merged glTF document being built, plus its binary buffer."""
    doc: dict
    binary: glb_pieces.Pieces = field(default_factory=glb_pieces.Pieces)
    total_textures: int = 0
    # (mimeType, id of the one object with these bytes) -> merged image index: parts
    # carry their own copy of shared textures (Heavy 06: 72 images, 12
    # distinct), and every copy was decoded and uploaded again.
    image_by_content: dict = field(default_factory=dict)
    shared_images: int = 0
    pictures: shared_parts.PartStore = field(default_factory=shared_parts.PartStore)


class PointStore:
    """Vertex streams of a merged package, for the parts whose vertices follow
    the ground one by one (terrain_adapt.moved_points)."""

    def __init__(self, package):
        self.package = package
        self.made = {}      # what a stream was made from -> its accessor

    def _values(self, index, component, width):
        """The accessor's numbers as one flat array, or None when it is stored
        another way."""
        accessor = self.package.doc["accessors"][index]
        view = self.package.doc["bufferViews"][accessor["bufferView"]]
        code, size = {5126: ("f", 4), 5121: ("B", 1)}[component]
        if (accessor["componentType"] != component
                or view.get("byteStride", width * size) != width * size):
            return None
        start = view["byteOffset"] + accessor.get("byteOffset", 0)
        values = array(code)
        values.frombytes(
            self.package.binary[start:start + accessor["count"] * width * size])
        return values

    def moved(self, primitive, world, raised, mode, game):
        """A copy of *primitive* on points moved by the ground, or None."""
        attributes = primitive["attributes"]
        position, colour = attributes["POSITION"], attributes.get(terrain_adapt.COLOUR)
        # A turn about the upright axis or a shift along the ground changes nothing.
        upright = tuple(round(world[at], 6) for at in (1, 5, 9, 13))
        key = (position, colour, mode, round(raised, 6), upright)
        if key not in self.made:
            self.made[key] = self._move(position, colour, world, raised, mode, game)
        made = self.made[key]
        return None if made is None else dict(primitive, attributes={**attributes, "POSITION": made})

    def _move(self, position, colour, world, raised, mode, game):
        points = self._values(position, 5126, 3)
        weighted = mode not in (terrain_adapt.OBJECT, terrain_adapt.ABSOLUTE)
        colours = None if colour is None or not weighted else self._values(colour, 5121, 4)
        if points is None or weighted and colours is None:
            return None
        points = terrain_adapt.moved_points(points, colours, world, raised, mode, game)
        if points is None:
            return None
        doc = self.package.doc
        data = array("f", points).tobytes()
        source = doc["accessors"][position]
        doc["bufferViews"].append({"buffer": 0, "byteOffset": self.package.binary.put(data),
                                   "byteLength": len(data)})
        axes = [points[axis::3] for axis in range(3)]
        doc["accessors"].append({
            **{key: value for key, value in source.items() if key != "byteOffset"},
            "bufferView": len(doc["bufferViews"]) - 1,
            "min": [min(axis) for axis in axes], "max": [max(axis) for axis in axes]})
        return len(doc["accessors"]) - 1


def _new_package_doc(manifest, scene_markers):
    extras = {"annoRdaPackage": manifest}
    if scene_markers and (scene_markers.get("lights") or scene_markers.get("particles")
                          or scene_markers.get("ifo")):
        extras["annoRdaScene"] = scene_markers
    return {
        "asset": {
            "version": "2.0",
            "generator": "anno-rda-extract",
            "extras": extras,
        },
        "scene": 0,
        "scenes": [{"nodes": []}],
        "nodes": [],
        "meshes": [],
        "materials": [],
        "textures": [],
        "images": [],
        "samplers": [],
        "accessors": [],
        "bufferViews": [],
        "buffers": [{"byteLength": 0}],
    }


def _rebase_material(mat, tex_base):
    """Copy of ``mat`` whose texture indices point into the merged texture list."""
    nmat = json.loads(json.dumps(mat))
    pbr = nmat.get("pbrMetallicRoughness") or {}
    for k in ("baseColorTexture", "metallicRoughnessTexture"):
        if k in pbr and isinstance(pbr[k], dict) and "index" in pbr[k]:
            pbr[k]["index"] += tex_base
    for k in ("normalTexture", "occlusionTexture", "emissiveTexture"):
        if k in nmat and isinstance(nmat[k], dict) and "index" in nmat[k]:
            nmat[k]["index"] += tex_base
    # Custom Anno extras that hold texture indices (the dye mask has
    # no glTF slot) must follow the same texture rebase.
    anno_extra = ((nmat.get("extras") or {}).get("annoRda"))
    if isinstance(anno_extra, dict):
        for slot in ANNO_EXTRA_TEXTURE_SLOTS:
            slot_index = anno_extra.get(slot)
            if isinstance(slot_index, int):
                anno_extra[slot] = slot_index + tex_base
        splat = anno_extra.get("splat")
        if isinstance(splat, dict):
            if isinstance(splat.get("mapTexture"), int):
                splat["mapTexture"] += tex_base
            for layer in splat.get("layers") or ():
                if isinstance(layer, dict):
                    if isinstance(layer.get("texture"), int):
                        layer["texture"] += tex_base
                    if isinstance(layer.get("normalTexture"), int):
                        layer["normalTexture"] += tex_base
        nested = [(anno_extra.get(key), slots) for key, slots in ANNO_NESTED_TEXTURE_SLOTS]
        nested.append((((anno_extra.get("plantWind") or {}).get("propTint")), ("texture",)))
        for record, slots in nested:
            if isinstance(record, dict):
                for slot in slots:
                    if isinstance(record.get(slot), int):
                        record[slot] += tex_base
    return nmat


def _rebase_mesh(mesh, acc_base, mat_base):
    nmesh = dict(mesh)
    nprims = []
    for prim in mesh.get("primitives", []):
        nprim = dict(prim)
        nprim["attributes"] = {k: v + acc_base for k, v in prim.get("attributes", {}).items()}
        if "indices" in prim:
            nprim["indices"] = prim["indices"] + acc_base
        if "material" in prim:
            nprim["material"] = prim["material"] + mat_base
        nprims.append(nprim)
    nmesh["primitives"] = nprims
    return nmesh


def _image_key(img, doc, binary, pictures):
    """What equal images have in common; *pictures*: the PartStore that tells."""
    views = doc.get("bufferViews", [])
    view = img.get("bufferView")
    if isinstance(view, int) and 0 <= view < len(views):
        data = shared_parts.view_bytes(doc, binary, view)
        if data:
            return img.get("mimeType"), id(pictures.intern(data))
    return None


def _known_image(package, key):
    """The merged index of an earlier image whose content key is *key*, or None."""
    return package.image_by_content.get(key) if key else None


def _merge_image(package, img, key, bv_base):
    """The merged index of part image *img* (content key *key*): an earlier
    image with the same bytes, or *img* appended (its bufferView rebased)."""
    merged = package.doc
    found = package.image_by_content.get(key) if key else None
    if found is not None:
        package.shared_images += 1
        return found
    nimg = dict(img)
    if "bufferView" in nimg:
        nimg["bufferView"] += bv_base
    merged["images"].append(nimg)
    index = len(merged["images"]) - 1
    if key:
        package.image_by_content[key] = index
    return index


def _append_part(package, doc, binary):
    """Append one part's buffers, textures, materials and meshes; return its roots."""
    merged = package.doc
    bv_base = len(merged["bufferViews"])
    acc_base = len(merged["accessors"])
    img_base = len(merged["images"])
    smp_base = len(merged["samplers"])
    tex_base = len(merged["textures"])
    mat_base = len(merged["materials"])
    mesh_base = len(merged["meshes"])

    # A texture another part already carries keeps only one copy of its
    # bytes: its view points at the earlier copy. Writing every part's whole
    # buffer made 1800 logistic_01_02 a 1.2 GB file (2.3 s to merge, then
    # read back by the viewer) for images it never decodes twice.
    views = doc.get("bufferViews", [])
    reuse = {}
    image_keys = [_image_key(img, doc, binary, package.pictures)
                  for img in doc.get("images", [])]
    for img, key in zip(doc.get("images", []), image_keys):
        view = img.get("bufferView")
        found = _known_image(package, key)
        if found is not None and isinstance(view, int):
            merged_img = merged["images"][found]
            reuse[view] = merged["bufferViews"][merged_img["bufferView"]]
    for index, bv in enumerate(views):
        if index in reuse:
            merged["bufferViews"].append(dict(reuse[index]))
            continue
        nbv = dict(bv)
        nbv["buffer"] = 0
        data = shared_parts.view_bytes(doc, binary, index)
        nbv["byteOffset"] = package.binary.put(data)
        merged["bufferViews"].append(nbv)

    for acc in doc.get("accessors", []):
        nacc = dict(acc)
        if "bufferView" in nacc:
            nacc["bufferView"] += bv_base
        merged["accessors"].append(nacc)

    image_index = [_merge_image(package, img, key, bv_base)
                   for img, key in zip(doc.get("images", []), image_keys)]

    merged["samplers"].extend(dict(s) for s in doc.get("samplers", []))

    source_textures = doc.get("textures", [])
    package.total_textures += len(source_textures)
    for tex in source_textures:
        ntex = dict(tex)
        if isinstance(ntex.get("source"), int) and 0 <= ntex["source"] < len(image_index):
            ntex["source"] = image_index[ntex["source"]]
        elif "source" in ntex:
            ntex["source"] += img_base
        if "sampler" in ntex:
            ntex["sampler"] += smp_base
        merged["textures"].append(ntex)

    for name in doc.get("extensionsUsed", []):
        if name not in merged.setdefault("extensionsUsed", []):
            merged["extensionsUsed"].append(name)
    merged["materials"].extend(_rebase_material(mat, tex_base)
                               for mat in doc.get("materials", []))
    merged["meshes"].extend(_rebase_mesh(mesh, acc_base, mat_base)
                            for mesh in doc.get("meshes", []))

    sub_nodes = doc.get("nodes", [])
    sub_scenes = doc.get("scenes", [])
    roots = (sub_scenes[doc.get("scene", 0)].get("nodes", [])
             if sub_scenes else list(range(len(sub_nodes))))
    return _PartRoots(sub_nodes, mesh_base, roots, doc.get("skins") or [], acc_base)


def _clone_node(merged, sub_nodes, mesh_base, orig_idx, node_map):
    """Copy a part's node (and its children) into ``merged``; return its index."""
    src = sub_nodes[orig_idx]
    node = {k: v for k, v in src.items()
            if k not in ("mesh", "children", "skin")}
    if "mesh" in src:
        node["mesh"] = src["mesh"] + mesh_base
    if "skin" in src:
        # Rebased once this instance's skins are copied (below).
        node["_sub_skin"] = src["skin"]
    if "children" in src:
        node["children"] = [_clone_node(merged, sub_nodes, mesh_base, c, node_map)
                            for c in src["children"]]
    idx = len(merged["nodes"])
    merged["nodes"].append(node)
    node_map[orig_idx] = idx
    return idx


def _attach_instance_skins(merged, node_map, sub_skins, acc_base):
    """Give one placed instance its own copy of its part's skins.

    Each placement poses its own skeleton: two riders, or a horse and
    its rider, must not share joints. Joints point at this instance's
    cloned nodes, so the placement is part of each joint's world.
    """
    skin_base = len(merged.setdefault("skins", []))
    for sub_skin in sub_skins:
        joints = [node_map[j] for j in sub_skin.get("joints") or ()
                  if j in node_map]
        if len(joints) != len(sub_skin.get("joints") or ()):
            joints = []
        new_skin = {"joints": joints}
        if "inverseBindMatrices" in sub_skin:
            new_skin["inverseBindMatrices"] = (
                sub_skin["inverseBindMatrices"] + acc_base)
        merged["skins"].append(new_skin)
    for new_index in node_map.values():
        node = merged["nodes"][new_index]
        sub = node.pop("_sub_skin", None)
        if sub is None:
            continue
        if 0 <= sub < len(sub_skins) and merged["skins"][skin_base + sub]["joints"]:
            node["skin"] = skin_base + sub


def _omitted(placement_index, rdm_path, owner_cfg, reason):
    return {
        "placementIndex": placement_index,
        "sourceRdm": rdm_path,
        "ownerCfg": owner_cfg,
        "reason": reason,
    }


def _place_instance(merged, placement_index, instance, part, world_mat, rig_extras,
                    mirror_1800, raised=0.0, follow=None):
    """Add one placement node holding a fresh copy of its part's node tree.
    *raised*: how far its MODEL entry lifts it, which the materials that
    follow the terrain take back (terrain_adapt); *follow*: those materials'
    modes and the PointStore. Returns that module's ``(moved, left)`` counts."""
    rdm_path, owner_cfg = instance[0], instance[1]
    node_map = {}
    inst_children = [_clone_node(merged, part.nodes, part.mesh_base, r, node_map)
                     for r in part.roots]
    if part.skins:
        _attach_instance_skins(merged, node_map, part.skins, part.accessor_base)
    else:
        for new_index in node_map.values():
            merged["nodes"][new_index].pop("_sub_skin", None)
    settled = (0, 0)
    modes, points = follow or ({}, None)
    if modes and (raised or any(terrain_adapt.ABSOLUTE in mode for mode in modes.values())):
        own_world = mirror_1800_world_matrix(instance[2]) if mirror_1800 else instance[2]
        settled = terrain_adapt.stand_on_ground(
            merged, node_map.values(), own_world, raised, points,
            shader_sources.current_game(), modes)
    if mirror_1800:
        # Converted sub-GLBs already carry the local Anno 1800 X mirror.
        # Conjugating its placement by the global mirror (M * P * M)
        # keeps the model's local mirror and moves it to the same side
        # as the native Blender import instead of leaving props on the
        # unmirrored side of the building.
        world_mat = mirror_1800_world_matrix(world_mat)
    inst_node = {
        "name": posixpath.basename(rdm_path),
        "matrix": world_mat,
        "children": inst_children,
        "extras": dict({
            "annoRdaPackageInstance": True,
            "placementIndex": placement_index,
            "sourceRdm": rdm_path,
            "ownerCfg": owner_cfg,
        }, **rig_extras),
    }
    inst_idx = len(merged["nodes"])
    merged["nodes"].append(inst_node)
    merged["scenes"][0]["nodes"].append(inst_idx)
    return settled


def _part_order(unique_glbs, instances):
    """Part keys in first-placement order.

    ``unique_glbs`` is filled as conversion threads finish, so its own order
    changed from run to run and so did the merged GLB's bytes.
    """
    order = dict.fromkeys(
        key for key in (instance_key(rdm, owner, diffs, overrides)
                        for rdm, owner, _world, diffs, overrides in instances)
        if key in unique_glbs)
    order.update(dict.fromkeys(unique_glbs))
    return list(order)


def disable_day_glow(material, sequence_id):
    """Turn off a material's day glow, as a model instance whose sequence
    sets DisableEffects draws it. Both games' model_common.fxh (1800 :468,
    117 :870) multiply glowFactor, the normal map's blue channel, by the
    instance's EffectsEnabled bit before the night glow is added, so a glow
    masked by cNightGlowMap stays. Returns True when it changed *material*."""
    extra = (material.get("extras") or {}).get("annoRda")
    if not isinstance(extra, dict) or extra.get("glowMaskSource") != "normal blue":
        return False
    if not any(material.get("emissiveFactor") or ()):
        return False
    material["emissiveFactor"] = [0.0, 0.0, 0.0]
    extra["glowDisabledBySequence"] = sequence_id
    return True


def _with_stored_scripts(scene_markers, timelines):
    """*scene_markers* with the actors' timelines (actor_effects) as the package's
    document holds them."""
    def stored(record):
        timeline = (record.get("actor") or {}).get("timeline")
        if not isinstance(timeline, feedback_timeline.EngineTimeline):
            return record
        return {**record, "actor": {**record["actor"], "timeline": timelines.stored(timeline)}}
    return {**scene_markers, **{kind: [stored(record) for record in scene_markers[kind]]
                                for kind in ("lights", "particles") if scene_markers.get(kind)}}


def actor_node_extras(entry, mirror=False, timelines=None):
    """Node extras for one feedback actor placement, from its ``sequences`` entry.

    *entry* is either the sequence id the placement plays (what this merge
    took before) or a ``feedback_actors.Actor``-like object carrying
    ``.sequence`` and ``.timeline``: then the node also gets the actor's
    playback timeline as ``annoFeedback`` (see ``feedback_actors.Timeline``),
    which the viewer plays on its own clock, its ``.size`` as
    ``annoUnitScale``, on the package's side of the X mirror with *mirror*,
    and its ``.night`` (night_people).
    ``annoActorOwner`` leads from the object it walks on to the package: the
    walk is in the object's space, whatever turn the actor's own models have.
    *timelines* (feedback_timeline.WrittenTimelines) gives the timeline its form.
    """
    sequence = getattr(entry, "sequence", entry)
    timeline = getattr(entry, "timeline", None)
    extras = {}
    if sequence is not None:
        extras["annoSequence"] = int(sequence)
    if timeline is not None:
        extras["annoFeedback"] = (timelines or feedback_timeline.WrittenTimelines()).stored(
            timeline)
        owner = getattr(entry, "owner", None) or IDENTITY
        extras["annoActorOwner"] = mul_mat4(MIRROR_X, owner) if mirror else list(owner)
    night = getattr(entry, "night", None)
    if night is not None:
        extras[night_people.EXTRA] = list(night)
    extras.update(_size_extras(getattr(entry, "size", None), mirror))
    return extras


def _size_extras(size, mirror):
    if size is None:
        return {}
    return {"annoUnitScale": unit_scale.mirrored(size) if mirror else size}


def _same_figures(parsed, instances, places, glow_off):
    """``{key: earlier key}`` of the parts in *parsed* that are drawn at places
    and equal an earlier one: every stand has a crowd CFG of its own, with the
    same few people. One part is one draw call for all of them."""
    first, found = {}, {}
    drawn_at_places = {instance_key(rdm, owner, diffs, overrides)
                       for number, (rdm, owner, _world, diffs, overrides)
                       in enumerate(instances, 1) if number in (places or {})}
    for key, (doc, binary) in parsed.items():
        if key in drawn_at_places:
            content = (json.dumps(_told_apart(doc), sort_keys=True), b"".join(binary),
                       (glow_off or {}).get(key))
            earlier = first.setdefault(content, key)
            if earlier != key:
                found[key] = earlier
    return found


def _told_apart(doc):
    """*doc* without what differs between equal people: the CFG their materials
    are written in, and the clothing colours drawn for one of them, which at
    places every copy chooses itself."""
    materials = []
    for material in doc.get("materials", ()):
        extras = material.get("extras", {})
        info = dict(extras.get("annoRda", {}))
        for name in ("cfgPath", "materialSourceCfg",
                     *(("multiDyeColors",) if info.get("multiDyeColumns") else ())):
            info.pop(name, None)
        materials.append(dict(material, extras=dict(extras, annoRda=info)))
    return dict(doc, materials=materials)


def _own_material(material, choice):
    """What is drawn at places and what is not are different draw calls. People
    at places choose their clothing colours place by place; the first colour
    stands in for all."""
    info = material.setdefault("extras", {}).setdefault("annoRda", {})
    info.update(choice)
    if choice["atPlaces"] and info.get("multiDyeColumns"):
        info["multiDyeColors"] = info["multiDyeColumns"][0]


def _ground_record(merged, instances, part_roots, shares):
    """``{"height", "depth", "exact", "limits"}``: where the ground lies, how deep the object
    itself reaches below its own height (its foundation, the room the game's
    ground may fall away in; parts that go with the ground are none of it), and
    whether its parts can follow the ground as they are (*shares*:
    live_ground.Shares), and the game's own limits."""
    lowest = 0.0
    modes = terrain_adapt.material_modes(merged)
    for placement_index, (rdm_path, owner_cfg, world, diffs, overrides) in enumerate(instances, 1):
        part = part_roots.get(instance_key(rdm_path, owner_cfg, diffs, overrides))
        if part is None or placement_index not in shares.own:
            continue
        for node in part.nodes:
            for primitive in (merged["meshes"][node["mesh"] + part.mesh_base]["primitives"]
                              if "mesh" in node else ()):
                points = merged["accessors"][primitive["attributes"]["POSITION"]]
                share = live_ground.vertex_shares(
                    shares.of.get(placement_index, live_ground.KEEPS_HEIGHT),
                    modes.get(primitive.get("material"), ""), None)
                if share < 1.0 and "min" in points and "max" in points:
                    lowest = min(lowest, world[13] + sum(
                        min(world[axis * 4 + 1] * points["min"][axis],
                            world[axis * 4 + 1] * points["max"][axis]) for axis in range(3)))
    return {"height": shares.height, "depth": -lowest, "exact": shares.exact,
            "limits": shares.limits}


def merge_glb_instances(unique_glbs, instances, out_glb, trace_id="",
                        scene_markers=None, mirror_1800=False, rigs=None, glow_off=None,
                        sequences=None, raises=None, size=None, ground=None, models=None,
                        randoms=None, entries=None, prop_numbers=None, timelines=None,
                        places=None):
    """Merge multiple converted sub-GLBs with per-instance transforms into one binary GLB.

    ``unique_glbs`` maps an ``instance_key`` to its converted GLB (a file,
    the GLB's bytes or a ``shared_parts.SharedPart``); every entry
    of ``instances`` (``rdm, owner cfg, world matrix, diffs, overrides``)
    becomes one placement node. Placements without a converted part are
    listed in the ``annoRdaPackage`` manifest instead of failing the merge.
    ``glow_off`` maps part keys to the DisableEffects sequence their owner
    CFG plays: those parts' materials lose their day glow (disable_day_glow).
    ``sequences`` maps placement indices to what that placement plays
    instead of the package's (feedback actors): a sequence id (node extra
    ``annoSequence``) or an object also carrying a playback ``timeline``
    (node extra ``annoFeedback``, see actor_node_extras).
    ``randoms`` maps placement indices to the model's random number, which picks
    its clothing colour and lit windows (model_random).
    ``prop_numbers`` does the same for a prop's colour (prop_colors_1800).
    ``size`` is the main object's unit_scale record (asset extra
    ``annoUnitScale``).
    ``raises`` maps placement indices to the height they stand above the ground
    (terrain_adapt.height_above).
    ``models`` maps placement indices to the number of the MODEL entry they are
    (node extra ``annoModel``): entries that share a mesh have clips of their own.
    ``entries`` maps placement indices to the CFG entry that places them, as the
    file writes it (cfg_entry; node extra ``annoEntry``).
    ``ground`` (live_ground.Shares) says where the ground lies and how each
    placement follows it (asset extra ``annoGround``, node extra ``groundShare``).
    ``places`` maps placement indices to everywhere their figure is drawn, 48 bytes
    a place (model_places; asset and node extras ``annoPlaces``).
    ``timelines`` (feedback_timeline.KeptTimelines) keeps the actors' timelines
    out of the document, for a GLB that GlbModel opens in memory.
    Returns ``(out_glb, total source textures)``; with ``out_glb`` None
    nothing is written and the first item is the merged glb_io.Glb, in pieces
    (glb_pieces).
    """
    parsed = {}
    for key in _part_order(unique_glbs, instances):
        doc, binary = shared_parts.open_part(unique_glbs[key])
        if doc:
            parsed[key] = (doc, binary)

    manifest = {
        "requestedPlacements": len(instances),
        "mergedPlacements": 0,
        "uniqueRdmResources": len(parsed),
        "omittedPlacementCount": 0,
        "omittedPlacementExamples": [],
    }
    timelines = timelines or feedback_timeline.WrittenTimelines()
    if scene_markers:
        scene_markers = _with_stored_scripts(scene_markers, timelines)
    package = _MergedPackage(_new_package_doc(manifest, scene_markers))
    merged = package.doc
    merged["asset"]["extras"].update(_size_extras(size, mirror_1800))
    part_roots = {}
    same_as = _same_figures(parsed, instances, places, glow_off)
    for key, (doc, binary) in parsed.items():
        if key in same_as:
            part_roots[key] = part_roots[same_as[key]]
            continue
        first_material = len(merged["materials"])
        part_roots[key] = _append_part(package, doc, binary)
        if key in (glow_off or {}):
            changed = sum(disable_day_glow(material, glow_off[key])
                          for material in merged["materials"][first_material:])
            if changed:
                _dbg("materials", "day glow off: sequence has DisableEffects",
                     trace_id=trace_id, rdm=key[0], cfg=key[1],
                     sequence=glow_off[key], materials=changed)
    # apply_package_rig reads parts as (nodes, mesh base, roots, ...) tuples.
    key_roots = {key: (part.nodes, part.mesh_base, part.roots, part.skins, part.accessor_base)
                 for key, part in part_roots.items()}

    omitted, placed_nodes, prop_nodes = [], [], []
    place_lists, crowd_nodes = {}, []       # stored places -> their number
    follow = terrain_adapt.material_modes(merged), PointStore(package)
    if ground is not None:
        merged["asset"]["extras"]["annoGround"] = _ground_record(
            merged, instances, part_roots, ground)
    for placement_index, instance in enumerate(instances, 1):
        rdm_path, owner_cfg, world_mat, diffs, material_overrides = instance
        part = part_roots.get(instance_key(rdm_path, owner_cfg, diffs, material_overrides))
        if not part:
            omitted.append(_omitted(placement_index, rdm_path, owner_cfg,
                                    "no converted GLB root"))
            continue
        if not part.roots:
            omitted.append(_omitted(placement_index, rdm_path, owner_cfg,
                                    "converted GLB scene has no roots"))
            continue
        rig_extras = {}
        chain = (rigs or {}).get(placement_index, {}).get("chain", ())
        if chain:
            world_mat, rig_extras = apply_package_rig(
                chain, world_mat, instances, key_roots, mirror_1800)
        if placement_index in (sequences or {}):
            rig_extras = dict(rig_extras, **actor_node_extras(
                sequences[placement_index], mirror_1800, timelines))
        if placement_index in (models or {}):
            rig_extras = dict(rig_extras, annoModel=models[placement_index])
        if placement_index in (entries or {}):
            rig_extras = dict(rig_extras, annoEntry=entries[placement_index])
        if ground is not None:
            rig_extras = dict(rig_extras, **ground.extras(placement_index))
        own_places = (places or {}).get(placement_index)
        if own_places:
            number = place_lists.setdefault(own_places, len(place_lists))
            rig_extras = dict(rig_extras, **{
                model_places.EXTRA: number,
                model_places.NUMBER: (randoms or {}).get(placement_index)})
        settled = _place_instance(merged, placement_index, instance, part, world_mat, rig_extras,
                                  mirror_1800, (raises or {}).get(placement_index, 0.0), follow)
        if any(settled):
            _dbg("package", "parts stood on the ground (ADJUST_TO_TERRAIN_HEIGHT)",
                 trace_id=trace_id, rdm=rdm_path,
                 raised=round((raises or {}).get(placement_index, 0.0), 4),
                 lowered=settled[0], not_lowered=settled[1])
        manifest["mergedPlacements"] += 1
        if places:
            crowd_nodes.append((merged["scenes"][0]["nodes"][-1], bool(own_places)))
        if not own_places:
            placed_nodes.append((merged["scenes"][0]["nodes"][-1],
                                 (randoms or {}).get(placement_index)))
        prop_nodes.append((merged["scenes"][0]["nodes"][-1],
                           (prop_numbers or {}).get(placement_index)))

    if place_lists:
        merged["asset"]["extras"][model_places.EXTRA] = [
            model_places.stored(rows, mirror_1800) for rows in place_lists]
        copies = model_random.choose_placed(
            merged, crowd_nodes, lambda _material, own: {"atPlaces": own}, _own_material)
        _dbg("materials", "figures drawn at places took materials of their own",
             trace_id=trace_id, place_lists=len(place_lists), copied_materials=copies,
             equal_figures=len(same_as))

    if prop_numbers:
        copies = prop_colors_1800.choose_placed(merged, prop_nodes)
        _dbg("materials", "props took a colour of their own",
             trace_id=trace_id, placements=len(prop_nodes), copied_materials=copies)

    if randoms:
        copies = model_random.choose_placed(merged, placed_nodes)
        _dbg("materials", "models took their random colours and lit windows",
             trace_id=trace_id, placements=len(placed_nodes), copied_materials=copies)

    manifest["omittedPlacementCount"] = len(omitted)
    manifest["omittedPlacementExamples"] = omitted[:OMITTED_EXAMPLE_LIMIT]
    manifest["uniqueRdmResources"] = len(parsed)

    for opt in ("samplers", "textures", "images", "materials", "skins"):
        if opt in merged and not merged[opt]:
            del merged[opt]

    total_len = len(package.binary) + -len(package.binary) % 4
    merged["buffers"][0]["byteLength"] = total_len
    if out_glb is None:
        out_glb = glb_pieces.made(merged, package.binary)
    else:
        total_len = glb_io.write_glb_file(out_glb, merged, package.binary)
    _dbg("merge", "glb merged", trace_id=trace_id, out=glb_pieces.label(out_glb),
         nodes=len(merged["nodes"]),
         meshes=len(merged["meshes"]), materials=len(merged.get("materials", [])),
         textures=package.total_textures, images=len(merged.get("images", [])),
         shared_images=package.shared_images,
         requested_placements=manifest["requestedPlacements"],
         merged_placements=manifest["mergedPlacements"],
         omitted_placements=manifest["omittedPlacementCount"],
         bytes=total_len)
    return out_glb, package.total_textures
