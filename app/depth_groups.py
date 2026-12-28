"""Which blocks a depth or shadow pass can draw together.

Such a pass sees nothing of a solid wall but its shape, and of one with holes its picture
too: walls of different materials need the same settings there. They are drawn one after
another, and those that lie next to each other in the vertex buffer in one go. The order
does not matter to a depth picture.
"""
from __future__ import annotations

import ctypes

import gl_corners


class Group:
    """Blocks with the same settings: *material*, one of theirs, stands for all."""

    def __init__(self, material):
        self.material = material
        self.draws = []             # blocks as gl_viewer draws them
        self.cut = ()               # those of them that are drawn story by story
        self.runs = []              # (first corner, corners) of all the others

    def corners(self):
        """The runs as glMultiDrawElements takes them: counts, where they begin in the list
        of gl_corners, how many."""
        many = len(self.runs)
        return ((ctypes.c_int * many)(*(count for _start, count in self.runs)),
                (ctypes.c_void_p * many)(*(gl_corners.BYTES * start
                                           for start, _count in self.runs)), many)


def grouped(blocks, looks_of, stories_of):
    """The Groups of *blocks*. *looks_of(block)*: all that its settings depend on, None to
    leave it out; *stories_of(block)*: how many times it is drawn. Copies of a mesh and
    walls that are drawn story by story stay blocks of their own."""
    groups, whole = {}, {}
    for block in blocks:
        looks = looks_of(block)
        if looks is None:
            continue
        group = groups.setdefault(looks, Group(block["material"]))
        if "first_shift" in block or stories_of(block) > 1:
            group.draws.append(block)
        else:
            whole.setdefault(looks, []).append((block["start"], block["count"]))
    for looks, runs in whole.items():
        groups[looks].runs = joined(runs)
    # Copies are read in another way than walls: change between the two seldom.
    return sorted(groups.values(), key=lambda group: (bool(group.draws), not group.runs))


def same(old, new):
    """Whether two tuples hold the very same things."""
    return len(old) == len(new) and all(a is b for a, b in zip(old, new))


def joined(runs):
    """The ``(start, count)`` *runs* in their order in the buffer, neighbours as one."""
    found = []
    for start, count in sorted(runs):
        if found and sum(found[-1]) == start:
            found[-1] = found[-1][0], found[-1][1] + count
        else:
            found.append((start, count))
    return found
