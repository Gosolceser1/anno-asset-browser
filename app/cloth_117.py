"""Anno 117's own part of the cloth simulation (cloth.py): its numbers, its
passes, the space of its particles and what the cloth hangs on.

PROVEN in Anno117.exe (addresses of the analysed copy; the installed build has
the same instructions elsewhere, found by their bytes):

* step 0x14230fae0, once a frame of at most 66 ms (0x14ab9c220): at least four
  relaxation passes, int(1.3 ** level * 3 - 1) of them when that is more;
* the particles live in the cloth's own space, unscaled: cloth.fx places them
  with cCurrClothWorldMtx afterwards. 0x14230dc40 turns gravity and wind into
  that space and gives them back their length;
* the wind 0x1425322c0 comes from the session's weather (weather_117). A cloth
  that blows by itself (sail_steps_117) instead has one along its
  LocalWindDirection, 0x1451d82d0 (cosine) and 0x1451d87d0 (sine) of that angle
  at 0x14231c378, and no gravity (0x14253250d to 0x14253263a);
* the levels near the camera: 0x14abac3a0 and 0x14230ac20;
* above a limit for all cloths together (0x14ab9c466: the passes of a level times its
  edges, +0x180, which the step goes over) every one of them goes down a level;
* behind the pins come the colliders (cloth_colliders), which keep a margin:
  half the longest edge, at most 0.25 / 1.3 ** (level - 1); a plane keeps none.
"""
from __future__ import annotations

import math
import struct
from typing import NamedTuple

import cloth
import cloth_colliders
import cloth_solver
import engine_runtime
import exe_instructions
import plant_wind_117
import sail_steps_117
import weather_117
from cloth import ClothMesh, ClothParams  # noqa: F401 - what viewer_cloth asks a game for
from cloth_sharing_117 import leaders  # noqa: F401 - the same

GAME = "117"
_ANY = "????????"
_PASSES = (f"c5fb1005{_ANY}c5f057c9c5f32a8bc8000000e8{_ANY}c5fb590d{_ANY}c5f35c05{_ANY}"
           f"c4e1fb2cc083f8??7e0cffc885c00f8e{_ANY}eb05b8{_ANY}448be8")
# Runs of code whose layouts name the ends of the loads that are read.
_LOADS = {
    ("half",): exe_instructions.Instruction(
        f"c578294888c57829642470c57a1025{_ANY}4532ff", 0x142310C55, ((19, 4),)),
    ("reset_residual",): exe_instructions.Instruction(
        f"c5fa1083cc00000049c1e6054c03b350010000c5f82f05{_ANY}488b3cc8",
        0x142310DFE, ((27, 4),)),
    ("tether_slack",): exe_instructions.Instruction(
        f"c578297c2440c57a103d{_ANY}4c8bf1488bb310010000458bfc438b04be4b8d2c7f",
        0x142311050, ((14, 4),)),
    ("pass_growth", "pass_share", "pass_less"): exe_instructions.Instruction(
        _PASSES, 0x14231113F, ((8, 8), (33, 8), (41, 8))),
    ("ease_rate", "ease"): exe_instructions.Instruction(
        f"c5f2590d{_ANY}c5fa1005{_ANY}e8{_ANY}4531c0c5f828e0443903764c4c8b0f488b9610010000",
        0x14A444EA8, ((8, 4), (16, 4))),
    ("margin_growth", "most_margin"): exe_instructions.Instruction(
        f"8b83c8000000c5fa1005{_ANY}c59a59b718020000c5f057c9c4e1f22ac8c4c1725cce"
        f"e8{_ANY}488b8bd8000000498bec488b83e0000000c5fa100d{_ANY}",
        0x14231190C, ((14, 4), (66, 4))),
    ("clear",): exe_instructions.Instruction(
        f"c57a105c2430c578296c2450c57a102d{_ANY}6666660f1f840000000000c5fa1003",
        0x142314D91, ((20, 4),)),
    ("drift", "wave_x", "wind_scale"): exe_instructions.Instruction(
        f"8b412cc4e1fa2ac0c5fa59c6c5fa5935{_ANY}c5fa11842408010000c5f25e05{_ANY}"
        f"c5fa58c6e8{_ANY}c5f85405{_ANY}c4c11a59cdc57a1025{_ANY}"
        "c4c17259d4c5fa59c2c5fa11842410010000", 0x142533811, ((20, 4), (37, 4), (67, 4))),
    ("wave_z",): exe_instructions.Instruction(
        f"c5f96ec3c5fa5e05{_ANY}c5fa58c6e8{_ANY}c4c1782ff8c5f85405{_ANY}",
        0x14253387E, ((12, 4),)),
    ("gust_pace", "gust_power", "beat_pace", "beat_power", "gust_share"):
        exe_instructions.Instruction(
            f"c5c25905{_ANY}c5ea58d9c5f96eebc5da59d5c5e258e2c5da58c0e8{_ANY}c5f85405{_ANY}"
            f"c5fa100d{_ANY}e8{_ANY}c5f828f0c5c25905{_ANY}e8{_ANY}c5f85405{_ANY}"
            f"c5fa100d{_ANY}e8{_ANY}c4c13a5caee8000000c5ca59c8c5f2590d{_ANY}c4c17258c6",
            0x1425338DF, ((8, 4), (49, 4), (66, 4), (87, 4), (113, 4))),
    ("own_strength",): exe_instructions.Instruction(
        f"c44178295388c57a1015{_ANY}c57829742440c57a1035{_ANY}c5f857c0c4e1fa2ac0",
        0x142533466, ((14, 4),)),
    ("own_pace", "own_power", "own_beat_pace", "own_beat_power"): exe_instructions.Instruction(
        f"c5fa59fec5c25905{_ANY}e8{_ANY}c5fa100d{_ANY}e8{_ANY}c5f828f0c5c25905{_ANY}e8{_ANY}"
        f"c5fa100d{_ANY}e8{_ANY}c5ca59c8c4c12a5986d4000000",
        0x142533696, ((12, 4), (25, 4), (42, 4), (55, 4))),
    ("fade_start", "fade_span", "faded"): exe_instructions.Instruction(
        f"c5825c05{_ANY}c5fa5e0d{_ANY}c5ba5fc1c4c17a5dd6c58a5ccac5f25905{_ANY}c5fa58da",
        0x14253399D, ((8, 4), (16, 4), (37, 4))),
    ("finest",): exe_instructions.Instruction(
        f"c5f829b424f0000000c5fa1035{_ANY}c5f829bc24e0000000c5fa103d{_ANY}"
        f"c578298424d0000000c57a1005{_ANY}c578298c24c0000000c578299424b0000000c57a1015{_ANY}",
        0x14ACF7278, ((77, 4),)),
    ("edge_growth", "longest_edge"): exe_instructions.Instruction(
        f"c5f057c9c5f22ac9c5fa1005{_ANY}e8{_ANY}c5fa100d{_ANY}c5f25ef0",
        0x14230BDC0, ((16, 4), (29, 4)))}
_LONGEST_FRAME = exe_instructions.Instruction(
    f"c78520020000{_ANY}4889e9e8{_ANY}", 0x14ACD624C, "<6xI")       # milliseconds
_STEP_LIMIT = exe_instructions.Instruction(
    "c5f82874247081fe????????7636488b8df0010000", 0x14ACD6350, "<8xI9x")
_LEAST_PASSES = exe_instructions.Instruction(_PASSES, 0x14231113F, "<48xb15xI")
_CACHE = {}
_UNTURNED = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))


class Numbers(NamedTuple):
    rules: cloth.Rules
    pass_growth: float
    pass_share: float
    pass_less: float
    few_passes: int         # up to this many ...
    least_plain: int        # ... this many run before the measuring one
    margin_growth: float
    most_margin: float
    clear: float
    finest: float
    edge_growth: float
    longest_edge: float
    step_limit: int         # edges times passes of all cloths together
    own_wind: cloth.OwnWind


def numbers(install_root=None):
    """The :class:`Numbers` of the installed exe, or None (reported once)."""
    root = engine_runtime.installed_root(GAME, install_root)
    if root not in _CACHE:
        _CACHE[root] = _load(root)
    return _CACHE[root]


def _load(root):
    path = engine_runtime.executable_path(GAME, root)
    executable = engine_runtime.GameExecutable.open(path)
    if executable is None:
        _not_found("Anno117.exe", path=path or "")
        return None
    found = {}
    for names, run in _LOADS.items():
        raw = exe_instructions.loads(executable, names[0], run, _not_found)
        if raw is None:
            return None
        found.update(zip(names, (struct.unpack("<d" if len(value) == 8 else "<f", value)[0]
                                 for value in raw)))
    frame = exe_instructions.operands(executable, "longest_frame", _LONGEST_FRAME, _not_found)
    least = exe_instructions.operands(executable, "least_passes", _LEAST_PASSES, _not_found)
    limit = exe_instructions.operands(executable, "step_limit", _STEP_LIMIT, _not_found)
    if None in (frame, least, limit):
        return None
    found.update(step_limit=limit[0], longest_frame=frame[0] / 1000.0,
                 few_passes=least[0], least_plain=least[1])
    rules = cloth.Rules(**{name: found.pop(name) for name in cloth.Rules._fields})
    own_wind = cloth.OwnWind(*(found.pop(f"own_{name}") for name in cloth.OwnWind._fields))
    return Numbers(rules, own_wind=own_wind, **found)


def _not_found(name, **fields):
    engine_runtime._log("cloth", f"Anno 117 cloth number {name} NOT FOUND; "
                        "cloth stays still", level="WARN", code="NF-CLOTH-117",
                        name=name, **fields)


def ambient_wind(seconds):
    """The wind of the session *seconds* into the view, or None."""
    return cloth.wind_vector(weather_117.SESSION, seconds,
                             plant_wind_117.ambient_wind_strength(GAME))


def edge_limits(install_root=None) -> tuple[float, ...]:
    """Longest edge of level 1, 2, ... finest; empty (NF) without the exe."""
    n = numbers(install_root)
    return () if n is None else tuple(
        n.longest_edge / n.edge_growth ** step for step in range(int(n.finest)))


def relax_passes(level: int) -> int:
    n = numbers()
    passes = int(n.pass_growth ** level * n.pass_share - n.pass_less)
    return (n.least_plain if passes <= n.few_passes else passes - 1) + 1


def _place(matrix):
    return cloth_solver.Place(matrix, _inverse(cloth.linear_rows(matrix)))


counted_passes = relax_passes       # what step_limit counts of a level


def step_limit():
    """The most that all cloths together may cost (edges times counted_passes), or None."""
    n = numbers()
    return n and n.step_limit


class _Placed:
    """What is shown of a cloth in its own space, at its *_place* in the view."""

    in_view_space = False
    vertex_positions = cloth.ClothState.vertex_positions
    vertex_normals = cloth.ClothState.vertex_normals

    def particles(self):
        return self._place.of(self.solver)

    def show(self, corners, stride, data):
        self.solver.show(self._place, corners, stride, data)


class SharedState(_Placed):
    """One more piece of cloth that shows the *simulation* of another."""

    def __init__(self, simulation, matrix):
        self.simulation = simulation
        self.mesh, self.solver = simulation.mesh, simulation.solver
        self._place = _place(matrix)


class ClothState(_Placed, cloth.ClothState):
    """One running simulation of 117 cloth, in the cloth's own space.

    *matrix* is the glTF 4x4 that places the cloth in the view; the wind and the
    origin are the game's, so a view with x mirrored (*mirrored*) is turned back.
    *own_wind*: it blows by itself, which its file has to allow as well.
    """

    relax_passes = staticmethod(relax_passes)

    def __init__(self, mesh, params, matrix, mirrored=False, colliders=(), own_wind=False):
        found = numbers()
        if found is None:
            raise ValueError("Anno 117 cloth numbers NOT FOUND")
        self.rules = found.rules
        self._own_wind = found.own_wind if own_wind and params.allow_local_wind else None
        side = -1.0 if mirrored else 1.0
        view = cloth.linear_rows(matrix)
        longest = math.sqrt(max(mesh.rest_len2, default=0.0))
        margin = cloth_colliders.margin(longest, found.rules.half, found.margin_growth,
                                        found.most_margin, mesh.level)
        super().__init__(mesh, params, tuple((row[0] * side, row[1], row[2]) for row in view),
                         (matrix[12] * side, matrix[13], matrix[14]),
                         cloth_colliders.prepared(colliders, margin, found.clear))
        self._to_own = _inverse(self.linear)
        self._place = _place(matrix)

    @classmethod
    def placed(cls, mesh, part, mirrored):
        """The state of a viewer_cloth *part*."""
        return cls(mesh, ClothParams.from_record(part["sim"]), part["matrix"], mirrored,
                   part["sim"].get("colliders") or (),
                   part["sim"].get(sail_steps_117.OWN_WIND, False))

    def share(self, part):
        """What the viewer_cloth *part* shows of this simulation, which from now
        on runs unturned (cloth_sharing_117)."""
        self.linear = self._to_own = _UNTURNED
        return SharedState(self, part["matrix"])

    def forces(self, dt, wind):
        return (super().forces(dt, wind) if self._own_wind is None
                else self.forces_of(dt, self._own_wind))

    def _own(self, vector):
        turned = _times(vector, self._to_own)
        length = math.hypot(*turned)
        if length <= 0.0:
            return vector
        share = math.hypot(*vector) / length
        return tuple(value * share for value in turned)


def _times(vector, rows):
    return tuple(sum(vector[k] * rows[k][axis] for k in range(3)) for axis in range(3))


def _inverse(rows):
    """The inverse of a 3x3 (row vectors)."""
    a, b, c = rows
    size = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (
        b[0] * c[1] - b[1] * c[0])
    if size == 0.0:
        raise ValueError("cloth placed with no size")
    return tuple(tuple(value / size for value in row) for row in (
        (b[1] * c[2] - b[2] * c[1], a[2] * c[1] - a[1] * c[2], a[1] * b[2] - a[2] * b[1]),
        (b[2] * c[0] - b[0] * c[2], a[0] * c[2] - a[2] * c[0], a[2] * b[0] - a[0] * b[2]),
        (b[0] * c[1] - b[1] * c[0], a[1] * c[0] - a[0] * c[1], a[0] * b[1] - a[1] * b[0])))
