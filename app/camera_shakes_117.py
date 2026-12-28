"""How Anno 117 shakes the picture: its CameraShakeConfig assets, that of a rock that hits the
ground and that of an earthquake. Anno 1800 has none (no such tag in any of its config files).

Which two are taken is read from what uses them: a projectile names the shake of its impact, an
action of the tremor's quest starts the other. How long each lasts and how many times a second
it swings is the game's; that OscillationSpeed counts swings in a millisecond is INFERRED, its
reader in the exe is not traced. How far the viewer's picture moves is thud's.
"""
from __future__ import annotations

import re
from collections import Counter
from typing import NamedTuple

import engine_runtime

GAME = "117"
_USED = {"hit": re.compile(r"<CameraShakeImpact>(\d+)</CameraShakeImpact>"),
         "tremor": re.compile(r"<ActionStartCameraShake>\s*<CameraShakeConfig>(\d+)<")}
_CONFIG = re.compile(r"<CameraShakeConfig>(.*?)</CameraShakeConfig>", re.S)
_DURATION = re.compile(r"<Duration>\s*([0-9.]+)\s*<")
_SWINGS = re.compile(r"<TranslationConfig>.*?<OscillationSpeed>\s*([0-9.]+)\s*<"
                     r".*?</TranslationConfig>", re.S)


class Shake(NamedTuple):
    lasts: float        # seconds
    swings: float       # a second


SHAKES = {}             # "hit" and "tremor" -> its Shake, once the assets are read


def shakes_in(assets_text, properties_text):
    """``{"hit" and "tremor": the Shake}`` of those that the game's files give in full."""
    defaults = [body for body in _CONFIG.findall(properties_text) if _DURATION.search(body)]
    found = {}
    for kind, used in _USED.items():
        guids = Counter(used.findall(assets_text))
        if not guids:
            continue
        guid = guids.most_common(1)[0][0]
        start = assets_text.find(f"<GUID>{guid}</GUID>")
        end = assets_text.find("</Asset>", start)
        own = _CONFIG.search(assets_text, start, end) if start >= 0 else None
        if own is None:
            continue
        numbers = [next((float(got[1]) for body in (own[1], *defaults[:1])
                         if (got := tag.search(body))), None) for tag in (_DURATION, _SWINGS)]
        if None not in numbers and min(numbers) > 0.0:
            found[kind] = Shake(numbers[0] / 1000.0, numbers[1] * 1000.0)
    return found


def add(assets_text, properties_text):
    """Learn the shakes from the open game's files; the log says what is NOT FOUND."""
    SHAKES.update(shakes_in(assets_text or "", properties_text or ""))
    for kind in _USED:
        shake = SHAKES.get(kind)
        engine_runtime._log("camera-shake", f"Anno 117 camera shake {kind}: "
                            f"{shake or 'NOT FOUND; the picture does not shake'}",
                            level="INFO" if shake else "WARN")
