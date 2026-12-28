"""blender_project keeps height maps out of the exported GLB's normal slot."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import blender_project  # noqa: E402


class _Link(SimpleNamespace):
    """Compared by identity: its sockets point back at it."""
    __eq__ = object.__eq__
    __hash__ = object.__hash__


class _Links(list):
    def remove(self, link):
        super().remove(link)
        link.to_socket.links.remove(link)
        link.from_socket.links.remove(link)

    def new(self, from_socket, to_socket):
        link = _Link(from_socket=from_socket, to_socket=to_socket)
        self.append(link)
        from_socket.links.append(link)
        to_socket.links.append(link)
        return link


def _socket(name):
    return SimpleNamespace(name=name, links=[])


class _Inputs(dict):
    def get(self, key, default=None):
        return super().get(key, default)


def _tree(kind="ShaderNodeTree"):
    tree = SimpleNamespace(bl_idname=kind, nodes=[], links=_Links())
    height_tex = SimpleNamespace(bl_idname="ShaderNodeTexImage", inputs=_Inputs(),
                                 outputs={"Color": _socket("Color")})
    normal_map = SimpleNamespace(bl_idname="ShaderNodeNormalMap", inputs=_Inputs(),
                                 outputs={"Normal": _socket("Normal")})
    bump = SimpleNamespace(bl_idname="ShaderNodeBump",
                           inputs=_Inputs(Height=_socket("Height"), Normal=_socket("Normal")))
    tree.nodes += [height_tex, normal_map, bump]
    tree.links.new(height_tex.outputs["Color"], bump.inputs["Height"])
    tree.links.new(normal_map.outputs["Normal"], bump.inputs["Normal"])
    return tree, bump


class DetachBumpHeightTests(unittest.TestCase):
    def setUp(self):
        self.group, self.group_bump = _tree()
        material_tree, self.material_bump = _tree()
        fake_bpy = SimpleNamespace(data=SimpleNamespace(
            node_groups=[self.group, SimpleNamespace(bl_idname="GeometryNodeTree", nodes=[])],
            materials=[SimpleNamespace(node_tree=material_tree),
                       SimpleNamespace(node_tree=None)]))
        self._saved = blender_project.bpy
        blender_project.bpy = fake_bpy

    def tearDown(self):
        blender_project.bpy = self._saved

    def test_height_unhooked_and_restored_normal_kept(self):
        detached = blender_project._detach_glb_unsafe_links()
        self.assertEqual(len(detached), 2)
        for bump in (self.group_bump, self.material_bump):
            self.assertEqual(bump.inputs["Height"].links, [])
            self.assertEqual(len(bump.inputs["Normal"].links), 1)
        blender_project._reattach(detached)
        for bump in (self.group_bump, self.material_bump):
            self.assertEqual(len(bump.inputs["Height"].links), 1)

    def test_preview_only_rules_are_unhooked_and_restored(self):
        rules = {}
        for name, index in blender_project.PREVIEW_ONLY_INPUTS.items():
            node = SimpleNamespace(bl_idname="ShaderNodeMath", name=name,
                                   inputs=[_socket(str(n)) for n in range(3)])
            for socket in node.inputs:
                self.group.links.new(_socket("source"), socket)
            self.group.nodes.append(node)
            rules[name] = (node, index)
        detached = blender_project._detach_glb_unsafe_links()
        for node, index in rules.values():
            self.assertEqual([len(s.links) for s in node.inputs],
                             [int(n != index) for n in range(3)])
        blender_project._reattach(detached)
        for node, _index in rules.values():
            self.assertEqual([len(s.links) for s in node.inputs], [1, 1, 1])

    def test_nothing_to_detach_when_no_height(self):
        blender_project._detach_glb_unsafe_links()
        self.assertEqual(blender_project._detach_glb_unsafe_links(), [])


if __name__ == "__main__":
    unittest.main()
