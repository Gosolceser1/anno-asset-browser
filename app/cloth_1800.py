"""Anno 1800's own part of the cloth simulation (cloth.py): its numbers, its
passes and its wind of a moving object.

Docs: ANNO1800-04-RDM-MESH-SKELETON.md section 8 (``CClothManager``; the step
order is 8.4). The constants and the vertex-colour rule come from the
anno-editor port of the same solver (formats/src/cloth.rs, traced in the 117
exe; the 1800 section 8 shows the same step, the same 66 ms cap and the same pin
and LOD records). Checked against the 1800 exe (Anno1800.exe.bndb): colour
decode sub_141c7ea10, step sub_141c850e0, Verlet sub_141c830a0, pass
sub_141cf0d80, apply sub_141c83590, wind sub_141d86930, reset sub_141c84da0.

Behind the pins the step pushes the particles out of what the cloth hangs on
(cloth_colliders). The margin it keeps, 0x141c85842: half the longest edge (+0x218,
written at 0x14f90ca20), at most 0.25 / 1.3 ** (level - 1); a plane keeps none.

The viewer simulates 1800 cloth in its own (package) space: positions arrive
already placed, as the game's are (reset puts rest x bind matrix). Forces keep
their length whatever the placement's scale.
"""
from __future__ import annotations

import math

import cloth
import cloth_colliders
import engine_runtime
import plant_wind_1800
import weather_1800
from cloth import (  # noqa: F401 - the names this module had before cloth.py
    GROUP, GROUP_STEP, PINNED, ROPE_KEEP, ROPE_MERGE, TEAR, ClothMesh, ClothParams,
    leaders, vertex_flags)
from cloth_levels_1800 import (  # noqa: F401 - what viewer_cloth asks a game for
    edge_limits, step_limit)

LOD = 0                    # the authored mesh; finer levels split its edges
MAX_DT = 0.066             # the game caps a frame at 66 ms (UpdateLOD 0x42)
RESET_RESIDUAL = 0.2       # a step whose residual passes this restarts at rest
TETHER_SLACK = 1.2         # pulled back past 1.2 x the path to the pin
GLOBAL_WIND_SCALE = 0.05   # world wind to per-frame force

RULES = cloth.Rules(
    longest_frame=MAX_DT, reset_residual=RESET_RESIDUAL, tether_slack=TETHER_SLACK,
    half=0.5, ease=0.5, ease_rate=30.0,
    drift=0.2, wave_x=3.0, wave_z=11.0, wind_scale=GLOBAL_WIND_SCALE,
    gust_pace=0.8, gust_power=16, beat_pace=5.0, beat_power=2, gust_share=0.4,
    # Full forces up to 1/30 s, 0.2 of them at 0.1 s.
    fade_start=0.1, fade_span=-1.0 / 15.0, faded=0.2)
OWN_WIND = cloth.OwnWind(strength=0.2, pace=0.8, power=16, beat_pace=5.0, beat_power=2)
_HOLDS = {      # of the colliders: the load of each number
    "margin_growth": (0x141C8584A, "f30f1005"),
    "most_margin": (0x141C85866, "f30f100d"),
    "clear": (0x141C89181, "f3440f1035")}
_HOLD_CACHE = {}


def hold_numbers(install_root=None):
    """The numbers of _HOLDS from the installed exe, or None (reported)."""
    root = install_root or engine_runtime.installed_root("1800")
    if root not in _HOLD_CACHE:
        reader = engine_runtime.open_reader("1800", root)
        found = {name: reader.rip_float(*load, f"ClothCollider {name}")
                 for name, load in _HOLDS.items()}
        _HOLD_CACHE[root] = None if None in found.values() else found
    return _HOLD_CACHE[root]


def _colliders(shapes, mesh, matrix):
    """What a cloth hangs on, where the placed cloth is; nothing without the exe's numbers."""
    numbers = hold_numbers() if shapes else None
    if numbers is None:
        return ()
    size = math.hypot(*matrix[:3])          # the edges of *mesh* are placed ones
    edge = math.sqrt(max(mesh.rest_len2, default=0.0)) / size
    margin = cloth_colliders.margin(edge, RULES.half, numbers["margin_growth"],
                                    numbers["most_margin"], mesh.level)
    return [shape.placed(matrix)
            for shape in cloth_colliders.prepared(shapes, margin, numbers["clear"])]


def ambient_wind(seconds):
    """The wind of the session *seconds* into the view, or None."""
    return cloth.wind_vector(weather_1800.SESSION, seconds,
                             plant_wind_1800.ambient_wind_strength("1800"))


def relax_passes(lod: int = LOD) -> int:
    """Jacobi passes per step at ``lod``, the last one measuring.

    1800 sim step sub_141c850e0: ``n = int(1.3 ** lod * 3 - 1)``; it runs
    ``n - 2`` plain passes when ``n > 2``, then one measuring pass. So LOD 0
    and 1 relax once per frame.
    """
    return max(0, int(1.3 ** lod * 3 - 1) - 2) + 1


def counted_passes(level):
    """The passes of *level* as step_limit counts them: with the one that does not run."""
    return relax_passes(level) + 1


class ClothState(cloth.ClothState):
    """One running simulation of 1800 cloth, in the viewer's space.

    The game rotates both forces into cloth space and rescales them to their own
    length (sub_141c830a0), so a scaled placement changes no force.
    """

    rules = RULES
    relax_passes = staticmethod(relax_passes)

    def __init__(self, mesh, params, linear=((1, 0, 0), (0, 1, 0), (0, 0, 1)),
                 origin=(0.0, 0.0, 0.0), local_wind=False, colliders=()):
        super().__init__(mesh, params, linear, origin, colliders)
        # Blow along LocalWindDirection without gravity: only while the object
        # moves along a path (state flag 0x10000, set by CPropertyWalking's
        # start 0x140dde2e0 and cleared by its finish 0x140dddfe0).
        self.local_wind = bool(local_wind) and params.allow_local_wind

    @classmethod
    def placed(cls, mesh, part, mirrored):
        """The state of a viewer_cloth *part*."""
        matrix = part["matrix"]
        return cls(mesh, ClothParams.from_record(part["sim"]),
                   linear=cloth.linear_rows(matrix), origin=matrix[12:15],
                   colliders=_colliders(part["sim"].get("colliders"), mesh, matrix))

    def forces(self, dt, wind):
        return self.forces_of(dt, OWN_WIND) if self.local_wind else super().forces(dt, wind)
