"""What the first picture of a model needs, worked out before it is shown.

All of it depends on the model alone, or on how a viewer looks at it when it
opens. The loading thread calls ``prepare``; the viewer takes what is there and
works out the rest itself, which on a wonder with its crowd held the window for
15 seconds.
"""
from __future__ import annotations

import time
from types import SimpleNamespace

import crowd_start
import gl_viewer
import ground_control
import mesh_viewer


class _Unshown:
    """A viewer of *model* as it is right after it opened, without a window."""

    _gl = unit_eye = None
    game_lighting = None        # the browser sets it once the viewer is there
    problem = None              # what went wrong while it was posed (whole_extent)
    yaw, pitch = mesh_viewer.FIRST_YAW, mesh_viewer.FIRST_PITCH

    def __init__(self, model, animation, timing, world):
        self.model, self.animation, self.animation_timing = model, animation, timing or {}
        self.studio_world = SimpleNamespace(get=lambda: world)
        self._light_by_time = {}

    def measure(self):
        """Leave the extent on the model, and what its people are posed with. Without
        the pose the extent would be that of the model at rest, which the viewer must
        not take for the real one."""
        if getattr(self.animation, "is_package", False):
            self._pose_tables()
            self.model.pose_tables_made = self._pose_tables_made
        self.whole_extent()
        if self.problem is not None:
            self.model.known_extent = None
            raise self.problem

    whole_extent = mesh_viewer.MeshViewer.whole_extent
    _posed_extent = mesh_viewer.MeshViewer._posed_extent
    _pose_at = mesh_viewer.MeshViewer._pose_at
    _pose_tables = mesh_viewer.MeshViewer._pose_tables
    _loop_poses = mesh_viewer.MeshViewer._loop_poses
    _loop_seconds = mesh_viewer.MeshViewer._loop_seconds
    _step_package = mesh_viewer.MeshViewer._step_package
    _eye_of_sizes = mesh_viewer.MeshViewer._eye_of_sizes
    motion_context = mesh_viewer.MeshViewer.motion_context
    is_night = mesh_viewer.MeshViewer.is_night
    day_share = mesh_viewer.MeshViewer.day_share
    lighting_now = mesh_viewer.MeshViewer.lighting_now


def prepare(model, animation=None, timing=None, world="", cancelled=lambda: False,
            failed=lambda step, exc: None):
    """Leave on *model*, which no viewer shows, what its first picture needs.
    *world*: the name of the world it opens in; *failed* gets the name of a step
    that raised, which the viewer then does itself. Returns the milliseconds
    that each step took."""
    def bounds():
        if getattr(model, "uv_bounds", None) is None:
            model.uv_bounds = mesh_viewer.texture_bounds(model)

    def corners():
        if getattr(model, "upload_data", None) is None:
            model.upload_data = gl_viewer.upload_data(model)

    steps = (("texture bounds", bounds),
             ("people", lambda: crowd_start.of(model)),
             ("ground", lambda: ground_control.keep_reach(model)),
             ("camera", _Unshown(model, animation, timing, world).measure),
             ("corners", corners))
    took = {}
    for name, step in steps:
        if cancelled():
            break
        started = time.perf_counter()
        try:
            step()
        except Exception as exc:  # noqa: BLE001 - the viewer does this step itself
            failed(name, exc)
        took[name] = round((time.perf_counter() - started) * 1000)
    return took
