"""Effects the volcano phases of Anno 117 switch on at an object's markers.

An ``.ifo`` dummy can carry ``MetaTags``: GUIDs of VisualEffectConfig assets.
Such an asset lists the VolcanoPhases it runs in, seconds after the phase
starts, and the effect CFGs. A phase names the sequence it plays and when
(``PhaseSequence``). So the sequence shown in the viewer names the phase, and the
phase names the effects: 117 volcano_main_performance_01 erupts with "Work
Attack 1", 8 s into "Phase 2 - Eruption"; its smoke column starts at 45 s.

Every GUID, time and path is read from assets.xml and the .ifo. INFERRED: of
several CFGs in a looping config the game shows one after another; here they
take turns in file order, each for AverageEffectDuration. FadeTime is not
applied: its curve is not decoded.

While such a phase runs, its EnvironmentSettings replace the region's ambient.
APPROXIMATE: the one in force when the phase's sequence starts is shown
throughout; later ambients of the phase and the blends are not.

A phase's LavaConfig says when its lava breaks out; lava_scene_117 shows it.
"""
from __future__ import annotations

import re
from typing import NamedTuple

import package_glb
import scene_markers
import turret_mounts
from particle_playback import RUN_CLIP, RUN_OWN

GAME = "117"
_GATE_BIT = 1       # any one bit: the gate's clock below raises the same


class Phase(NamedTuple):
    name: str
    sequence: str       # "Work Attack 1" as sequence_names writes it, "" for none
    start: float        # when it plays that sequence, seconds into the phase
    seconds: float      # BaseDuration
    ambient: str        # the one in force when it plays the sequence, "" for none
    lava: float | None = None   # when lava breaks out, seconds into the phase


class Effect(NamedTuple):
    name: str
    starts: dict        # phase GUID -> seconds into the phase
    cfgs: tuple
    turn: float         # seconds each CFG shows when they take turns, else 0


class Tables:
    """The VolcanoPhase and VisualEffectConfig assets of one assets.xml, and
    which assets are volcanoes (VolcanoEruptionManagerBalancing)."""

    def __init__(self):
        self.phases, self.effects = {}, {}
        self.volcanoes = set()
        self.rivers = set()         # River assets, whose lava lava_rivers_117 finds

    def add(self, guid, template, _base, block):
        """One asset (the visitor of the browser's pass over assets.xml)."""
        if template == "VolcanoPhase":
            played = _inside(block, "PhaseSequence")
            named = [_value(played, tag) for tag in ("Action", "Info", "Variant")]
            self.phases[guid] = Phase(_value(block, "Name"),
                                      " ".join(named) if all(named) else "",
                                      _seconds(played, "StartTime"),
                                      _seconds(block, "BaseDuration"),
                                      _ambient(block, _seconds(played, "StartTime")),
                                      _lava(block))
        elif template == "River":
            self.rivers.add(guid)
        elif template == "VolcanoEruptionManagerBalancing":
            self.volcanoes.update(int(value) for value in re.findall(
                r"<VolcanoAsset>\s*(\d+)\s*</VolcanoAsset>", block))
        elif template == "VisualEffectConfig":
            config = _inside(block, "VisualEffectConfig")
            if _value(config, "DummyVisibilityCondition") != "VolcanoPhase":
                return
            starts = {int(_value(item, "PhaseGUID")): _seconds(item, "StartTime")
                      for item in _items(_inside(config, "ActivePhases"))
                      if _value(item, "PhaseGUID")}
            cfgs = tuple(_value(item, "CFGPath").lower()
                         for item in _items(_inside(config, "CFGs")) if _value(item, "CFGPath"))
            turn = (_seconds(config, "AverageEffectDuration")
                    if _value(config, "IsLooping") == "1" and len(cfgs) > 1 else 0.0)
            self.effects[guid] = Effect(_value(block, "Name"), starts, cfgs, turn)

    def playing(self, sequence_name):
        """``(guid, Phase)`` of the phase that plays *sequence_name*, or None."""
        return next(((guid, phase) for guid, phase in self.phases.items()
                     if phase.sequence and phase.sequence == sequence_name), None)


def _ambient(block, start):
    """The last of a phase's Ambients that began to blend in by *start*."""
    begun = [item for item in _items(_inside(block, "Ambients"))
             if _seconds(item, "BlendStartTime") <= start]
    return _value(begun[-1], "Ambient").lower() if begun else ""


def _lava(block):
    """When a phase's LavaConfig starts its lava, None when it does not."""
    config = _inside(block, "LavaConfig")
    if _value(config, "HasLava") != "1" or _value(config, "FadesInLava") != "1":
        return None
    return _seconds(config, "FadeStartTime")


def windows(effect, number, phase_guid, phase):
    """When CFG *number* of *effect* shows, ``[start, end]`` in seconds after
    the phase's sequence starts, up to the end of the phase."""
    start = max(0.0, effect.starts[phase_guid] - phase.start)
    end = phase.seconds - phase.start
    if not effect.turn:
        return [[start, end]] if number == 0 else []
    found, at = [], start + number * effect.turn
    while at < end:
        found.append([at, min(at + effect.turn, end)])
        at += effect.turn * len(effect.cfgs)
    return found


def collect(boxes, tables, sequence_name, collect_cfg, plan, log):
    """``{"lights", "particles"}`` of the effects the phase that plays
    *sequence_name* shows at the tagged dummies in *boxes* (unmirrored).

    *collect_cfg(cfg, world)* returns the markers of one effect CFG and
    *plan(markers)* gives its emitters their run; *log(message, **fields)*.
    """
    found = {"lights": [], "particles": []}
    tagged = [(box, tag) for box in boxes for tag in box.get("tags", ())]
    if not tagged:
        return found
    playing = tables.playing(sequence_name)
    if playing is None:
        log("no phase plays this sequence", sequence=sequence_name, tags=len(tagged))
        return found
    guid, phase = playing
    for box, tag in tagged:
        effect = tables.effects.get(tag)
        if effect is None or guid not in effect.starts:
            log("phase effect not shown", dummy=box["name"], guid=tag, phase=phase.name,
                reason="no VisualEffectConfig of a volcano phase" if effect is None
                else "another phase shows it")
            continue
        world = package_glb.orient_matrix(turret_mounts.placement_block(box))
        for number, cfg in enumerate(effect.cfgs):
            shown = windows(effect, number, guid, phase)
            if not shown:
                log("phase effect not shown", dummy=box["name"], guid=tag, cfg=cfg,
                    reason="the first CFG of a config that does not loop is shown")
                continue
            markers = collect_cfg(cfg, world)
            plan(markers)
            _time(markers, shown, phase.seconds - phase.start)
            for kind, records in found.items():
                records += markers[kind]
            log("phase effect", dummy=box["name"], guid=tag, name=effect.name, cfg=cfg,
                phase=phase.name, first=shown[0][0], windows=len(shown),
                lights=len(markers["lights"]), particles=len(markers["particles"]))
    return found


def _time(markers, shown, length):
    """Show *markers* in the windows *shown* only."""
    for record in markers["particles"]:
        run = record.get("run") or {}
        if run.get("mode") == RUN_OWN:
            record["run"] = {"mode": RUN_CLIP, "windows": shown, "length": length,
                             "looped": False, "speed": 1.0, "reason": "a volcano phase shows it"}
    clock = {"length": length, "looped": False, "speed": 1.0,
             "condition_windows": [{"bits": _GATE_BIT, "start": start, "end": end}
                                   for start, end in shown]}
    gate = {"need": _GATE_BIT, "color": None, "clock": clock, "fade": None, "slice": None}
    for light in markers["lights"]:
        light["gates"] = [*light.get("gates", ()), gate]


def collector(read_entry, engine_cfg_path):
    """*collect_cfg* for collect(): the markers of one effect CFG in the world."""
    def collect_cfg(cfg, world):
        return scene_markers.collect_scene_markers(
            cfg, read_entry=read_entry, engine_cfg_path=engine_cfg_path,
            effects=True, world=world, game=GAME)
    return collect_cfg


def _inside(text, tag):
    match = re.search(rf"<{tag}>(.*?)</{tag}>", text, re.S)
    return match.group(1) if match else ""


def _items(text):
    return re.findall(r"<Item>(.*?)</Item>", text, re.S)


def _value(text, tag):
    match = re.search(rf"<{tag}>\s*([^<]*?)\s*</{tag}>", text)
    return match.group(1) if match else ""


def _seconds(text, tag):
    return float(_value(text, tag) or 0) / 1000.0       # the data holds milliseconds
