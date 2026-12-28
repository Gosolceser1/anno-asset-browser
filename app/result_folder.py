"""The folder to open after an extraction: the object's own, not the top of the
output folder that keeps the game's eight levels of folders below it."""
from __future__ import annotations

import os
import posixpath
import subprocess


def folder_of(out, paths):
    """The deepest folder in *out* that holds all of *paths* (files or folders
    as the game names them); *out* itself when none of them is there."""
    found = []
    for path in paths:
        low = path.replace("\\", "/").strip("/")
        names = [low]
        if low.lower().startswith("shared/"):       # 117 reads data/ there
            names.append("data/" + low[7:])
        for name in names:
            place = os.path.join(out, *name.split("/"))
            if not os.path.isdir(place):
                place = os.path.join(out, *posixpath.dirname(name).split("/"))
            if os.path.isdir(place):
                found.append(os.path.abspath(place))
                break
    if not found:
        return out
    return os.path.commonpath(found)


def show_file(path):
    """Open the folder of *path* with the file selected; False when it is gone."""
    path = os.path.abspath(path)
    if not os.path.isfile(path):
        return False
    # As one line: Explorer wants quotes around the path only.
    subprocess.Popen(f'explorer /select,"{path}"')
    return True
