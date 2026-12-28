"""Which parts of an exploded view get a name: as many as can stand next to what
they name. On a small object more would fan out from one spot; those come when the
mouse is on their part. The sizes below are the viewer's choice, not game rules.
"""
from __future__ import annotations

LEVEL = 1.6             # name heights that a name may stand above or below its line's start
KEPT = 2.4              # the same for a name that is there already: it would flicker
BESIDE = 0.1            # of the model's width: a line may pass this much of another part
ABOVE = 6               # pixels between a small thing and its name above it
LONGEST = 30            # characters beside the model; the card has the whole name


def chosen(order, always, shown, away):
    """The keys of *order*, the most important first, that get a name. Those in
    *always* do, and the first one. *shown*: those that had one before.
    *away*(keys) gives, when these have a name, key -> how many name heights
    each is from being level; a key without a place is not in it."""
    order = list(order)
    sure = [key for key in order if key in always] or order[:1]
    found = list(sure)
    for key in order:
        if key in sure:
            continue
        distances = away([*found, key])
        if key in distances and all(
                distance <= (KEPT if own in shown else LEVEL)
                for own, distance in distances.items() if own not in sure):
            found.append(key)
    return set(found)


def tops(names, first, last, between):
    """Where the names of a column start, ``(the height each belongs at, how high
    it is)`` from the top: next to that height, and where they would cover each
    other as far above it as below it."""
    groups, above = [], 0       # [what they would like on average, how many]
    for level, high in names:
        groups.append([level - high / 2 - above, 1])
        while len(groups) > 1 and groups[-2][0] >= groups[-1][0]:
            (one, many), (other, more) = groups[-2:]
            groups[-2:] = [[(one * many + other * more) / (many + more), many + more]]
        above += high + between
    lowest = last - (above - between)
    found, above = [], 0
    likes = [like for like, many in groups for _name in range(many)]
    for like, (_level, high) in zip(likes, names):
        found.append(round(max(first, min(like, lowest))) + above)
        above += high + between
    return found


def across_the_model(right, starts, span, shown, slack, others):
    """Those of *right*, whose names had to go to the right side, whose lines would
    start on the left half of the model and cross what stands there. *starts*: key ->
    the left and the right end of its part; *others*: ``(left, right, top, bottom)``
    of every part. A roof high above the rest has nothing beside it."""
    middle = (span[0] + span[1]) / 2

    def crosses(key):
        (x, y), kept = starts[key][1][:2], slack if key in shown else 0
        return x < middle - kept and any(
            right_end > x + BESIDE * (span[1] - span[0]) and top + kept < y < bottom - kept
            for _left, right_end, top, bottom in others)
    return {key for key in right if crosses(key)}


def above(middle, top, size, room):
    """Where a name of *size* starts that stands above something: its *middle* and
    *top* in a picture with *room*, which the name does not leave."""
    (wide, high), (width, height) = size, room
    return (round(max(0, min(middle - wide / 2, width - wide))),
            round(max(0, min(top - high - ABOVE, height - high))))


def shortened(text):
    """*text* for a name beside the model, too long ones without what is before
    their last word: that one says what it is ("roof"), the first ones which one."""
    if len(text) <= LONGEST:
        return text
    first, _space, last = text.rpartition(" ")
    if not first or len(last) > LONGEST // 2:
        return text[:LONGEST - 1].rstrip(" …") + "…"
    return f"{first[:LONGEST - 2 - len(last)].rstrip()}… {last}"
