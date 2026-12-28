"""Taking the top floors off a building, one by one, to look into those below.

They float up a little and fade. The viewer's own; the games do not do that.
"""
from __future__ import annotations

SECONDS = 0.5           # until one floor is off
RISES = 0.2             # of the model's diagonal: how far it floats up


class Peeled:
    """How many floors are off, of the exploded_layers.Grouping *group*'s buildings."""

    def __init__(self, group):
        self._levels = {}               # piece -> how many floors are above its own
        for part, units in enumerate(group.units):
            if part not in group.ground:
                for number, unit in enumerate(units):
                    self._levels.update((piece, len(units) - 1 - number) for piece in unit)
        lowest = {units[0][0]: len(units) - 1 for part, units in enumerate(group.units)
                  if part not in group.ground and units and units[0]}
        self.most = max(lowest.values(), default=0)     # one floor stays
        self._stays = {piece for part, units in enumerate(group.units) for piece in units[0]}
        self.number, self._shown = 0, 0.0

    @property
    def moves(self):
        return self._shown != self.number

    @property
    def any(self):
        return bool(self.number or self._shown)

    def take(self, number):
        """Let *number* floors be off; True when that is another number."""
        before, self.number = self.number, min(self.most, max(0, number))
        return self.number != before

    def step(self, seconds):
        """Go on by *seconds*; True while a floor is on its way."""
        if not self.moves:
            return False
        way = seconds / SECONDS
        self._shown = (min(self.number, self._shown + way) if self._shown < self.number
                       else max(self.number, self._shown - way))
        return True

    @property
    def pieces(self):
        """The numbers of the pieces that are off, once they have gone."""
        return frozenset(piece for piece, level in self._levels.items()
                         if level < self.number and piece not in self._stays)

    def off(self, diagonal):
        """piece -> (how far it has floated up, the share of it that is not drawn)."""
        found = {}
        for piece, level in self._levels.items():
            share = min(1.0, max(0.0, self._shown - level))
            if share and piece not in self._stays:
                share = share * share * (3.0 - 2.0 * share)
                found[piece] = RISES * diagonal * share, share
        return found
