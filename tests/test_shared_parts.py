"""Converted parts share equal payloads and merge to the same package."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import glb_io  # noqa: E402
import package_glb  # noqa: E402
import shared_parts  # noqa: E402

IDENTITY = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]
TEXTURE = b"the texture both parts use"


def part(name, vertices):
    doc = {
        "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
        "nodes": [{"name": name, "mesh": 0}], "meshes": [{"primitives": []}],
        "buffers": [{"byteLength": len(vertices) + len(TEXTURE)}],
        "bufferViews": [
            {"buffer": 0, "byteOffset": 0, "byteLength": len(vertices)},
            {"buffer": 0, "byteOffset": len(vertices), "byteLength": len(TEXTURE)}],
        "images": [{"bufferView": 1, "mimeType": "image/png"}],
        "textures": [{"source": 0}], "materials": [{"name": name}],
    }
    return glb_io.encode_glb(doc, vertices + TEXTURE)


class SharedPartsTest(unittest.TestCase):
    def setUp(self):
        self.glbs = [part("a", b"12345678"), part("b", b"abcdefghijkl")]

    def test_equal_payloads_are_one_object(self):
        store = shared_parts.PartStore()
        first, second = (store.add(glb) for glb in self.glbs)
        self.assertEqual(first.payloads, (b"12345678", TEXTURE))
        self.assertIs(first.payloads[1], second.payloads[1])

    def test_the_package_is_the_same_as_from_whole_glbs(self):
        instances = [(name, "pkg.cfg", IDENTITY, (), ()) for name in ("a.rdm", "b.rdm")]
        keys = [package_glb.instance_key(rdm, cfg, diffs, overrides)
                for rdm, cfg, _world, diffs, overrides in instances]
        store = shared_parts.PartStore()
        whole = dict(zip(keys, self.glbs, strict=True))
        shared = {key: store.add(glb) for key, glb in whole.items()}
        (one, count), (other, wanted) = (
            package_glb.merge_glb_instances(parts, instances, None) for parts in (shared, whole))
        self.assertEqual(count, wanted)
        self.assertEqual(glb_io.encode_glb(one.doc, one.binary),
                         glb_io.encode_glb(other.doc, other.binary))

    def test_bytes_without_a_document_pass_through(self):
        self.assertEqual(shared_parts.PartStore().add(b"not a glb"), b"not a glb")


class InternTest(unittest.TestCase):
    """Payloads are shared exactly by content, whatever their type."""

    def test_equal_views_share_one_bytes_object(self):
        store = shared_parts.PartStore()
        data = bytes(range(256)) * 100
        first = store.intern(memoryview(bytearray(data)))
        second = store.intern(memoryview(data))
        self.assertIsInstance(first, bytes)
        self.assertIs(first, second)

    def test_same_length_and_ends_but_other_middle_stay_apart(self):
        store = shared_parts.PartStore()
        size = shared_parts.PartStore.SAMPLE * 3
        a = bytearray(size)
        b = bytearray(size)
        b[size // 2] = 1  # only the unsampled middle differs
        first, second = store.intern(memoryview(a)), store.intern(memoryview(b))
        self.assertEqual(first, bytes(a))
        self.assertEqual(second, bytes(b))
        self.assertIsNot(first, second)
        self.assertIs(store.intern(bytes(b)), second)

    def test_a_large_group_with_equal_ends_switches_to_full_hashes(self):
        store = shared_parts.PartStore()
        size = shared_parts.PartStore.SAMPLE * 3
        payloads = []
        for n in range(shared_parts.PartStore.MAX_SCAN * 3):
            body = bytearray(size)
            body[size // 2] = n + 1
            payloads.append(bytes(body))
        stored = [store.intern(memoryview(bytearray(p))) for p in payloads]
        self.assertEqual(stored, payloads)
        self.assertEqual(len({id(s) for s in stored}), len(payloads))
        again = [store.intern(p) for p in payloads]
        self.assertTrue(all(a is s for a, s in zip(again, stored)))

    def test_short_and_empty_payloads(self):
        store = shared_parts.PartStore()
        self.assertEqual(store.intern(b""), b"")
        self.assertIs(store.intern(memoryview(b"ab")), store.intern(b"ab"))


if __name__ == "__main__":
    unittest.main()
