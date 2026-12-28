"""Blender's glTF exporter puts the same picture together once per material.

A game building shares a few textures between hundreds of materials, so writing its
preview took minutes. Inside ``each_picture_once`` a picture is made once and used again.
"""
from __future__ import annotations

from contextlib import contextmanager


def _recipe(export_image, mime_type):
    """What the picture is made of, or None when that cannot be told from outside."""
    if (export_image.numpy_calc is not None or export_image.original is not None
            or export_image.stored):
        return None
    channels = []
    for channel, fill in sorted(export_image.fills.items(), key=lambda item: int(item[0])):
        parts = [(name, getattr(value, "name_full", value))
                 for name, value in sorted(vars(fill).items())]
        channels.append((int(channel), type(fill).__name__, tuple(parts)))
    return mime_type, bool(export_image.is_data), tuple(channels)


def _images(export_image):
    return {fill.image.name for fill in export_image.fills.values()
            if getattr(fill, "image", None) is not None}


def remembering(encode):
    """*encode* of the exporter's ExportImage, which makes no picture twice."""
    made = {}

    def once(self, mime_type, export_settings):
        recipe = _recipe(self, mime_type)
        if recipe is None or export_settings.get("current_udim_info"):
            return encode(self, mime_type, export_settings)
        used = export_settings["exported_images"]
        if recipe not in made:
            result = encode(self, mime_type, export_settings)
            made[recipe] = result, {name: used[name] for name in _images(self) if name in used}
        result, notes = made[recipe]
        used.update(notes)
        return result

    return once


@contextmanager
def each_picture_once(log=lambda _message, **_fields: None):
    try:
        from io_scene_gltf2.blender.exp.material.encode_image import ExportImage
        original = ExportImage.encode
    except (ImportError, AttributeError) as exc:
        log("this Blender's glTF exporter is built differently; pictures are made one by one",
            error=f"{type(exc).__name__}: {exc}")
        yield
        return
    ExportImage.encode = remembering(original)
    try:
        yield
    finally:
        ExportImage.encode = original
