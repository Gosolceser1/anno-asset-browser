"""The colour of the dust that a piece of a building raises in the exploded view.

The games' files give their dust one colour, made for green meadows and streets; on the
viewer's dark ground that looks green. Real dust is what the thing is made of: red from
bricks, light from stone, with some dry earth in it. So it comes from the textures of what
lands. The viewer's own choice, as are the shares below.
"""
from __future__ import annotations

import threading
import time
from collections import Counter
from array import array

import debris
import rubble_117

FAIR = 0.04             # of a piece: so much of it is made of something that breaks off it
LOOKS = 48              # triangles of a piece that are looked at
REST = 0.004            # seconds after each piece at least, else as long as it took
EARTHY = 0.7            # how much of it is dry earth, which lies on everything
GAMMA = 2.2
PIXELS = 64             # a side of the texture's copy that is looked at: dust has one colour
EARTH = (1.42, 0.93, 0.45)      # dry earth, as bright as grey; the sky's light makes it greyer
GREY = 0.05             # a tint whose colours differ by less has none
OWN = 0.25              # how far a piece's dust is from that of the whole building
# So much paler the dust of a game is: the houses of Anno 117 are lime plaster and light stone,
# those of Anno 1800 brick and roof tiles. But mortar is what goes to powder: on films of brick
# houses that fall, the dust is cream too and as bright in the sun as a light wall.
PALER = {"117": 0.6, "1800": 0.35}
CREAM = (1.08, 1.00, 0.80)      # the dust of lime, as bright as grey
LIGHT = 1.7             # at least so bright: dark dust looks like smoke


def brightness(rgb):
    return 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]


def paler(colour, game):
    """*colour*, a tint as bright as grey, as the dust of that *game* has it."""
    share = PALER.get(game, 0.0)
    return tuple(value + (lime - value) * share for value, lime in zip(colour, CREAM))


def of_dust(rgb):
    """The dust of something *rgb* (0 to 255, as on the screen), as a tint for light, as
    bright as grey. It is red to yellow, never green or blue like moss or slate."""
    light = [(value / 255.0) ** GAMMA for value in rgb]
    grey = brightness(light)
    if grey <= 1e-4:
        return EARTH
    red, green, blue = sorted((value / grey for value in light), reverse=True)
    green = min(green, 0.5 * (red + blue))
    found = [value + (earth - value) * EARTHY
             for value, earth in zip((red, green, blue), EARTH)]
    grey = brightness(found)
    return tuple(value / grey for value in found)


def tint(own, wanted):
    """The tint for dust of the colour *wanted* (see of_dust), where the game's file has the
    tint *own*. A grey one (Anno 117) means that the picture itself is the colour of earth."""
    bright = max(LIGHT, brightness(own))
    if max(own) - min(own) < GREY * max(own):
        wanted = [value / earth for value, earth in zip(wanted, EARTH)]
        bright /= brightness(wanted)
    return tuple(bright * value for value in wanted)


def picture(emitter, images):
    """The mean colour, for light, of what the particle_assets.Emitter *emitter* draws before
    its tint, with *images* (key -> PIL RGBA); None without a picture. Anno 117 takes the
    colour from a ramp if there is one: its construct dust does, its smoke is grey."""
    for material, key in emitter.textures.items():
        ramp = emitter.maps.get(material, {}).get("albedo")
        image = images.get(ramp) or images.get(key)
        if image is None:
            continue
        red, green, blue, there = image.convert("RGBA").resize((PIXELS, PIXELS)).split()
        weights = there.tobytes()
        seen = sum(weights)
        if not seen:
            continue
        own = emitter.effect.colors[::max(1, len(emitter.effect.colors) // 1000)]
        shown = sum(colour[3] for colour in own)
        return tuple(
            sum((value / 255.0) ** GAMMA * weight
                for value, weight in zip(band.tobytes(), weights)) / seen
            * (sum(colour[axis] * colour[3] for colour in own) / shown if shown else 1.0)
            for axis, band in enumerate((red, green, blue)))
    return None


def like(tinted, shows, other):
    """The tint with which the picture *other* looks like *shows* does with *tinted*: colours
    as picture gives them, so that all dust of one building looks alike."""
    return tuple(colour * one / max(two, 1e-3)
                 for colour, one, two in zip(tinted, shows, other))


def mean(colour_of, triangles):
    """The mean colour of *triangles* (corners, places in the texture, material), None
    without any; *colour_of(material, places)*: that of one, None for nothing there."""
    step = max(1, len(triangles) // LOOKS)
    found = [colour_of(material, places) for _corners, places, material in triangles[::step]]
    found = [colour for colour in found if colour]
    if not found:
        return None
    return tuple(sum(colour[axis] for colour in found) / len(found) for axis in range(3))


class Stuff:
    """What the pieces of one model_parts.Split in *viewer* are made of: the colour of their
    dust, and the walls at their seam (debris.seam)."""

    def __init__(self, viewer, split):
        self._viewer, self._split = viewer, split
        self._own = None            # piece -> its triangles
        self._of, self._walls, self._names = {}, {}, {}
        self._whole = None          # the dust of the building, when all pieces are known
        self._lock = threading.Lock()

    def find(self, wanted):
        """Work out that of all *wanted* ((pieces, their box)) beside the drawing: large
        textures take a moment."""
        def work():
            with self._lock:
                self._own = self._split.triangles_by_piece
            for pieces, box in wanted:
                if pieces not in self._of:
                    began = time.perf_counter()
                    triangles = self._triangles(pieces)
                    self._walls[pieces] = debris.seam(triangles, box)
                    self._names[pieces] = self._textures(triangles)
                    rgb = mean(self._colour, triangles)
                    self._of[pieces] = of_dust(rgb) if rgb else EARTH
                    # The pieces are flying: a frame comes first.
                    time.sleep(max(REST, time.perf_counter() - began))
            found = [self._of[pieces] for pieces, _box in wanted]
            if found:
                self._whole = tuple(sum(colour[axis] for colour in found) / len(found)
                                    for axis in range(3))
        threading.Thread(target=work, name="dust colours", daemon=True).start()

    def of(self, pieces):
        """The tint for the dust of *pieces*: that of the whole building, a little nearer to
        what they are made of; EARTH until it is known."""
        if self._whole is None:
            return EARTH
        return tuple(whole + OWN * (own - whole)
                     for whole, own in zip(self._whole, self._of.get(pieces, self._whole)))

    def walls(self, pieces):
        """The walls at the seam of *pieces*; empty until they are known."""
        return self._walls.get(pieces, ())

    def names(self, pieces):
        """The names of the textures on *pieces*; empty until they are known."""
        return self._names.get(pieces, ())

    def _textures(self, triangles):
        """Of what covers a fair part of them: a beam in one corner makes no wooden house."""
        seen = Counter(material for _corners, _places, material
                       in triangles[::max(1, len(triangles) // LOOKS)])
        infos = getattr(self._viewer.model, "material_info", None) or {}
        return frozenset(rubble_117.textures_name(infos.get(material) or {})
                         for material, many in seen.items() if many > FAIR * seen.total())

    def _colour(self, material, places):
        return self._viewer._color(material, places, PIXELS)

    def _triangles(self, pieces):
        numbers = array("I")
        for piece in pieces:
            numbers.extend(self._own.get(piece, ()))
        return Some(self._viewer.model.triangles, numbers)


class Some:
    """Some of *triangles*, by their *numbers*. Of a hundred thousand only a few are looked
    at, so only those that a slice asks for are fetched."""

    def __init__(self, triangles, numbers):
        self._triangles, self._numbers = triangles, numbers

    def __len__(self):
        return len(self._numbers)

    def __getitem__(self, wanted):
        return [self._triangles[number] for number in self._numbers[wanted]]
