"""How Anno 1800 moves a feedback actor along its way points.

A walk is a list of timed pieces, each a few integer milliseconds long:
turning on the spot (0x141bdebd0, eased), moving at one speed (0x141bded70 and
0x141bdefd0) and speeding up or slowing down (0x141bdf5d0). People, whose
asset sets ForcePrimitiveMovement, are planned by 0x141c16820 and everything
else by 0x141c17090. Angles are radians in game space, atan2(dz, dx); all
numbers come from feedback_constants_1800. Anno 117's planner was traced on its
own (0x1404ec3d0, 0x1404ed6f0) and works the same way but for what
feedback_spawn_117.Planner changes; its numbers: feedback_constants_117.
"""
from __future__ import annotations

import math
from dataclasses import dataclass

TURN, MOVE, RAMP = "turn", "move", "ramp"


@dataclass(frozen=True)
class Mover:
    """The movement descriptor 0x14402c010 builds from an asset's Walking."""
    speed: float            # metres a second
    acceleration: float
    deceleration: float     # negative
    turn_speed: float       # radians a second
    turn_in_place: float
    turn_radius: float
    turn_slowdown: float    # TurnDeceleration
    turn_movement: float    # percent
    arc_step: int           # milliseconds, by CurveSegmentDensity
    primitive: bool         # ForcePrimitiveMovement


@dataclass(frozen=True)
class Piece:
    """One timed movement: *turn* is added to *yaw* over *ms*."""
    kind: str
    ms: int
    start: tuple
    end: tuple
    yaw: float
    turn: float = 0.0
    v0: float = 0.0
    v1: float = 0.0

    @property
    def end_yaw(self):
        return self.yaw + self.turn

    def at(self, ms):
        """``(position, yaw)`` *ms* into the piece."""
        share = min(max(ms / self.ms, 0.0), 1.0)
        way, turned = share, share
        if self.kind == TURN:
            turned = 0.5 * (1.0 - math.cos(math.pi * share))
        elif self.kind == RAMP and self.v0 + self.v1 > 0.0:
            # v0*s + (dv/T)*s^2/2 over the length (v0+v1)/2*T.
            way = share * (2.0 * self.v0 + (self.v1 - self.v0) * share) / (self.v0 + self.v1)
        return _between(self.start, self.end, way), self.yaw + self.turn * turned


class Planner:
    # Does the last stretch get the plain speed limit instead of a blend? Only
    # where a game's own planner asks for it (feedback_spawn_117).
    LAST_REACH = False

    def __init__(self, constants):
        self.c = constants

    def plan(self, points, start_yaw, end_yaw, start_speed, end_speed, mover):
        """The pieces of a walk through *points*, or None when it cannot start.

        *end_yaw* None: the actor keeps facing its last leg.
        """
        points = [tuple(map(float, point)) for point in points]
        if not points:
            return None
        if mover.primitive:
            return self._primitive(points, start_yaw, end_yaw, mover)
        return self._accelerated(points, start_yaw, end_yaw, start_speed, end_speed, mover)

    # -- pieces -----------------------------------------------------------
    def _ms(self, seconds):
        return max(1, int(seconds * self.c.milliseconds))

    def turn(self, point, yaw, target, speed):
        """Turning on the spot, the short way round."""
        angle = self.short_angle(target - yaw)
        return Piece(TURN, self._ms(abs(angle) / speed), point, point, yaw, angle)

    def _move(self, start, end, speed, yaw, target):
        return Piece(MOVE, self._ms(math.dist(start, end) / speed), start, end,
                     yaw, self.short_angle(target - yaw), speed, speed)

    def _ramp(self, start, end, v0, v1, yaw, target):
        mean = (v0 + v1) * self.c.half
        ms = self._ms(math.dist(start, end) / mean) if mean > 0.0 else 1
        return Piece(RAMP, ms, start, end, yaw, self.short_angle(target - yaw), v0, v1)

    def _wrap(self, angle):
        return angle % self.c.two_pi

    def short_angle(self, angle):
        """*angle* in [-pi, pi)."""
        angle = angle % self.c.two_pi
        return angle - self.c.two_pi if angle >= self.c.two_pi / 2.0 else angle

    # -- people -----------------------------------------------------------
    def _primitive(self, points, start_yaw, end_yaw, mover):
        """0x141c16820: one speed, sharp corners, turning shared by both legs."""
        points = _merge(points, self.c.primitive_merge)
        if len(points) == 1:
            return self._stand(points[0], start_yaw, end_yaw, mover.turn_speed)
        if mover.speed <= 0.0 or mover.turn_speed <= 0.0:
            return None
        yaw = _heading(points[0], points[1])
        pieces = [self.turn(points[0], start_yaw, yaw, mover.turn_speed)]
        for index in range(len(points) - 1):
            here, there = points[index], points[index + 1]
            leg = _heading(here, there)
            # Measured from this leg's own start, not from the corner.
            following = (_heading(here, points[index + 2])
                         if index + 2 < len(points) else leg)
            turn_in = abs(self.short_angle(leg - yaw)) / mover.turn_speed
            turn_out = abs(self.short_angle(following - leg)) / mover.turn_speed
            seconds = math.dist(here, there) / mover.speed
            if seconds > turn_in + turn_out:
                first = _between(here, there, turn_in / seconds)
                last = _between(here, there, (seconds - turn_out) / seconds)
                if turn_in:
                    pieces.append(self._move(here, first, mover.speed, yaw, leg))
                pieces.append(self._move(first, last, mover.speed, leg, leg))
                if turn_out:
                    pieces.append(self._move(last, there, mover.speed, leg, following))
                yaw = following
            else:
                target = (yaw + self.short_angle(following - yaw) * turn_in / seconds
                          if seconds > turn_in else following)
                pieces.append(self._move(here, there, mover.speed, yaw, target))
                yaw = target
        if end_yaw is not None and self.short_angle(end_yaw - yaw):
            pieces.append(self.turn(points[-1], yaw, end_yaw, mover.turn_speed))
        return pieces

    def _stand(self, point, yaw, end_yaw, speed):
        """A path of one point: a turn there, or one millisecond."""
        if end_yaw is None or end_yaw == yaw:
            return [Piece(MOVE, 1, point, point, yaw)]
        return [self.turn(point, yaw, end_yaw, speed)] if speed > 0.0 else None

    # -- animals and vehicles ----------------------------------------------
    def _accelerated(self, points, start_yaw, end_yaw, start_speed, end_speed, mover):
        """0x141c17090: rounded corners, acceleration and braking."""
        if not (0.0 < mover.speed < self.c.speed_limit and mover.acceleration > 0.0
                and mover.deceleration < 0.0 and mover.turn_speed > 0.0):
            return None
        points = _merge(points, self.c.merge)
        if len(points) == 1:
            return self._stand(points[0], start_yaw, end_yaw, mover.turn_in_place)
        pieces, way = self._start(points, start_yaw, start_speed, mover)
        self._corners(way, points, mover)
        lengths = [math.dist(a[0], b[0]) for a, b in zip(way, way[1:])]
        speeds = self._speeds([step[2] for step in way], lengths, end_speed, mover)
        yaws = self._smoothed([step[1] for step in way], lengths, mover)
        for index, length in enumerate(lengths):
            here, there = way[index], way[index + 1]
            v0, v1 = speeds[index], speeds[index + 1]
            if length < self.c.short_segment:
                if index == len(lengths) - 1:
                    pieces.append(self._ramp(here[0], there[0], v0, v1,
                                             yaws[index], yaws[index + 1]))
                continue
            cap = max(v0, v0 if here[3] else mover.speed, v1)
            pieces.extend(self._segment(here[0], there[0], length, v0, cap, v1,
                                        yaws[index], yaws[index + 1], mover))
        if end_yaw is not None and abs(yaws[-1] - end_yaw) >= self.c.end_turn:
            pieces.append(self.turn(points[-1], yaws[-1], end_yaw, mover.turn_in_place))
        return pieces

    def _start(self, points, yaw, speed, mover):
        """The first way point ``(position, yaw, speed, on an arc)``; an actor
        that may not turn at full movement first turns on a short ramp."""
        first, second = points[0], points[1]
        heading = _heading(first, second)
        angle = abs(self.short_angle(yaw - heading))
        planar = math.hypot(second[0] - first[0], second[2] - first[2])
        if (angle <= self.c.start_turn_angle or planar <= 0.0
                or mover.turn_movement >= self.c.full_movement):
            return [], [(first, yaw, speed, False)]
        share = max(self.c.movement_floor, mover.turn_movement * self.c.movement_percent)
        seconds = angle / mover.turn_speed
        rate = mover.deceleration if speed > mover.speed else mover.acceleration
        ramp = min((mover.speed - speed) / rate, seconds)
        reach = min(share * ((seconds - ramp) * mover.speed
                             + rate * self.c.half * ramp * ramp + ramp * speed), planar)
        mean = reach / seconds
        low = min(speed, mean)
        high = mean + mean - low
        turned = _between(first, second, reach / planar)
        return ([self._ramp(first, turned, low, high, yaw, heading)],
                [(turned, heading, high, False)])

    def _push(self, way, point, yaw, speed, on_arc, mover):
        """0x141c1aed0: on a long leg the turn ends before the leg does."""
        last, last_yaw, last_speed, last_arc = way[-1]
        angle = abs(self.short_angle(yaw - last_yaw))
        mean = (last_speed + speed + mover.speed) / self.c.push_mean
        seconds = math.dist(last, point) / mean
        if seconds > self.c.push_seconds and angle > self.c.push_angle:
            share = angle / mover.turn_speed / seconds
            if share < self.c.push_share:
                way.append((_between(last, point, share), yaw, mover.speed, last_arc))
        way.append((point, yaw, speed, on_arc))

    def _corners(self, way, points, mover):
        """Way points after the first: corners become the chords of an arc."""
        c = self.c
        for index in range(1, len(points)):
            before, corner = way[-1][0], points[index]
            back = [a - b for a, b in zip(before, corner)]
            leg = math.hypot(back[0], back[2])
            if leg < c.corner_leg:
                continue
            heading = self._wrap(_heading(before, corner))
            if index == len(points) - 1:
                self._push(way, corner, heading, mover.speed, False, mover)
                continue
            ahead = [a - b for a, b in zip(points[index + 1], corner)]
            onward = math.hypot(ahead[0], ahead[2])
            if onward < c.corner_leg:
                continue
            u1 = [value / leg for value in back]
            u2 = [value / onward for value in ahead]
            dot = u1[0] * u2[0] + u1[2] * u2[2]
            if dot > c.fold_dot:
                # The legs fold back on themselves: no arc.
                self._push(way, corner, heading, mover.speed, False, mover)
            elif dot < c.straight_dot:
                # Nearly straight on: a needless point of short legs is dropped.
                if (dot + u1[1] * u2[1] >= c.straight_dot
                        or max(leg, onward * c.half) >= c.straight_leg):
                    self._push(way, corner, heading, mover.speed, False, mover)
            else:
                self._arc(way, corner, u1, u2, dot,
                          min(mover.turn_radius, leg, onward * c.half), mover)

    def _arc(self, way, corner, u1, u2, dot, cut, mover):
        c = self.c
        first = (corner[0] + u1[0] * cut, corner[2] + u1[2] * cut)
        second = (corner[0] + u2[0] * cut, corner[2] + u2[2] * cut)
        centre = self._arc_centre(corner, first, second, u1, u2)
        radius = math.dist(first, centre)
        start = math.atan2(first[1] - centre[1], first[0] - centre[0])
        angle = self.short_angle(math.atan2(second[1] - centre[1], second[0] - centre[0]) - start)
        slowdown = mover.turn_slowdown
        corner_speed = mover.speed * max(
            c.corner_floor, min(cut / mover.turn_radius, 1.0)
            * (1.0 - math.sqrt(max(0.0, (1.0 + dot) * c.half))) * slowdown + 1.0 - slowdown)
        # Constructor 0x141bddc40: no faster than the actor can turn.
        seconds = max(abs(angle) / mover.turn_speed, abs(angle) * radius / corner_speed)
        if seconds <= 0.0:
            return
        ms, speed = self._ms(seconds), abs(angle) * radius / seconds
        count = min(max(ms // mover.arc_step, c.arc_samples_min), c.arc_samples_max)
        side = math.copysign(c.quarter_turn, angle)
        for index in range(count):
            turned = start + angle * (int(index / (count - 1) * ms) / ms)
            point = (centre[0] + radius * math.cos(turned), corner[1],
                     centre[1] + radius * math.sin(turned))
            last = way[-1][0]
            if max(abs(point[0] - last[0]), abs(point[2] - last[2])) >= c.end_turn:
                self._push(way, point, self._wrap(turned + side), speed, True, mover)
        way[-1] = way[-1][:3] + (False,)

    def _arc_centre(self, corner, first, second, u1, u2):
        """Where the normals of both legs meet (0x141fb49d0), as (x, z)."""
        cross = u1[0] * u2[2] - u1[2] * u2[0]
        if cross:
            # first + s*(-u1z, u1x) = second + t*(u2z, -u2x); both reach equally far.
            dx, dz = second[0] - first[0], second[1] - first[1]
            reach = (dx * u2[0] + dz * u2[2]) / cross
            return (first[0] - u1[2] * reach, first[1] + u1[0] * reach)
        return (corner[0] * 2.0 - (first[0] + second[0]) * self.c.half,
                corner[2] * 2.0 - (first[1] + second[1]) * self.c.half)

    def _speeds(self, speeds, lengths, end_speed, mover):
        """The speed at each way point after both passes (0x141c18349)."""
        c, top = self.c, mover.speed
        speeds[-1] = end_speed
        last = len(lengths) - 1
        for index, length in enumerate(lengths):
            if speeds[0] <= top < speeds[index]:
                speeds[index] = top
            now, then = speeds[index], speeds[index + 1]
            if then > now:
                reach = min(math.sqrt(max(0.0, now * now + 2.0 * mover.acceleration * length)),
                            top)
                if then > reach:
                    if index != last or self.LAST_REACH:
                        speeds[index + 1] = reach
                    elif index:
                        speeds[index] = then * c.blend_next + now * c.blend_own
            elif then < now:
                self._brake(speeds, lengths, index, mover)
        return speeds

    def _brake(self, speeds, lengths, index, mover):
        """Lower the speeds before a slower point until the braking fits."""
        while index >= 0 and speeds[index + 1] < speeds[index]:
            now, then = speeds[index], speeds[index + 1]
            reach = min(math.sqrt(max(0.0, then * then - 2.0 * mover.deceleration
                                      * lengths[index])), mover.speed)
            if now <= reach:
                return
            if index == 0:
                if len(lengths) > 1:
                    speeds[1] = then * self.c.blend_own + now * self.c.blend_first
                return
            speeds[index] = reach
            index -= 1

    def _smoothed(self, yaws, lengths, mover):
        """Turns spread over close way points, window by window in place."""
        for index in range(len(yaws) - 3):
            first, second, third = lengths[index:index + 3]
            total = first + second + third
            if total < self.c.smooth_floor:
                yaws[index + 1] = yaws[index + 2] = yaws[index]
            elif total < mover.speed * self.c.smooth_seconds:
                angle = self.short_angle(yaws[index + 3] - yaws[index])
                yaws[index + 1] = self._wrap(yaws[index] + first * angle / total)
                yaws[index + 2] = self._wrap(yaws[index] + (first + second) * angle / total)
        return yaws

    def _segment(self, start, end, length, v0, cap, v1, yaw, target, mover):
        """0x141c1a1d0: speeding up, cruising and braking between two points."""
        c, up, down = self.c, mover.acceleration, mover.deceleration
        turn = self.short_angle(target - yaw)
        same = c.end_turn

        def ramp_length(low, high, rate):
            return (high - low) / rate * (low + high) * c.half

        def reached(rate):
            return min(math.sqrt(max(0.0, 2.0 * rate * length + v0 * v0)), cap)

        def split(*marks):
            """Ramps and cruises between ``(distance, speed)`` marks."""
            marks = [(0.0, v0), *marks, (length, v1)]
            made = []
            for (at, low), (to, high) in zip(marks, marks[1:]):
                a, b = at / length, to / length
                here = start if not at else _between(start, end, a)
                there = end if to == length else _between(start, end, b)
                piece = self._move if low == high else None
                angles = (yaw + turn * a, yaw + turn * b)
                made.append(piece(here, there, low, *angles) if piece
                            else self._ramp(here, there, low, high, *angles))
            return made

        speeding = ramp_length(v0, cap, up)
        if v1 == cap:
            if abs(v0 - cap) < same:
                return [self._ramp(start, end, v0, v1, yaw, target)]
            if length <= speeding:
                return [self._ramp(start, end, v0, reached(up), yaw, target)]
            return split((speeding, cap))
        braking = ramp_length(cap, v1, down)
        if length > speeding + braking:
            return split((speeding, cap), (length - braking, cap))
        if abs(v1 - v0) >= same:
            rate = up if v1 > v0 else down
            need = ramp_length(v0, v1, rate)
            if need > length or abs(need - length) < c.ramp_slack:
                final = (min(reached(up), v1) if v1 > v0 else max(v1, reached(down)))
                return [self._ramp(start, end, v0, final, yaw, target)]
        square = (v0 * v0 * down - v1 * v1 * up + 2.0 * up * down * length) / (down - up)
        peak = math.sqrt(square) if square >= 0.0 else max(v0, v1)
        return split((min(max(ramp_length(v0, peak, up), 0.0), length), peak))


def sample(pieces, ms):
    """``(position, yaw)`` *ms* into *pieces*; the end is held."""
    for piece in pieces:
        if ms <= piece.ms:
            return piece.at(ms)
        ms -= piece.ms
    return pieces[-1].at(pieces[-1].ms)


def _merge(points, distance):
    """Way points without close pairs: the earlier point of a pair goes."""
    kept = []
    for point in points:
        while kept and math.dist(kept[-1], point) < distance:
            kept.pop()
        kept.append(point)
    return kept


def _heading(start, end):
    return math.atan2(end[2] - start[2], end[0] - start[0])


def _between(start, end, share):
    return tuple(a + (b - a) * share for a, b in zip(start, end))
