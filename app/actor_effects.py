"""Particle effects of feedback actors: the firefighter's water, a smith's sparks.

A feedback actor (people, animals, carts) does not play its CFG's own default
sequence: its .fc script moves it about and names the sequence it plays, step
by step. Which of its CFG's effects run follows from that sequence, exactly as
on any other CFG, so ``collect`` plans the actor's effects once for every
sequence the script plays, and notes the stretches of the viewer's clock each
plan holds for. ``seen_at`` answers, for one of those records, whether it is on
now, how far into its sequence the actor is, and how far the actor has walked.
It does the same for every effect or lamp that a step of its own or a FILE above
it moves: the candles of a swinging chandelier, a lighthouse's beam.

A sequence runs on through the waits and turns after its step until a step
plays another one (``actor_sounds.sequence_runs``, the rule its sounds follow).
"""
from __future__ import annotations

import json
from typing import NamedTuple

import actor_sounds
import day_fade
import night_people
import package_glb
import unit_scale
from feedback_timeline import EngineTimeline, loop_clock, read_timeline
from rdm_skin import mat_inverse, mat_mul, motion_delta

_MIRROR_X = [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
             0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


class PlacedActor(NamedTuple):
    """One feedback actor as the package walk placed it."""
    cfg: str
    owner_world: list       # the object whose .fc scripts it
    world: list             # where it was placed
    playback: object        # feedback_actors.ActorPlayback, or None
    hosts: dict             # joint_hosts.Hosts, of this actor only
    size: dict | None = None    # unit_scale record: how large it is drawn
    ground_share: float = 0.0   # how far it moves with the ground (live_ground)


class Seen(NamedTuple):
    """What one record's actor does now."""
    local: float            # seconds into the sequence it plays
    move: list | None       # package-space matrix from where it was placed
    opacity: float
    turn: list | None = None    # by its own steps, for one on a joint: OwnSteps.behind_joint


def collect(actor, plan):
    """The effect records of *actor*, a PlacedActor.

    *plan(sequence)* returns the planned records of its CFG under *sequence*
    (None: the CFG's own default). An effect that runs the same way under
    several sequences is one record, on for all of them.
    """
    timeline = getattr(actor.playback, "timeline", None)
    if timeline is None:
        return plan(getattr(actor.playback, "sequence", None))
    runs, length, lead = actor_sounds.script_runs(timeline)
    stretches = {}
    for begin, end, sequence, since in runs:
        stretches.setdefault(sequence, []).append([begin, end, since])
    # An EngineTimeline goes along as it is: package_glb gives it the form the
    # package holds, once for all that carry it.
    script = {"timeline": (timeline if isinstance(timeline, EngineTimeline)
                           else timeline.to_extras()),
              "owner": list(actor.owner_world), "lead": lead, "length": length}
    night = getattr(actor.playback, "night", None)
    if night is not None:
        script[night_people.EXTRA] = list(night)
    merged = {}
    for sequence, windows in stretches.items():
        for record in plan(sequence):
            found = merged.setdefault(_same_effect(record), record)
            actor_script = found.setdefault("actor", {**script, "windows": []})
            actor_script["windows"].extend(windows)
    for record in merged.values():
        record["actor"]["windows"].sort()
    return list(merged.values())


def _same_effect(record):
    """What makes two plans of one entry the same: all but the reason noted
    (a lamp has no ``run``)."""
    run = {key: value for key, value in record.get("run", {}).items() if key != "reason"}
    return json.dumps({**record, "run": run}, sort_keys=True)


class ActorScript:
    """Replays the ``actor`` part of an effect record."""

    def __init__(self, record):
        script = record["actor"]
        self.windows = script["windows"]
        self.lead, self.length = script["lead"], script["length"]
        self.timeline = read_timeline(script["timeline"])
        frame = script["owner"]
        if record.get("mirrored"):
            frame = package_glb.mul_mat4(_MIRROR_X, frame)
        self.frame, self.unframe = frame, mat_inverse(frame)
        self.night = night_people.of_extras(script)
        self._comes = self.night and day_fade.DayRun(self.night.seconds)

    def at(self, elapsed, day=1.0):
        """The actor's Seen *elapsed* viewer seconds in, or None while it is
        out of sight or plays a sequence without this effect. *day*: how far the
        day has come (night_people)."""
        out = 1.0 if self.night is None else self._comes.step(self.night.out(day))
        if out <= 0.0:
            return None
        clock = loop_clock(max(elapsed, 0.0), self.length, self.lead)
        since = next((start for begin, end, start in self.windows if begin <= clock < end),
                     None)
        if since is None:
            return None
        opacity_at = getattr(self.timeline, "opacity_at", None)
        opacity = out * (opacity_at(elapsed) if opacity_at else 1.0)
        delta = self.timeline.delta(elapsed)
        if opacity <= 0.0 or (delta is not None and not any(delta)):
            return None
        if delta is not None:
            # The delta is in the owner object's frame (mesh_viewer.feedback_frame).
            delta = package_glb.mul_mat4(package_glb.mul_mat4(self.frame, delta), self.unframe)
        return Seen(clock - since, delta, opacity)


def seen_at(emitter, elapsed, eye=None, context=None):
    """The Seen of *emitter*'s actor, None while its effect is off. An effect
    without an actor is always on, on the package's own clock. *eye* is the
    camera (unit_scale.Eye) its object is sized for, *context* what the steps
    that move it by itself or with a FILE above it read (rdm_skin.motion_delta)."""
    if "actor" not in emitter.record:
        seen = Seen(elapsed, None, 1.0)
    else:
        script = getattr(emitter, "actor_script", None)
        if script is None:
            script = emitter.actor_script = ActorScript(emitter.record)
        seen = script.at(elapsed, (context or {}).get("day", 1.0))
    if seen is None:
        return None
    walked = move = seen.move
    record = emitter.record.get("unitScale")
    if eye is not None and record is not None:
        size = getattr(emitter, "unit_size", None)
        if size is None:
            size = emitter.unit_size = unit_scale.UnitScale(
                unit_scale.mirrored(record) if emitter.record.get("mirrored") else record)
        move = size.sized(eye, walked)
    if not emitter.record.get("moves"):
        return seen._replace(move=move)
    steps = getattr(emitter, "own_steps", None)
    if steps is None:
        steps = emitter.own_steps = OwnSteps(emitter.record)
    turn = steps.at(elapsed, {**(context or {}), "eye": eye}, walked)
    if getattr(emitter, "follow", None) or emitter.record.get("follow"):
        return seen._replace(move=move, turn=steps.behind_joint(turn))
    return seen._replace(move=turn if move is None else mat_mul(move, turn))


class OwnSteps:
    """Runs the ``moves`` of a record: its own and its FILEs' motion and size
    links (package_glb.motion_links), as rdm_skin.CompositeRig does a MODEL's."""

    def __init__(self, record):
        self.mirrored = bool(record.get("mirrored"))
        self.links = [dict(link, size=unit_scale.mirrored(link["size"]))
                      if self.mirrored and "size" in link else link for link in record["moves"]]
        self.states = [{} for _link in self.links]
        self.place, self.unplace = record.get("matrix"), None

    def at(self, elapsed, context, walked):
        """How far they have carried it *elapsed* viewer seconds in, in the space
        the package is drawn in; *walked*: where its actor has gone."""
        turn = motion_delta(self.links, elapsed, context, self.states, walked)
        return package_glb.mirror_1800_world_matrix(turn) if self.mirrored else turn

    def behind_joint(self, turn):
        """*turn* for one that hangs on a joint: seen from where it stands itself."""
        if self.unplace is None:
            self.unplace = mat_inverse(self.place)
        return mat_mul(self.unplace, mat_mul(turn, self.place))


def needs_eye(records):
    """Whether the camera decides how large one of *records* or its owner is."""
    return any("unitScale" in record or any("size" in link for link in record.get("moves", ()))
               for record in records)
