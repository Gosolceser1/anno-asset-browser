"""Objects that hold particle effects and no model.

117 lava_splash_01.cfg (the River asset) is two PARTICLE entries: there is no
mesh to place and none to frame the camera on. Every such CFG ships its own
bounding box (MAIN's Center and Extent: 185 of 185 in 117, 130 of 130 in
1800). It is larger than what is seen (fire_small_02: 2.6 m for a flame of
0.3 m), so the camera is framed on the sprites themselves (seen_box) and
the shipped box stands in where none shows by day.

An effect that plays once would leave the view empty after a few seconds. The
viewer repeats it (replay): a preview choice, not a rule of the game, where
the asset that spawns the effect decides when the next one comes.
"""
import itertools
import math

import cfg_text as cfg_reader
import particle_117
import particle_lines
import particle_playback
import particle_trail

SCENE_KEY = "effectBox"     # of the package's annoRdaScene record


def own_box(text):
    """``{"center", "extent"}`` of a normalized CFG's MAIN entry, or None when
    it states no box with a size."""
    head = text.split("<Config>", 2)
    own = head[1] if len(head) > 1 else ""      # MAIN's fields, before its entries
    box = {}
    for key, name in (("center", "Center"), ("extent", "Extent")):
        values = [cfg_reader.cfg_field(own, f"{name}.{axis}") for axis in "xyz"]
        if None in values:
            return None
        box[key] = [float(value) for value in values]
    return box if max(box["extent"]) > 0.0 else None


def mirrored(box):
    """*box* on the other side of the X mirror of Anno 1800 packages."""
    return {**box, "center": [-box["center"][0], *box["center"][1:]]}


def corners(box):
    """The eight corners of *box*."""
    return [tuple(middle + side * half for middle, side, half
                  in zip(box["center"], sides, box["extent"]))
            for sides in itertools.product((-1.0, 1.0), repeat=3)]


# Moments of one run at which an entry is looked for, and the most stored
# particle states per material that are measured (evenly spread over the run).
MOMENTS = 16
MOST_STATES = 400
_LEVEL = (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)
# From the front and from above: sprites that face the camera reach along both.
_CAMERAS = tuple({"right": (1.0, 0.0, 0.0), "up": up, "view": _LEVEL}
                 for up in ((0.0, 1.0, 0.0), (0.0, 0.0, -1.0)))


def _run_seconds(emitter):
    """Viewer seconds one run of *emitter* takes."""
    run = emitter.record["run"]
    effect = emitter.effect.duration * emitter.record.get("timeScale", 1.0)
    if run["mode"] != particle_playback.RUN_CLIP:
        return effect
    speed = run.get("speed") or 1.0
    return max([run.get("length", 0.0) / speed]
               + [start / speed + effect for start, _end in run.get("windows", ())])


def _plays_once(emitter):
    run = emitter.record["run"]
    if run["mode"] == particle_playback.RUN_CLIP and run.get("looped", True):
        return False
    return not emitter.effect.looped


def replay(emitters, least=0.0):
    """Repeat the effects of *emitters* that play once, all in step: each
    starts again when the longest of them is over, and after *least* seconds
    at the earliest (flying pieces take that long). Returns that time in
    seconds, 0.0 when nothing plays once."""
    once = [emitter for emitter in emitters if _plays_once(emitter)]
    seconds = max([least, *map(_run_seconds, once)])
    if seconds > 0.0:
        for emitter in once:
            emitter.record["run"]["replay"] = seconds
    return seconds


def whole_rounds(emitters, seconds):
    """At least *seconds*, in whole rounds of the longest looped sequence that
    starts one of *emitters*, so that both begin again together."""
    rounds = max((run["length"] / (run.get("speed") or 1.0)
                  for run in (emitter.record["run"] for emitter in emitters)
                  if run["mode"] == particle_playback.RUN_CLIP and run.get("looped", True)
                  and run.get("length", 0.0) > 0.0), default=0.0)
    return math.ceil(seconds / rounds) * rounds if rounds > 0.0 else seconds


def _visible_states(effect, material, min_alpha):
    """Ticks at which a particle of *material* can be seen, thinned out."""
    ticks = [first + age
             for particle, (_start, life, _span, first, _lerp) in enumerate(effect.particle_table())
             if effect.particle_materials[particle] == material
             for age in range(life) if effect.colors[first + age][3] >= min_alpha]
    return ticks[::max(1, -(-len(ticks) // MOST_STATES))]


# The rest of an instance record: neither a texture place nor the wind is needed.
_NO_PICTURE = (0.0,) * (particle_playback.INSTANCE_FLOATS - 14)


def _add_states(batch):
    """Give *batch* the particles of its whole run, not of one moment."""
    effect = batch.effect
    turns = effect.tick_quaternions()
    least = particle_117.MIN_ALPHA if batch.game == "117" else particle_playback.MIN_ALPHA
    for tick in _visible_states(effect, batch.material_index, least):
        batch.instances.extend((
            *effect.positions[tick], *turns[tick], *effect.scales[tick], *effect.colors[tick],
            *_NO_PICTURE))


def seen_box(effects):
    """The box around the sprites *effects* (particle_assets.EffectSet) show
    during a run, or None when nothing shows by day."""
    sheets = {key: image.size for key, image in effects.images.items()}
    low, high = [float("inf")] * 3, [float("-inf")] * 3
    trails = None
    if not all(emitter.record.get("bound", True) for emitter in effects.emitters):
        trails = particle_trail.Trails(particle_lines.exe_numbers(effects.game)[2])
    for emitter, camera in itertools.product(effects.emitters, _CAMERAS):
        length = _run_seconds(emitter)
        drawn = (particle_playback.frame_draws(
            [emitter], length * (step + 0.5) / MOMENTS, camera, sheets,
            trails=trails) for step in range(MOMENTS))
        for batch in next(filter(None, drawn), ()):
            if batch.line:
                for centre, half in particle_lines.places(batch):
                    low = [min(a, b - half) for a, b in zip(low, centre)]
                    high = [max(a, b + half) for a, b in zip(high, centre)]
                continue
            if batch.trail is not None:         # upright, as where it was born
                batch.matrix, _size = batch.trail.standing(batch.matrix).matrix_at(
                    0, 0.0, batch.size)
            _add_states(batch)
            values = particle_playback.corner_vertices(batch, camera)
            for axis in range(3 if values else 0):
                column = values[axis::particle_playback.VERTEX_FLOATS]
                low[axis] = min(low[axis], min(column))
                high[axis] = max(high[axis], max(column))
    if low[0] > high[0]:
        return None
    return {"center": [(a + b) * 0.5 for a, b in zip(low, high)],
            "extent": [(b - a) * 0.5 for a, b in zip(low, high)]}


def waits_for_sequence(records):
    """Whether one of the planned particle *records* is off only because
    another sequence plays it (1800 impact_brick.cfg), so a pick shows it."""
    return any(record["run"]["mode"] == particle_playback.RUN_OFF
               and record.get("damageScale", 1.0) > 0.0
               and record.get("tint", (1.0,) * 4)[3] > 0.0 for record in records)
