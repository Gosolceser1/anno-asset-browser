#version 330 core
in vec2 v_at;
uniform sampler2D u_picture;
uniform vec3 u_sh[9], u_sun_col;
out vec4 frag;
const float REACHES = 5.0;
const float BENDS = 2.2;        // the square of the ring in which all that is right behind it is seen

void main() {
    float far = length(v_at);
    if (far >= REACHES) discard;
    vec2 size = vec2(textureSize(u_picture, 0));
    // Light that passes nearer is bent more: near the ring one sees the other side. At its reach nothing is left of it.
    float calm = 1.0 - smoothstep(0.45 * REACHES, REACHES, far);
    float from = far - BENDS / max(far, 0.5) * calm;
    vec2 way = v_at / max(far, 1e-4);
    // One half width of it on the screen, of the picture's height, is the change of v_at.
    vec2 each = vec2(1.0) / max(vec2(length(dFdx(v_at)), length(dFdy(v_at))), vec2(1e-6));
    vec2 at = (gl_FragCoord.xy + way * (from - far) * each) / size;
    // Beyond the edge of the picture nothing is known: turned back there.
    at = 1.0 - abs(1.0 - mod(at, 2.0));
    vec3 behind = texture(u_picture, at).rgb;
    float soft = max(fwidth(far), 0.02);
    // It is darker towards it, black in it, and a thin edge of light goes round.
    behind *= smoothstep(1.0, 2.0, far) * 0.75 + 0.25;
    float is_out = smoothstep(1.0 - soft, 1.0 + soft, far);
    float edge = exp(-pow((far - 1.12) / max(0.05, soft), 2.0));
    vec3 light = max(u_sh[0], vec3(0.0)) + 0.3 * u_sun_col;
    float bright = max(dot(light, vec3(0.2126, 0.7152, 0.0722)), 0.02);
    vec3 warm = vec3(1.0, 0.72, 0.42) * bright * 2.5;
    frag = vec4(mix(behind * is_out, warm, edge * is_out), 1.0);
}
