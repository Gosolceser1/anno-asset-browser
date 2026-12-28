"""The card in the corner of an open exploded view: what the game's files say
about the object, or what is known about the part or floor that was clicked."""
from __future__ import annotations

import tkinter as tk
from tkinter import font as fonts
from tkinter import ttk
from typing import NamedTuple

from goods_line import GoodsLine, GoodsRow
from texture_strip import TexturesLine, TextureStrip

# Lengths are in points, as the letters are: so all of it grows with the screen's scale.
EDGE = "6p"             # to the picture's edges
LARGER = 1              # than the names beside the model
WRAP = "260p"           # the longest line
COPIED = "Copied: {}"
TOO_LOW = "The window is too low to open {} here."
MOST_WIDE = 0.7         # of the picture; a larger card is not shown
MOST_HIGH = 0.92        # below the hint
GAP = ()                # among the lines: a new group starts
BETWEEN = "6p"          # two groups
SHUT, OPEN = "\N{BLACK RIGHT-POINTING SMALL TRIANGLE}", "\N{BLACK DOWN-POINTING SMALL TRIANGLE}"
REMEMBERED = "card_sections"    # in the app's settings: Card.opened


class Section(NamedTuple):
    """The first line of a group that folds. Shut, it shows the group's first line."""
    title: str


class Action(NamedTuple):
    """Something to do instead of something to know: a click copies *copied*."""
    text: str
    copied: str


class Card:
    """A small table over the picture of one MeshViewer; no part of a saved one."""

    opened = []         # titles of the Sections the user opened, for every object

    def __init__(self, viewer):
        self.viewer = viewer
        self._frame = None
        self._cells = []            # the labels of each group it shows
        self._content = None        # (title, description, lines) it shows
        self._left_out = 0          # groups at the end that the picture has no room for
        self._brief = False         # it has no room for lists either: one line each
        self._shut = 0              # opened sections, the first ones, without room
        self._room = None           # the size of the picture then

    @classmethod
    def remember_in(cls, settings):
        """Open what was open at the end of the last run, and keep it in *settings*, which the
        app saves when it is closed."""
        saved = settings.get(REMEMBERED)
        cls.opened = settings[REMEMBERED] = list(dict.fromkeys(
            title for title in (saved if isinstance(saved, list) else ())
            if isinstance(title, str)))

    def show(self, content):
        """Show ``(title, description, lines)``, or nothing. A line is ``(label,
        text)``, clicked_facts.Line when a click copies something longer, a
        GoodsLine, a TexturesLine or an Action. GAP starts a new group, which folds
        when a Section is its first line. When the picture is too low, lists and
        textures take one line each, then sections are shut, the one opened last at
        last, and then the last groups go."""
        room = self._free()
        if content != self._content or (room != self._room and content is not None):
            fresh = content != self._content or room[1] > self._room[1]
            self._content, self._room = content, room
            if fresh:
                self._start_over()
            self._shrink()
        if self._frame is not None:
            self._place()

    def _start_over(self):
        self._left_out, self._brief, self._shut = 0, False, 0
        self._rebuild()

    def _shrink(self):
        """Leave out what the picture has no room for."""
        if self._frame is None or self._fits():
            return
        if not self._brief:
            self._brief = True
            self._rebuild()
        groups = _groups(self._content[2])
        while not self._fits() and self._shut < len(self._open_in(groups)):
            self._shut += 1
            self._rebuild()
        while not self._fits() and self._left_out < len(groups) - 1:
            self._left_out += 1
            for cell in self._cells.pop():
                cell.grid_remove()
            self._frame.update_idletasks()

    def _open_in(self, groups):
        """The titles of the opened sections among *groups*, the last opened last."""
        there = {group[0].title for group in groups if isinstance(group[0], Section)}
        return [title for title in self.opened if title in there]

    def _fold(self, title):
        """A click on the title of a section opens it, or shuts it."""
        shown = self._open_in(_groups(self._content[2]))[self._shut:]
        if title in self.opened:
            self.opened.remove(title)
        if title not in shown:      # one without room is opened again, as the last
            self.opened.append(title)
        self._start_over()
        self._shrink()
        self._place()
        if title in self.opened and self._shut == len(
                self._open_in(_groups(self._content[2]))):
            self.viewer._flash_hint(TOO_LOW.format(title))
        self.viewer.render()        # the names make room for it

    def _rebuild(self):
        if self._frame is not None:
            self._frame.destroy()
            self._frame = None
        if self._content is not None:
            title, description, lines = self._content
            groups = _groups(_in_brief(lines) if self._brief else lines)
            self._build(title, description, groups[:len(groups) - self._left_out])

    def size(self):
        """``(wide, high)`` of the picture's lower left corner that it takes."""
        if self._frame is None or not self._frame.winfo_manager():
            return 0, 0
        edges = 2 * self._frame.winfo_pixels(EDGE)
        return (self._frame.winfo_reqwidth() + edges,
                self._frame.winfo_reqheight() + edges + self.viewer._auto_hide.covers())

    def _build(self, title, description, groups):
        style, styles = self.viewer._label_style, ttk.Style(self.viewer)
        self._frame = frame = tk.Frame(self.viewer, padx=EDGE, pady="4.5p",
                                       background=styles.lookup(style, "background"))
        frame.lift(self.viewer.canvas)      # and no higher: what lies over the picture hides it
        self._wide = frame.winfo_pixels(WRAP)
        frame.columnconfigure(1, weight=1)      # a row across both widens the values
        small, plain, bold = _fonts(frame, styles.lookup(style, "font") or "TkDefaultFont")
        self._small = {"style": style, "font": small}
        self._quiet = {"style": style, "font": plain}
        self._bright = {**self._quiet, "foreground": self.viewer.colors["fg"]}
        ttk.Label(frame, text=title, wraplength=WRAP, **{**self._bright, "font": bold}).grid(
            columnspan=2, sticky="w")
        if description:
            ttk.Label(frame, text=description, wraplength=WRAP, **self._quiet).grid(
                columnspan=2, sticky="w")
        opened = self._open_in(_groups(self._content[2]))[self._shut:]
        self._cells, above = [], BETWEEN
        for group in groups:
            cells, is_shut = [], False
            if isinstance(group[0], Section):
                (section,), *group = group
                is_shut = section not in opened
                first = self._value(_with_label(group[0], section)) if is_shut else None
                cells += self._row(self._heading(section, is_shut), first, above)
                group, above = () if is_shut else group, 0
            for line in group:
                cells += self._line(line, above)
                above = 0
            self._cells.append(cells)
            above = 0 if is_shut else BETWEEN       # shut sections stand close together
        frame.update_idletasks()

    def _heading(self, section, is_shut):
        """The title of a *section*; a click opens it, or shuts it."""
        heading = ttk.Label(self._frame, text=f"{SHUT if is_shut else OPEN} {section}",
                            cursor="hand2", **self._bright)
        heading.bind("<Button-1>", lambda _event: self._fold(section))
        return heading

    def _line(self, line, above):
        """Put *line* into a new row; the widgets of it."""
        across = self._across(line)
        if across is None:
            name = ttk.Label(self._frame, text=line[0], **self._quiet)
            return self._row(name, self._value(line), above)
        across.grid(row=self._frame.grid_size()[1], column=0, columnspan=2, sticky="w",
                    pady=(above, 0))
        return (across,)

    def _row(self, name, value, above):
        """Put *name* and *value* into a new row; the widgets of it."""
        row = self._frame.grid_size()[1]
        name.grid(row=row, column=0, sticky="nw", padx=(0, "7.5p"), pady=(above, 0))
        if value is None:
            return (name,)
        value.grid(row=row, column=1, sticky="w", pady=(above, 0))
        return name, value

    def _across(self, line):
        """The widget of a *line* that has no label beside it, None of any other."""
        if isinstance(line, TexturesLine) and self.viewer.on_texture is not None:
            return TextureStrip(self._frame, line, self.viewer, self._copy, self._wide,
                                **self._small)
        if isinstance(line, Action):
            underlined = *self._bright["font"], "underline"
            link = ttk.Label(self._frame, text=line.text, cursor="hand2",
                             **{**self._bright, "font": underlined})
            link.bind("<Button-1>", lambda _event: self._copy(line.copied))
            return link
        return None

    def _value(self, line):
        """The widget with what *line* says; a click copies it."""
        if isinstance(line, GoodsLine):
            return GoodsRow(self._frame, line, self.viewer.on_icon, self._copy, self._wide,
                            self.viewer.colors, **self._bright)
        if isinstance(line, TexturesLine):
            line = line.in_words()
        _label, text, *copied = line
        value = ttk.Label(self._frame, text=text, wraplength=WRAP, cursor="hand2",
                          **self._bright)
        value.bind("<Button-1>", lambda _event: self._copy("".join(copied) or text))
        return value

    def _copy(self, text):
        self.viewer.clipboard_clear()
        self.viewer.clipboard_append(text)
        first, *more = text.splitlines()
        self.viewer._flash_hint(
            COPIED.format(first + (f" and {len(more)} more" if more else "")))

    def _free(self):
        """``(wide, high)`` of the picture above the player bar."""
        canvas = self.viewer.canvas
        return canvas.winfo_width(), canvas.winfo_height() - self.viewer._auto_hide.covers()

    def _fits(self):
        wide, high = self._free()
        return (self._frame.winfo_reqheight() <= MOST_HIGH * high
                and self._frame.winfo_reqwidth() <= MOST_WIDE * wide)

    def _place(self):
        frame = self._frame
        if not self._fits():
            frame.place_forget()
            return
        edge = frame.winfo_pixels(EDGE)
        lower_edge = -edge - self.viewer._auto_hide.covers()
        if frame.place_info().get("y") != str(lower_edge):
            frame.place(in_=self.viewer.canvas, x=edge, rely=1.0, y=lower_edge, anchor="sw")


def _in_brief(lines):
    """*lines* with a list as its first name and how many more there are, textures
    without their pictures; a click still copies all of it."""
    for line in lines:
        if isinstance(line, TexturesLine):
            line = line.in_words()
        if line != GAP and not isinstance(line, (Section, Action)) and "\n" in line[1]:
            label, text, *copied = line
            names = "".join(copied) or text
            line = label, f"{text.splitlines()[0]} and {len(names.splitlines()) - 1} more", names
        yield line


def _with_label(line, title):
    """*line* beside the *title* of its section, in place of its label; a click copies
    the same."""
    label, text, *copied = line
    return label, text if label == title else f"{label} {text}", "".join(copied) or text


def _groups(lines):
    """*lines* in the groups that GAP parts, without empty ones: a Section alone is one."""
    groups = [[]]
    for line in lines:
        if line == GAP:
            groups.append([])
        else:
            groups[-1].append(line)
    return [group for group in groups
            if any(not isinstance(line, Section) for line in group)]


def _fonts(widget, font):
    """The card's small font, which is *font*, and its plain and bold one, a little larger."""
    known = fonts.Font(root=widget, font=font).actual()
    # Tk counts points up from 0 and pixels down from it.
    family, size = known["family"], known["size"]
    larger = size + (LARGER if size > 0 else -LARGER)
    return (family, size), (family, larger), (family, larger, "bold")
