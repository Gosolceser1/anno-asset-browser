"""A large package shows its building before its people (first_stage)."""
import copy
import gc
import json
import os
import struct
import sys
import time
import types
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import first_stage  # noqa: E402
import glb_io  # noqa: E402
import mesh_viewer  # noqa: E402
import package_glb  # noqa: E402
import shared_parts  # noqa: E402

WORLD = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]


def _part(name):
    """A converted part of one triangle."""
    doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
           "nodes": [{"mesh": 0, "name": name}],
           "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1,
                                       "material": 0}]}],
           "materials": [{"name": name, "extras": {"annoRda": {}}}],
           "buffers": [{"byteLength": 44}],
           "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 36},
                           {"buffer": 0, "byteOffset": 36, "byteLength": 6}],
           "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
                          "min": [0, 0, 0], "max": [1, 1, 0]},
                         {"bufferView": 1, "componentType": 5123, "count": 3,
                          "type": "SCALAR"}]}
    binary = struct.pack("<9f3H", 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 2) + b"\0\0"
    return shared_parts.PartStore().add(glb_io.join_glb_pieces(doc, [binary]))


def _placed(name):
    return f"data/{name}.rdm", "data/x.cfg", list(WORLD), (), ()


def _key(name):
    rdm, owner, _world, diffs, overrides = _placed(name)
    return package_glb.instance_key(rdm, owner, diffs, overrides)


class FirstStageTests(unittest.TestCase):
    def setUp(self):
        self.instances = [_placed(name) for name in ("house", "sail", "wheel", "house")]
        self.parts = {_key(name): _part(name) for name in ("house", "sail", "wheel")}
        self.shown = []
        self.stage = first_stage.FirstStage(
            self.shown.append, self.instances,
            {2: {"chain": [{"kind": "bone"}]}, 4: {"chain": []}}, {_key("wheel")})

    def test_only_what_stands_still_is_in_it(self):
        self.assertEqual(self.stage.keys, {_key("house")})
        self.stage.show(self.parts, False, {})
        doc = self.shown[0].doc
        self.assertEqual(len(doc["scenes"][0]["nodes"]), 2)
        self.assertEqual([mat["name"] for mat in doc["materials"]], ["house"])

    def test_every_placement_keeps_its_number(self):
        self.stage.show(self.parts, False, {"models": {1: "one", 2: "two", 4: "four"}})
        text = json.dumps(self.shown[0].doc)
        self.assertIn("four", text)
        self.assertNotIn("two", text)

    def test_the_parts_are_left_as_they_were(self):
        """The whole package is joined from the same parts afterwards."""
        before = copy.deepcopy({key: part.doc for key, part in self.parts.items()})
        self.stage.show(self.parts, True, {"glow_off": {_key("house"): "x"}})
        self.assertEqual(before, {key: part.doc for key, part in self.parts.items()})

    def test_a_small_crowd_is_not_worth_it(self):
        self.assertFalse(first_stage.worth_it(first_stage.LEAST_LATER - 1))
        self.assertTrue(first_stage.worth_it(first_stage.LEAST_LATER))

    def test_what_only_moves_is_not_shown_first(self):
        moving = first_stage.FirstStage(self.shown.append, self.instances[1:3],
                                        {1: {"chain": [{"kind": "bone"}]}}, {_key("wheel")})
        moving.show(self.parts, False, {})
        self.assertEqual(self.shown, [])

    def test_memory_is_asked_for_the_building_twice(self):
        with mock.patch.object(first_stage.view_state, "room_for",
                               return_value=False) as room:
            self.assertFalse(self.stage.fits(self.parts))
        room.assert_called_once_with(2 * 2 * first_stage.SPARE)


class WaitTests(unittest.TestCase):
    def test_waits_until_the_model_is_drawn(self):
        model = object()
        viewer = types.SimpleNamespace(model=model, _gl_failed=False, _gpu_stats={})
        looks = []

        def viewer_now():
            looks.append(1)
            if len(looks) == 3:
                viewer._gpu_stats["frames"] = 1
            return viewer if len(looks) > 1 else None
        first_stage.wait_until_drawn(viewer_now, model, lambda: False)
        self.assertEqual(len(looks), 3)

    def test_ends_when_another_object_was_chosen(self):
        started = time.monotonic()
        first_stage.wait_until_drawn(lambda: None, object(), lambda: True)
        self.assertLess(time.monotonic() - started, 1.0)


class ReaderMemoryTests(unittest.TestCase):
    def test_a_read_model_does_not_keep_the_file(self):
        """Its two walks called themselves, which kept the whole file until
        Python's search for unused objects ran; that rests during a load."""
        data = package_glb.merge_glb_instances(
            {_key("house"): _part("house")}, [_placed("house")], None)[0]
        gc.collect()
        gc.disable()
        try:
            model = mesh_viewer.GlbModel(data)
            gc.set_debug(gc.DEBUG_SAVEALL)
            gc.collect()
            left = [item.__qualname__ for item in gc.garbage
                    if isinstance(item, types.FunctionType) and "GlbModel" in item.__qualname__]
        finally:
            gc.set_debug(0)
            gc.garbage.clear()
            gc.enable()
        self.assertEqual(left, [])
        self.assertEqual(len(model.triangles), 1)


if __name__ == "__main__":
    unittest.main()
