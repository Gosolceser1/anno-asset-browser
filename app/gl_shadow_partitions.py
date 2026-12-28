"""OpenGL side of the games' divided sun shadow map (shadow_partitions).

As in the game's frame: the depth of what the camera sees is drawn first,
``shadow.fx`` measures it (here in fragment shaders that shrink the picture,
since OpenGL 3.3 has no compute shaders), and each part of the view gets its own
piece of one large map. ``GLSL`` is GetCascadedShadowTexCoord of
``functions_shadow.fxh``: which piece a point looks at, and where.
"""
from __future__ import annotations

import ctypes

import gl_readback
import shadow_glide
from gl_targets import GL_COLOR_ATTACHMENT0, GL_FRAMEBUFFER, GL_RGBA, GL_FLOAT, \
    GL_TEXTURE_2D, RenderTarget
from gl_uniforms import Locations

GL_RGBA32F = 0x8814
GL_TEXTURE0 = 0x84C0
GL_TRIANGLES = 0x0004
GL_DEPTH_TEST, GL_BLEND = 0x0B71, 0x0BE2
GL_LESS = 0x0201
GL_TRUE, GL_FALSE = 1, 0
GL_DEPTH_BUFFER_BIT = 0x0100
GL_READ_FRAMEBUFFER, GL_NEAREST = 0x8CA8, 0x2600
GL_FRONT_AND_BACK, GL_FILL = 0x0408, 0x1B02

PARTS = 4                   # SHADOW_MAP_CASCADE_COUNT; rules with another count are refused
NOISE_ROWS = 64             # room for 1024 bytes of noise, 16 in each uvec4
MOVES = "moves"             # what is measured later while the view itself changes
# The viewer's own: such a measure is one to three pictures old, so it is taken as far on as it
# grew, so many times the last step. What gets smaller is not: too large a box shows no fault.
AHEAD = 2.0
SLACK = 0.01                # and so much wider, of its width, to each side
FAR_OFF = 1.0e8             # what is beyond stands for nothing
TILE = 16                   # pixels one step of the shrinking takes in, each way

# After shadow_pcf's uniforms and before its use.
UNIFORMS = ("u_sun_parts", "u_sun_view", "u_sun_ahead", "u_sun_place", "u_sun_piece",
            "u_sun_range", "u_sun_overlap", "u_sun_mixed", "u_sun_noise", "u_sun_noise_size")
GLSL = """
// functions_shadow.fxh GetCascadedShadowTexCoord.
uniform int u_sun_parts;            // cUsedShadowPartitions; 0: the single box of u_light_vp
uniform mat4 u_sun_view;            // cMtxLightView (looks along -z)
uniform vec4 u_sun_ahead;           // a point's distance ahead of the camera
uniform vec4 u_sun_place[%(parts)d];       // a part's left, top, and one over its size
uniform vec4 u_sun_piece[%(parts)d];       // cShadowPartitionDivision
uniform vec4 u_sun_range[%(parts)d];       // depth range, zBias, where the part ends
uniform float u_sun_overlap;        // SHADOW_CASCADE_OVERLAP_FACTOR
uniform int u_sun_mixed;            // from this part on, no mix with the one before
uniform uvec4 u_sun_noise[%(rows)d];     // cBlueNoiseTex, four texels in a number
uniform ivec3 u_sun_noise_size;     // its width and height, and the picture's height
float sun_noise() {
    ivec2 at = ivec2(int(gl_FragCoord.x), u_sun_noise_size.z - 1 - int(gl_FragCoord.y));
    at %%= u_sun_noise_size.xy;
    int texel = at.y * u_sun_noise_size.x + at.x;
    return float((u_sun_noise[texel >> 4][(texel >> 2) & 3] >> uint((texel & 3) * 8)) & 255u)
         / 255.0;
}
// False: beyond the last part, where the sun always shines.
bool sun_part(vec3 world, out vec3 at) {
    float ahead = dot(u_sun_ahead, vec4(world, 1.0));
    int part = %(parts)d;
    for (int j = %(parts)d - 1; j >= 0; --j) {
        if (ahead < u_sun_range[j].w) part = j;
    }
    if (part > 0 && part < u_sun_mixed) {   // where two parts overlap, pixels take one or the other
        float start = u_sun_range[part - 1].w, end = start * u_sun_overlap;
        if (ahead < end && clamp((ahead - start) / (end - start), 0.0, 1.0) < sun_noise()) --part;
    }
    at = vec3(0.0);
    if (part >= u_sun_parts) return false;
    vec3 light = (u_sun_view * vec4(world, 1.0)).xyz;
    vec4 place = u_sun_place[part], piece = u_sun_piece[part], range = u_sun_range[part];
    at.x = (light.x - place.x) * place.z;
    at.y = (place.y - light.y) * place.w;   // the map's first row is the top one
    at.xy = at.xy * piece.zw + piece.xy;
    at.z = clamp((-light.z - range.x) / (range.y - range.x), 0.0, 1.0) - range.z;
    return true;
}
""" % {"parts": PARTS, "rows": NOISE_ROWS}

_POINT = """#version 330 core
uniform sampler2D u_depth;      // the solid scene
uniform sampler2D u_after;      // with the see-through parts: cDepthTexAfterTransparent
uniform mat4 u_to_view;         // cMtxProjInv
uniform float u_empty;
// SampleDepth; the game counts the rows from the top. *at* is one of its pixels.
float depth_at(ivec2 at, ivec2 size) {
    if ((at.x & 1) == 1 && (at.y & 1) == 1) {
        at -= 1;                // the game's copy has every second pixel
        return texelFetch(u_after, ivec2(at.x, size.y - 1 - at.y), 0).r;
    }
    return texelFetch(u_depth, ivec2(at.x, size.y - 1 - at.y), 0).r;
}
vec3 seen_at(ivec2 at, ivec2 size, float depth) {
    vec2 screen = vec2(at) / vec2(size);
    screen.y = 1.0 - screen.y;
    vec4 point = u_to_view * vec4(vec3(screen, depth) * 2.0 - 1.0, 1.0);
    return point.xyz / point.w;
}
"""
# csReduceZ: nearest and farthest distance ahead; the farthest negated, so that
# every step only looks for the smallest.
_DISTANCES = _POINT + """
uniform vec2 u_reach;           // cProjDesc: near and far
layout(location = 0) out vec4 o_found;
void main() {
    ivec2 size = textureSize(u_depth, 0), first = ivec2(gl_FragCoord.xy) * TILE;
    vec2 found = vec2(u_reach.y, -u_reach.x);
    for (int y = 0; y < TILE; ++y) for (int x = 0; x < TILE; ++x) {
        ivec2 at = first + ivec2(x, y);
        if (at.x >= size.x || at.y >= size.y) continue;
        float depth = depth_at(at, size);
        if (depth >= u_empty || (ZERO_IS_NOTHING && depth == 0.0)) continue;
        float ahead = -seen_at(at, size, depth).z;
        found = min(found, vec2(ahead, -ahead));
    }
    o_found = vec4(found, 0.0, 0.0);
}
"""
# csReduceLightBounds with InsertPositionToAnalysis and IntersectGroundPlane.
_BOUNDS = _POINT + """
uniform mat4 u_to_world;        // cMtxViewInv
uniform mat4 u_view;
uniform mat4 u_sun_view;
uniform vec3 u_eye;             // cCamPosition
uniform vec4 u_splits;
uniform float u_overlap, u_plane_limit;
uniform int u_volume;           // the part that holds all of the view, or -1
uniform vec2 u_sky;             // it is not the only one: lines from x upwards reach y ahead
layout(location = 0) out vec4 o_found[PARTS * 2];
vec3 g_low[PARTS], g_high[PARTS];       // the high ends negated
void insert_volume(vec3 light) {
    g_low[u_volume] = min(g_low[u_volume], light);
    g_high[u_volume] = min(g_high[u_volume], -light);
}
void insert(float ahead, vec3 light) {
    light.z = -light.z;                 // the game's light looks along +z
    if (u_volume >= 0 && ahead < u_splits[u_volume]) insert_volume(light);
    for (int i = 0; i < PARTS; ++i) {
        if (ahead < u_splits[i]) {
            g_low[i] = min(g_low[i], light);
            g_high[i] = min(g_high[i], -light);
            if (i > 0 && ahead < u_splits[i - 1] * u_overlap) {
                g_low[i - 1] = min(g_low[i - 1], light);
                g_high[i - 1] = min(g_high[i - 1], -light);
            }
            break;
        }
    }
}
void main() {
    ivec2 size = textureSize(u_depth, 0), first = ivec2(gl_FragCoord.xy) * TILE;
    for (int i = 0; i < PARTS; ++i) { g_low[i] = vec3(NOTHING); g_high[i] = vec3(NOTHING); }
    for (int y = 0; y < TILE; ++y) for (int x = 0; x < TILE; ++x) {
        ivec2 at = first + ivec2(x, y);
        if (at.x >= size.x || at.y >= size.y) continue;
        float depth = depth_at(at, size);
        bool nothing = depth >= u_empty;
        vec3 seen = seen_at(at, size, nothing ? 0.0 : depth);
        vec3 world = (u_to_world * vec4(seen, 1.0)).xyz;
        // The water level, seen along the same line.
        vec3 back = normalize(u_eye - world);
        bool hit = back.y >= u_plane_limit;
        vec3 water = hit ? world - world.y / back.y * back : vec3(0.0);
        float water_ahead = -(u_view * vec4(water, 1.0)).z;
        vec3 water_light = (u_sun_view * vec4(water, 1.0)).xyz;
        if (nothing) {
            if (hit) {
                insert(water_ahead, water_light);
            } else if (u_volume > 0 && -back.y > u_sky.x) {
                vec4 end = u_to_world * vec4(seen * (u_sky.y / -seen.z), 1.0);
                vec3 light = (u_sun_view * end).xyz;
                insert_volume(vec3(light.xy, -light.z));
            }
            continue;
        }
        insert(-seen.z, (u_sun_view * vec4(world, 1.0)).xyz);
        if (hit && water_ahead < -seen.z) insert(water_ahead, water_light);
    }
    for (int i = 0; i < PARTS; ++i) {
        o_found[i] = vec4(g_low[i], 0.0);
        o_found[PARTS + i] = vec4(g_high[i], 0.0);
    }
}
"""
_NOTHING = 99999999.0       # shadow.fx sMin: larger than any place in the world


def _shrink(count):
    """The smallest values of TILE by TILE pixels, in *count* pictures at once."""
    each = "".join("low[%d] = min(low[%d], texelFetch(u_from[%d], at, 0));\n        " % (i, i, i)
                   for i in range(count))
    return """#version 330 core
uniform sampler2D u_from[%(count)d];
layout(location = 0) out vec4 o_found[%(count)d];
void main() {
    ivec2 size = textureSize(u_from[0], 0), first = ivec2(gl_FragCoord.xy) * TILE;
    vec4 low[%(count)d];
    for (int i = 0; i < %(count)d; ++i) low[i] = vec4(NOTHING);
    for (int y = 0; y < TILE; ++y) for (int x = 0; x < TILE; ++x) {
        ivec2 at = first + ivec2(x, y);
        if (at.x >= size.x || at.y >= size.y) continue;
        %(each)s}
    for (int i = 0; i < %(count)d; ++i) o_found[i] = low[i];
}
""" % {"count": count, "each": each}


def _filled(source, rules):
    head = ("#version 330 core\n#define TILE %d\n#define PARTS %d\n#define NOTHING %r\n"
            "#define ZERO_IS_NOTHING %s\n" % (
                TILE, PARTS, _NOTHING, "true" if rules.zero_is_nothing else "false"))
    return source.replace("#version 330 core\n", head, 1)


def _floats(values):
    values = tuple(values)
    return (ctypes.c_float * len(values))(*values)


class FrameParts:
    """What one view uses: its parts' boxes, their ends and their pieces."""

    def __init__(self, count, splits, boxes, pieces):
        self.count, self.splits, self.boxes, self.pieces = count, splits, boxes, pieces


class SunShadowParts:
    """The game's map of the sun's shadow, and the measuring of the view."""

    def __init__(self, renderer, rules, noise, screen_vertex_shader, log, glide=None):
        self.renderer, self.gl = renderer, renderer.gl
        self.rules, self.log = rules, log
        self.noise = _packed(noise)
        self.ends = shadow_glide.Ends(glide, rules.overlap)
        self.map = None                 # (framebuffer, texture, size)
        self.depths = {}                # name -> renderer._depth_target
        self.steps = []                 # the shrinking pictures, largest first
        self.programs = {
            name: self._program(screen_vertex_shader, source, name)
            for name, source in (("distances", _DISTANCES), ("bounds", _BOUNDS),
                                 ("shrink 1", _shrink(1)), ("shrink all", _shrink(PARTS * 2)))}
        self.frame = None               # FrameParts of the map now drawn
        self._readers = {}              # what is measured -> its gl_readback.Readbacks
        self._known = {}                # the same -> (its pixels, the ends they are for)
        self._asked = {}                # the same -> the ends of what is under way
        self._before = {}               # the same -> the pixels known before

    def _program(self, vertex, source, name):
        program = self.renderer._build_program(vertex, _filled(source, self.rules), f"sun shadow {name}")
        return program, Locations(self.gl, program)

    # -- measuring ------------------------------------------------------
    def measure(self, matrices, light_view, count, see_through, later=False):
        """The :class:`FrameParts` of the view, or None without a picture of it.
        *later*: the view is that of the last frame and little moves in it, so what was
        measured then will do, and nobody waits for the graphics card.

        *matrices*: projection, view and their inverses; *see_through*: whether
        the frame shows parts that only its last depth has. *later*: see _measured, MOVES
        while the view changes a little from picture to picture.
        """
        proj, view, to_view, to_world = matrices
        width, height = self.gl.client_size()
        if not self._sized(width, height, see_through):
            return None
        self._draw_depths(proj, view, see_through)
        near, far = proj[14] / (proj[10] - 1.0), proj[14] / (proj[10] + 1.0)
        rules, gl = self.rules, self.gl
        gl.glDisable(GL_DEPTH_TEST)
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glBindVertexArray(self.renderer._post_vao)

        empty = rules.nothing_at(near, far)
        loc = self._first("distances", to_view, see_through, empty)
        gl.glUniform2f(loc["u_reach"], near, far)
        (seen,), _ends = self._measured("shrink 1", 1, None, later)
        if later == MOVES:
            [seen] = self._on("shrink 1", [seen])
        nearest, farthest = seen[:2]
        splits = self.ends.next(count, rules.splits(count, nearest, -farthest),
                                to_world[12:15], (-view[2], -view[6], -view[10]))

        loc = self._first("bounds", to_view, see_through, empty)
        for name, matrix in (("u_to_world", to_world), ("u_view", view),
                             ("u_sun_view", light_view)):
            gl.glUniformMatrix4fv(loc[name], 1, GL_FALSE, _floats(matrix))
        gl.glUniform3f(loc["u_eye"], *to_world[12:15])
        gl.glUniform4f(loc["u_splits"], *splits)
        gl.glUniform1f(loc["u_overlap"], rules.overlap)
        gl.glUniform1f(loc["u_plane_limit"], rules.plane_limit)
        gl.glUniform1i(loc["u_volume"], count - 1 if rules.volume else -1)
        gl.glUniform2f(loc["u_sky"], rules.sky_from, splits[count - 1])
        found, splits = self._measured("shrink all", PARTS * 2, splits, later)
        if later == MOVES:
            found = self._wider(self._on("shrink all", found))

        gl.glActiveTexture(GL_TEXTURE0)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glBindVertexArray(self.renderer.vao)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        lows = [list(found[part][:3]) for part in range(count)]
        highs = [[-v for v in found[PARTS + part][:3]] for part in range(count)]
        for x, y, z in rules.corners(matrices):
            light = [sum(light_view[4 * row + axis] * value
                         for row, value in enumerate((x, y, z, 1.0))) for axis in range(3)]
            light[2] = -light[2]
            lows[-1] = list(map(min, lows[-1], light))
            highs[-1] = list(map(max, highs[-1], light))
        boxes = tuple(map(rules.box, lows, highs)) + (None,) * (PARTS - count)
        return FrameParts(count, splits, boxes, rules.rectangles(count))

    def _sized(self, width, height, see_through):
        renderer = self.renderer
        for name in ("solid", "after")[:1 + bool(see_through)]:
            target = self.depths.get(name)
            if target is None or target[2:] != (width, height):
                if target is not None:
                    renderer._release_depth_target(target)
                self.depths[name] = target = renderer._depth_target(width, height)
            if target is None:
                self.depths.pop(name)
                return False
        sizes = []
        while True:
            width, height = -(-width // TILE), -(-height // TILE)
            sizes.append((width, height))
            if (width, height) == (1, 1):
                break
        while len(self.steps) < len(sizes):
            self.steps.append(RenderTarget(self.gl, GL_RGBA32F, PARTS * 2, has_depth=False))
        while len(self.steps) > len(sizes):
            self.steps.pop().release()
        return not any(step.ensure(*size) for step, size in zip(self.steps, sizes))

    def _draw_depths(self, proj, view, see_through):
        from gl_viewer import _mat_mul
        gl, view_proj = self.gl, _mat_mul(proj, view)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthFunc(GL_LESS)
        gl.glDepthMask(GL_TRUE)
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glBindVertexArray(self.renderer.vao)
        for name in ("solid", "after")[:1 + bool(see_through)]:
            target = self.depths[name]
            gl.glBindFramebuffer(GL_FRAMEBUFFER, target[0])
            gl.glViewport(0, 0, *target[2:])
            blit = getattr(gl, "glBlitFramebuffer", None)
            if name == "after" and blit is not None:
                # What is solid was just drawn: only the rest comes on top.
                gl.glBindFramebuffer(GL_READ_FRAMEBUFFER, self.depths["solid"][0])
                area = 0, 0, *target[2:]
                blit(*area, *area, GL_DEPTH_BUFFER_BIT, GL_NEAREST)
                gl.glBindFramebuffer(GL_FRAMEBUFFER, target[0])
                self.renderer._draw_opaque_depth(view_proj, see_through="alone")
                continue
            gl.glClear(GL_DEPTH_BUFFER_BIT)
            self.renderer._draw_opaque_depth(view_proj, see_through=name == "after")

    def _first(self, name, to_view, see_through, empty):
        """Use the program that reads the depths; returns its locations."""
        gl = self.gl
        program, loc = self.programs[name]
        gl.glUseProgram(program)
        depths = self.depths["solid"][1], self.depths["after" if see_through else "solid"][1]
        for unit, (sampler, texture) in enumerate(zip(("u_depth", "u_after"), depths)):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(loc[sampler], unit)
        gl.glUniformMatrix4fv(loc["u_to_view"], 1, GL_FALSE, _floats(to_view))
        gl.glUniform1f(loc["u_empty"], empty)
        return loc

    def _measured(self, name, count, ends, later):
        """``(_shrunk's pixels, the *ends* they were measured for)``: of now, or *later*
        the latest the card has, asking for the next."""
        readers = self._readers.get(name)
        if not later or name not in self._known:
            for reader in readers or ():
                reader.forget()
            self._known[name] = self._shrunk(name, count), ends
            self._before.pop(name, None)
            return self._known[name]
        if readers is None:
            readers = self._readers[name] = [
                gl_readback.Readback(self.gl, 1, 1) for _ in range(count)]
        if readers[-1].under_way:       # the one asked for last: the others are there too
            last = readers[-1].answer()
            if last is None:
                return self._known[name]
            pixels = [tuple(reader.answer() or ()) for reader in readers[:-1]]
            if all(pixels):
                self._before[name] = self._known[name][0]
                self._known[name] = [*pixels, tuple(last)], self._asked[name]
        self._shrink(name, count)
        for index, reader in enumerate(readers):
            self.gl.glReadBuffer(GL_COLOR_ATTACHMENT0 + index)
            reader.ask()
        self._asked[name] = ends
        return self._known[name]

    def _on(self, name, pixels):
        """*pixels* (each the least of something, so all grows downwards) as they will be when
        they are shown, if they go on as they did last."""
        before = self._before.get(name)
        if before is None or len(before) != len(pixels):
            return pixels
        return [tuple(now - AHEAD * max(0.0, old - now) if max(abs(now), abs(old)) < FAR_OFF
                      else now for now, old in zip(one, other))
                for one, other in zip(pixels, before)]

    @staticmethod
    def _wider(found):
        """*found* (the low ends of all parts, then the high ones negated), SLACK wider."""
        def out(one, other):
            wide = -one - other
            return one - SLACK * wide if 0.0 < wide < FAR_OFF else one
        lows, highs = found[:PARTS], found[PARTS:]
        return [tuple(map(out, one, other)) for one, other in
                (*zip(lows, highs), *zip(highs, lows))]

    def _shrunk(self, shrink, count):
        """Draw with the program in use, shrink to one pixel and read it."""
        self._shrink(shrink, count)
        gl, found = self.gl, []
        for index in range(count):
            pixel = (ctypes.c_float * 4)()
            gl.glReadBuffer(GL_COLOR_ATTACHMENT0 + index)
            gl.glReadPixels(0, 0, 1, 1, GL_RGBA, GL_FLOAT, pixel)
            found.append(tuple(pixel))
        return found

    def _shrink(self, shrink, count):
        """Draw with the program in use and shrink that to one pixel."""
        from gl_viewer import BONE_TEXTURE_UNIT
        gl = self.gl
        for index, step in enumerate(self.steps):
            if index:
                program, loc = self.programs[shrink]
                gl.glUseProgram(program)
                for picture in range(count):
                    # The bone palette stays in its slot for the whole frame.
                    unit = picture + (picture >= BONE_TEXTURE_UNIT)
                    gl.glActiveTexture(GL_TEXTURE0 + unit)
                    gl.glBindTexture(GL_TEXTURE_2D, self.steps[index - 1].colors[picture])
                    gl.glUniform1i(loc["u_from[%d]" % picture], unit)
            gl.glBindFramebuffer(GL_FRAMEBUFFER, step.fbo)
            step.draw_to(*range(count))
            gl.glViewport(0, 0, *step.shape[:2])
            gl.glDrawArrays(GL_TRIANGLES, 0, 3)

    # -- drawing --------------------------------------------------------
    def draw_map(self, frame, light_view, shadow_rules):
        """Draw the parts of *frame* into the map; False when it has none."""
        from gl_viewer import _mat_mul
        gl, size = self.gl, self.rules.map_size
        if self.map is None:
            self.map = self.renderer._sun_map_target(size)
            if self.map is None:
                self.log("no room for the sun shadow map", level="WARN", size=size)
                return False
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.map[0])
        gl.glViewport(0, 0, size, size)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthFunc(GL_LESS)
        gl.glDepthMask(GL_TRUE)
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glClear(GL_DEPTH_BUFFER_BIT)
        gl.glBindVertexArray(self.renderer.vao)
        for box, (left, top, width, height) in zip(frame.boxes, frame.pieces):
            if box is None:
                continue
            gl.glViewport(int(left * size), int(top * size), int(width * size), int(height * size))
            self.renderer._draw_opaque_depth(
                _mat_mul(box.projection(), light_view), shadow_rules, flatten=True)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        return True

    def bind(self, loc, frame, view, light_view, shadow_rules, height):
        """Set GLSL's uniforms in the program in use."""
        gl = self.gl
        places, ranges = [], []
        for part in range(PARTS):
            box = frame.boxes[part]
            if box is None:     # nothing of the picture lies in it
                places += (0.0,) * 4
                ranges += (0.0, 1.0, 1.0, frame.splits[part])    # lit: nothing is nearer
                continue
            places += (box.left, box.top, 1.0 / box.width, 1.0 / box.height)
            ranges += (box.near, box.far, shadow_rules.depth_bias(box), frame.splits[part])
        pieces = [v for piece in frame.pieces for v in piece]
        pieces += (0.0,) * (4 * PARTS - len(pieces))
        gl.glUniformMatrix4fv(loc["u_sun_view"], 1, GL_FALSE, _floats(light_view))
        gl.glUniform4f(loc["u_sun_ahead"], -view[2], -view[6], -view[10], -view[14])
        for name, values in (("u_sun_place", places), ("u_sun_piece", pieces),
                             ("u_sun_range", ranges)):
            gl.glUniform4fv(loc[name], PARTS, _floats(values))
        gl.glUniform1f(loc["u_sun_overlap"], self.rules.overlap)
        gl.glUniform1i(loc["u_sun_mixed"], self.rules.mixed(frame.count))
        (width, rows), words = self.noise
        gl.glUniform4uiv(loc["u_sun_noise"], NOISE_ROWS, words)
        gl.glUniform3i(loc["u_sun_noise_size"], width, rows, height)
        gl.glUniform1i(loc["u_sun_parts"], frame.count)

    def destroy(self):
        for step in self.steps:
            step.release()
        for target in self.depths.values():
            self.renderer._release_depth_target(target)
        if self.map is not None:
            self.renderer._release_depth_target(self.map)
        for program, _loc in self.programs.values():
            self.gl.glDeleteProgram(program)
        for reader in (one for own in self._readers.values() for one in own):
            reader.destroy()
        self._readers, self._known = {}, {}
        self.steps, self.depths, self.map, self.programs = [], {}, None, {}


def fits(rules, noise):
    """Whether the shaders here have room for *rules* and the *noise*."""
    return bool(rules and noise and rules.parts == PARTS
                and len(noise.texels) <= NOISE_ROWS * 16)


def _packed(noise):
    texels = bytes(noise.texels).ljust(NOISE_ROWS * 16, b"\0")
    return noise.size, (ctypes.c_uint * (NOISE_ROWS * 4)).from_buffer_copy(texels)
