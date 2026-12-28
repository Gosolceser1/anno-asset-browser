"""The short messages at the top right: a sentence that goes away by itself."""
from __future__ import annotations

import re

import plain_error
from one_line_label import ELLIPSIS, OneLineLabel

SHOWN_MS = 8000
_PROBLEM = re.compile(r"\b(could not|did not|was not|failed|missing|not found|no longer|"
                      r"stopped with an error)\b", re.I)
_WORK = ("loading", "decoding", "indexing", "reading")


def sentence(text):
    """*text* starting with a capital, unless its first word has its own
    spelling (".cfg", "rdm4", "assets.xml")."""
    first = text.split(" ", 1)[0]
    return text[:1].upper() + text[1:] if first.rstrip(",:;…").isalpha() else text


def lasts(text):
    """Whether *text* says what is going on now: the next message replaces it."""
    return text.endswith(ELLIPSIS) or text.lower().startswith(_WORK)


def problem(text):
    """Whether *text* says that something is wrong; it gets the warning colour."""
    return _PROBLEM.search(text) is not None


class StatusLine(OneLineLabel):
    _clearing = None
    _action = None
    _styles = ("MenuBarSoft.TLabel", "MenuBarWarn.TLabel")

    def act(self, command):
        """A click on the message now shown runs *command*."""
        self._action = command
        self.configure(cursor="hand2")
        self.bind("<Button-1>", self._clicked)

    def _clicked(self, _event=None):
        if self._action is not None:
            self._action()

    def configure(self, cnf=None, **options):
        if "text" in options:
            options["text"] = text = sentence(
                plain_error.words(options["text"]).strip())
            if self._clearing is not None:
                self.after_cancel(self._clearing)
                self._clearing = None
            if self._action is not None:
                self._action, options["cursor"] = None, ""
            options.setdefault("style", self._styles[problem(text)])
            if text and not lasts(text):
                self._clearing = self.after(SHOWN_MS, self._clear)
        return super().configure(cnf, **options)

    config = configure

    def _clear(self):
        self._clearing = None
        self.configure(text="")
