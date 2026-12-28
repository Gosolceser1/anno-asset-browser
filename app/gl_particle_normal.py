"""The normal maps of effect sprites on the graphics card (particle_normal is the rule and
the tested reference)."""
from __future__ import annotations

# Anno 117's right-back-top light map has this slot too: no material uses both.
UNIT = 4
UNIFORMS = ("u_bumped", "u_normal_map")

VERTEX_HEAD = """
uniform int u_bumped;     // the material has a normal map
out vec3 v_tangent;
out vec3 v_bitangent;
"""

# After the sprite's flat normal is known: q its turn, turn the emitter's.
VERTEX = """
    v_tangent = vec3(0.0); v_bitangent = vec3(0.0);
    if (u_bumped == 1) {
        vec3 along = rotate(q, vec3(1.0, 0.0, 0.0));
        v_tangent = unit(u_aligned != 0
                         ? u_right * along.x + u_up * along.z - u_facing * along.y
                         : turn * along, u_right);
        v_bitangent = cross(v_tangent, normal);    // the viewer's world is mirrored
    }
"""

FRAGMENT = """
uniform int u_bumped;
uniform sampler2D u_normal_map;
in vec3 v_tangent;
in vec3 v_bitangent;
#ifdef GAME_117
vec3 stored_normal(vec2 at) { return textureGrad(u_normal_map, at, dFdx(v_uv), dFdy(v_uv)).xyz; }
#else
vec3 stored_normal(vec2 at) {
    return (u_movie != 0 ? textureLod(u_normal_map, at, 0.0) : texture(u_normal_map, at)).xyz;
}
#endif
// now, next: the places the two frames of a flipbook are read at.
vec3 sprite_normal(vec2 now, vec2 next) {
    if (u_bumped == 0) return normalize(v_normal);
    vec3 local = stored_normal(now);
    if (u_movie != 0) {
        local.xy = mix(local, stored_normal(next), v_next.z).xy * 2.0 - 1.0;
        local.z = sqrt(1.0 - clamp(dot(local.xy, local.xy), 0.0, 1.0));
    } else {
        local = local * 2.0 - 1.0;
    }
    local = normalize(local);
    // The corners run clockwise, the front in Direct3D and the back here.
    vec3 down = gl_FrontFacing ? -v_bitangent : v_bitangent;
    return normalize(local.x * v_tangent + local.y * down + local.z * v_normal);
}
"""
