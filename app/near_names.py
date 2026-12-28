"""Names a misspelled search may have meant: "bakrey" -> Bakery."""
from __future__ import annotations

import difflib
import re

ALIKE = 0.72        # difflib's measure; one wrong or swapped letter in six is 0.83
SHORTEST = 4        # letters; shorter words are like too many others

CLOSE = 0.06        # how far behind the best guess another one may be, per word

_WORD = re.compile(r"\w+")


def near(query, names, limit=3):
    """Up to *limit* of *names*, the likeliest first. Every word of *query*
    must be in the name or look like one of its words."""
    wanted = _WORD.findall(query.lower())
    if not wanted:
        return []
    words_of = {}
    for name in names:
        words_of.setdefault(name, frozenset(_WORD.findall(name.lower())))
    known = set().union(*words_of.values()) if words_of else set()
    likeness = []       # for each searched word: {known word: how alike}
    for word in wanted:
        alike = {other: 1.0 for other in known if word in other}
        if len(word) >= SHORTEST:
            for other in difflib.get_close_matches(word, known, 12, ALIKE):
                alike.setdefault(
                    other, difflib.SequenceMatcher(None, other, word).ratio())
        if not alike:
            return []
        likeness.append(alike)
    found = []
    for name, words in words_of.items():
        best = [max((alike.get(word, 0) for word in words), default=0) for alike in likeness]
        if all(best):
            found.append((-sum(best), len(name), name))
    found.sort()
    worst = found[0][0] + CLOSE * len(wanted) if found else 0
    return [name for score, _length, name in found[:limit] if score <= worst]
