"""Feedback actors: the walkers, workers and animals a .fc file puts on an object.

Anno 1800 and Anno 117 read ``<object>.fc`` beside a ``.cfg`` (path rule
``0x140ca8960``: ``.cfg`` replaced by ``.fc``). Decoded in
docs/anno1800/engine/resources/ANNO1800-FILE-TYPE-ENGINE-MAP.md, "Feedback
actor spawn and placement"; the element timing comes from the two executables' compile methods, written
up with its evidence in ``docs/shared/engine/feedback-actors-timing.md``.

**PROVEN** (1800 addresses; 117 functions beside them where they differ):

* ``DummyRoot``: named dummies (Position, RotationY in radians) in the
  object's frame, grouped; a name's group is the name without its trailing
  digits and ``_``.
* ``FeedbackDefinition/FeedbackConfigs``: per config an actor list
  (``GuidVariationList``: asset GUID and Object/Variations index pairs), a
  map from feedback sequence type (0 Default, 1 Work, ...) to a
  ``SequenceDefinitions`` entry, and Loop0..Loop2 per definition. Loop 0 runs
  once, loop 1 repeats, loop 2 runs once (runner ``sub_144033e10``, the
  ``loop & 0xfffffffd`` repeat test; loop index 3 on a fresh track means
  "no loop yet").
* Spawn ``sub_140ed4ab0`` (117 config reader ``sub_14456a6f0``): the count is
  the dummies of the DummyRoot group named ``MultiplyActorByDummyCount``,
  else drawn in [ActorCount, MaxActorCount]; a CreateChance roll may skip the
  config. A config without a ``GuidVariationList`` is a ``MainObject`` (the
  building animates itself): no actor is spawned.
* Place ``0x140ed52a0``: ``StartDummyGroup_<index>``, else ``DummyName``, by
  name; world = object world * T(position) * Ry(-RotationY), no object scale;
  an unresolved name falls back to a ``SplineData`` spline (156 1800 / 49 117
  names in the shipped data, never to an ``.ifo`` dummy), then to the object
  origin. The actor then starts its DefaultState ``SequenceID``.
* A loop is a compiled timed path: elements run in file order onto a cursor
  in **milliseconds**, each adding its own duration, and the loop's length is
  their sum (``rdlf::CFeedbackElementContainer::CreateWayStepList``
  ``0x14402dfa0``). One class per element type (factory ``sub_14402b070``,
  117 ``sub_144567f70``): 0 walk, 1 play sequence, 2 wait, 3 branch,
  4 spline walk, 5 nested container, 6 show/hide, 7 barrier,
  8 lock direction, 9 scale, 10 turn, 11 random-radius walk, 12 random
  sequence of a list, 13 wander, 14 composite, 15 spline with stops.
* Durations: play/idle (``BRDI::vfunc2`` ``0x14402f570``, ``BRDO::vfunc2``
  ``0x144030060``) take ``MinPlayTime + rng[0, MaxPlayTime-MinPlayTime]`` ms,
  or ``MinPlayCount..MaxPlayCount`` x the sequence's length when MinPlayTime
  is 0. Wait (``BRDJ::vfunc2`` ``0x144031b90``) takes
  ``MinTime + rng[0, MaxTime-MinTime]`` ms. Show/hide (``BRDM::vfunc2``
  ``0x144032270`` / 117 ``0x144575200``) advances the cursor 1,200 ms when
  ``FadingMode`` is 2 and 1 ms otherwise; the show/hide event runs at cursor +
  ``TimeOffset`` and its fade ramp is 1,000 ms (117 ``0x144577b00``). In 117
  ``WaitForFading`` sets the default ``FadingMode`` (2/1) before the explicit
  tag. Scale
  (``BRDL::vfunc2`` ``0x1440311d0``) draws a factor in
  [m_MinScaleFactor, m_MaxScaleFactor] and adds 1 ms. Branch
  (``BRDG::vfunc2`` ``0x14402dca0``) walks its entries in order, drawing
  0..99 per entry, and takes the first whose ``pair1`` percentage is above
  the roll (a roll that beats none contributes nothing).
* A walk element (``BRDD``) builds a way-step list of ``{x, z, yaw}`` points
  (start dummy unless ``WalkFromCurrentPosition``, then the target dummy, or
  a random dummy of ``DummyGroup``), plays ``WalkSequence`` and lasts the
  engine path's length; the path is engine-side, not clip root motion.
  ``SpeedFactorF`` scales the movement component's base speed
  (``sub_14402c010``: ``speed = factor * base``); ``SpeedFactor`` is the same
  field as fixed point (the reader divides by 4096) and is plain float on
  type 11. A walk ends facing its direction of travel.
* A turn element (``BRDQ::vfunc2`` ``0x144031da0``) targets the current yaw
  + ``TurnAngleF`` or the direction from the actor to ``TurnToDummy``, plays
  ``TurnSequence``, and lasts the turn path's length.
* Dummy ids are never read at run time: everything resolves dummies by name
  (``StartDummy``/``TargetDummy``/``TurnToDummy``/``CenterDummy``/
  ``DummyName``); the ``...Id`` fields have no consumer.
* 117 uses the same schema with different encodings: "no sequence" is 0 (not
  -1), sequence ids are large (100691457 neutral idle, 100694785 walk), and
  the 117 build adds ``WaitForFading`` on show elements (a default for
  ``FadingMode``, 2/1, before the explicit tag; reader 0x152179db0) and
  ``SequenceEventID`` on sequence-list elements (a timed host event resolved
  through the 232-word table 0x1456727d0 and fired via host vtable +0x20;
  compile 0x1445726b0, helper 0x144572a00). Installed 117 TickFeedback and
  loop start are 0x1445755d0 / 0x144575910; its spawner/applier were not
  located, so spawn/placement rules remain the 1800 ones (INFERRED).

**INFERRED** (marked where used):

* Base walk speed. PROVEN for 1800: ``sub_14402c010`` sets the walker's
  speed to SpeedFactorF x the actor asset's ``Walking/ForwardSpeed`` (asset,
  else template, else properties.xml's default 1); the browser passes it as
  plan's *walk_speed*. Inhabitant and LandAnimal set none, so feedback people
  and animals walk at 1 unit/s x SpeedFactorF. ``WALK_SPEED_METRES_PER_SECOND``
  (5, INFERRED) only stands in when no speed is supplied (117 for now).
* A turn element lasts |shortest angle| / turn speed (``sub_141bdebd0``,
  PROVEN: the angle wraps to [-pi, pi), ms = |angle| / speed x 1000, at
  least 1 ms). The speed is the descriptor's +0x34 from the in-place
  descriptor (vfunc +0x30); the asset's ``TurnSpeedInPlace`` (117
  ``SpotTurnRotationSpeed``, 45 degrees/s) is taken as that field
  (INFERRED from the name). ``TURN_RADIANS_PER_SECOND`` (180 degrees a
  second) only stands in when no speed is supplied.
* The engine draws its min/max values from an mt19937 seeded with the clock,
  so a loop differs on every launch. The preview uses one stable seed per
  actor and dummy, so a package looks the same on every build.
* Where a sequence's length is needed but unknown here (a play/idle element
  whose duration is count-based), ``DEFAULT_SEQUENCE_SECONDS`` is used: this
  reader has no access to the actor's CFG. A viewer that does know the clip
  could stretch those steps.
* The engine may end a walk facing the target dummy's ``RotationY`` when
  ``UseTargetDummyDirection`` is set; the shipped walk dummies' ``RotationY``
  is not the direction of their leg (2,153 117 legs, mean gap 1.5 rad both
  ways), so this viewer always faces the direction of travel instead.
* A walk's duration follows the engine's speed profile (``0x141c17090``,
  _path_seconds): a walk element starts at full speed (``SpeedFactorF`` x
  the base speed), slows at corners (TurnRadius / TurnDeceleration) and
  brakes to a stop at Deceleration; consecutive walk elements are one path
  (``BRDD::vfunc1``), so the actor does not stop at the joins. Not
  reproduced: the arc that rounds each corner (legs keep their straight
  length) and the
  ``0x141c16820`` planner for descriptors with flag 4.
* A spline element (types 4 and 15) walks the ``SplineData`` polyline the
  engine walks (``sub_140cadd30``: ApproximationPoints, else ControlPoints;
  no curve is evaluated) as path steps whose duration is path length over
  speed. Points closer than the path builder's merge distance are dropped
  (read from the exe; every point is kept where it is not decoded). Not
  reproduced: the corner arcs of ``0x141c17090``.
* The show/hide fade is drawn as a scale ramp (0 to full, or full to 0, over
  the element's 1200 ms): a viewer part has no per-instance alpha, so the
  engine's dissolve cannot be shown. A hard switch is *not* used.
* A scale element's step records its value and the actor is scaled from the
  first scale element of the repeating loop (else of the intro loop) for its
  whole placement; a later scale step is carried but only changes the delta's
  scale (the viewer has no per-instance scale slot).
* One clip per actor part unless the browser splits it: the package animation
  gives each placed part clip windows built from the steps
  (``Timeline.cycle_extras`` -> ``skin_parts[i]["steps"]`` ->
  ``AssetBrowser._feedback_step_timing``), so walk and idle clips switch at
  the right times.

Viewer choices where the engine draws at random: every config spawns (no
CreateChance roll), the count is the lower bound, and the actor is entry
``index % len(list)`` so a group shows the variety. The object plays its Work
loop when it has one, else its Default loop. An actor plays a **preview
cycle** of Loop0 + Loop1: the engine runs Loop0 once, but every actor part of
a package shares the viewer's one clock and the step clip windows only line
up when the intro leads each cycle, so the preview repeats it (and Loop2, the
state-exit teardown, is carried but never reached while the loop repeats).
An actor whose loop never shows it is drawn anyway (a preview with nothing in
it helps nobody).
"""
from __future__ import annotations

import bisect
import math
import random
import re
import xml.etree.ElementTree as ET

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics
    debug_tools = None
from dataclasses import dataclass, field, replace

import shader_sources

# FeedbackSequenceType names in exe order (table 0x145123a00).
SEQUENCE_TYPES = ("Default", "Work", "LowProductivity", "Cheer", "Boosted", "Riot",
                  "RiotSpecial01", "RiotSpecial02", "RiotSpecial03")
WORK = SEQUENCE_TYPES.index("Work")
DEFAULT = SEQUENCE_TYPES.index("Default")
NO_SEQUENCE = -1

# elementType ids (factory sub_14402b070 / 117 sub_144567f70).
ELEMENT_WALK = 0
ELEMENT_IDLE = 1
ELEMENT_WAIT = 2
ELEMENT_BRANCH = 3
ELEMENT_SPLINE = 4
ELEMENT_CONTAINER = 5  # nested ElementContainer (<Elements>)
ELEMENT_SHOW = 6
ELEMENT_BARRIER = 7
ELEMENT_LOCK_DIRECTION = 8
ELEMENT_SCALE = 9
ELEMENT_TURN = 10
ELEMENT_RANDOM_WALK = 11  # a random point within RandomRadiusF of CenterDummy
ELEMENT_PLAY = 12
ELEMENT_WANDER = 13       # the same, with UseRandomDirection / RotationY
ELEMENT_SPLINE_STOPS = 15

# Movement and timing constants (see the module docstring for the split).
WALK_SPEED_METRES_PER_SECOND = 5.0  # INFERRED: the component's base speed
TURN_RADIANS_PER_SECOND = math.pi   # STAND-IN without an asset turn speed
DEFAULT_SEQUENCE_SECONDS = 2.0      # INFERRED: a count without a known clip

# The seconds one pass of a sequence takes on the actor being planned, when
# the caller knows its clips (plan's *sequence_seconds*); None otherwise.
import contextvars as _contextvars  # noqa: E402 - beside the variable it serves
_SEQUENCE_SECONDS = _contextvars.ContextVar("feedback_sequence_seconds", default=None)
_SEQUENCE_SPEED = _contextvars.ContextVar("feedback_sequence_speed", default=None)
# The planned actor's base walk speed (plan's *walk_speed*); None otherwise.
_WALK_SPEED = _contextvars.ContextVar("feedback_walk_speed", default=None)


_WALK_ACCELERATION = _contextvars.ContextVar("feedback_walk_acceleration", default=None)
# The planned actor's (Deceleration, TurnRadius, TurnDeceleration) (plan's
# *walk_motion*; 117 names them Deceleration, TurnCornerRadius,
# TurnDecelerationFactor). None: walks keep the start ramp only.
_WALK_MOTION = _contextvars.ContextVar("feedback_walk_motion", default=None)
# The planned actor's on-the-spot turn speed in radians a second (plan's
# *turn_speed*, given in degrees); None: TURN_RADIANS_PER_SECOND.
_TURN_SPEED = _contextvars.ContextVar("feedback_turn_speed", default=None)

# sub_141c17090's corner test, on the cosine of the angle between the way in
# and the way out at a path point: above it the path doubles back, below it
# the path runs straight; only corners in between are slowed.
_CORNER_COS_DOUBLES_BACK = 0.9
_CORNER_COS_STRAIGHT = -0.99
_CORNER_MIN_LEG = 0.0156       # 0x3c7f9724: a shorter leg makes no corner
_CORNER_MIN_SPEED_SHARE = 0.1  # 0x3dcccccd: a corner never drops below this


def _walk_seconds(distance: float, factor: float) -> float:
    """Seconds a walk of *distance* takes at SpeedFactorF *factor*.

    The actor starts from rest and speeds up at its asset's Acceleration to
    factor x ForwardSpeed, then cruises (sub_141c17090: covered distance =
    (t - t_a) x v + a/2 x t_a^2 + t_a x v0, t_a = (v - v0) / a). A leg too
    short to reach full speed is all acceleration: t = sqrt(2 d / a).
    This is the fallback for a planner without *walk_motion*;
    _path_seconds adds the engine's braking and corner limits.
    """
    speed = factor * _base_walk_speed()
    accel = _WALK_ACCELERATION.get()
    if not accel or accel <= 0.0:
        return distance / speed
    ramp = speed * speed / (2.0 * accel)
    if distance <= ramp:
        return math.sqrt(2.0 * distance / accel)
    return speed / accel + (distance - ramp) / speed


def _corner_limit(before, at, after, top, motion) -> float:
    """Speed limit at path point *at* between *before* and *after*
    (sub_141c17090, PROVEN): with c the cosine of the angle between the
    ways in and out, s = sqrt((1 + c) / 2) and the radius share
    f = min(TurnRadius, way in, way out / 2) / TurnRadius, the limit is
    top x max(0.1, f (1 - s) k + 1 - k), k = TurnDeceleration. The engine
    rounds the corner with an arc at that speed; the arc's shortcut is not
    reproduced, the legs keep their straight lengths.
    """
    _deceleration, radius, slowdown = motion
    in_x, in_z = before[0] - at[0], before[2] - at[2]
    out_x, out_z = after[0] - at[0], after[2] - at[2]
    way_in, way_out = math.hypot(in_x, in_z), math.hypot(out_x, out_z)
    if way_in < _CORNER_MIN_LEG or way_out < _CORNER_MIN_LEG:
        return top
    cosine = (in_x * out_x + in_z * out_z) / (way_in * way_out)
    if cosine > _CORNER_COS_DOUBLES_BACK or cosine < _CORNER_COS_STRAIGHT:
        return top
    share = min(min(radius, way_in, way_out * 0.5) / radius, 1.0) if radius > 0.0 else 1.0
    bend = math.sqrt(max((1.0 + cosine) * 0.5, 0.0))
    return top * max(_CORNER_MIN_SPEED_SHARE,
                     share * (1.0 - bend) * slowdown + 1.0 - slowdown)


def _leg_seconds(distance, v_start, v_end, top, accel, decel) -> float:
    """Seconds to cover *distance* from *v_start* to *v_end*, speeding up at
    *accel* and braking at *decel*, never above *top* (a trapezoid, or a
    triangle when the leg is too short to reach *top*)."""
    if distance <= 0.0:
        return 0.0
    peak = math.sqrt(max((2.0 * accel * decel * distance + decel * v_start * v_start
                          + accel * v_end * v_end) / (accel + decel), 0.0))
    peak = max(min(top, peak), v_start, v_end)
    if peak <= 0.0:
        return 0.0
    rising = (peak * peak - v_start * v_start) / (2.0 * accel)
    falling = (peak * peak - v_end * v_end) / (2.0 * decel)
    cruise = max(distance - rising - falling, 0.0)
    return (peak - v_start) / accel + (peak - v_end) / decel + cruise / peak


def _path_seconds(points, factor, start_full, end_full=False) -> list:
    """Seconds per leg of the way-step list *points* at SpeedFactorF *factor*.

    sub_141c17090 (PROVEN): every point gets a speed limit (the start speed,
    a corner limit inside, the end speed last), a forward pass caps each at
    sqrt(v^2 + 2 a d) (Acceleration) and a backward pass at
    sqrt(v^2 + 2 b d) (Deceleration), and each leg runs between its two
    speeds. A walk element (BRDD, sub_14402fd40) starts at full speed and
    stops at its end; random walk and wander (BRDR, BRDP) start and stop at
    rest. Without *walk_motion* each leg falls back to _walk_seconds.
    """
    lengths = [_distance(a, b) for a, b in zip(points, points[1:])]
    motion, accel = _WALK_MOTION.get(), _WALK_ACCELERATION.get()
    top = factor * _base_walk_speed()
    if motion is None or not accel or accel <= 0.0 or top <= 0.0 or motion[0] <= 0.0:
        return [_walk_seconds(length, factor) for length in lengths]
    decel = motion[0]
    limits = [top if start_full else 0.0]
    limits += [_corner_limit(points[i - 1], points[i], points[i + 1], top, motion)
               for i in range(1, len(points) - 1)]
    limits.append(top if end_full else 0.0)
    speeds = list(limits)
    for i, length in enumerate(lengths):
        speeds[i + 1] = min(speeds[i + 1], math.sqrt(speeds[i] ** 2 + 2.0 * accel * length))
    for i in range(len(lengths) - 1, -1, -1):
        speeds[i] = min(speeds[i], math.sqrt(speeds[i + 1] ** 2 + 2.0 * decel * lengths[i]))
    return [_leg_seconds(length, speeds[i], speeds[i + 1], top, accel, decel)
            for i, length in enumerate(lengths)]


def _plain_walk(step) -> bool:
    """A point-to-point walk element's leg (not a spline, wander or turn)."""
    return step.kind == "walk" and not step.path and step.speed > 0.0


def _retime_walk_runs(steps, cursor, wraps=False):
    """``(steps, cursor)`` with each run of consecutive walk legs timed as
    one engine path.

    BRDD::vfunc1 (0x14402fc50) merges consecutive walk elements into one
    path planned at the first element's speed: the actor keeps moving
    through the joins (slowing only at corners) and stops at the run's end,
    unless the run reaches the end of a repeating loop whose first element
    walks on, when it keeps full speed into the next pass. Later steps move
    by the time the run gained or lost.
    """
    if _WALK_MOTION.get() is None:
        return steps, cursor
    out, shift, i = [], 0.0, 0
    while i < len(steps):
        step = steps[i]
        if not _plain_walk(step):
            out.append(_shifted(step, shift))
            i += 1
            continue
        j = i + 1
        while (j < len(steps) and _plain_walk(steps[j])
               and steps[j].position == steps[j - 1].end_position):
            j += 1
        run = steps[i:j]
        end_full = wraps and j == len(steps) and _plain_walk(steps[0])
        seconds = _path_seconds([run[0].position] + [leg.end_position for leg in run],
                                run[0].speed, True, end_full)
        at = run[0].at + shift
        for leg, leg_seconds in zip(run, seconds):
            duration = max(leg_seconds, MIN_STEP_SECONDS)
            out.append(_shifted(leg, 0.0, at, duration))
            at += duration
        shift = at - (run[-1].at + run[-1].duration)
        i = j
    return out, cursor + shift


def _shifted(step, shift, at=None, duration=None):
    """*step* moved by *shift* seconds (or placed at *at* for *duration*)."""
    return replace(step, at=step.at + shift if at is None else at,
                               duration=step.duration if duration is None else duration)


def _base_walk_speed() -> float:
    """Base walk speed of the actor being planned: its asset's ForwardSpeed
    when the caller supplied it, else WALK_SPEED_METRES_PER_SECOND."""
    return _WALK_SPEED.get() or WALK_SPEED_METRES_PER_SECOND


def _playable(listed, start):
    """The sequence a play element runs (BRDO::vfunc2, 0x144030060).

    The engine draws one index, asks the actor for that sequence's length
    and, when it has none (the actor's CFG lacks it), tries the next ids in
    list order, wrapping once round. None when no listed id has a length:
    the element then ends at once. Without known lengths the drawn id stays.
    """
    lookup = _SEQUENCE_SECONDS.get()
    if lookup is None:
        return listed[start]
    for offset in range(len(listed)):
        sequence = listed[(start + offset) % len(listed)]
        try:
            seconds = lookup(sequence) if sequence > 0 else None
        except Exception:  # noqa: BLE001 - an unknown length counts as missing
            seconds = None
        if seconds and seconds > 0.0:
            return sequence
    return None


def _sequence_seconds(sequence) -> float:
    """One pass of *sequence* on the actor being planned: its clip when the
    caller supplied lengths, else DEFAULT_SEQUENCE_SECONDS.

    With lengths supplied, a sequence the actor lacks lasts 0: the engine
    asks the actor for its length (vfunc +0x50) and a count-based idle
    (BRDI::vfunc2, 0x14402f570) multiplies that 0, so it ends at once.
    """
    lookup = _SEQUENCE_SECONDS.get()
    if lookup is not None and sequence is not None and sequence > 0:
        try:
            seconds = lookup(sequence)
        except Exception:  # noqa: BLE001 - an unreadable length counts as missing
            seconds = None
        return float(seconds) if seconds and seconds > 0.0 else 0.0
    return DEFAULT_SEQUENCE_SECONDS
FADE_SECONDS = 1.2                  # PROVEN: 0x4b0 ms cursor advance, FadingMode 2
FADE_RAMP_SECONDS = 1.0             # PROVEN 117 0x144577b00: fade ramp 0x3e8 ms
INSTANT_SECONDS = 0.001             # PROVEN: 1 ms for any other element
MIN_STEP_SECONDS = 0.05
_MAX_STEPS = 512  # a malformed .fc must not build an endless loop

_SEQUENCE_FIELDS = ("m_IdleSequenceID", "m_SequenceIds", "WalkSequence", "TurnSequence")
_CDATA = re.compile(r"CDATA\[(-?\d+(?: -?\d+)*)\]")
_IDENTITY = (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
             0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)
_HIDDEN = (0.0,) * 16


@dataclass
class Dummy:
    name: str
    position: tuple
    rotation_y: float
    height_mode: int = 0     # HeightAdaptationMode (reader 0x14402c4d0)
    on_ground: bool = False  # the ground's height was used for it


@dataclass
class Spline:
    """A ``SplineData`` entry: the actor path an .fc names.

    The engine places an actor whose DefaultState name is not a dummy on the
    spline's first point (``0x140ed65c0`` -> ``sub_140cadd30``, points at the
    spline's +0x40/+0x48) with the yaw of its first segment, and types 4/15
    walk along it. ``points`` is the shipped ``ApproximationPoints`` polyline
    (the sampled curve) when present, else ``ControlPoints``.
    """
    name: str
    points: list = field(default_factory=list)  # [(x, y, z)]
    segment_length: float = 0.0
    # Stop indices count ControlPoints (0x14f66f060) and map through
    # ApproximationMapping (0x14f670300, record +0x58) when it is listed.
    control_count: int = 0
    mapping: list = field(default_factory=list)

    def start(self):
        """``(position, rotation_y)`` of the first point and segment."""
        if not self.points:
            return (0.0, 0.0, 0.0), 0.0
        first = self.points[0]
        if len(self.points) < 2:
            return tuple(first), 0.0
        second = self.points[1]
        return tuple(first), math.atan2(second[2] - first[2], second[0] - first[0])


@dataclass
class Element:
    """One .fc loop element: its ``elementType``, its leaf fields and its branches.

    ``branches`` are ``(weight, [Element])`` pairs from a ``BranchList``: a
    branch's ``pair1`` is its percentage, ``pair2`` holds its elements.
    """
    kind: int
    fields: dict
    branches: list = field(default_factory=list)
    elements: list = field(default_factory=list)  # type 5 container children


@dataclass
class Loop:
    dummy_name: str
    start_group: str
    sequence_id: int
    visible: bool
    elements: list  # [Element]
    # The rest of the DefaultState record (reader 0x14402d050).
    restart: bool = False   # ForceSequenceRestart
    fade: bool = False      # FadeVisibility
    reset: bool = True      # ResetToDefaultEveryLoop


@dataclass
class Config:
    actors: list  # (guid, variation)
    loops: dict  # feedback sequence type -> definition index
    definitions: list  # [Loop | None] * 3 per definition
    actor_count: int
    multiply_by: str
    global_unit: dict | None = None  # GlobalUnitDefinition, reader 0x14402d8b0
    # Remaining fields of the FeedbackConfigs config reader (1800 0x14402d200 /
    # 117 installed 0x14456ee.. region): kept so no engine-read tag is dropped.
    description: str = ""
    asset_group_names: list = field(default_factory=list)
    main_object: bool | None = None
    max_actor_count: int | None = None
    create_chance: int | None = None
    bone_link: str = ""
    render_flags: int | None = None
    ignore_root_object_xz_rotation: bool | None = None
    is_always_visible_actor: bool | None = None
    apply_scale_to_movement_speed: bool | None = None
    ignore_force_actor_variation: bool | None = None
    ignore_distance_scale: bool | None = None


@dataclass
class Document:
    dummies: dict  # name -> Dummy, first in tree order wins
    top_groups: dict  # DummyRoot child group name -> its own dummy count
    configs: list
    splines: dict = field(default_factory=dict)  # name -> Spline
    valid_sequence_ids: list = field(default_factory=list)  # FeedbackDefinition/ValidSequenceIDs
    # DummyRoot's groups in file order: [([Dummy], [the groups inside])].
    groups: list = field(default_factory=list)


@dataclass(frozen=True)
class Step:
    """One entry of an actor's playback timeline, on its phase's clock.

    ``scale`` is the actor's absolute scale during the step and ``fade`` the
    seconds a show/hide takes (PROVEN 117 0x144577b00: 1,000 ms ramp; the
    cursor advance of ``FadingMode 2`` is 1,200 ms).
    """
    at: float
    duration: float
    kind: str
    sequence: int = NO_SEQUENCE
    start_dummy: str = ""
    target_dummy: str = ""
    position: tuple = (0.0, 0.0, 0.0)
    end_position: tuple = (0.0, 0.0, 0.0)
    yaw: float = 0.0
    end_yaw: float = 0.0
    visible: bool = True
    scale: float = 1.0
    fade: float = 0.0
    path: tuple = ()  # [(x, y, z)]: a curved walk (a spline); empty = straight
    speed: float = 0.0  # a walk element's SpeedFactorF (_retime_walk_runs)
    delay: float = 0.0  # seconds after *at* before a show/hide event fires
    prior_visible: bool = True  # visibility kept during a show step's delay

    @property
    def moves(self) -> bool:
        return self.position != self.end_position or self.yaw != self.end_yaw


@dataclass
class Timeline:
    """One actor's playback: ``intro`` once, ``steps`` repeated, ``outro`` once.

    The engine runs Loop0 once, repeats Loop1 and runs Loop2 once when the
    feedback state ends (docs/shared/engine/feedback-actors-timing.md §4.7), re-placing the
    actor at the DefaultState dummy whenever the loop changes. ``steps`` and
    ``loop`` are the repeating Loop1 (unchanged from the first version, so
    existing readers keep working); ``intro``/``outro`` are Loop0/Loop2 and
    ``loop_repeat`` False makes the walk advance into the outro and hold.
    ``origin``/``origin_yaw`` describe the transform the actor was *placed*
    with, so :meth:`delta` can express a step as an offset from it, and
    ``scale`` is that placement's scale (a step's scale divides by it).
    The transport form (:meth:`to_extras` / :meth:`from_extras`) is what a
    package node carries as ``annoFeedback``.
    """
    steps: list
    loop: float
    phase: float = 0.0
    origin: tuple = (0.0, 0.0, 0.0)
    origin_yaw: float = 0.0
    scale: float = 1.0
    intro: list = field(default_factory=list)
    outro: list = field(default_factory=list)
    loop_repeat: bool = True
    intro_repeat: bool = False
    starts: list = field(default_factory=list, repr=False)
    intro_starts: list = field(default_factory=list, repr=False)
    outro_starts: list = field(default_factory=list, repr=False)
    intro_length: float = 0.0
    outro_length: float = 0.0

    def __post_init__(self) -> None:
        self.starts = [step.at for step in self.steps]
        self.intro_starts = [step.at for step in self.intro]
        self.outro_starts = [step.at for step in self.outro]
        self.intro_length = _steps_length(self.intro)
        self.outro_length = _steps_length(self.outro)
        # Path steps cache their segment lengths: a walking actor is sampled
        # every frame and must not re-measure a 40-point polyline each time.
        self._paths = {}
        for step in list(self.intro) + list(self.steps) + list(self.outro):
            if step.path:
                lengths = [math.dist(a, b) for a, b in zip(step.path, step.path[1:])]
                self._paths[id(step)] = (step.path, lengths, sum(lengths) or 1.0)

    @property
    def cycle_length(self) -> float:
        """Seconds of one preview cycle: the intro plus the repeating loop."""
        return self.intro_length + self.loop

    @property
    def total_length(self) -> float:
        """Seconds of one full pass (intro, one loop, and the outro if any)."""
        if self.intro_repeat:
            return self.cycle_length
        return (self.intro_length + self.loop
                + (0.0 if self.loop_repeat else self.outro_length))

    def step_at(self, seconds: float) -> Step | None:
        """The step the actor is in *seconds* into the timeline."""
        found = self._at(seconds)
        return found[0] if found else None

    def _at(self, seconds: float):
        """``(step, fraction through it)`` at *seconds*, or None with no steps."""
        if self.intro and self.intro_repeat:
            # A preview repeats the intro with the loop, so one cycle is
            # intro + loop and step times match the clip windows a viewer
            # builds from :meth:`cycle_extras`.
            cycle = self.cycle_length
            seconds = (seconds % cycle) if cycle > 0.0 else 0.0
            if seconds < self.intro_length:
                return self._within(self.intro, self.intro_starts, seconds)
            local = seconds - self.intro_length + self.phase
            return self._within(self.steps, self.starts,
                                (local % self.loop) if self.loop > 0.0 else local)
        if self.intro and seconds < self.intro_length:
            return self._within(self.intro, self.intro_starts, seconds)
        seconds -= self.intro_length
        if self.steps and self.loop > 0.0:
            if self.loop_repeat:
                return self._within(self.steps, self.starts,
                                    (seconds + self.phase) % self.loop)
            if seconds < self.loop:
                return self._within(self.steps, self.starts, seconds + self.phase)
            seconds -= self.loop
        if self.outro:
            if seconds < self.outro_length:
                return self._within(self.outro, self.outro_starts, seconds)
            # The state ended: hold the outro's last pose.
            return self._within(self.outro, self.outro_starts, self.outro_length)
        if self.steps:
            if self.loop_repeat:
                return self._within(self.steps, self.starts,
                                    (self.phase + max(seconds, 0.0)) % self.loop
                                    if self.loop > 0.0 else self.phase)
            return self._within(self.steps, self.starts, self.loop)
        return None

    @staticmethod
    def _within(steps, starts, seconds):
        if not steps:
            return None
        index = bisect.bisect_right(starts, seconds) - 1
        step = steps[max(index, 0)]
        fraction = 0.0
        if step.duration > 0.0:
            fraction = min(max((seconds - step.at) / step.duration, 0.0), 1.0)
        return step, fraction

    def moment(self, seconds: float):
        """``(opacity, delta)``: this timeline fades by scale, in delta."""
        return 1.0, self.delta(seconds)

    def delta(self, seconds: float):
        """Placement delta *seconds* into the timeline, or None for identity.

        ``T(position) * Ry(-yaw) * S(scale) * T(-origin)`` (column-major) is
        the offset between the actor's placed transform and where its step
        puts it, so a viewer can move an already placed part with it; a step's
        own scale (and a show/hide fade, drawn as a scale ramp because a
        viewer part has no per-instance alpha) is part of it. ``_HIDDEN``
        means the actor is not drawn (a collapsed transform, as a closed
        sequence gate does). None means it stands at its placed transform.
        """
        found = self._at(seconds)
        if found is None:
            return None
        step, fraction = found
        ratio = (step.scale / self.scale) if self.scale else step.scale
        delayed = (step.kind == "show" and step.delay > 0.0
                   and seconds < step.at + step.delay)
        effective_visible = step.prior_visible if delayed else step.visible
        if step.fade > 0.0 and not delayed:
            elapsed = max(seconds - (step.at + step.delay), 0.0)
            ramp = min(max(elapsed / step.fade, 0.0), 1.0)
            ratio *= ramp if step.visible else 1.0 - ramp
            if not step.visible and ramp >= 1.0:
                return list(_HIDDEN)
        elif not effective_visible:
            return list(_HIDDEN)
        if step.path:
            (x, y, z), heading = _path_at(self._paths[id(step)], fraction)
            yaw = heading  # placement_delta applies Ry(-yaw), so +X matches atan2(dz, dx)
        else:
            x = step.position[0] + (step.end_position[0] - step.position[0]) * fraction
            y = step.position[1] + (step.end_position[1] - step.position[1]) * fraction
            z = step.position[2] + (step.end_position[2] - step.position[2]) * fraction
            yaw_delta = step.end_yaw - step.yaw
            if step.kind == "walk" and step.duration > 0.0 and yaw_delta:
                # Turn toward the walk heading at the engine turn rate instead
                # of drifting sideways/backwards for the entire walk leg.
                turn_fraction = min(
                    1.0,
                    (fraction * step.duration)
                    / max(abs(yaw_delta) / TURN_RADIANS_PER_SECOND, 1e-6),
                )
                yaw = step.yaw + yaw_delta * turn_fraction
            else:
                yaw = step.yaw + yaw_delta * fraction
        if ((x, y, z) == tuple(self.origin) and yaw == self.origin_yaw
                and abs(ratio - 1.0) < 1e-9):
            return None
        return placement_delta(x, y, z, yaw, self.origin, self.origin_yaw, ratio)

    def to_extras(self) -> dict:
        """The JSON form a package node carries as ``annoFeedback``."""
        extras = {
            "loop": round(self.loop, 4),
            "phase": round(self.phase, 4),
            "origin": [round(value, 6) for value in self.origin],
            "originYaw": round(self.origin_yaw, 6),
            "scale": round(self.scale, 6),
            "steps": self.step_extras(),
        }
        if self.intro:
            extras["intro"] = [_step_extras(step) for step in self.intro]
        if self.outro:
            extras["outro"] = [_step_extras(step) for step in self.outro]
        if not self.loop_repeat:
            extras["loopRepeat"] = False
        if self.intro_repeat:
            extras["introRepeat"] = True
        return extras

    def step_extras(self) -> list:
        """The JSON form of the repeating loop's steps (loop-local times)."""
        return [_step_extras(step) for step in self.steps]

    def cycle_extras(self) -> list:
        """The steps on the viewer's clock: the intro, then the shifted loop.

        The browser turns these into one clip window per step
        (``_feedback_step_timing``), so their times must be the ones the
        viewer plays: an intro repeated every cycle leads and the loop's
        steps follow it.
        """
        if not (self.intro and self.intro_repeat):
            return self.step_extras()
        entries = [_step_extras(step) for step in self.intro]
        for entry in self.step_extras():
            entry["at"] = round(entry["at"] + self.intro_length, 6)
            entries.append(entry)
        return entries

    @classmethod
    def from_extras(cls, data):
        """A Timeline from :meth:`to_extras` output, or None when unusable."""
        if not isinstance(data, dict) or not data.get("steps"):
            return None
        steps = _steps_from_extras(data["steps"])
        if steps is None:
            return None
        try:
            origin = tuple(float(value) for value in data.get("origin") or (0, 0, 0))
            return cls(steps, float(data.get("loop") or 0.0), float(data.get("phase") or 0.0),
                       origin, float(data.get("originYaw") or 0.0),
                       float(data.get("scale") or 1.0),
                       _steps_from_extras(data.get("intro")) or [],
                       _steps_from_extras(data.get("outro")) or [],
                       bool(data.get("loopRepeat", True)),
                       bool(data.get("introRepeat", False)))
        except (AttributeError, TypeError, ValueError):
            return None

    def sequences(self) -> list:
        """The sequences the timeline plays, in order, without repeats."""
        seen = []
        for step in list(self.intro) + list(self.steps) + list(self.outro):
            if step.sequence > 0 and step.sequence not in seen:
                seen.append(step.sequence)
        return seen

    def dominant_sequence(self) -> int:
        """The sequence the loop spends the most seconds playing, or NO_SEQUENCE.

        Only the repeating loop counts: that is what a viewer part shows for
        most of its time.
        """
        totals = {}
        for step in self.steps:
            if step.sequence > 0:
                totals[step.sequence] = totals.get(step.sequence, 0.0) + step.duration
        if not totals:
            return NO_SEQUENCE
        return max(totals, key=lambda sequence: totals[sequence])


@dataclass
class Actor:
    guid: int
    variation: int
    matrix: list  # column-major, in the object's frame
    sequence_id: int  # NO_SEQUENCE: the DefaultState starts none
    dummy: str  # "" when placed at the object origin
    config: int
    index: int
    timeline: "Timeline | None" = None
    on_ground: bool = False     # it starts at the ground's height

    @property
    def plans_movement(self) -> bool:
        """True when the actor's loop moves, turns, shows or hides it."""
        if self.timeline is None or not hasattr(self.timeline, "steps"):
            return self.timeline is not None and self.timeline.moves
        return any(step.moves or not step.visible for step in self.timeline.steps)

    @property
    def clip_sequence(self) -> int:
        """The sequence a viewer should attach: the loop's dominant one.

        Falls back to the engine's starting sequence when the loop plays
        nothing (see ``Timeline.dominant_sequence`` for why it is not simply
        the first step's).
        """
        if self.timeline is not None:
            dominant = self.timeline.dominant_sequence()
            if dominant > 0:
                return dominant
        return self.sequence_id


@dataclass
class Plan:
    actors: list = field(default_factory=list)
    skipped: list = field(default_factory=list)  # (config index, reason)


@dataclass(frozen=True)
class ActorPlayback:
    """What one actor placement plays: its sequence and its loop timeline,
    how large it is drawn (a unit_scale record, node extra ``annoUnitScale``),
    in whose space it walks (*owner*: the world matrix of its object, node
    extra ``annoActorOwner``) and when it is out (*night*: a night_people.Night,
    None for always).

    The browser hands this to ``package_glb.merge_glb_instances`` through its
    ``sequences`` map (``ActorPlayback.sequence`` becomes the node extra
    ``annoSequence``, ``.timeline`` the ``annoFeedback`` extras).
    """
    sequence: int | None = None
    timeline: Timeline | None = None
    size: dict | None = None
    owner: list | None = None
    night: tuple | None = None


def played_sequences(actor) -> set:
    """Every sequence id *actor* plays: its placement, clip and timeline steps."""
    played = {actor.sequence_id, actor.clip_sequence}
    if actor.timeline is not None:
        played.update(actor.timeline.sequences())
    return {number for number in played if number is not None and number > 0}


def unused_windows(steps, uses) -> list:
    """``[(start, end)]`` of the steps in which a carried prop is not shown.

    *steps* are ``Timeline.cycle_extras`` entries; ``uses(sequence)`` is False
    when the actor's CFG has the sequence but it animates the prop nowhere
    (cfg_text.sequence_models). A step without a sequence (show, wait) keeps
    the state of the one before it; leading ones take the first one's.
    """
    states = [uses(int(step.get("sequence") or 0)) if int(step.get("sequence") or 0) > 0
              else None for step in steps]
    used = next((state for state in states if state is not None), True)
    windows = []
    for step, state in zip(steps, states):
        used = used if state is None else state
        start = float(step.get("at") or 0.0)
        end = start + float(step.get("duration") or 0.0)
        if used or end <= start:
            continue
        if windows and abs(windows[-1][1] - start) < 1e-6:
            windows[-1] = (windows[-1][0], end)
        else:
            windows.append((start, end))
    return windows


def fc_path(cfg_path: str) -> str:
    """The .fc the engine reads beside *cfg_path*, or "" for a non-cfg path."""
    lower = cfg_path.replace("\\", "/").lower()
    return lower[:-4] + ".fc" if lower.endswith(".cfg") else ""


# Control characters XML forbids. One shipped file carries a stray one
# between two elements (1800 dlc12 dam_construction_state_01.fc: \x01 after
# a dummy's </y>); the game still loads that building, so it is dropped.
_XML_ILLEGAL = re.compile("[\x00-\x08\x0b\x0c\x0e-\x1f]")


def config_defaults() -> dict | None:
    """FeedbackConfigs constructor defaults read from the installed game exe.

    The active game comes from ``shader_sources.current_game()`` (the browser
    installs the archive text reader with its game); without an installed
    executable the checked reads return None and absent tags stay unresolved.
    """
    game = ""
    try:
        import shader_sources
        game = shader_sources.current_game() or ""
    except Exception:  # noqa: BLE001 - standalone reader has no game context
        game = ""
    if not game:
        return None
    try:
        import engine_runtime
        return engine_runtime.feedback_config_defaults(game)
    except Exception:  # noqa: BLE001 - reads report NF and return None
        return None


def read(cf7: str, defaults: dict | None = None) -> Document:
    """A Document from .fc text as fc_codec.read_fc gives it.

    *defaults* are the constructor defaults of the game's FeedbackConfigs
    reader (``config_defaults``); None resolves them from the active game.
    """
    if defaults is None:
        defaults = config_defaults()
    root = ET.fromstring("<root>" + _XML_ILLEGAL.sub("", cf7) + "</root>")
    dummies, top_groups = {}, {}
    dummy_root = root.find("DummyRoot")
    if dummy_root is not None:
        for group in _items(dummy_root.find("Groups")):
            top_groups.setdefault(_text(group, "Name"), len(_items(group.find("Dummies"))))
        _collect_dummies(dummy_root, dummies)
    definition = root.find("FeedbackDefinition")
    valid = _ints(definition.find("ValidSequenceIDs")) if definition is not None else []
    configs = [_config(item, defaults) for item in
               _items(root.find("FeedbackDefinition/FeedbackConfigs"))]
    return Document(dummies, top_groups, configs,
                    _splines(root.find("SplineData")), valid, _group_tree(dummy_root))


def plan(document: Document, sequence_type: int = WORK, sequence_seconds=None,
         walk_speed=None, walk_acceleration=None, sequence_speed=None,
         walk_motion=None, turn_speed=None) -> Plan:
    """The actors *document* places when its object plays *sequence_type*.

    A config without that type uses its Default loop. Each actor is placed at
    its DefaultState dummy (a name that is not a dummy resolves to a spline's
    first point, as the engine's ``0x140ed65c0`` fallback does) and gets the
    timeline the engine plays: Loop0 once, then Loop1 repeated.

    *sequence_seconds(guid, variation, sequence)* gives one pass of a
    sequence on that actor (its clip), so a count-based play element lasts
    count x that pass as in the engine (BRDI/BRDO vfunc2); without it, or
    when it returns None, DEFAULT_SEQUENCE_SECONDS stands in.

    *walk_speed(guid)* gives the actor asset's base walk speed (its
    ``Walking/ForwardSpeed``, which ``sub_14402c010`` multiplies by the
    element's SpeedFactorF); without it, or when it returns None,
    WALK_SPEED_METRES_PER_SECOND stands in. *walk_acceleration(guid)* gives
    its ``Walking/Acceleration`` (the start-up ramp, see _walk_seconds);
    without it a walk runs at full speed from the start.
    *walk_motion(guid)* gives its ``(Deceleration, TurnRadius,
    TurnDeceleration)``; with it walks follow the engine's speed profile
    (_path_seconds, _retime_walk_runs): braking at the end, slowing at corners.
    *turn_speed(guid)* gives its on-the-spot turn speed in degrees a second
    (``TurnSpeedInPlace``); without it turns use TURN_RADIANS_PER_SECOND.
    *sequence_speed(guid, variation, sequence)* gives a sequence's CFG
    <Speed>, the factor of a walk whose SpeedFactorF is 0 (_speed_factor).
    """
    result = Plan()
    for number, config in enumerate(document.configs):
        definition = config.loops.get(sequence_type, config.loops.get(DEFAULT))
        if definition is None or not 0 <= definition < len(config.definitions):
            result.skipped.append((number, "no loop for the sequence"))
            continue
        loops = config.definitions[definition]
        shown = loops[1] or next((loop for loop in loops if loop), None)
        if shown is None:
            result.skipped.append((number, "definition has no loop"))
            continue
        if not (_makes_visible(shown) or (loops[0] and _makes_visible(loops[0]))):
            result.skipped.append((number, "never shown"))
            continue
        if config.main_object or not config.actors:
            result.skipped.append(
                (number, "no GuidVariationList (MainObject: the building animates itself)"))
            continue
        for index in range(_count(document, config)):
            # The actor starts in Loop0: when Loop1's DefaultState names no
            # dummy, Loop0's does (canalbridge_01 config 0: walk_0; it was
            # at the origin; 123 1800 actors in 33 packages).
            dummy = (_placement(document, shown, index)
                     or (_placement(document, loops[0], index) if loops[0] else None))
            guid, variation = config.actors[index % len(config.actors)]
            seed = _seed(number, index, dummy)
            # A scale element draws its factor in [min, max] (BRDL); the scale
            # mostly sits in Loop0, so the repeating loop is asked first and
            # the intro loop second.
            draw = random.Random(seed)
            scale = (_scale(shown, draw) or (_scale(loops[0], draw) if loops[0] else None)
                     or 1.0)
            lengths = None
            if sequence_seconds is not None:
                lengths = (lambda sequence, _g=guid, _v=variation:
                           sequence_seconds(_g, _v, sequence))
            token = _SEQUENCE_SECONDS.set(lengths)
            speeds = None
            if sequence_speed is not None:
                speeds = (lambda sequence, _g=guid, _v=variation:
                          sequence_speed(_g, _v, sequence))
            sequence_speed_token = _SEQUENCE_SPEED.set(speeds)
            base = walk_speed(guid) if walk_speed is not None else None
            speed_token = _WALK_SPEED.set(base if base and base > 0.0 else None)
            accel = walk_acceleration(guid) if walk_acceleration is not None else None
            accel_token = _WALK_ACCELERATION.set(accel if accel and accel > 0.0 else None)
            motion = walk_motion(guid) if walk_motion is not None else None
            motion_token = _WALK_MOTION.set(motion)
            degrees = turn_speed(guid) if turn_speed is not None else None
            turn_token = _TURN_SPEED.set(math.radians(degrees) if degrees and degrees > 0.0
                                         else None)
            try:
                timeline = build_timeline(document, shown, seed, scale, dummy,
                                          intro_loop=loops[0], outro_loop=loops[2],
                                          preview_cycle=True)
            finally:
                _SEQUENCE_SECONDS.reset(token)
                _SEQUENCE_SPEED.reset(sequence_speed_token)
                _WALK_SPEED.reset(speed_token)
                _WALK_ACCELERATION.reset(accel_token)
                _WALK_MOTION.reset(motion_token)
                _TURN_SPEED.reset(turn_token)
            result.actors.append(Actor(
                guid, variation, actor_matrix(dummy, scale), starting_sequence(shown),
                dummy.name if dummy else "", number, index, timeline))
    return result


def build_timeline(document: Document, loop: Loop, seed: int = 0,
                   scale: float = 1.0, placement: Dummy | None = None,
                   intro_loop: Loop | None = None,
                   outro_loop: Loop | None = None,
                   preview_cycle: bool = False) -> Timeline | None:
    """The playback timeline of one definition, or None when it holds no step.

    *placement* is the dummy the actor is placed at (the loop's DefaultState
    pick), so the timeline's origin is that transform. *intro_loop* (Loop0)
    runs before *loop* (Loop1, repeated) and *outro_loop* (Loop2) is the
    teardown the engine plays when the feedback state ends. *preview_cycle*
    repeats the intro with the loop: a viewer plays every actor part on one
    shared clock, and the step clip windows (``cycle_extras``) line up only
    when the intro leads every cycle. Elements run in file order on the cursor
    as the engine's compile methods do; a branch contributes the elements of
    the branch its roll picks, and *seed* makes those rolls (and the min/max
    durations) repeat on every build.
    """
    origin = tuple(placement.position) if placement is not None else (0.0, 0.0, 0.0)
    # A yaw is always a RotationY (0x140ed6140 places with Ry(-RotationY), a
    # walk's is atan2(dz, dx)). Stored negated, every actor that starts turned
    # walked its path rotated about its start (1800 factory_01's engineer: 4.6
    # outside the plot) and faced the wrong way.
    origin_yaw = placement.rotation_y if placement is not None else 0.0
    rng = random.Random(seed)
    steps, cursor = _walk_elements(loop.elements, document, rng, origin,
                                   origin_yaw, scale, 0.0)
    steps, cursor = _retime_walk_runs(steps, cursor, wraps=True)
    if not steps:
        return None
    intro = _phase_steps(intro_loop, document, origin, origin_yaw, scale, rng)
    outro = _phase_steps(outro_loop, document, origin, origin_yaw, scale, rng)
    return Timeline(steps, max(cursor, MIN_STEP_SECONDS), 0.0, origin, origin_yaw,
                    scale, intro, outro, True, bool(preview_cycle and intro))


def _phase_steps(loop, document, origin, origin_yaw, scale, rng):
    """The steps of an intro/outro loop, starting from the placement again.

    The engine re-applies the DefaultState when the loop changes, which puts
    the actor back on its dummy (docs/shared/engine/feedback-actors-timing.md §4.5), so an
    intro/outro starts from the same origin as the repeating loop.
    """
    if loop is None:
        return []
    steps, cursor = _walk_elements(loop.elements, document, rng, origin,
                                   origin_yaw, scale, 0.0)
    return _retime_walk_runs(steps, cursor)[0]


def starting_sequence(loop: Loop) -> int:
    """The DefaultState sequence, else the first one an element plays."""
    if loop.sequence_id > 0:
        return loop.sequence_id
    for element in loop.elements:
        for name in _SEQUENCE_FIELDS:
            values = _numbers(element.fields.get(name, ""))
            if values and values[0] > 0:
                return values[0]
    return NO_SEQUENCE


def ordered_sequences(loop: Loop | None) -> list:
    """The sequence ids *loop* starts on its actor, in order: its DefaultState's,
    then one for each element that plays a single one (type 1)."""
    if loop is None:
        return []
    return [loop.sequence_id, *(_int(element.fields.get("m_IdleSequenceID", str(NO_SEQUENCE)))
                                for element in loop.elements if element.kind == ELEMENT_IDLE)]


def actor_matrix(dummy: Dummy | None, scale: float) -> list:
    """T(position) * Ry(-RotationY) * S(scale), column-major (0x140ed6140)."""
    x, y, z = dummy.position if dummy else (0.0, 0.0, 0.0)
    angle = -dummy.rotation_y if dummy else 0.0
    cos, sin = math.cos(angle) * scale, math.sin(angle) * scale
    return [cos, 0.0, -sin, 0.0,
            0.0, scale, 0.0, 0.0,
            sin, 0.0, cos, 0.0,
            x, y, z, 1.0]


def placement_delta(x: float, y: float, z: float, yaw: float,
                    origin: tuple, origin_yaw: float, scale: float = 1.0) -> list:
    """``T(x, y, z) * Ry(-yaw) * S(scale) * T(-origin)``, column-major.

    The transform that moves a placement generated for *origin* at
    *origin_yaw* to *yaw* at (x, y, z) with its scale multiplied by *scale*:
    the position the actor stands at, seen from where it was placed. The
    scale sits between the rotation and the origin, so it scales the actor
    about its own position (a step's scale, or a fade drawn as a ramp).
    """
    angle = -(yaw - origin_yaw)
    cos, sin = math.cos(angle) * scale, math.sin(angle) * scale
    ox, oy, oz = origin
    return [cos, 0.0, -sin, 0.0,
            0.0, scale, 0.0, 0.0,
            sin, 0.0, cos, 0.0,
            x - (cos * ox + sin * oz), y - scale * oy,
            z - (-sin * ox + cos * oz), 1.0]


def variation_index(variation: int, count: int) -> int:
    """Object/Variations entry for *variation* (sub_140ca60e0: read as
    unsigned, modulo the count, so -1 picks the last of 2^32 mod count)."""
    return (variation & 0xFFFFFFFF) % count if count else 0


def element_field(elements, name: str, default: str = "") -> str:
    """The value of *name* on the first element (branches/containers included)."""
    for element in elements or ():
        value = element.fields.get(name)
        if value is not None:
            return value
        for _weight, branch in element.branches:
            found = element_field(branch, name, "")
            if found:
                return found
        if element.elements:
            found = element_field(element.elements, name, "")
            if found:
                return found
    return default


def _show_fading_mode(fields) -> int:
    """117 BRDM FadingMode (reader 0x152179db0, ctor default 1).

    ``WaitForFading`` is read first and sets the default to 2 (true) or 1
    (false); an explicit ``FadingMode`` then overrides it.  An absent
    WaitForFading leaves the constructor's 1.
    """
    mode = 1
    if "WaitForFading" in fields:
        mode = 2 if _int(fields.get("WaitForFading", "0")) != 0 else 1
    if "FadingMode" in fields:
        mode = _int(fields.get("FadingMode", str(mode)))
    return mode


def _walk_elements(elements, document, rng, position, yaw, scale, cursor, depth=0,
                   visible=True):
    """``(steps, cursor)`` for *elements* run in order from *position*/*yaw*.

    Every step carries the visibility the actor is in during it: a show/hide
    changes it from that step on (a preview keeps an actor visible until its
    own data hides it), and a fade is only a real change when the state
    actually differs from the previous step's.
    """
    steps = []
    for element in elements:
        if len(steps) >= _MAX_STEPS or depth > 8:
            break
        kind, fields = element.kind, element.fields
        if kind == ELEMENT_SPLINE or kind == ELEMENT_SPLINE_STOPS:
            # A spline element walks the named SplineData polyline: its points
            # are way steps in order (reversed by FollowBackwards), preceded
            # by a leg to the spline's start when MoveToSplineStart is set.
            # A name the lookup (sub_140cadd30) does not find gives no points,
            # and a walk needs two (0x14402fd40): the element adds no time.
            spline = document.splines.get(fields.get("SplineName", "").strip())
            if spline is None or len(spline.points) < 2:
                _dbg("feedback", "spline element walks nothing",
                     spline=fields.get("SplineName", ""),
                     points=0 if spline is None else len(spline.points))
                continue
            points = [tuple(point) for point in spline.points]
            if _flag(fields, "FollowBackwards"):
                points.reverse()
            found, cursor, position, yaw = _spline_steps(
                kind, fields, points, rng, cursor, position, yaw, visible, scale,
                spline.control_count or len(points), spline.mapping)
            steps.extend(found)
        elif kind == ELEMENT_WALK:
            start_name = fields.get("StartDummy", "").strip()
            target_name = fields.get("TargetDummy", "").strip()
            from_current = fields.get("WalkFromCurrentPosition", "0").strip() == "1"
            speed = _speed_factor(fields)
            sequence = _int(fields.get("WalkSequence", "0"))
            # The way-step list is (start dummy unless WalkFromCurrentPosition,
            # target dummy); the actor walks it in order, so a walk that names
            # a start dummy elsewhere gets a first leg to that dummy.
            legs = []
            if start_name and not from_current:
                legs.append(tuple(_dummy_position(document, start_name, position)))
            legs.append(tuple(_dummy_position(document, target_name, position))
                        if target_name else tuple(position))
            for leg in legs:
                span = _distance(position, leg)
                if span <= 0.0:
                    continue
                duration = max(_walk_seconds(span, speed), MIN_STEP_SECONDS)
                # The engine ends a walk facing its direction of travel (the
                # way step's yaw; BRDD::vfunc9 appends {x, z, yaw}). The
                # shipped walk dummies' RotationY is NOT that direction
                # (2,153 117 legs, mean gap 1.5 rad both ways), so the target
                # dummy's own yaw is not used (INFERRED, see the docstring).
                heading = _nearest_angle(yaw, math.atan2(leg[2] - position[2],
                                                        leg[0] - position[0]))
                steps.append(Step(cursor, duration, "walk", sequence, start_name,
                                  target_name, tuple(position), tuple(leg), yaw,
                                  heading, visible, scale, speed=speed))
                position, yaw = leg, heading
                cursor += duration
        elif kind == ELEMENT_IDLE or kind == ELEMENT_PLAY:
            sequence = _int(fields.get("m_IdleSequenceID", "0"))
            if kind == ELEMENT_PLAY:
                listed = _numbers(fields.get("m_SequenceIds", ""))
                sequence = (_playable(listed, rng.randrange(len(listed)))
                            if listed else NO_SEQUENCE)
            if sequence is None:
                # BRDO::vfunc2: no listed sequence exists on the actor, so
                # the element ends at once and plays nothing.
                continue
            duration = max(_play_duration(fields, rng, sequence), 0.0)
            if duration > 0.0:
                steps.append(Step(cursor, duration,
                                  "play" if kind == ELEMENT_PLAY else "idle", sequence,
                                  position=tuple(position), end_position=tuple(position),
                                  yaw=yaw, end_yaw=yaw, visible=visible, scale=scale))
            cursor += duration
        elif kind == ELEMENT_WAIT:
            duration = max(_uniform(fields, "MinTime", "MaxTime", rng) / 1000.0, 0.0)
            if duration > 0.0:
                steps.append(Step(cursor, duration, "wait",
                                  position=tuple(position), end_position=tuple(position),
                                  yaw=yaw, end_yaw=yaw, visible=visible, scale=scale))
            cursor += duration
        elif kind == ELEMENT_SHOW:
            shown = fields.get("ShowObject", "").strip() == "1"
            fading_mode = _show_fading_mode(fields)
            # 117 reader 0x152179db0 / ctor 0x14456c7b2: default FadingMode 1;
            # WaitForFading (when present) sets it to 2/1; explicit FadingMode
            # overrides. Compile 0x144575200 advances the cursor by 1,200 ms
            # only for mode 2, else 1 ms; event Execute 0x144577b00 ramps for
            # 1,000 ms (0x3e8) when mode != 0 and the state changes.
            fade = (FADE_RAMP_SECONDS
                    if fading_mode != 0 and shown != visible else 0.0)
            duration = (FADE_SECONDS if fading_mode == 2
                        else INSTANT_SECONDS)
            # 117 compile 0x144575200 / 1800 0x144032270: the show/hide event
            # sits at cursor + TimeOffset while the cursor itself advances the
            # fade duration; the actor keeps its previous visibility until the
            # event fires. A TimeOffset longer than the cursor advance lies in
            # a later step and is not represented by the sequential Step list.
            offset = max(_field_float(fields, "TimeOffset", 0.0), 0.0) / 1000.0
            delay = offset if offset <= duration else 0.0
            steps.append(Step(cursor, duration, "show",
                              position=tuple(position), end_position=tuple(position),
                              yaw=yaw, end_yaw=yaw, visible=shown, scale=scale,
                              fade=fade, delay=delay, prior_visible=visible))
            visible = shown
            cursor += duration
        elif kind == ELEMENT_TURN:
            # The engine turns the short way round (sub_141bdebd0).
            turn = _nearest_angle(yaw, _turn(fields, document, position, yaw))
            duration = max(abs(turn - yaw) / (_TURN_SPEED.get() or TURN_RADIANS_PER_SECOND),
                           INSTANT_SECONDS)
            steps.append(Step(cursor, duration, "turn",
                              _int(fields.get("TurnSequence", "0")),
                              target_dummy=fields.get("TurnToDummy", "").strip(),
                              position=tuple(position), end_position=tuple(position),
                              yaw=yaw, end_yaw=turn, visible=visible, scale=scale))
            yaw, cursor = turn, cursor + duration
        elif kind == ELEMENT_SCALE:
            scale = _scale_of(fields, rng) or scale
            steps.append(Step(cursor, INSTANT_SECONDS, "scale",
                              position=tuple(position), end_position=tuple(position),
                              yaw=yaw, end_yaw=yaw, visible=visible, scale=scale))
            cursor += INSTANT_SECONDS
        elif kind == ELEMENT_RANDOM_WALK or kind == ELEMENT_WANDER:
            centre = _dummy_position(document, fields.get("CenterDummy", "").strip(), position)
            radius = _field_float(fields, "RandomRadiusF", 0.2)
            angle = rng.random() * 2.0 * math.pi
            target = (centre[0] + math.cos(angle) * radius, centre[1],
                      centre[2] + math.sin(angle) * radius)
            sequence = _int(fields.get("WalkSequence", "0"))
            speed = _speed_factor(fields)
            # BRDR/BRDP plan a one-leg path from rest to rest.
            duration = max(_path_seconds([tuple(position), tuple(target)], speed,
                                         False)[0], MIN_STEP_SECONDS)
            turn = (-_field_float(fields, "RotationY", 0.0)
                    if kind == ELEMENT_WANDER and fields.get("UseRandomDirection",
                                                                 "1").strip() != "1"
                    else yaw)
            steps.append(Step(cursor, duration, "wander",
                              sequence, position=tuple(position),
                              end_position=tuple(target), yaw=yaw, end_yaw=turn,
                              visible=visible, scale=scale))
            position, yaw = target, turn
            cursor += duration
        elif kind == ELEMENT_BRANCH:
            # The engine re-rolls 0..99 for each branch in file order and
            # takes the first one whose percentage beats the roll; a roll
            # that beats none contributes nothing and the loop runs on.
            chosen = _branch(element, rng)
            if chosen:
                nested, cursor = _walk_elements(chosen, document, rng, position, yaw,
                                                scale, cursor, depth + 1, visible)
                steps.extend(nested)
                if nested:
                    position = nested[-1].end_position
                    yaw = nested[-1].end_yaw
        elif kind == ELEMENT_CONTAINER:
            # Type 5 nested ElementContainer (factory sub_14402b070 case 5,
            # reader 0x14402e1d0 tag Elements): its child list runs in order
            # like an inline sequence of the enclosing loop.
            nested, cursor = _walk_elements(element.elements, document, rng,
                                            position, yaw, scale, cursor,
                                            depth + 1, visible)
            steps.extend(nested)
            if nested:
                position = nested[-1].end_position
                yaw = nested[-1].end_yaw
        # Types 7 (barrier), 8 (lock direction) and 15 (spline stops) carry no
        # position, facing or visibility of their own here; they only reset a
        # gameplay pointer (barrier, spline stop) or a flag (lock direction).
    return steps, cursor


def _play_duration(fields, rng, sequence=None) -> float:
    """Seconds a play/idle element lasts (BRDI::vfunc2, BRDO::vfunc2).

    Uniform[MinPlayTime, MaxPlayTime] in milliseconds; when MinPlayTime is
    not positive, uniform[MinPlayCount, MaxPlayCount] times the sequence's
    length: its clip's when the planner was given lengths (_sequence_seconds).
    """
    minimum = _int(fields.get("MinPlayTime", "0"))
    if minimum > 0:
        return _uniform(fields, "MinPlayTime", "MaxPlayTime", rng) / 1000.0
    low = _int(fields.get("MinPlayCount", "0"))
    if low > 0:
        high = max(_int(fields.get("MaxPlayCount", "0")), low)
        plays = low + (rng.randrange(high - low + 1) if high > low else 0)
        return plays * _sequence_seconds(sequence)
    return 0.0


def _turn(fields, document, position, yaw) -> float:
    """The facing a turn element ends on, as a ``RotationY``.

    Its facing plus ``TurnAngleF`` (0x144031da0) when no ``TurnToDummy`` is named, else the
    direction from the actor to that dummy (``BRDQ::vfunc2`` computes
    ``atan2`` of the offset; the placement applies ``Ry(-yaw)``).
    """
    name = fields.get("TurnToDummy", "").strip()
    if name:
        dummy = document.dummies.get(name)
        if dummy is not None:
            dx = dummy.position[0] - position[0]
            dz = dummy.position[2] - position[2]
            if dx or dz:
                return math.atan2(dz, dx)
    return yaw + _field_float(fields, "TurnAngleF", 0.0)


def _branch(element: Element, rng):
    """The branch the element's own rolls pick, or [] when none wins.

    ``BRDG::vfunc2`` walks the branches in file order, drawing a fresh 0..99
    roll for each; a branch is taken when its ``pair1`` percentage is above
    the roll (a percentage of 100 or more always wins).
    """
    for weight, branch in element.branches:
        if weight >= 100 or rng.randrange(100) < max(weight, 0):
            return branch
    return []


def _seed(config: int, index: int, dummy) -> int:
    """A stable seed per actor, so a package's rolls never change."""
    name = dummy.name if dummy is not None else ""
    return (config * 1_000_003) ^ (index * 7919) ^ (sum(ord(c) for c in name) * 31)


def _dummy_position(document: Document, name: str, fallback: tuple) -> tuple:
    dummy = document.dummies.get(name) if name else None
    return tuple(dummy.position) if dummy is not None else tuple(fallback)


def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


def _merge_distance():
    """The path builder's point merge distance for the active game, or None."""
    try:
        import shader_sources
        import engine_runtime
        game = shader_sources.current_game() or ""
        return engine_runtime.path_point_merge_distance(game) if game else None
    except Exception:  # noqa: BLE001 - reads report NF and return None
        return None


def _flag(fields, name) -> bool:
    """A .fc bool as the engine parses it (sub_14008be00: text != "0")."""
    text = fields.get(name)
    return text is not None and text.strip() != "0"


def _decimate(points, spacing) -> list:
    """*points* with those closer than *spacing* to the last kept one dropped
    (the path builder's point cleaner, ``sub_141c1ab20``; which point of a
    close pair it keeps is INFERRED). Every point when *spacing* is None."""
    if spacing is None:
        return [tuple(point) for point in points]
    kept = [tuple(points[0])] if points else []
    for point in points[1:]:
        if math.dist(tuple(point), kept[-1]) >= spacing:
            kept.append(tuple(point))
    if points and kept[-1] != tuple(points[-1]):
        kept.append(tuple(points[-1]))
    return kept


def _path_length(points) -> float:
    return sum(math.dist(a, b) for a, b in zip(points, points[1:]))


def _path_at(segments, fraction: float):
    """``((x, y, z), heading)`` *fraction* of the way along a polyline.

    *segments* is ``(points, lengths, total)`` as ``Timeline`` caches it.
    """
    points, lengths, total = segments
    if len(points) < 2:
        point = points[0] if points else (0.0, 0.0, 0.0)
        return tuple(point), 0.0
    wanted = min(max(fraction, 0.0), 1.0) * total
    walked = 0.0
    for index, length in enumerate(lengths):
        if walked + length >= wanted or index == len(lengths) - 1:
            part = (wanted - walked) / length if length > 0.0 else 0.0
            part = min(max(part, 0.0), 1.0)
            first, second = points[index], points[index + 1]
            point = tuple(a + (b - a) * part for a, b in zip(first, second))
            return point, math.atan2(second[2] - first[2], second[0] - first[0])
        walked += length
    return tuple(points[-1]), 0.0


def _nearest_angle(current: float, target: float) -> float:
    """*target* folded to the turn nearest *current* (so a yaw lerp is short)."""
    turn = (target - current + math.pi) % (2.0 * math.pi) - math.pi
    return current + turn


def _spline_stops(kind, fields, count, rng, mapping=()) -> list:
    """The walked-point indices a spline element stops at (sub_144031010).

    ``StopIndices`` when listed; else every control point index 0..count-1
    with random ones dropped until ``RandomStops`` remain (0 stops: walk
    straight through). *count* is the ControlPoints count (0x14f66f060);
    each stop is then mapped through ``ApproximationMapping`` (0x14f670300)
    when the spline lists one, giving an index into the walked points.
    Only spline-with-stops elements carry these fields.
    """
    if kind != ELEMENT_SPLINE_STOPS:
        return []
    listed = [index for index in _numbers(fields.get("StopIndices", "")) if 0 <= index < count]
    if not listed:
        keep = min(max(_int(fields.get("RandomStops", "0")), 0), count)
        listed = list(range(count))
        while len(listed) > keep:
            del listed[rng.randrange(len(listed))]
    if mapping:
        return [mapping[index] for index in listed if index < len(mapping)]
    return listed


def _section_seconds(points, speed) -> float:
    """Seconds one spline section takes: planned from rest to rest
    (sub_144030980 passes start and end speed 0), else the start ramp."""
    if _WALK_MOTION.get() is None:
        return _walk_seconds(_path_length(points), speed)
    return sum(_path_seconds(points, speed, False))


def _spline_steps(kind, fields, points, rng, cursor, position, yaw, visible, scale,
                  control_count=None, mapping=()):
    """``(steps, cursor, position, yaw)`` for a spline element (BRCW::vfunc2).

    The engine walks the spline in sections, from the last stop to the next
    stop index, each planned from rest to rest; at each stop it plays one
    of ``SequenceIds`` drawn at random (the next playable one when the
    drawn one is missing) for one pass, and the element ends when none is
    playable. After the last stop it walks on to the spline's end. A plain
    spline is one section. Only a plain spline with MoveToSplineStart starts
    from where the actor stands (BRDH::vfunc9 0x14402e510 prepends the
    current position); a spline with stops never does (0x144030980), so the
    actor starts on the first point. Points closer than the engine's merge
    distance are dropped (_decimate).
    """
    steps = []
    name = fields.get("SplineName", "").strip()
    speed = _speed_factor(fields)
    sequence = _int(fields.get("WalkSequence", "0"))
    listed = [number for number in _numbers(fields.get("SequenceIds", "")) if number > 0]
    stops = _spline_stops(kind, fields,
                          len(points) if control_count is None else control_count,
                          rng, mapping)
    last = len(points) - 1
    previous = 0
    first = kind == ELEMENT_SPLINE and _flag(fields, "MoveToSplineStart")
    merge = _merge_distance()

    def walk_to(index):
        nonlocal cursor, position, yaw, first
        section = points[previous:index + 1]
        if first:
            section = [tuple(position)] + section
            first = False
        if len(section) < 2 or _path_length(section) <= 0.0:
            return
        duration = max(_section_seconds(section, speed), MIN_STEP_SECONDS)
        path = _decimate(section, merge)
        steps.append(Step(cursor, duration, "walk", sequence, name, "",
                          tuple(section[0]), tuple(section[-1]), yaw, yaw, True, scale,
                          path=tuple(path)))
        position = tuple(section[-1])
        yaw = math.atan2(path[-1][2] - path[-2][2], path[-1][0] - path[-2][0])
        cursor += duration

    for stop in stops:
        walk_to(stop)
        previous = stop
        played = _playable(listed, rng.randrange(len(listed))) if listed else None
        if played is None:
            return steps, cursor, position, yaw
        seconds = _sequence_seconds(played)
        steps.append(Step(cursor, seconds, "play", played, position=tuple(position),
                          end_position=tuple(position), yaw=yaw, end_yaw=yaw,
                          visible=visible, scale=scale))
        cursor += seconds
    if previous < last:
        walk_to(last)
    return steps, cursor, position, yaw


def _distance(a, b) -> float:
    return math.dist(a, b)


def _speed_factor(fields) -> float:
    """The element's speed factor: ``SpeedFactorF``, else ``SpeedFactor``;
    when that is not positive, the walk sequence's own speed.

    The walk element passes its factor to the actor's movement (vfunc5 of
    UTO 0x140ed7e20 / EEG 0x140ed6f40): a positive one is used as it is,
    otherwise vfunc6 looks the WalkSequence up in the actor's per-sequence
    table (sub_140ca8820, keyed by sequence id) and uses its speed, 1 when
    absent. That table is read as the model CFG's SEQUENCE <Speed> (INFERRED:
    the same key and a float; 1800 ships 56 SpeedFactorF 0 walks in
    food_colony01_03 alone).

    Both are authored on the same scale (0.2 for a stroll, 1 for a run); the
    engine multiplies the value into the movement component's base speed
    (``sub_14402c010``). Its fallback reader divides ``SpeedFactor`` by 4096,
    which would leave every shipped wander element (0.2-0.5) at zero speed,
    so the authored value is used as it stands (INFERRED).
    """
    if fields.get("SpeedFactorF", "").strip():
        factor = _field_float(fields, "SpeedFactorF", 0.0)
    else:
        factor = _field_float(fields, "SpeedFactor", 0.0)
    if factor > 0.0:
        return factor
    return _walk_sequence_speed(_int(fields.get("WalkSequence", "0")))


def _walk_sequence_speed(sequence) -> float:
    """The actor CFG's <Speed> for *sequence*, 1 when unknown (vfunc6)."""
    lookup = _SEQUENCE_SPEED.get()
    if lookup is None or sequence <= 0:
        return 1.0
    try:
        speed = lookup(sequence)
    except Exception:  # noqa: BLE001 - an unreadable speed counts as absent
        speed = None
    return float(speed) if speed and speed > 0.0 else 1.0


def _scale_of(fields, rng=None) -> float | None:
    """A scale element's factor: the engine draws it in [min, max] (BRDL)."""
    try:
        low = float(fields.get("m_MinScaleFactor", ""))
        high = float(fields.get("m_MaxScaleFactor", ""))
    except ValueError:
        return None
    if low <= 0.0 or high <= 0.0:
        return None
    if high <= low:
        return low
    if rng is None:
        return (low + high) / 2.0
    return low + rng.random() * (high - low)


def _uniform(fields, low_name: str, high_name: str, rng) -> float:
    """A value in [low, high] as the engine's min/max pair draws it (ms)."""
    low = _int(fields.get(low_name, "0"))
    high = max(_int(fields.get(high_name, "0")), low)
    return low + (rng.randrange(high - low + 1) if high > low else 0)


def _step_extras(step: Step) -> dict:
    extras = {
        "at": round(step.at, 6),
        "duration": round(step.duration, 6),
        "kind": step.kind,
        "sequence": step.sequence,
        "position": [round(value, 6) for value in step.position],
        "endPosition": [round(value, 6) for value in step.end_position],
        "yaw": round(step.yaw, 6),
        "endYaw": round(step.end_yaw, 6),
        "visible": bool(step.visible),
        "scale": round(step.scale, 6),
    }
    if step.fade:
        extras["fade"] = round(step.fade, 6)
    if step.delay:
        extras["delay"] = round(step.delay, 6)
        if not step.prior_visible:
            extras["priorVisible"] = False
    if step.path:
        extras["path"] = [[round(value, 4) for value in point] for point in step.path]
    return extras


def _steps_length(steps) -> float:
    """Seconds one pass of *steps* covers."""
    return (steps[-1].at + steps[-1].duration) if steps else 0.0


def _steps_from_extras(entries):
    """The Step list of a timeline's JSON form, or None when unreadable."""
    steps = []
    for entry in entries or ():
        try:
            steps.append(Step(
                at=float(entry["at"]),
                duration=float(entry.get("duration") or 0.0),
                kind=str(entry.get("kind") or ""),
                sequence=int(entry.get("sequence", NO_SEQUENCE)),
                position=tuple(float(value) for value in entry.get("position") or (0, 0, 0)),
                end_position=tuple(float(value) for value in entry.get("endPosition")
                                   or entry.get("position") or (0, 0, 0)),
                yaw=float(entry.get("yaw") or 0.0),
                end_yaw=float(entry.get("endYaw") or 0.0),
                visible=bool(entry.get("visible", True)),
                scale=float(entry.get("scale") or 1.0),
                fade=float(entry.get("fade") or 0.0),
                delay=float(entry.get("delay") or 0.0),
                prior_visible=bool(entry.get("priorVisible", True)),
                path=tuple(tuple(float(value) for value in point)
                           for point in entry.get("path") or ()),
            ))
        except (AttributeError, KeyError, TypeError, ValueError):
            return None
    return steps


def _placement(document, loop: Loop, index: int) -> "Dummy | None":
    """The dummy the loop's DefaultState puts actor *index* on.

    ``StartDummyGroup_<index>`` first, then ``DummyName``, both by name. A
    name that is not a dummy resolves to the ``SplineData`` spline of that
    name: the engine's second resolver (``0x140ed65c0``) places the actor on
    the spline's first point facing its first segment.
    """
    names = []
    if loop.start_group:
        names.append(f"{loop.start_group}_{index}")
    if loop.dummy_name:
        names.append(loop.dummy_name)
    for name in names:
        dummy = document.dummies.get(name)
        if dummy is not None:
            return dummy
    for name in names:
        spline = document.splines.get(name)
        if spline is not None and spline.points:
            position, rotation_y = spline.start()
            return Dummy(name, position, rotation_y)
    return None


def _splines(node) -> dict:
    """The ``SplineData`` map: name -> Spline (its polyline and segment length)."""
    found = {}
    if node is None:
        return found
    key = None
    for child in node:
        if child.tag == "k":
            key = (child.text or "").strip()
        elif child.tag == "v" and key is not None:
            control = _points(child.find("ControlPoints"))
            points = _points(child.find("ApproximationPoints")) or control
            found[key] = Spline(_text(child, "Name") or key, points,
                                _float(child, "SegmentLength"), len(control),
                                _ints(child.find("ApproximationMapping")))
            key = None
    return found


def _points(node) -> list:
    """``[(x, y, z)]`` of an ``<i><x/><y/><z/></i>`` list."""
    if node is None:
        return []
    return [(_float(item, "x"), _float(item, "y"), _float(item, "z"))
            for item in node.findall("i")]


def _count(document, config):
    if config.multiply_by:
        own = document.top_groups.get(config.multiply_by)
        if own is not None:
            return own
        return sum(1 for name in document.dummies if _group_key(name) == config.multiply_by)
    return max(config.actor_count, 0)


def _makes_visible(loop):
    return loop.visible or any(
        element.kind == ELEMENT_SHOW and element.fields.get("ShowObject", "").strip() == "1"
        for element in loop.elements)


def _scale(loop, rng=None):
    for element in loop.elements:
        if element.kind == ELEMENT_SCALE:
            return _scale_of(element.fields, rng)
    return None


def _group_key(name):
    return name.rstrip("0123456789_")


def _group_dummies(group):
    found = []
    for dummy in _items(group.find("Dummies")):
        position = dummy.find("Position")
        found.append(Dummy(
            _text(dummy, "Name"),
            tuple(_float(position, axis) for axis in "xyz") if position is not None
            else (0.0, 0.0, 0.0),
            _float(dummy, "RotationY"),
            _int_opt(_text(dummy, "HeightAdaptationMode")) or 0))
    return found


def _group_tree(group):
    if group is None:
        return []
    return [(_group_dummies(child), _group_tree(child)) for child in _items(group.find("Groups"))]


def _collect_dummies(group, dummies):
    for dummy in _group_dummies(group):
        dummies.setdefault(dummy.name, dummy)
    for child in _items(group.find("Groups")):
        _collect_dummies(child, dummies)


def _int_opt(text: str) -> int | None:
    text = (text or "").strip()
    if not text:
        return None
    try:
        return int(text)
    except ValueError:
        try:
            return int(float(text))
        except ValueError:
            return None


def _bool_opt(text: str) -> bool | None:
    text = (text or "").strip()
    if not text:
        return None
    return text not in ("0", "false", "False")


def _listed_actors(item):
    """``[(guid, variation)]`` of a config."""
    listed = _ints(item.find("AssetVariationList/GuidVariationList"))
    actors = list(zip(listed[::2], listed[1::2]))
    if shader_sources.current_game() == "117":
        # Its config reader (0x14456edb0 of the installed Anno117.exe) knows a second form, which
        # 2,504 of the shipped configs use. AssetGroupId is 0 in all of them.
        for entry in _items(item.find("AssetVariationList/AssetVariations")):
            pair = entry.find("GuidVariation")
            if _int(_text(pair, "pair1")) > 0:
                actors.append((_int(_text(pair, "pair1")), _int(_text(pair, "pair2"))))
    return actors


def _config(item, defaults=None):
    defaults = defaults or {}
    actors = _listed_actors(item)
    loops, key = {}, None
    for child in item.find("FeedbackLoops") if item.find("FeedbackLoops") is not None else ():
        if child.tag == "k":
            key = _int(child.text)
        elif child.tag == "v" and key is not None:
            loops.setdefault(key, _int(child.text))
            key = None
    definitions = []
    for definition in _items(item.find("SequenceDefinitions")):
        slots = []
        for number in range(3):
            loop = definition.find(f"Loop{number}")
            slots.append(_loop(loop) if loop is not None and _text(loop, "hasValue") != "0"
                         else None)
        definitions.append(slots)
    actor_count = _int_opt(_text(item, "ActorCount"))
    if actor_count is None:
        actor_count = defaults.get("actor_count")
    max_actor_count = _int_opt(_text(item, "MaxActorCount"))
    if max_actor_count is None:
        max_actor_count = defaults.get("max_actor_count")
    if actor_count is not None and max_actor_count is not None:
        # Engine config reader ends with MaxActorCount = max(ActorCount,
        # MaxActorCount) (1800 0x14402d200 / 117 0x14456edb0).
        max_actor_count = max(actor_count, max_actor_count)
    create_chance = _int_opt(_text(item, "CreateChance"))
    if create_chance is None:
        create_chance = defaults.get("create_chance")
    render_flags = _int_opt(_text(item, "RenderFlags"))
    if render_flags is None:
        render_flags = defaults.get("render_flags")
    return Config(
        actors, loops, definitions,
        actor_count if actor_count is not None else 0,
        _text(item, "MultiplyActorByDummyCount"),
        _global_unit(item.find("GlobalUnitDefinition")),
        description=_text(item, "Description"),
        asset_group_names=_text(item, "AssetVariationList/AssetGroupNames").split(),
        main_object=_bool_opt(_text(item, "MainObject")),
        max_actor_count=max_actor_count,
        create_chance=create_chance,
        bone_link=_text(item, "BoneLink"),
        render_flags=render_flags,
        ignore_root_object_xz_rotation=_bool_opt(_text(item, "IgnoreRootObjectXZRotation")),
        is_always_visible_actor=_bool_opt(_text(item, "IsAlwaysVisibleActor")),
        apply_scale_to_movement_speed=_bool_opt(_text(item, "ApplyScaleToMovementSpeed")),
        ignore_force_actor_variation=_bool_opt(_text(item, "IgnoreForceActorVariation")),
        ignore_distance_scale=_bool_opt(_text(item, "IgnoreDistanceScale")))


_GLOBAL_UNIT_INTS = ("SearchRadius", "MinRepeatTime", "MaxRepeatTime",
                     "Priority", "WalkSequence", "WalkHomeSequence")
_GLOBAL_UNIT_BOOLS = ("WalkHome", "RequiresStreetConnection")


def _global_unit(node) -> dict | None:
    """GlobalUnitDefinition fields (reader 0x14402d8b0), or None when absent."""
    if node is None:
        return None
    if _text(node, "hasValue") == "0":
        return None
    values = {}
    for tag in _GLOBAL_UNIT_INTS:
        text = _text(node, tag)
        if text:
            values[tag] = _int(text)
    for tag in _GLOBAL_UNIT_BOOLS:
        text = _text(node, tag)
        if text:
            values[tag] = text.strip() == "1"
    raw = _text(node, "UnitCreationMode")
    if raw:
        values["UnitCreationMode"] = raw
    return values


def _loop(loop):
    state = loop.find("DefaultState")
    elements = _elements(loop.find("ElementContainer/Elements"))
    sequence = _text(state, "SequenceID")
    return Loop(_text(state, "DummyName"), _text(state, "StartDummyGroup"),
                _int(sequence) if sequence else NO_SEQUENCE,
                _text(state, "Visible") == "1", elements,
                _text(state, "ForceSequenceRestart") == "1",
                _text(state, "FadeVisibility") == "1",
                _text(state, "ResetToDefaultEveryLoop") != "0")


def _elements(node) -> list:
    """The Element list of an ``<Elements>`` container, branches included."""
    found = []
    for item in _items(node):
        branches = []
        for group in item.findall("BranchList"):
            for branch in _items(group):
                weight = _int(_text(branch, "pair1"))
                branches.append((weight, _elements(branch.find("pair2/Elements"))))
        nested = _elements(item.find("Elements"))
        fields = {}
        for child in item:
            if len(child) or child.tag == "hasValue":
                continue
            fields[child.tag] = (child.text or "").strip()
        found.append(Element(_int(fields.pop("elementType", "-1")), fields,
                             branches, nested))
    return found


def _items(node):
    if node is None:
        return []
    return [item for item in node.findall("i") if _text(item, "hasValue") != "0"]


def _text(node, name):
    if node is None:
        return ""
    child = node.find(name)
    return (child.text or "").strip() if child is not None else ""


def _int(text):
    try:
        return int(str(text).strip())
    except (TypeError, ValueError):
        return 0


def _float(node, name):
    try:
        return float(_text(node, name))
    except ValueError:
        return 0.0


def _field_float(fields, name: str, default: float = 0.0) -> float:
    """One element field as a float (an absent or unparsable field is *default*)."""
    try:
        return float(fields.get(name, ""))
    except (AttributeError, TypeError, ValueError):
        return default


def _numbers(text):
    """Plain ``1000`` or ``CDATA[8 1000 1001]`` (its byte count dropped)."""
    found = _CDATA.search(text)
    if found:
        return [int(value) for value in found.group(1).split()[1:]]
    return [_int(text)] if text.strip().lstrip("-").isdigit() else []


def _ints(node):
    """The values of a ``CDATA[<byte count> v...]`` field (the count dropped)."""
    if node is None:
        return []
    found = _CDATA.search(node.text or "")
    return [int(value) for value in found.group(1).split()[1:]] if found else []
