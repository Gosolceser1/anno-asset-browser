"""The Images page: which kind of picture is on show, and a grid of cards that
works with the keyboard as with the mouse (WAI-ARIA's grid pattern: one Tab stop,
arrows inside it)."""
from __future__ import annotations

import open_history

ALL = ""
OTHER = "Texture"               # what a picture is called whose name says no kind
FEW = 8                         # so many are seen at a glance


def kinds(roles, order):
    """[(role, count)] in *order*; roles it does not name come last."""
    counts = {}
    for role in roles:
        counts[role] = counts.get(role, 0) + 1
    rank = {role: number for number, role in enumerate(order)}
    return sorted(counts.items(), key=lambda row: rank.get(row[0], len(rank)))


def wanted(role, found):
    """*role* when this object has such pictures, else all of them."""
    return role if role in dict(found) else ALL


def label(role, found):
    """The button's words: "All 28", or "Color · 9 of 28"."""
    total = sum(count for _role, count in found)
    if role == ALL:
        return f"All {total}"
    return f"{'Other' if role == OTHER else role} · {dict(found)[role]} of {total}"


def moved(at, key, columns, count):
    """The card a key leads to from card *at*; the same one at an edge."""
    first = at - at % columns
    to = {"Left": at - 1, "Right": at + 1, "Up": at - columns, "Down": at + columns,
          "Home": first, "End": min(first + columns, count) - 1}[key]
    if key == "Down" and to >= count and at // columns < (count - 1) // columns:
        return count - 1        # the last row is shorter
    return to if 0 <= to < count else at


class Cards:
    """*frames* are the cards in order, *open_at(n)* shows one in full size,
    *colors()* are those of the theme on show."""

    def __init__(self, frames, columns, canvas, colors, open_at):
        self.frames, self._columns, self._canvas = frames, columns, canvas
        self._colors, self._open, self.at = colors, open_at, 0
        for number, card in enumerate(frames):
            card.ringed = True          # focus_ring
            card.configure(takefocus=0 if number else 1)
            card.bind("<Enter>", lambda _e, c=card: self._light(c, True), add="+")
            card.bind("<Leave>", lambda _e, c=card: self._light(c, False), add="+")
            card.bind("<FocusIn>", lambda _e, n=number: self._entered(n), add="+")
            for key in ("Left", "Right", "Up", "Down", "Home", "End"):
                card.bind(f"<{key}>", lambda _e, k=key: self._go(k))
            card.bind("<Return>", lambda _e, n=number: self._chosen(n))
            card.bind("<space>", lambda _e, n=number: self._chosen(n))
            open_history.let_through(card)

    def _chosen(self, number):
        self._open(number)
        return "break"

    def _go(self, key):
        self.frames[moved(self.at, key, self._columns, len(self.frames))].focus_set()
        return "break"

    def _entered(self, number):
        self.frames[self.at].configure(takefocus=0)
        self.at = number
        self.frames[number].configure(takefocus=1)
        self.see(number)

    def _light(self, card, on):
        if not on:                      # onto the card's own picture or name: still there
            under = card.winfo_containing(*card.winfo_pointerxy())
            on = under is not None and str(under).startswith(str(card))
        card.configure(highlightbackground=self._colors()["accent" if on else "border"])

    def see(self, number, middle=False):
        """Scroll no further than needed to show the card, or to the *middle*."""
        card, canvas = self.frames[number], self._canvas
        whole = card.master.winfo_height()
        top, high, room = card.winfo_y() - 6, card.winfo_height() + 12, canvas.winfo_height()
        now = canvas.canvasy(0)
        if middle:
            now = top - (room - high) / 2
        elif top < now:
            now = top
        elif top + high > now + room:
            now = top + high - room
        else:
            return
        canvas.yview_moveto(max(0, now) / max(1, whole))
