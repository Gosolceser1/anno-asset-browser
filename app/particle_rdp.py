"""Anno 1800 baked particle effects (``.rdp``): reader and frame sampler.

An ``.rdp`` is not a set of emitter rules but a finished simulation stored
tick by tick: every particle has a first and last frame and, for each frame
it lives, a position, rotation, size and colour. The header and materials
are short-closed XML (``<Name>text</>``); the arrays are ``CDATA[`` + a u32
length + raw bytes + ``]``.

Ported from the user's Rust reader (anno-editor ``formats/src/rdp.rs``),
which round-trips every shipped 117 and 1800 effect byte for byte, and
checked here against all 307 1800 effects (docs/shared/engine/game-data-scan.md). The
sampler mirrors the 1800 vertex shader ``data/shaders/fx/particle.fx``:
two neighbouring frames blended, particles born on one frame spread over
it, looped effects wrapping.

Only what drawing needs is decoded; the writer half of the Rust module is
not ported. Anno 117 effects parse the same way (all 417 shipped ones);
how 117 draws them differently lives in particle_117.
"""
from __future__ import annotations

import math
import struct
from array import array
from dataclasses import dataclass, field

# 1/32767 as the game multiplies a stored position by it.
POSITION_UNIT = 0.000_030_518_51
# The game raises a smaller extent to this on load.
MIN_EXTENT = 0.000_001
ANGLE_UNIT = 2.0 * math.pi / 255.0
# The born texture stores the start frame in a byte.
MAX_FRAMES = 256

CDATA = b"CDATA["
CLOSE = b"</>"

# Header fields the game's loader insists on; without one it drops the effect.
REQUIRED = ("FrameCount", "FrameTime", "Looped", "ParticleCount", "SelfOcclusion",
            "Lighting", "MaxScale", "TotalTickCount", "Materials", "P_Starts",
            "P_Ends", "P_Materials", "T_Positions", "T_Rotations", "T_Scales",
            "T_Colors")


class RdpError(ValueError):
    """The bytes are not an effect the game would load."""


@dataclass
class Material:
    """One ``<Material>``: how its particles are drawn. Defaults are the
    game's for a field the file leaves out."""
    order: int = 0
    # Colour multiplier 1 + (0.07 b)^2.2 (functions_particle.fxh
    # ApplyColorBoostFactor reads it precomputed).
    color_boost: int = 0
    # 0 keeps the quad's own turn, 1 faces the camera, 2 faces it upright.
    view_aligned: int = 0
    additive: bool = False
    refractive: bool = False
    wave_particle: bool = False
    churn_particle: bool = False
    disable_view_angle_fade: bool = False
    # -1: no flipbook, show ``crop`` of the atlas; 0: play once over each
    # particle's life; > 0: loop at this many frames per second.
    movie_fps: float = -1.0
    crop: tuple = (0.0, 0.0, 1.0, 1.0)
    line_type: int = 0          # 1 marching line, 2 trail (particle_lines)
    line_length: float = 0.0    # of the run a marching line reaches back
    line_tiling: float = 0.0    # how often it repeats its picture
    center_offset: tuple = (0.0, 0.0)
    movie_tex_path: str = ""
    movie_norm_path: str = ""      # the flipbook's normal map (particle_normal)
    albedo_ramp_path: str = ""
    emissive_ramp_path: str = ""
    # Anno 117 6-way light maps of a flipbook (particle_117).
    lightmap_rtbk_path: str = ""
    lightmap_lbtf_path: str = ""
    # Anno 117: where a flipbook's picture moves from frame to frame, and how far.
    motion_path: str = ""
    motion_multiplier: float = 1.0     # 0x14262e540
    distance_fade: bool = False
    opaque: bool = False

    @property
    def boost(self) -> float:
        return 1.0 + (self.color_boost * 0.07) ** 2.2

    @property
    def draws_colour(self) -> bool:
        """False for materials that add no colour of their own: refraction
        bends what is behind, wave/churn particles draw into the water."""
        return not (self.refractive or self.wave_particle or self.churn_particle)

    @property
    def bends_scene(self) -> bool:
        """True for refractive materials (particle_refraction)."""
        return self.refractive and not (self.wave_particle or self.churn_particle)


@dataclass
class Rdp:
    """A baked effect. Ticks are particle-major: particle ``p`` owns
    ``life(p)`` consecutive ticks, one per frame from ``starts[p]`` to
    ``ends[p]`` inclusive, wrapping past ``frame_count - 1`` to frame 0."""
    frame_count: int
    frame_time: float          # milliseconds before the cfg's TimeScale
    looped: bool
    lighting: bool
    max_scale: float
    center: tuple
    extents: tuple
    texture_path: str
    materials: list
    starts: list
    ends: list
    particle_materials: bytes
    positions: list            # per tick, object space metres
    rotations: list            # per tick, three angles (radians)
    scales: list               # per tick, quad width / depth / height
    colors: list               # per tick, RGBA 0..1
    # Header SelfOcclusion: non-additive materials darken toward the side of
    # the effect facing away from the sun (functions_particle.fxh
    # GetSelfOcclusion). The file's T_Occlusion / MaxSH are never read by the
    # game (docs: ANNO1800-RDA-SCAN.md) and are not decoded here.
    self_occlusion: bool = False
    invincible: bool = False   # header Invincible: a trail starts whole (particle_trail)
    normal_map_path: str = ""  # of its still sprites (particle_normal)
    _born: list = field(default_factory=list, repr=False)
    _first_tick: list = field(default_factory=list, repr=False)
    _quats: list = field(default_factory=list, repr=False)
    _texels: object = field(default=None, repr=False, compare=False)
    _table: list = field(default_factory=list, repr=False)

    @property
    def occlusion_extents(self) -> tuple:
        """Extents as the game holds them (raised to MIN_EXTENT on load)."""
        return tuple(max(e, MIN_EXTENT) for e in self.extents)

    @property
    def has_lines(self) -> bool:
        """True when a material draws streams (particle_lines)."""
        return any(material.line_type for material in self.materials)

    def life(self, p: int) -> int:
        """Frames particle ``p`` lives, through the loop seam when its end
        is the smaller."""
        return (self.ends[p] - self.starts[p]) % max(self.frame_count, 1) + 1

    @property
    def duration(self) -> float:
        """Seconds one run takes before the cfg's TimeScale."""
        return self.frame_count * self.frame_time / 1000.0

    def frame_position(self, time: float):
        """Where ``time`` seconds (real seconds divided by TimeScale) fall
        in the run, in frames (0 .. frame_count); None when a one-shot
        effect is not running (before 0 and from its duration on)."""
        duration = self.duration
        if not duration > 0.0 or not self.starts:
            return None
        age = time / duration
        if self.looped:
            age -= math.floor(age)
        elif not 0.0 <= age < 1.0:
            return None
        return age * float(self.frame_count)

    def particle_table(self) -> list:
        """Per particle, what sampling it needs that does not change with
        time: ``(start, life, span, first tick, lerp)``. *span* is the life
        the born texture holds (a byte: 256 reads 255); *lerp* is the
        particle's rank among those born on its frame, stored as a byte
        ((k / born x 255) truncated): it delays the particle that fraction
        of a frame. Built once; gl_particles uploads it as is."""
        if not self._table:
            rank = [0] * MAX_FRAMES
            for p, start in enumerate(self.starts):
                k = rank[start]
                rank[start] += 1
                life = self.life(p)
                lerp = math.floor(min(k / self._born[start] * 255.0, 255.0)) / 255.0
                self._table.append((start, life, min(life, 255), self._first_tick[p], lerp))
        return self._table

    def tick_quaternions(self) -> list:
        """Each tick's rotation as a quaternion (built once)."""
        if not self._quats:
            self._quats = [rotation(angles) for angles in self.rotations]
        return self._quats

    def frame(self, time: float) -> list:
        """The particles alive ``time`` seconds into the effect (real
        seconds divided by TimeScale), as the vertex shader samples them.

        Returns ``LiveParticle`` tuples. A looped effect wraps; a one-shot
        effect is empty before 0 and from its duration on. gl_particles
        samples the same way on the GPU; this is its tested reference.
        """
        frame = self.frame_position(time)
        if frame is None:
            return []
        frames = float(self.frame_count)
        quats = self.tick_quaternions()
        live = []
        for p, (start, life, span, first, lerp) in enumerate(self.particle_table()):
            at = frame - (1.0 - lerp)
            alive_for = (at - start + frames) % frames
            if alive_for >= span:
                continue
            w = at - math.floor(at)
            k0 = min(int(alive_for), life - 1)
            k1 = (k0 + 1) % self.frame_count
            a = first + k0
            q0 = quats[a]
            if k1 < life:
                b = a + 1 if k1 == k0 + 1 else first + k1
                q1 = quats[b]
                # Blend the short way, as the game flips consecutive ticks.
                if _dot3(q0, q1) < 0.0:
                    q1 = tuple(-c for c in q1)
                position, scale, color = self.positions[b], self.scales[b], self.colors[b]
            else:
                # A dead column has scale and colour 0; hold the position.
                q1, position = q0, self.positions[a]
                scale, color = (0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0)
            live.append(LiveParticle(
                p, _lerp(self.positions[a], position, w), _lerp(q0, q1, w),
                _lerp(self.scales[a], scale, w), _lerp(self.colors[a], color, w),
                self.particle_materials[p], alive_for, float(span)))
        return live

    def make_ready(self):
        """Work out what the first drawing needs, beside the drawing."""
        self.particle_table()
        self._texels = array("f", self.tick_texels())

    def tick_texels(self):
        """Every tick as four RGBA texels (position, quaternion, scale and the
        particle's material, colour), flattened: the data texture gl_particles
        samples."""
        if self._texels is not None:
            return self._texels
        out = []
        quats = self.tick_quaternions()
        materials = [0.0] * len(self.positions)
        for p, (_start, life, _span, first, _lerp) in enumerate(self.particle_table()):
            materials[first:first + life] = [float(self.particle_materials[p])] * life
        for t, position in enumerate(self.positions):
            out.extend(position)
            out.append(0.0)
            out.extend(quats[t])
            out.extend(self.scales[t])
            out.append(materials[t])
            out.extend(self.colors[t])
        return out


@dataclass(frozen=True)
class LiveParticle:
    index: int
    position: tuple
    rotation: tuple            # quaternion x y z w, not normalized
    scale: tuple
    color: tuple
    material: int
    age: float                 # frames since birth
    life: float                # frames it lives


def rotation(angles) -> tuple:
    """The quaternion (x, y, z, w) the game builds from a tick's three
    angles: q = qy(-y) * qz(-z) * qx(-x)."""
    x, y, z = (a * 0.5 for a in angles)
    sx, cx = math.sin(x), math.cos(x)
    sy, cy = math.sin(y), math.cos(y)
    sz, cz = math.sin(z), math.cos(z)
    return (sz * sy * cx - cz * cy * sx,
            sz * cy * sx - sy * cz * cx,
            -cy * sz * cx - sy * cz * sx,
            sz * sy * sx + cz * cy * cx)


def _dot3(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _lerp(a, b, w):
    # Written out for the 3- and 4-wide ticks: frame() calls it per particle.
    if len(a) == 3:
        return (a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w, a[2] + (b[2] - a[2]) * w)
    return tuple(x + (y - x) * w for x, y in zip(a, b))


# ------------------------------------------------------------------ reader
_MATERIAL_FIELDS = {
    "Order": ("order", int), "ColorBoost": ("color_boost", int),
    "ViewAligned": ("view_aligned", int), "Additive": ("additive", bool),
    "Refractive": ("refractive", bool), "WaveParticle": ("wave_particle", bool),
    "DisableViewAngleFade": ("disable_view_angle_fade", bool),     # Anno 117 only
    "ChurnParticle": ("churn_particle", bool), "MovieFPS": ("movie_fps", float),
    "LineType": ("line_type", int),
    "LineLength": ("line_length", float), "LineTiling": ("line_tiling", float),
    "MovieTexPath": ("movie_tex_path", str),
    "MovieNormPath": ("movie_norm_path", str),
    "AlbedoRampPath": ("albedo_ramp_path", str),
    "EmissiveRampPath": ("emissive_ramp_path", str),
    "LightmapRTBkPath": ("lightmap_rtbk_path", str),
    "LightmapLBtFPath": ("lightmap_lbtf_path", str),
    "MovieMotionPath": ("motion_path", str),                       # Anno 117 only
    "MovieMotionMultiplier": ("motion_multiplier", float),         # Anno 117 only
    "OpaqueWithDepth": ("opaque", bool),                           # Anno 117 only
    "DistanceFade": ("distance_fade", bool),                       # Anno 117 only
}
_MATERIAL_VECTORS = {"cropUVWH": ("crop", 4), "ParticleCenterOffset": ("center_offset", 2)}
_AXES = {"x": 0, "y": 1, "z": 2, "w": 3}


class _Reader:
    """A cursor over the file: every close is ``</>``."""

    def __init__(self, data: bytes):
        self.b = data
        self.at = 0

    def skip_space(self):
        while self.at < len(self.b) and self.b[self.at] in b" \t\r\n":
            self.at += 1

    def done(self):
        return self.at >= len(self.b)

    def at_close(self):
        return self.b.startswith(b"</", self.at)

    def open(self) -> str:
        if not self.b.startswith(b"<", self.at) or self.at_close():
            raise RdpError(f"byte {self.at}: expected an element")
        end = self.b.find(b">", self.at)
        if end < 0:
            raise RdpError(f"byte {self.at}: unterminated tag")
        name = self.b[self.at + 1:end].decode("latin-1")
        self.at = end + 1
        return name

    def close(self):
        if not self.b.startswith(CLOSE, self.at):
            raise RdpError(f"byte {self.at}: expected </>")
        self.at += len(CLOSE)

    def text(self) -> str:
        end = self.b.find(b"<", self.at)
        if end < 0:
            raise RdpError(f"byte {self.at}: unterminated text")
        value = self.b[self.at:end].decode("utf-8", "replace")
        self.at = end
        if not self.at_close():
            raise RdpError(f"byte {self.at}: expected a value, found an element")
        self.close()
        return value

    def blob(self) -> bytes:
        if not self.b.startswith(CDATA, self.at):
            raise RdpError(f"byte {self.at}: expected CDATA")
        start = self.at + len(CDATA)
        if start + 4 > len(self.b):
            raise RdpError(f"byte {self.at}: CDATA without a length")
        (length,) = struct.unpack_from("<I", self.b, start)
        body = self.b[start + 4:start + 4 + length]
        if self.b[start + 4 + length:start + 5 + length] != b"]":
            raise RdpError(f"byte {self.at}: CDATA of {length} bytes does not end in ]")
        self.at = start + 5 + length
        self.close()
        return body

    def vector(self) -> dict:
        values = {}
        while True:
            self.skip_space()
            if self.at_close():
                self.close()
                return values
            axis = self.open()
            if axis not in _AXES:
                raise RdpError(f"byte {self.at}: <{axis}> in a vector")
            values[_AXES[axis]] = _number(self.text(), axis)

    def skip_body(self):
        """Past an element's body and close, whatever it holds."""
        if self.b.startswith(CDATA, self.at):
            self.blob()
            return
        end = self.b.find(b"<", self.at)
        if end >= 0 and self.b.startswith(b"</", end):
            self.at = end
            self.close()
            return
        while True:
            self.skip_space()
            if self.at_close():
                self.close()
                return
            self.open()
            self.skip_body()

    def materials(self) -> list:
        found = []
        while True:
            self.skip_space()
            if self.at_close():
                self.close()
                return found
            name = self.open()
            if name != "Material":
                raise RdpError(f"byte {self.at}: <{name}> in <Materials>")
            found.append(self.material())

    def material(self) -> Material:
        material = Material()
        while True:
            self.skip_space()
            if self.at_close():
                self.close()
                return material
            name = self.open()
            if name in _MATERIAL_VECTORS:
                attr, size = _MATERIAL_VECTORS[name]
                values = self.vector()
                default = getattr(material, attr)
                setattr(material, attr,
                        tuple(values.get(axis, default[axis]) for axis in range(size)))
            elif name in _MATERIAL_FIELDS:
                attr, kind = _MATERIAL_FIELDS[name]
                setattr(material, attr, _typed(kind, self.text(), name))
            else:
                self.skip_body()


def _number(text: str, name: str) -> float:
    try:
        return float(text.strip())
    except ValueError:
        raise RdpError(f"<{name}>: not a number: {text!r}") from None


def _typed(kind, text, name):
    if kind is str:
        return text
    value = _number(text, name)
    if kind is bool:
        return value != 0.0
    # Byte and count fields: 1800 materials write ColorBoost as "0.000000",
    # which the game's integer reader takes as 0.
    return int(value) if kind is int else value


_HEADER = {"FrameCount": int, "FrameTime": float, "Looped": bool,
           "ParticleCount": int, "SelfOcclusion": bool, "Lighting": bool,
           "DoSort": bool, "Invincible": bool, "MaxScale": float,
           "TotalTickCount": int, "TexturePath": str, "NormalMapPath": str}


def parse_rdp(data: bytes) -> Rdp:
    """Read an ``.rdp``; ``RdpError`` names what the game would refuse."""
    reader = _Reader(data)
    header, vectors, blobs, materials, seen = {}, {}, {}, [], set()
    while True:
        reader.skip_space()
        if reader.done():
            break
        name = reader.open()
        seen.add(name)
        if name in _HEADER:
            header[name] = _typed(_HEADER[name], reader.text(), name)
        elif name in ("Center", "Extents", "MaxSH"):
            vectors[name] = reader.vector()
        elif name == "Materials":
            materials = reader.materials()
        elif name.startswith(("P_", "T_")):
            blobs[name] = reader.blob()
        else:
            reader.skip_body()
    missing = [name for name in REQUIRED if name not in seen]
    if missing:
        raise RdpError("no <" + ">, <".join(missing) + ">")
    frame_count = header["FrameCount"]
    if not 1 <= frame_count <= MAX_FRAMES:
        raise RdpError(f"FrameCount {frame_count} (the game loads 1..{MAX_FRAMES})")
    center = tuple(vectors.get("Center", {}).get(axis, 0.0) for axis in range(3))
    extents = tuple(vectors.get("Extents", {}).get(axis, 0.0) for axis in range(3))
    starts = _words(blobs["P_Starts"])
    ends = _words(blobs["P_Ends"])
    particle_materials = blobs["P_Materials"]
    count = len(starts)
    if len(ends) != count or len(particle_materials) != count:
        raise RdpError(f"{count} starts, {len(ends)} ends, "
                       f"{len(particle_materials)} particle materials")
    if header["ParticleCount"] != count:
        raise RdpError(f"ParticleCount {header['ParticleCount']}, P_Starts holds {count}")
    rdp = Rdp(frame_count=frame_count, frame_time=header["FrameTime"],
              looped=header["Looped"], lighting=header["Lighting"],
              max_scale=header["MaxScale"], center=center, extents=extents,
              self_occlusion=header["SelfOcclusion"],
              invincible=header.get("Invincible", False),
              normal_map_path=header.get("NormalMapPath", ""),
              texture_path=header.get("TexturePath", ""), materials=materials,
              starts=starts, ends=ends, particle_materials=particle_materials,
              positions=[], rotations=[], scales=[], colors=[])
    for p in range(count):
        if starts[p] >= frame_count or ends[p] >= frame_count:
            raise RdpError(f"particle {p} lives {starts[p]}..{ends[p]} of {frame_count} frames")
        if particle_materials[p] >= len(materials):
            raise RdpError(f"particle {p} has material {particle_materials[p]} "
                           f"of {len(materials)}")
    _decode_ticks(rdp, blobs, header["TotalTickCount"])
    return rdp


def _words(blob: bytes) -> list:
    return list(struct.unpack(f"<{len(blob) // 2}H", blob[:len(blob) // 2 * 2]))


def _decode_ticks(rdp: Rdp, blobs: dict, total: int):
    ticks = 0
    for p in range(len(rdp.starts)):
        rdp._first_tick.append(ticks)
        ticks += rdp.life(p)
    if total != ticks:
        raise RdpError(f"TotalTickCount {total}, lifetimes add up to {ticks}")
    for name, size in (("T_Positions", 6), ("T_Rotations", 3), ("T_Scales", 3),
                       ("T_Colors", 4), ("T_Occlusion", 4)):
        blob = blobs.get(name)
        if blob is not None and len(blob) != ticks * size:
            raise RdpError(f"<{name}> holds {len(blob)} bytes for {ticks} ticks")
    extents = tuple(max(e, MIN_EXTENT) for e in rdp.extents)
    raw = struct.unpack(f"<{ticks * 3}h", blobs["T_Positions"])
    rdp.positions = [tuple(raw[t * 3 + k] * POSITION_UNIT * extents[k] + rdp.center[k]
                           for k in range(3)) for t in range(ticks)]
    rot = blobs["T_Rotations"]
    rdp.rotations = [(rot[t * 3] * ANGLE_UNIT, rot[t * 3 + 1] * ANGLE_UNIT,
                      rot[t * 3 + 2] * ANGLE_UNIT) for t in range(ticks)]
    unit = rdp.max_scale / 255.0
    sca = blobs["T_Scales"]
    rdp.scales = [(sca[t * 3] * unit, sca[t * 3 + 1] * unit, sca[t * 3 + 2] * unit)
                  for t in range(ticks)]
    # Stored B, G, R, A: the game reads each as a little-endian D3DCOLOR.
    col = blobs["T_Colors"]
    rdp.colors = [(col[t * 4 + 2] / 255.0, col[t * 4 + 1] / 255.0,
                   col[t * 4] / 255.0, col[t * 4 + 3] / 255.0) for t in range(ticks)]
    born = [0] * MAX_FRAMES
    for start in rdp.starts:
        born[start] += 1
    rdp._born = born
