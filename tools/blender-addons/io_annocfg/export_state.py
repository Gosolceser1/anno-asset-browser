# ##### BEGIN GPL LICENSE BLOCK #####
#
# This program is free software; you can redistribute it and/or
# modify it under the terms of the GNU General Public License
# as published by the Free Software Foundation; either version 2
# of the License, or (at your option) any later version.
#
# ##### END GPL LICENSE BLOCK #####
"""Temporarily prepare an object for Anno export and restore its Blender state."""
from __future__ import annotations

from contextlib import contextmanager


def _copy(value):
    copier = getattr(value, "copy", None)
    return copier() if callable(copier) else value


def _contains(collection, obj):
    try:
        if obj.name in collection:
            return True
    except (AttributeError, TypeError):
        pass
    try:
        return obj in collection
    except TypeError:
        return False


@contextmanager
def temporary_export_state(obj, context, objects, meshes, mirror_mesh):
    """Yield with a world-space, mirrored mesh copy selected; restore state on every exit."""
    parent = obj.parent
    world_matrix = _copy(obj.matrix_world)
    matrix_basis = _copy(obj.matrix_basis)
    parent_inverse = _copy(obj.matrix_parent_inverse)
    location = _copy(obj.location)
    scale = _copy(obj.scale)
    rotation_mode = obj.rotation_mode
    if rotation_mode == "QUATERNION":
        rotation_name = "rotation_quaternion"
    elif rotation_mode == "AXIS_ANGLE":
        rotation_name = "rotation_axis_angle"
    else:
        rotation_name = "rotation_euler"
    rotation = _copy(getattr(obj, rotation_name))

    original_data = obj.data
    temporary_data = (
        original_data.copy()
        if original_data is not None and hasattr(original_data, "vertices")
        else None
    )
    selected_before = tuple(context.selected_objects)
    active_before = context.view_layer.objects.active
    restore_errors = []

    def restore(label, action):
        try:
            action()
        except Exception as exc:  # noqa: BLE001 - attempt every independent restoration
            restore_errors.append(f"{label}: {type(exc).__name__}: {exc}")

    try:
        if temporary_data is not None:
            obj.data = temporary_data
        obj.parent = None
        obj.matrix_world = world_matrix
        if temporary_data is not None:
            for vertex in temporary_data.vertices:
                vertex.co = world_matrix @ vertex.co
        obj.matrix_world.identity()
        mirror_mesh(obj)

        for other_object in tuple(context.selected_objects):
            if other_object != obj:
                other_object.select_set(False)
        obj.select_set(True)
        context.view_layer.objects.active = obj
        yield
    finally:
        if temporary_data is not None:
            restore("mesh data", lambda: setattr(obj, "data", original_data))
        restore("parent", lambda: setattr(obj, "parent", parent))
        restore("parent inverse", lambda: setattr(obj, "matrix_parent_inverse", parent_inverse))
        restore("rotation mode", lambda: setattr(obj, "rotation_mode", rotation_mode))
        restore("basis matrix", lambda: setattr(obj, "matrix_basis", matrix_basis))
        restore("location", lambda: setattr(obj, "location", location))
        restore("rotation", lambda: setattr(obj, rotation_name, rotation))
        restore("scale", lambda: setattr(obj, "scale", scale))

        if temporary_data is not None and getattr(temporary_data, "users", 0) == 0:
            restore("temporary mesh cleanup", lambda: meshes.remove(temporary_data))

        for current in tuple(context.selected_objects):
            restore(f"deselect {getattr(current, 'name', '<object>')}",
                    lambda current=current: current.select_set(False))
        for previous in selected_before:
            if _contains(objects, previous):
                restore(f"restore selection for {previous.name}",
                        lambda previous=previous: previous.select_set(True))
        restored_active = (
            active_before
            if active_before is None or _contains(objects, active_before)
            else None
        )
        restore("active object",
                lambda: setattr(context.view_layer.objects, "active", restored_active))

        if restore_errors:
            raise RuntimeError("Could not fully restore Blender export state: "
                               + "; ".join(restore_errors))
