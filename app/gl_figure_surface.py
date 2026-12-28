"""What the surface of a figures.Figure is made of, and how the scene's light falls on it.

Metal, polish, fine relief, dirt in the corners and dyed cloth come from the maps of the model's
own material, by the formulas of the games' shaders that gl_viewer draws the building with:
functions_pbr.fxh InitPbr, functions_pbr_lighting.fxh GetAnalyticalLighting and the reflection of
the sky, each game's own. Left out: lamps, the shade of the building's probes and of the clouds,
the shade between things in the picture, and glowing parts.
"""
from __future__ import annotations

import ctypes
from typing import NamedTuple

GL_TEXTURE0, GL_TEXTURE_2D, GL_TEXTURE_CUBE_MAP = 0x84C0, 0x0DE1, 0x8513
# Past those of the scene's materials and of gl_dust_shade.
UNITS = {"normal": 49, "metallic_roughness": 50, "dye": 51}
SKY_UNIT, MIRROR_UNIT, BRDF_UNIT = 52, 53, 54
MAPS = {"normal": "u_normal_map", "metallic_roughness": "u_metal_map", "dye": "u_dye_map"}
OF_MATERIAL = ("u_has", "u_metal", "u_polish", "u_dye", "u_dye2", *MAPS.values())
OF_SCENE = ("u_game", "u_eye", "u_ambient", "u_shares", "u_cubes", "u_env", "u_sky_cube",
            "u_mirror_cube", "u_brdf", "u_gloss_power")
UNIFORMS = (*OF_MATERIAL, *OF_SCENE)

# The functions named engine_... , tangent_frame and env_brdf are those of gl_viewer.
GLSL = """
const float M_PI = 3.14159265358979;
uniform vec4 u_has;         // a normal map, gloss in it, a metal map (2: glTF), 1 or 2 dyes
uniform vec4 u_metal;       // metal, how much its map's dirt counts, reflects the sky, fades it
uniform vec2 u_polish;      // gloss without a map, and what gloss is multiplied by
uniform vec3 u_dye, u_dye2;
uniform sampler2D u_normal_map, u_metal_map, u_dye_map;
uniform int u_game;         // 0 a studio world, 1 Anno 117, 2 Anno 1800
uniform vec3 u_eye, u_ambient;
uniform vec3 u_shares;      // SunAO, SpecOcclusionIntensity, AOIntensity
uniform vec4 u_cubes;       // there is: the sky's light, its mirror picture, the table; mip levels
uniform vec3 u_env[3];
uniform samplerCube u_sky_cube, u_mirror_cube;
uniform sampler2D u_brdf;
uniform float u_gloss_power;

float engine_d_ggx(float ndh, float roughness) {
    roughness = max(0.01, roughness);
    float alpha = roughness * roughness;
    float tmp = alpha / max(0.00000001, ndh * ndh * (alpha * alpha - 1.0) + 1.0);
    return tmp * tmp * (1.0 / M_PI);
}
float engine_g1(float ndw, float k) {
    return 1.0 / (ndw * (1.0 - k) + k);
}
float engine_vis_schlick(float ndl, float ndv, float roughness) {
    float k = roughness + 1.0;
    k = k * k;
    k /= 8.0;
    return engine_g1(ndl, k) * engine_g1(ndv, k);
}
vec3 engine_fresnel_schlick_spherical(float cos_t, vec3 f0) {
    float sphg = pow(2.0, (-5.55473 * cos_t - 6.98316) * cos_t);
    return f0 + (vec3(1.0) - f0) * sphg;
}
vec3 env_brdf(vec3 f0, float roughness, float ndv) {
    const vec4 c0 = vec4(-1.0, -0.0275, -0.572, 0.022);
    const vec4 c1 = vec4(1.0, 0.0425, 1.04, -0.04);
    vec4 r = roughness * c0 + c1;
    float a004 = min(r.x * r.x, exp2(-9.28 * ndv)) * r.x + r.y;
    vec2 ab = vec2(-1.04, 1.04) * a004 + r.zw;
    return f0 * ab.x + ab.y;
}
mat3 tangent_frame(vec3 n, vec3 pos, vec2 uv) {
    vec2 dSTdx = dFdx(uv);
    vec2 dSTdy = dFdy(uv);
    float det = dot(dSTdx, vec2(dSTdy.y, -dSTdy.x));
    float signDet = det < 0.0 ? -1.0 : 1.0;
    vec3 nrmBaseNormal = normalize(n);
    vec3 dPdx = dFdx(pos);
    vec3 dPdy = dFdy(pos);
    vec3 sigmaX = dPdx - dot(dPdx, nrmBaseNormal) * nrmBaseNormal;
    vec3 sigmaY = dPdy - dot(dPdy, nrmBaseNormal) * nrmBaseNormal;
    vec2 invC0 = signDet * vec2(dSTdy.y, -dSTdx.y);
    vec3 vT = sigmaX * invC0.x + sigmaY * invC0.y;
    if (dot(vT, vT) > 1e-20) {
        vT = normalize(vT);
    } else {
        vec3 up = abs(nrmBaseNormal.y) < 0.99 ? vec3(0.0, 1.0, 0.0)
                                              : vec3(1.0, 0.0, 0.0);
        vT = normalize(cross(up, nrmBaseNormal));
    }
    vec3 vB = signDet * cross(nrmBaseNormal, vT);
    return mat3(vT, vB, nrmBaseNormal);
}

// The colour of the place *at* whose picture shows *albedo* (linear) and that looks to *smooth_n*.
vec3 surface_light(vec3 albedo, vec3 at, vec3 smooth_n, vec2 uv) {
    ivec4 has = ivec4(u_has + 0.5);
    vec3 to_eye = normalize(u_eye - at);
    vec3 face = cross(dFdx(at), dFdy(at));
    if (dot(face, to_eye) < 0.0) face = -face;
    vec3 geometric = normalize(dot(smooth_n, face) < 0.0 ? -smooth_n : smooth_n);

    if (has.w > 0) {
        vec2 mask = clamp(texture(u_dye_map, uv).rg, 0.0, 1.0);
        bool second = has.w > 1 && !(mask.r > mask.g);
        albedo *= mix(vec3(1.0), second ? u_dye2 : u_dye, second ? mask.g : mask.r);
    }
    vec3 n = geometric;
    float gloss = u_polish.x;
    if (has.x == 1) {
        vec4 found = texture(u_normal_map, uv);
        vec2 xy = found.rg * 2.0 - 1.0;
        n = normalize(tangent_frame(geometric, at, uv)
                      * vec3(xy, sqrt(max(0.0, 1.0 - dot(xy, xy)))));
        if (has.y == 1) gloss = found.a;
    }
    gloss = clamp(gloss * u_polish.y, 0.0, 1.0);
    if (u_gloss_power > 0.0) {
        vec3 dx = dFdx(geometric), dy = dFdy(geometric);
        gloss = min(gloss, 1.0 - pow(clamp(max(dot(dx, dx), dot(dy, dy)), 0.0, 1.0),
                                     u_gloss_power));
    }
    float roughness = clamp(1.0 - gloss, 0.01, 1.0);
    float metallic = clamp(u_metal.x, 0.0, 1.0), dirt = 1.0;
    if (has.z == 1) {
        vec4 found = texture(u_metal_map, uv);
        metallic = clamp(u_metal.x * found.r, 0.0, 1.0);
        dirt = mix(1.0, found.a, u_metal.y);
    } else if (has.z == 2) {
        vec4 found = texture(u_metal_map, uv);
        metallic = clamp(u_metal.x * found.b, 0.0, 1.0);
        roughness = clamp((1.0 - gloss) * found.g, 0.01, 1.0);
    }
    vec3 diffuse = albedo * (1.0 - metallic);
    vec3 f0 = mix(vec3(0.04), albedo, metallic);
    float spec_scale = u_metal.w > 0.0 ? clamp((1.0 - roughness) / u_metal.w, 0.0, 1.0) : 1.0;

    float ao = mix(1.0, dirt, u_shares.z);
    float ndv = clamp(dot(n, to_eye), 0.0, 1.0);
    vec3 mirrored = reflect(-to_eye, n);

    // The sun: diffuse and highlight.
    vec3 sun = normalize(u_sun_dir), half_way = normalize(to_eye + sun);
    float facing = dot(n, sun);
    vec3 radiance = u_sun_col * (facing > 0.001 ? shadow_pcf(at, u_shadow_radius) : 0.0);
    float shines = max(0.0001, facing);
    vec3 lit = (engine_fresnel_schlick_spherical(max(0.0001, dot(to_eye, half_way)), f0) * radiance)
             * ((M_PI / 4.0) * engine_d_ggx(max(0.0001, dot(n, half_way)), roughness)
                * engine_vis_schlick(shines, max(0.0001, dot(n, to_eye)), roughness) * shines)
             * spec_scale;
    lit += radiance * diffuse * max(facing, 0.0) * mix(1.0, ao, u_shares.x)
         * (u_game == 2 ? M_PI : 1.0);

    // The sky: its light, and what of it is mirrored.
    vec3 sky = u_game == 2 && u_cubes.x > 0.0
        ? textureLod(u_sky_cube, n, 100.0).rgb * u_ambient : sky_light(n);
    lit += diffuse * sky * ao;
    vec3 seen = u_cubes.y > 0.0 ? textureLod(u_mirror_cube, mirrored, u_cubes.w * roughness).rgb
        : u_game == 0 ? sky_light(mirrored)
        : max(u_env[0] + u_env[1] * mirrored.y
              + u_env[2] * (3.0 * mirrored.y * mirrored.y - 1.0), vec3(0.0));
    if (u_game == 0) return lit + seen * env_brdf(f0, roughness, ndv) * dirt * spec_scale;
    vec2 table;
    if (u_cubes.z > 0.0) {
        table = texture(u_brdf, vec2(ndv, 1.0 - roughness)).rg;
    } else {
        table.y = env_brdf(vec3(0.0), roughness, ndv).x;
        table.x = env_brdf(vec3(1.0), roughness, ndv).x - table.y;
    }
    float open = mix(1.0, 0.5 + 0.5 * ao, u_shares.y);
    vec3 share;
    if (u_game == 1) {
        vec3 fresnel = f0 + (max(vec3(1.0 - roughness), f0) - f0)
                     * pow(clamp(1.0 - ndv, 0.0, 1.0), 5.0);
        share = mix(open, ao, roughness) * (fresnel * table.x + table.y);
    } else {
        share = f0 * u_ambient * open * table.x + table.y;
    }
    return lit + seen * share * u_metal.z * spec_scale;
}
"""


class Shine(NamedTuple):
    """What besides scene_light.SceneLight a surface needs of the open *game*'s light: 0 for a
    studio world, 1 Anno 117, 2 Anno 1800; the *shares* SunAO, SpecOcclusionIntensity and
    AOIntensity; *cubes* ``(sky, mirror picture, table, mip levels)``, 0 for what is not there."""
    game: int = 0
    ambient: tuple = (0.0, 0.0, 0.0)
    shares: tuple = (0.0, 0.0, 1.0)
    cubes: tuple = (0, 0, 0, 0.0)
    env: tuple = ((0.0, 0.0, 0.0),) * 3
    gloss_power: float = 0.0


def shine(game_light, textures, gloss_power):
    """The Shine of gl_viewer's *game_light* (None: a studio world) and its environment
    *textures*, with the open game's shader_rules.gloss_exponent."""
    if not game_light:
        return Shine(gloss_power=gloss_power or 0.0)
    return Shine(int(game_light["model"]), tuple(game_light["sky"]),
                 tuple(float(game_light.get(name) or 0.0)
                       for name in ("sun_ao", "spec_occlusion", "ao_intensity")),
                 tuple(textures) if textures else (0, 0, 0, 0.0),
                 tuple(game_light.get("env") or Shine().env), gloss_power or 0.0)


def bind_scene(gl, loc, shine, eye):
    """Set what is the same for all figures in the program in use."""
    sky, mirror, table, levels = shine.cubes
    gl.glUniform1i(loc["u_game"], shine.game)
    gl.glUniform3f(loc["u_eye"], *eye)
    gl.glUniform3f(loc["u_ambient"], *shine.ambient)
    gl.glUniform3f(loc["u_shares"], *shine.shares)
    gl.glUniform4f(loc["u_cubes"], float(bool(sky)), float(bool(mirror)), float(bool(table)),
                   float(levels or 0.0))
    gl.glUniform3fv(loc["u_env"], 3,
                    (ctypes.c_float * 9)(*(part for term in shine.env for part in term)))
    gl.glUniform1f(loc["u_gloss_power"], shine.gloss_power)
    for name, unit, kind, texture in (("u_sky_cube", SKY_UNIT, GL_TEXTURE_CUBE_MAP, sky),
                                      ("u_mirror_cube", MIRROR_UNIT, GL_TEXTURE_CUBE_MAP, mirror),
                                      ("u_brdf", BRDF_UNIT, GL_TEXTURE_2D, table)):
        gl.glUniform1i(loc[name], unit)
        gl.glActiveTexture(GL_TEXTURE0 + unit)
        gl.glBindTexture(kind, texture or 0)
    gl.glActiveTexture(GL_TEXTURE0)


def eye_of(view):
    """Where the camera of the matrix *view* stands."""
    return tuple(-sum(view[4 * axis + row] * view[12 + row] for row in range(3))
                 for axis in range(3))


def bind_material(gl, loc, surface, textures, white):
    """Set one material: *surface* as in GlbModel.material_surfaces, *textures* by role."""
    metal = 0
    if surface.get("has_mr") and "metallic_roughness" in textures:
        metal = 2 if surface.get("mr_packed") else 1
    gl.glUniform4f(loc["u_has"], float(bool(surface.get("has_normal")) and "normal" in textures),
                   float(surface.get("normal_alpha_gloss", 0)), float(metal),
                   float(_dyes(surface) if "dye" in textures else 0))
    gl.glUniform4f(loc["u_metal"], float(surface.get("metallic", 0.0)),
                   float(surface.get("ao_strength", 0.0)), float(surface.get("env_reflection", 1)),
                   float(surface.get("zero_gloss_fade", 0.0)))
    gl.glUniform2f(loc["u_polish"], float(surface.get("gloss", 0.0)),
                   float(surface.get("gloss_factor", 1.0)))
    dye = surface.get("dye", (1.0, 1.0, 1.0))
    gl.glUniform3f(loc["u_dye"], *dye)
    gl.glUniform3f(loc["u_dye2"], *surface.get("dye2", dye))
    for role, name in MAPS.items():
        gl.glUniform1i(loc[name], UNITS[role])
        gl.glActiveTexture(GL_TEXTURE0 + UNITS[role])
        gl.glBindTexture(GL_TEXTURE_2D, textures.get(role, white))
    gl.glActiveTexture(GL_TEXTURE0)


def _dyes(surface):
    """How many colours dye it: 0, 1 or 2."""
    kind = int(surface.get("has_dye", 0))
    return min(2, int(surface.get("dye_channels", 1))) if kind == 2 else kind
