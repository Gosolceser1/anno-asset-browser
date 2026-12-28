import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADDON_DIR = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg")
sys.path.insert(0, ADDON_DIR)

from export_state import temporary_export_state


class FakeMatrix:
    def __init__(self, value):
        self.value = value

    def copy(self):
        return FakeMatrix(self.value)

    def identity(self):
        self.value = "identity"

    def __matmul__(self, vector):
        return ("world", self.value, vector)


class FakeVertex:
    def __init__(self, co):
        self.co = co


class FakeMesh:
    def __init__(self, coords):
        self.vertices = [FakeVertex(co) for co in coords]
        self.users = 0

    def copy(self):
        return FakeMesh([vertex.co for vertex in self.vertices])


class FakeObject:
    def __init__(self, name, data=None, parent=None, selected=False):
        self.name = name
        self.data = data
        self.parent = parent
        self._matrix_world = FakeMatrix(f"world-{name}")
        self._matrix_basis = FakeMatrix(f"basis-{name}")
        self.matrix_parent_inverse = FakeMatrix(f"inverse-{name}")
        self.location = (1, 2, 3)
        self.rotation_mode = "QUATERNION"
        self.rotation_quaternion = (1, 0, 0, 0)
        self.rotation_axis_angle = (0, 1, 0, 0)
        self.rotation_euler = (0.1, 0.2, 0.3)
        self.scale = (2, 3, 4)
        self.selected = selected

    @property
    def matrix_world(self):
        return self._matrix_world

    @matrix_world.setter
    def matrix_world(self, value):
        self._matrix_world = value.copy()

    @property
    def matrix_basis(self):
        return self._matrix_basis

    @matrix_basis.setter
    def matrix_basis(self, value):
        self._matrix_basis = value.copy()
        self._matrix_world = FakeMatrix(f"world-{self.name}")

    def select_set(self, selected):
        self.selected = selected


class FakeObjectCollection(list):
    pass


class FakeMeshCollection:
    def __init__(self):
        self.removed = []

    def remove(self, mesh):
        self.removed.append(mesh)


class FakeContext:
    def __init__(self, objects, active):
        self._objects = objects
        self.view_layer = type("ViewLayer", (), {})()
        self.view_layer.objects = type("ViewLayerObjects", (), {})()
        self.view_layer.objects.active = active

    @property
    def selected_objects(self):
        return [obj for obj in self._objects if obj.selected]


class ExportStateTests(unittest.TestCase):
    def setUp(self):
        self.parent = FakeObject("parent")
        self.obj = FakeObject("model", FakeMesh([(1, 2, 3)]), self.parent, selected=True)
        self.other = FakeObject("other", selected=True)
        self.objects = FakeObjectCollection([self.parent, self.obj, self.other])
        self.active_before = self.other
        self.context = FakeContext(self.objects, self.active_before)
        self.meshes = FakeMeshCollection()
        self.original_data = self.obj.data
        self.original_world = self.obj.matrix_world.value
        self.original_basis = self.obj.matrix_basis.value
        self.original_parent_inverse = self.obj.matrix_parent_inverse.value

    def _mirror(self, obj):
        for vertex in obj.data.vertices:
            vertex.co = ("mirrored", vertex.co)

    def _assert_restored(self):
        self.assertIs(self.obj.data, self.original_data)
        self.assertIs(self.obj.parent, self.parent)
        self.assertEqual(self.obj.matrix_world.value, self.original_world)
        self.assertEqual(self.obj.matrix_basis.value, self.original_basis)
        self.assertEqual(self.obj.matrix_parent_inverse.value, self.original_parent_inverse)
        self.assertEqual(self.obj.location, (1, 2, 3))
        self.assertEqual(self.obj.rotation_mode, "QUATERNION")
        self.assertEqual(self.obj.rotation_quaternion, (1, 0, 0, 0))
        self.assertEqual(self.obj.scale, (2, 3, 4))
        self.assertTrue(self.obj.selected)
        self.assertTrue(self.other.selected)
        self.assertIs(self.context.view_layer.objects.active, self.active_before)
        self.assertEqual(len(self.meshes.removed), 1)
        self.assertEqual([vertex.co for vertex in self.original_data.vertices], [(1, 2, 3)])

    def test_restores_mesh_object_and_selection_when_export_fails(self):
        with self.assertRaisesRegex(RuntimeError, "export failed"):
            with temporary_export_state(
                    self.obj, self.context, self.objects, self.meshes, self._mirror):
                self.assertIsNot(self.obj.data, self.original_data)
                self.assertFalse(self.other.selected)
                raise RuntimeError("export failed")

        self._assert_restored()

    def test_restores_state_when_mesh_preparation_fails(self):
        def fail_mirroring(_obj):
            raise RuntimeError("mirror failed")

        with self.assertRaisesRegex(RuntimeError, "mirror failed"):
            with temporary_export_state(
                    self.obj, self.context, self.objects, self.meshes, fail_mirroring):
                self.fail("failed mesh preparation should not yield")

        self._assert_restored()

    def test_restores_none_active_object(self):
        self.context.view_layer.objects.active = None

        with temporary_export_state(
                self.obj, self.context, self.objects, self.meshes, self._mirror):
            self.assertIs(self.context.view_layer.objects.active, self.obj)

        self.assertIsNone(self.context.view_layer.objects.active)


if __name__ == "__main__":
    unittest.main()
