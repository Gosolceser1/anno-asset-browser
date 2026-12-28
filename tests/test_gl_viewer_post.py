import io
import json
import math
import os
import re
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import gl_viewer
import material_colour
import owner_colour
from mesh_viewer import GlbModel

IDENTITY = [1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0]


def _uniform_names(source):
    return set(re.findall(
        r"^\s*uniform\s+[A-Za-z0-9_]+\s+([A-Za-z0-9_]+)", source, re.M))


def _close(a, b, tolerance=1e-6):
    return all(abs(x - y) <= tolerance for x, y in zip(a, b))


class MatrixInverseTests(unittest.TestCase):
    def test_perspective_inverse_round_trips(self):
        proj = gl_viewer._perspective(math.radians(45.0), 1.6, 0.1, 500.0)
        inverse = gl_viewer._mat_inv(proj)
        self.assertIsNotNone(inverse)
        self.assertTrue(_close(gl_viewer._mat_mul(proj, inverse), IDENTITY, 1e-5))

    def test_orthographic_inverse_round_trips(self):
        proj = gl_viewer._ortho(-2, 3, -1, 4, 0.1, 50.0)
        inverse = gl_viewer._mat_inv(proj)
        self.assertTrue(_close(gl_viewer._mat_mul(inverse, proj), IDENTITY, 1e-6))

    def test_transformed_view_inverse_round_trips(self):
        view = gl_viewer._mat_mul(
            gl_viewer._translate(3.0, -2.0, 7.0),
            gl_viewer._mat_mul(gl_viewer._rot_x(0.4), gl_viewer._rot_y(-1.1)))
        inverse = gl_viewer._mat_inv(view)
        self.assertTrue(_close(gl_viewer._mat_mul(view, inverse), IDENTITY, 1e-6))

    def test_singular_matrix_has_no_inverse(self):
        singular = [0.0] * 16
        self.assertIsNone(gl_viewer._mat_inv(singular))


class ShaderUniformCoverageTests(unittest.TestCase):
    def test_every_scene_uniform_is_uploaded(self):
        declared = (_uniform_names(gl_viewer._VERTEX_SHADER)
                    | _uniform_names(gl_viewer._FRAGMENT_SHADER))
        self.assertEqual(declared, set(gl_viewer._MAIN_UNIFORMS))

    def test_the_shadow_pass_knows_all_it_is_given(self):
        """A name missing here stopped the graphics view of every still object."""
        declared = (_uniform_names(gl_viewer._SHADOW_VERTEX_SHADER)
                    | _uniform_names(gl_viewer._SHADOW_FRAGMENT_SHADER))
        wind = gl_viewer.plant_wind_1800
        unused = {"u_dither"} | set(wind.UNIFORMS) - set(wind.SHADOW_UNIFORMS)
        self.assertLessEqual(declared - unused, set(gl_viewer._SHADOW_UNIFORMS))
        self.assertIn(gl_viewer.model_places.UNIFORM, gl_viewer._SHADOW_UNIFORMS)

    def test_every_post_uniform_is_uploaded(self):
        declared = (_uniform_names(gl_viewer._POST_VERTEX_SHADER)
                    | _uniform_names(gl_viewer._POST_FRAGMENT_SHADER))
        self.assertEqual(declared, set(gl_viewer._POST_UNIFORMS))

    def test_shaders_declare_no_duplicate_uniforms(self):
        source = gl_viewer._FRAGMENT_SHADER
        names = re.findall(r"^\s*uniform\s+[A-Za-z0-9_]+\s+([A-Za-z0-9_]+)", source, re.M)
        self.assertEqual(len(names), len(set(names)))

    def test_normal_map_uses_reconstructed_z_and_gloss_alpha(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("sqrt(max(0.0, 1.0 - dot(xy, xy)))", source)
        self.assertIn("gloss = ntex.a", source)
        self.assertIn("tangent_frame(geometric, v_world, v_uv)", source)
        # Mikkelsen surface-gradient tangent frame (model_common.fxh TangentMatrix)
        self.assertIn("float det = dot(dSTdx, vec2(dSTdy.y, -dSTdy.x));", source)
        self.assertIn("vec3 vB = signDet * cross(nrmBaseNormal, vT);", source)

    def test_metallic_map_reads_anno_red_and_ao_alpha(self):
        # functions_pbr.fxh InitPbr (1800 and 117): metallic = metallicSample.r,
        # aoFactor = metallicSample.a.
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("metallic = clamp(u_metallic * mr.r, 0.0, 1.0)", source)
        self.assertIn("texture_ao = mix(1.0, mr.a, u_ao_strength)", source)
        self.assertIn("metallic = clamp(u_metallic * mr.b, 0.0, 1.0)", source)
        self.assertIn("roughness = clamp((1.0 - gloss) * mr.g, 0.01, 1.0)", source)
        self.assertIn("roughness = max(roughness, 0.01);", source)

    def test_glow_dims_base_and_uses_raw_diffuse_and_brightness(self):
        # model_common.fxh:466/520 + functions_lighting_base.fxh:178/283
        import inspect
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("uniform float u_glow_brightness;", source)
        self.assertIn("vec3 glow_color = raw_diffuse;", source)
        self.assertIn("vec3 glow_base = albedo;", source)
        self.assertIn("albedo *= (1.0 - glow_amount);", source)
        # 117 deferred stores Albedo as glow colour; 1800 multiplies raw diffuse
        # by the linear cEmissiveColor; both add rgb x factor x cGlowBrightness.
        self.assertIn("vec3 glow_rgb = u_anno_mode == 1 ? glow_base : glow_color;", source)
        self.assertIn("glow_rgb *= u_emissive;", source)
        self.assertIn("linear_lit += glow_rgb * glow_factor * u_glow_brightness;", source)
        # Night glow pass (ApplyNightGlow): BC7 fix, 117 UserData mask/31,
        # (mask - day^2) x 4 threshold, orange tint below day 0.9.
        for text in (
                "uniform int u_has_night_glow;",
                "uniform sampler2D u_night_glow_map;",
                "uniform float u_night_glow_brightness;",
                "float progress = u_day_ratio * u_day_ratio;",
                "night_glow = clamp((night_glow - progress) * 4.0, 0.0, 1.0);",
                "night_glow = floor(clamp(night_glow, 0.0, 1.0) * 31.0) / 31.0;",
                "vec3 night_color = grey * vec3(0.9, 0.3, 0.0);",
                "glow_factor += night_glow * u_night_glow_brightness;"):
            self.assertIn(text, source)
        render_source = inspect.getsource(gl_viewer.GLMeshRenderer.render)
        self.assertIn('self.loc["u_glow_brightness"]', render_source)
        self.assertIn('self.loc["u_night_glow_brightness"]', render_source)
        self.assertIn('self.loc["u_day_ratio"]', render_source)

    def test_emissive_uses_raw_cfg_colour_but_respects_disable_sequences(self):
        base = {"emissiveFactor": [1.0, 1.0, 1.0],
                "extras": {"annoRda": {"emissive": [2.0, 2.0, 2.0]}}}
        # cEmissiveColor is gamma in the CFG; the engine converts it to linear
        # (default 2 -> GammaToLinear(2.0) = 2^2.2).
        with mock.patch.object(material_colour.game_lighting, "gamma_value", return_value=2.2):
            surface = GlbModel._material_surfaces({"materials": [base]}, {})[0]
        self.assertAlmostEqual(surface["emissive"][0], 2.0 ** 2.2, 5)
        disabled = {"emissiveFactor": [0.0, 0.0, 0.0],
                    "extras": {"annoRda": {"emissive": [2.0, 2.0, 2.0]}}}
        surface = GlbModel._material_surfaces({"materials": [disabled]}, {})[0]
        self.assertEqual(surface["emissive"], (0.0, 0.0, 0.0))

    def test_geometry_curvature_caps_gloss(self):
        # model_common.fxh:536-538 + functions.fxh:768 GetMaxGeometryGloss
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("gloss = min(gloss, 1.0 - pow(bend, u_geo_gloss_power));",
                      source)
        self.assertNotIn("saturate(", source)

    def test_separate_ao_map_multiplies_at_full_strength(self):
        # functions_pbr.fxh InitPbr (SEPARATE_AO_TEXTURE):
        # aoFactor *= separateAOSample.r -- no 0.7 guess factor.
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("texture_ao *= texture(u_ao_map, v_uv).r;", source)
        self.assertNotIn("mix(1.0, texture(u_ao_map, v_uv).r, 0.7)", source)

    def test_shadow_radius_zero_disables_sampling(self):
        self.assertIn("if (radius_texels <= 0.0 || ", gl_viewer._FRAGMENT_SHADER)

    def test_game_shadows_use_the_engine_filter_radius_and_samples(self):
        # Values live in the shipped defines.fxh and are read through the
        # archive reader, not typed into gl_viewer.
        import inspect
        self.assertFalse(hasattr(gl_viewer, "ENGINE_SHADOW_RADIUS"))
        self.assertFalse(hasattr(gl_viewer, "ENGINE_SHADOW_SAMPLES"))
        import shader_defines
        defines = shader_defines.ShaderDefines.from_text(
            "#define BRDF_SHADOW_RADIUS\t1.5\n#define BRDF_SHADOW_SAMPLES\t6\n")
        self.assertEqual(defines.number("BRDF_SHADOW_RADIUS"), 1.5)
        self.assertEqual(defines.integer("BRDF_SHADOW_SAMPLES"), 6)
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("uniform int u_shadow_samples;", source)
        self.assertIn("clamp(u_shadow_samples, 1, 12)", source)
        render_source = inspect.getsource(gl_viewer.GLMeshRenderer.render)
        self.assertIn('"BRDF_SHADOW_RADIUS"', render_source)
        self.assertIn('"BRDF_SHADOW_SAMPLES"', render_source)
        self.assertIn("self._shader_defines(viewer)", render_source)
        self.assertIn("self._sun_look.bind(gl, self.loc, 1, shadow_radius, shadow_samples, rows)",
                      render_source)

    def test_a_studio_world_lights_with_its_full_sky_and_shadowed_sun(self):
        source = gl_viewer._FRAGMENT_SHADER
        studio = source.split("// A Blender studio world", 1)[1].split("cGlowBrightness", 1)[0]
        self.assertIn("shadow_pcf(v_world, u_shadow_radius)", studio)
        self.assertIn("max(world_irradiance(wn), vec3(0.0)) * texture_ao;", studio)
        self.assertIn("base_diffuse * (sky + u_sun_col * (ndl * shadow))", studio)

    def test_post_shader_computes_coc_and_ssao(self):
        source = gl_viewer._POST_FRAGMENT_SHADER
        self.assertIn("circle_of_confusion", source)
        self.assertIn("ambient_occlusion", source)
        self.assertIn("u_inv_proj * ndc", source)

    def test_skinned_shader_declares_bones_and_vertex_skin_attributes(self):
        source = gl_viewer._SKINNED_VERTEX_SHADER
        # The palette is a float texture, not a mat4[] uniform: a 250-joint
        # ship hull overflowed the uniform budget (mat4[240]) and lost its
        # animation. Portraits reach 189 joints, hulls 250.
        self.assertIn("uniform sampler2D u_bone_tex;", source)
        self.assertIn("slot >= u_bone_count", source)
        self.assertIn("texelFetch(u_bone_tex", source)
        self.assertGreaterEqual(gl_viewer.BONE_TEXTURE_LIMIT, 250)
        self.assertIn("a_normal", source)
        self.assertIn("layout(location = 2) in vec4 a_joints;", source)
        self.assertIn("layout(location = 3) in vec4 a_weights;", source)
        self.assertIn("skinned / total", source)

    def test_skin_uniforms_cover_the_skinned_program(self):
        declared = (_uniform_names(gl_viewer._SKINNED_VERTEX_SHADER)
                    | _uniform_names(gl_viewer._FRAGMENT_SHADER))
        self.assertEqual(declared, set(gl_viewer._SKIN_UNIFORMS))
        self.assertEqual(set(gl_viewer._SKIN_UNIFORMS),
                         set(gl_viewer._MAIN_UNIFORMS) | {"u_bone_tex", "u_bone_count"})


class SkinRigTests(unittest.TestCase):
    @staticmethod
    def _rig():
        from rdm_skin import IDENTITY, SkinRig, trs_matrix

        return SkinRig(
            names=["root", "child"],
            parents=[-1, 0],
            rest=[list(IDENTITY), trs_matrix((1.0, 0.0, 0.0))],
            inverse_bind=[list(IDENTITY), trs_matrix((-1.0, 0.0, 0.0))])

    def test_quaternion_rotation_is_orthonormal(self):
        import math

        from rdm_skin import quat_to_matrix

        half = math.sqrt(0.5)
        matrix = quat_to_matrix((0.0, 0.0, half, half))   # 90 deg about Z
        self.assertAlmostEqual(matrix[0], 0.0, places=6)
        self.assertAlmostEqual(matrix[1], 1.0, places=6)
        self.assertAlmostEqual(matrix[4], -1.0, places=6)
        self.assertAlmostEqual(matrix[5], 0.0, places=6)

    def test_sample_moves_a_tracked_child_and_keeps_the_root(self):
        from rdm_animation import AnimationTrack, RdmAnimation
        from rdm_skin import IDENTITY

        half = 0.7071067811865476
        track = AnimationTrack("child")
        for time in (0.0, 1.0):
            track.times.append(time)
            track.rotations.append((0.0, 0.0, half, half))
            track.translations.append((1.0, 0.0, 0.0))
        clip = RdmAnimation(1.0, 15, [track], record_name="child")
        matrices = self._rig().sample(clip, 0.5)
        self.assertTrue(_close(matrices[0], IDENTITY, 1e-6))
        self.assertFalse(_close(matrices[1], IDENTITY, 1e-3))
        # 90 deg about Z about the parent origin: the child's bind point
        # (1, 0, 0) stays put, the frame turns.
        self.assertAlmostEqual(matrices[1][0], 0.0, places=4)
        self.assertAlmostEqual(matrices[1][12], 1.0, places=4)

    def test_without_a_clip_the_rig_keeps_its_bind_pose(self):
        from rdm_skin import IDENTITY

        for matrix in self._rig().sample(None, 0.0):
            self.assertTrue(_close(matrix, IDENTITY, 1e-6))

    def test_a_clip_without_tracks_leaves_the_bind_pose(self):
        # 0x1423a8ac0 builds no track for a clip that names no joint.
        from rdm_animation import RdmAnimation

        rig = self._rig()
        self.assertEqual(rig.sample(RdmAnimation(0.0, 15, []), 0.0), rig.sample(None, 0.0))

    def test_rig_without_gltf_skin_is_none(self):
        from rdm_skin import SkinRig

        self.assertIsNone(SkinRig.from_gltf({"nodes": []}, lambda index: []))

    def test_given_parents_build_the_same_rig(self):
        from rdm_skin import SkinRig, parents_of

        nodes = [{"name": "armature", "translation": [1.0, 2.0, 3.0], "children": [1]},
                 {"name": "hip", "children": [2]}, {"name": "knee"}]
        doc = {"nodes": nodes, "skins": [{"joints": [1, 2]}]}
        self.assertEqual(parents_of(nodes), {1: 0, 2: 1})
        alone = SkinRig.from_gltf(doc, lambda index: None)
        given = SkinRig.from_gltf(doc, lambda index: None, parents_of(nodes))
        self.assertEqual(given.parents, [-1, 0])
        self.assertEqual((given.parents, given.rest, given.root_prefix),
                         (alone.parents, alone.rest, alone.root_prefix))


def _png_bytes(image):
    stream = io.BytesIO()
    image.save(stream, format="PNG")
    return stream.getvalue()


def _write_map_glb(folder, normal_image, metal_image, prp_settings=None,
                   metallic_factor=1.0, dye_mask_image=None, foreign=False):
    """A minimal GLB with a textured triangle, a normal map and a metal map."""
    normal_png = _png_bytes(normal_image)
    metal_png = _png_bytes(metal_image)
    positions = struct.pack("<9f", 0, 0, 0, 1, 0, 0, 0, 1, 0)
    uvs = struct.pack("<6f", 0, 0, 1, 0, 0, 1)
    offset = 0
    buffer_views = []
    blob = b""

    def add(data, target=None):
        nonlocal offset, blob
        view = {"buffer": 0, "byteOffset": offset, "byteLength": len(data)}
        if target:
            view["target"] = target
        buffer_views.append(view)
        blob += data + b"\0" * ((-len(data)) % 4)
        offset = len(blob)
        return len(buffer_views) - 1

    position_view = add(positions, 34962)
    uv_view = add(uvs, 34962)
    normal_view = add(normal_png)
    metal_view = add(metal_png)
    images = [{"bufferView": normal_view},
              {"bufferView": metal_view},
              {"bufferView": normal_view}]
    textures = [{"source": 0}, {"source": 1}, {"source": 2}]
    extras = {"prpSettings": prp_settings or {}}
    if dye_mask_image is not None:
        dye_view = add(_png_bytes(dye_mask_image))
        images.append({"bufferView": dye_view})
        textures.append({"source": len(images) - 1})
        extras["dyeMaskTexture"] = len(textures) - 1
    document = {
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0}],
        "meshes": [{"primitives": [{
            "attributes": {"POSITION": 0, "TEXCOORD_0": 1},
            "material": 0,
        }]}],
        "materials": [{
            "name": "anno_prop_simplepbr",
            "pbrMetallicRoughness": {
                "baseColorTexture": {"index": 0},
                "metallicRoughnessTexture": {"index": 1},
                "metallicFactor": metallic_factor,
                "roughnessFactor": 1.0,
            },
            "normalTexture": {"index": 2},
            "extras": {} if foreign else {"annoRda": extras},
        }],
        "textures": textures,
        "images": images,
        "accessors": [
            {"bufferView": position_view, "componentType": 5126, "count": 3,
             "type": "VEC3"},
            {"bufferView": uv_view, "componentType": 5126, "count": 3,
             "type": "VEC2"},
        ],
        "bufferViews": buffer_views,
        "buffers": [{"byteLength": len(blob)}],
    }
    json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
    json_chunk += b" " * ((-len(json_chunk)) % 4)
    total = 12 + 8 + len(json_chunk) + 8 + len(blob)
    path = Path(folder) / "maps.glb"
    path.write_bytes(
        struct.pack("<III", 0x46546C67, 2, total)
        + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk
        + struct.pack("<II", len(blob), 0x004E4942) + blob)
    return path


def _normal_image(size=8):
    """Anno normal map: X/Y in RG, a black B channel, gloss in alpha."""
    image = Image.new("RGBA", (size, size))
    pixels = image.load()
    for y in range(size):
        for x in range(size):
            pixels[x, y] = (100 + x * 6, 100 + y * 6, 0, 40 + x * 20)
    return image


def _metal_image(size=8):
    """Anno metalness atlas: greyscale luma, ambient occlusion in alpha."""
    image = Image.new("RGBA", (size, size))
    pixels = image.load()
    for y in range(size):
        for x in range(size):
            value = 20 + x * 25
            pixels[x, y] = (value, value, value, 120 + y * 12)
    return image


def _dye_image(size=8):
    """Dye mask: the red channel is how far the albedo takes the dye colour."""
    image = Image.new("RGBA", (size, size))
    pixels = image.load()
    for y in range(size):
        for x in range(size):
            pixels[x, y] = (x * 32, 0, 0, 255)
    return image


class MaterialSurfaceTests(unittest.TestCase):
    def test_normal_and_metal_maps_become_renderer_inputs(self):
        with tempfile.TemporaryDirectory() as folder:
            path = _write_map_glb(
                folder, _normal_image(), _metal_image(),
                prp_settings={"cMetallic": "0.400000",
                              "cGlossinessFactor": "0.500000"})
            model = GlbModel(str(path))

        self.assertEqual(len(model.material_maps["normal"]), 1)
        self.assertEqual(len(model.material_maps["metallic_roughness"]), 1)
        surface = model.material_surfaces[0]
        self.assertEqual(surface["has_normal"], 1)
        self.assertEqual(surface["normal_alpha_gloss"], 1)
        self.assertEqual(surface["has_mr"], 1)
        self.assertEqual(surface["mr_packed"], 0)
        self.assertAlmostEqual(surface["metallic"], 0.4)
        self.assertAlmostEqual(surface["gloss_factor"], 0.5)
        # Engine InitPbr keeps full metal-alpha AO (Moderate_01.xml AOIntensity 1.0).
        self.assertAlmostEqual(surface["ao_strength"], 1.0)

    def test_flat_black_normal_map_is_ignored(self):
        flat = Image.new("RGBA", (8, 8), (0, 0, 0, 255))
        with tempfile.TemporaryDirectory() as folder:
            path = _write_map_glb(folder, flat, _metal_image())
            model = GlbModel(str(path))
        self.assertEqual(model.material_surfaces[0]["has_normal"], 0)

    def test_neutral_normal_map_still_carries_gloss(self):
        # model_common.fxh: psBase.Gloss += normalSample.a even when XY is
        # neutral (128,128); only a black map is invalid.
        neutral = Image.new("RGBA", (8, 8), (128, 128, 0, 160))
        surface = GlbModel._material_surfaces(
            {"materials": [{"extras": {"annoRda": {"prpSettings": {}}}}]},
            {"normal": {0: neutral}})[0]
        self.assertEqual(surface["has_normal"], 1)
        self.assertEqual(surface["normal_alpha_gloss"], 1)

    def test_blender_project_glb_keeps_anno_map_interpretation(self):
        # Blender's project GLB export keeps anno_material_source_xml but not
        # extras.annoRda; its normal/metallic maps are still the raw Anno maps.
        neutral = Image.new("RGBA", (8, 8), (128, 128, 0, 160))
        tinted_metal = Image.new("RGBA", (8, 8), (40, 90, 200, 255))
        document = {"materials": [{"extras": {
            "anno_material_source_xml": "<Config><ShaderID>8</ShaderID></Config>",
            "anno_material_shader_id": "AnnoDefaultShader"}}]}
        surface = GlbModel._material_surfaces(
            document, {"normal": {0: neutral},
                       "metallic_roughness": {0: tinted_metal}})[0]
        self.assertEqual(surface["normal_alpha_gloss"], 1)
        self.assertEqual(surface["mr_packed"], 0)
        self.assertEqual(surface["ao_strength"], 1.0)

    def test_constant_metal_alpha_ao_is_not_dropped(self):
        constant = Image.new("RGBA", (8, 8), (40, 40, 40, 160))
        surface = GlbModel._material_surfaces(
            {"materials": [{"extras": {"annoRda": {"prpSettings": {}}}}]},
            {"metallic_roughness": {0: constant}})[0]
        self.assertEqual(surface["ao_strength"], 1.0)

    def test_disable_gloss_factor_shaders_ignore_cfg_factor(self):
        # 1800 model_pbr.fx/prop_simple_pbr.fx define DISABLE_GLOSS_FACTOR and
        # 117 model_pbr.fxh never reads cGlossinessFactor.
        shipped_fixtures.install_sources(self)
        for fx in ("model_pbr.fx", "prop_simple_pbr.fx"):
            document = {"materials": [{"extras": {"annoRda": {
                "shaderFx": fx, "prpSettings": {"cGlossinessFactor": "0.5"}}}}]}
            self.assertEqual(
                GlbModel._material_surfaces(document, {})[0]["gloss_factor"], 1.0)
        cloth = {"materials": [{"extras": {"annoRda": {
            "shaderFx": "cloth.fx", "prpSettings": {"cGlossinessFactor": "0.5"}}}}]}
        self.assertEqual(
            GlbModel._material_surfaces(cloth, {})[0]["gloss_factor"], 0.5)

    def test_disable_plant_glossiness_zeroes_the_factor(self):
        with tempfile.TemporaryDirectory() as folder:
            path = _write_map_glb(
                folder, _normal_image(), _metal_image(),
                prp_settings={"DISABLE_PLANT_GLOSSINESS": "1"})
            model = GlbModel(str(path))
        self.assertEqual(model.material_surfaces[0]["gloss_factor"], 0.0)

    def test_cfg_cloth_gloss_factor_reaches_the_viewer(self):
        # cloth.fx reads cGlossinessFactor; CFG material records now carry it
        # (glossFactor) and cloth gets base gloss 1.0 so both paths match:
        # :644 gloss = normalMap.a * cGlossinessFactor, :659 gloss = cGlossinessFactor.
        import cfg_text
        cfg = ("<Config><Models><Config><ConfigType>MODEL</ConfigType>"
               "<FileName>data/x/rdm/cloth.rdm</FileName>"
               "<Materials><Config><ConfigType>MATERIAL</ConfigType>"
               "<Name>cloth</Name><ShaderID>0</ShaderID>"
               "<GLOW_ENABLED>0</GLOW_ENABLED>"
               "<cGlossinessFactor>0.438000</cGlossinessFactor>"
               "</Config></Materials></Config></Models></Config>")
        records = cfg_text.material_records(cfg, "data/x/rdm/cloth.rdm")
        self.assertEqual(records[0]["gloss_factor"], "0.438000")
        document = {"materials": [{"extras": {"annoRda": {
            "shaderFx": "cloth.fx", "glossFactor": records[0]["gloss_factor"]}}}]}
        surface = GlbModel._material_surfaces(document, {})[0]
        self.assertAlmostEqual(surface["gloss_factor"], 0.438)
        self.assertAlmostEqual(surface["gloss"], 1.0)
        normal = _normal_image()
        surface = GlbModel._material_surfaces(document, {"normal": {0: normal}})[0]
        self.assertEqual(surface["normal_alpha_gloss"], 1)
        self.assertAlmostEqual(surface["gloss_factor"], 0.438)

    def test_packed_metal_roughness_map_is_detected(self):
        packed = Image.new("RGBA", (8, 8))
        pixels = packed.load()
        for y in range(8):
            for x in range(8):
                pixels[x, y] = (x * 30, 60 + x * 20, 200 - y * 20, 255)
        with tempfile.TemporaryDirectory() as folder:
            path = _write_map_glb(folder, _normal_image(), packed)
            model = GlbModel(str(path))
        surface = model.material_surfaces[0]
        self.assertEqual(surface["has_mr"], 1)
        # An Anno material reads its metal map as luma, as the game does.
        self.assertEqual(surface["mr_packed"], 0)

    def test_packed_metal_roughness_map_of_a_foreign_gltf(self):
        packed = Image.new("RGBA", (8, 8))
        pixels = packed.load()
        for y in range(8):
            for x in range(8):
                pixels[x, y] = (x * 30, 60 + x * 20, 200 - y * 20, 255)
        with tempfile.TemporaryDirectory() as folder:
            path = _write_map_glb(folder, _normal_image(), packed, foreign=True)
            model = GlbModel(str(path))
        surface = model.material_surfaces[0]
        self.assertEqual(surface["mr_packed"], 1)
        self.assertEqual(surface["ao_strength"], 0.0)

    def test_map_without_prp_metal_flag_is_a_dielectric(self):
        with tempfile.TemporaryDirectory() as folder:
            path = _write_map_glb(folder, _normal_image(), _metal_image(),
                                  metallic_factor=1.0)
            model = GlbModel(str(path))
        surface = model.material_surfaces[0]
        # A metal map means "the map decides"; without one the spec default 1.0
        # is not trusted.
        self.assertAlmostEqual(surface["metallic"], 1.0)

    def test_material_without_maps_stays_dielectric(self):
        document = {
            "materials": [{"pbrMetallicRoughness": {"metallicFactor": 1.0}}],
        }
        surfaces = GlbModel._material_surfaces(document, {})
        self.assertEqual(surfaces[0]["metallic"], 0.0)
        self.assertEqual(surfaces[0]["has_normal"], 0)
        self.assertEqual(surfaces[0]["has_mr"], 0)


class DyeMaskTests(unittest.TestCase):
    """DYE_MASK_ENABLED: red channel blends the albedo toward the owner colour."""

    def test_dye_mask_texture_becomes_a_renderer_input(self):
        with tempfile.TemporaryDirectory() as folder:
            path = _write_map_glb(folder, _normal_image(), _metal_image(),
                                  dye_mask_image=_dye_image())
            with mock.patch.object(owner_colour, "colour", return_value=(0.1, 0.2, 0.3)):
                model = GlbModel(str(path))
        self.assertEqual(len(model.material_maps["dye"]), 1)
        surface = model.material_surfaces[0]
        self.assertEqual(surface["has_dye"], 1)
        # No owner/island state in a standalone preview: player 1's colour.
        self.assertEqual(surface["dye"], (0.1, 0.2, 0.3))

    def test_material_without_a_dye_mask_is_not_dyed(self):
        with tempfile.TemporaryDirectory() as folder:
            path = _write_map_glb(folder, _normal_image(), _metal_image())
            model = GlbModel(str(path))
        self.assertEqual(model.material_surfaces[0]["has_dye"], 0)
        self.assertEqual(model.material_maps["dye"], {})

    def test_shader_blends_by_the_masks_red_channel(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("texture(u_dye_map, uv).r", source)
        self.assertIn("mix(vec3(1.0), u_dye, dye_mask)", source)


class SpecularColorTests(unittest.TestCase):
    """The dielectric reflectance is the shaders' fixed colour, never cSpecularColor."""

    def test_a_materials_specular_colour_changes_nothing(self):
        def surface(extra):
            return GlbModel._material_surfaces({"materials": [{
                "pbrMetallicRoughness": {}, "extras": {"annoRda": extra}}]}, {})[0]
        self.assertEqual(surface({"specularColor": [11.9, 11.9, 11.9]}), surface({}))

    def test_shader_uses_the_fixed_dielectric_colour(self):
        self.assertIn("mix(vec3(0.04), albedo, metallic)", gl_viewer._FRAGMENT_SHADER)
        self.assertNotIn("u_specular;", gl_viewer._FRAGMENT_SHADER)


def _write_skin_split_glb(folder):
    """A triangle whose dominant weight sits in the *second* influence set."""
    positions = struct.pack("<9f", 0, 0, 0, 1, 0, 0, 0, 1, 0)
    joints0 = struct.pack("<12B", 5, 0, 0, 0, 5, 0, 0, 0, 5, 0, 0, 0)
    weights0 = struct.pack("<12f", 0.1, 0, 0, 0, 0.1, 0, 0, 0, 0.1, 0, 0, 0)
    joints1 = struct.pack("<12B", 7, 0, 0, 0, 7, 0, 0, 0, 7, 0, 0, 0)
    weights1 = struct.pack("<12f", 0.9, 0, 0, 0, 0.9, 0, 0, 0, 0.9, 0, 0, 0)
    blob = b""
    views = []

    def add(data, target=None):
        nonlocal blob
        start = len(blob)
        blob += data + b"\0" * ((-len(data)) % 4)
        view = {"buffer": 0, "byteOffset": start, "byteLength": len(data)}
        if target:
            view["target"] = target
        views.append(view)
        return len(views) - 1

    position_view = add(positions, 34962)
    joints0_view = add(joints0, 34962)
    weights0_view = add(weights0, 34962)
    joints1_view = add(joints1, 34962)
    weights1_view = add(weights1, 34962)
    identity = struct.pack("<16f", 1, 0, 0, 0, 0, 1, 0, 0,
                           0, 0, 1, 0, 0, 0, 0, 1)
    identity_view = add(identity)
    document = {
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0}],
        "meshes": [{"primitives": [{
            "attributes": {"POSITION": 0, "JOINTS_0": 1, "WEIGHTS_0": 2,
                           "JOINTS_1": 3, "WEIGHTS_1": 4},
            "material": 0,
        }]}],
        "materials": [{"pbrMetallicRoughness": {}}],
        "skins": [{"joints": [0], "inverseBindMatrices": 5}],
        "accessors": [
            {"bufferView": position_view, "componentType": 5126, "count": 3,
             "type": "VEC3"},
            {"bufferView": joints0_view, "componentType": 5121, "count": 3,
             "type": "VEC4"},
            {"bufferView": weights0_view, "componentType": 5126, "count": 3,
             "type": "VEC4"},
            {"bufferView": joints1_view, "componentType": 5121, "count": 3,
             "type": "VEC4"},
            {"bufferView": weights1_view, "componentType": 5126, "count": 3,
             "type": "VEC4"},
            {"bufferView": identity_view, "componentType": 5126, "count": 1,
             "type": "MAT4"},
        ],
        "bufferViews": views,
        "buffers": [{"byteLength": len(blob)}],
    }
    json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
    json_chunk += b" " * ((-len(json_chunk)) % 4)
    total = 12 + 8 + len(json_chunk) + 8 + len(blob)
    path = Path(folder) / "split_weights.glb"
    path.write_bytes(
        struct.pack("<III", 0x46546C67, 2, total)
        + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk
        + struct.pack("<II", len(blob), 0x004E4942) + blob)
    return path


class SkinInfluenceMergeTests(unittest.TestCase):
    def test_second_weight_set_keeps_its_dominant_influence(self):
        with tempfile.TemporaryDirectory() as folder:
            model = GlbModel(str(_write_skin_split_glb(folder)))
        self.assertGreaterEqual(len(model.vertex_skin), 1)
        joints, weights = model.vertex_skin[0]
        self.assertEqual(joints[0], 7)
        self.assertAlmostEqual(weights[0], 0.9, places=5)
        self.assertAlmostEqual(sum(weights), 1.0, places=5)


if __name__ == "__main__":
    unittest.main()
