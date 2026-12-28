"""What surrounds a text on show: line numbers, the files it names, and its menu."""
from __future__ import annotations

import posixpath
import re
import tkinter as tk
import tkinter.font as tkfont

import popup_menu

_GAME_PATH = re.compile(r"data[/\\][^\s\"'<>|]+\.[A-Za-z0-9]{2,7}\b", re.IGNORECASE)
_NAMED = re.compile(r"[^\"'<>|\r\n]+")
_FILE = re.compile(r"[^:*?]+\.[A-Za-z][A-Za-z0-9]{1,6}\Z")
CLICK_PIXELS = 4        # a longer way with the button held marks text

_C_WORDS = ("break case cbuffer const continue default discard do else enum for if in inout out "
            "return shared static struct switch typedef uniform while").split()
_LUA_WORDS = ("and break do else elseif end false for function goto if in local nil not or repeat "
              "return then true until while").split()
_PY_WORDS = ("and as assert break class continue def del elif else except False finally for from "
             "global if import in is lambda None nonlocal not or pass raise return True try while "
             "with yield").split()
_STRING = r"\"(?:\\.|[^\"\\\r\n])*\"|'(?:\\.|[^'\\\r\n])*'"


def _language(comment, words, directive=r"(?!)"):
    return re.compile(rf"(?P<xml_comment>{comment})|(?P<xml_string>{_STRING})"
                      rf"|(?P<xml_declaration>{directive})"
                      rf"|(?P<xml_value>\b(?:{'|'.join(words)})\b)", re.MULTILINE)


_SHADER = _language(r"//[^\r\n]*|/\*[\s\S]*?(?:\*/|\Z)", _C_WORDS, r"^[ \t]*#[ \t]*\w+")
_LANGUAGES = {
    ".fx": _SHADER, ".fxh": _SHADER, ".hlsl": _SHADER, ".usf": _SHADER, ".glsl": _SHADER,
    ".lua": _language(r"--\[\[[\s\S]*?(?:\]\]|\Z)|--[^\r\n]*", _LUA_WORDS),
    ".py": _language(r"\#[^\r\n]*", _PY_WORDS),
}


def code_spans(path, text):
    """{tag: [(start, end)]} of a script or shader, in the names of the XML
    colours: comments, strings, directives and the language's own words. None
    for other files. Few colours, so that each keeps its meaning."""
    language = _LANGUAGES.get(posixpath.splitext(path or "")[1].lower())
    if language is None:
        return None
    spans = {}
    for match in language.finditer(text):
        spans.setdefault(match.lastgroup, []).append(match.span())
    return spans


def named_file(line, column):
    """(start, end) of the file name under *column* of *line*, or None."""
    for match in _GAME_PATH.finditer(line):
        if match.start() <= column < match.end():
            return match.span()
    for match in _NAMED.finditer(line):
        if match.start() <= column < match.end():
            part = match.group()
            start = match.start() + len(part) - len(part.lstrip())
            end = start + len(part.strip())
            if start <= column < end and _FILE.match(line[start:end]):
                return start, end
    return None


class LineNumbers(tk.Canvas):
    """Beside *text*; a wrapped line has one number."""

    def __init__(self, parent, text, colors):
        super().__init__(parent, width=1, borderwidth=0, highlightthickness=0,
                         takefocus=0)
        self._text, self._job, self._wide = text, None, 1
        self._font = tkfont.nametofont("TkFixedFont")
        text.bind("<Configure>", self.later, add="+")
        self.apply_theme(colors)

    def apply_theme(self, colors):
        self._color = popup_menu.blend(self, colors["fg"], colors["log_bg"], 0.5)
        self.configure(background=colors["log_bg"])
        self.later()

    def later(self, _event=None):
        if self._job is None:
            self._job = self.after_idle(self.draw)

    def draw(self):
        self._job = None
        text = self._text
        if not text.winfo_exists():
            return
        lines = int(text.index("end-1c").split(".")[0])
        width = self._font.measure("0") * max(3, len(str(lines))) + 12
        if width != self._wide:
            self._wide = width
            self.configure(width=width)
        self.delete("all")
        first = int(text.index("@0,0").split(".")[0])
        for number in range(first, lines + 1):
            place = text.dlineinfo(f"{number}.0")
            if place is not None:
                self.create_text(width - 6, place[1], anchor="ne", text=str(number),
                                 fill=self._color, font=self._font)
            elif number > first:        # the first may begin above the edge
                break


class Links:
    """The files that *text* names open with a click. *find(name)*: the shipped
    file, or ""; *go(path)* opens it. Looked up under the pointer only."""

    def __init__(self, text, colors, find, go, copy):
        self._text, self._find, self._go, self._copy = text, find, go, copy
        self._known, self._pressed = {}, None
        self.target, self._span = "", None
        self.apply_theme(colors)
        text.bind("<Motion>", self._moved, add="+")
        text.bind("<Leave>", lambda _event: self._mark(None, ""), add="+")
        text.bind("<ButtonPress-1>", self._press, add="+")
        text.bind("<ButtonRelease-1>", self._release, add="+")
        text.bind("<Button-3>", self._menu, add="+")

    def apply_theme(self, _colors):
        self._text.tag_configure("link", underline=True)

    def _at(self, x, y):
        """((first index, last index), shipped file) under the pointer."""
        text = self._text
        index = text.index(f"@{x},{y}")
        box = text.bbox(index)
        if box is None or not box[0] <= x < box[0] + box[2]:
            return None, ""             # beside the end of the line
        row, column = map(int, index.split("."))
        line = text.get(f"{row}.0", f"{row}.end")
        span = named_file(line, column)
        if span is None:
            return None, ""
        name = line[span[0]:span[1]]
        if name not in self._known:
            self._known[name] = self._find(name)
        return (f"{row}.{span[0]}", f"{row}.{span[1]}"), self._known[name]

    def _mark(self, span, target):
        if not target:
            span = None
        if span == self._span:
            return
        self._span, self.target = span, target
        self._text.tag_remove("link", "1.0", "end")
        if span:
            self._text.tag_add("link", *span)
        self._text.configure(cursor="hand2" if span else "")

    def _moved(self, event):
        self._mark(*self._at(event.x, event.y))

    def _press(self, event):
        self._pressed = event.x, event.y

    def _release(self, event):
        pressed, self._pressed = self._pressed, None
        if pressed is None or (abs(event.x - pressed[0]) + abs(event.y - pressed[1])
                               > CLICK_PIXELS):
            return
        _span, target = self._at(event.x, event.y)
        if target:
            self._text.after_idle(self._go, target)

    def menu(self, target):
        text = self._text
        menu = tk.Menu(text, tearoff=False)
        if target:
            menu.add_command(label=f"Open {posixpath.basename(target)}",
                             command=lambda: self._go(target))
            menu.add_command(label="Copy its path", command=lambda: self._copy(target))
            menu.add_separator()
        chosen = text.tag_ranges("sel")
        menu.add_command(label="Copy", accelerator="Ctrl+C",
                         state="normal" if chosen else "disabled",
                         command=lambda: self._copy(text.get("sel.first", "sel.last")))
        menu.add_command(label="Copy all of the text",
                         command=lambda: self._copy(text.get("1.0", "end-1c")))
        return menu

    def _menu(self, event):
        span, target = self._at(event.x, event.y)
        self._mark(span, target)
        self._text.focus_set()
        popup_menu.show(self.menu(target), event.x_root, event.y_root)
        return "break"
