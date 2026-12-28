"""The start screen's pictures as small files. Which icon an object has is known
only once the game's object index is read, seconds after the window is up; until
then the icon of last time is shown. *VIEWS* are the objects as last seen in 3D."""
from __future__ import annotations

import hashlib
import os

KEPT = 60           # files of each kind; the oldest go first
ICONS, VIEWS = "icons", "views"
VIEW_SIZE = 480, 300


def _file(folder, game, path, kind=ICONS):
    name = hashlib.sha1(f"{game}|{path.lower()}".encode("utf-8", "replace")).hexdigest()
    return os.path.join(folder, kind, name + ".png")


def last(folder, game, path, kind=ICONS):
    """The PIL picture kept for *path*, or None."""
    if not folder:
        return None
    try:
        from PIL import Image
        with Image.open(_file(folder, game, path, kind)) as picture:
            return picture.convert("RGBA")
    except (ImportError, OSError, ValueError):
        return None


def keep(folder, game, path, picture, kind=ICONS):
    """Save *picture* unless the very same one is kept already."""
    before = last(folder, game, path, kind)
    if not folder or (before is not None and before.size == picture.size
                      and before.tobytes() == picture.convert("RGBA").tobytes()):
        return
    target = _file(folder, game, path, kind)
    fresh = f"{target}.{os.getpid()}.new"
    try:
        os.makedirs(os.path.dirname(target), exist_ok=True)
        picture.save(fresh, "PNG")
        os.replace(fresh, target)
        files = sorted((entry for entry in os.scandir(os.path.dirname(target))
                        if entry.name.endswith(".png")),
                       key=lambda entry: entry.stat().st_mtime, reverse=True)
        for entry in files[KEPT:]:
            os.remove(entry.path)
    except OSError:         # an icon later next time, nothing else
        pass


def clear(folder):
    """Remove the kept pictures; (files, bytes) removed."""
    count = size = 0
    for kind in (ICONS, VIEWS):
        try:
            files = [entry for entry in os.scandir(os.path.join(folder, kind))
                     if entry.name.endswith(".png")]
        except OSError:
            continue
        for entry in files:
            try:
                length = entry.stat().st_size
                os.remove(entry.path)
            except OSError:     # in use; the next clearing takes it
                continue
            count, size = count + 1, size + length
    return count, size


def small_view(picture, size=VIEW_SIZE):
    """The middle of a 3D view, where the object stands, cut and shrunk to *size*."""
    from PIL import ImageOps
    return ImageOps.fit(picture.convert("RGB"), size)
