"""The picture of a label that is still being read from the game's files when the label
appears."""
from __future__ import annotations

import tkinter as tk


def fill(label, file, size, ask, **without):
    """Give *label* the picture of *file* once *ask*(file, done, absent, size) has read it:
    in the middle of a square of *size* pixels, which is there from the start, so that
    nothing moves then. A tiny picture is enlarged. *without*: the options that the label
    gets when there is no picture."""
    room = tk.PhotoImage(master=label, width=size, height=size)
    label.configure(image=room)
    label.kept = room               # Tk itself does not hold on to a picture

    def show(picture):
        if label.winfo_exists():
            sides = picture.width(), picture.height()
            times = max(1, size // max(sides))
            room.tk.call(room, "copy", picture, "-zoom", times,
                         "-to", *((size - times * side) // 2 for side in sides))

    def go_without():
        if label.winfo_exists():
            label.configure(image="", **without)

    ask(file, show, go_without, size)
