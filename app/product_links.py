"""Which buildings make what a building needs, and which need what it makes.

Only buildings that a production chain or the build menu of the game lists count:
assets.xml also holds test buildings that make the same goods.
"""
from __future__ import annotations

from typing import NamedTuple

LISTS = (b"ProductionChain", b"ConstructionCategory")   # both games have both templates
FROM, TO = "Gets goods from", "Sends goods to"


class Link(NamedTuple):
    name: str
    path: str           # its CFG


class Works(NamedTuple):
    """What one building does with goods."""
    name: str
    path: str
    needs: frozenset
    makes: frozenset
    regions: frozenset


def works(entry, name):
    looks = entry.items("Object/Variations")
    return Works(
        name, looks[0].get("Filename", "") if looks else "",
        frozenset(item.get("Product") for item in entry.items("FactoryBase/FactoryInputs")),
        frozenset(item.get("Product") for item in entry.items("FactoryBase/FactoryOutputs")),
        frozenset(entry.regions()))


def of(guid, known, listed):
    """``((label, (Link, ...)), ...)`` of the building *guid* of *known* ``{guid:
    Works}``; *listed*: the guids that the game offers."""
    own = known[guid]
    others = [known[other] for other in sorted(listed, key=int)
              if other in known and other != guid]
    found = ((FROM, _near(own, [other for other in others if other.makes & own.needs])),
             (TO, _near(own, [other for other in others if other.needs & own.makes])))
    return tuple((label, links) for label, links in found if links)


def _near(own, others):
    """Those that share a region with *own*, else all; each name once."""
    near = [other for other in others if other.regions & own.regions] or others
    named = {}
    for other in near:
        if other.name and other.name != own.name:
            named.setdefault(other.name, Link(other.name, other.path))
    return tuple(named.values())
