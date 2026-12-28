"""What "My own selection" in the Extract tab keeps for each game apart: a folder
of one game holds nothing in the other's archives."""

# (button, folder) that each game's own archives have, counted in both on
# 2026-12-24. Anno 2070 was not looked at, so it has no buttons.
FOLDERS = {
    "117": (("graphics", "data/base/graphics/"), ("config", "data/base/config/"),
            ("shared", "shared/"), ("interface", "data/ui/")),
    "1800": (("graphics", "data/graphics/"), ("config", "data/config/"),
             ("interface", "data/ui/")),
}
KEYS = ("include", "exclude", "archives")


class PerGame:
    """The selection of the games that are not on show. *read* gives the fields
    as they are now, *write* fills them."""

    def __init__(self, read, write):
        self._read, self._write = read, write
        self._kept = {}
        self._whose = True          # False: the fields came without a game's name

    def restore(self, saved, game):
        """*saved*: the "by_game" of the settings, None in those of older versions."""
        self._whose = isinstance(saved, dict)
        if self._whose:
            self._kept = {name: {key: str(fields.get(key, "")) for key in KEYS}
                          for name, fields in saved.items() if isinstance(fields, dict)}
            self._show(game)

    def _show(self, game):
        self._write({key: self._kept.get(game, {}).get(key, "") for key in KEYS})

    def switch(self, old, new):
        if not self._whose:         # they belong to the game that opens first
            self._whose = True
        elif old != new:
            self._kept[old] = self._read()
            self._show(new)

    def to_save(self, game):
        return {**self._kept, game: self._read()}
