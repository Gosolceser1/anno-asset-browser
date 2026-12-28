"""Finished objects of an import wait outside the scene until it is over.

Every Blender operator recalculates everything in the scene, so a large asset
(Anno 117's Coliseum) spent seconds on each lamp and each animated person.
"""
from __future__ import annotations

from contextlib import contextmanager

import bpy

_waiting = None
_newest = None


def created(obj):
    """*obj* is the newest object: the active one when the import ends."""
    global _newest
    _newest = obj


def place(obj):
    """Puts the finished *obj* in the scene's own collection, during an import at its end."""
    for collection in obj.users_collection:
        collection.objects.unlink(obj)
    if _waiting is None:
        bpy.context.scene.collection.objects.link(obj)
    else:
        _waiting.append(obj)


@contextmanager
def while_importing():
    global _waiting, _newest
    _waiting, _newest = [], None
    try:
        yield
    finally:
        waiting, _waiting = _waiting, None
        objects = bpy.context.scene.collection.objects
        for obj in waiting:
            try:
                objects.link(obj)
            except (ReferenceError, RuntimeError):
                pass                # removed again, or placed already
        _select(_newest)
        _newest = None


def _select(obj):
    objects = bpy.context.view_layer.objects
    try:
        if obj is None or obj.name not in objects:
            return
    except ReferenceError:
        return
    for other in tuple(objects.selected):
        other.select_set(False)
    obj.select_set(True)
    objects.active = obj
