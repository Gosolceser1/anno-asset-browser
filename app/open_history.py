"""Back and forward through what was opened, as in a web browser."""
from __future__ import annotations

KEPT = 50
KEYS = ("<Alt-Left>", "<Alt-Right>")


def let_through(widget):
    """For a widget with its own arrow keys: with Alt they are the app's."""
    for key in KEYS:
        widget.bind(key, lambda _event: None)


class OpenHistory:
    def __init__(self):
        self._paths, self._at = [], -1

    def visit(self, path):
        """*path* is on show. A new one ends what lay ahead."""
        if not path or (self._paths and self._paths[self._at] == path):
            return
        self._paths = [*self._paths[:self._at + 1], path][-KEPT:]
        self._at = len(self._paths) - 1

    def here(self):
        return self._paths[self._at] if self._paths else ""

    def can(self, step):
        return 0 <= self._at + step < len(self._paths)

    def go(self, step):
        """The path *step* places on (-1: back), "" when there is none."""
        if not self.can(step):
            return ""
        self._at += step
        return self._paths[self._at]
