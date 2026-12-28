"""Windows' and Python's error texts in plain words: what happened, what to do.

The log keeps the original; dialogs, the status line and the job bar show this.
"""
from __future__ import annotations

import re

# "[Errno 13] Permission denied: 'C:\\x.txt'", "[WinError 2] The system cannot ..."
ERROR = re.compile(r"\[(Errno|WinError) (\d+)\] ([^:'\n]*)(?:: ('[^'\n]*'|\"[^\"\n]*\"))?"
                   r"(?: -> ('[^'\n]*'|\"[^\"\n]*\"))?")
DENIED = "Windows does not allow access to {it}. Choose another folder, or close the program that uses it."
MISSING = "{it} was not found."
FULL = "The disk is full. Free some space or choose another drive."
IN_USE = "Another program is using {it}. Close it and try again."
NAME = "{it} is not a name Windows accepts."
LONG = "The path is too long for Windows. Choose a folder with a shorter path."
WORDS = {
    ("Errno", 13): DENIED, ("WinError", 5): DENIED,
    ("Errno", 2): MISSING, ("WinError", 2): MISSING, ("WinError", 3): MISSING,
    ("Errno", 28): FULL, ("WinError", 112): FULL, ("WinError", 39): FULL,
    ("WinError", 32): IN_USE, ("WinError", 33): IN_USE,
    ("Errno", 22): NAME, ("WinError", 123): NAME,
    ("Errno", 36): LONG, ("WinError", 206): LONG,
}


def _path(quoted):
    return quoted[1:-1].replace("\\\\", "\\") if quoted else ""


def _plain(match):
    kind, number, message, first, second = match.groups()
    path = _path(second) or _path(first)
    form = WORDS.get((kind, int(number)))
    if form is None:
        return message.strip().rstrip(".") + (f": {path}" if path else "") + f" (error {number})"
    text = form.format(it=path or "the file")
    return text[0].upper() + text[1:]


def words(text):
    """*text* (or an exception) with every raw system error in it reworded."""
    return ERROR.sub(_plain, str(text or ""))
