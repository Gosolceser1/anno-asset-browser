"""What a loading page says while an object of many parts is made ready."""
from __future__ import annotations

SHOWN_AFTER = 2.0       # seconds; most objects are there before anyone reads it
FIND, CONVERT, JOIN, READ, DRAW = range(5)
WORDS = ("Finding its parts", "Preparing models", "Putting the models together",
         "Reading light and effects", "Drawing it; the window may stop for a moment")


def words(step, done=0, total=0):
    count = f": {done} of {total}" if total else ""
    return f"Step {step + 1} of {len(WORDS)} · {WORDS[step]}{count}"


def share(step, done=0, total=0):
    """How far along, 0 to 1, for the bar: every step counts the same."""
    return (step + (done / total if total else 0)) / len(WORDS)
