"""The parts tree of an exploded model: parts, their floors or pieces, and the small
things on those. No window here (that is parts_tree.py).

A row is told by its key ``(part, unit, piece, thing)``, the way ``Explosion.open_alone``
takes it: what is None is not gone into, or is the only one there is.
"""
from __future__ import annotations

from collections import Counter
from dataclasses import dataclass

import model_triangles

NO_NAME = "no name in the files"


@dataclass(frozen=True)
class Row:
    key: tuple
    text: str
    triangles: int
    opens: bool             # whether there are rows in it


class PartRows:
    """The rows of *explosion*, in the direction it opens in now, called as *labels*
    (exploded_labels.PartLabels) calls them. *triangles* are those of the model."""

    def __init__(self, explosion, labels, triangles):
        self.explosion, self.group = explosion, explosion.way.group
        self._labels, self._triangles = labels, triangles
        self._things = {}           # piece -> the numbers of the small things on it
        if explosion.split.things is not None:
            for place, host in enumerate(explosion.split.things.hosts):
                self._things.setdefault(host, []).append(explosion.split.things.first + place)
        self._made_of = {}          # small thing -> Counter of its triangles by material

    def roots(self):
        """The parts, the largest first and the ground they stand on last."""
        rows = [self._row((part, None, None, None)) for part in range(len(self.group.parts))]
        return self._numbered(sorted(rows, key=lambda row: (
            self._labels.land_of(self.explosion, row.key[0]) is not None,
            -row.triangles)))

    def inside(self, key):
        """The rows in the one of *key*."""
        part, unit, piece, thing = key
        units = self.group.units[part]
        if thing is not None:
            return []
        if unit is None and piece is None and len(units) > 1:
            numbers = range(len(units))         # floors are counted from the ground up
            return self._numbered([self._row((part, number, None, None)) for number in (
                reversed(numbers) if self.explosion.way.by_floor else numbers)])
        pieces = units[unit or 0]
        if piece is None and len(pieces) > 1:
            rows = [self._row((part, unit, own, None)) for own in pieces]
        else:
            host = pieces[0] if piece is None else piece
            rows = [self._row((part, unit, piece, own)) for own in self._things.get(host, ())]
        return self._numbered(sorted(rows, key=lambda row: -row.triangles))

    def chain(self, key):
        """The keys of the rows that *key* is in, from the outside, and itself."""
        part, unit, piece, thing = key
        found = [(part, None, None, None)]
        for more in ((part, unit, None, None), (part, unit, piece, None),
                     (part, unit, piece, thing)):
            if more != found[-1]:
                found.append(more)
        return found

    def key_of(self, number):
        """The key of *number*, a piece or a small thing."""
        split = self.explosion.split
        piece = split.piece_with(number)
        part, unit = self.explosion.place_of(piece)
        units = self.group.units[part]
        own = piece if len(units[unit]) > 1 else None
        return (part, unit if len(units) > 1 else None, own,
                number if piece != number else None)

    def pieces(self, key):
        """The numbers of the pieces of *key*, or of its small thing."""
        part, unit, piece, thing = key
        if thing is not None:
            return frozenset((thing,))
        return frozenset((piece,) if piece is not None
                         else self.explosion.pieces_of(part, unit))

    def materials(self, key):
        """The materials of the one of *key*, what most of it is of first."""
        if key[3] is not None:
            return [material for material, _count in self._of_thing(key[3]).most_common()]
        return self._labels.materials_in(self.pieces(key))

    def _row(self, key):
        part, unit, piece, thing = key
        if thing is not None:
            made_of = self._of_thing(thing)
            text = self._labels.title_of_small(thing, self.materials(key)[0])
            return Row(key, text or NO_NAME,
                       sum(made_of.values()), False)
        pieces = self.pieces(key)
        text = (self._labels.title((part, unit)) if piece is None
                else self._labels.title_of_piece(piece, self.group.units[part][unit or 0]))
        own = self.group.units[part][unit or 0]
        opens = (len(pieces) > 1 or bool(self._things.get(own[0] if piece is None else piece)))
        return Row(key, text or NO_NAME, self._labels.triangles_of(pieces), opens)

    def _of_thing(self, thing):
        things = self.explosion.split.things
        mesh = things.mesh_of(thing)
        if mesh not in self._made_of:
            self._made_of[mesh] = model_triangles.materials_of(
                self._triangles, things.triangles_of(mesh))
        return self._made_of[mesh]

    @staticmethod
    def _numbered(rows):
        """*rows* with a number behind each name that several of them have."""
        often, seen, found = Counter(row.text for row in rows), Counter(), []
        for row in rows:
            seen[row.text] += 1
            found.append(row if often[row.text] == 1 else Row(
                row.key, f"{row.text} · {seen[row.text]}", row.triangles, row.opens))
        return found
