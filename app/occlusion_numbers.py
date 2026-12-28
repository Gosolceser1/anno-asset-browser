"""The numbers both games feed their ambient occlusion shader, once they are read.

Anno1800.exe 0x141dc4120 and Anno117.exe 0x1423d6ce0 turn the settings into the
shader's constants with the same formula, and 0x141dc3db0 and 0x1423d6950 make
the jitter table the same way. Each game reads its own settings and literals
(ambient_occlusion_1800, ambient_occlusion_117).
"""
from __future__ import annotations

import math
import struct
from dataclasses import dataclass


@dataclass(frozen=True)
class OcclusionNumbers:
    """Every number was read; none is a default."""
    settings: dict
    literals: dict
    directions: int
    steps: int
    kernel: int
    adaptive: bool
    jitter: tuple             # (cos, sin, start, unused) per slice
    camera_far: float

    def constants(self, width, height, m11, m22, near, far):
        """cbSSAOGlobal for a *width* x *height* view.

        *near* and *far* are those of the depth buffer being read; the numbers
        that shape the effect keep the game camera's own range.
        """
        value, number = self.settings, self.literals
        one, half = number["one"], number["half"]
        across, down = one / abs(m11), one / abs(m22)
        radius = max(number["epsilon"], value["radius"] * number["radius_scale"])
        small_factor = one
        if not self.adaptive:
            radius *= half
            small_factor = number["large_factor"]
        bias = min(max(value["bias"], 0.0), half)
        gain = one / (one - bias)
        to_screen = radius * half / down * height
        eye, reach = value["camera_near"], self.camera_far
        floor = number["epsilon"]
        sharp_far = max(0.0, value["sharpness"]) * number["four"]

        def scale(name):
            return min(max(value[name], 0.0), number["four"]) * gain

        small = scale("small_scale")
        return {
            "cInvQuarterRes": (one / width * number["four"], one / height * number["four"]),
            "cInvFullRes": (one / width, one / height),
            "cUVToView0": (across + across, down * number["minus_two"]),
            "cUVToView1": (across * number["minus_one"], down),
            "cLinearizeDepth0": one / far - one / near,
            "cLinearizeDepth1": one / near,
            "cNegInvRadius2": number["minus_one"] / (radius * radius),
            "cRadiusToScreen": to_screen,
            "cNDotVBias": bias,
            "cPowerExponent": min(max(value["power"], one), number["power_max"]),
            "cBlurSharpnessFar": sharp_far,
            "cBlurSharpnessNear": max(one, value["near_sharpness"]) * sharp_far,
            "cBlurSharpnessNearDepth": ((reach - eye) * value["near_depth"]
                                        * number["near_depth_scale"] + eye),
            "cBlurSharpnessFarDepth": ((reach - eye) * value["far_depth"] * number["fifth"]
                                       + eye + floor),
            "cSmallScaleAOFac": (small + small) * small_factor,
            "cLargeScaleAOFac": scale("large_scale") * number["large_factor"],
            "cForegroundRadiusPixels": to_screen / max(
                floor, eye, value["foreground"] * reach * number["fifth"]),
            "cBackgroundRadiusPixels": to_screen / max(
                floor, eye + eye, value["background"] * reach * number["two_fifths"]),
        }


def jitter(counts, two_pi, random_range):
    """The table the games make with srand(seed) and three rand() a row."""
    state = counts["seed"]

    def random():
        nonlocal state
        state = (state * counts["multiplier"] + counts["increment"]) & 0xFFFFFFFF
        return single(((state >> counts["shift"]) & counts["mask"]) / random_range)

    rows = []
    for _ in range(counts["rows"]):
        turn, start, unused = random(), random(), random()
        angle = single(single(turn * two_pi) / counts["directions"])
        rows.append((single(math.cos(angle)), single(math.sin(angle)), start, unused))
    return tuple(rows)


def single(value):
    """*value* as a 32-bit float."""
    return struct.unpack("<f", struct.pack("<f", value))[0]
