"""A line of the card that shows the textures of a material as small pictures, and below
each what its file's name has that the others' have not."""
from __future__ import annotations

import os.path
import re
import tkinter as tk
from pathlib import PurePosixPath
from tkinter import font as fonts
from tkinter import ttk
from typing import NamedTuple

import late_picture
from part_titles import MAP
from tooltip import ToolTip

IN_A_ROW = 4
MOST = 2 * IN_A_ROW     # pictures; how many more there are stands below them
APART = "6p"            # between two pictures; in points, as the letters below them are
NOT_SHIPPED = "not in the game's files"
ENLARGE, COPY = "Click to see it large", "Click to copy"
SHIPPED_SIZE = re.compile(r"_\d+$")     # wood_norm_0.dds: which size of the picture
WORD = re.compile(r"[^\W\d_]{2}")


class TexturesLine(NamedTuple):
    label: str
    text: str           # the names below each other
    files: tuple        # (the CFG that names it, its whole path) of each
    same_kind: bool = False     # one of each material, not all of one

    @property
    def paths(self):
        return [path for _cfg, path in self.files]

    def in_words(self):
        """The line for where there is no room for pictures, all paths to copy."""
        return self.label, self.text, "\n".join(self.paths)


def captions(files, same_kind=False):
    """What tells *files* apart: "diff", "norm" of wood_diff.psd and wood_norm_0.dds, and
    "skin_dye_01" beside them, which shares no word with another. Of files of the
    *same_kind* it is not the kind: "wood", "roof" of wood_diff.psd and roof_diff.psd. The
    start stays where the rest is no word ("worker_06"), or the same for several."""
    stems = [SHIPPED_SIZE.sub("", path.stem) if path.suffix.lower() == ".dds" else path.stem
             for path in map(PurePosixPath, files)]
    if same_kind:
        bare = [MAP.sub("", stem) for stem in stems]
        stems = [name if bare.count(name) == stems.count(stem) else stem
                 for name, stem in zip(bare, stems)]
    rests = [stem[_shared(stem, stems[:at] + stems[at + 1:]):] for at, stem in enumerate(stems)]
    return [rest if WORD.search(rest) and rests.count(rest) == 1 else stem
            for rest, stem in zip(rests, stems)]


def _shared(stem, others):
    """How much of the start of *stem* one of *others* has too, in whole words."""
    return max((os.path.commonprefix((stem, other)).rfind("_") + 1 for other in others),
               default=0)


class TextureStrip(tk.Frame):
    """The pictures of one TexturesLine, each with its name below, on the card of *viewer*,
    which gives them and shows one large on a click; a click on a name does *copy*(path)."""

    def __init__(self, parent, line, viewer, copy, wide, **look):
        super().__init__(parent, background=parent.cget("background"))
        self._copy, self._colors = copy, viewer.colors
        apart = self.winfo_pixels(APART)
        size = (wide - (IN_A_ROW - 1) * apart) // IN_A_ROW
        room, side = (size, "n") if len(line.files) > 1 else (wide, "w")
        font = fonts.Font(root=self, font=look["font"])
        said = captions(line.paths, line.same_kind)
        for number, (named, caption) in enumerate(zip(line.files[:MOST], said)):
            (_cfg, path), (row, column) = named, divmod(number, IN_A_ROW)
            picture = self._label(
                f"{path}\n{ENLARGE}", lambda at=number: viewer.large_texture.show(line, at), **look)
            late_picture.fill(picture, named, size, viewer.on_texture, text=NOT_SHIPPED,
                              wraplength=size)
            picture.grid(row=2 * row, column=column, sticky="w", padx=(0, apart))
            name = self._caption(path, text=_in_lines(caption, font, room), justify="center",
                                 **look)
            name.grid(row=2 * row + 1, column=column, sticky=side, padx=(0, apart),
                      pady=(0, "1.5p"))
        more = "\n".join(line.paths[MOST:])
        if more:
            self._caption(more, text=f"and {len(line.files) - MOST} more", **look).grid(
                columnspan=IN_A_ROW, sticky="w")

    def _caption(self, paths, **look):
        return self._label(f"{paths}\n{COPY}", lambda: self._copy(paths), **look)

    def _label(self, hint, clicked, **look):
        """A label with a *hint* under the mouse; *clicked*() is what a click does."""
        label = ttk.Label(self, cursor="hand2", **look)
        label.bind("<Button-1>", lambda _event: clicked())
        ToolTip(label, hint, self._colors)
        return label


def _in_lines(text, font, wide):
    """*text* in one line of at most *wide* pixels, or in two that part after a "_". What is
    too long for that loses its start: the end of a texture's name tells what it is for."""
    for start in range(len(text)):
        left = f"…{text[start:]}" if start else text
        if font.measure(left) <= wide:
            return left
        parted = [(left[:at.end()], left[at.end():]) for at in re.finditer("_", left)]
        widest, best = min(((max(map(font.measure, lines)), lines) for lines in parted),
                           default=(wide + 1, ()))
        if widest <= wide:
            return "\n".join(best)
    return text
