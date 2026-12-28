"""All triangles of a model one after the other, for those that look at each once.

A loop over model.triangles writes them all out and the model keeps them: 200 MB for a forum.
Here some are written out at a time and forgotten.
"""
from __future__ import annotations

import compiled_mesh

AT_ONCE = 2048


class Passing:
    """Those of *model*, each as ``(corners, texture corners or None, material)``."""

    def __init__(self, model):
        self._all, self._surface = model.triangles, getattr(model, "surface", None)

    def __len__(self):
        return len(self._all)

    def __iter__(self):
        if self._surface is None:
            yield from self._all
            return
        for block, start, stop in self._surface.between(0, len(self._surface)):
            if block.primitive is None:
                yield from block.written("triangles")
                continue
            yield from _some(block, stop - start)

    def pieces(self):
        """``(number of its first triangle, its compiled_mesh.Mesh or None, its triangles)`` of
        each stretch: who has the library reads the mesh and leaves the triangles."""
        if self._surface is None:
            yield 0, None, self._all
            return
        for block, start, stop in self._surface.between(0, len(self._surface)):
            if block.primitive is None:
                yield start, None, block.written("triangles")
            else:
                yield start, compiled_mesh.of(block.primitive), _some(block, stop - start)


def _some(block, count):
    """The triangles of *block*, a few at a time."""
    for first in range(0, count, AT_ONCE):
        yield from block.primitive.triangles(
            block.material, first, min(first + AT_ONCE, count))


def pieces(triangles):
    """``Passing.pieces`` of *triangles*, which may be a list."""
    return triangles.pieces() if isinstance(triangles, Passing) else [(0, None, triangles)]
