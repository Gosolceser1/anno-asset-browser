"""Mirroring a model keeps its shading normals (both games use the same mesh import)."""
import os
import sys
import unittest
from types import SimpleNamespace

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools", "blender-addons", "io_annocfg"))

import mesh_normals


class FakeMesh(dict):
    """Two triangles sharing an edge, each corner with its own normal."""

    def __init__(self, faces, normals, custom=True, **properties):
        super().__init__(properties)
        self.has_custom_normals = custom
        self.written = None
        self.set_faces(faces)
        self.corner_normals = [SimpleNamespace(vector=normal) for normal in normals]

    def set_faces(self, faces):
        self.loops, self.polygons = [], []
        for index, face in enumerate(faces):
            start = len(self.loops)
            self.loops += [SimpleNamespace(vertex_index=vertex) for vertex in face]
            self.polygons.append(SimpleNamespace(
                index=index, loop_indices=range(start, start + len(face))))

    def normals_split_custom_set(self, normals):
        self.written = normals


FACES = [(0, 1, 2), (2, 1, 3)]
NORMALS = [(1, 0, 0), (2, 0, 1), (3, 1, 0), (4, 1, 1), (5, 2, 0), (6, 2, 1)]


class MirroredNormalsTests(unittest.TestCase):
    def test_normals_follow_their_corner_when_faces_are_flipped(self):
        mesh = FakeMesh(FACES, NORMALS, **{mesh_normals.KEEP_NORMALS_KEY: True})
        normals = mesh_normals.mirrored_normals(mesh)
        mesh.set_faces([tuple(reversed(face)) for face in FACES])
        mesh_normals.restore_normals(mesh, normals)
        self.assertEqual(mesh.written, [(-3, 1, 0), (-2, 0, 1), (-1, 0, 0),
                                        (-6, 2, 1), (-5, 2, 0), (-4, 1, 1)])

    def test_meshes_from_older_projects_are_left_alone(self):
        mesh = FakeMesh(FACES, NORMALS)
        normals = mesh_normals.mirrored_normals(mesh)
        mesh_normals.restore_normals(mesh, normals)
        self.assertIsNone(mesh.written)

    def test_meshes_without_custom_normals_need_nothing(self):
        mesh = FakeMesh(FACES, NORMALS, custom=False, **{mesh_normals.KEEP_NORMALS_KEY: True})
        self.assertIsNone(mesh_normals.mirrored_normals(mesh))


if __name__ == "__main__":
    unittest.main()
