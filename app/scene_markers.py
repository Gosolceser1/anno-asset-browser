"""Lights and particle emitters a CFG tree places, in world space.

Moved out of ``AssetBrowser``: the walk reads CFG text through the callables it
is given and returns plain dicts, so it can run against a GameArchive, a
browser or a test fixture.
"""
from __future__ import annotations

import functools
import json
import math
import re
from typing import NamedTuple

import anno_rda_extract as core
import cfg_text
import joint_hosts
import lamp_rules_117
import lamp_rules_1800
import live_ground
import package_glb
import particle_playback
import scene_layout
import sequence_models
import shader_sources
import state_clock
import terrain_adapt
import transform_steps
import variant_flags_117

MAX_DEPTH = 8
# Everybody of a crowd asks the same entries for the same numbers.
_KEPT_NUMBERS = 65536

_IDENTITY = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
             0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
_LEVEL = terrain_adapt.Terrain()     # ground at the object's own height


@functools.lru_cache(maxsize=_KEPT_NUMBERS)
def number_field(block, tag, default):
    """The float in ``<tag>`` of *block*, else *default*."""
    match = re.search(rf"<{tag}>\s*([^<\s]+)\s*</{tag}>", block, re.I)
    if not match:
        return default
    try:
        return float(match.group(1))
    except ValueError:
        return default


def marker_color(block):
    """ColorGraph key color when authored, else the normalized Diffuse color."""
    graph = re.search(r"<ColorGraph>(.*?)</ColorGraph>", block, re.S | re.I)
    if graph:
        key = re.search(
            r"<c\.r>\s*([^<\s]+)\s*</c\.r>\s*"
            r"<c\.g>\s*([^<\s]+)\s*</c\.g>\s*"
            r"<c\.b>\s*([^<\s]+)\s*</c\.b>",
            graph.group(1), re.I)
        if key:
            try:
                rgb = [max(0.0, min(1.0, float(value))) for value in key.groups()]
            except ValueError:
                rgb = []
            if any(rgb):
                return [round(value, 4) for value in rgb]
    rgb = [number_field(block, "Diffuse.r", 1.0),
           number_field(block, "Diffuse.g", 0.72),
           number_field(block, "Diffuse.b", 0.42)]
    peak = max(max(rgb), 1e-6)
    if peak > 1.0:
        rgb = [value / peak for value in rgb]
    return [round(max(0.0, value), 4) for value in rgb]


def light_graph(block):
    """ColorGraph keys ``(t, [r*a, g*a, b*a])`` of a CFG LIGHT block.

    Anno 1800 and 117 store each key as ``<i><t>..</t><c.r>..</c.r>...</i>``
    and the engine multiplies a key's colour by its alpha (anno-editor
    lights.rs Lamp::read; both games' ColorGraph)."""
    graph = re.search(r"<ColorGraph>(.*?)</ColorGraph>", block, re.S | re.I)
    if not graph:
        return []
    keys = []
    for item in re.finditer(r"<i>(.*?)</i>", graph.group(1), re.S | re.I):
        body = item.group(1)
        match = re.search(r"<t>\s*([^<\s]+)\s*</t>", body, re.I)
        if not match:
            continue
        try:
            t = float(match.group(1))
        except ValueError:
            continue
        rgba = [number_field(body, name, 1.0)
                for name in ("c.r", "c.g", "c.b", "c.a")]
        keys.append((t, [round(rgba[i] * rgba[3], 6) for i in range(3)]))
    return keys


def _day_night_transform(block):
    """The light's DAYNIGHT_TRANSFORM config (TimeSlice, FadeTime) or None."""
    for config in cfg_text.transform_configs(block):
        if (cfg_text.cfg_field(config, "ConfigType") or "").upper() == "DAYNIGHT_TRANSFORM":
            return {"slice": int(number_field(config, "TimeSlice", 1.0)),
                    "fade": round(max(0.0, number_field(config, "FadeTime", 0.25)), 4)}
    return None


def _animate_offset(block):
    """AnimateOffset x/y/z and AnimateSpeed (lights.rs Lamp::wobble_at)."""
    match = re.search(r"<AnimateOffset>(.*?)</AnimateOffset>", block, re.S | re.I)
    if not match:
        return None
    offset = [number_field(match.group(1), axis, 0.0) for axis in ("x", "y", "z")]
    if not any(offset):
        return None
    return {"offset": [round(value, 6) for value in offset],
            "speed": round(number_field(block, "AnimateSpeed", 1.0), 6)}


def _largest_scale(matrix):
    """Longest column length of a transform matrix (lights.rs largest_scale)."""
    lengths = []
    for basis in (0, 4, 8):
        x, y, z = matrix[basis], matrix[basis + 1], matrix[basis + 2]
        lengths.append(math.sqrt(x * x + y * y + z * z))
    return max(lengths)


def _spot_aim(matrix):
    """Unit aim of a spot light: its own -Y axis (lights.rs Kind::Spot)."""
    x, y, z = -matrix[4], -matrix[5], -matrix[6]
    length = math.sqrt(x * x + y * y + z * z)
    if length <= 1e-9:
        return [0.0, -1.0, 0.0]
    return [round(x / length, 5), round(y / length, 5), round(z / length, 5)]


def light_area(light_type, width, height):
    """Area an Anno 117 light sizes its reach by (lights.rs Lamp::area).

    Point/spot 1; quad/disc 4*|w|*|h|; sphere 2*pi*w^2; line 4*pi*w*|h|."""
    w, h = abs(float(width)), abs(float(height))
    if light_type in (5, 6):
        return 4.0 * w * h
    if light_type == 7:
        return 2.0 * math.pi * w * w
    if light_type == 8:
        return 4.0 * math.pi * w * h
    return 1.0


def light_reach(light, game):
    """World-unit reach for *game*: 117's own (lamp_rules_117), dark when its
    rules are NOT FOUND; 1800's Range times the light's scale; else its Range.
    A light with <ClusteredShading>0 reaches no surface in either game."""
    if not light.get("lights_surfaces", True) and str(game) in ("117", "1800"):
        return 0.0
    if str(game) == "117":
        return max(0.0, float(light.get("reach_117", 0.0)))
    return max(0.0, float(light.get("range", 1.8))) * (
        float(light.get("scale", 1.0)) if str(game) == "1800" else 1.0)


def light_graph_at(light, seconds):
    """ColorGraph colour at *seconds* (lights.rs Lamp::graph_at), or None."""
    keys = light.get("graph") or []
    duration = float(light.get("graph_duration", 1.0) or 1.0)
    if len(keys) < 2 or duration <= 0.0:
        return None
    t = (float(seconds) % duration) / duration
    for (t0, a), (t1, b) in zip(keys, keys[1:]):
        if t0 <= t < t1:
            f = (t - t0) / (t1 - t0) if t1 > t0 else 0.0
            return [a[i] + (b[i] - a[i]) * f for i in range(3)]
    return None


def light_tone(light, seconds=0.0, tint=(1.0, 1.0, 1.0, 1.0)):
    """The colour an Anno 1800 light's CFG gives it at *seconds*, not yet
    linear: Diffuse.rgb or its ColorGraph's colour, times Diffuse.a and the tint
    (update 0x141ca1e40)."""
    color = (light_graph_at(light, seconds) or light.get("diffuse")
             or light.get("color") or (0.0, 0.0, 0.0))
    strength = (float(light.get("intensity", 1.0)) * float(tint[3])
                * float(light.get("opacity", 1.0)))
    return [float(value) * float(share) * strength for value, share in zip(color, tint)]


def light_color_at(light, game, seconds=0.0, tint=(1.0, 1.0, 1.0, 1.0), lit=1.0):
    """Linear light colour at *seconds* (lights.rs Lamp::color_at).

    117: pow(tint * Diffuse.rgb * Diffuse.a, 2.2) * Diffuse.a * tint.a * lit * gain
    (lamp_rules_117) without a ColorGraph, else pow(key, 2.2) for the first factor.
    1800: lamp_rules_1800, and nothing when its rules are NOT FOUND.
    2070: pow(base, 2.2) * Diffuse.a * tint.a * lit with base =
    tint * Diffuse.rgb (or the ColorGraph key)."""
    if str(game) == "1800":
        rules = lamp_rules_1800.read()
        shade = lit if light.get("lights_surfaces", True) and rules else 0.0
        return ([value * rules.surface * shade
                 for value in rules.linear(light_tone(light, seconds, tint))]
                if shade else [0.0, 0.0, 0.0])
    intensity = float(light.get("intensity", 1.0))
    diffuse = light.get("diffuse") or light.get("color") or (1.0, 0.72, 0.42)
    alpha = float(tint[3]) * float(lit) * float(light.get("opacity", 1.0))
    if alpha <= 0.0:
        return [0.0, 0.0, 0.0]
    if str(game) == "117":
        base = [float(tint[i]) * float(diffuse[i]) * intensity for i in range(3)]
        gain = float(light.get("gain_117", 0.0))
    else:
        base = [float(tint[i]) * float(diffuse[i]) for i in range(3)]
        gain = 1.0
    color = light_graph_at(light, seconds)
    if color is None:
        color = base
    return [max(float(value), 0.0) ** 2.2 * intensity * alpha * gain
            for value in color]


def day_night_lit(light, night):
    """1 while the light's DAYNIGHT_TRANSFORM slice is lit, else 0.

    Slices 0-2 hold the night, 3-5 the day (lights.rs DayNight::lit,
    Anno117.exe 0x142325770); a light without the transform is always lit."""
    transform = light.get("day_night")
    if not isinstance(transform, dict):
        return 1.0
    return float(cfg_text.day_slice_shown(int(transform.get("slice", 1)), night))


def light_position_at(light, seconds=0.0):
    """Light position at *seconds*: pos plus its AnimateOffset wobble
    (lights.rs Lamp::wobble_at: y a quarter turn ahead of x, z opposite)."""
    pos = [float(value) for value in (light.get("pos") or (0.0, 0.0, 0.0))]
    animate = light.get("animate")
    if not isinstance(animate, dict):
        return pos
    offset = animate.get("offset") or (0.0, 0.0, 0.0)
    if not any(offset):
        return pos
    speed = float(animate.get("speed", 1.0))
    phase = (float(seconds) * speed) % math.tau
    pos[0] += float(offset[0]) * math.sin(phase)
    pos[1] += float(offset[1]) * math.sin(phase + math.pi / 2.0)
    pos[2] += float(offset[2]) * math.sin(phase + math.pi)
    return pos


def light_spot(light):
    """``(aim, cos_outer, delta)`` of a Type 2 spot light, else None.

    Theta and Phi are the inner and outer half angles; the cluster stores
    Phi = cos(Phi) and Delta = 1 / (cos(Theta) - cos(Phi)) (functions_light.fxh
    GetSpotLight, lights.rs Lamp::read)."""
    if int(light.get("type", 0)) != 2:
        return None
    aim = light.get("aim") or (0.0, -1.0, 0.0)
    theta = float(light.get("theta", 0.5))
    phi = float(light.get("phi", 0.8))
    cos_inner, cos_outer = math.cos(theta), math.cos(phi)
    delta = 1.0 / max(cos_inner - cos_outer, 1e-4)
    return ([float(aim[0]), float(aim[1]), float(aim[2])], cos_outer, delta)


def _root_sibling(low):
    """The data/ <-> shared/ twin of a lower-case path, "" for other roots."""
    if low.startswith("data/"):
        return "shared/" + low[5:]
    if low.startswith("shared/"):
        return "data/" + low[7:]
    return ""


def _config_blocks(section, config_type):
    """The ``<Config>`` blocks of *config_type* inside a section's text."""
    yield from cfg_text.config_blocks(section, config_type)


def _volume_fields(block, light_type):
    """What a LIGHT entry says about the light seen in the air (light_volumes);
    only what differs from a light without any."""
    fields = {}
    volume = number_field(block, "Volume", 0.0)
    if volume > 0.0:
        fields["volume"] = round(volume, 6)
        fields["base_offset"] = round(number_field(block, "BaseOffset", 0.0), 6)
        if number_field(block, "TextureVolume", 0.0):
            fields["volume_texture"] = cfg_text.cfg_field(block, "LightTexture") or ""
    if light_type == 0 and number_field(block, "LensFlare", 0.0):
        fields["lens_flare"] = True
    if not number_field(block, "ClusteredShading", 1.0):
        fields["lights_surfaces"] = False
    return fields


def _position(world):
    return [round(world[12], 4), round(world[13], 4), round(world[14], 4)]


def _scaled(scale):
    """A column-major matrix that scales by *scale* about the origin."""
    return [scale, 0.0, 0.0, 0.0, 0.0, scale, 0.0, 0.0,
            0.0, 0.0, scale, 0.0, 0.0, 0.0, 0.0, 1.0]


# The viewer's own choice, no rule of a game: a lamp whose steps only shake it, by less
# than this share of its reach, stands still (Anno 117: 315 lamps of fires, by 1 to 10 mm).
# LEFT OUT because each would have its shadow drawn anew for every picture.
_SHAKE = 0.01


def _carries(link, reach):
    """Whether *link* does more to a lamp that shines *reach* far than shake it."""
    motion = link.get("motion")
    return (motion is None or any(motion["rotation"]) or motion["spring_enabled"]
            or motion["alignment"] or math.hypot(*motion["offset"]) > _SHAKE * reach)


def _dbg(tag, message, **fields):
    cfg_text._dbg(tag, message, **fields)


class HeldBy(NamedTuple):
    """The joint a child file hangs on (its FILE entry's BONELINK_TRANSFORM)."""
    link: dict        # particle_entry_fields' boneLink
    cfg: str          # the CFG whose MODEL the link names
    local: list       # from that joint to where the child file stands
    host: object = None     # that MODEL (joint_hosts.Host), None: not in the CFG


class Fallback(NamedTuple):
    """How the package walk placed an object whose parts would all be hidden:
    with *bits* raised everywhere, or (*visibility* False) with no part hidden.
    Its lights and effects have to be judged the same way."""
    bits: int = 0
    visibility: bool = True


class _MarkerCollector:
    """Walks one CFG tree; keeps the markers found and the caps."""

    def __init__(self, read_entry, engine_cfg_path, light_cap, particle_cap, max_depth,
                 effects=False, sequence_id=None, hand_down=False, actor=False,
                 game="", fallback=Fallback(), variant_mask=None, measure=None, skipped=None):
        self.read_entry = read_entry
        self.variant_mask = variant_mask or (lambda _cfg: 0)
        self.measure = measure or (lambda *_object: None)
        self.effects = effects
        self.sequence_id = sequence_id
        # True: child files play the top CFG's sequence (sequence_models).
        self.hand_down = hand_down
        # True: the tree is one feedback actor, with hosts of its own.
        self.actor = actor
        self.game = game
        self.lamps = lamp_rules_117.read(read_entry) if game == lamp_rules_117.GAME else None
        self.fallback = fallback
        self.carrier = None     # the joint of the object that carries this CFG
        self.state = None
        self.engine_cfg_path = engine_cfg_path
        self.light_cap = light_cap
        self.particle_cap = particle_cap
        self.max_depth = max_depth
        self.lights = []
        self.particles = []
        self.seen = set()
        self.skipped = skipped

    def skip(self, message, **what):
        """Note an entry that is left out because the game hides it too."""
        if self.skipped is None:
            _dbg("markers", message, level="INFO", **what)
        else:
            self.skipped[message, *what.items()] += 1

    @staticmethod
    def _reached(markers, cap):
        return cap is not None and len(markers) >= cap

    def full(self):
        return (self._reached(self.lights, self.light_cap)
                and self._reached(self.particles, self.particle_cap))

    def read_cfg(self, path):
        """Resolve one CFG the way the engine does, with a source/sibling fallback."""
        low = path.lower()
        engine = self.engine_cfg_path(path)
        text = self.read_entry(engine)
        if text:
            return engine.lower(), text
        if engine.lower() != low:
            text = self.read_entry(low)
            if text:
                return low, text
        sibling = _root_sibling(low)
        if sibling:
            text = self.read_entry(sibling)
            if text:
                return sibling, text
        return engine.lower(), ""

    def add(self, kind, name, pos, extra):
        """Keep a marker, once: two entries are the same only when all their
        fields are. A day and a night copy share a place, as do the jets of a
        fountain that point different ways."""
        markers, cap = ((self.lights, self.light_cap) if kind == "light"
                        else (self.particles, self.particle_cap))
        if self._reached(markers, cap):
            return
        record = {"name": name, "pos": pos, **extra}
        key = (kind, json.dumps(record, sort_keys=True))
        if key in self.seen:
            return
        self.seen.add(key)
        markers.append(record)

    def hidden_reason(self, block, timeline, whole):
        """Why the package walk leaves this entry of the object *whole* out, or ""."""
        hidden = (cfg_text.damage_hidden_reason(block)
                  or variant_flags_117.hidden_reason(block, whole, self.variant_mask))
        if not hidden and self.fallback.visibility:
            hidden = cfg_text.static_hidden_reason(block, timeline)
        return hidden

    def state_from(self, text, timeline, above):
        """What the entries of *text* see beside its own *timeline*: the state
        *above* it, the package's fallback bit and, when nothing playing shows
        it, the state it stands in (cfg_text.standing_state)."""
        bits = self.fallback.bits
        playing = state_clock.under(timeline, above)
        if not bits and (playing is None or not self.actor):
            bits = cfg_text.standing_state(text, playing, self.game)
        if not bits:
            return above
        return state_clock.under(above, state_clock.steady(bits))

    def walk(self, cfg_path, parent_mat, depth, ancestors, gates=(), ground=_LEVEL, held=None,
             above=None, whole=None, measure=None, moves=()):
        """*gates*: sequence gates of the FILE entries above (cfg_text.condition_gate);
        a light or effect inside shows only while all of them are open. *ground*
        is the terrain_adapt.Terrain under it, *held* the joint it hangs on
        (HeldBy), *above* the sequence of the CFG it is a FILE of, *whole* the
        object it is a part of, *measure* the unit_scale.Table.measure of that or
        of what it is mounted on, *moves* the steps that move the FILE entries
        above (_moves)."""
        if depth > self.max_depth or self.full():
            return
        resolved_cfg, text = self.read_cfg(cfg_path)
        if not text or resolved_cfg in ancestors:
            return
        ancestors = ancestors | {resolved_cfg}
        text = cfg_text.normalize_cfg(text)
        in_scene = scene_layout.SCENE_CFG in ancestors
        if depth == 0 or (in_scene and depth == 1):  # an object, not a part of one
            timeline = cfg_text.playing_sequence(text, self.sequence_id)
            if self.hand_down:
                self.state = sequence_models.package_state(text, self.sequence_id)
            above = whole = measure = None
        elif self.state is not None:
            timeline = sequence_models.child_sequence(text, self.state)
        else:
            timeline = cfg_text.playing_sequence(text, self.sequence_id)
        # A child of a game without the hand-down plays its own sequence.
        plays = {"plays": timeline and timeline["id"]} if depth and not self.hand_down else {}
        above = self.state_from(text, timeline, above)
        timeline = state_clock.under(timeline, above)
        if whole is None:
            whole, measure = cfg_path, self.measure(cfg_path, text, parent_mat, measure)
        self.add_lights(text, parent_mat, timeline, gates, resolved_cfg, ground, held, whole,
                        measure, moves)
        self.add_particles(text, parent_mat, resolved_cfg, gates, ground, held,
                           timeline, above, plays, whole, measure, moves)
        self.walk_files(text, resolved_cfg, parent_mat, depth, ancestors, timeline, gates,
                        ground, held, whole, measure, moves)

    @staticmethod
    def _gates(block, timeline, gates):
        """*gates* plus this entry's own, as plain records (JSON)."""
        own = (cfg_text.condition_gate(block, timeline), cfg_text.day_night_gate(block))
        return list(gates) + [cfg_text.gate_record(gate) for gate in own if gate]

    @staticmethod
    def _moves(parent_mat, block, world, timeline, raised, measure):
        """The links of the steps that move, turn or size an entry placed at
        *world*, as plain records: those a MODEL has in the package's rig."""
        switch = package_glb.placement_switch(parent_mat, block, world, timeline)
        return (*((switch,) if switch else ()),
                *package_glb.motion_links(block, world, timeline, raised, measure))

    def add_lights(self, text, parent_mat, timeline=None, gates=(), resolved_cfg="",
                   ground=_LEVEL, held=None, whole="", measure=None, moves=()):
        for block in _config_blocks(cfg_text.cfg_section(text, "Lights"), "LIGHT"):
            hidden = self.hidden_reason(block, timeline, whole)
            if hidden:
                self.skip("light skipped", reason=hidden,
                          name=cfg_text.cfg_field(block, "Name") or "")
                continue
            raised = transform_steps.first_shown(block, timeline)
            world, follows = package_glb.stood(parent_mat, block, "LIGHT", raised, ground)
            name_match = re.search(r"<Name>([^<]*)</Name>", block, re.I)
            name = name_match.group(1).strip() if name_match else ""
            color = marker_color(block)
            diffuse = [number_field(block, "Diffuse.r", 1.0),
                       number_field(block, "Diffuse.g", 0.72),
                       number_field(block, "Diffuse.b", 0.42)]
            intensity = number_field(block, "Diffuse.a", 1.0)
            range_value = round(max(0.01, number_field(block, "Range", 1.8)), 4)
            falloff = number_field(block, "Falloff", 2.0)
            theta = number_field(block, "Theta", 0.5)
            phi = number_field(block, "Phi", 0.8)
            width = number_field(block, "Width", 1.0)
            height = number_field(block, "Height", 1.0)
            light_type = int(number_field(block, "Type", 0.0))
            cast_shadows = bool(number_field(block, "CastShadows", 0.0))
            graph = light_graph(block)
            day_night = _day_night_transform(block)
            animate = _animate_offset(block)
            scale = _largest_scale(world)
            extra = {"color": color,
                     "diffuse": [round(max(0.0, value), 6) for value in diffuse],
                     "intensity": round(intensity, 6),
                     "falloff": round(falloff, 6),
                     "range": range_value,
                     "type": light_type, "castShadows": cast_shadows,
                     "theta": round(theta, 6), "phi": round(phi, 6),
                     "width": round(width, 6), "height": round(height, 6),
                     "scale": round(scale, 6)}
            if self.lamps is not None:
                extra["reach_117"] = round(self.lamps.reach(
                    light_area(light_type, width, height), intensity, scale), 4)
                extra["gain_117"] = self.lamps.gain
            if ground.share_of(follows):
                extra[live_ground.EXTRA] = ground.share_of(follows)
            extra.update(_volume_fields(block, light_type))
            if light_type == 2 or "lens_flare" in extra:
                extra["aim"] = _spot_aim(world)
            if graph:
                extra["graph"] = graph
                extra["graph_duration"] = round(
                    number_field(block, "GraphDuration", 1.0), 6)
            if day_night:
                extra["day_night"] = day_night
            if animate:
                extra["animate"] = animate
            link, _motion = package_glb.entry_rig(block, raised)
            if link is not None:
                # 1800 hangs many lights on a model joint (heavy_01/02 forge
                # lights, elevator and harbor lamps). Keep the host model and
                # the light's own transform so the viewer can place it on the
                # posed joint; the flat world above stays for the static case.
                extra["boneLink"] = {
                    "model": link.model, "hash": link.hash,
                    "bone": link.bone, "skeleton": link.skeleton,
                }
                host = joint_hosts.named(text, link.model, parent_mat, timeline)
                extra.update(self._on_joint(
                    host, package_glb.orient_matrix(block, raised)), cfg=resolved_cfg)
            elif held is not None:
                # A lantern in a hand: the lantern's joint carries its light.
                extra["heldLink"] = {**held.link, "cfg": held.cfg}
                extra.update(self._on_joint(held.host, package_glb.mul_mat4(
                    held.local, package_glb.orient_matrix(block, raised))))
            else:
                extra.update(self._carried(world))
            own_gates = self._gates(block, timeline, gates)
            if own_gates:
                # The sequence switches it on and off (heavy_01's forge lights).
                extra["gates"] = own_gates
            chain = [] if link is not None else [*moves]    # its joint has moved by these
            own_moves = self._moves(parent_mat, block, world, timeline, raised, measure)
            if chain or any(_carries(own, range_value * scale) for own in own_moves):
                extra["moves"] = [*chain, *own_moves]
                if "local" in extra:
                    extra["matrix"] = [round(value, 6) for value in world]
            self.add("light", name or "Light", _position(world), extra)

    def add_particles(self, text, parent_mat, resolved_cfg="", gates=(), ground=_LEVEL,
                      held=None, timeline=None, above=None, plays=None, whole="",
                      measure=None, moves=()):
        section = cfg_text.cfg_section(text, "Particles")
        for index, block in enumerate(_config_blocks(section, "PARTICLE")):
            if variant_flags_117.hidden_reason(block, whole, self.variant_mask):
                continue
            raised = transform_steps.first_shown(block, timeline)
            world, follows = package_glb.stood(parent_mat, block, "PARTICLE", raised, ground)
            name_match = re.search(r"<Name>([^<]*)</Name>", block, re.I)
            file_match = re.search(r"<FileName>([^<]*)</FileName>", block, re.I)
            scale = round(max(0.1, number_field(block, "Scale", 1.0)), 4)
            name = (name_match.group(1).strip() if name_match else "") or "Particle"
            particle_file = file_match.group(1).strip() if file_match else ""
            extra = {"scale": scale, "file": particle_file}
            if ground.share_of(follows):
                extra[live_ground.EXTRA] = ground.share_of(follows)
            if self.effects:
                # What the 1800 effect renderer needs (particle_playback):
                # the whole placement, and the entry's own fields; its
                # index is what a sequence's ParticleID names.
                fields = particle_playback.particle_entry_fields(block, raised)
                if (not self.fallback.visibility
                        and cfg_text.condition_gate(block, timeline) is None):
                    for gate in ("shownIf", "shownFade", "colorTransform"):
                        fields.pop(gate, None)
                # A DAMAGE_TRANSFORM scales the entry about its own origin
                # (fire_window_damage_01's flames start at 0.5); scale 0 turns it off
                # in plan_run.
                sized = _scaled(fields.get("damageScale", 1.0))
                extra.update(fields, matrix=[round(value, 6) for value in
                                             package_glb.mul_mat4(world, sized)],
                             cfg=resolved_cfg, index=index, **(plays or {}))
                # The joint it hangs on has moved by those above.
                chain = [*(() if "boneLink" in extra else moves),
                         *self._moves(parent_mat, block, world, timeline, raised, measure)]
                if chain:
                    extra["moves"] = chain
                if "boneLink" not in extra:
                    extra.update(self._carried(extra["matrix"]))
                if above is not None:
                    extra["stateAbove"] = state_clock.summary(above)
                if held is not None and "boneLink" not in extra:
                    # A flame on the torch in a hand: the torch's joint carries it.
                    extra["heldLink"] = {**held.link, "cfg": held.cfg}
                    extra.update(self._on_joint(held.host, package_glb.mul_mat4(
                        held.local, package_glb.mul_mat4(
                            package_glb.orient_matrix(block, raised), sized))))
                if "boneLink" in extra:
                    # A joint-hung entry stands at host joint * own
                    # transform; entries on different joints share a
                    # position here (heavy_06's ten molten pots).
                    host = joint_hosts.named(text, extra["boneLink"]["model"],
                                             parent_mat, timeline)
                    extra.update(self._on_joint(host, package_glb.mul_mat4(
                        package_glb.orient_matrix(block, raised), sized)))
            if gates:
                extra["fileGates"] = list(gates)  # particle_playback.live_tint
            self.add("particle", name, _position(world), extra)

    def _carried(self, world):
        """What makes a light or effect at *world* move with the joint that
        carries its CFG; {} for a CFG that nothing carries."""
        if self.carrier is None:
            return {}
        return {"joint": dict(self.carrier), "local": [round(value, 6) for value in world]}

    @staticmethod
    def _on_joint(host, own):
        """Where a light or effect stands seen from its joint: *own*, and which
        copy of the *host* model the joint belongs to."""
        fields = {"local": [round(value, 6) for value in joint_hosts.unscaled(host, own)]}
        return fields if host is None else {**fields, joint_hosts.WORLD: host.world}

    @staticmethod
    def _held(block, resolved_cfg, outer, raised, host_of):
        """The HeldBy of the child file of this FILE entry, or None; *host_of*
        gives the MODEL its link names."""
        own = package_glb.orient_matrix(block, raised)
        link = particle_playback.particle_entry_fields(block, raised).get("boneLink")
        if link:
            return HeldBy(link, resolved_cfg, own, host_of(link["model"]))
        return outer and outer._replace(local=package_glb.mul_mat4(outer.local, own))

    def walk_files(self, text, resolved_cfg, parent_mat, depth, ancestors, timeline=None,
                   gates=(), ground=_LEVEL, held=None, whole="", measure=None, moves=()):
        seen_children = set()
        for block in _config_blocks(cfg_text.cfg_section(text, "Files"), "FILE"):
            file_match = re.search(r"<FileName>([^<]+)</FileName>", block, re.I)
            if not file_match:
                continue
            hidden = self.hidden_reason(block, timeline, whole)
            if hidden:
                self.skip("file skipped", reason=hidden, file=file_match.group(1).strip())
                continue
            child = core._resolve_blender_ref(resolved_cfg, file_match.group(1).strip())
            if not child or not child.lower().endswith(".cfg"):
                continue
            raised = transform_steps.first_shown(block, timeline)
            child_world, follows = package_glb.stood(parent_mat, block, "FILE", raised, ground)
            child_gates = self._gates(block, timeline, gates)
            child_held = self._held(
                block, resolved_cfg, held, raised,
                lambda model: joint_hosts.named(text, model, parent_mat, timeline))
            child_key = (child, tuple(round(value, 4) for value in child_world),
                         json.dumps([child_gates, child_held and child_held.link]))
            if child_key in seen_children:
                continue
            seen_children.add(child_key)
            # The joint this FILE hangs on has moved by the steps above it.
            hung = child_held is not None and child_held.link is not (held and held.link)
            child_moves = self._moves(parent_mat, block, child_world, timeline, raised, measure)
            self.walk(child, child_world, depth + 1, ancestors, child_gates,
                      package_glb.ground_below(block, raised, ground, follows),
                      child_held, timeline, whole, measure,
                      child_moves if hung else (*moves, *child_moves))


def collect_scene_markers(cfg_path, *, read_entry, engine_cfg_path,
                          light_cap=None, particle_cap=None,
                          max_depth=MAX_DEPTH, effects=False, sequence_id=None,
                          hand_down=False, world=None, actor=False, ground=0.0,
                          game="", fallback=None, mounted=(), variant_mask=None, measure=None,
                          skipped=None):
    """Anno <Lights>/<Particles> placements (world space) across a CFG tree.

    Anno 117 bakes a full ``shared/`` copy of most building CFGs and the engine
    loads that copy in place of the ``data/`` source (*engine_cfg_path*). The
    baked copy carries the inlined lights and particles, while the source keeps
    the ``<Files>`` child references, so every node is opened with the same
    engine resolution the package walker uses. ``data/`` remains the fallback
    for CFGs without a baked copy and for the older games.

    *read_entry* returns a path's CFG text ("" when missing). *effects*
    (Anno 1800 and 117) adds what particle rendering needs to each particle.
    *world* is where the CFG stands (None: the package's origin), *ground* the
    height of the ground seen from there. *actor*: it
    is one feedback actor, so the effects of what it holds name the joint.
    *game* picks the rules of one game (cfg_text.idle_state), *fallback* is how
    the package walk placed the object, *mounted* the ``(cfg, world, joint)`` of what
    it put on the object beside its FILE entries; *joint* (None: none) is the one
    of the object that carries it, which stands at the object's origin.
    *variant_mask*: the VisibleFlags bits of an Anno 117 object (variant_flags_117).
    *measure*: the unit_scale.Table.measure of the game, for the DISTANCESCALE steps.
    *light_cap*/*particle_cap*: at most that many (None: all of them, since they
    are what the viewer draws). *skipped*: a Counter for the entries that the game
    hides too (log_skipped), None: each one is logged at once.
    """
    collector = _MarkerCollector(read_entry, engine_cfg_path, light_cap, particle_cap,
                                 max_depth, effects, sequence_id, hand_down, actor,
                                 game, fallback or Fallback(), variant_mask, measure, skipped)
    world = _IDENTITY if world is None else world
    collector.walk(cfg_path, world, 0, frozenset(),
                   ground=terrain_adapt.Terrain(world[13] + ground))
    # The table is not asked for the object that carries them ("").
    carrier = collector.measure("", read_entry(cfg_path) or "", world) if mounted else None
    for mounted_cfg, mounted_world, joint in mounted:
        collector.carrier = joint
        collector.walk(mounted_cfg, mounted_world, 1, frozenset(),
                       ground=terrain_adapt.Terrain(mounted_world[13]), measure=carrier)
    return {"lights": collector.lights, "particles": collector.particles}


def log_skipped(skipped):
    """One line for each different entry *skipped* (collect_scene_markers) counted."""
    for (message, *what), times in skipped.items():
        _dbg("markers", message, level="INFO", **dict(what), times=times)
