"""Which steps of an entry's ``<Transformer>`` run, as the engines run them.

Every entry of a CFG (MODEL, FILE, DECAL, PARTICLE, LIGHT, CLOTH, ...) starts
from a copy of its CFG instance's state (position, rotation, scale, colour,
condition mask) and runs its transform steps on it in file order. A step with
``Conditions`` runs only while the mask shares a bit with them; 0 always runs.

* ORIENTATION: ``pos += scale * rotate(quat, P); quat = quat * Q; scale *= S``.
  A failed gate skips the step alone (117's auxilia turn their shield under
  4096, which only the shield-wall sequences raise).
* BONELINK: overwrites position and rotation with the bone's pose and keeps the
  scale, so an ORIENTATION before it leaves only its scale. A failed gate
  leaves the state as it is.
* VISIBILITY: a failed gate hides the entry (cfg_text.model_hidden_reason).
* OBJECTLINK: steps of another part run here; object_links_117 and
  object_links_1800 write them into the text, each by its game's rule.
* RENDERFLAG (Anno 117's sails): sail_steps_117.

Each game was read on its own; both do the above.

* Anno1800.exe: gate 0x141cca420, ORIENTATION 0x141cb2c30, BONELINK
  0x141c907f0, VISIBILITY 0x141ccb080, step loops 0x141cbf770 (a CFG) and
  0x141cbcd20 (PROPCONTAINER).
* Anno117.exe (the analysed copy): the gate is part of each step, ORIENTATION
  0x14aa1b330, BONELINK 0x14a306d50, VISIBILITY 0x1424d8830, step loops
  0x14232b720 (FILE), 0x142323ff0 (MODEL, DECAL), 0x1424c5460 (PARTICLE),
  0x14232e760 (LIGHT), 0x14231b550 (CLOTH).
"""
from __future__ import annotations

import functools
import math
import re

import cfg_text
import shader_sources
import state_clock

ORIENTATION, BONELINK = "ORIENTATION_TRANSFORM", "BONELINK_TRANSFORM"
UNEVEN_GROUND = "UNEVENTERRAIN_TRANSFORM"      # Anno 1800 only, runtime 0x141cca700

# Axis scales that differ by less than this share are float noise of one scale.
EVEN_SCALE = 1e-6
# Blocks and states whose answer is kept (a crowd shares a few files).
_KEPT_ANSWERS = 8192
_PLACING_FIELD = re.compile(r"<((?:Position|Rotation)\.[xyzw])>[^<]*</\1>", re.I)
# 0xFFFFFFFF is the exporter's "no bone"; links that only carry conditions write 0.
NO_BONE_HASHES = (0, 0xFFFFFFFF)


def kind_of(config):
    return (cfg_text.cfg_field(config, "ConfigType") or "").strip().upper()


def conditions_of(config):
    return cfg_text.condition_bits(cfg_text.cfg_field(config, "Conditions"))


def runs(config, raised):
    """The engines' gate: any shared bit, or no Conditions at all."""
    conditions = conditions_of(config)
    return not conditions or bool(raised & conditions)


def drawn_state(block, raised):
    """The mask *block* is drawn under. An entry the viewer shows although
    nothing raises the bits it waits for (*raised* None: no sequence plays; or a
    package shown whole) stands as in the lowest state that shows it."""
    raised = raised or 0
    need = cfg_text.visibility_need(block)
    return raised if not need or raised & need else raised | cfg_text.fallback_state([need])


def bone_fields(config):
    """``(model, hash, bone, skeleton)`` of a BONELINK that names a joint, the
    unused one of hash and bone None; None for a link without a joint."""
    def digits(tag):
        value = (cfg_text.cfg_field(config, tag) or "").strip()
        return int(value) if value.isdigit() else None

    model, bone_hash, bone = digits("ModelID"), digits("BoneHash"), digits("BoneID")
    if model is None:
        return None
    if bone_hash is not None and bone_hash not in NO_BONE_HASHES:
        return model, bone_hash, None, 0
    return None if bone is None else (model, None, bone, digits("SkeletonID") or 0)


@functools.lru_cache(maxsize=_KEPT_ANSWERS)
def _running(block, state):
    """``(orientations, link)``: the ORIENTATION configs that place the entry
    under *state*, those before its bone link reduced to their scale, and the
    BONELINK config in force or None."""
    return _placing(cfg_text.transform_configs(block), state)


def _placing(configs, state):
    """``_running`` over some of an entry's steps."""
    orientations, link = [], None
    for config in configs:
        kind = kind_of(config)
        if kind not in (ORIENTATION, BONELINK) or not runs(config, state):
            continue
        if kind == ORIENTATION:
            orientations.append(config)
        elif bone_fields(config) is not None:
            link = config
            orientations = [_PLACING_FIELD.sub("", before) for before in orientations]
    return tuple(orientations), link


def orientations(block, raised=None):
    """The ORIENTATION configs that place *block* while *raised* is up."""
    return list(_running(block, drawn_state(block, raised))[0])


def bone_link(block, raised=None):
    """The BONELINK config *block* hangs by while *raised* is up, or None."""
    return _running(block, drawn_state(block, raised))[1]


def orientations_behind(block, step, raised=None):
    """The ORIENTATION configs that count behind the step number *step* of
    *block* while *raised* is up, as in ``orientations``."""
    behind = cfg_text.transform_configs(block)[step + 1:]
    return list(_placing(behind, drawn_state(block, raised))[0])


def uneven_height(config):
    """How far above the ground the step *config* sets an Anno 1800 entry: right
    on it, or None for a step that does not, such as one that has bit 0 of its
    ``Flags`` down (0x141cca737; a missing tag reads as 0, 0x141cbf1f0)."""
    if kind_of(config) != UNEVEN_GROUND:
        return None
    return 0.0 if cfg_text.condition_bits(cfg_text.cfg_field(config, "Flags")) & 1 else None


def before_ground(block, height_of, raised=None):
    """``(configs, height)`` of the last step of *block* that sets it on the ground
    while *raised* is up: the ORIENTATION configs that run before it, and how far
    above the ground it sets it (*height_of* that step). None without one."""
    state = drawn_state(block, raised)
    steps, found = [], None
    for config in cfg_text.transform_configs(block):
        if not runs(config, state):
            continue
        height = height_of(config)
        if height is not None:
            found = list(steps), height
        elif kind_of(config) == ORIENTATION:
            steps.append(config)
    return found


def first_shown(block, sequence):
    """The mask at which *sequence* first draws *block*: where the still
    placement stands. None when no sequence plays."""
    if sequence is None:
        return None
    masks = state_clock.changes(sequence)
    if not masks:
        return sequence["conditions"]
    need = cfg_text.visibility_need(block)
    return next((mask for mask in masks if not need or mask & need), masks[0])


def placements(block, sequence):
    """``[(mask, orientations)]`` of the ways *block* stands while *sequence*
    draws it, the first being its still placement; one entry when it never
    changes. States that hang it on another joint, or on none, are left out:
    the placed part follows one joint."""
    first = first_shown(block, sequence)
    start = drawn_state(block, first)
    found = [(start, *_running(block, start))]
    if sequence is None or not any(
            conditions_of(config) for config in cfg_text.transform_configs(block)
            if kind_of(config) == ORIENTATION):
        return [entry[:2] for entry in found]
    for mask in dict.fromkeys(state_clock.states(sequence)):
        state = drawn_state(block, mask)
        placed, link = _running(block, state)
        if link == found[0][2] and all(state != seen for seen, *_rest in found):
            found.append((state, placed, link))
    if len({placed for _state, placed, _link in found}) < 2:
        found = found[:1]
    return [entry[:2] for entry in found]


def listened_bits(block):
    """Every bit the placing steps of *block* wait for."""
    bits = 0
    for config in cfg_text.transform_configs(block):
        if kind_of(config) in (ORIENTATION, BONELINK):
            bits |= conditions_of(config)
    return bits


# -- one ORIENTATION step on a placement -----------------------------------------
def _axis_scales(matrix):
    return [math.sqrt(sum((x ** 2, y ** 2, z ** 2)))
            for x, y, z in (matrix[:3], matrix[4:7], matrix[8:11])]


def _determinant(matrix):
    a, b, c = (matrix[column * 4:column * 4 + 3] for column in range(3))
    return (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
            + a[2] * (b[0] * c[1] - b[1] * c[0]))


def _is_even(scales):
    return max(scales) - min(scales) <= EVEN_SCALE * max(scales)


def with_scale_of(pose, parent):
    """The unscaled *pose* with the axis scales of the matrix *parent*. A matrix
    tells a negative scale only by its mirroring: it is taken for all axes."""
    scales = _axis_scales(parent)
    if _determinant(parent) < 0.0:
        scales = [-scale for scale in scales]
    return [value * scales[index // 4] if index < 12 else value
            for index, value in enumerate(pose)]


def compose(outer, position, turn):
    """*outer* after one ORIENTATION step whose offset is *position* and whose
    rotation and scale are the columns of *turn*, or None when the plain matrix
    product is that already.

    The state holds a scale per axis beside its rotation, so a stretched parent
    does not shear a turned child: 117 multiplies the scales axis by axis
    (0x14aa1b330). 1800's state has one uniform scale, where both agree. Scales
    of mixed signs, which a matrix does not tell apart from a turn, are taken by
    the plain product; no shipped file has them.
    """
    if shader_sources.current_game() != "117":
        return None
    scales = _axis_scales(outer)
    if _is_even(scales) or min(scales) <= 0.0:
        return None
    axes = [[outer[column * 4 + row] / scales[column] for row in range(3)]
            for column in range(3)]

    def turned(vector):
        return [sum(axes[column][row] * vector[column] for column in range(3))
                for row in range(3)]

    out = []
    for column in range(3):
        rotated = turned(turn[column * 4:column * 4 + 3])
        out += [value * scales[column] for value in rotated] + [0.0]
    moved = turned(position)
    return out + [outer[12 + row] + moved[row] * scales[row] for row in range(3)] + [1.0]
