"""Particle effects in the viewer: which emitters run, and their quads.

Two halves, both pure data so they test without a GL context:

* ``plan_runs`` decides, once per package load, how each CFG ``<Particles>``
  entry runs under the sequence the CFG plays: on its own clock, only while
  a particle track element of that sequence lasts, or not at all (with the
  reason, for the log). Ported from anno-editor ``src/model/playback.rs``
  ``pose``: an effect some sequence starts runs only under its element; a VISIBILITY_TRANSFORM hides an entry whose bits
  the sequence does not raise; a COLOR_TRANSFORM alpha of 0 hides it.
  Unlike playback.rs, a sequence's ``DisableEffects`` stops no particles:
  Anno1800.exe reads it in one place, the per-frame sequence update
  (sub_141cbf5d0), and only for the model glow bit and the effect clock
  (docs/shared/fixes/particles-and-effects.md, Binary Ninja evidence).
* ``sprite_batches`` turns one emitter's live particles into textured quads
  in world space, as the 1800 vertex shader places them
  (``data/shaders/fx/particle.fx`` + ``functions_particle.fxh``; anno-editor
  ``sprites_mesh``/``particle_uv``).

Anno 117 effects run the same way; where 117 places and shades a quad
differently, a batch's ``game`` hands over to particle_117.
"""
from __future__ import annotations

import functools
import math
import re
from dataclasses import dataclass, field

import cfg_text
import day_fade
import joint_hosts
import live_ground
import owner_steps
import particle_117
import particle_normal
import particle_scene
import particle_rdp
import particle_shadow
import rdm_skin
import sequence_models
import state_clock
import transform_steps

# Looped runs start out of step per instance: the engine takes
# (instance pointer & 0xfff) % 37 / 37 of a cycle (anno-editor 0x141cb48f0).
# The viewer has no instance pointer; the entry's index stands in for it.
PHASE_STEPS = 37
_KEPT_ENTRIES = 4096        # PARTICLE and FILE entries whose fields are remembered
# particle.fx:206 drops a vertex whose alpha is under this.
MIN_ALPHA = 0.02
# particle.fx:17-18 and 932-943: light = ambient x 0.7 + diffuse x 1.0;
# unlit (and additive) effects take ambient = diffuse = 1, so 1.7.
AMBIENT_FACTOR = 0.7
DIFFUSE_FACTOR = 1.0
UNLIT_BRIGHTNESS = AMBIENT_FACTOR + DIFFUSE_FACTOR
# particle.fx:8 (shipped 1.0; the comment's default is 0.7).
SELF_OCCLUSION_INFLUENCE = 1.0
# particle.fx:5 / functions_particle.fxh:567: a lit quad's normal bends
# this far from the quad's own toward the centre-to-corner direction.
SPHERE_NORMAL_CURVATURE = 0.8
# One sprite (an instance; gl_particles expands its six corners on the GPU):
# local position xyz, rotation quaternion xyzw, scale xyz, colour rgba
# (scene-linear, unclamped), atlas rect u v w h, the next flipbook frame's
# u v and how far toward it (0 for still sprites).
INSTANCE_FLOATS = 22
# One expanded corner (corner_vertices): x y z, u v, r g b a, next u v,
# mix, lighting normal xyz.
VERTEX_FLOATS = 15

RUN_OWN = "own"
RUN_CLIP = "clip"
RUN_OFF = "off"


# --------------------------------------------------------------- planning
def particle_entry_fields(block, raised=None):
    """What a CFG ``PARTICLE`` config tells the renderer beyond its place:
    TimeScale, tint (``Color`` x ``Alpha``), SubImageSize, the rig bits
    the sequence gates it with (VISIBILITY conditions, COLOR_TRANSFORM) and
    its DAMAGE_TRANSFORM scale on an undamaged object (``damageScale``,
    when not 1)."""
    return {name: value.copy() if isinstance(value, (dict, list)) else value
            for name, value in _entry_fields(block, raised).items()}


@functools.lru_cache(maxsize=_KEPT_ENTRIES)
def _entry_fields(block, raised):
    """particle_entry_fields, one answer for everybody of a crowd."""
    time_scale = _number(block, "TimeScale", 1.0)
    color = re.search(r"<Color>\s*<x>([^<]*)</x>\s*<y>([^<]*)</y>\s*<z>([^<]*)</z>",
                      block, re.I)
    rgb = [_float(value, 1.0) for value in color.groups()] if color else [1.0, 1.0, 1.0]
    fields = {"timeScale": time_scale if time_scale > 0.0 else 1.0,
              "tint": rgb + [_number(block, "Alpha", 1.0)],
              "windImpact": _number(block, "WindImpact", 0.0),
              "soft": _number(block, "SoftParticlesEnabled", 0.0) > 0.0,
              "early": _number(block, "EarlyPass", 0.0) > 0.0,
              "shadows": _number(block, "ReceiveShadows", 0.0) > 0.0,
              "depthBias": _number(block, "UseDepthBias", 0.0) > 0.0,
              "strongDepthBias": _number(block, "UseVeryHighDepthBias", 0.0) > 0.0,   # 1800
              "emissiveIntensity": _number(block, "EmissiveIntensity", 1.0),
              "bypassExposure": _number(block, "BypassExposure", 0.0) > 0.0,
              # On when omitted in 1800 (0x141cb5f77); every shipped stream of 117 says it.
              "bound": _number(block, "IsEmitterBound", 1.0) > 0.0,
              # 1800 only; on when omitted (its reset 0x141cb5f82).
              "darkenAtNight": _number(block, "DarkenAtNight", 1.0) > 0.0}
    grid = re.search(r"<SubImageSize>\s*<x>([^<]*)</x>\s*<y>([^<]*)</y>"
                     r"(?:\s*<z>([^<]*)</z>)?", block, re.I)
    if grid:
        cols, rows = int(_float(grid.group(1), 0)), int(_float(grid.group(2), 0))
        count = int(_float(grid.group(3), 0)) if grid.group(3) else 0
        if cols > 0 and rows > 0:
            fields["subImages"] = [cols, rows, count or cols * rows]
    for config in cfg_text.transform_configs(block):
        kind = (cfg_text.cfg_field(config, "ConfigType") or "").upper()
        if kind == "VISIBILITY_TRANSFORM":
            need = cfg_text.condition_bits(cfg_text.cfg_field(config, "Conditions"))
            if need:
                fields["shownIf"] = need
                fields["shownFade"] = cfg_text.visibility_fade(config)
        elif kind == "DAYNIGHT_TRANSFORM":
            fields["daySlice"] = cfg_text.day_slice(block)
            fields["dayFade"] = cfg_text.day_fade_time(block)
        elif kind == "COLOR_TRANSFORM":
            fields["colorTransform"] = config
    link = _bone_link(transform_steps.bone_link(block, raised))
    if link:
        fields["boneLink"] = link
    damage = cfg_text.damage_scale(block)
    if damage is not None and damage != 1.0:
        fields["damageScale"] = damage
    return fields


def _bone_link(config):
    """``{"model", "joint"}`` of a BONELINK_TRANSFORM that hangs the entry on
    a joint, or None for one that carries conditions only and for None. 1800
    particle entries name the joint by ``BoneID`` (heavy_06's ladles: model 1,
    bones 4 and 8), 117's by ``BoneHash``."""
    named = config and transform_steps.bone_fields(config)
    if not named:
        return None
    model, bone_hash, bone, _skeleton = named
    return {"model": model,
            "joint": f"bone {bone}" if bone_hash is None else f"hash {bone_hash}"}


def effect_sequence(text, state_id):
    """The sequence a CFG plays for its effects: *state_id* when this CFG has
    it, else its own (sequence_models.child_sequence). That id is the package's
    state, or what the CFG's models play where a game's child files choose for
    themselves (117; the record's ``plays``)."""
    return sequence_models.child_sequence(text, state_id)


def plan_run(record, sequence, named_anywhere):
    """How one particle entry runs under *sequence* (None: nothing plays).

    Returns ``({"mode": own|clip|off, ...}, tint)``; ``clip`` carries the
    windows (seconds on the sequence clock) and the sequence length, ``off``
    why. Where a joint-hung entry stands is decided later (hang_on_joints).
    """
    return _sequence_run(record, sequence, named_anywhere)


def hang_on_joints(particles, hosts, joint_names, log=None):
    """Name the host placement and joint of every joint-hung entry.

    A BONELINK_TRANSFORM names its CFG's MODEL (``ModelID``) and a joint of
    that model's skeleton: ``BoneID`` indexes the RDM's joint list (heavy_06:
    model 1, bones 0-8 and 14 are its ten molten pots ``part02_lil_c_*``),
    ``BoneHash`` is the FNV-1a of the joint's name. *hosts* maps
    ``(cfg lower, ModelID)`` to the model's placement; *joint_names(placement)*
    lists that placement's RDM joints. Sets ``record["joint"] = {"placement",
    "name"}``; an entry whose joint cannot be found, or whose model is not drawn
    (joint_hosts), is turned off with why. A CFG placed several times has a host
    in every copy. An effect of a held file (``heldLink``, whose MODEL is in the
    holder's CFG) whose joint cannot be found stays where it was placed.
    """
    from package_glb import bone_hash
    log = log or (lambda message, **fields: None)
    names_of = {}
    for record in particles:
        held = record.get("heldLink")
        link = record.get("boneLink") or held
        run = record.get("run")
        if not link or (run or {}).get("mode") == RUN_OFF:
            continue
        where = {"cfg": record.get("cfg", ""), "index": record.get("index"),
                 "file": record.get("file", "")}
        key = (str(link.get("cfg") or record.get("cfg", "")).lower(), link["model"])
        placement = joint_hosts.placement(hosts, key, record.pop(joint_hosts.WORLD, None))
        if placement == joint_hosts.NOT_DRAWN:
            record["run"] = {"mode": RUN_OFF,
                             "reason": f"hangs on model {link['model']}, which is not drawn"}
            log("effect left out: its model is not drawn", **where)
            continue
        name = None
        if placement is not None:
            if placement not in names_of:
                names_of[placement] = list(joint_names(placement) or ())
            name = joint_name(names_of[placement], link["joint"], bone_hash)
        if name is None:
            reason = (f"BONELINK_TRANSFORM names model {link['model']}, which is not placed"
                      if placement is None else
                      f"BONELINK_TRANSFORM {link['joint']} is not a joint of model "
                      f"{link['model']} ({len(names_of[placement])} joints)")
            if link is not held:
                record["run"] = {"mode": RUN_OFF, "reason": reason}
            log("effect joint unresolved", reason=reason, **where)
            continue
        record["joint"] = {"placement": placement, "name": name}
        log("effect hung on joint", placement=placement, joint=name, **where)


def joint_name(names, joint, hash_of):
    """The joint *joint* ("bone N" or "hash N") names in *names*, or None."""
    kind, _space, number = joint.partition(" ")
    value = int(number)
    if kind == "bone":
        return names[value] if 0 <= value < len(names) else None
    return next((name for name in names if name and hash_of(name) == value), None)


def _sequence_run(record, sequence, named_anywhere):
    index = record.get("index", -1)
    raised = sequence.get("conditions", 0) if sequence else None
    toggled = cfg_text.toggled_bits(sequence) if sequence else 0
    tint = list(record.get("tint") or (1.0, 1.0, 1.0, 1.0))
    transform = record.get("colorTransform")
    need = record.get("shownIf")
    states = cfg_text.color_states(transform) if transform else None
    clock = state_clock.record(sequence) if toggled else None
    if states is not None and states.listens & toggled:
        # The timeline fades it in and out (heavy_04's sparks): live_tint.
        record["colorStates"] = states.as_dict()
        record["conditionClock"] = clock
    elif transform:
        state = cfg_text.color_state(transform, raised)
        tint = [a * b for a, b in zip(tint, state)]
    if need and need & toggled:
        record["conditionClock"] = clock
    if tint[3] <= 0.0:
        return {"mode": RUN_OFF, "reason": "COLOR_TRANSFORM/Alpha makes it clear"}, tint
    if record.get("damageScale", 1.0) <= 0.0:
        return {"mode": RUN_OFF, "reason": cfg_text.UNDAMAGED_HIDES}, tint
    if sequence is None:
        return {"mode": RUN_OWN, "reason": "no sequence plays"}, tint
    if need and not need & toggled and not raised & need:
        return {"mode": RUN_OFF,
                "reason": f"VISIBILITY_TRANSFORM needs {need}; "
                          f"sequence {sequence['id']} raises {raised}"}, tint
    windows = [[clip["start"], clip["end"]] for clip in sequence.get("particles", ())
               if clip["particle"] == index]
    if windows:
        return {"mode": RUN_CLIP, "windows": windows, "length": sequence["length"],
                "looped": sequence["looped"], "speed": sequence.get("speed", 1.0),
                "reason": f"sequence {sequence['id']} starts it"}, tint
    if index in named_anywhere:
        return {"mode": RUN_OFF,
                "reason": "another sequence's track starts it; "
                          f"sequence {sequence['id']} does not"}, tint
    return {"mode": RUN_OWN, "reason": f"own effect under sequence {sequence['id']}"}, tint


def plan_runs(particles, read_cfg_text, state_id, log=None):
    """Give every particle record its ``run`` and final ``tint`` in place.

    *read_cfg_text* returns a CFG path's text; *state_id* is the top CFG's
    playing sequence (None for none). *log* receives one line per entry.
    """
    cache = {}
    for record in particles:
        cfg = record.get("cfg") or ""
        state = record.pop("plays", state_id)
        if (cfg, state) not in cache:
            text = cfg_text.normalize_cfg(read_cfg_text(cfg) or "") if cfg else ""
            sequence = effect_sequence(text, state) if text else None
            cache[cfg, state] = sequence, cfg_text.started_particles(text)
        sequence, named = cache[cfg, state]
        sequence = state_clock.under(sequence, record.pop("stateAbove", None))
        run, tint = plan_run(record, sequence, named)
        record["run"] = run
        record["tint"] = tint
        record.pop("colorTransform", None)
        if log is not None:
            log("effect planned", cfg=cfg, index=record.get("index"),
                file=record.get("file"), mode=run["mode"], reason=run["reason"],
                sequence=sequence and sequence["id"])
    return particles


def live_tint(emitter, elapsed, night=False):
    """*emitter*'s tint *elapsed* seconds into the sequence, or None while
    the timeline or the time of day (*night*) hides it. An entry gated by bits its sequence toggles
    (record ``conditionClock``, set by plan_runs) follows state_clock.state_at:
    a VISIBILITY gate shows it only while a bit it needs is up, a
    COLOR_TRANSFORM blends toward the state the bits pick (cfg_text.ColorRun
    on this clock, kept on the emitter as ``color_run`` so the record stays
    plain data; a clock that runs back restarts it)."""
    record = emitter.record
    base = record.get("tint") or (1.0, 1.0, 1.0, 1.0)
    if record.get("daySlice") is not None:
        day = getattr(emitter, "day_run", None)
        if day is None:
            day = emitter.day_run = day_fade.DayRun(record.get("dayFade"))
        share = day.step(cfg_text.day_slice_shown(record["daySlice"], night))
        if share <= 0.0:
            return None
        base = (*base[:3], base[3] * share)
    file_gates = record.get("fileGates")
    if file_gates:
        # A FILE entry above it that the sequence shows and hides.
        runs = getattr(emitter, "file_gate_runs", None)
        if runs is None:
            runs = emitter.file_gate_runs = [cfg_text.GateRun(gate) for gate in file_gates]
        share = math.prod(run.alpha(elapsed, night) for run in runs)
        if share <= 0.0:
            return None
        base = (*base[:3], base[3] * share)
    clock = record.get("conditionClock")
    if clock is None:
        return base
    raised = state_clock.state_at(clock, elapsed)
    need = record.get("shownIf")
    if need and record.get("shownFade"):
        share = getattr(emitter, "share_run", None)
        if share is None:
            share = emitter.share_run = cfg_text.ShareRun(record["shownFade"])
        if share.step(raised & need, elapsed) <= 0.0:
            return None
        base = (*base[:3], base[3] * share.alpha)
    elif need and not raised & need:
        return None
    if not record.get("colorStates"):
        return base
    held = getattr(emitter, "color_run", None)
    if held is None or elapsed < held[2]:
        states = cfg_text.ColorStates.from_dict(record["colorStates"])
        held = (states, cfg_text.ColorRun(states, raised), elapsed)
    states, run, last = held
    color = run.step(states, raised, elapsed - last)
    emitter.color_run = (states, run, elapsed)
    return tuple(a * b for a, b in zip(base, color))


def effect_time(run, elapsed):
    """Seconds into its run an entry is (before TimeScale) *elapsed* viewer
    seconds after the package started playing, or None when its run is not
    live now. Own effects run on that clock; a clip window is on the
    sequence clock (wrapping at its length when looped) and, as in
    anno-editor, live from its start until its end, or for good when it
    ends with the sequence."""
    mode = run.get("mode")
    again = run.get("replay")       # effect_only.replay
    if again:
        elapsed %= again
    if mode == RUN_OWN:
        return elapsed
    if mode != RUN_CLIP:
        return None
    length = run.get("length", 0.0)
    # The sequence clock runs at the sequence's own Speed, as its animation
    # does (anno-editor playback.rs: time += dt * speed); the effect itself
    # ages in viewer seconds. Without it a Speed 0.3 sequence (117 units)
    # fired its effects 3.3x too often against the animation.
    speed = float(run.get("speed") or 1.0)
    speed = speed if speed > 0.0 else 1.0
    clock = elapsed * speed
    if length <= 0.0:
        sequence_seconds = clock
    elif run.get("looped", True):
        sequence_seconds = clock % length
    else:
        sequence_seconds = min(clock, length)
    for start, end in run.get("windows", ()):
        if sequence_seconds >= start and (sequence_seconds < end or end >= length):
            return (sequence_seconds - start) / speed
    return None


# ---------------------------------------------------------------- drawing
@dataclass
class SpriteBatch:
    """Sprites of one emitter material: INSTANCE_FLOATS floats each, how
    their corners are placed (corner_vertices) and how they blend."""
    texture_key: str
    additive: bool
    lit: bool                  # the effect's Lighting flag (sun and ambient shade it)
    depth: float               # view depth of the emitter, for ordering
    order: int
    matrix: tuple = ()         # emitter world matrix, column-major
    size: float = 1.0          # emitter scale facing quads keep
    edge_fade: bool = True     # an own-turn quad seen from its side fades
    aligned: bool = True       # quads face the camera (else they turn with the particle)
    center_offset: tuple = (0.0, 0.0)
    instances: list = field(default_factory=list)
    # What gl_particles samples the particles from on the GPU:
    effect: object = None      # the particle_rdp.Rdp
    material_index: int = 0
    frame: float = 0.0         # Rdp.frame_position of this draw
    tint: tuple = (1.0, 1.0, 1.0, 1.0)
    rgb_scale: float = 1.0     # material ColorBoost
    uv: tuple = ()             # uv_params
    time: float = 0.0          # effect seconds, for looping flipbooks
    # PARTICLE_ENABLE_SELF_OCCLUSION: the effect's SelfOcclusion flag on a
    # non-additive material (1800: PARTICLE_ENABLE_SELF_OCCLUSION, P+0x41).
    occluded: bool = False
    # Anno 117 (particle_117): the game the batch draws as, its material's
    # view mode, ramps / light maps (role -> texture key) and the cfg's
    # EmissiveIntensity and BypassExposure.
    game: str = "1800"
    view_mode: int = particle_117.VIEW_FULL
    maps: dict = field(default_factory=dict)
    emissive_intensity: float = 1.0
    bypass_exposure: bool = False
    darken_at_night: bool = True     # 1800's DarkenAtNight
    # Bends the scene behind it instead of adding colour (gl_refraction).
    refractive: bool = False
    # What the scene does to it (particle_scene): soft edges, the wind's reach for
    # each frame of a life, metres nearer to the camera; the two strongest lamps on
    # Anno 117's 6-way lit smoke and its moving flipbook.
    soft: bool = False
    wind: tuple = (0.0, 0.0)
    pull: float = 0.0
    lamps: tuple = ()
    motion: float = 0.0
    # A stream (particle_lines): the material's LineType. And where the emitter was
    # (particle_trail.Trail) when the particles are not bound to it.
    line: int = 0
    trail: object = None
    # The sun's shadow falls on it (particle_shadow.falls_on).
    shadowed: bool = False
    # (particle_steps.Steps, its number there) of one that the library works out.
    steps: tuple = ()
    # Of one frame of a particle's life, as it plays here (moved_air).
    frame_seconds: float = 0.0

    @property
    def quad_count(self):
        return len(self.instances) // INSTANCE_FLOATS


def flipbook_grid(sub_images, sheet):
    """A flipbook's columns, rows and frames: the cfg's SubImageSize, else
    square frames in one row (the engine's u16 width // height)."""
    if sub_images:
        return tuple(sub_images)
    if not sheet:
        return None
    width, height = sheet
    count = max(width // max(height, 1), 1)
    return (count, 1, count)


# uv_params movie modes.
UV_STILL, UV_LOOPING, UV_LIFETIME = 0, 1, 2


def uv_params(material, grid, sheet):
    """What picks a material's atlas rect, for every particle of a draw:
    ``(crop, mode, fps, (cols, rows, count), texel)``. *crop* is the still
    rect (a crop shrinks by a texel each side); *mode* is UV_STILL, or a
    flipbook UV_LOOPING at *fps* or UV_LIFETIME over the particle's life."""
    texel = (1.0 / max(sheet[0], 1), 1.0 / max(sheet[1], 1)) if sheet else (0.0, 0.0)
    crop = (_inset(material.crop, texel, 1.0) if material.movie_fps == -1.0
            else tuple(material.crop))
    if not grid or not material.movie_tex_path or material.movie_fps < 0.0 or grid[2] == 0:
        return crop, UV_STILL, 0.0, (1, 1, 1), texel
    mode = UV_LOOPING if material.movie_fps > 0.0 else UV_LIFETIME
    return crop, mode, material.movie_fps, tuple(grid), texel


def _inset(rect, texel, k):
    return (rect[0] + texel[0] * k, rect[1] + texel[1] * k,
            rect[2] - 2.0 * texel[0] * k, rect[3] - 2.0 * texel[1] * k)


def particle_uv(material, grid, sheet, time, particle, age, life, params=None):
    """``(rect, next_origin, lerp)``: the atlas rect (u, v, w, h) a particle
    shows (anno-editor ``particle_uv``; particle.fx:280-345 and
    functions_particle.fxh:493-505), and for a flipbook the next frame's
    rect origin and how far toward it the particle is: the shader samples
    both frames and mixes them (``SampleMovieTexture``). A flipbook frame
    shrinks by half a texel each side. *params*: uv_params, if known."""
    crop, mode, fps, (cols, rows, count), texel = params or uv_params(material, grid, sheet)
    if mode == UV_STILL:
        return crop, crop[:2], 0.0
    if mode == UV_LOOPING:
        frame = max(time * fps + particle * 0.27 * count, 0.0)
    else:
        # Age 0 at birth, (1 - 1/n) at death: the last frame shows unmixed.
        n = float(count)
        frame = min(max(age / max(life, 1.0), 0.0), 1.0) * (1.0 - 1.0 / n) * n
    first = int(frame)
    width, height = 1.0 / cols, 1.0 / rows

    def rect(k):
        k %= count
        return _inset(((k % cols) * width, (k // cols) * height, width, height), texel, 0.5)

    return rect(first), rect(first + 1)[:2], frame - first


def _rotate(q, v):
    x, y, z, w = q
    tx = 2.0 * (y * v[2] - z * v[1])
    ty = 2.0 * (z * v[0] - x * v[2])
    tz = 2.0 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + (y * tz - z * ty),
            v[1] + w * ty + (z * tx - x * tz),
            v[2] + w * tz + (x * ty - y * tx))


def _normalize(v, fallback):
    length = math.sqrt(sum(c * c for c in v))
    return tuple(c / length for c in v) if length > 1e-9 else fallback


def placed(m, p):
    return tuple(m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]
                 for r in range(3))


def _linear(m, v):
    return tuple(m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] for r in range(3))


# Corner (x, z) in the quad's plane and its texture corner.
_CORNERS = ((-0.5, 0.5, 0.0, 0.0), (0.5, 0.5, 1.0, 0.0),
            (0.5, -0.5, 1.0, 1.0), (-0.5, -0.5, 0.0, 1.0))
_TRIANGLES = (0, 1, 2, 0, 2, 3)


def sprite_batches(effect, live, emitter, camera, sheets):
    """One ``SpriteBatch`` per drawn material of *effect*, filled with the
    *live* particles' instance records (the CPU reference of what
    gl_particles samples on the GPU).

    *emitter*: ``matrix`` (16 floats, column-major, world), ``tint`` RGBA,
    ``subImages`` or None, ``time`` (effect seconds), ``textures``
    (material index -> texture key). *camera*: ``right``, ``up``, ``view``
    (the view matrix, for depth). *sheets*: texture key -> (w, h).
    """
    eye = particle_scene.camera_place(camera["view"])
    batches = []
    for batch in material_batches(effect, emitter, camera, sheets):
        _add_sprites(batch, live, eye)
        if batch.instances:
            batches.append(batch)
    return batches


def material_batches(effect, emitter, camera, sheets, frame=0.0):
    """Empty ``SpriteBatch`` headers, one per drawn material of *effect*
    (arguments as sprite_batches; *frame*: the effect's frame_position). *emitter* may
    have a dict ``kept``: what is the same in every frame is worked out once into it."""
    matrix = tuple(emitter["matrix"])
    view = camera["view"]
    game = str(emitter.get("game", "1800"))
    # Facing quads keep the emitter's size, not its turn.
    # (Written out: a large building has hundreds of emitters in every frame.)
    size = max(math.hypot(*matrix[0:3]), math.hypot(*matrix[4:7]),
               math.hypot(*matrix[8:11]), 1e-6)
    x, y, z = matrix[12:15]
    # particle.fx:200-203: colour x boost x tint, not clamped (the
    # sprite is drawn into the scene-linear HDR target).
    tint = tuple(emitter["tint"])
    now = {"depth": view[2] * x + view[6] * y + view[10] * z + view[14],
           "matrix": matrix, "size": size, "frame": frame, "tint": tint, "time": emitter["time"],
           "emissive_intensity": float(emitter.get("emissive", 1.0)),
           "bypass_exposure": bool(emitter.get("bypassExposure", False)),
           "darken_at_night": game == "1800" and emitter.get("darkenAtNight", True),
           "soft": emitter.get("soft", False), "wind": tuple(emitter.get("wind", (0.0, 0.0))),
           "pull": emitter.get("pull", 0.0), "trail": emitter.get("trail"),
           "frame_seconds": emitter.get("frameSeconds", 0.0)}
    batches = []
    for material, same in _drawn_materials(effect, emitter, sheets, game):
        batch = SpriteBatch.__new__(SpriteBatch)
        batch.__dict__.update(same)
        batch.__dict__.update(now)
        batch.instances = []
        if game == "117" and material.distance_fade:
            batch.tint = (*tint[:3], tint[3] * emitter.get("distanceShare", 1.0))
        if "rtbk" in batch.maps:
            batch.lamps = emitter.get("lamps", ())
        batch.shadowed = particle_shadow.falls_on(emitter, material)
        batches.append(batch)
    return batches


def _drawn_materials(effect, emitter, sheets, game):
    """``(material, the fields of its SpriteBatch that no frame changes)`` of each one that is
    drawn. A sheet's size is known once it is on the graphics card."""
    textures, maps = emitter["textures"], emitter.get("maps") or {}
    kept, cells = emitter.get("kept"), emitter.get("subImages")
    keys = (id(effect), game, cells and tuple(cells),
            tuple((k, key, sheets.get(key)) for k, key in textures.items()),
            tuple((k, *own.items()) for k, own in maps.items()))
    if kept is not None and kept.get("keys") == keys:
        return kept["materials"]
    found = []
    for k, material in enumerate(effect.materials):
        key = textures.get(k)
        if not (material.draws_colour or material.bends_scene) or key is None:
            continue
        sheet = sheets.get(key)
        # particle.fx psRefractive samples the atlas crop, never a flipbook.
        grid = None if material.bends_scene else flipbook_grid(cells, sheet)
        own_maps = dict(maps.get(k, {}))
        found.append((material, vars(SpriteBatch(
            key, material.additive, bool(effect.lighting), 0.0, material.order,
            aligned=material.view_aligned != 0,
            # particle_bindless.fx:877 PCF_DISABLE_VIEW_ANGLE_FADE.
            edge_fade=not (game == "117" and material.disable_view_angle_fade),
            center_offset=tuple(material.center_offset), effect=effect, material_index=k,
            rgb_scale=material.boost, uv=uv_params(material, grid, sheet),
            occluded=bool(effect.self_occlusion) and not material.additive,
            game=game, view_mode=particle_117.view_mode(material), maps=own_maps,
            refractive=material.bends_scene,
            motion=material.motion_multiplier if "motion" in own_maps else 0.0,
            line=material.line_type))))
    if kept is not None:
        kept.update(keys=keys, materials=found)
    return found


def self_occlusion(matrix, effect, position, sun):
    """functions_particle.fxh GetSelfOcclusion for a vertex at world
    *position* of *effect* placed by *matrix* (column-major), *sun* the world
    direction toward the sun (-cLgtDirection): how much the effect's own
    body, lying toward the sun from the vertex, darkens its diffuse light."""
    centre = placed(matrix, effect.center)
    extents = effect.occlusion_extents
    reach = [abs(sum(matrix[c * 4 + r] * extents[c] for c in range(3))) for r in range(3)]
    to_centre = [(centre[r] - position[r]) / max(reach[r], 1e-9) for r in range(3)]
    amount = sum(to_centre[r] * sun[r] for r in range(3)) * 0.5 + 0.5
    return min(max(amount, 0.0), 1.0) * SELF_OCCLUSION_INFLUENCE


def night_share(batch, light):
    """What Anno 1800's night leaves of *batch*'s light (particle.fx
    timeOfDayFactor; game_lighting works it out for the hour)."""
    left = (light or {}).get("night_sprites")
    if not left or not batch.darken_at_night:
        return 1.0
    return left["additive" if batch.additive else "lit"]


def sprite_light(batch, normal, occlusion, light):
    """particle.fx psMain's light multiplier for one fragment of *batch*
    (the GPU fragment shader's reference). *light* is the game light
    ``{"ambient", "diffuse", "sun_dir"}`` or None (no sun: unlit, no
    occlusion)."""
    left = night_share(batch, light)
    if batch.additive:
        return (UNLIT_BRIGHTNESS * left,) * 3
    lit = batch.lit and light is not None
    ambient = light["ambient"] if lit else (1.0, 1.0, 1.0)
    diffuse = [1.0 + (d - 1.0) * 0.4 for d in light["diffuse"]] if lit else [1.0, 1.0, 1.0]
    if lit:
        ndl = sum(normal[r] * light["sun_dir"][r] for r in range(3)) * 0.5 + 0.5
        diffuse = [d * min(max(ndl, 0.0), 1.0) ** 2.5 for d in diffuse]
    if batch.occluded and light is not None:
        diffuse = [d * min(max(1.0 - occlusion, 0.0), 1.0) for d in diffuse]
    return tuple((a * AMBIENT_FACTOR + d * DIFFUSE_FACTOR) * left
                 for a, d in zip(ambient, diffuse))


def camera_axes(view):
    """The camera frame_draws takes, from a column-major view matrix."""
    return {"right": (view[0], view[4], view[8]), "up": (view[1], view[5], view[9]),
            "view": view}


def camera_facing(right, up):
    """The world direction toward the camera (a facing quad's normal)."""
    return _normalize(_cross(right, up), (0.0, 0.0, 1.0))


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _add_sprites(batch, live, eye):
    """Append *batch*'s material's visible particles as instance records; *eye*: the
    camera's place."""
    matrix, tint, k = batch.matrix, batch.tint, batch.material_index
    turned = not batch.aligned
    min_alpha = particle_117.MIN_ALPHA if batch.game == "117" else MIN_ALPHA
    out = batch.instances
    for particle in live:
        if particle.material != k:
            continue
        q = _normalize(particle.rotation, (0.0, 0.0, 0.0, 1.0))
        edge = 1.0
        if turned:
            facing = particle_normal.toward(eye, placed(matrix, particle.position))
            normal = _normalize(_linear(matrix, _rotate(q, (0.0, 1.0, 0.0))), facing)
            # particle.fx:188-195: own-turn quads fade edge-on.
            if batch.edge_fade:
                edge = min(8.0 * sum(a * b for a, b in zip(normal, facing)) ** 2, 1.0)
        color = particle.color
        alpha = min(max(color[3] * tint[3] * edge, 0.0), 1.0)
        if alpha < min_alpha:
            continue
        scale = batch.rgb_scale
        rect, after, lerp = particle_uv(None, None, None, batch.time, particle.index,
                                        particle.age, particle.life, params=batch.uv)
        out.extend(particle.position)
        out.extend(q)
        out.extend(particle.scale)
        out.extend((max(color[0] * tint[0] * scale, 0.0), max(color[1] * tint[1] * scale, 0.0),
                    max(color[2] * tint[2] * scale, 0.0), alpha))
        out.extend(rect)
        out.extend(after)
        out.append(lerp)
        out.append(particle_scene.wind_share(particle.age, particle.life))


def corner_vertices(batch, camera):
    """The six corners per sprite the GPU builds (gl_particles VERTEX_SHADER),
    as VERTEX_FLOATS floats each: the reference the shader follows."""
    right, up = camera["right"], camera["up"]
    eye = particle_scene.camera_place(camera["view"])
    matrix, size = batch.matrix, batch.size
    ox, oy = batch.center_offset
    anno117 = batch.game == "117"
    vertices = []
    data = batch.instances
    for start in range(0, len(data), INSTANCE_FLOATS):
        sprite = data[start:start + INSTANCE_FLOATS]
        position, q, (sx, sy, sz) = sprite[0:3], sprite[3:7], sprite[7:10]
        rgba, (u0, v0, du, dv) = sprite[10:14], sprite[14:18]
        (u1, v1), lerp = sprite[18:20], sprite[20]
        center = placed(matrix, position)
        normal = facing = particle_normal.toward(eye, center)
        if not batch.aligned:
            normal = particle_normal.flat_normal(
                _normalize(_linear(matrix, _rotate(q, (0.0, 1.0, 0.0))), facing), facing)
        center = (center[0] + batch.wind[0] * sprite[21], center[1],
                  center[2] + batch.wind[1] * sprite[21])
        corners = []
        for cx, cz, u, v in _CORNERS:
            if anno117:
                offset = particle_117.corner_offset(
                    q, (cx, cz), (sx, sy, sz), (ox, oy), batch.view_mode, right, up, size,
                    lambda local: _linear(matrix, local))
            else:
                r = _rotate(q, (cx + ox, 0.0, cz + oy))
                local = (r[0] * sx, r[1] * sy, r[2] * sz)
                if batch.aligned:
                    offset = tuple((right[c] * local[0] + up[c] * local[2]) * size
                                   for c in range(3))
                else:
                    offset = _linear(matrix, local)
            corners.append((center[0] + offset[0], center[1] + offset[1],
                            center[2] + offset[2], u0 + u * du, v0 + v * dv,
                            *rgba, u1 + u * du, v1 + v * dv, lerp,
                            *_sphere_normal(normal, offset)))
        for i in _TRIANGLES:
            vertices.extend(corners[i])
    return vertices


def _sphere_normal(quad_normal, offset):
    """functions_particle.fxh CalculateNormalWSQuadParticle: the quad's
    normal bent toward the centre-to-corner direction, so a lit sprite
    shades like a ball."""
    corner = _normalize(offset, quad_normal)
    k = SPHERE_NORMAL_CURVATURE
    return _normalize(tuple(quad_normal[c] + (corner[c] - quad_normal[c]) * k
                            for c in range(3)), quad_normal)


def ordered(batches):
    """Draw order: covering batches far to near, then additive ones (their
    sum does not depend on order), each by material Order within."""
    covering = sorted((b for b in batches if not b.additive), key=lambda b: (b.depth, b.order))
    additive = sorted((b for b in batches if b.additive), key=lambda b: b.order)
    return covering + additive


def _float(value, default):
    try:
        return float(str(value).strip())
    except ValueError:
        return default


def _number(block, tag, default):
    match = re.search(rf"<{tag}>\s*([^<\s]+)\s*</{tag}>", block, re.I)
    return _float(match.group(1), default) if match else default


def phase(index, duration):
    """Seconds a looped run is shifted by (see PHASE_STEPS)."""
    return (index % PHASE_STEPS) / PHASE_STEPS * duration


def emitter_time(record, effect, seconds):
    """Effect seconds for an entry *seconds* into its run: TimeScale times
    slower, looped runs out of step per entry."""
    time = seconds / record.get("timeScale", 1.0)
    if effect.looped:
        time += phase(record.get("index", 0), effect.duration)
    return time


def emitter_matrix(emitter, bones=None):
    """Where *emitter* stands now: its placement, or for a joint-hung one
    (``emitter.follow``, a rdm_skin.JointSeat) where the pose *bones* has
    brought that joint."""
    follow = getattr(emitter, "follow", None)
    return emitter.record["matrix"] if follow is None else follow.now(bones)


def _scaled(matrix, factor):
    """*matrix* with its axes *factor* times as long, its place unchanged."""
    return [value * factor for value in matrix[:12]] + list(matrix[12:])


def frame_draws(emitters, elapsed, camera, sheets, bones=None, night=False, eye=None,
                ground=0.0, carry=None, thins=None, scene=None, trails=None, context=None):
    """Every running emitter's empty batch headers *elapsed* viewer seconds
    in, in draw order: gl_particles samples their particles on the GPU.
    *emitters* are particle_assets.Emitter objects; *bones* is the
    package's current bone palette (None: bind pose); *night* picks between
    the effects of the day and of the night; *eye* is the camera the objects
    are sized for (unit_scale); *ground*: how far the ground was moved since
    the package was made (live_ground); *carry*: how far the exploded view
    moves an effect (exploded_motion.Explosion.carry_effect), and *thins* how much of
    it is left there (Explosion.thins); *scene*: what stands
    around them (particle_scene.Scene), None: nothing; *trails*: where the
    emitters were that leave their particles behind (particle_trail.Trails);
    *context*: what the steps that move an emitter read (owner_steps.seen)."""
    batches = []
    for emitter, seen in zip(emitters, owner_steps.seen(emitters, elapsed, eye, context)):
        if seen is None:
            continue
        record = emitter.record
        run = record.get("run") or {}
        # An actor's track elements and condition bits are on the clock of the
        # sequence it plays; an effect of its own runs on through them all.
        seconds = effect_time(run, elapsed if run.get("mode") == RUN_OWN else seen.local)
        if seconds is None:
            continue
        time = emitter_time(record, emitter.effect, seconds)
        frame = emitter.effect.frame_position(time)
        tint = live_tint(emitter, seen.local, night)
        if frame is None or tint is None or tint[3] <= 0.0:
            continue
        if seen.opacity < 1.0:
            tint = (*tint[:3], tint[3] * seen.opacity)
        matrix = emitter_matrix(emitter, bones)
        if seen.move is not None and getattr(emitter, "follow", None) is None:
            matrix = rdm_skin.mat_mul(seen.move, matrix)  # a joint moves by itself
        if seen.turn is not None:
            matrix = rdm_skin.mat_mul(matrix, seen.turn)
        share = getattr(emitter, "share_run", None)
        if share is not None and share.scale != 1.0:
            matrix = _scaled(matrix, share.scale)
        moved = (0.0,) * 3          # by the viewer, not by its owner
        lift = ground * record.get(live_ground.EXTRA, 0.0)
        if lift:
            moved = (0.0, lift, 0.0)
            matrix = [*matrix[:13], matrix[13] + lift, *matrix[14:]]
        if carry is not None:
            offset = carry(record, matrix[12:15])
            if offset is None:          # what it stands on is cut away (slice_plane)
                continue
            moved = tuple(a + b for a, b in zip(moved, offset))
            matrix = [*matrix[:12], *(a + b for a, b in zip(matrix[12:15], offset)), *matrix[15:]]
        if thins is not None and (left := thins(record)) < 1.0:
            tint = (*tint[:3], tint[3] * left)
        here = stands_with(emitter, matrix, tint, time)
        if scene is not None:
            here.update(scene.around(emitter, matrix))
        if trails is not None and not record.get("bound", True):
            here["trail"] = trails.of(emitter, time / emitter.effect.duration, matrix, moved)
            if here["trail"] is None:       # NOT FOUND, reported
                continue
        batches.extend(material_batches(emitter.effect, here, camera, sheets, frame))
    return ordered(batches)


def stands_with(emitter, matrix, tint, time):
    """What ``material_batches`` asks of *emitter*, but for the scene around it."""
    record = emitter.record
    return {"matrix": matrix, "tint": tint,
            "subImages": record.get("subImages"), "time": time,
            "textures": emitter.textures, "game": getattr(emitter, "game", "1800"),
            "maps": getattr(emitter, "maps", {}),
            "emissive": record.get("emissiveIntensity", 1.0),
            "bypassExposure": record.get("bypassExposure", False),
            "darkenAtNight": record.get("darkenAtNight", True),
            "kept": emitter.__dict__.setdefault("drawn_before", {})}


def frame_batches(emitters, elapsed, camera, sheets, bones=None):
    """frame_draws with each batch's particles sampled on the CPU (the
    reference for the GPU path); batches with nothing visible are dropped.
    Streams are not among them (particle_lines.ribbon)."""
    eye = particle_scene.camera_place(camera["view"])
    batches = []
    for batch in frame_draws(emitters, elapsed, camera, sheets, bones):
        if batch.line:
            continue
        _add_sprites(batch, batch.effect.frame(batch.time), eye)
        if batch.instances:
            batches.append(batch)
    return batches
