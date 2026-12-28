"""The compiled parts of the app (folder rust), each a library beside tools/bin's programs.

A part that is missing, of another version or not for this system is None here, and its Python
twin does the work: nothing may depend on a library being there.
"""
from __future__ import annotations

import ctypes
import os

FOLDER = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "tools", "bin")
REFUSED = 1                 # what was told does not fit, or there is no answer
DONE = 0                    # rust/bridge: any other answer means that nothing may be used
OFF = "ANNO_NO_RUST"        # set in the environment: Python does all of it, to compare
_known = {}


def load(area, version, folder=FOLDER):
    """The library of *area* if it is of *version*, else None. ctypes lets go of Python's lock
    while a function of it runs."""
    key = area, version, folder
    if key not in _known:
        _known[key] = None if os.environ.get(OFF) else _load(area, version, folder)
    return _known[key]


def _load(area, version, folder):
    name = f"anno_{area}"
    try:
        library = ctypes.CDLL(os.path.join(folder, name + ".dll"))
        tell = getattr(library, name + "_version")
    except (OSError, AttributeError):
        return None
    tell.restype, tell.argtypes = ctypes.c_uint32, ()
    return library if tell() == version else None
