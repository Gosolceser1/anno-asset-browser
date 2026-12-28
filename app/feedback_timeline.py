"""What a planned Anno 1800 feedback actor does over time, for the viewer.

``feedback_spawn_1800`` plays an actor's loops as the engine does and records
the result here: where it stands and faces, which sequence it plays since
when, how opaque and how large it is. The record starts with a *lead* that is
seen once (Loop0) and then repeats from ``lead`` to ``length``. All times are
milliseconds. ``feedback_actors.Timeline`` is the older form, still used for
Anno 117; both answer the same calls.
"""
from __future__ import annotations

import bisect

import feedback_actors
from feedback_motion import MOVE, RAMP, TURN, Piece
from state_clock import loop_clock

SECOND = 1000.0
_KINDS = (TURN, MOVE, RAMP)
_HIDDEN = (0.0,) * 16


def _begin(mark):
    return mark[0]


def read_timeline(extras):
    """The timeline a package carries as *extras*: an EngineTimeline (1800) or
    the older feedback_actors.Timeline (117). One that was kept in memory
    (KeptTimelines) is there already."""
    if isinstance(extras, EngineTimeline):
        return extras
    kind = EngineTimeline if "motion" in extras else feedback_actors.Timeline
    return kind.from_extras(extras)


class EngineTimeline:
    """One actor's record.

    ``motion``: ``(from, base, Piece)``, the piece at ``t - base``; ``clips``:
    ``(from, sequence, since)``; ``opacity`` and ``scales``: ``(from, value)``,
    opacity running straight from one mark to the next.
    """

    def __init__(self, motion, clips, opacity, scales, lead, length):
        self.motion, self.clips = motion, clips
        self.opacity, self.scales = opacity, scales
        self.lead, self.length = lead, length
        self.origin, self.origin_yaw = motion[0][2].at(motion[0][0] - motion[0][1])
        self.scale = _step_value(scales, lead)
        self._starts = [entry[0] for entry in motion]

    # -- playback ----------------------------------------------------------
    @property
    def total_length(self):
        return self.length / SECOND

    def _clock(self, seconds):
        return loop_clock(max(seconds, 0.0) * SECOND, self.length, self.lead)

    def pose(self, seconds):
        """``(position, yaw, scale)`` *seconds* into playback."""
        return self._pose(self._clock(seconds))

    def _pose(self, ms):
        _start, base, piece = self.motion[max(bisect.bisect_right(self._starts, ms) - 1, 0)]
        return (*piece.at(ms - base), _step_value(self.scales, ms))

    def opacity_at(self, seconds):
        """0 (not drawn) to 1."""
        return self._opacity(self._clock(seconds))

    def _opacity(self, ms):
        index = bisect.bisect_right(self.opacity, (ms, float("inf"))) - 1
        at, value = self.opacity[max(index, 0)]
        if index < 0 or index + 1 == len(self.opacity):
            return value
        then, following = self.opacity[index + 1]
        return value + (following - value) * (ms - at) / (then - at)

    def delta(self, seconds):
        """The matrix from the placed actor to where it is now; None when it
        stands as placed, all zero when it is not visible."""
        return self.moment(seconds)[1]

    def moment(self, seconds):
        """``(opacity_at, delta)``."""
        ms = self._clock(seconds)
        opacity = self._opacity(ms)
        if opacity <= 0.0:
            return opacity, list(_HIDDEN)
        position, yaw, scale = self._pose(ms)
        ratio = scale / self.scale
        if position == self.origin and yaw == self.origin_yaw and ratio == 1.0:
            return opacity, None
        return opacity, feedback_actors.placement_delta(
            *position, yaw, self.origin, self.origin_yaw, ratio)

    def straight_until(self, seconds):
        """How long after *seconds* it goes on as it does then: standing or straight ahead,
        with the same sequence. *seconds* itself while it turns or changes its speed."""
        ms = self._clock(seconds)
        at = max(bisect.bisect_right(self._starts, ms) - 1, 0)
        piece = self.motion[at][2]
        if piece.turn or (piece.kind == RAMP and piece.start != piece.end):
            return seconds
        ends = [self.length, *self._starts[at + 1:at + 2]]
        for marks in (self.clips, self.opacity, self.scales):
            following = bisect.bisect_right(marks, ms, key=_begin)
            if following < len(marks):
                ends.append(marks[following][0])
        return seconds + (min(ends) - ms) / SECOND

    # -- what it plays -----------------------------------------------------
    def sequences(self):
        """The sequences it plays, in order, without repeats."""
        return list(dict.fromkeys(number for _at, number, _since in self.clips if number > 0))

    def dominant_sequence(self):
        """The sequence the repeating part spends the most time in."""
        totals = {}
        for at, end, number, _since in self._clip_spans():
            if number > 0:
                totals[number] = totals.get(number, 0) + max(end - max(at, self.lead), 0)
        return max(totals, key=totals.get) if totals else feedback_actors.NO_SEQUENCE

    def _clip_spans(self):
        ends = [entry[0] for entry in self.clips[1:]] + [self.length]
        return [(at, end, number, since)
                for (at, number, since), end in zip(self.clips, ends) if end > at]

    def cycle_extras(self):
        """The clip windows in seconds, cut where the actor appears or goes:
        ``since`` is when the sequence started, ``lead`` where repeats begin."""
        marks = self._visibility()
        entries = []
        for at, end, number, since in self._clip_spans():
            for (start, visible), stop in zip(marks, [m[0] for m in marks[1:]] + [self.length]):
                begin, until = max(at, start), min(end, stop)
                if until > begin:
                    entries.append({"at": begin / SECOND, "duration": (until - begin) / SECOND,
                                    "sequence": number, "visible": visible,
                                    "since": since / SECOND, "lead": self.lead / SECOND})
        return entries

    def _visibility(self):
        """``(ms, visible)`` at every change."""
        marks = []
        ends = [*self.opacity[1:], (self.length, self.opacity[-1][1])]
        for (at, value), (then, following) in zip(self.opacity, ends):
            if then <= at:
                continue
            visible = value > 0.0 or following > 0.0
            if not marks or marks[-1][1] != visible:
                marks.append((at, visible))
        return marks

    @property
    def shown(self):
        return any(visible for _at, visible in self._visibility())

    @property
    def moves(self):
        return any(piece.turn or piece.start != piece.end for *_at, piece in self.motion)

    def movements(self):
        """``(begin, end, "walk" or "turn")`` in seconds, joined pieces as one."""
        runs = []
        ends = [*self._starts[1:], self.length]
        for (start, _base, piece), end in zip(self.motion, ends):
            if piece.start != piece.end:
                kind = "walk"
            elif piece.turn:
                kind = "turn"
            else:
                continue
            if end <= start:
                continue
            if runs and runs[-1][1:] == [start, kind]:
                runs[-1][1] = end
            else:
                runs.append([start, end, kind])
        return [(begin / SECOND, end / SECOND, kind) for begin, end, kind in runs]

    # -- transport ---------------------------------------------------------
    def to_extras(self):
        """The JSON form a package node carries as ``annoFeedback``."""
        return {
            "lead": self.lead, "length": self.length,
            "motion": [[start, base, _KINDS.index(piece.kind), piece.ms,
                        *(round(value, 5) for value in
                          (*piece.start, *piece.end, piece.yaw, piece.turn, piece.v0, piece.v1))]
                       for start, base, piece in self.motion],
            "clips": [list(entry) for entry in self.clips],
            "opacity": [[at, round(value, 4)] for at, value in self.opacity],
            "scales": [[at, round(value, 6)] for at, value in self.scales],
        }

    @classmethod
    def from_extras(cls, data):
        motion = [(row[0], row[1], Piece(_KINDS[row[2]], row[3], tuple(row[4:7]),
                                         tuple(row[7:10]), *row[10:14]))
                  for row in data["motion"]]
        return cls(motion, *([tuple(entry) for entry in data[name]]
                             for name in ("clips", "opacity", "scales")),
                   data["lead"], data["length"])


class WrittenTimelines:
    """Timelines on their way into a package file, each written out once however
    many nodes and effects carry it."""

    def __init__(self):
        self._written = {}      # id -> (the timeline, which must live on, its form)

    def stored(self, timeline):
        """What the package's document holds for *timeline*."""
        if id(timeline) not in self._written:
            self._written[id(timeline)] = timeline, self._form(timeline)
        return self._written[id(timeline)][1]

    def _form(self, timeline):
        return timeline.to_extras()


class KeptTimelines(WrittenTimelines):
    """The timelines of a package that goes to the viewer in memory. Its document
    holds their numbers; ``put_back`` replaces those with the timelines. As text
    they were 200 of the 220 MB of the hippodrome's document (716 actors)."""

    NUMBER = "keptTimeline"

    def __init__(self):
        super().__init__()
        self._kept = []

    def _form(self, timeline):
        if not isinstance(timeline, EngineTimeline):
            return super()._form(timeline)
        self._kept.append(timeline)
        return {self.NUMBER: len(self._kept) - 1}

    def put_back(self, doc):
        """Give the parsed *doc* the timelines whose numbers it holds."""
        scene = ((doc.get("asset") or {}).get("extras") or {}).get("annoRdaScene") or {}
        holders = [(node.get("extras") or {}, "annoFeedback") for node in doc.get("nodes") or ()]
        holders += [(record["actor"], "timeline")
                    for kind in ("lights", "particles") for record in scene.get(kind) or ()
                    if "actor" in record]
        for holder, name in holders:
            form = holder.get(name)
            if isinstance(form, dict) and self.NUMBER in form:
                holder[name] = self._kept[form[self.NUMBER]]


def _step_value(marks, ms):
    value = marks[0][1]
    for at, following in marks:
        if at > ms:
            break
        value = following
    return value
