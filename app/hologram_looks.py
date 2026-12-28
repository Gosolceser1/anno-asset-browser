"""How the scans of the hologram build-ups look on the graphics card: one function for each
of hologram.STYLES, by its number.

Looks of the viewer, not something the games have. Colours are as seen, sizes in widths of
the line of light (``u_scan.z``), so they fit a well and a palace alike.
"""

# What the line of light at the front is, by the number of the look.
LIGHTS = ((0.45, 0.85, 1.0), (0.75, 0.88, 1.0), (0.3, 1.0, 0.85), (0.85, 0.5, 1.0),
          (0.35, 1.0, 0.45), (0.9, 0.95, 1.0), (1.0, 0.55, 0.15), (1.0, 0.85, 0.5))

GLSL = f"""
const vec3 SCAN_LIGHTS[{len(LIGHTS)}] = vec3[]({", ".join(f"vec3{one}" for one in LIGHTS)});
""" + """
struct Scanned {        // a point of the scan
    vec3 at;            // where it is, in widths of the line of light
    vec2 flat_at;       // the same on the wall it is on
    vec2 fine;          // how much of that one pixel is
    float drawn;        // how bright its own picture is: windows and tiles can be told
    float outline;      // where that changes
    float rim;          // 1 where the wall turns away from the eye
    float above;        // how far it is behind the front that makes it real
    float below;        // and behind the one that the scan appears at
    float place;        // from one front to the other, 0 to 1: of its whole way in the beat
    float lies;         // 1 on a floor, 0 on a wall
    float clock;
    float beat;         // 0 while it rises, 1 while it becomes real, see hologram.py
};

float drawn_line(float at, float width, float pixel) {     // 1 on every whole number
    float off = abs(fract(at - 0.5) - 0.5);
    return (1.0 - smoothstep(width, width + pixel, off)) * (1.0 - smoothstep(0.2, 0.6, pixel));
}

float scan_form(vec3 normal) {      // a soft light from one side: walls and roof can be told apart
    return 0.95 + 0.3 * dot(normal, normalize(vec3(0.55, 0.65, -0.52)));
}

vec3 scan_blueprint(Scanned p) {        // white ink on blue paper: first the grid, then the walls
    vec2 wide = p.flat_at / 3.0, fine = p.fine / 3.0;
    float grid = max(drawn_line(wide.x, 0.01, fine.x), drawn_line(wide.y, 0.01, fine.y));
    float small = max(drawn_line(wide.x * 4.0, 0.01, fine.x * 4.0),
                      drawn_line(wide.y * 4.0, 0.01, fine.y * 4.0));
    float ink = clamp(p.outline * p.outline * 0.8 + p.rim * 0.8, 0.0, 0.85);
    float walls = smoothstep(5.0, 13.0, p.below);
    // The measure goes back over it: a line, and the grid still glows where it was.
    float gone_by = (p.place - 1.15 * (1.0 - p.beat) + 0.08) * 45.0;
    float measures = step(0.001, p.beat) * step(p.beat, 0.999);
    float measure = measures * exp(-gone_by * gone_by * 2.0);
    float measured = measures * step(0.0, gone_by) * exp(-0.16 * max(gone_by, 0.0));
    return vec3(0.02, 0.09, 0.27) + vec3(0.05, 0.13, 0.24) * p.drawn * walls
        + vec3(0.14, 0.24, 0.38) * grid * (1.0 + 1.8 * (1.0 - walls) + 1.8 * measured)
        + vec3(0.05, 0.09, 0.15) * small * (1.0 + 2.0 * measured)
        + vec3(0.72, 0.82, 0.92) * (ink * walls + measure);
}

vec3 scan_blocks(Scanned p, vec3 facing) {      // glass cubes with bright edges
    float side = u_scan_look.y / u_scan.z;
    vec3 inside = fract(p.at / side + SCAN_SHIFT), off = min(inside, 1.0 - inside);
    off += step(max(facing.yzx, facing.zxy), facing);       // not the side it looks along
    float edge = min(off.x, min(off.y, off.z));
    float pixel = max(p.fine.x, p.fine.y) / side;
    float kind = burn_hash(ivec3(floor(p.at / side + SCAN_SHIFT)) + 7);
    // One after the other they turn over once, from one end to the other.
    float turned = smoothstep(0.0, 1.0, (p.beat * 1.5 - 0.8 * p.place - 0.2 * kind) / 0.4);
    float narrow = abs(cos(3.14159265 * turned)), beside = 0.0;
    if (narrow < 0.995) {
        float across = abs(fract(p.flat_at.x / side + SCAN_SHIFT) - 0.5) / max(narrow, 0.02);
        beside = step(0.5, across);
        edge = min(edge, 0.5 - across);
    }
    float lit = (1.0 - smoothstep(0.03, 0.05 + pixel, edge)) * (1.0 - beside);
    vec3 tint = kind > 0.95 ? vec3(1.0, 0.55, 0.15) : vec3(0.1, 0.75, 0.7);
    float beats = 0.75 + 0.25 * sin(p.clock * 5.0 + kind * 40.0);
    float shines = (1.0 - narrow) * (1.0 - beside);
    return (tint * (0.1 + 0.42 * p.drawn + 0.25 * kind + 0.5 * shines) * beats
            + tint * lit * 0.75 + vec3(0.25, 0.6, 0.6) * p.rim * 0.6) * (1.0 - 0.85 * beside);
}

float honeycomb(vec2 at) {      // how near the rim of its cell a point is, 0 to 0.5
    const vec2 step_by = vec2(1.0, 1.7320508);
    vec2 a = mod(at, step_by) - 0.5 * step_by, b = mod(at - 0.5 * step_by, step_by) - 0.5 * step_by;
    vec2 near = abs(dot(a, a) < dot(b, b) ? a : b);
    return max(near.x, dot(near, 0.5 * step_by));
}

vec3 scan_shield(Scanned p) {           // the honeycomb of an energy shield
    float pixel = max(p.fine.x, p.fine.y) / 2.2;
    float rim = smoothstep(0.43 - pixel, 0.48, honeycomb(p.flat_at / 2.2))
        * (1.0 - smoothstep(0.3, 0.8, pixel));
    float wave = pow(0.5 + 0.5 * sin(p.above * 0.45 - p.clock * 7.0), 6.0);
    // It is hit once, on the side one sees; rings run over it from there.
    vec3 to_us = transpose(mat3(u_view)) * vec3(0.0, 0.0, 1.0);
    float off = distance(p.at, u_scan_way.xyz / u_scan.z + 20.0 * to_us);
    float late = off - 62.0 * p.beat, hit = 0.0;
    if (p.beat > 0.0 && p.beat < 1.0)
        hit = (exp(-0.03 * late * late) + 0.5 * exp(-0.05 * (late + 13.0) * (late + 13.0)))
            * (1.0 - p.beat) * 1.6 + exp(-0.01 * off * off - 7.0 * p.beat);
    // Before it bursts its cells flicker, each by itself.
    ivec2 cell = ivec2(floor(p.flat_at / 2.2)) + 512;
    float breaks = exp(-0.25 * p.above) * step(0.999, p.beat)
        * step(0.5, burn_hash(ivec3(cell, int(p.clock * 18.0))));
    return vec3(0.09, 0.02, 0.16) + vec3(0.42, 0.16, 0.66) * p.drawn * (0.5 + 0.7 * wave)
        + vec3(0.62, 0.3, 1.0) * rim * (0.3 + 0.9 * wave + 2.2 * hit)
        + vec3(0.5, 0.25, 0.7) * (hit * 0.7 + breaks) + vec3(0.9, 0.35, 0.8) * p.rim * 0.8;
}

vec3 scan_code(Scanned p) {             // signs that run down the walls
    vec2 sign_size = vec2(1.0, 1.4), at = p.flat_at / sign_size, fine = p.fine / sign_size;
    ivec2 cell = ivec2(floor(at)) + 512;
    float own = burn_hash(ivec3(cell.x, 3, 5));
    // Faster and thicker before it becomes real.
    float fallen = p.clock * (0.35 + 0.5 * own) + p.beat * p.beat * (1.2 + own);
    float behind = fract(at.y / 19.0 + fallen + own * 7.0);
    float trail = pow(1.0 - behind, 3.0 - 1.8 * p.beat);
    float head = 1.0 - smoothstep(0.0, 0.055, behind);
    ivec2 dot_at = ivec2(floor(fract(at) * vec2(5.0, 7.0)));
    bool within = dot_at.x < 4 && dot_at.y < 6;
    float changes = floor(p.clock * (1.0 + 5.0 * own));
    float sign_dot = within && burn_hash(ivec3(cell.x * 8 + dot_at.x, cell.y * 8 + dot_at.y,
                                               int(changes))) > 0.48 ? 1.0 : 0.0;
    // Too far away for the dots: as bright as they are on the whole.
    sign_dot = mix(sign_dot, 0.3, smoothstep(0.1, 0.24, max(fine.x, fine.y)));
    // It runs down walls; a floor only shines a little.
    return vec3(0.004, 0.035, 0.015) + vec3(0.04, 0.3, 0.1) * p.drawn
        + sign_dot * (vec3(0.1, 0.95, 0.3) * trail + vec3(0.7, 0.9, 0.75) * head)
            * (1.0 - 0.8 * p.lies)
        + vec3(0.08, 0.5, 0.2) * p.rim * 0.7;
}

vec3 scan_faulty(Scanned p) {           // a bad signal: torn bands in the wrong colours
    int tick = int(floor(p.clock * 13.0));
    int band = int(floor(p.at.y / 1.3)) + 512, wide = int(floor(p.at.y / 6.0)) + 512;
    float torn = step(0.78, burn_hash(ivec3(band, tick, 1)))
        * step(0.45, burn_hash(ivec3(wide, tick / 3, 2)));
    // Once it breaks off altogether, and comes back for good.
    float off = step(0.3, p.beat) * step(p.beat, 0.58), back = step(0.58, p.beat);
    torn *= 1.0 - 0.8 * back;
    float hue = burn_hash(ivec3(band, tick, 3));
    float runs = drawn_line(p.at.y * 1.6 - p.clock * 4.0, 0.2, p.fine.y * 1.6);
    vec3 tint = mix(vec3(0.3, 0.62, 0.72), hue > 0.5 ? vec3(1.0, 0.1, 0.3) : vec3(0.1, 1.0, 0.9),
                    torn);
    float snow = burn_hash(ivec3(ivec2(gl_FragCoord.xy) / 2, tick));
    float gone = step(0.93, burn_hash(ivec3(wide, tick, 4)));
    vec3 found = tint * (0.14 + 1.15 * p.drawn) * (0.6 + 0.4 * runs) + tint * p.rim * 0.8
        + vec3(1.0, 0.15, 0.25) * p.outline * 0.35 + torn * 0.5 * snow * tint;
    found += tint * 1.4 * back * exp(-14.0 * (p.beat - 0.58));
    gone = max(gone * 0.6 * (1.0 - back), 0.96 * off);
    return mix(found, vec3(0.03, 0.045, 0.055) + 0.13 * snow, gone);
}

vec3 scan_forged(Scanned p) {           // metal, white hot where it is new, that cools down
    float patchy = burn_noise(p.at * 0.55 + vec3(64.0, 64.0 - p.clock * 0.8, 64.0));
    float cracks = 1.0 - abs(2.0 * burn_noise(p.at * 0.6 + 64.0) - 1.0);
    // It cools from the foot upwards, and the edges stay hot the longest.
    float cooled = smoothstep(0.0, 0.7, p.beat * 1.7 - p.place);
    float fresh = exp(-0.06 * p.below) * (1.0 - 0.75 * cooled), old = exp(-0.2 * p.above);
    float heat = 0.3 + 0.5 * fresh - 0.2 * cooled - 0.12 * old + 0.12 * patchy + 0.36 * p.drawn;
    heat += 0.4 * cooled * p.rim;
    // It breaks up where it is no longer hot; windows and tiles stay dark lines.
    float fine_ones = 1.0 - smoothstep(0.08, 0.3, max(p.fine.x, p.fine.y));
    heat += 0.3 * pow(cracks, 10.0) * cooled * fine_ones - 0.14 * p.outline * fine_ones;
    heat = clamp(heat, 0.0, 1.15);
    vec3 metal = vec3(smoothstep(0.05, 0.6, heat), 0.85 * smoothstep(0.35, 1.0, heat),
                      0.6 * smoothstep(0.75, 1.2, heat));
    return metal + vec3(1.0, 0.35, 0.08) * p.rim * 0.4;
}

vec3 scan_dust(Scanned p) {             // golden motes in a beam of light
    // They stream up over the walls, together once in the beat.
    float up = p.clock * 2.5 + 16.0 * smoothstep(0.0, 1.0, p.beat);
    vec2 stream = p.flat_at - vec2(0.0, up * (1.0 - p.lies));
    ivec3 mote = ivec3(floor(vec3(stream, dot(p.at, vec3(p.lies))) * 1.7)) + 512;
    float own = burn_hash(mote);
    float shines = pow(max(0.0, sin(p.clock * (3.0 + 5.0 * own) + own * 60.0)), 12.0)
        * step(0.25, own);
    float pixel = 1.7 * max(p.fine.x, p.fine.y);        // round, as long as the pixels can show it
    shines *= mix(1.0 - smoothstep(0.12, 0.42, length(fract(stream * 1.7) - 0.5)), 0.3,
                  smoothstep(0.3, 0.8, pixel));
    float beam = 0.5 + 0.5 * burn_noise(vec3(p.at.x * 0.7, p.at.y * 0.05 - p.clock, p.at.z * 0.7)
                                        + 64.0);
    float gold = p.drawn * beam + 0.16 * sin(3.14159265 * p.beat) * beam;
    return vec3(0.07, 0.035, 0.008) + vec3(1.0, 0.6, 0.17) * gold
        + vec3(0.7, 0.6, 0.32) * gold * gold
        + vec3(1.6, 1.4, 0.95) * shines + vec3(1.0, 0.75, 0.35) * p.rim * 0.7;
}
"""
