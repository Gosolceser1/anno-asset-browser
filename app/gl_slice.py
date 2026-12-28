"""The slicing plane and the round hole on the graphics card.

The vertex programs tell the card how far each corner is inside what stays
(live_ground.GLSL), and the card cuts the triangles there. All meshes are drawn at
one place (GLViewer._draw_geometry), so the picture, the shadows, the depth and the
clicks are cut alike. A ball does not cut a triangle straight, so every fragment
program that draws meshes asks for each pixel whether it is in the hole (HOLE_GLSL).
"""
from __future__ import annotations

import ctypes
from contextlib import contextmanager

import burn_edge
import burn_loose
import hologram
import live_ground
from slice_hole import Hole

GL_CLIP_DISTANCE0 = 0x3000
NOTHING_CUT = (0.0, 0.0, 0.0, 1.0)
NO_HOLE = NO_FIRE = (0.0, 0.0, 0.0, 0.0)
EDGE_UNIFORM = "u_slice_edge"
GLOW_UNIFORM = "u_glow"
EDGE_PIXELS = 2.0       # how wide the line is where the plane meets a wall
HOLE_GLSL = burn_edge.SHAPE_GLSL + hologram.SHAPE_GLSL + """
uniform vec4 u_hole;            // its centre and radius (0: none, below 0: it alone is shown)
uniform vec4 u_loose[@LOOSE@];      // burn_loose.Loose: low end and radius (0: none), high end
float beside_loose(vec3 at) {
    float nearest = 1.0e9;
    for (int i = 0; i < @LOOSE@ && u_loose[i].w > 0.0; i += 2) {
        vec3 way = u_loose[i + 1].xyz - u_loose[i].xyz, from = at - u_loose[i].xyz;
        float share = clamp(dot(from, way) / max(dot(way, way), 1.0e-12), 0.0, 1.0);
        nearest = min(nearest, length(from - way * share) - u_loose[i].w);
    }
    return nearest;
}
float beside_hole(vec3 at) {    // how far a point is inside what stays
    if (u_hole.w == 0.0) return 1.0;
    float outside = distance(at, u_hole.xyz) - abs(u_hole.w);
    // Further away the ragged edge cannot reach, and the noise costs.
    if (u_burn.z > 0.0 && abs(outside) < u_burn.x + u_burn.z * SOOT_RISES)
        outside += burn_ragged(at) * u_burn.x;
    if (u_loose[0].w > 0.0) outside = min(outside, beside_loose(at));
    return u_hole.w > 0.0 ? outside : -outside;
}
""".replace("@LOOSE@", str(2 * burn_loose.MOST))


class Slice:
    """What cuts one renderer's picture: a slice_plane.Plane, a slice_hole.Hole
    or None."""

    def __init__(self, gl):
        self.gl, self.shape = gl, None
        self.exposure = 1.0         # of the picture that the fire is drawn into
        self.glow = burn_edge.Glow()
        self.scan = hologram.NONE   # the build-up that plays, whatever is cut
        self.floor = None           # the height under which nothing is drawn that has moved

    def follow(self, shape):
        """Cut with *shape* from now on; True when it is another one."""
        changed, self.shape = shape != self.shape, shape
        return changed

    def build_up(self, scan):
        """Draw the model as the hologram.Scan *scan* (None: all real) has it; True
        when more or less of it is there than before."""
        before, self.scan = self.scan, scan or hologram.NONE
        return before.top != self.scan.top

    @property
    def cuts(self):
        """Whether the meshes have to be drawn while ``cutting``."""
        return self.shape is not None or self.floor is not None

    @property
    def scans(self):
        return self.scan.band > 0.0

    @property
    def _hole(self):
        return isinstance(self.shape, Hole)

    @property
    def burns(self):
        return self._hole and self.shape.burn is not None

    def bind(self, locations):
        """Set the current program's uniforms."""
        plane, hole, burn = NOTHING_CUT, NO_HOLE, NO_FIRE
        if self._hole:
            radius = self.shape.radius
            hole = (*self.shape.centre, -radius if self.shape.only else radius)
            if self.burns:
                burn = (*self.shape.burn, self.exposure)
        elif self.shape is not None:
            plane = self.shape
        self.gl.glUniform4f(locations[live_ground.SLICE_UNIFORM], *plane)
        self.gl.glUniform4f(locations[live_ground.FLOOR_UNIFORM], self.floor or 0.0,
                            float(self.floor is not None), 0.0, 0.0)
        self.gl.glUniform4f(locations[live_ground.HOLE_UNIFORM], *hole)
        if self.scans and burn == NO_FIRE:
            burn = (0.0, 1.0, 0.0, self.exposure)       # scene_light asks for that
        self.gl.glUniform4f(locations[live_ground.BURN_UNIFORM], *burn)
        for uniform, values in ((live_ground.SCAN_UNIFORM, self.scan.front),
                                (live_ground.SCAN_WAY_UNIFORM, self.scan.way),
                                (live_ground.SCAN_LOOK_UNIFORM, self.scan.look)):
            self.gl.glUniform4f(locations[uniform], *values)
        loose = [0.0] * (8 * burn_loose.MOST)
        if self._hole:
            for number, (low, high, wide, _starts) in enumerate(self.shape.loose):
                loose[8 * number:8 * number + 8] = *low, wide, *high, 0.0
        self.gl.glUniform4fv(locations[live_ground.LOOSE_UNIFORM], 2 * burn_loose.MOST,
                             (ctypes.c_float * len(loose))(*loose))

    @contextmanager
    def whole(self, locations):
        """What the current program draws meanwhile is not cut."""
        shape, self.shape = self.shape, None
        floor, self.floor = self.floor, None
        scan, self.scan = self.scan, hologram.NONE
        self.bind(locations)
        try:
            yield
        finally:
            self.shape, self.floor, self.scan = shape, floor, scan
            self.bind(locations)

    @contextmanager
    def cutting(self):
        """The meshes that are drawn meanwhile are cut."""
        clips = [GL_CLIP_DISTANCE0 + clip for clip, on in (
            (live_ground.SLICE_CLIP, self.shape is not None and not self._hole),
            (live_ground.FLOOR_CLIP, self.floor is not None)) if on]
        for clip in clips:
            self.gl.glEnable(clip)
        try:
            yield
        finally:
            for clip in clips:
                self.gl.glDisable(clip)
