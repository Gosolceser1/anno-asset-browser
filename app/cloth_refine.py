"""Finer cloth meshes near the camera (CClothEdgeTessellator), both games.

The game simulates the authored cloth mesh only when it is far away. Close up it
splits the edges level by level. Read in each exe on its own, the same in both
(Anno1800.exe / the analysed Anno117.exe); ``edge_limits`` of cloth_levels_1800
and cloth_117 have the levels and the edge limit of each:

- TessellateEdges 0x141c7c330 / 0x1423075c0 splits the longest edge first
  (0x141cefd30 / 0x142307930: a multimap by length, the last inserted of equal
  lengths first) until none is longer than the limit;
- sub_141c7d110 and sub_141c859c0 / 0x142308300 and 0x142310d80 make the new
  vertex halfway: attributes are averaged, its tether is the shorter end's plus
  half the edge, and it is pinned only when the edge carries the mark;
- sub_141c7efd0 / 0x142309df0 marks an edge whose ends' group numbers (b1 >> 4)
  are exactly one apart;
- sub_14f908470 / 0x14a296770 welds the midpoints of a seam's two copies, and
  sub_141c7e240 / 0x14a2a1180 keeps a constraint edge when an end is its own
  particle.
"""
from __future__ import annotations

import heapq
import struct

MAX_VERTICES = 0xFFFF      # TessellateEdges stops at 0xffff vertices


def _f32(value):
    return struct.unpack("f", struct.pack("f", value))[0]


def _length(a, b):
    return _f32(sum((p - q) ** 2 for p, q in zip(a, b)) ** 0.5)


def _key(a, b):
    return (a, b) if a < b else (b, a)


class RefinedCloth:
    """Vertex-level cloth arrays that split() makes one level finer.

    ``blends`` lists (a, b) for every vertex added after the authored ones:
    vertex ``authored + i`` lies halfway between those two earlier vertices.
    """

    def __init__(self, positions, triangles, edges, marked, pinned, weld,
                 tether_anchor, tether_len):
        self.positions = [tuple(p) for p in positions]
        self.triangles = [tuple(t) for t in triangles]
        self.edges = dict.fromkeys(edges, False)
        for edge in marked:
            self.edges[edge] = True
        self.pinned = list(pinned)
        self.weld = list(weld)
        self.tether_anchor = list(tether_anchor)
        self.tether_len = list(tether_len)
        self.authored = len(self.positions)
        self.blends = []

    def split(self, limit):
        """Split every edge longer than *limit*, the longest first."""
        limit = _f32(limit)
        faces = {}
        for tri in self.triangles:
            for a, b in ((0, 1), (0, 2), (1, 2)):
                faces.setdefault(_key(tri[a], tri[b]), []).append(tri)
        queue, done, order = [], {}, 0
        for edge, mark in self.edges.items():
            length = _length(self.positions[edge[0]], self.positions[edge[1]])
            if length >= limit:
                order -= 1
                heapq.heappush(queue, (-length, order, edge, mark))
            else:
                done[edge] = mark
        halves = {}

        def keep(edge, mark):
            nonlocal order
            length = _length(self.positions[edge[0]], self.positions[edge[1]])
            if length > limit:
                order -= 1
                heapq.heappush(queue, (-length, order, edge, mark))
            else:
                done[edge] = mark

        while queue and len(self.positions) < MAX_VERTICES:
            _length_key, _order, edge, mark = heapq.heappop(queue)
            new = self._add_vertex(edge, mark)
            halves[edge] = new
            for tri in faces.pop(edge, ()):
                at = next(i for i in range(3) if _key(tri[i], tri[(i + 1) % 3]) == edge)
                start, end, apex = tri[at], tri[(at + 1) % 3], tri[(at + 2) % 3]
                first, second = (start, new, apex), (end, apex, new)
                self._swap(faces, _key(start, apex), tri, first)
                self._swap(faces, _key(end, apex), tri, second)
                faces.setdefault(_key(start, new), []).append(first)
                faces.setdefault(_key(end, new), []).append(second)
                faces.setdefault(_key(new, apex), []).extend((first, second))
                keep(_key(new, apex), False)
            keep(_key(edge[0], new), mark)
            keep(_key(edge[1], new), mark)
        done.update((edge, mark) for _l, _o, edge, mark in queue)
        self.edges = done
        self.triangles = sorted({tri for group in faces.values() for tri in group})
        self._weld_halves(halves)

    @staticmethod
    def _swap(faces, edge, old, new):
        group = faces[edge]
        group[group.index(old)] = new

    def _add_vertex(self, edge, mark):
        a, b = edge
        new = len(self.positions)
        pa, pb = self.positions[a], self.positions[b]
        half = _length(pa, pb) * 0.5
        self.positions.append(tuple((p + q) * 0.5 for p, q in zip(pa, pb)))
        self.blends.append(edge)
        near = b if self.tether_len[b] <= self.tether_len[a] else a
        self.tether_anchor.append(self.tether_anchor[near])
        self.tether_len.append(self.tether_len[near] + half)
        self.pinned.append(mark)
        self.weld.append(new)
        return new

    def _weld_halves(self, halves):
        for (a, b), new in sorted(halves.items()):
            wa, wb = self.weld[a], self.weld[b]
            if wa != a and wb != b:
                self.weld[new] = halves.get(_key(wa, wb), new)

    def constraint_edges(self):
        """Welded edges the relaxation pulls on (sorted, copies kept)."""
        out = []
        for a, b in self.edges:
            wa, wb = self.weld[a], self.weld[b]
            if (wa == a or wb == b) and wa != wb:
                out.append(_key(wa, wb))
        return sorted(out)
