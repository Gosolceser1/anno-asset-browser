"""Looking at one thing after another in the exploded view: hide exactly what was
clicked to see behind it, show it alone, or go from one part or floor to the next.
"""
from __future__ import annotations

HIDDEN = "Hidden. Alt+H brings everything back."


def hide_clicked(tool):
    """H: what was clicked is not drawn; False when nothing was."""
    pieces = _clicked(tool)
    if pieces is None:
        return False
    tool.viewer.explosion.hide(pieces)
    tool.let_go()
    tool.viewer._flash_hint(HIDDEN)
    return True


def show_hidden(tool):
    """Alt+H: all of it is drawn again."""
    explosion = tool.viewer.explosion
    if explosion is not None and explosion.hidden:
        explosion.show_hidden()
        tool._draw()


def show_alone(tool):
    """The key /: only what was clicked, the rest faded; False without a click."""
    if _clicked(tool) is None:
        return False
    explosion, (part, unit), thing = tool.viewer.explosion, tool._clicked, tool.clicked_thing
    if thing is not None:
        units = explosion.way.group.units[part]
        host = explosion.split.things.piece_of(thing)
        _part, unit = explosion.place_of(host)
        own = host if len(units[unit]) > 1 else None
        tool.open_there(part, unit if len(units) > 1 else None, own, thing)
    else:
        tool.open_there(part, unit, *(() if tool.clicked_piece is None
                                      else (tool.clicked_piece,)))
    return True


def step(tool, by):
    """Page Up and Page Down: open the next (*by* 1) or the one before (-1) alone:
    a floor of the building, a part of a place. False when there is only one."""
    explosion = tool.viewer.explosion
    if explosion is None or not tool.viewer.show_exploded.get():
        return False
    group, part, unit = explosion.way.group, explosion.part, explosion.unit
    parts = [(number, None) for number in range(len(group.parts))]
    if unit is not None or len(parts) == 1:
        there, now = [(part or 0, number) for number in range(len(group.units[part or 0]))], unit
    else:
        there, now = parts, part
    there = [place for place in there if (place[1] if there is not parts else place[0]) == now
             or not explosion.is_hidden(explosion.pieces_of(*place))]
    if len(there) < 2:
        return False
    at = next((rank for rank, place in enumerate(there) if place == (part, unit)), None)
    rank = (0 if by > 0 else len(there) - 1) if at is None else (at + by) % len(there)
    tool.open_there(*there[rank])
    tool.viewer._flash_hint(f"{rank + 1} of {len(there)}: {tool.labels.title(there[rank])}")
    return True


def _clicked(tool):
    """The numbers of what was clicked in the picture, else None."""
    if not tool.viewer.show_exploded.get():
        return None
    return tool.chosen_pieces()
