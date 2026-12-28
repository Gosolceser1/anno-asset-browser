"""The game's own icon of an object: assets.xml names it (Standard/IconFilename)
for the asset whose CFG it is, and the archives hold it as a DDS."""
from __future__ import annotations

import posixpath
import queue
import threading

SIZE = 28       # pixels a side


def names(guid_index, own=None):
    """{cfg path: icon file as assets.xml writes it}, from the record that also
    gives the name in the list. 117's shared/ copies answer too."""
    found = {}
    for path, records in (guid_index or {}).items():
        record = (own or {}).get(path.lower()) or next((r for r in records if r.get("template")), None) or {}
        icon = record.get("icon")
        if icon:
            low = path.lower()
            found[low] = icon
            if low.startswith("data/"):
                found.setdefault("shared/" + low[5:], icon)
    return found


def shipped(icon, files):
    """The path in *files* that holds *icon*: assets.xml says .png, the archives
    have <name>_0.dds (the largest of a set) or <name>.dds. "" when NOT FOUND."""
    low = icon.replace("\\", "/").lstrip("/").lower()
    stem = posixpath.splitext(low)[0]
    return next((path for path in (low, stem + "_0.dds", stem + ".dds") if path in files), "")


def by_resolution(files):
    """Anno 117: {path below data/ui/<resolution>/, no ending: file}.

    Its assets.xml names data/ui/fhd/..., the archives hold the same path in
    another resolution folder (data/ui/4k/... in the installed game). Which one
    is read from the archives; a path that several folders have is left out.
    INFERRED from the shipped files: the reader in Anno117.exe is not decoded.
    """
    found = {}
    for path in files:
        if path.startswith("data/ui/") and path.endswith("_0.dds") and path.count("/") > 3:
            below = path.split("/", 3)[3][:-len("_0.dds")]
            found[below] = "" if below in found else path
    return found


def shipped_117(icon, files, resolutions):
    """shipped(), then the same picture in another resolution folder."""
    direct = shipped(icon, files)
    low = posixpath.splitext(icon.replace("\\", "/").lstrip("/").lower())[0]
    if direct or low.count("/") < 4 or not low.startswith("data/ui/"):
        return direct
    return resolutions.get(low.split("/", 3)[3], "")


class IconStore:
    """Icons as Tk pictures, read on one thread of its own and kept."""

    def __init__(self, load, post):
        """*load*(key): the PIL picture or None, off the UI thread.
        *post*(function): runs it on the UI thread."""
        self._load, self._post = load, post
        self._kept = {}             # key -> PhotoImage, None: there is none
        self._waiting = {}          # key -> (what to call with it, what without one)
        self._wanted = queue.Queue()
        self._thread = None

    def give(self, key, done, absent=None):
        """Call *done*(picture) now or once it is read, *absent*() when there is none."""
        if key in self._kept:
            _answer(self._kept[key], done, absent)
            return
        waiting = self._waiting.setdefault(key, [])
        waiting.append((done, absent))
        if len(waiting) > 1:
            return
        self._wanted.put(key)
        if self._thread is None:
            self._thread = threading.Thread(target=self._work, daemon=True)
            self._thread.start()

    def _work(self):
        while True:
            key = self._wanted.get()
            picture = self._load(key)
            self._post(lambda k=key, p=picture: self._ready(k, p))

    def _ready(self, key, picture):
        if picture is not None:
            from PIL import ImageTk
            picture = ImageTk.PhotoImage(picture)
        self._kept[key] = picture
        for done, absent in self._waiting.pop(key, ()):
            _answer(picture, done, absent)


def _answer(picture, done, absent):
    if picture is not None:
        done(picture)
    elif absent is not None:
        absent()
