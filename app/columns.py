"""Arithmetic on whole columns of numbers, such as the x of every vertex of a mesh.

A wonder has half a million vertices, and Python computes with one number at a time.
Pillow, which draws the textures, adds and multiplies whole pictures at once, and one
kind of them has single floats for pixels. So a long column, an ``array("f")``, is taken
for a picture one pixel high; that is seventeen times as fast. The results are single
floats too, as the graphics card has them.
"""
from __future__ import annotations

import struct
from array import array
from itertools import compress

try:
    from PIL import Image, ImageMath
    _evaluate = ImageMath.lambda_eval       # since Pillow 10.3
except (ImportError, AttributeError):
    _evaluate = None

FEW = 600       # so many numbers a loop does as fast
STEPS = 256     # beyond: how many steps there are
_MODES = {"f": "F", "I": "I", "H": "I;16", "B": "L"}    # an array's type -> a picture's


def quick(count):
    """Whether *count* numbers are worth making a picture of them."""
    return count >= FEW and _evaluate is not None


def split(values, width):
    """The columns of an array that has *width* numbers of each row after another."""
    return [values[at::width] for at in range(width)]


def joined(columns):
    """The columns as one array that has the numbers of each row after another."""
    width = len(columns)
    found = array("f", bytes(4 * width * len(columns[0])))
    for at, values in enumerate(columns):
        found[at::width] = values
    return found


def of_rows(rows):
    """The columns of *rows*, a list of tuples; none without a row."""
    return [array("f", values) for values in zip(*rows)]


def constant(value, count):
    return array("f", [value]) * count


def ends(values):
    """The smallest and the largest number of the array *values*."""
    if not quick(len(values)):
        return min(values), max(values)
    return _picture(values).getextrema()


def find(column, value):
    """The number of the first row in which *column* has *value*; one of ``ends``."""
    raw, wanted = column.tobytes(), struct.pack("f", value)
    at = raw.find(wanted)
    while at >= 0 and at % 4:
        at = raw.find(wanted, at + 1)
    return at // 4 if at >= 0 else column.index(value)


def halves(raw):
    """The numbers of *raw*, half floats with the low byte first, as an array."""
    count = len(raw) // 2
    if quick(count):
        stored = Image.frombytes("I;16", (count, 1), raw).convert("I")
        size = _evaluate(lambda p: p["h"] & 0x7FFF, h=stored)
        if size.getextrema()[1] < 0x7C00:       # neither endless nor no number
            # Exponent and fraction in the places a single float has them. Its
            # exponent counts from 127, that of a half float from 15.
            bits = _evaluate(lambda p: p["s"] * (1 << 13), s=size)
            return _column(_evaluate(
                lambda p: p["f"] * 2.0 ** (127 - 15) * (1 - (p["h"] >> 15) * 2),
                f=Image.frombytes("F", (count, 1), bits.tobytes()), h=stored))
    return array("f", struct.unpack(f"<{count}e", raw))


def linear(columns, rows):
    """A column for each of *rows*, which are a factor for every one of *columns* and
    then a constant: the sum of the columns times their factors, and the constant."""
    if not quick(len(columns[0])):
        return [_looped(columns, factors, more) for *factors, more in rows]
    pictures = [_floats(values) for values in columns]
    return [_summed(columns, pictures, factors, more) for *factors, more in rows]


def _looped(columns, factors, more):
    if len(columns) == 3:
        a, b, c = factors
        return array("f", [a * x + b * y + c * z + more for x, y, z in zip(*columns)])
    return array("f", [sum(factor * value for factor, value in zip(factors, row)) + more
                       for row in zip(*columns)])


def _summed(columns, pictures, factors, more):
    used = [(at, factor) for at, factor in enumerate(factors) if factor]
    if not used:
        return constant(more, len(columns[0]))
    if used == [(used[0][0], 1.0)] and not more:
        at = used[0][0]
        return (columns[at] if getattr(columns[at], "typecode", "") == "f"
                else _column(pictures[at]))

    def total(pixels):
        found = None
        for at, factor in used:
            part = pixels[str(at)] if factor == 1.0 else pixels[str(at)] * factor
            found = part if found is None else found + part
        return found + more if more else found
    return _column(_evaluate(total, **{str(at): pictures[at] for at, _factor in used}))


def unit(columns, least, instead=(0.0, 0.0, 0.0)):
    """The three *columns* of directions, each made one long; *instead* of one shorter
    than *least*."""
    if not quick(len(columns[0])):
        rows = []
        for x, y, z in zip(*columns):
            length = (x * x + y * y + z * z) ** 0.5
            rows.append((x / length, y / length, z / length) if length >= least else instead)
        return of_rows(rows) or [array("f") for _column in columns]
    pictures = dict(zip("xyz", map(_floats, columns)))
    length = _evaluate(lambda p: (p["x"] * p["x"] + p["y"] * p["y"] + p["z"] * p["z"]) ** 0.5,
                       **pictures)
    if length.getextrema()[0] >= least:
        return [_column(_evaluate(lambda p: p["v"] / p["n"], v=part, n=length))
                for part in pictures.values()]
    enough = _evaluate(lambda p: p["n"] >= least, n=length)
    # Pillow gives 0 for a number over 0.
    return [_column(_evaluate(lambda p: p["v"] / p["n"] * p["e"] + (p["e"] < 0.5) * other,
                              v=part, n=length, e=enough))
            for part, other in zip(pictures.values(), instead)]


def beyond(columns, steps, limits):
    """The numbers of the rows that have more in one of *columns* than they may. That
    depends on the row's step, its number in the column *steps* without what is after the
    point: *limits* has a list of STEPS for each of *columns*."""
    at = _picture(steps).convert("L")       # less than 0 is 0, more than the last the last
    pictures = {f"has{number}": _picture(values) for number, values in enumerate(columns)}
    pictures.update((f"may{number}", at.point(limit, "F"))
                    for number, limit in enumerate(limits))

    def more(pixels):
        found = pixels["has0"] > pixels["may0"]
        for number in range(1, len(columns)):
            found = found + (pixels[f"has{number}"] > pixels[f"may{number}"])
        return found
    return list(compress(range(len(steps)), _evaluate(more, **pictures).convert("L").tobytes()))


def _picture(values):
    """*values* (an array or bytes) as a picture one pixel high."""
    mode = _MODES[getattr(values, "typecode", "B")]
    return Image.frombytes(mode, (len(values), 1), values)


def _floats(values):
    found = _picture(values)
    return found if found.mode == "F" else found.convert("F")


def _column(image):
    """The pixels of *image* as an array."""
    found = array("f")
    found.frombytes(image.tobytes())
    return found
