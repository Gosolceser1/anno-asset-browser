"""Search helpers for the Assets list: GUIDs, spelling variants, relevance.

Pure functions (no Tk, no archive) so each rule is testable on its own. The
browser's filter worker calls them; asset_query_matcher keeps the token rules.
"""
from __future__ import annotations

import posixpath
import re

# British/American pairs players type both ways ("Stage Theater" is the in-game
# name, stage_theatre the folder).
SPELLING_VARIANTS = (
    ("theatre", "theater"), ("harbour", "harbor"), ("centre", "center"),
    ("colour", "color"), ("armoury", "armory"), ("jewellery", "jewelry"),
    ("grey", "gray"), ("labour", "labor"), ("neighbour", "neighbor"),
)
_VARIANTS = {}
for _british, _american in SPELLING_VARIANTS:
    _VARIANTS[_british] = (_british, _american)
    _VARIANTS[_american] = (_american, _british)

# GUIDs in 117/1800 assets.xml are plain integers; 3+ digits keeps "01" or
# "2x3" from being read as one.
_GUID_RE = re.compile(r"^\d{3,10}$")
_SEPARATORS_RE = re.compile(r"[\s_\-/\\.·…\[\]()|,]+")

EXACT, PHRASE, TOKENS = 0, 1, 2  # relevance tiers, best first


def token_variants(token):
    """Spellings that count as ``token``; a word inside a longer token too
    ("theatres" -> "theaters")."""
    if token in _VARIANTS:
        return _VARIANTS[token]
    for word, (_same, other) in _VARIANTS.items():
        if word in token:
            return (token, token.replace(word, other))
    return (token,)


def guid_query(query):
    """The GUID a query asks for ("118239", "guid 118239"), or ""."""
    text = (query or "").strip().lower()
    if text.startswith("guid"):
        text = text[4:].strip(" :=#")
    return text if _GUID_RE.match(text) else ""


def guid_paths(guid_index):
    """GUID -> lower-cased CFG paths, from the asset GUID index.

    A CFG used by several assets (culture skins, variants) answers to each of
    their GUIDs; 117 CFGs also answer under shared/, as the engine reads them.
    """
    out = {}
    for path, records in (guid_index or {}).items():
        low = str(path).lower()
        spellings = [low]
        if low.startswith("data/"):
            spellings.append("shared/" + low[5:])
        for record in records or ():
            guid = str(record.get("guid", "") or "").strip()
            if guid:
                bucket = out.setdefault(guid, [])
                bucket.extend(spelling for spelling in spellings if spelling not in bucket)
    return out


def normalized_phrase(text):
    """Lower-case words joined by single spaces (separators read as spaces)."""
    return " ".join(part for part in _SEPARATORS_RE.split((text or "").lower()) if part)


def relevance(query, path, ident=None):
    """EXACT when the asset's name is the query, PHRASE when it contains the
    query as written, else TOKENS (every word somewhere, the filter's rule)."""
    phrase = normalized_phrase(query)
    if not phrase:
        return TOKENS
    stem = posixpath.splitext(posixpath.basename(path.replace("\\", "/")))[0]
    names = [normalized_phrase(stem)]
    if ident is not None:
        names += [normalized_phrase(str(ident[2])), normalized_phrase(str(ident[3]))]
    variants = {phrase, *(" ".join(word) for word in _phrase_variants(phrase))}
    if any(name in variants for name in names if name):
        return EXACT
    if any(variant in name for variant in variants for name in names if name):
        return PHRASE
    return TOKENS


def _phrase_variants(phrase):
    words = [token_variants(word) for word in phrase.split()]
    results = [[]]
    for options in words:
        results = [done + [option] for done in results for option in options][:16]
    return [tuple(result) for result in results]
