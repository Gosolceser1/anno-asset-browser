"""Blender viewport settings the app raises whenever it opens a model or project."""
import bpy

VIEWPORT_ANISOTROPIC_FILTER = "FILTER_16"


def sharpen_textures(log):
    """Viewport anisotropic filtering at 16x (Blender's default is 2x).

    Anno walls are seen at steep angles; at 2x their full-size ``_0`` textures
    blur in the viewport although nothing was downscaled. A Blender preference,
    so it carries over to the user's other files (asked for by the user).
    """
    system = bpy.context.preferences.system
    previous = getattr(system, "anisotropic_filter", "")
    if previous == VIEWPORT_ANISOTROPIC_FILTER:
        return
    try:
        system.anisotropic_filter = VIEWPORT_ANISOTROPIC_FILTER
        log("viewport anisotropic filtering raised", previous=previous,
            current=VIEWPORT_ANISOTROPIC_FILTER)
    except (AttributeError, TypeError) as exc:
        log("could not raise viewport anisotropic filtering", level="WARN",
            previous=previous, error=f"{type(exc).__name__}: {exc}")
