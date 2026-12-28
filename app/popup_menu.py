"""Shows a ``tk.Menu`` drawn by the app.

Windows draws the frame of a Tk menu white and its arrows and ticks black,
also in a dark app; its dark mode does not reach them. The ``tk.Menu`` stays
what holds the commands: this only reads it, and invokes its entries.
"""
from __future__ import annotations

import ctypes
import os
import tkinter as tk
import tkinter.font as tkfont

PAD, MARK, GAP = 5, 26, 28      # above and below the rows; left of a label; before a key
RULE = 9                        # height of a separator
OPEN_MS = 180                   # the pointer rests on a row before its submenu opens
DRAG_PIXELS = 6                 # pressed on the button, let go on a row

_open = None                    # the menu on show


class Row:
    """One entry of a menu as it stands now."""

    def __init__(self, menu, index):
        self.index = index
        self.kind = menu.type(index)
        self.label = self.key = self.mark = self.colour = ""
        self.child = None
        self.usable = self.kind not in ("separator", "tearoff")
        if not self.usable:
            return
        self.label = menu.entrycget(index, "label")
        self.colour = str(menu.entrycget(index, "foreground"))
        self.usable = str(menu.entrycget(index, "state")) != "disabled"
        if self.kind == "cascade":
            self.child = menu.nametowidget(menu.entrycget(index, "menu"))
            return
        self.key = str(menu.entrycget(index, "accelerator"))
        if self.kind in ("checkbutton", "radiobutton"):
            chosen = "onvalue" if self.kind == "checkbutton" else "value"
            # "::": also when a Tcl procedure opens the menu, with names of its own.
            if (str(menu.getvar("::" + str(menu.entrycget(index, "variable")).lstrip(":")))
                    == str(menu.entrycget(index, chosen))):
                self.mark = "✓" if self.kind == "checkbutton" else "●"


def rows_of(menu):
    refresh = str(menu.cget("postcommand"))
    if refresh:
        menu.tk.call(refresh)
    last = menu.index("end")
    return [Row(menu, index) for index in range(0 if last is None else last + 1)]


def step(rows, at, by):
    """The next usable row from *at* (None: before the first) going *by*, round
    the end; None when there is none."""
    count = len(rows)
    at = (-1 if by > 0 else count) if at is None else at
    for _ in range(count):
        at = (at + by) % count
        if rows[at].usable:
            return at
    return None


def blend(widget, one, other, share):
    """*share* of colour *other* in colour *one*."""
    pairs = zip(widget.winfo_rgb(one), widget.winfo_rgb(other))
    return "#" + "".join(f"{round(a + (b - a) * share) // 257:02x}" for a, b in pairs)


def screen_room(widget, x, y):
    """(left, top, right, bottom) free for windows on the screen at *x*, *y*."""
    if os.name == "nt":
        from ctypes import wintypes

        class Info(ctypes.Structure):
            _fields_ = [("size", wintypes.DWORD), ("screen", wintypes.RECT),
                        ("work", wintypes.RECT), ("flags", wintypes.DWORD)]
        user32 = ctypes.WinDLL("user32")
        user32.MonitorFromPoint.argtypes = [wintypes.POINT, wintypes.DWORD]
        user32.MonitorFromPoint.restype = wintypes.HMONITOR
        user32.GetMonitorInfoW.argtypes = [wintypes.HMONITOR, ctypes.POINTER(Info)]
        info = Info(size=ctypes.sizeof(Info))
        if user32.GetMonitorInfoW(user32.MonitorFromPoint(wintypes.POINT(int(x), int(y)), 2),
                                  ctypes.byref(info)):
            work = info.work
            return work.left, work.top, work.right, work.bottom
    return 0, 0, widget.winfo_screenwidth(), widget.winfo_screenheight()


def placed(x, y, width, height, room, above):
    """Top left corner so that the menu is on screen. *above*: where its lower
    edge goes when there is no space below *y*."""
    left, top, right, bottom = room
    if y + height > bottom:
        y = above - height if above - height >= top else bottom - height
    return max(left, min(x, right - width)), max(top, y)


class _Pane(tk.Toplevel):
    """One menu or submenu."""

    def __init__(self, master, root, menu, x, y, above, flip=None, edge=None, least=0):
        super().__init__(master)
        self.withdraw()
        self.overrideredirect(True)
        self.attributes("-topmost", True)
        self.root, self.menu, self.rows = root, menu, rows_of(menu)
        self.at = None
        self.child = None
        self._timer = None
        self.back, self.front = str(menu.cget("background")), str(menu.cget("foreground"))
        self.active = str(menu.cget("activebackground"))
        self.on_active = str(menu.cget("activeforeground"))
        self.soft = blend(self, self.front, self.back, 0.4)
        self.off = blend(self, self.front, self.back, 0.6)
        line = blend(self, self.back, self.front, 0.22)
        self.font = tkfont.nametofont("TkDefaultFont")
        self.row_height = self.font.metrics("linespace") + 8
        measure = self.font.measure
        keys = max((measure(row.key) for row in self.rows), default=0)
        width = (MARK + max((measure(row.label) for row in self.rows), default=60)
                 + (GAP + keys if keys else GAP) + 14)
        width = max(width, least - 2)       # the frame is outside
        self.tops = []
        top = PAD
        for row in self.rows:
            self.tops.append(top)
            top += RULE if row.kind in ("separator", "tearoff") else self.row_height
        height = top + PAD
        room = screen_room(self, x, y)
        shown = min(height, room[3] - room[1] - 2)
        self.canvas = tk.Canvas(
            self, width=width, height=shown, background=self.back, borderwidth=0,
            highlightthickness=1, highlightbackground=line, highlightcolor=line,
            scrollregion=(0, 0, width, height), yscrollincrement=1)
        self.canvas.pack()
        self.bar = self.canvas.create_rectangle(0, 0, 0, 0, width=0, fill=self.active,
                                                state="hidden")
        self.texts = []
        for row, top in zip(self.rows, self.tops):
            if not row.label and not row.usable:
                self.canvas.create_line(1, top + RULE // 2, width, top + RULE // 2, fill=line)
                self.texts.append(())
                continue
            middle = top + self.row_height // 2
            made = []
            for text, place, anchor in ((row.mark, MARK // 2, "center"), (row.label, MARK, "w"),
                                        ("›" if row.child else row.key, width - 12, "e")):
                made.append(self.canvas.create_text(place, middle, text=text, anchor=anchor,
                                                    font=self.font))
            self.texts.append(made)
        for index in range(len(self.rows)):
            self._colour(index)
        if flip is not None and x + width + 2 > room[2]:
            x = flip - width            # a submenu with no space at the right
        if edge is not None:
            x = min(x, edge - width - 2)
        x, y = placed(x, y, width + 2, shown + 2, room, above)
        self.geometry(f"+{int(x)}+{int(y)}")
        self.deiconify()
        self._round_corners()
        self.lift()

    def _round_corners(self):
        if os.name == "nt":
            self.update_idletasks()
            hwnd = ctypes.windll.user32.GetParent(self.winfo_id()) or self.winfo_id()
            small = ctypes.c_int(3)     # DWMWA_WINDOW_CORNER_PREFERENCE, Windows 11
            ctypes.windll.dwmapi.DwmSetWindowAttribute(hwnd, 33, ctypes.byref(small), 4)

    def _colour(self, index):
        row, chosen = self.rows[index], index == self.at
        if not self.texts[index]:
            return
        plain = self.on_active if chosen else (row.colour or self.front)
        if not row.usable:
            plain = self.off
        mark, label, end = self.texts[index]
        self.canvas.itemconfigure(mark, fill=plain)
        self.canvas.itemconfigure(label, fill=plain)
        self.canvas.itemconfigure(end, fill=plain if chosen or row.child else self.soft)

    def holds(self, x, y):
        left, top = self.winfo_rootx(), self.winfo_rooty()
        return left <= x < left + self.winfo_width() and top <= y < top + self.winfo_height()

    def row_at(self, y_root):
        y = self.canvas.canvasy(y_root - self.canvas.winfo_rooty())
        for index, top in enumerate(self.tops):
            if self.rows[index].usable and top <= y < top + self.row_height:
                return index
        return None

    def choose(self, index, hover=False):
        """Highlight row *index*; with *hover* its submenu follows by itself."""
        if index == self.at:
            return
        before, self.at = self.at, index
        for changed in (before, index):
            if changed is not None:
                self._colour(changed)
        if index is None:
            self.canvas.itemconfigure(self.bar, state="hidden")
        else:
            top = self.tops[index]
            self.canvas.coords(self.bar, 4, top, self.canvas.winfo_reqwidth() - 4,
                               top + self.row_height)
            self.canvas.itemconfigure(self.bar, state="normal")
            self._see(top)
        if self._timer is not None:
            self.after_cancel(self._timer)
            self._timer = None
        if hover:
            self._timer = self.after(OPEN_MS, self._rested)
        else:
            self.shut_child()

    def _see(self, top):
        seen = self.canvas.canvasy(0)
        height = self.canvas.winfo_height()
        if height > 1 and top < seen:
            self.canvas.yview_scroll(int(top - seen) - PAD, "units")
        elif height > 1 and top + self.row_height > seen + height:
            self.canvas.yview_scroll(int(top + self.row_height - seen - height) + PAD, "units")

    def _rested(self):
        self._timer = None
        self.shut_child()
        self.open_child()

    def open_child(self):
        """The submenu of the highlighted row, if it has one."""
        row = self.rows[self.at] if self.at is not None else None
        if row is None or row.child is None:
            return None
        if self.child is None:
            y = self.canvas.winfo_rooty() + self.tops[self.at] - self.canvas.canvasy(0) - PAD
            left = self.winfo_rootx()
            self.child = _Pane(self, self.root, row.child, left + self.winfo_width() - 3, y,
                               y + self.row_height, flip=left + 3)
        return self.child

    def shut_child(self):
        if self.child is not None:
            self.child.destroy()
            self.child = None

    def last(self):
        return self if self.child is None else self.child.last()


class _Menu(_Pane):
    """The first pane; it has the keyboard and the pointer until it closes."""

    def __init__(self, master, menu, x, y, above, on_close, edge, at=None, least=0):
        self._before = master.focus_get()
        self._on_close = on_close
        self._pressed_at = master.winfo_pointerxy()
        self._moved = False
        super().__init__(master, self, menu, x, y, above, edge=edge, least=least)
        if at is not None:
            self.update_idletasks()     # its height: a long list scrolls to the row
            self.choose(at)
        self.bind("<Motion>", self._motion)
        self.bind("<B1-Motion>", self._motion)
        self.bind("<ButtonPress>", self._press)
        self.bind("<ButtonRelease-1>", self._release)
        self.bind("<MouseWheel>", self._wheel)
        self.bind("<KeyPress>", self._key)
        self.bind("<FocusOut>", lambda _event: self.after(1, self._left))
        self.grab_set()
        self.focus_force()

    def _panes(self):
        pane, found = self, []
        while pane is not None:
            found.append(pane)
            pane = pane.child
        return found[::-1]          # the innermost lies on top

    def _under(self, event):
        return next((p for p in self._panes() if p.holds(event.x_root, event.y_root)), None)

    def _motion(self, event):
        if (abs(event.x_root - self._pressed_at[0]) + abs(event.y_root - self._pressed_at[1])
                > DRAG_PIXELS):
            self._moved = True
        pane = self._under(event)
        if pane is None:
            last = self.last()
            last.choose(None, hover=True)
            return
        pane.choose(pane.row_at(event.y_root), hover=True)

    def _press(self, event):
        if event.num in (4, 5):
            return None
        self._moved = True
        if self._under(event) is None:
            self.close()
        return "break"

    def _release(self, event):
        pane = self._under(event)
        if pane is None or not self._moved:
            return
        index = pane.row_at(event.y_root)
        if index is not None:
            pane.choose(index)
            self.use(pane)

    def _wheel(self, event):
        pane = self._under(event)
        if pane is not None:
            pane.canvas.yview_scroll(-event.delta // 3, "units")
            pane.choose(pane.row_at(event.y_root), hover=True)
        return "break"

    def _key(self, event):
        pane, key = self.last(), event.keysym
        if key in ("Down", "Up"):
            pane.choose(step(pane.rows, pane.at, 1 if key == "Down" else -1))
        elif key in ("Home", "End"):
            pane.choose(step(pane.rows, None, 1 if key == "Home" else -1))
        elif key in ("Return", "KP_Enter", "space"):
            self.use(pane)
        elif key == "Right":
            child = pane.open_child()
            if child is not None and child.at is None:
                child.choose(step(child.rows, None, 1))
        elif key in ("Left", "Escape") and pane is not self:
            pane.master.shut_child()
        elif key in ("Escape", "Alt_L", "Alt_R", "F10"):
            self.close()
        elif event.char and event.char.isprintable():
            self.letter(event.char.lower())
        return "break"

    def letter(self, letter):
        """Go to the next entry that begins with *letter*."""
        pane = self.last()
        count = len(pane.rows)
        first = 0 if pane.at is None else pane.at + 1
        for index in ((first + n) % count for n in range(count)):
            row = pane.rows[index]
            if row.usable and row.label.lower().startswith(letter):
                pane.choose(index)
                return

    def use(self, pane):
        """Do what the highlighted row of *pane* says."""
        if pane.at is None:
            return
        row = pane.rows[pane.at]
        if row.child is not None:
            pane.open_child()
            return
        menu, index = pane.menu, row.index
        master = self.master
        self.close()
        master.after_idle(lambda: menu.winfo_exists() and menu.invoke(index))

    def _left(self):
        """Another window took the keyboard."""
        if self.winfo_exists() and self.focus_get() is None:
            self.close()

    def close(self):
        global _open
        if not self.winfo_exists():
            return
        _open = None
        self.grab_release()
        try:
            if self.focus_get() is not None and self._before is not None \
                    and self._before.winfo_exists():
                self._before.focus_set()
        except (tk.TclError, KeyError):
            pass
        self.destroy()
        if self._on_close is not None:
            self._on_close()


def show(menu, x, y, above=None, on_close=None, edge=None, at=None, least=0):
    """Open *menu* with its corner at *x*, *y* on the screen; *edge*: what its
    right side should not pass; *at*: the row highlighted at first; *least*: its
    smallest width."""
    global _open
    if _open is not None:
        _open.close()
    _open = _Menu(menu.master.winfo_toplevel(), menu, x, y, y if above is None else above,
                  on_close, edge, at, least)
    return _open


def show_below(widget, menu, on_close=None, at=None, least=0):
    """Open *menu* under *widget*, or over it when there is no space."""
    top, window = widget.winfo_rooty(), widget.winfo_toplevel()
    return show(menu, widget.winfo_rootx(), top + widget.winfo_height() + 2, top - 2, on_close,
                edge=window.winfo_rootx() + window.winfo_width() - 4, at=at, least=least)


def attach(button):
    """A ttk.Menubutton opens its menu this way, by mouse and by key."""
    def released():
        if button.winfo_exists():
            button.state(["!pressed"])

    def opened(_event=None):
        button.state(["pressed"])
        show_below(button, button.nametowidget(button.cget("menu")), released)
        return "break"

    for sequence in ("<ButtonPress-1>", "<space>", "<Return>", "<Down>"):
        button.bind(sequence, opened)
