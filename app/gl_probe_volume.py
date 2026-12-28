"""The probe volume in the viewer's shaders: soft darkening, bounced light.

``GLSL`` follows the shipped functions_lighting_base.fxh (GetProbeSampleCoords,
SampleLSAO, SampleLargeScaleSpecOcclusion, SampleGlobalIllumination). The games
look the same picture up in two ways: for the darkening nothing lies above the
top layer, for reflections and bounced light the volume starts over there. One
3D picture serves both: each part has its layers and, on either side, the one it
starts over with. Its rim of bare ground goes on for ever.
"""
from __future__ import annotations

import ctypes

import shader_sources

GL_TEXTURE0 = 0x84C0
GL_TEXTURE_3D = 0x806F
GL_RGBA, GL_RGBA8_SNORM, GL_BYTE = 0x1908, 0x8F97, 0x1400
GL_LINEAR, GL_CLAMP_TO_EDGE = 0x2601, 0x812F
_SETTINGS = ((0x2801, GL_LINEAR), (0x2800, GL_LINEAR), (0x2802, GL_CLAMP_TO_EDGE),
             (0x2803, GL_CLAMP_TO_EDGE), (0x8072, GL_CLAMP_TO_EDGE))

# What a material takes of it (u_probe_use).
DARKENING, REFLECTIONS, BOUNCE, OWN_NORMAL = 1, 2, 4, 8

UNIFORMS = ("u_probe", "u_probe_use", "u_probe_place", "u_probe_look", "u_probe_ranges",
            "u_probe_dark", "u_probe_bounce", "u_probe_random")

GLSL = """
uniform sampler3D u_probe;
uniform int u_probe_use;        // 1 darkening, 2 of reflections, 4 bounced light,
                                // 8 by the corner's normal (BRDF_ENABLE_PER_VERTEX_LIGHTING)
uniform vec4 u_probe_place;     // x and z of the first cell's corner, 1 / cells along both
uniform vec4 u_probe_look;      // cCamLookAt.xz, cProbeFading
uniform vec4 u_probe_ranges;    // OCCLUSION_SH_RANGE, the same as IRRADIANCE_SH_RANGE
uniform vec4 u_probe_dark;      // cLSAOFactor, cLSAOMaximum, dirBoost, PROBE_SAMPLE_OFFSET
uniform vec4 u_probe_bounce;    // cGIFactor, its shadow's radius, layers, lowest height
uniform vec3 u_probe_random;    // RandomFromPos's two numbers, GI_SHADOW_SAMPLES
const vec3 PROBE_MIRROR = vec3(-1.0, 1.0, 1.0);     // the package root mirrors X

// Place in the volume: cells across as 0..1, and height in layers.
vec3 probe_at(vec3 p, vec3 n) {
    vec3 place = (p + n * u_probe_dark.w) * PROBE_MIRROR;
    return vec3((place.xz - u_probe_place.xy) * u_probe_place.zw,
                max(place.y - u_probe_bounce.w, 0.0));
}
vec4 probe_row(int part, vec2 across, float height) {
    float rows = u_probe_bounce.z + 2.0;
    return textureLod(u_probe, vec3(across, (float(part) * rows + 1.0 + height)
                      / float(textureSize(u_probe, 0).z)), 0.0) * u_probe_ranges;
}
vec4 probe_wrapped(int part, vec3 at) {
    return probe_row(part, at.xy, mod(at.z, u_probe_bounce.z));
}
// cLSAOSampler: black below the lowest and above the highest layer.
vec4 probe_bordered(vec3 at) {
    float top = u_probe_bounce.z;
    return probe_row(0, at.xy, clamp(at.z, 0.5, top - 0.5))
         * clamp(min(at.z + 0.5, top + 0.5 - at.z), 0.0, 1.0);
}
float probe_fade(vec3 p) {
    float away = length(p.xz * PROBE_MIRROR.xz - u_probe_look.xy);
    return clamp((u_probe_look.z - away) / u_probe_look.w, 0.0, 1.0);
}
float combined_occlusion(float a, float b) { return mix(min(a, b), a * b, 0.5); }
float probe_darkening(vec3 p, vec3 n) {
    if ((u_probe_use & 1) == 0) return 1.0;
    vec4 sh = probe_bordered(probe_at(p, n));
    sh.yzw *= 1.0 / sqrt(3.0);
    vec4 basis = vec4(1.0 / sqrt(3.0), n * PROBE_MIRROR);
    float amount = dot(basis, sh) * (1.0 / basis.x) * u_probe_dark.x;
    return clamp(1.0 - min(amount, u_probe_dark.y) * probe_fade(p), 0.0, 1.0);
}
float probe_reflections(vec3 p, vec3 n, vec3 to_eye) {
    if ((u_probe_use & 2) == 0) return 1.0;
    vec4 sh = probe_wrapped(0, probe_at(p, n));
    sh.yzw *= u_probe_dark.z;
    vec3 r = reflect(-to_eye, n) * PROBE_MIRROR;
    return clamp(1.0 - dot(vec4(1.0 / sqrt(3.0), r), sh), 0.0, 1.0);
}
"""

# After shadow_pcf. The second line of the turn takes the first one's result, as
# the shipped SampleShadowmap does.
BOUNCE_GLSL = """
float probe_shadow(vec3 p, vec3 n) {
    if (u_shadow_radius <= 0.0) return 1.0;
    vec3 at;
    if (!sun_place(p + n * u_probe_dark.w, at)) return 1.0;
    vec3 r = fract(p * PROBE_MIRROR * u_probe_random.x);
    r += dot(r, r.yzx + u_probe_random.y);
    float angle = fract((r.x + r.y) * r.z), turn_c = cos(angle), turn_s = sin(angle);
    vec2 reach = u_probe_bounce.y / vec2(textureSize(u_shadow_map, 0));
    float lit = texture(u_shadow_map, at);
    int rows = min(int(u_probe_random.z) - 1, u_shadow_poisson_count);
    for (int i = 0; i < rows; ++i) {
        vec2 offset = u_shadow_poisson[i] * reach;
        offset.x = offset.x * turn_c + offset.y * turn_s;
        offset.y = offset.x * -turn_s + offset.y * turn_c;
        lit += texture(u_shadow_map, vec3(at.xy + offset, at.z));
    }
    return lit / float(rows + 1);
}
vec3 probe_bounced(vec3 p, vec3 n, vec3 to_sun, vec3 sun_color, vec3 diffuse) {
    float away = max(dot(to_sun, -n), 0.0), fade = probe_fade(p);
    vec3 color = max(sun_color, vec3(0.0)) * diffuse;
    if ((u_probe_use & 4) == 0
            || away * u_probe_bounce.x * fade * max(color.r, max(color.g, color.b)) <= 0.0)
        return vec3(0.0);
    vec3 at = probe_at(p, n);
    vec4 basis = vec4(1.0 / sqrt(3.0), to_sun * PROBE_MIRROR);
    vec3 light = max(vec3(dot(probe_wrapped(1, at), basis), dot(probe_wrapped(2, at), basis),
                          dot(probe_wrapped(3, at), basis)), 0.0);
    return light * away * color * probe_shadow(p, n) * u_probe_bounce.x * fade;
}
"""


def picture(volume, parts):
    """The bytes of the first *parts* of *volume*, each with the layer it starts
    over with on either side, and how many layers that makes."""
    layer = 4 * volume.size[0] * volume.size[1]
    rows = [part[-layer:] + part + part[:layer] for part in volume.parts[:parts]]
    return b"".join(rows), parts * (volume.layers + 2)


def use_of(info, rules, kind, blended):
    """The u_probe_use of a material. *kind*: gl_viewer.shader_kind, *blended*:
    it is seen through."""
    effect = (info or {}).get("shader_effect")
    defines = _defines(rules.game, effect) if effect else None
    if defines is None:
        return 0
    if rules.game == "117" and (kind in (1, 2) or blended and kind != 3):
        # model_glass.fx, model_water.fx and functions_pbr.fxh
        # SetModelPbrBrdfFlags: BRDF_FLAG_DISABLE_AO and _GI.
        return 0
    use = 0
    if rules.strength > 0.0 and "DISABLE_LSAO_SAMPLING" not in defines:
        use = DARKENING
        if rules.reflections and "DISABLE_LSSO_SAMPLING" not in defines:
            use |= REFLECTIONS
        if "BRDF_ENABLE_PER_VERTEX_LIGHTING" in defines:
            use |= OWN_NORMAL
    if rules.bounce > 0.0 and "DISABLE_GLOBAL_ILLUMINATION" not in defines:
        use |= BOUNCE
    return use


def _defines(game, effect):
    """What *effect* and the files it includes itself define; None: unreadable."""
    own = shader_sources.effect_defines(game, effect)
    if own is None:
        return None
    path = str(effect) if "/" in str(effect) else shader_sources.effect_path_for_basename(effect)
    text = shader_sources.strip_comments(shader_sources.source_text(game, path) or "")
    found = set(own)
    for included in shader_sources.included(path, text):
        found |= shader_sources.effect_defines(game, included) or set()
    return found


class ProbeTexture:
    """One package's Volume on the graphics card."""

    def __init__(self, gl, volume, rules):
        self.gl, self.volume, self.rules = gl, volume, rules
        self.uses = {}                      # (material, blended) -> u_probe_use
        data, layers = picture(volume, len(volume.parts) if rules.bounce > 0.0 else 1)
        name = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(name))
        self.texture = name.value
        gl.glBindTexture(GL_TEXTURE_3D, self.texture)
        gl.glTexImage3D(GL_TEXTURE_3D, 0, GL_RGBA8_SNORM, *volume.size, layers, 0,
                        GL_RGBA, GL_BYTE, data)
        for setting, value in _SETTINGS:
            gl.glTexParameteri(GL_TEXTURE_3D, setting, value)
        gl.glBindTexture(GL_TEXTURE_3D, 0)

    def bind(self, loc, unit, ground, looked_at):
        """What a whole frame has in common. *ground*: its height; *looked_at*:
        the point the camera turns around, both as the viewer has them."""
        gl, volume, rules = self.gl, self.volume, self.rules
        gl.glActiveTexture(GL_TEXTURE0 + unit)
        gl.glBindTexture(GL_TEXTURE_3D, self.texture)
        gl.glUniform4f(loc["u_probe_place"], *volume.origin,
                       1.0 / volume.size[0], 1.0 / volume.size[1])
        gl.glUniform4f(loc["u_probe_look"], -looked_at[0], looked_at[2], *rules.fade)
        gl.glUniform4f(loc["u_probe_ranges"], *rules.ranges)
        gl.glUniform4f(loc["u_probe_dark"], rules.strength, rules.maximum, rules.boost,
                       rules.offset)
        gl.glUniform4f(loc["u_probe_bounce"], rules.bounce, rules.bounce_shadow[0],
                       volume.layers, ground - rules.lift)
        gl.glUniform3f(loc["u_probe_random"], *rules.random, rules.bounce_shadow[1])

    def use(self, material, info, kind, blended):
        key = material, blended
        if key not in self.uses:
            self.uses[key] = use_of(info, self.rules, kind, blended)
        return self.uses[key]

    def destroy(self):
        if self.texture:
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self.texture)))
            self.texture = 0


def looked_at(view, center):
    """The point in the middle of the picture, as far away as *center* is."""
    depth = sum(view[4 * axis + 2] * center[axis] for axis in range(3)) + view[14]
    seen = (-view[12], -view[13], depth - view[14])
    return tuple(sum(view[4 * axis + row] * seen[row] for row in range(3)) for axis in range(3))
