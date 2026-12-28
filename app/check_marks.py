"""Check boxes with a tick, round radio buttons and sliders with a round knob,
drawn for the theme.

The clam theme marks a chosen box with a cross, which reads as "off" beside
menus that show a tick, and its sliders have a grey block on a frame. Each look
(colours and size) is its own ttk element, as an element cannot be made twice
under one name.
"""
from __future__ import annotations

from dataclasses import dataclass

try:
    from PIL import Image, ImageDraw, ImageTk
except ImportError:         # the app then keeps Tk's own look
    Image = None

FINER = 4               # drawn this much larger, then scaled down smoothly


@dataclass(frozen=True)
class Look:
    """Colours of the marks and their *size* in px."""
    size: int
    fill: str
    line: str
    accent: str
    mark: str
    off_fill: str
    off_mark: str
    track: str
    off_track: str


def picture(look, *, box, chosen=False, partly=False, usable=True, hover=False):
    """One mark: a rounded *box* or a circle."""
    size = look.size * FINER
    image = Image.new("RGBA", (size, size))
    draw = ImageDraw.Draw(image)
    fill = look.fill if usable else look.off_fill
    line = look.accent if hover and usable else look.line
    if (chosen or partly) and usable:
        fill = line = look.accent
    mark = look.mark if usable else look.off_mark
    edge = (0, 0, size - 1, size - 1)
    if box:
        draw.rounded_rectangle(edge, size // 6, fill=fill, outline=line, width=FINER)
    else:
        draw.ellipse(edge, fill=fill, outline=line, width=FINER)
    if partly:
        draw.line((size * 0.27, size / 2, size * 0.73, size / 2), fill=mark, width=size // 9)
    elif chosen and box:
        points = [(size * x, size * y) for x, y in ((0.23, 0.52), (0.42, 0.71), (0.78, 0.31))]
        draw.line(points, fill=mark, width=size // 9, joint="curve")
    elif chosen:
        rest = size * 0.31
        draw.ellipse((rest, rest, size - 1 - rest, size - 1 - rest), fill=mark)
    return image.resize((look.size, look.size), Image.LANCZOS)


def _element(root, style, look, box, gap):
    """The name of the ttk element with this look, made when it is new."""
    name = f"Mark{abs(hash((look, box, gap)))}.indicator"
    if name in style.element_names():
        return name

    def photo(**state):
        return ImageTk.PhotoImage(picture(look, box=box, **state), master=root)

    states = [(("disabled", "alternate"), photo(partly=True, usable=False)),
              (("disabled", "selected"), photo(chosen=True, usable=False)),
              (("disabled",), photo(usable=False)),
              (("alternate",), photo(partly=True)),
              (("selected",), photo(chosen=True)),
              (("active",), photo(hover=True))]
    plain = photo()
    kept = root.__dict__.setdefault("_check_marks", {})
    kept[name] = (plain, states)        # Tk keeps no reference of its own
    style.element_create(name, "image", plain, *((*when, image) for when, image in states),
                         width=look.size + gap, sticky="w")
    return name


def _slider(root, style, look):
    """The names of the knob and the line it runs on; ttk's own bindings find
    them by the ends of their names."""
    stem = f"Knob{abs(hash(look))}.Scale"
    if f"{stem}.slider" in style.element_names():
        return f"{stem}.trough", f"{stem}.slider"
    size, fine = look.size, look.size * FINER

    def knob(color):
        image = Image.new("RGBA", (fine, fine))
        ImageDraw.Draw(image).ellipse((0, 0, fine - 1, fine - 1), fill=color)
        return ImageTk.PhotoImage(image.resize((size, size), Image.LANCZOS), master=root)

    def line(color):
        image = Image.new("RGBA", (size, size))
        thick = max(2, size // 5)
        top = (size - thick) // 2
        ImageDraw.Draw(image).rectangle((0, top, size, top + thick - 1), fill=color)
        return ImageTk.PhotoImage(image, master=root)

    images = [knob(look.accent), knob(look.mark), knob(look.off_mark),
              line(look.track), line(look.off_track)]
    root.__dict__.setdefault("_check_marks", {})[stem] = images
    usual, hover, off, track, off_track = images
    style.element_create(f"{stem}.slider", "image", usual,
                         ("disabled", off), ("active", hover))
    style.element_create(f"{stem}.trough", "image", track, ("disabled", off_track),
                         border=(size // 3, 0), sticky="ew")
    return f"{stem}.trough", f"{stem}.slider"


def apply(root, style, look, gap):
    """Every check box, radio button and level slider of *root* gets *look*."""
    if Image is None:
        return
    trough, slider = _slider(root, style, look)
    style.layout("Horizontal.TScale", [("Horizontal.Scale.focus", {"sticky": "nswe", "children": [
        (trough, {"sticky": "ew", "children": [(slider, {"side": "left", "sticky": ""})]})]})])
    for kind, box in (("Checkbutton", True), ("Radiobutton", False)):
        style.layout(f"T{kind}", [(f"{kind}.padding", {"sticky": "nswe", "children": [
            (_element(root, style, look, box, gap), {"side": "left", "sticky": ""}),
            (f"{kind}.focus", {"side": "left", "sticky": "w", "children": [
                (f"{kind}.label", {"sticky": "nswe"})]})]})])
