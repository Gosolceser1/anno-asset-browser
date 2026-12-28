"""The colours of Anno 1800's props (the ``<Colors>`` of a .prp file).

A .prp can list several colours. Every placed prop takes one of them, and its
shader multiplies the texture by it: whole for SimplePBR, Grass, Terrain and the
decals (functions_prop.fxh UnpackPropColor -> ObjectColor), the leaves alone for
Plant (prop_plant.fx:578). Read in Anno1800.exe:

* 0x141f05280, the .prp reader: ``Count`` and ``Color%d.r/.g/.b``; a channel
  the file leaves out is 1 (0x141ced2d0).
* 0x141d82c70 gives every prop a number when it is made: rand() by a remainder,
  compiled as a multiplication. Nothing in the files says which one it gets, so
  here a prop draws it once and keeps it while the app runs (model_random).
* 0x141f06d90 picks the colour: the number's remainder by how many there are,
  times the prop's own colour. That one is white: no PROP of a CFG has any. The
  fixed pick at +0x268 is set by the game's editor alone (0x141cbb380).
* 0x141d83480 packs it into four bytes: half of it in 255 steps, the two lowest
  bits of blue used for something else.
"""
from __future__ import annotations

import re
import struct

import engine_runtime
import material_colour
import model_random
import shader_sources

GAME = "1800"
_SHADER = "data/shaders/include/functions_prop.fxh"
_CHANNELS = "rgb"
_SHIFTS = {"r": 16, "g": 8, "b": 0}     # which byte of the packed colour
_COLOR = re.compile(r"color(\d+)\.([rgb])", re.I)


# --- the file ---------------------------------------------------------------

def palette(prop):
    """The colours a ``<Prop>`` element lists, as the file writes them."""
    node = prop.find("Colors")
    if node is None:
        return ()
    try:
        count = int((node.findtext("Count") or "0").strip())
    except ValueError:
        return ()
    colors = [[1.0] * len(_CHANNELS) for _ in range(max(0, count))]
    for child in node:
        named = _COLOR.fullmatch(child.tag)
        if named and int(named.group(1)) < count:
            try:
                value = float((child.text or "").strip())
            except ValueError:
                continue
            colors[int(named.group(1))][_CHANNELS.index(named.group(2).lower())] = value
    return tuple(tuple(color) for color in colors)


# --- the engine's numbers ---------------------------------------------------

def _reader():
    return engine_runtime.open_reader(GAME, engine_runtime.installed_root(GAME))


def numbers():
    """How many numbers a prop can get; None when not readable."""
    reader = _reader()
    factor = reader.immediate(0x141D82CAC, "b8", 4, "prop colour divisor")
    shift = reader.immediate(0x141D82CC0, "c1fa", 1, "prop colour divisor shift")
    if not factor or shift is None:
        return None
    # A 32-bit value times this factor, 32 + shift bits down, is it divided.
    return round((1 << (32 + shift)) / (factor & 0xFFFFFFFF))


def _single(value):
    return struct.unpack("<f", struct.pack("<f", value))[0]


def shader_colors(colors):
    """What the shader multiplies by for each of *colors*, or None when the
    exe or the shader cannot be read."""
    reader = _reader()
    full = reader.rip_float(0x141D834CD, "f30f1035", "prop colour steps")
    half = reader.rip_float(0x141D835E0, "f30f100d", "prop colour scale")
    kept = reader.immediate(0x141D8367E, "83e2", 1, "prop colour bits kept")
    parts = {channel: shader_sources.source_number(
        GAME, _SHADER,
        r"color\.%s\s*=\s*\(\(packed\s*>>\s*%d\)\s*&\s*0xff\)\s*/\s*([0-9.]+)"
        % (channel, _SHIFTS[channel]), f"UnpackPropColor {channel}")
        for channel in _CHANNELS}
    if None in (full, half, kept) or not all(parts.values()):
        return None
    found = []
    for color in colors:
        steps = [int(_single(_single(_single(_single(value) * half) * full) + half)) & 0xFF
                 for value in color]
        steps[_CHANNELS.index("b")] &= kept
        found.append(material_colour.linear(
            GAME, [step / parts[channel] for step, channel in zip(steps, _CHANNELS)]))
    return found


# --- the choice -------------------------------------------------------------

def note(material, info, colors):
    """Put the colours a prop's *material* can take, its own one in them, into
    its annoRda *info*."""
    multipliers = shader_colors(colors)
    if not multipliers:
        return
    pbr = material.setdefault("pbrMetallicRoughness", {})
    factor = pbr.get("baseColorFactor") or [1.0] * 4
    info["propColors"] = [[round(own * value, 6) for own, value in zip(factor, multiplier)]
                          for multiplier in multipliers]


def _choice(material, number):
    colors = ((material.get("extras") or {}).get("annoRda") or {}).get("propColors")
    return {"propColor": number % len(colors)} if colors and number is not None else {}


def _take(material, choice):
    info = material["extras"]["annoRda"]
    info.update(choice)
    pbr = material["pbrMetallicRoughness"]
    alpha = (pbr.get("baseColorFactor") or [1.0] * 4)[3]
    pbr["baseColorFactor"] = [*info["propColors"][choice["propColor"]], alpha]


def choose(materials, cfg_path, mesh):
    """The colour of a prop shown on its own."""
    if not any(_choice(material, 0) for material in materials):
        return
    count = numbers()
    number = None if count is None else (
        model_random.scrambled(GAME, "prop", *model_random.model_place(cfg_path, mesh)) % count)
    for material in materials:
        choice = _choice(material, number)
        if choice:
            _take(material, choice)


def for_instances(game, cfg_path, instances, entries=None, people=None):
    """``{placement index: number}`` as model_random.for_instances has it."""
    count = numbers() if str(game) == GAME else None
    if count is None:
        return {}
    return {index: model_random.scrambled(GAME, "prop", *place) % count
            for index, place in model_random.places(cfg_path, instances, entries, people)}


def choose_placed(merged, placed):
    """Give every placed prop of a merged GLB its own colour; see
    model_random.choose_placed."""
    return model_random.choose_placed(merged, placed, choice_of=_choice, take=_take)
