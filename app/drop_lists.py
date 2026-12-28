"""Drop-down lists that look and work like the app's menus.

Tk's own list is a square box with no mark on the choice in use, its arrow sits
in a block of its own, and the mouse wheel changes the choice of a closed list:
scrolling a page with the pointer over one changed a setting unseen.
"""
from __future__ import annotations

import tkinter as tk
import tkinter.font as tkfont
from tkinter import ttk

try:
    from PIL import Image, ImageDraw, ImageTk
except ImportError:         # the app then keeps Tk's own look
    Image = None

import popup_menu

FINER = 4               # drawn this much larger, then scaled down smoothly
POST = "ttk::combobox::Post"
OWN_POST = "ttk::combobox::PostList"        # Tk's, for a list one can type into
LONG_ROWS = 16          # rows on show of such a list


def chevron(size, color):
    """An arrow head that points down, *size* px wide."""
    fine = size * FINER
    image = Image.new("RGBA", (fine, fine))
    ImageDraw.Draw(image).line(
        [(fine * x, fine * y) for x, y in ((0.2, 0.36), (0.5, 0.66), (0.8, 0.36))],
        fill=color, width=max(FINER, fine // 9), joint="curve")
    return image.resize((size, size), Image.LANCZOS)


def style_arrow(root, style, size, usual, hover, off):
    """Every drop-down list of *root* gets a chevron inside its field."""
    if Image is None:
        return
    name = f"Chevron{abs(hash((size, usual, hover, off)))}.downarrow"
    if name not in style.element_names():
        images = [ImageTk.PhotoImage(chevron(size, color), master=root)
                  for color in (usual, hover, off)]
        root.__dict__.setdefault("_chevrons", {})[name] = images   # Tk keeps no reference
        style.element_create(name, "image", images[0], ("disabled", images[2]),
                             ("active", images[1]), width=size + size // 2, sticky="")
    style.layout("TCombobox", [("Combobox.field", {"sticky": "nswe", "children": [
        (name, {"side": "right", "sticky": "ns"}),
        ("Combobox.padding", {"sticky": "nswe", "children": [
            ("Combobox.textarea", {"sticky": "nswe"})]})]})])


def explain(box, notes):
    """Say beside each choice of *box* what it means: {choice: a few words}."""
    box._drop_notes = notes


def profile_notes(profiles):
    """What each extract profile holds; of a long text the part before the colon."""
    return {name: profile.description.partition(":")[0] for name, profile in profiles.items()}


def matching(values, typed):
    """The *values* that hold every word of *typed*; all of them when it names
    one of them, or none fits."""
    words = typed.lower().replace("\\", "/").split()
    if not words or typed.lower() in (value.lower() for value in values):
        return values
    return tuple(v for v in values if all(word in v.lower() for word in words)) or values


def _drop_typed(box):
    """Tk's list for *box*, which one can type into: only what fits the typed
    words, and wide enough to read the ends of the names."""
    if box.instate(["disabled"]):
        return
    call, every = box.tk.call, box["values"]
    shown = matching(every, box.get())
    if len(shown) != len(every):
        box["values"] = shown
        popdown = call("ttk::combobox::PopdownWindow", box)

        def whole(_event=None):
            if box.winfo_exists() and box["values"] == shown:
                box["values"] = every
            call("bind", popdown, "<Unmap>", "")

        call("bind", popdown, "<Unmap>", box.register(whole))
    font = tkfont.Font(root=box, font=box.cget("font"))
    longest = sorted(shown, key=len)[-20:]
    wide = max(map(font.measure, longest), default=0) + 3 * font.metrics("linespace")
    room = popup_menu.screen_room(box, box.winfo_rootx(), box.winfo_rooty())[2]
    more = max(0, min(wide, room - box.winfo_rootx()) - box.winfo_width())
    call("ttk::style", "configure", "TCombobox", "-postoffset", (0, 0, more, 0))
    box.configure(height=LONG_ROWS)
    call(OWN_POST, box)


def _menu_of(box):
    """The choices of *box* as a menu; the one in use has the mark."""
    before = box.__dict__.pop("_drop_menu", None)
    if before is not None:
        before.destroy()
    menu = box._drop_menu = tk.Menu(box, tearoff=False)
    menu.chosen = tk.IntVar(menu, box.current())

    def pick(index):
        if box.winfo_exists():
            box.current(index)
            box.event_generate("<<ComboboxSelected>>")

    notes = box.__dict__.get("_drop_notes", {})
    for index, text in enumerate(box["values"]):
        menu.add_radiobutton(label=str(text), value=index, variable=menu.chosen,
                             accelerator=notes.get(str(text), ""),
                             command=lambda index=index: pick(index))
    return menu


def drop(box):
    """Open the list of *box* with the choice in use highlighted."""
    if box.instate(["disabled"]):
        return None
    refresh = str(box.cget("postcommand"))
    if refresh:
        box.tk.call(refresh)
    if not box["values"]:
        return None

    def closed():
        if box.winfo_exists():
            box.state(["!pressed"])

    now = box.current()
    shown = popup_menu.show_below(box, _menu_of(box), closed, at=now if now >= 0 else None,
                                  least=box.winfo_width())
    box.state(["pressed"])
    return shown


def _key(event):
    """A list with the keyboard opens by Space, Enter or a letter, which goes to
    the first choice that begins with it. Nothing is chosen by that alone."""
    box = event.widget
    if isinstance(box, str) or not box.instate(["readonly", "!disabled"]):
        return
    if event.state & 0x20004:       # Ctrl or Alt: a shortcut
        return
    if event.keysym in ("space", "Return", "KP_Enter"):
        drop(box)
    elif event.char and event.char.isprintable():
        shown = drop(box)
        if shown is not None:
            shown.letter(event.char.lower())


def install(root):
    """For all drop-down lists of *root*, also those made later."""
    ttk.Combobox(root).destroy()        # Tk loads its script with the first one

    def post(path):
        box = root.nametowidget(path)
        if box.instate(["readonly"]):
            drop(box)
        else:
            _drop_typed(box)

    if not root.tk.eval(f"info commands {OWN_POST}"):
        root.tk.call("rename", POST, OWN_POST)
        root.tk.createcommand(POST, post)
    # The wheel goes on to the page below.
    for kind in ("TCombobox", "TSpinbox"):
        for event in ("<MouseWheel>", "<Alt-MouseWheel>", "<TouchpadScroll>"):
            root.tk.call("bind", kind, event, "")
    root.bind_class("TCombobox", "<KeyPress>", _key, add="+")
