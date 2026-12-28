"""Viewer load helpers that replaced per-corner loops on the Tk thread must
produce exactly what those loops did (kept here as the reference)."""
import os
import random
import sys
import types
import unittest
from array import array

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_viewer  # noqa: E402
import mesh_viewer  # noqa: E402


def reference_interleave(model):
    """GLMeshRenderer.upload's vertex loop before interleave_vertices."""
    skinned = getattr(model, "skin", None) is not None
    skin_vertices = getattr(model, "vertex_skin", None) or ()
    per_material = {}
    vertex_index = 0
    corner_normals = getattr(model, "triangle_normals", None) or ()
    for tri_index, (points, uv, material) in enumerate(model.triangles):
        verts = per_material.setdefault(material, array("f"))
        normals = corner_normals[tri_index] if tri_index < len(corner_normals) else None
        for index, point in enumerate(points):
            verts.extend((point[0], point[1], point[2]))
            verts.extend(uv[index] if uv else (0.5, 0.5))
            verts.extend(normals[index] if normals else (0.0, 0.0, 0.0))
            if skinned:
                joints, weights = ((0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))
                if vertex_index < len(skin_vertices):
                    joints, weights = skin_vertices[vertex_index]
                verts.extend(float(value) for value in joints)
                verts.extend(weights)
            vertex_index += 1
    return per_material


def reference_uv_bounds(triangles):
    """MeshViewer.__init__'s UV bounds loop before uv_bounds."""
    out = {}
    for _points, uv, material in triangles:
        if not uv:
            continue
        us = [p[0] for p in uv]
        vs = [p[1] for p in uv]
        bounds = out.get(material)
        if bounds is None:
            out[material] = [min(us), max(us), min(vs), max(vs)]
        else:
            bounds[0] = min(bounds[0], min(us))
            bounds[1] = max(bounds[1], max(us))
            bounds[2] = min(bounds[2], min(vs))
            bounds[3] = max(bounds[3], max(vs))
    return out


def random_model(seed, skinned, triangles=300):
    rng = random.Random(seed)

    def point():
        return tuple(rng.uniform(-5, 5) for _ in range(3))

    tris, normals, skin = [], [], []
    for index in range(triangles):
        uv = None if index % 7 == 0 else tuple((rng.random(), rng.random()) for _ in range(3))
        tris.append((tuple(point() for _ in range(3)), uv, f"m{index % 4}"))
        normals.append(None if index % 5 == 0 else tuple(point() for _ in range(3)))
        for _corner in range(3):
            skin.append(((rng.randrange(40), 0, 1, 2), (0.5, 0.25, 0.25, 0.0)))
    # A short skin list and a short normal list: the tail takes the defaults.
    return types.SimpleNamespace(triangles=tris, triangle_normals=normals[:-9],
                                 skin=object() if skinned else None,
                                 vertex_skin=skin[:-5] if skinned else None)


class ViewerLoadHelperTests(unittest.TestCase):
    def test_interleave_matches_the_per_corner_loop(self):
        for skinned in (False, True):
            model = random_model(3, skinned)
            got = gl_viewer.interleave_vertices(model)
            want = reference_interleave(model)
            self.assertEqual(sorted(got), sorted(want))
            for material, verts in want.items():
                self.assertEqual(b"".join(got[material]), verts.tobytes(), (skinned, material))

    def test_uv_bounds_match_the_per_triangle_loop(self):
        model = random_model(5, False)
        self.assertEqual(mesh_viewer.uv_bounds(model.triangles),
                         reference_uv_bounds(model.triangles))
        self.assertEqual(mesh_viewer.uv_bounds([]), {})


class SharedMapStatsTests(unittest.TestCase):
    def test_materials_sharing_a_map_measure_it_once(self):
        from PIL import Image
        flat = Image.new("RGBA", (64, 64), (128, 128, 255, 255))
        bumpy = Image.new("RGBA", (64, 64))
        bumpy.putdata([(x * 4 % 256, y * 4 % 256, 255, (x * y) % 256)
                       for y in range(64) for x in range(64)])
        metal = Image.new("RGBA", (64, 64), (40, 40, 40, 200))
        document = {"materials": [{"extras": {"annoRda": {"prpSettings": {}}}}
                                  for _ in range(4)]}
        maps = {"normal": {0: bumpy, 1: bumpy, 2: flat, 3: bumpy},
                "metallic_roughness": {0: metal, 2: metal, 3: metal}}
        calls = []
        original = mesh_viewer.GlbModel.__dict__["_map_stats"]

        def counted(image, size=64):
            calls.append(image)
            return original.__func__(image, size)

        mesh_viewer.GlbModel._map_stats = staticmethod(counted)
        try:
            shared = mesh_viewer.GlbModel._material_surfaces(document, maps)
            measured = len(calls)
            copies = {role: {index: image.copy() for index, image in per.items()}
                      for role, per in maps.items()}
            separate = mesh_viewer.GlbModel._material_surfaces(document, copies)
        finally:
            mesh_viewer.GlbModel._map_stats = original
        # The two normal maps, once each; how an Anno metal map is read does
        # not depend on its pixels.
        self.assertEqual(measured, 2)
        self.assertEqual(shared, separate)
        self.assertEqual(shared[0]["has_normal"], 1)
        # The neutral (128,128) map is a valid gloss-only normal map now
        # (model_common.fxh always reads normalSample.a as gloss).
        self.assertEqual(shared[2]["has_normal"], 1)
        self.assertEqual(shared[2]["normal_alpha_gloss"], 1)


if __name__ == "__main__":
    unittest.main()
