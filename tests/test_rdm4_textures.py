"""rdm4_textures: rdm4's texture PNGs are encoded once and reattached.

The fake rdm4 below writes what rdm4-bin writes for ``-t`` (measured on real
parts: see the module docstring); the real-tool check is in
docs/shared/engine/game-data-scan.md.
"""
import os
import subprocess
import sys
import tempfile
import threading
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import glb_io  # noqa: E402
import rdm4_textures  # noqa: E402

GEOMETRY = bytes(range(24))


def fake_rdm4(materials):
    """A runner that converts like rdm4: geometry, then one PNG per -t."""
    calls = []

    def run(command):
        calls.append(list(command))
        _base, textures = rdm4_textures.split_textures(command)
        out = command[command.index("-o") + 1]
        doc = {"asset": {"version": "2.0"},
               "bufferViews": [{"buffer": 0, "byteLength": len(GEOMETRY), "byteOffset": 0}],
               "buffers": [{"byteLength": 0}],
               "materials": [{"pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 1]}}
                             for _ in range(materials)]}
        binary = bytearray(GEOMETRY)
        count = min(len(textures), materials)
        if count:
            doc["images"], doc["textures"], doc["samplers"] = [], [], []
        for index, path in enumerate(textures[:count]):
            with open(path, "rb") as fh:
                png = b"PNG:" + fh.read()
            png += bytes((-len(png)) % 4)
            doc["bufferViews"].append({"buffer": 0, "byteLength": len(png),
                                       "byteOffset": len(binary)})
            binary.extend(png)
            doc["images"].append({"bufferView": index + 1, "mimeType": "image/png"})
            doc["textures"].append({"sampler": index, "source": index})
            doc["samplers"].append({"wrapS": 10497, "wrapT": 10497})
            doc["materials"][index]["pbrMetallicRoughness"]["baseColorTexture"] = {
                "index": index, "texCoord": 0}
        doc["buffers"][0]["byteLength"] = len(binary)
        chunks, total = glb_io.encode_glb_chunks(doc, bytes(binary))
        glb_io.write_glb_chunks(out, chunks, total)
        return subprocess.CompletedProcess(command, 0, "", "")

    return run, calls


class Rdm4TexturesTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.dir = folder.name
        self.tool = self.path("rdm4.exe", b"tool")
        self.a = self.path("a.dds", b"texture-a")
        self.b = self.path("b.dds", b"texture-bb")

    def path(self, name, data):
        full = os.path.join(self.dir, name)
        with open(full, "wb") as fh:
            fh.write(data)
        return full

    def command(self, out, *textures):
        cmd = [self.tool, "-i", "model.rdm", "-o", os.path.join(self.dir, out), "--force"]
        for texture in textures:
            cmd += ["-t", texture]
        return cmd

    def read(self, out):
        glb = glb_io.read_glb_file(os.path.join(self.dir, out))
        return glb.doc, bytes(glb.binary)

    def test_second_conversion_reuses_the_encoded_textures(self):
        cache = rdm4_textures.PngCache()
        for materials, textures in ((1, (self.a,)), (2, (self.a, self.b)),
                                    (3, (self.a,)), (2, (self.a, self.b, self.a)),
                                    (3, (self.b, self.b, self.a))):
            run, calls = fake_rdm4(materials)
            run(self.command("ref.glb", *textures))
            rdm4_textures.run_with_cached_textures(self.command("fast.glb", *textures),
                                                   run, cache)
            calls.clear()
            rdm4_textures.run_with_cached_textures(self.command("fast.glb", *textures),
                                                   run, cache)
            self.assertEqual(len(calls), 1)
            self.assertNotIn("-t", calls[0], (materials, textures))
            self.assertEqual(self.read("fast.glb"), self.read("ref.glb"), (materials, textures))

    def test_new_textures_are_encoded_one_per_run_with_the_same_bytes(self):
        # rdm4 encodes -t textures in series (117 estate: 33 maps, 6.5 s);
        # one run per texture in parallel gives the same output.
        cache = rdm4_textures.PngCache()
        run, calls = fake_rdm4(2)
        run(self.command("ref.glb", self.a, self.b))
        calls.clear()
        rdm4_textures.run_with_cached_textures(self.command("par.glb", self.a, self.b),
                                               run, cache)
        self.assertEqual(sorted(call.count("-t") for call in calls), [0, 1, 1])
        self.assertEqual(self.read("par.glb"), self.read("ref.glb"))
        self.assertEqual([name for name in os.listdir(self.dir) if ".tex" in name], [])

    def test_unknown_texture_runs_the_full_command(self):
        cache = rdm4_textures.PngCache()
        run, calls = fake_rdm4(2)
        rdm4_textures.run_with_cached_textures(self.command("x.glb", self.a), run, cache)
        calls.clear()
        rdm4_textures.run_with_cached_textures(self.command("x.glb", self.a, self.b), run, cache)
        self.assertEqual(calls[0].count("-t"), 2)

    def test_textured_output_falls_back_to_the_full_command(self):
        # A geometry-only run that still carries images is not rdm4's
        # layout: the original command runs.
        cache = rdm4_textures.PngCache()
        run, calls = fake_rdm4(1)
        rdm4_textures.run_with_cached_textures(self.command("y.glb", self.a), run, cache)

        made = []

        def textured_anyway(command):
            made.append(list(command))
            return run(command if "-t" in command else command + ["-t", self.b])

        rdm4_textures.run_with_cached_textures(self.command("y.glb", self.a),
                                               textured_anyway, cache)
        self.assertEqual(len(made), 2)
        self.assertNotIn("-t", made[0])
        self.assertIn("-t", made[1])
        self.assertEqual(self.read("y.glb")[0]["images"][0]["bufferView"], 1)

    def test_concurrent_parts_encode_a_shared_texture_once(self):
        cache = rdm4_textures.PngCache()
        run, calls = fake_rdm4(1)
        started, release = threading.Event(), threading.Event()

        def slow(command):
            if "-t" in command:
                started.set()
                release.wait(5)
            return run(command)

        first = threading.Thread(target=rdm4_textures.run_with_cached_textures,
                                 args=(self.command("p1.glb", self.a), slow, cache))
        first.start()
        started.wait(5)
        second = threading.Thread(target=rdm4_textures.run_with_cached_textures,
                                  args=(self.command("p2.glb", self.a), slow, cache))
        second.start()
        release.set()
        first.join(5)
        second.join(5)
        self.assertEqual(sum("-t" in call for call in calls), 1)
        self.assertEqual(self.read("p1.glb"), self.read("p2.glb"))

    def test_cache_drops_the_oldest_past_its_limit(self):
        cache = rdm4_textures.PngCache(limit=10)
        cache.put("a", b"12345")
        cache.put("b", b"12345")
        cache.get("a")
        cache.put("c", b"12345")
        self.assertIsNotNone(cache.get("a"))
        self.assertIsNone(cache.get("b"))


if __name__ == "__main__":
    unittest.main()
