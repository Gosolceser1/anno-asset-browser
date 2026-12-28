import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module
import package_glb


def _transform(pos=(0.0, 0.0, 0.0), scale=1.0):
    return (
        "<Transformer><Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
        f"<Position.x>{pos[0]}</Position.x>"
        f"<Position.y>{pos[1]}</Position.y>"
        f"<Position.z>{pos[2]}</Position.z>"
        "<Rotation.x>0</Rotation.x><Rotation.y>0</Rotation.y>"
        "<Rotation.z>0</Rotation.z><Rotation.w>1</Rotation.w>"
        f"<Scale>{scale}</Scale>"
        "<NonUniformScale.x>1</NonUniformScale.x>"
        "<NonUniformScale.y>1</NonUniformScale.y>"
        "<NonUniformScale.z>1</NonUniformScale.z>"
        "</Config></Transformer>"
    )


def _light(pos=(0.0, 0.0, 0.0), name="torch light", diffuse=(2.8, 2.8, 2.8),
           rng=1.0, color=None, cfg_type="LIGHT", scale=1.0):
    graph = ""
    if color:
        graph = (
            "<ColorGraph><i><t>0</t>"
            f"<c.r>{color[0]}</c.r><c.g>{color[1]}</c.g><c.b>{color[2]}</c.b>"
            "<c.a>1</c.a></i></ColorGraph>"
        )
    return (
        f"<Config><ConfigType>{cfg_type}</ConfigType>"
        f"{_transform(pos, scale)}"
        f"<Name>{name}</Name>"
        f"<Diffuse.r>{diffuse[0]}</Diffuse.r>"
        f"<Diffuse.g>{diffuse[1]}</Diffuse.g>"
        f"<Diffuse.b>{diffuse[2]}</Diffuse.b>"
        f"<Range>{rng}</Range><Type>0</Type><CastShadows>1</CastShadows>"
        f"{graph}</Config>"
    )


def _particle(pos=(0.0, 0.0, 0.0), name="fire_small_01", scale=0.5,
              file_name="data/base/graphics/library/effects/fire/rdp/fire_small_01.rdp",
              cfg_type="PARTICLE"):
    return (
        f"<Config><ConfigType>{cfg_type}</ConfigType>"
        f"{_transform(pos, scale)}"
        f"<Name>{name}</Name><FileName>{file_name}</FileName>"
        "<TimeScale>1</TimeScale></Config>"
    )


def _file(child, pos=(0.0, 0.0, 0.0)):
    return (
        "<Config><ConfigType>FILE</ConfigType>"
        + _transform(pos)
        + f"<FileName>{child}</FileName></Config>"
    )


def _cfg(*sections):
    body = "".join(sections)
    return f"<Config><ConfigType>MAIN</ConfigType>{body}</Config>"


def _section(tag, *blocks):
    return f"<{tag}>" + "".join(blocks) + f"</{tag}>"


def _transform_matrix():
    return [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


class PackageStateTests(unittest.TestCase):
    """The lights of a package follow the state its walk placed it in."""

    CFG = "data/a/tower.cfg"
    TURRET = "data/a/turret.cfg"

    @staticmethod
    def _gated(text, bits):
        return text.replace("<Transformer>", (
            "<Transformer><Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
            f"<Conditions>{bits}</Conditions></Config>"), 1)

    def _tower(self, *lamp_bits):
        model = ("<Config><ConfigType>MODEL</ConfigType><Transformer></Transformer>"
                 "<FileName>data/a/tower.rdm</FileName></Config>")
        sequence = ("<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>1000</SequenceID>"
                    "<Looped>1</Looped><Track><TrackElement><Type>2</Type><Condition>1</Condition>"
                    "<StartTime>0</StartTime><EndTime>1000</EndTime></TrackElement></Track>"
                    "</Config>")
        return _cfg(_section("Models", self._gated(model, 32)),
                    _section("Lights", *(self._gated(_light(name=f"lamp {bits}"), bits)
                                         for bits in lamp_bits)),
                    _section("Sequences", sequence))

    def _lamps(self, texts, game, turrets=()):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game=game)
        browser.entries = {}
        browser._read_entry = lambda path: texts.get(path, "")
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._dep_reports = {}
        browser._sequence_choice = None
        browser._package_turret_mounts = lambda _cfg, _trace="": list(turrets)
        with patch.object(browser_module, "_dbg"):
            browser._collect_cfg_package_nodes(self.CFG)
            found = browser._collect_cfg_scene_markers(self.CFG, **browser._as_placed())
        return [light["name"] for light in found["lights"]]

    def test_the_torches_of_a_tower_that_stands_in_its_lowest_state(self):
        # 117 roman_tower_02: the tower needs 32, its torches 32|64, its wreck 128.
        texts = {self.CFG: self._tower(96, 128)}
        for game in ("1800", "117"):
            self.assertEqual(self._lamps(texts, game), ["lamp 96"], game)

    def test_the_lamp_of_a_mounted_turret_in_1800(self):
        texts = {self.CFG: self._tower(96), self.TURRET: _cfg(_section("Lights", _light()))}
        turrets = [(self.TURRET, _transform((0.0, 2.0, 0.0)), "turret_0")]
        self.assertEqual(self._lamps(texts, "1800", turrets), ["lamp 96", "torch light"])
        self.assertEqual(self._lamps(texts, "117", turrets), ["lamp 96"])


class SceneMarkerCollectionTests(unittest.TestCase):
    def _browser(self, texts, game="117"):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = {path.lower(): ("archive.rda", object()) for path in texts}
        browser.app = SimpleNamespace(game=game)
        browser._read_entry = lambda path: texts.get(path.lower(), "")
        return browser

    def _markers(self, texts, root, game="117"):
        return self._browser(texts, game=game)._collect_cfg_scene_markers(root)

    def test_baked_shared_copy_supplies_inlined_markers(self):
        root = "data/base/graphics/example/institution_01.cfg"
        texts = {
            root: _cfg(_section("Files", _file(
                "data/base/graphics/library/props/lamps/torch.cfg"))),
            "shared/" + root[len("data/"):]: _cfg(
                _section("Lights", _light(pos=(1.0, 2.0, 3.0))),
                _section("Particles", _particle(pos=(1.0, 2.0, 3.0)))),
        }

        markers = self._markers(texts, root)

        self.assertEqual(len(markers["lights"]), 1)
        self.assertEqual(markers["lights"][0]["pos"], [1.0, 2.0, 3.0])
        self.assertEqual(len(markers["particles"]), 1)
        self.assertEqual(markers["particles"][0]["name"], "fire_small_01")
        self.assertTrue(markers["particles"][0]["file"].endswith(".rdp"))

    def test_config_type_match_is_case_insensitive(self):
        root = "data/base/graphics/example/temple.cfg"
        texts = {
            root: _cfg(
                _section("Lights", _light(cfg_type="Light")),
                _section("Particles", _particle(cfg_type="particle"))),
        }

        markers = self._markers(texts, root)

        self.assertEqual(len(markers["lights"]), 1)
        self.assertEqual(len(markers["particles"]), 1)

    def test_empty_baked_copy_falls_back_to_data_source(self):
        root = "data/base/graphics/example/fire_small_01.cfg"
        texts = {
            root: _cfg(_section("Lights", _light(pos=(0.0, 0.5, 0.0)))),
            "shared/" + root[len("data/"):]: "",
        }

        markers = self._markers(texts, root)

        self.assertEqual(len(markers["lights"]), 1)
        self.assertEqual(markers["lights"][0]["pos"], [0.0, 0.5, 0.0])

    def test_same_child_cfg_at_two_transforms_keeps_both_markers(self):
        root = "data/base/graphics/library/props/group.cfg"
        child = "data/base/graphics/library/props/lamps/torch.cfg"
        texts = {
            root: _cfg(_section(
                "Files",
                _file(child, pos=(0.0, 0.0, 0.0)),
                _file(child, pos=(5.0, 0.0, 0.0)),
            )),
            child: _cfg(_section("Lights", _light(pos=(1.0, 2.0, 3.0)))),
        }

        markers = self._markers(texts, root)

        self.assertEqual(
            sorted(tuple(light["pos"]) for light in markers["lights"]),
            [(1.0, 2.0, 3.0), (6.0, 2.0, 3.0)],
        )

    def test_child_files_resolve_through_baked_shared_copy(self):
        root = "data/base/graphics/library/props/group.cfg"
        child = "data/base/graphics/library/props/lamps/torch.cfg"
        texts = {
            root: _cfg(_section("Files", _file(child, pos=(10.0, 0.0, 0.0)))),
            child: _cfg(_section("Models")),
            "shared/" + child[len("data/"):]: _cfg(
                _section("Lights", _light(pos=(1.0, 2.0, 3.0)))),
        }

        markers = self._markers(texts, root)

        self.assertEqual(len(markers["lights"]), 1)
        self.assertEqual(markers["lights"][0]["pos"], [11.0, 2.0, 3.0])

    def test_file_transform_offsets_child_marker(self):
        root = "data/base/graphics/library/props/group.cfg"
        child = "data/base/graphics/library/props/lamps/torch.cfg"
        texts = {
            root: _cfg(_section("Files", _file(child, pos=(0.0, 1.0, 0.0)))),
            child: _cfg(_section("Lights", _light(pos=(1.0, 2.0, 3.0), scale=2.0))),
        }

        markers = self._markers(texts, root)

        self.assertEqual(len(markers["lights"]), 1)
        self.assertEqual(markers["lights"][0]["pos"], [1.0, 3.0, 3.0])

    def test_colorgraph_key_color_wins_over_gray_diffuse(self):
        root = "data/base/graphics/example/lit.cfg"
        texts = {
            root: _cfg(_section(
                "Lights",
                _light(name="warm", diffuse=(2.8, 2.8, 2.8),
                       color=(0.99, 0.68, 0.35)),
                _light(name="plain", pos=(1.0, 0.0, 0.0),
                       diffuse=(0.5, 1.0, 1.5), rng=2.0),
            )),
        }

        markers = self._markers(texts, root)

        by_name = {light["name"]: light for light in markers["lights"]}
        self.assertEqual(by_name["warm"]["color"], [0.99, 0.68, 0.35])
        self.assertEqual(by_name["plain"]["color"], [0.3333, 0.6667, 1.0])

    def test_duplicate_markers_are_collapsed_across_sections(self):
        root = "data/base/graphics/example/duplicate.cfg"
        light = _light(pos=(4.0, 5.0, 6.0))
        texts = {root: _cfg(_section("Lights", light, light, light))}

        markers = self._markers(texts, root)

        self.assertEqual(len(markers["lights"]), 1)

    def test_same_position_lights_with_different_colors_are_kept(self):
        root = "data/base/graphics/example/spot.cfg"
        texts = {
            root: _cfg(_section(
                "Lights",
                _light(name="spot", pos=(1.0, 2.0, 3.0),
                       color=(0.17, 0.16, 0.13), rng=2.8),
                _light(name="spot", pos=(1.0, 2.0, 3.0),
                       color=(0.61, 0.76, 0.77), rng=2.8),
            )),
        }

        markers = self._markers(texts, root)

        self.assertEqual(len(markers["lights"]), 2)
        self.assertEqual(
            sorted(tuple(light["color"]) for light in markers["lights"]),
            [(0.17, 0.16, 0.13), (0.61, 0.76, 0.77)],
        )

    def test_file_cycle_terminates_and_keeps_each_cfg_once(self):
        first = "data/base/graphics/example/a.cfg"
        second = "data/base/graphics/example/b.cfg"
        texts = {
            first: _cfg(
                _section("Lights", _light(name="a", pos=(0.0, 0.0, 0.0))),
                _section("Files", _file(second))),
            second: _cfg(
                _section("Lights", _light(name="b", pos=(1.0, 0.0, 0.0))),
                _section("Files", _file(first))),
        }

        markers = self._markers(texts, first)

        self.assertEqual(sorted(light["name"] for light in markers["lights"]),
                         ["a", "b"])

    def test_bone_link_light_keeps_host_joint_and_local_transform(self):
        root = "data/base/graphics/example/forge.cfg"
        light = _light(name="forge", pos=(0.5, 1.0, 2.0)).replace(
            "<Transformer>",
            "<Transformer><Config><ConfigType>BONELINK_TRANSFORM</ConfigType>"
            "<ModelID>1</ModelID><SkeletonID>0</SkeletonID><BoneID>2</BoneID>"
            "</Config>", 1)
        texts = {root: _cfg(_section("Models"), _section("Lights", light))}

        markers = self._markers(texts, root, game="1800")
        record = markers["lights"][0]

        self.assertEqual(record["boneLink"],
                         {"model": 1, "hash": None, "bone": 2, "skeleton": 0})
        self.assertEqual(record["cfg"], root)
        self.assertEqual(record["local"][12:15], [0.5, 1.0, 2.0])
        flipped = package_glb.mirror_scene_markers(markers)["lights"][0]
        self.assertTrue(flipped["mirrored"])
        self.assertEqual(flipped["local"], record["local"])
        self.assertEqual(flipped["pos"][0], -record["pos"][0])
        self.assertNotIn("mirrored", record)

    def test_hang_lights_resolves_bone_id_and_hash_and_logs_missing(self):
        root = "data/base/graphics/example/forge.cfg"
        host = "data/base/graphics/example/rdm/host_lod0.rdm"

        def linked(name, bone_xml):
            light = _light(name=name, pos=(0.5, 1.0, 2.0)).replace(
                "</Transformer>",
                "<Config><ConfigType>BONELINK_TRANSFORM</ConfigType>"
                "<ModelID>1</ModelID>" + bone_xml + "</Config></Transformer>", 1)
            return light

        texts = {
            root: _cfg(
                _section("Models"),
                _section(
                    "Lights",
                    linked("by_id", "<SkeletonID>0</SkeletonID><BoneID>1</BoneID>"),
                    linked("by_hash",
                           f"<BoneHash>{package_glb.bone_hash('hook')}</BoneHash>"),
                    linked("missing", "<BoneID>9</BoneID>"),
                )),
        }
        browser = self._browser(texts, game="1800")
        browser.entries[host] = ("archive.rda", b"host-rdm")
        browser._read_bytes = lambda _archive, entry: entry
        browser._package_model_hosts = {(root.lower(), 1): 1}
        markers = browser._collect_cfg_scene_markers(root)
        instances = [(host, root, _transform_matrix(), None, ())]
        logs = []
        with patch.object(browser_module, "skeleton_joints",
                          lambda _data: (["root", "hook"], [-1, 0])), \
                patch.object(browser_module, "_dbg",
                             lambda _category, message, **fields:
                             logs.append((message, fields))):
            browser._hang_lights_on_joints(markers, instances, "trace")

        by_name = {light["name"]: light for light in markers["lights"]}
        self.assertEqual(by_name["by_id"]["joint"], {"placement": 1, "name": "hook"})
        self.assertEqual(by_name["by_hash"]["joint"], {"placement": 1, "name": "hook"})
        self.assertNotIn("joint", by_name["missing"])
        self.assertTrue(any(message == "light joint unresolved"
                            and fields.get("name") == "missing"
                            for message, fields in logs))

    def test_a_large_building_keeps_all_its_lamps_and_effects(self):
        # 117 coliseum_small: 194 lamps and 391 effects, of which 48 and 64 were kept.
        root = "data/base/graphics/example/big.cfg"
        child = "data/base/graphics/example/child.cfg"
        texts = {
            root: _cfg(
                _section("Lights", *(_light(name=f"light {index}", pos=(float(index), 0.0, 0.0))
                                     for index in range(150))),
                _section("Particles", *(_particle(name=f"fire {index}",
                                                  pos=(float(index), 1.0, 0.0))
                                        for index in range(300))),
                _section("Files", _file(child))),
            child: _cfg(_section("Lights", *(_light(name=f"child {index}",
                                                    pos=(float(index), 1.0, 0.0))
                                             for index in range(44)))),
        }
        for game in ("1800", "117"):
            markers = self._markers(texts, root, game=game)
            self.assertEqual((len(markers["lights"]), len(markers["particles"])), (194, 300))

    def test_non_117_games_keep_the_requested_data_cfg(self):
        root = "data/base/graphics/example/1800.cfg"
        texts = {
            root: _cfg(_section("Lights", _light(pos=(7.0, 8.0, 9.0)))),
            "shared/" + root[len("data/"):]: _cfg(
                _section("Lights", _light(pos=(0.0, 0.0, 0.0)))),
        }

        markers = self._markers(texts, root, game="1800")

        self.assertEqual(len(markers["lights"]), 1)
        self.assertEqual(markers["lights"][0]["pos"], [7.0, 8.0, 9.0])

    def test_anno_2070_m_prefixed_sections_are_normalized(self):
        root = "data/base/graphics/example/2070.cfg"
        texts = {
            root: (
                "<m_Config><m_ConfigType>MAIN</m_ConfigType>"
                "<m_Lights><m_Config><m_ConfigType>LIGHT</m_ConfigType>"
                + _transform((1.0, 2.0, 3.0))
                + "<m_Name>m light</m_Name><m_Range>1.0</m_Range>"
                "<m_Particles><m_Config><m_ConfigType>PARTICLE</m_ConfigType>"
                + _transform((0.0, 1.0, 0.0))
                + "<m_Name>m particle</m_Name><m_Scale>0.5</m_Scale>"
                "</m_Config></m_Particles>"
                "</m_Config></m_Lights>"
                "</m_Config>"
            ),
        }

        markers = self._markers(texts, root, game="2070")

        self.assertEqual(len(markers["lights"]), 1)
        self.assertEqual(markers["lights"][0]["name"], "m light")
        self.assertEqual(markers["lights"][0]["pos"], [1.0, 2.0, 3.0])
        self.assertEqual(len(markers["particles"]), 1)
        self.assertEqual(markers["particles"][0]["name"], "m particle")


class SceneMarkerGlbTests(unittest.TestCase):
    def test_merge_embeds_scene_markers_in_asset_extras(self):
        source_doc = {
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": []}],
            "nodes": [],
            "meshes": [],
        }
        markers = {
            "lights": [{
                "name": "torch light",
                "pos": [1.0, 2.0, 3.0],
                "color": [1.0, 0.72, 0.49],
                "range": 1.0,
                "type": 0,
                "castShadows": True,
            }],
            "particles": [{
                "name": "fire_small_01",
                "pos": [1.0, 1.9, 3.0],
                "scale": 0.8,
                "file": "data/base/graphics/library/effects/fire/rdp/fire_small_01.rdp",
            }],
        }

        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "source.glb"
            target = Path(folder) / "merged.glb"
            json_chunk = json.dumps(source_doc, separators=(",", ":")).encode("utf-8")
            json_chunk += b" " * ((-len(json_chunk)) % 4)
            source.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
            )

            with patch.object(package_glb, "_dbg", lambda *_args, **_kwargs: None):
                package_glb.merge_glb_instances(
                    {"part": source}, [], target, scene_markers=markers)

            offset = 12
            output_doc = None
            raw = target.read_bytes()
            while offset + 8 <= len(raw):
                length, kind = struct.unpack_from("<II", raw, offset)
                offset += 8
                chunk = raw[offset:offset + length]
                offset += length
                if kind == 0x4E4F534A:
                    output_doc = json.loads(chunk.rstrip(b" \0").decode("utf-8"))

            self.assertIsNotNone(output_doc)
            self.assertEqual(
                output_doc["asset"]["extras"]["annoRdaScene"], markers)


if __name__ == "__main__":
    unittest.main()
