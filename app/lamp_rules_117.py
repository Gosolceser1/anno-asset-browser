"""How far and how bright Anno 117's lamps shine.

PROVEN (installed Anno117.exe): a lamp's update (0x142330342) ends its reach at
sqrt(area * intensity * LightFactor / LightFalloffEps) and multiplies its
colour by LightFactor (0x14232fdd1); the upload to the shaders (0x142584ec0)
triples the colour. Both named numbers are the game's own, in globals.xml.
The same upload gives the glow in the air (light_volumes) the colour times
another factor (0x142585122) and leaves a lamp out whose colour adds up to a
limit or less (0x1425850ef).
"""
from __future__ import annotations

import functools
import math
import re
from typing import NamedTuple

import debug_tools
import engine_runtime

GAME = "117"
GLOBALS_PATH = "data/base/config/engine/globals.xml"
_UPLOAD = (0x14258510E, "c5fa1005")         # vmovss xmm0, [rip + ..]
_VOLUME = (0x142585122, "c5fa1005")
_DARKEST = (0x1425850EF, "c5fa100d")


class LampRules(NamedTuple):
    """What every lamp shares: LightFactor, LightFalloffEps and the upload's factor."""
    factor: float
    cutoff: float
    upload: float

    def reach(self, area, intensity, scale):
        return scale * math.sqrt(area * max(intensity, 0.0) * self.factor / self.cutoff)

    @property
    def gain(self):
        """What the shaders get of a lamp's own colour."""
        return self.factor * self.upload


class VolumeRules(NamedTuple):
    """A lamp's glow in the air, from the colour its surfaces get."""
    share: float
    darkest: float          # of the lamp's own colour, r + g + b

    def of_surface(self, color, upload):
        own = [value / upload for value in color]
        return [value * self.share for value in own] if sum(own) > self.darkest else [0.0] * 3


@functools.lru_cache(maxsize=None)
def _volume(root):
    reader = engine_runtime.open_reader(GAME, root)
    values = (reader.rip_float(*_VOLUME, "LampVolumeFactor"),
              reader.rip_float(*_DARKEST, "LampDarkest"))
    return None if None in values else VolumeRules(*values)


def volume_color(color):
    """The glow's colour of a lamp whose surfaces get *color*; None when a
    number is NOT FOUND (reported by engine_runtime)."""
    root = engine_runtime.installed_root(GAME)
    rules, upload = _volume(root), _upload(root)
    return rules.of_surface(color, upload) if rules and upload else None


def read(read_entry):
    """The rules from the game *read_entry* reads, or None (reported) when a
    number is NOT FOUND."""
    return _rules(read_entry(GLOBALS_PATH) or "", _upload(engine_runtime.installed_root(GAME)))


@functools.lru_cache(maxsize=2)
def _rules(text, upload):
    found = {tag: re.search(rf"<{tag}>\s*([0-9.eE+-]+)\s*<", text)
             for tag in ("LightFactor", "LightFalloffEps")}
    for tag, match in found.items():
        if match is None:
            debug_tools.log("lighting", f"{tag} NOT FOUND in {GLOBALS_PATH}; lamps stay dark",
                            level="WARN", code="NF-LIGHTING", name=tag, game=GAME)
    if upload is None or None in found.values():
        return None
    return LampRules(*(float(match.group(1)) for match in found.values()), upload)


@functools.lru_cache(maxsize=None)
def _upload(root):
    return engine_runtime.open_reader(GAME, root).rip_float(*_UPLOAD, "LightUploadFactor")
