"""Crates that stand on the ground, disabled maps, and the ambient views."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import ground_control  # noqa: E402
from studio_lighting import StudioSettings, studio_light
import package_glb  # noqa: E402
import prp_fields  # noqa: E402
import shader_sources  # noqa: E402
import terrain_adapt  # noqa: E402


def _placed(position, scale=1.0, quarter_turn=False):
    matrix = [scale, 0, 0, 0, 0, scale, 0, 0, 0, 0, scale, 0, *position, 1]
    if quarter_turn:  # +90 degrees around X: local Y points to world Z
        matrix[4:7], matrix[8:11] = [0, 0, scale], [0, -scale, 0]
    return [float(value) for value in matrix]


def _document(*modes, skin=False):
    materials = [{"extras": {"annoRda": {terrain_adapt.MATERIAL_KEY: mode}}} for mode in modes]
    primitives = [{"attributes": {}, "material": index} for index in range(len(modes))]
    node = {"name": "factory", "mesh": 0}
    if skin:
        node["skin"] = 0
    return {"nodes": [node], "meshes": [{"primitives": primitives}], "materials": materials}


class MaterialModeTests(unittest.TestCase):
    def mode(self, **tags):
        return terrain_adapt.material_mode(lambda name: tags.get(name, ""))

    def test_the_switches_pick_the_mode(self):
        self.assertEqual(self.mode(), "")
        self.assertEqual(self.mode(ABSOLUTE_TERRAIN_ADAPTION="1"), "")
        self.assertEqual(self.mode(ADJUST_TO_TERRAIN_HEIGHT="1"), terrain_adapt.OBJECT)
        self.assertEqual(self.mode(cAdjustToTerrainHeight="1"), terrain_adapt.OBJECT)
        self.assertEqual(self.mode(ADJUST_TO_TERRAIN_HEIGHT="1", ABSOLUTE_TERRAIN_ADAPTION="1"),
                         terrain_adapt.ABSOLUTE)
        self.assertEqual(self.mode(ADJUST_TO_TERRAIN_HEIGHT="1",
                                   VERTEX_COLORED_TERRAIN_ADAPTION="1"), terrain_adapt.WEIGHTED)


class StandOnGroundTests(unittest.TestCase):
    def test_only_the_adapted_piece_moves_down(self):
        doc = _document("", terrain_adapt.OBJECT)
        world = _placed((3.0, 0.343, 1.0))
        self.assertEqual(terrain_adapt.stand_on_ground(doc, [0], world, 0.343), (1, 0))
        wall, crates = doc["nodes"]
        self.assertEqual([p["material"] for p in doc["meshes"][wall["mesh"]]["primitives"]], [0])
        self.assertEqual([p["material"] for p in doc["meshes"][crates["mesh"]]["primitives"]], [1])
        self.assertEqual(wall["children"], [1])
        self.assertAlmostEqual(crates["translation"][1], -0.343)

    def test_the_shared_mesh_stays_whole_for_other_placements(self):
        doc = _document("", terrain_adapt.OBJECT)
        terrain_adapt.stand_on_ground(doc, [0], _placed((0, 1, 0)), 1.0)
        self.assertEqual(len(doc["meshes"][0]["primitives"]), 2)

    def test_the_drop_is_straight_down_when_turned_and_scaled(self):
        world = _placed((0, 1, 0), scale=2.0, quarter_turn=True)
        x, y, z = terrain_adapt.lowering(world, 1.0)
        moved = [world[k] * x + world[4 + k] * y + world[8 + k] * z for k in range(3)]
        for got, want in zip(moved, (0.0, -1.0, 0.0)):
            self.assertAlmostEqual(got, want)

    def test_what_it_cannot_lower_is_counted(self):
        skinned = _document(terrain_adapt.OBJECT, skin=True)
        self.assertEqual(terrain_adapt.stand_on_ground(skinned, [0], _placed((0, 1, 0)), 1.0), (0, 1))
        weighted = _document(terrain_adapt.WEIGHTED, terrain_adapt.ABSOLUTE)
        self.assertEqual(terrain_adapt.stand_on_ground(weighted, [0], _placed((0, 1, 0)), 1.0), (0, 2))

    def test_the_merge_takes_the_heights(self):
        self.assertIn("raises", package_glb.merge_glb_instances.__code__.co_varnames)


SHADERS = {
    "data/shaders/include/functions_pbr.fxh":
        "Texture2D cModelMetallicTex { name = \"Metallic\", define = METALLIC_TEX_ENABLED, };\n"
        "// Texture2D cModelGhostTex { define = GHOST_ENABLED, };\n",
    "data/shaders/fx/prop_plant.fx": "Texture2D cPropNormalTex\n{\n    define = NORMAL_MAP_ENABLED,\n};\n",
}


class DisabledMapTests(unittest.TestCase):
    def setUp(self):
        shader_sources.install(SHADERS.get, entries=list(SHADERS), game="1800")
        self.addCleanup(shader_sources.uninstall)

    def test_the_switches_come_from_the_shipped_declarations(self):
        self.assertEqual(shader_sources.texture_switches("1800"),
                         {"cmodelmetallictex": {"METALLIC_TEX_ENABLED"},
                          "cpropnormaltex": {"NORMAL_MAP_ENABLED"}})

    def test_a_switched_off_plant_normal_map_is_not_bound(self):
        self.assertTrue(prp_fields.texture_switched_off("cPropNormalTex", {"NORMAL_MAP_ENABLED": "0"}.get))
    def test_a_switched_off_map_is_not_bound(self):
        off = {"METALLIC_TEX_ENABLED": "0"}.get
        self.assertTrue(prp_fields.texture_switched_off("cModelMetallicTex", off))
        self.assertFalse(prp_fields.texture_switched_off("cModelNormalTex", off))

    def test_a_material_without_the_switch_keeps_its_map(self):
        self.assertFalse(prp_fields.texture_switched_off("cModelMetallicTex", {}.get))

    def test_cfg_materials_skip_it_too(self):
        def references(enabled):
            text = ("<Materials><Config><ConfigType>MATERIAL</ConfigType><Name>wood</Name>"
                    "<cModelDiffTex>data/a_diff.psd</cModelDiffTex>"
                    "<cModelMetallicTex>data/a_metal.psd</cModelMetallicTex>"
                    f"<METALLIC_TEX_ENABLED>{enabled}</METALLIC_TEX_ENABLED></Config></Materials>")
            return [name for record in cfg_text.material_records(text)
                    for name, _raw, _path in record["texture_references"]]
        self.assertEqual(references(1), ["cModelMetallicTex"])
        self.assertEqual(references(0), [])


class StudioLightTests(unittest.TestCase):
    def test_smoke_takes_the_studio_worlds_light(self):
        light = gl_viewer.GLMeshRenderer._effect_light
        night, city = (light(None, studio_light(name, StudioSettings(), None))
                       for name in ("night", "city"))
        self.assertLess(sum(night["ambient"]) * 4, sum(city["ambient"]))
        self.assertLess(sum(night["diffuse"]) * 3, sum(city["diffuse"]))
        dimmed = light(None, studio_light("city", StudioSettings(strength=0.5), None))
        self.assertAlmostEqual(dimmed["diffuse"][0], city["diffuse"][0] / 2)
        self.assertIsNone(light(None, None))


def _raised(y):
    return [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 2.0, y, 3.0, 1.0]


Terrain = terrain_adapt.Terrain
ADAPT = "<AdaptTerrainHeight>1</AdaptTerrainHeight>"
DEFORM = "<DeformToTerrainHeight>1</DeformToTerrainHeight>"


def _step(kind, y=0.0):
    return (f"<Config><ConfigType>{kind}</ConfigType><Position.x>0</Position.x>"
            f"<Position.y>{y}</Position.y><Position.z>0</Position.z></Config>")


def _entry(*steps, flags=""):
    return f"{flags}<Transformer>{''.join(steps)}</Transformer>"


class Anno1800GroundTests(unittest.TestCase):
    """Anno1800.exe: y = H + (y - y of the parent) (FILE 0x141ca0d00, PARTICLE
    0x141cb5920, CLOTH 0x141c90dc0, LIGHT 0x141ca1e40)."""

    def stand(self, block, owner="FILE", y=5.5, parent=5.0, height=0.0):
        return terrain_adapt.stand(block, owner, "1800", _raised(y), _raised(parent), 0.0,
                                   Terrain(height))

    def test_an_adapting_file_keeps_its_own_offset_on_the_ground(self):
        world, follows = self.stand(ADAPT, height=-1.0)
        self.assertTrue(follows)
        self.assertAlmostEqual(world[13], -0.5)
        self.assertEqual((world[12], world[14]), (2.0, 3.0))

    def test_the_flag_off_or_missing_keeps_the_parent_height(self):
        for block in ("<AdaptTerrainHeight>0</AdaptTerrainHeight>", ""):
            world, follows = self.stand(block)
            self.assertFalse(follows)
            self.assertEqual(world[13], 5.5)

    def test_a_prop_container_and_a_model_do_not_adapt(self):
        for owner in ("PROPCONTAINER", "MODEL"):
            self.assertFalse(self.stand(ADAPT, owner)[1])

    def test_the_117_deform_switch_means_nothing_here(self):
        self.assertFalse(self.stand(DEFORM, "MODEL")[1])

    def test_vertices_give_back_the_height_over_the_ground(self):
        above = terrain_adapt.height_above
        self.assertAlmostEqual(above("MODEL", "1800", _raised(0.5), 0.5, Terrain(-1.0), False), 1.5)
        self.assertAlmostEqual(above("CLOTH", "1800", _raised(0.5), 0.5, Terrain(-1.0), False), 1.0)
        self.assertAlmostEqual(above("CLOTH", "1800", _raised(-0.5), 0.5, Terrain(-1.0), True), 0.0)
        self.assertAlmostEqual(above("CLOTH", "1800", _raised(-0.5), -0.5, Terrain(), False), 0.0)

    def test_the_weight_is_the_missing_red(self):
        colours = [0, 9, 9, 9, 255, 9, 9, 9]
        self.assertEqual(terrain_adapt.vertex_weights(colours, terrain_adapt.WEIGHTED, "1800"),
                         [1.0, 0.0])

    def test_a_prop_with_the_flag_stands_by_its_own_height(self):
        """PRPF_ADAPT_TERRAIN_HEIGHT: bit 0 of a PROP's <Flags>."""
        def stand(flags, game="1800"):
            return terrain_adapt.stand_prop(f"<Flags>{flags}</Flags>", game, _raised(5.0), 0.25,
                                            Terrain(-1.0))
        for flags in (1, 17):
            world, follows = stand(flags)
            self.assertTrue(follows)
            self.assertAlmostEqual(world[13], -0.75)
        for flags in (0, 16):
            self.assertEqual(stand(flags), (_raised(5.0), False))
        self.assertFalse(stand(1, "117")[1])

    def test_the_uneven_ground_step_sets_the_height_where_it_stands(self):
        """UNEVENTERRAIN_TRANSFORM, runtime 0x141cca700: what ran before it is
        lost, what runs behind it adds."""
        def height(flags, game="1800"):
            ground = _step("UNEVENTERRAIN_TRANSFORM").replace("</Config>", f"{flags}</Config>")
            block = _entry(_step("ORIENTATION_TRANSFORM", 4.0), ground,
                           _step("ORIENTATION_TRANSFORM", 0.25))
            return package_glb.stood(_raised(5.0), block, "MODEL", None, Terrain(-1.0), game)[0][13]

        for flags in ("<Flags>1</Flags>", "<Flags>5</Flags>"):
            self.assertAlmostEqual(height(flags), -0.75)
        for flags in ("<Flags>0</Flags>", ""):
            self.assertAlmostEqual(height(flags), 9.25)
        self.assertAlmostEqual(height("<Flags>1</Flags>", "117"), 9.25)

    def test_on_a_slot_of_the_island_the_step_keeps_the_files_height(self):
        """The river under production_colony02_23 is in no file of it."""
        block = _entry(_step("ORIENTATION_TRANSFORM", -1.44), _step(
            "UNEVENTERRAIN_TRANSFORM").replace("</Config>", "<Flags>1</Flags></Config>"))

        def height(terrain):
            world, follows = package_glb.uneven_ground(
                _raised(0.0), block, None, package_glb.place(_raised(0.0), block), terrain)
            self.assertTrue(follows)        # it goes up and down with the picked ground
            return world[13]

        slot = Terrain(-0.5, slot=True)
        self.assertAlmostEqual(height(slot), -1.94)
        self.assertAlmostEqual(height(slot.below("", 0.0, False)), -1.94)
        self.assertAlmostEqual(height(slot.below("", 0.0, True)), -1.44)    # moved with its FILE
        self.assertAlmostEqual(height(Terrain(-0.5)), -0.5)


class Anno117GroundTests(unittest.TestCase):
    """Anno117.exe: y = H + own Y + the Y of every FILE above (0x1423240b0)."""

    def stand(self, block, owner, terrain=Terrain(-1.0), own_y=0.5):
        return terrain_adapt.stand(block, owner, "117", _raised(9.0), _raised(5.0), own_y, terrain)

    def test_an_adapting_entry_stands_on_the_ground_by_its_own_height(self):
        for owner in ("FILE", "MODEL", "PARTICLE", "CLOTH", "LIGHT"):
            world, follows = self.stand(ADAPT, owner)
            self.assertTrue(follows, owner)
            self.assertAlmostEqual(world[13], -0.5)

    def test_the_heights_of_the_files_above_add_up(self):
        inside = Terrain(-1.0).below("", 2.0, False).below("", 0.25, False)
        self.assertAlmostEqual(self.stand(ADAPT, "MODEL", inside)[0][13], 1.75)

    def test_deform_reaches_the_models_below_but_not_the_files(self):
        self.assertTrue(self.stand(DEFORM, "MODEL")[1])
        self.assertFalse(self.stand(DEFORM, "FILE")[1])
        inside = Terrain(-1.0).below(DEFORM, 0.0, False).below("", 0.0, False)
        self.assertTrue(self.stand("", "MODEL", inside)[1])
        self.assertFalse(self.stand("", "LIGHT", inside)[1])

    def test_a_model_that_follows_does_not_move_its_vertices_again(self):
        above = terrain_adapt.height_above
        self.assertEqual(above("MODEL", "117", _raised(3.0), 0.0, Terrain(-1.0), True), 0.0)
        self.assertAlmostEqual(above("MODEL", "117", _raised(3.0), 0.0, Terrain(-1.0), False), 4.0)

    def test_a_deformed_cloth_knows_only_its_own_height(self):
        inside = Terrain(-1.0).below(DEFORM, 0.25, False)
        world, follows = self.stand("", "CLOTH", inside, own_y=1.0)
        self.assertTrue(follows)
        self.assertAlmostEqual(world[13], 0.0)
        self.assertAlmostEqual(self.stand("", "CLOTH", inside, own_y=-1.0)[0][13], -1.0)

    def test_the_weight_is_the_missing_blue_and_a_pivot_follows_whole(self):
        colours = [0, 0, 255, 0, 0, 7, 255, 0, 255, 0, 0, 0]
        both = f"{terrain_adapt.WEIGHTED} {terrain_adapt.PIVOTS}"
        self.assertEqual(terrain_adapt.vertex_weights(colours, both, "117"), [0.0, 1.0, 1.0])
        self.assertEqual(terrain_adapt.vertex_weights(colours, terrain_adapt.PIVOTS, "117"), [1.0] * 3)

    def test_the_ground_reaches_a_foot_and_leaves_the_wall(self):
        points = [0.0, 0.0, 0.0, 0.0, 2.0, 0.0]
        moved = terrain_adapt.moved_points(points, [0, 0, 0, 0, 0, 0, 255, 0], _placed((0, 1, 0), 2.0),
                                           3.0, terrain_adapt.WEIGHTED, "117")
        self.assertEqual(moved, [0.0, -1.5, 0.0, 0.0, 2.0, 0.0])


class TerrainDecalTests(unittest.TestCase):
    def test_terrain_types_lie_on_the_ground(self):
        for kind, lies in (("Terrain", True), ("Terrain-Baked", True), ("Vehicle", False),
                           ("Projected", False)):
            self.assertEqual(package_glb.decal_on_terrain(f"<Type>{kind}</Type>"), lies, kind)


class GroundControlTests(unittest.TestCase):
    def test_the_slider_reaches_as_deep_as_the_foundation(self):
        model = type("Model", (), {"ground": {"height": 0.0, "depth": 1.4}})
        self.assertEqual(ground_control.reach_of(model), 1.4)
        model.ground = {"height": 0.0, "depth": 0.01}
        self.assertEqual(ground_control.reach_of(model), 0.0)
        self.assertEqual(ground_control.reach_of(object()), 0.0)

    def test_the_button_names_the_height(self):
        self.assertEqual([ground_control.label_of(value) for value in (0.0, -0.04, -1.25, 0.8)],
                         ["0.0", "0.0", "-1.2", "+0.8"])


if __name__ == "__main__":
    unittest.main()
