"""Fold a stack of ORIENTATION_TRANSFORMs into the first one (pure Python).

An entry's <Transformer> may hold several ORIENTATION_TRANSFORMs (358 stacks
in 117, 59 in 1800). The game composes them outer-first, M1 * M2 * ...; the
game's own baked shared/ meshes put every child vertex exactly there
(docs/shared/engine/game-data-scan.md section 6). Import used only the first one, so a
stacked part sat up to ~2 m from where the game shows it, while export kept
the later configs, so what Blender showed was not what the game would draw.

``fold_orientation_stack`` writes the composed placement into the first
config and removes the later ones, as anno-editor's ``set_placement`` does.
It only folds when one position/rotation/scale reproduces the composed matrix
(uniform scales always do); otherwise the stack is left as it is.

Only the leading configs that always run are folded. One with ``Conditions``
runs while the object's state has one of those bits up (117's auxilia turn
their shield under 4096, for the shield wall), and a BONELINK_TRANSFORM puts
the entry on its bone, so what follows either is a step of its own: folding it
in turned the shield for good and lost the condition on export.
"""
from __future__ import annotations

import xml.etree.ElementTree as ET

ORIENTATION = "ORIENTATION_TRANSFORM"
BONELINK = "BONELINK_TRANSFORM"
_TOLERANCE = 1e-5


def _num(config, tag, default):
    text = config.findtext(tag)
    try:
        return float(text) if text is not None and text.strip() else default
    except ValueError:
        return default


def _components(config):
    position = tuple(_num(config, f"Position.{axis}", 0.0) for axis in "xyz")
    rotation = tuple(_num(config, f"Rotation.{axis}", 0.0) for axis in "xyz") \
        + (_num(config, "Rotation.w", 1.0),)
    norm = sum(value * value for value in rotation) ** 0.5
    rotation = tuple(value / norm for value in rotation) if norm > 1e-8 else (0.0, 0.0, 0.0, 1.0)
    uniform = _num(config, "Scale", 1.0)
    if any(config.find(f"Scale.{axis}") is not None for axis in "xyz"):
        base = tuple(_num(config, f"Scale.{axis}", uniform) for axis in "xyz")
    else:
        base = (uniform, uniform, uniform)
    scale = tuple(b * _num(config, f"NonUniformScale.{axis}", 1.0) for b, axis in zip(base, "xyz"))
    return position, rotation, scale


def _matrix(position, rotation, scale):
    """Column-major 4x4, the same layout as package_glb.orient_matrix."""
    qx, qy, qz, qw = rotation
    sx, sy, sz = scale
    xx, yy, zz = qx * qx, qy * qy, qz * qz
    xy, xz, yz = qx * qy, qx * qz, qy * qz
    wx, wy, wz = qw * qx, qw * qy, qw * qz
    return [
        (1 - 2 * (yy + zz)) * sx, (2 * (xy + wz)) * sx, (2 * (xz - wy)) * sx, 0.0,
        (2 * (xy - wz)) * sy, (1 - 2 * (xx + zz)) * sy, (2 * (yz + wx)) * sy, 0.0,
        (2 * (xz + wy)) * sz, (2 * (yz - wx)) * sz, (1 - 2 * (xx + yy)) * sz, 0.0,
        position[0], position[1], position[2], 1.0,
    ]


def _mul(a, b):
    return [sum(a[k * 4 + row] * b[col * 4 + k] for k in range(4))
            for col in range(4) for row in range(4)]


def _quat_mul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz)


def orientation_configs(node: ET.Element) -> list[ET.Element]:
    transformer = node.find("Transformer")
    if transformer is None:
        return []
    return [config for config in transformer.findall("Config")
            if (config.findtext("ConfigType") or "").strip() == ORIENTATION]


def leading_run(node: ET.Element) -> list[ET.Element]:
    """The first orientation configs that always run, one right after another."""
    run = []
    transformer = node.find("Transformer")
    for config in () if transformer is None else transformer.findall("Config"):
        kind = (config.findtext("ConfigType") or "").strip()
        if kind == BONELINK and run:
            break
        if kind == ORIENTATION:
            if (config.findtext("Conditions") or "0").strip() not in ("", "0"):
                break
            run.append(config)
    return run


def composed(configs) -> tuple:
    """(matrix, position, rotation, scale) of the stack, outer-first."""
    parts = [_components(config) for config in configs]
    matrix = _matrix(*parts[0])
    rotation, scale = parts[0][1], parts[0][2]
    for position_i, rotation_i, scale_i in parts[1:]:
        matrix = _mul(matrix, _matrix(position_i, rotation_i, scale_i))
        rotation = _quat_mul(rotation, rotation_i)
        scale = tuple(a * b for a, b in zip(scale, scale_i))
    return matrix, (matrix[12], matrix[13], matrix[14]), rotation, scale


def _set(config, tag, value):
    child = config.find(tag)
    if child is None:
        child = ET.SubElement(config, tag)
    child.text = format(value, ".9g")


def _write_scale(config, scale):
    """Uniform scale goes to <Scale>; otherwise to NonUniformScale.xyz."""
    for tag in ("Scale.x", "Scale.y", "Scale.z"):
        child = config.find(tag)
        if child is not None:
            config.remove(child)
    if abs(scale[0] - scale[1]) <= _TOLERANCE and abs(scale[0] - scale[2]) <= _TOLERANCE:
        _set(config, "Scale", scale[0])
        for axis in "xyz":
            child = config.find(f"NonUniformScale.{axis}")
            if child is not None:
                child.text = "1"
        return
    _set(config, "Scale", 1.0)
    for axis, value in zip("xyz", scale):
        _set(config, f"NonUniformScale.{axis}", value)


def fold_orientation_stack(node: ET.Element) -> str:
    """Fold *node*'s stack; returns "single", "folded", "kept" (not exact) or
    "separate" (the later configs are steps of their own)."""
    if len(orientation_configs(node)) < 2:
        return "single"
    configs = leading_run(node)
    if len(configs) < 2:
        return "separate"
    matrix, position, rotation, scale = composed(configs)
    if max(abs(a - b) for a, b in zip(matrix, _matrix(position, rotation, scale))) > _TOLERANCE:
        return "kept"
    first = configs[0]
    for axis, value in zip("xyz", position):
        _set(first, f"Position.{axis}", value)
    for axis, value in zip("xyzw", rotation):
        _set(first, f"Rotation.{axis}", value)
    _write_scale(first, scale)
    transformer = node.find("Transformer")
    for config in configs[1:]:
        transformer.remove(config)
    return "folded"
