"""Models an import has already loaded: a building repeats the same few props
hundreds of times, and a copy costs far less than converting and loading each again.

The copies are kept only while one import runs (``while_importing``): Blender's data does not
survive an undo or another file.
"""
from __future__ import annotations

from contextlib import contextmanager

import bpy

_NAME = "anno model copy"
_kept = {}
_importing = False


@contextmanager
def while_importing():
    """Models are kept from here to the end of the block."""
    global _importing
    _importing = True
    try:
        yield
    finally:
        _importing = False
        _forget()


def show(obj):
    """Puts *obj* in the scene the way an operator would: selected and active."""
    bpy.context.collection.objects.link(obj)
    objects = bpy.context.view_layer.objects
    for other in tuple(objects.selected):
        other.select_set(False)
    obj.select_set(True)
    objects.active = obj
    return obj


def keep(key, obj):
    """Remembers *obj*, the one object the model file brought, for ``again``."""
    if not _importing or obj.type != "MESH" or obj.parent is not None or obj.modifiers or obj.animation_data:
        return
    names = obj.name, obj.data.name, [mat.name if mat else "" for mat in obj.data.materials]
    kept = obj.copy()
    kept.data = obj.data.copy()
    # Its own name, so that the next copy is counted as the importer would.
    kept.name = kept.data.name = _NAME
    for slot, material in enumerate(obj.data.materials):
        if material is not None:
            kept.data.materials[slot] = material.copy()
            kept.data.materials[slot].name = _NAME
    _kept[key] = kept, names


def again(key):
    """A new object of the model kept under *key*, in the scene, or None."""
    if key not in _kept:
        return None
    kept, (name, mesh_name, material_names) = _kept[key]
    obj = kept.copy()
    obj.data = kept.data.copy()
    obj.name, obj.data.name = name, mesh_name
    for slot, material in enumerate(kept.data.materials):
        if material is not None:
            obj.data.materials[slot] = material.copy()
            obj.data.materials[slot].name = material_names[slot]
    return show(obj)


def _forget():
    for kept, _names in _kept.values():
        mesh, materials = kept.data, [mat for mat in kept.data.materials if mat]
        bpy.data.objects.remove(kept)
        bpy.data.meshes.remove(mesh)
        for material in materials:
            bpy.data.materials.remove(material)
    _kept.clear()
