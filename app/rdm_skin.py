"""Skinning for RDM meshes and playback of RDM animation clips.

``rdm4 -s`` exports an RDM mesh as a glTF with a skin: joint nodes named after
the RDM joints, parent-relative rest transforms, inverse bind matrices, and
``JOINTS_0``/``WEIGHTS_0`` vertex attributes.  ``rdm_animation.parse_animation``
reads the matching clip: one track per joint name with parent-relative
rotation/translation keys.

This module joins the two the way the engine does (see ``anno-editor``:
``formats/src/rdm.rs`` ``Skeleton::to_model``/``skinning_matrices`` and
``Animation::sample``): sample each track at time *t*, compose the joints down
the hierarchy, multiply by the inverse bind matrix, and hand the resulting
matrices to the renderer, which skins the vertices on the GPU.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import state_clock
import unit_scale

IDENTITY = [1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0]


def mat_mul(a, b):
    """Column-major 4x4 product a·b.

    Unrolled: the per-frame bone pose calls this twice per joint, and the
    ``sum()`` generator form cost 83% of a 19-resident package's 24 ms frame
    (docs/shared/engine/game-data-scan.md, animation frame cost). ``sum()`` rounds with
    compensation on Python 3.12+, so values may differ by about 1e-16; 6 of
    13,216 uploaded float32 values moved by one float32 step.
    """
    a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15 = a
    b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15 = b
    return [
        a0 * b0 + a4 * b1 + a8 * b2 + a12 * b3,
        a1 * b0 + a5 * b1 + a9 * b2 + a13 * b3,
        a2 * b0 + a6 * b1 + a10 * b2 + a14 * b3,
        a3 * b0 + a7 * b1 + a11 * b2 + a15 * b3,
        a0 * b4 + a4 * b5 + a8 * b6 + a12 * b7,
        a1 * b4 + a5 * b5 + a9 * b6 + a13 * b7,
        a2 * b4 + a6 * b5 + a10 * b6 + a14 * b7,
        a3 * b4 + a7 * b5 + a11 * b6 + a15 * b7,
        a0 * b8 + a4 * b9 + a8 * b10 + a12 * b11,
        a1 * b8 + a5 * b9 + a9 * b10 + a13 * b11,
        a2 * b8 + a6 * b9 + a10 * b10 + a14 * b11,
        a3 * b8 + a7 * b9 + a11 * b10 + a15 * b11,
        a0 * b12 + a4 * b13 + a8 * b14 + a12 * b15,
        a1 * b12 + a5 * b13 + a9 * b14 + a13 * b15,
        a2 * b12 + a6 * b13 + a10 * b14 + a14 * b15,
        a3 * b12 + a7 * b13 + a11 * b14 + a15 * b15,
    ]


def mat_translation(x, y, z):
    return [1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            x, y, z, 1.0]


def quat_to_matrix(q):
    """Column-major rotation matrix from an (x, y, z, w) quaternion."""
    x, y, z, w = q
    length = math.sqrt(x * x + y * y + z * z + w * w)
    if length <= 1e-8:
        return list(IDENTITY)
    x, y, z, w = x / length, y / length, z / length, w / length
    xx, yy, zz = x * x, y * y, z * z
    xy, xz, yz = x * y, x * z, y * z
    wx, wy, wz = w * x, w * y, w * z
    return [
        1 - 2 * (yy + zz), 2 * (xy + wz), 2 * (xz - wy), 0.0,
        2 * (xy - wz), 1 - 2 * (xx + zz), 2 * (yz + wx), 0.0,
        2 * (xz + wy), 2 * (yz - wx), 1 - 2 * (xx + yy), 0.0,
        0.0, 0.0, 0.0, 1.0,
    ]


def trs_matrix(translation=None, rotation=None, scale=None):
    """Column-major T·R·S, glTF node order.

    R·S scales R's columns (column c by scale[c]); scaling its rows gave
    S·R, which differs from T·R·S whenever a rotated node scales unevenly.
    """
    matrix = quat_to_matrix(rotation) if rotation else list(IDENTITY)
    if scale:
        for column, factor in enumerate(scale[:3]):
            for row in range(3):
                matrix[column * 4 + row] *= factor
    if translation:
        matrix[12], matrix[13], matrix[14] = translation
    return matrix


def invert_linear(matrix):
    """Inverse of a rigid transform (rotation + translation), column-major."""
    rot = [matrix[0], matrix[1], matrix[2],
           matrix[4], matrix[5], matrix[6],
           matrix[8], matrix[9], matrix[10]]
    inv = [rot[0], rot[3], rot[6],
           rot[1], rot[4], rot[7],
           rot[2], rot[5], rot[8]]
    tx = matrix[12] - 0.0
    ty = matrix[13] - 0.0
    tz = matrix[14] - 0.0
    return [
        inv[0], inv[1], inv[2], 0.0,
        inv[3], inv[4], inv[5], 0.0,
        inv[6], inv[7], inv[8], 0.0,
        -(inv[0] * tx + inv[3] * ty + inv[6] * tz),
        -(inv[1] * tx + inv[4] * ty + inv[7] * tz),
        -(inv[2] * tx + inv[5] * ty + inv[8] * tz),
        1.0,
    ]


def mat_inverse(m):
    """General inverse of a column-major 4x4 (affine, may carry scale)."""
    a = [[m[c * 4 + r] for c in range(4)] for r in range(4)]
    inv = [[1.0 if r == c else 0.0 for c in range(4)] for r in range(4)]
    for col in range(4):
        pivot = max(range(col, 4), key=lambda r: abs(a[r][col]))
        if abs(a[pivot][col]) < 1e-12:
            return list(IDENTITY)
        a[col], a[pivot] = a[pivot], a[col]
        inv[col], inv[pivot] = inv[pivot], inv[col]
        f = a[col][col]
        a[col] = [v / f for v in a[col]]
        inv[col] = [v / f for v in inv[col]]
        for r in range(4):
            if r != col and a[r][col] != 0.0:
                g = a[r][col]
                a[r] = [x - g * y for x, y in zip(a[r], a[col])]
                inv[r] = [x - g * y for x, y in zip(inv[r], inv[col])]
    return [inv[r][c] for c in range(4) for r in range(4)]


def rigid_part(matrix):
    """Rotation and translation of *matrix* with its scale taken out."""
    out = list(matrix)
    for column in range(3):
        length = math.sqrt(sum(out[column * 4 + k] ** 2 for k in range(3)))
        if length > 1e-12:
            for k in range(3):
                out[column * 4 + k] /= length
    return out


# -- ANIMATION_TRANSFORM: a part's own motion --------------------------------
# anno-editor formats/src/model.rs ``Motion::at``/``period`` (the game's
# motion step): a turn about the axis Rotation composes to, at RotationSpeed,
# or a swing of +-Oscillation/2 degrees about it, plus a bobbing offset.

def _axis(index, angle):
    q = [0.0, 0.0, 0.0, math.cos(angle / 2.0)]
    q[index] = math.sin(angle / 2.0)
    return q


def _quat_mul(a, b):
    return [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]


def _quat_rotate(q, v):
    u = q[:3]

    def cross(a, b):
        return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0]]
    t = [2.0 * c for c in cross(u, v)]
    c = cross(u, t)
    return [v[k] + q[3] * t[k] + c[k] for k in range(3)]


def _turn(rotation, constants=None):
    """Engine ANIMATION_TRANSFORM q0/angle0/axis (sub_141c8c220 / 1423184a0).

    Half-angles of Rotation.y/.x/.z with the engine's sign pattern form q0,
    normalised (zero length -> zero quaternion); angle0 = fmod(acos(qw) *
    AcosScale, 2pi) with AcosScale = -2.0 in both executables (Anno 1800
    0x14550e200, Anno 117 0x14632491c), folded into (-pi, pi].  Returns
    (unit axis, angle0) or None.
    """
    if constants is None:
        constants = _motion_constants()
    if constants is None:
        return None
    x, y, z = rotation
    half = constants["half"]
    sy, cy = math.sin(y * half), math.cos(y * half)
    sx, cx = math.sin(x * half), math.cos(x * half)
    sz, cz = math.sin(z * half), math.cos(z * half)
    qx = (cx * sy * sz) - (sx * cy * cz)
    qy = (-sy * cx * cz) - (sx * cy * sz)
    qz = (-cy * cx * sz) - (sx * sy * cz)
    qw = (cx * cy * cz) - (sx * sy * sz)
    length = math.sqrt(qx * qx + qy * qy + qz * qz + qw * qw)
    if length > 0.0:
        inv = 1.0 / length
        qx, qy, qz, qw = qx * inv, qy * inv, qz * inv, qw * inv
    else:
        qx = qy = qz = qw = 0.0
    tau = constants["two_pi"]
    angle = math.fmod(
        math.acos(max(-1.0, min(1.0, qw))) * constants["acos_scale"], tau)
    if angle < 0.0:
        angle += tau
        if angle == tau:
            angle = 0.0
    if angle > constants["pi"]:
        angle -= tau
    axis_length = math.sqrt(qx * qx + qy * qy + qz * qz)
    if axis_length <= 0.0:
        return None
    return [qx / axis_length, qy / axis_length, qz / axis_length], angle


_MOTION_LOGGED = set()


def _motion_log(message, **fields):
    """Log *message* once: a pose asks again every frame, and each warning
    is written to disk at once."""
    key = (message, *sorted(fields.items()))
    if key in _MOTION_LOGGED:
        return
    _MOTION_LOGGED.add(key)
    try:
        import debug_tools
        debug_tools.log("anim.motion", message, level="WARN",
                        code="NF-MOTION-CONSTANT", **fields)
    except Exception:  # noqa: BLE001 - diagnostics must never break posing
        pass


# Engine float constants of the ANIMATION_TRANSFORM runtime (Anno 1800):
# alignment sub_141c8ce80, rotation sub_141c8c220, spring sub_141c8c6d0.
_MOTION_CONSTANT_ADDRESSES = {
    "1800": {
        "half": (0x14550d700, "AnimHalf"),
        "one": (0x14550d868, "AnimOne"),
        "neg_one": (0x14550e1b0, "AnimNegOne"),
        "two_pi": (0x14550dc44, "AnimTwoPi"),
        "pi": (0x14550db50, "AnimPi"),
        "deg2rad": (0x14550d4dc, "AnimDegToRad"),
        "hour_deg": (0x14550dd38, "AnimHourDegrees"),
        "minute_deg": (0x14550dc2c, "AnimMinuteDegrees"),
        "align_threshold": (0x14550d6c4, "AnimAlignThreshold"),
        "neg_align_threshold": (0x14550e128, "AnimAlignNegThreshold"),
        "half_pi": (0x14550d938, "AnimHalfPi"),
        "neg_half_pi": (0x14550e1e4, "AnimNegHalfPi"),
        "dot_identity": (0x14550d864, "AnimDotIdentity"),
        "dot_opposite": (0x14550e1ac, "AnimDotOpposite"),
        "ms_per_second": (0x14550df10, "AnimMsPerSecond"),
        "acos_scale": (0x14550e200, "AnimAcosScale"),
        "oscillation_scale": (0x14550d4ac, "AnimOscillationScale"),
        "two": (0x14550da48, "AnimTwo"),
    },
    # Installed Anno 117 build (390,386,168 B): alignment 0x142318f60,
    # position offset 0x1423180d0, rotation 0x1423184a0, spring 0x1423188f0.
    "117": {
        "half": (0x146323af0, "AnimHalf"),
        "one": (0x146323cb0, "AnimOne"),
        "neg_one": (0x14632489c, "AnimNegOne"),
        "two_pi": (0x1463242b8, "AnimTwoPi"),
        "pi": (0x146324188, "AnimPi"),
        "deg2rad": (0x146323838, "AnimDegToRad"),
        "hour_deg": (0x1463243f0, "AnimHourDegrees"),
        "minute_deg": (0x146324298, "AnimMinuteDegrees"),
        "align_threshold": (0x146323ab4, "AnimAlignThreshold"),
        "neg_align_threshold": (0x146324828, "AnimAlignNegThreshold"),
        "half_pi": (0x146323e10, "AnimHalfPi"),
        "neg_half_pi": (0x1463248d8, "AnimNegHalfPi"),
        "dot_identity": (0x146323cac, "AnimDotIdentity"),
        "dot_opposite": (0x146324898, "AnimDotOpposite"),
        "near_zero": (0x146323764, "AnimNearZero"),
        "acos_scale": (0x14632491c, "AnimAcosScale"),
        "oscillation_scale": (0x146323804, "AnimOscillationScale"),
        "two": (0x146324018, "AnimTwo"),
    },
}
_MOTION_CONSTANT_CACHE = {}


def _motion_constants():
    """Engine constants read from the installed game's executable."""
    try:
        import shader_sources
        game = shader_sources.current_game() or "1800"
    except Exception:  # noqa: BLE001 - optional in standalone tests
        game = "1800"
    if game in _MOTION_CONSTANT_CACHE:
        return _MOTION_CONSTANT_CACHE[game]
    table = _MOTION_CONSTANT_ADDRESSES.get(game)
    if not table:
        _motion_log(f"ANIMATION_TRANSFORM constants for game {game} not decoded; "
                    "alignment/spring disabled", game=game)
        _MOTION_CONSTANT_CACHE[game] = None
        return None
    try:
        import engine_runtime
        reader = engine_runtime.open_reader(
            game, engine_runtime.installed_root(game))
    except Exception as exc:  # noqa: BLE001
        _motion_log(f"ANIMATION_TRANSFORM constant reader unavailable: {exc}",
                    game=game)
        _MOTION_CONSTANT_CACHE[game] = None
        return None
    values = {}
    for name, (address, label) in table.items():
        value = reader.float(address, label)
        if value is None:
            _motion_log(f"ANIMATION_TRANSFORM constant {label} not readable",
                        game=game, address=hex(address))
            _MOTION_CONSTANT_CACHE[game] = None
            return None
        values[name] = value
    values["game"] = game
    _MOTION_CONSTANT_CACHE[game] = values
    return values


def _quat_norm(q):
    length = math.sqrt(sum(float(value) * float(value) for value in q[:4]))
    if length <= 0.0:
        return [0.0, 0.0, 0.0, 1.0]
    return [float(value) / length for value in q[:4]]


def _quat_conj(q):
    return [-q[0], -q[1], -q[2], q[3]]


def _rotate_vec(q, v):
    q = _quat_norm(q)
    r = _quat_mul(_quat_mul(q, [v[0], v[1], v[2], 0.0]), _quat_conj(q))
    return [r[0], r[1], r[2]]


def _matrix_quat(matrix):
    """Rotation quaternion of a column-major 4x4 with scale removed."""
    columns = []
    for column in range(3):
        vector = [matrix[column * 4 + row] for row in range(3)]
        length = math.sqrt(sum(value * value for value in vector))
        if length <= 1e-12:
            return [0.0, 0.0, 0.0, 1.0]
        columns.append([value / length for value in vector])
    m00, m10, m20 = columns[0]
    m01, m11, m21 = columns[1]
    m02, m12, m22 = columns[2]
    trace = m00 + m11 + m22
    if trace > 0.0:
        s = math.sqrt(trace + 1.0) * 2.0
        q = [(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s]
    elif m00 > m11 and m00 > m22:
        s = math.sqrt(max(0.0, 1.0 + m00 - m11 - m22)) * 2.0
        q = [0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s]
    elif m11 > m22:
        s = math.sqrt(max(0.0, 1.0 + m11 - m00 - m22)) * 2.0
        q = [(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s]
    else:
        s = math.sqrt(max(0.0, 1.0 + m22 - m00 - m11)) * 2.0
        q = [(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s]
    return _quat_norm(q)


def _fmod_wrap(value, period):
    result = math.fmod(value, period)
    if result < 0.0:
        result += period
        if result == period:
            result = 0.0
    return result


def _motion_offset(motion, t):
    offset = [0.0, 0.0, 0.0]
    base = motion.get("offset", (0.0, 0.0, 0.0))
    if any(base):
        phase = math.fmod(t * float(motion.get("offset_speed", 0.0)), 2.0 * math.pi)
        s, c = math.sin(phase), math.cos(phase)
        offset = [base[0] * s, base[1] * c, -base[2] * s]
        if motion.get("offset_turns"):
            e = _quat_mul(_axis(1, -phase), _quat_mul(_axis(0, -phase), _axis(2, -phase)))
            offset = _quat_rotate(e, offset)
    return offset


def _rotation_step_quat(motion, t):
    rotation = [0.0, 0.0, 0.0, 1.0]
    if any(motion.get("rotation", (0, 0, 0))):
        constants = _motion_constants()
        if constants is None:
            return rotation
        turn = _turn(motion["rotation"], constants)
        if turn is not None:
            n, phi = turn
            phase = math.fmod(
                t * phi * float(motion.get("rotation_speed", 0.0)),
                constants["two_pi"])
            oscillation = float(motion.get("oscillation", 0.0))
            if oscillation != 0.0:
                # Engine 0x141c8c4b0 (in sub_141c8c220) / 142318750: OscillationScale is
                # pi/360 (Anno 1800 0x14550d4ac, Anno 117 0x146323804), not
                # pi/180; the quaternion half-angle follows.
                a = (math.sin(phase) * oscillation
                     * constants["oscillation_scale"])
            else:
                a = phase
            if a != 0.0:
                half = constants["half"]
                s, c = math.sin(-a * half), math.cos(a * half)
                rotation = [n[0] * s, n[1] * s, n[2] * s, c]
    return rotation


def _align_quaternion_from_plus_x(wind_x, wind_z, constants):
    """Shortest-arc quaternion mapping (1,0,0) to the wind XZ vector."""
    bx, bz = float(wind_x), float(wind_z)
    length = math.hypot(bx, bz)
    if length <= 0.0:
        return [0.0, 0.0, 0.0, 1.0]
    bx, bz = bx / length, bz / length
    dot = bx
    if dot > constants["dot_identity"]:
        return [0.0, 0.0, 0.0, 1.0]
    if dot < constants["dot_opposite"]:
        # Engine 0x142278234 (117) / 0x141fb05df (1800) picks axis
        # (0, B.x, -B.y) for B=(1,0,0), i.e. 180 degrees about +Y, not +Z.
        return [0.0, 1.0, 0.0, 0.0]
    # cross((1,0,0), (bx,0,bz)) = (0, -bz, 0)
    q = [0.0, -bz, 0.0, 1.0 + dot]
    return _quat_norm(q)


def _align_rotation(motion, q_target, context, constants):
    """Engine sub_141c8ce80 alignment step on the target rotation quaternion."""
    mode = int(motion.get("alignment") or 0)
    if mode == 0:
        return q_target
    context = context or {}
    if constants is None:
        return q_target
    if mode == 1:
        light = context.get("light_dir")
        if light is None or len(light) < 3:
            _motion_log("alignment mode 1 needs the engine light direction "
                        "(light singleton +0x18/+0x20); alignment skipped",
                        mode=mode)
            return q_target
        lx, lz = float(light[0]), float(light[2])
        theta = math.atan2(-lz, -lx)
        half = constants["half"]
        q_align = [0.0, -math.sin(theta * half), 0.0,
                   math.cos(theta * half)]
        return _common_alignment(q_target, q_align, constants)
    if mode == 2:
        wind = context.get("wind_dir")
        if wind is None or len(wind) < 2:
            _motion_log("alignment mode 2 needs the weather wind direction "
                        "(weather +0x2c/+0x30); alignment skipped", mode=mode)
            return q_target
        q_align = _align_quaternion_from_plus_x(wind[0], wind[1], constants)
        return _common_alignment(q_target, q_align, constants)
    if mode == 3:
        camera = context.get("camera_quat")
        if camera is None or len(camera) < 4:
            _motion_log("alignment mode 3 needs the camera orientation matrix "
                        "([0x1462bc808]+0x198 / 117 0x1472e7218+0x110); "
                        "alignment skipped", mode=mode)
            return q_target
        # Mode 3 resets the target rotation to identity (0x145e64e78) before
        # the common step, so the result is the camera quaternion itself.
        return _quat_norm(camera)
    game = str(constants.get("game") or "1800")
    if game == "117" and mode == 4:
        # Anno 117 alignment branch 4: camera quaternion projected through the
        # common P tail (X/Z reconstruction) with the target reset to identity.
        camera = context.get("camera_quat")
        if camera is None or len(camera) < 4:
            _motion_log("alignment mode 4 needs the camera orientation matrix "
                        "([0x1472e7218]+0x110); alignment skipped", mode=mode)
            return q_target
        return _common_alignment(camera, [0.0, 0.0, 0.0, 1.0], constants)
    # Anno 1800 clock modes are 4/5/6; Anno 117 has an extra camera mode 4, so
    # its local-time clock modes are 5/6/7 (1423196da / 14231981e / 14231992f).
    clock_modes = (5, 6, 7) if game == "117" else (4, 5, 6)
    if mode in clock_modes:
        clock = context.get("wall_clock")
        if clock is None:
            import time as _time
            local = _time.localtime()
            hour, minute, second = local.tm_hour, local.tm_min, local.tm_sec
        else:
            hour, minute, second = clock[0], clock[1], clock[2]
        which = clock_modes.index(mode)
        if which == 0:
            if hour > 12:
                hour -= 12
            angle = (hour * constants["hour_deg"]
                     + minute * constants["half"]) * constants["deg2rad"]
        elif which == 1:
            angle = minute * constants["minute_deg"] * constants["deg2rad"]
        else:
            angle = second * constants["minute_deg"] * constants["deg2rad"]
        half = constants["half"]
        # Emulator result: q_target * (0,0,-sin(angle/2),cos(angle/2)).
        rz = [0.0, 0.0, -math.sin(angle * half), math.cos(angle * half)]
        return _quat_norm(_quat_mul(q_target, rz))
    return q_target


def _common_alignment(q, q_align, constants):
    """Common tail 0x141c8d0a3: q_align * P(q) (P keeps X/Z, drops Y)."""
    x, y, z, w = [float(value) for value in q[:4]]
    norm2 = x * x + y * y + z * z + w * w
    if norm2 <= 0.0:
        return _quat_norm(q_align)
    t = x * y + z * w
    threshold = constants["align_threshold"] * norm2
    neg_threshold = constants["neg_align_threshold"] * norm2
    if t > threshold:
        a2 = constants["neg_half_pi"]
        a1 = 0.0
    elif t < neg_threshold:
        a2 = constants["half_pi"]
        a1 = 0.0
    else:
        two = constants["two"]
        ratio = max(-1.0, min(1.0, two * t / norm2))
        a2 = -math.asin(ratio)
        a1 = -math.atan2(two * (w * x - y * z),
                         w * w + y * y - x * x - z * z)
    two_pi = constants["two_pi"]
    a1 = _fmod_wrap(a1, two_pi)
    a2 = _fmod_wrap(a2, two_pi)
    half = constants["half"]
    s1, c1 = math.sin(a1 * half), math.cos(a1 * half)
    s2, c2 = math.sin(a2 * half), math.cos(a2 * half)
    p = [-s1 * c2, s1 * s2, -c1 * s2, c1 * c2]
    return _quat_norm(_quat_mul(q_align, p))


def _spring_step(motion, t, q_target, p_target, context, state, constants):
    """Engine sub_141c8c6d0 spring: terrain raycast height and phase twist.

    Returns ``(q_target, p_target, shift_world)``.  The raycast and persistent
    state (previous target position, phase) are supplied by the viewer; when
    absent the engine's null-world skip (0x141c8c903) leaves position/phase.
    """
    if not motion.get("spring_enabled"):
        return q_target, p_target, None
    shift = None
    phase = 0.0
    if state is not None:
        phase = float(state.get("phase") or 0.0)
    if constants is None:
        return q_target, p_target, None
    if p_target is not None and state is not None:
        p = [float(value) for value in p_target[:3]]
        q_unit = _quat_norm(q_target)
        down = _rotate_vec(q_unit, (0.0, -1.0, 0.0))
        spring_offset = motion.get("spring_offset")
        spring_min = motion.get("spring_min")
        spring_max = motion.get("spring_max")
        new_p = list(p)
        raycast = (context or {}).get("raycast")
        if (raycast is not None and spring_offset is not None
                and spring_min is not None and spring_max is not None):
            distance = raycast(p, down)
            if distance is not None:
                factor = min(spring_max, spring_offset - distance)
                factor = max(spring_min, factor)
                new_p = [p[i] - down[i] * factor for i in range(3)]
        last_t = state.get("last_t")
        if last_t is None or last_t != t:
            prev = state.get("prev_pos")
            if prev is not None and spring_offset not in (None, 0.0):
                delta = [new_p[i] - prev[i] for i in range(3)]
                forward = _rotate_vec(q_unit, (1.0, 0.0, 0.0))
                dot = sum(forward[i] * delta[i] for i in range(3))
                phase = _fmod_wrap(phase - dot / spring_offset,
                                   constants["two_pi"])
            state["phase"] = phase
            state["prev_pos"] = new_p
            state["last_t"] = t
        if new_p != p:
            shift = [new_p[i] - p[i] for i in range(3)]
        if phase != 0.0:
            half = constants["half"]
            rz = [0.0, 0.0, -math.sin(phase * half), math.cos(phase * half)]
            q_target = _quat_norm(_quat_mul(q_target, rz))
        return q_target, new_p, shift
    # No persistent state: the rotation twist still applies at phase 0 only.
    return q_target, p_target, shift


def _motion_step(motion, t, q_world=None, p_world=None, context=None, state=None):
    """Apply spring, alignment and rotation step like sub_141c8c110."""
    offset = _motion_offset(motion, t)
    q_target = _quat_norm(q_world) if q_world is not None else [0.0, 0.0, 0.0, 1.0]
    if motion.get("spring_enabled"):
        constants = _motion_constants()
        q_target, p_new, shift = _spring_step(
            motion, t, q_target, p_world, context, state, constants)
    else:
        p_new, shift = p_world, None
    alignment = int(motion.get("alignment") or 0)
    if alignment:
        constants = _motion_constants()
        q_target = _align_rotation(motion, q_target, context, constants)
    rotation = _rotation_step_quat(motion, t)
    if rotation != [0.0, 0.0, 0.0, 1.0]:
        q_target = _quat_norm(_quat_mul(q_target, rotation))
    return offset, q_target, shift


def motion_moves(motion):
    if not motion:
        return False
    return (any(motion.get("offset", (0, 0, 0)))
            or any(motion.get("rotation", (0, 0, 0)))
            or bool(motion.get("spring_enabled"))
            or bool(int(motion.get("alignment") or 0)))


def motion_at(motion, t, context=None, state=None):
    """``(offset, rotation quaternion)`` of a motion *t* seconds in.

    Rotation step transliterated from Anno1800.exe sub_141c8c220: phase =
    fmod(t * angle0 * RotationSpeed, 2pi), angle = phase or
    sin(phase) * Oscillation * pi/180, r = (axis * sin(-angle/2),
    cos(angle/2)).  Offset bob follows the anno-editor offset rule.  Alignment
    (sub_141c8ce80) and spring (sub_141c8c6d0) use *context* and *state*.
    """
    offset, rotation, _shift = _motion_step(
        motion, t, None, None, context=context, state=state)
    return offset, rotation


def motion_period(motion):
    """Seconds until a motion repeats, or None when it stands still."""
    tau = 2.0 * math.pi
    turn = None
    if any(motion.get("rotation", (0, 0, 0))) and motion.get("rotation_speed"):
        found = _turn(motion["rotation"])
        if found is not None:
            rate = abs(found[1] * float(motion["rotation_speed"]))
            turn = tau / rate if rate > 1e-6 else None
    speed = abs(float(motion.get("offset_speed", 0.0)))
    offset = tau / speed if any(motion.get("offset", (0, 0, 0))) and speed > 1e-6 else None
    if turn and offset:
        long, short = max(turn, offset), min(turn, offset)
        for k in range(1, 9):
            laps = k * long / short
            if abs(laps - round(laps)) < 0.01:
                return k * long
        return long
    return turn or offset


def switched(switch, seconds):
    """How the condition bits up at *seconds* turn an entry from where it was
    placed (package_glb.placement_switch), or None for not at all."""
    up = state_clock.state_at(switch["clock"], seconds) & switch["listens"]
    return next((turn for bits, turn in switch["cases"] if bits == up), None)


def _gated(link, seconds, state):
    """``(motion, moment)`` *link* is at: while its gate is shut it stays at the
    angle it had reached and leaves out spring and alignment
    (package_glb.motion_links)."""
    motion, gate = link["motion"], link.get("gate")
    if gate is None:
        return motion, seconds
    is_open = bool(state_clock.state_at(gate["clock"], seconds) & gate["need"])
    moment = seconds if is_open else 0.0
    if state is not None:
        last, reached = state.get("gate", (None, 0.0))
        if last is not None and seconds >= last:
            moment = reached + (seconds - last if is_open else 0.0)
        state["gate"] = (seconds, moment)
    return (motion if is_open else dict(motion, spring_enabled=False, alignment=0)), moment


def _still_frame(world, state):
    """``(rotation, inverse)`` of a link's still *world*, kept in its *state*."""
    kept = state.get("still") if state is not None else None
    if kept is None or kept[0] is not world:
        kept = world, _matrix_quat(world), mat_inverse(world)
        if state is not None:
            state["still"] = kept
    return kept[1:]


def motion_delta(chain, t, context=None, states=None, move=None):
    """World delta that moves a still placement *t* seconds into its motion.

    *chain* lists the moving links above and at a placement, outermost
    first, each ``{"world": still world of the link's own frame,
    "motion": {...}}``. A link
    moves as ``parent · shift(offset) · local · turn``; its delta in world
    is ``Wp·T·Wp⁻¹ · W·R·W⁻¹`` with ``Wp = W·local⁻¹``.  Alignment and spring
    act on the target world rotation/position like sub_141c8c110. A link
    with ``"switch"`` in place of a motion turns the part when the bits up
    change (switched), one with a ``"gate"`` moves only while its bits are up
    (_gated), and one with a ``"size"`` is drawn larger the farther the camera of
    *context* is from its object, which has been *move*d (_drawn_size). *states*
    keeps each link's runtime state across frames.
    """
    delta = list(IDENTITY)
    for index, link in enumerate(chain):
        world = link["world"]
        state = None
        if states is not None and index < len(states):
            state = states[index]
        if "size" in link:
            size = _drawn_size(link["size"], (context or {}).get("eye"), move, state)
            if size != 1.0:
                delta = mat_mul(delta, unit_scale.scaling(size, world[12:15]))
            continue
        q_world, from_world = _still_frame(world, state)
        if "switch" in link:
            turn = switched(link["switch"], t)
            if turn is not None:
                delta = mat_mul(delta, mat_mul(mat_mul(world, turn), from_world))
            continue
        motion, moment = _gated(link, t, state)
        p_world = [world[12], world[13], world[14]]
        offset, q_final, spring_shift = _motion_step(
            motion, moment, q_world, p_world, context=context, state=state)
        # Engine target transform is the node's world pose: 117's position
        # offset step (0x142318185..0x14231848f) adds PositionOffset directly
        # to the target position after spring/alignment, before rotation.
        if any(offset):
            shift = mat_translation(*offset)
        else:
            shift = list(IDENTITY)
        q_local = _quat_norm(_quat_mul(_quat_conj(q_world), q_final))
        turn = mat_mul(mat_mul(world, quat_to_matrix(q_local)), from_world)
        link_delta = mat_mul(shift, turn)
        if spring_shift is not None and any(spring_shift):
            link_delta = mat_mul(mat_translation(*spring_shift), link_delta)
        delta = mat_mul(delta, link_delta)
    return delta


class JointSeat(NamedTuple):
    """Where a light or effect hangs on a joint of a CompositeRig."""
    slot: int           # the joint's bone
    bind: list          # its world while the joint is at rest
    joint: list         # the joint's own world then
    skin: object = None
    part: int = 0

    def now(self, bones):
        """Its world under the pose *bones*, or at rest without that joint."""
        if not bones or not 0 <= self.slot < len(bones):
            return self.bind
        world = mat_mul(bones[self.slot], self.bind)
        size = self.skin.own_size(self.part) if self.skin is not None else 1.0
        if size in (0.0, 1.0):
            return world
        at = mat_mul(bones[self.slot], self.joint)[12:15]
        return mat_mul(unit_scale.scaling(1.0 / size, at), world)


def joint_seat(skin, part, joint, own):
    """The JointSeat of what stands at *own* seen from the joint number *joint*
    of the skeleton *part*."""
    at_rest = mat_inverse(skin.rigs[part].inverse_bind[joint])
    return JointSeat(skin.offsets[part] + joint, mat_mul(at_rest, own), at_rest,
                     skin if hasattr(skin, "own_size") else None, part)


def _drawn_size(record, eye, move, state):
    """How large the camera *eye* draws what a DISTANCESCALE step sizes, kept in
    its link's *state* for what hangs on it (CompositeRig._host_size)."""
    unit = state.get("unit") if state is not None else None
    if unit is None:
        unit = unit_scale.UnitScale(record)
    size = 1.0 if eye is None else unit.scale(eye, move)
    if state is not None:
        state.update(unit=unit, drawn=size)
    return size


def _node_local(node):
    if "matrix" in node:
        return [float(value) for value in node["matrix"]]
    return trs_matrix(node.get("translation"), node.get("rotation"), node.get("scale"))


def _frozen(matrices):
    return tuple(tuple(matrix) for matrix in matrices)


def _twin_groups(rigs):
    """Per rig the number of its skeleton when others share it, else None."""
    groups = {}
    keys = []
    for rig in rigs:
        key = rig.skeleton_key() if isinstance(rig, SkinRig) else None
        keys.append(key)
        if key is not None:
            groups.setdefault(key, []).append(key)
    number = {key: index for index, (key, members) in enumerate(groups.items())
              if len(members) > 1}
    return [number.get(key) for key in keys]


def parents_of(nodes):
    """``{child node index: parent node index}`` of a glTF node list."""
    return {child: index for index, node in enumerate(nodes)
            for child in node.get("children") or ()}


class Play(NamedTuple):
    """What one part shows at one moment (SkinRig.sample's arguments)."""
    clip: object
    moment: float       # seconds into the clip
    live: bool
    blend: list         # (clip, seconds, share) of clips fading out


class SkinRig:
    """Joint names, hierarchy, rest pose and inverse bind of one glTF skin."""

    __slots__ = ("names", "parents", "rest", "inverse_bind", "node_of_joint",
                 "root_prefix", "_bind_pose", "_roots", "_clip_tracks")

    def __init__(self, names, parents, rest, inverse_bind):
        self.names = names
        self.parents = parents
        self.rest = rest
        self.inverse_bind = inverse_bind
        self.node_of_joint = {}
        # World transform of the non-joint ancestors above each root joint
        # (the armature/mesh node rdm4 writes). glTF ignores a skinned mesh
        # node's own transform, so the skeleton's placement comes from here.
        self.root_prefix = {}
        # Matrices without a clip: every frame of a still part is the same.
        self._bind_pose = None
        self._roots = [self._root_of(slot) for slot in range(len(parents))]
        self._clip_tracks = (None, ())  # last clip sampled, its joint tracks

    def __len__(self):
        return len(self.names)

    @classmethod
    def from_gltf(cls, doc, accessor_values, parent_of_node=None):
        """Build from a parsed glTF document and its accessor reader.
        A caller with many skins passes the document's ``parents_of``."""
        skins = doc.get("skins") or []
        if not skins:
            return None
        skin = skins[0]
        joints = list(skin.get("joints") or [])
        if not joints:
            return None
        nodes = doc.get("nodes") or []
        if parent_of_node is None:
            parent_of_node = parents_of(nodes)
        names = []
        parents = []
        rest = []
        node_of_joint = {}
        joint_of_node = {node: slot for slot, node in enumerate(joints)}
        for slot, node_index in enumerate(joints):
            node = nodes[node_index] if 0 <= node_index < len(nodes) else {}
            names.append(str(node.get("name") or ""))
            node_of_joint[slot] = node_index
            parent_node = parent_of_node.get(node_index)
            parent_slot = joint_of_node.get(parent_node)
            parents.append(parent_slot if parent_slot is not None else -1)
            if "matrix" in node:
                rest.append([float(value) for value in node["matrix"]])
            else:
                rest.append(trs_matrix(
                    node.get("translation"), node.get("rotation"), node.get("scale")))
        root_prefix = {}
        for slot, node_index in enumerate(joints):
            if parents[slot] >= 0:
                continue
            prefix = list(IDENTITY)
            seen = {node_index}
            ancestor = parent_of_node.get(node_index)
            while (ancestor is not None and ancestor not in seen
                   and 0 <= ancestor < len(nodes)):
                seen.add(ancestor)
                prefix = mat_mul(_node_local(nodes[ancestor]), prefix)
                ancestor = parent_of_node.get(ancestor)
            if prefix != list(IDENTITY):
                root_prefix[slot] = prefix
        inverse = []
        accessor = skin.get("inverseBindMatrices")
        values = accessor_values(accessor) if accessor is not None else None
        if values is None:
            inverse = [list(IDENTITY) for _ in joints]
        else:
            for slot in range(len(joints)):
                chunk = values[slot * 16:(slot + 1) * 16]
                inverse.append([float(value) for value in chunk]
                               if len(chunk) == 16 else list(IDENTITY))
        rig = cls(names, parents, rest, inverse)
        rig.node_of_joint = node_of_joint
        rig.root_prefix = root_prefix
        return rig

    def slot_of_name(self):
        return {name.lower(): slot for slot, name in enumerate(self.names) if name}

    def sample(self, clip, seconds, prefixes=None, live=None, blend=None):
        """Skinning matrices for the clip at *seconds*.

        Tracks are matched to joints by name, byte for byte (1800
        ``0x1423a90e0`` / ``0x14004e920``). *live* picks the engine's pose
        path (``clip_pose.uses_live_pose`` of the model's CFG; None is the
        game's default), which decides a joint the clip does not name:

        - live (``0x14239a0af``): local identity, so it passes its parent's
          frame on to its children;
        - baked (``0x1423a9b71``, ``0x1423a9b83``, ``0x1423994a8``): the joint
          keeps its vertices at bind, and its children are posed as roots.

        A clip that names no joint is not played (``0x1423a8ac0`` builds no
        track) and, like no clip, leaves every joint at its rest transform.
        *prefixes* overrides the root placement (the edge-length diagnostic
        samples the original placed frame while the viewer moves actors).
        *blend* lists the ``(clip, seconds, share)`` of clips fading out.
        """
        tracks = self._joint_tracks(clip) if clip is not None else ()
        if not any(tracks):
            if prefixes is not None:
                return self._skin(self._world(self.rest, prefixes))
            if self._bind_pose is None:
                self._bind_pose = self._skin(self._world(self.rest, self.root_prefix))
            return list(self._bind_pose)
        local = self._local_pose(clip, seconds, tracks, blend)
        placement = self.root_prefix if prefixes is None else prefixes
        if live is None:
            import clip_pose
            live = clip_pose.uses_live_pose()
        if live:
            return self._skin(self._world(
                [IDENTITY if matrix is None else matrix for matrix in local], placement))
        return self._baked_skin(local, placement)

    def _local_pose(self, clip, seconds, tracks, blend):
        """Each joint's own transform, None for a joint without a track."""
        duration = float(getattr(clip, "duration", 0.0) or 0.0)
        if duration > 0.0:
            seconds = max(0.0, min(float(seconds), duration))
        local = []
        for track in tracks:
            if track is None:
                local.append(None)
                continue
            rotation, translation = clip.sample_track(track, seconds)
            local.append((translation, rotation))
        if blend:
            self._mix(local, blend)
        return [None if joint is None else trs_matrix(*joint) for joint in local]

    def _mix(self, local, others):
        """Blend other clips into the ``(translation, rotation)`` of each
        joint: a weighted, normalised sum. *others* are ``(clip, seconds,
        share)``; the rest of 1 is what *local* holds."""
        own = 1.0 - sum(share for _clip, _seconds, share in others)
        tables = [({track.name: track for track in reversed(clip.tracks)
                    if track.name and track.times},
                   clip, max(0.0, min(float(seconds), clip_duration(clip))), share)
                  for clip, seconds, share in others]
        for slot, joint in enumerate(local):
            if joint is None:
                continue
            translation, rotation = joint
            total = own
            moved = [value * own for value in translation]
            turned = [value * own for value in rotation]
            for tracks, clip, seconds, share in tables:
                track = tracks.get(self.names[slot])
                if track is None:
                    continue
                turn, move = clip.sample_track(track, seconds)
                sign = -1.0 if sum(a * b for a, b in zip(rotation, turn)) < 0.0 else 1.0
                moved = [a + b * share for a, b in zip(moved, move)]
                turned = [a + b * sign * share for a, b in zip(turned, turn)]
                total += share
            if total <= 0.0:
                continue
            length = math.sqrt(sum(value * value for value in turned)) or 1.0
            local[slot] = (tuple(value / total for value in moved),
                           tuple(value / length for value in turned))

    def skeleton_key(self):
        """Equal for rigs that a clip poses alike, wherever they stand."""
        return (tuple(self.names), tuple(self.parents), _frozen(self.rest),
                _frozen(self.inverse_bind))

    def placed(self, pose):
        """*pose*, sampled with no placement (``prefixes={}``), where this rig stands."""
        prefixes = [self.root_prefix.get(root) for root in self._roots]
        return [matrix if prefix is None else mat_mul(prefix, matrix)
                for prefix, matrix in zip(prefixes, pose)]

    def _joint_tracks(self, clip):
        """The clip track of each joint, or None where the clip has none.

        Several joints of one skeleton with one name: the first is driven, as
        in the engine's name map (``0x1423a90e0``). The parts of a mesh are
        separate skeletons there and separate trees here, so a name repeated
        across them drives each.
        """
        cached, out = self._clip_tracks
        if cached is clip:
            return out
        tracks = {}
        for track in clip.tracks:
            if track.name and track.times:
                tracks.setdefault(track.name, track)
        driven = set()
        out = []
        for slot, name in enumerate(self.names):
            key = (self._roots[slot], name)
            out.append(None if key in driven else tracks.get(name))
            driven.add(key)
        self._clip_tracks = (clip, out)
        return out

    def _skin(self, world):
        return [mat_mul(matrix, inverse)
                for matrix, inverse in zip(world, self.inverse_bind)]

    def _root_of(self, slot):
        seen = set()
        while 0 <= self.parents[slot] < len(self.parents) and slot not in seen:
            seen.add(slot)
            slot = self.parents[slot]
        return slot

    def _baked_skin(self, local, placement):
        """Skinning matrices of the engine's baked pose table (``0x1423a9730``).

        *local* holds None for a joint without a track. Joints are composed in
        index order with what their parent holds by then, as the engine does.
        """
        world = list(local)
        for slot, parent in enumerate(self.parents):
            if (parent >= 0 and world[slot] is not None
                    and world[parent] is not None):
                world[slot] = mat_mul(world[parent], world[slot])
        out = []
        for slot, matrix in enumerate(world):
            skin = (list(IDENTITY) if matrix is None
                    else mat_mul(matrix, self.inverse_bind[slot]))
            prefix = placement.get(self._roots[slot]) if placement else None
            out.append(skin if prefix is None else mat_mul(prefix, skin))
        return out

    def _world(self, local, placement):
        """Joint frames composed down the hierarchy, below the *placement* of
        each root joint."""
        world = [None] * len(local)

        def resolve(slot):
            # Iterative, memoized, parent-first: joints may be listed in any
            # order; cycles / bad parent indices fall back to root.
            chain = []
            seen = set()
            while world[slot] is None and slot not in seen:
                seen.add(slot)
                chain.append(slot)
                parent = self.parents[slot]
                if parent < 0 or parent >= len(local) or parent in seen:
                    break
                slot = parent
            for current in reversed(chain):
                parent = self.parents[current]
                if (0 <= parent < len(local) and world[parent] is not None
                        and parent != current):
                    world[current] = mat_mul(world[parent], local[current])
                else:
                    prefix = placement.get(current)
                    world[current] = (mat_mul(prefix, local[current])
                                      if prefix is not None else local[current])

        for slot in range(len(local)):
            if world[slot] is None:
                resolve(slot)
        return world

    @staticmethod
    def matrices_bytes(matrices):
        from array import array
        out = array("f")
        for matrix in matrices:
            out.extend(matrix)
        return out


def clip_duration(clip):
    """The shipped clip duration (metaAnim +0x08 ms as seconds) when present;
    the engine's ShippedModelAnimation clamps palette time to it.  A clip
    without the field falls back to its last key time."""
    duration = float(getattr(clip, "duration", 0.0) or 0.0)
    if duration > 0.0:
        return duration
    return max((track.duration() for track in getattr(clip, "tracks", ()) or ()),
               default=0.0)


def clip_time(local, duration, loops):
    """Seconds into an animation *local* seconds after its clip starts.

    It repeats while it has plays left (*loops*; 0 is forever), then holds
    its last frame: the engine's per-frame step (anno-editor ``clip_time``).
    """
    if duration <= 0.0:
        return 0.0
    if loops is None:
        return 0.0
    if loops == 0 or local / duration < loops:
        return local % duration
    return duration


def sequence_length(timing, clip=None):
    """Seconds of one pass of the sequence, on its own clock."""
    timing = timing or {}
    length = float(timing.get("length") or 0.0)
    if length > 0.0:
        return length
    clips = timing.get("clips") or []
    entry = clips[0] if clips else {}
    source = entry.get("clip", clip)
    return clip_duration(source) * float(entry.get("scale") or timing.get("scale") or 1.0)


def _endless(entry):
    """True for a clip a looped sequence starts once and never again: its
    StartTime and LoopCount are 0. Both games keep it through the sequence's
    wrap and past its EndTime (1800 0x141dbc16b-0x141dbc1b6, 117
    0x14a8c30fa-0x14a8c314e), so a 2.7 s clip in a 2.8 s sequence does not jump."""
    return (entry.get("timing") is None and entry.get("loops") is not None
            and int(entry["loops"]) == 0 and float(entry.get("start") or 0.0) == 0.0)


def play_at(clip, timing, seconds):
    """The ``Play`` of a part (``PackageAnimation.parts``) *seconds* into the
    package's clock."""
    timing = timing or {}
    blend = []
    if timing.get("starts"):
        import clip_crossfade
        (source, local, _share), *blend = clip_crossfade.layers(timing, max(seconds, 0.0))
    else:
        source, local = sequence_pose(clip, timing, seconds)
    live = timing.get("live_pose")
    if live is None:
        import clip_pose
        live = clip_pose.uses_live_pose()
    return Play(source, local, live, blend)


def sequence_pose(clip, timing, elapsed):
    """``(clip, seconds into it)`` a model shows *elapsed* wall seconds in.

    ``timing`` is ``AssetBrowser._cfg_default_animation``'s: the sequence
    clock runs at its ``speed`` and wraps at its ``length`` when looped, else
    holds its end. Of the clips the sequence plays on this model, the live one
    (``start <= t < end``; the clip that ends with the sequence stays live)
    plays ``(t - start) / scale`` seconds in, ``loops`` times. A clip that
    never ends (``_endless``) runs on through every wrap. A window with its
    own ``timing`` plays that sequence instead, from the window's start.
    """
    timing = timing or {}
    clips = timing.get("clips")
    if not clips:
        # A bare clip (an animation picked on its own): loop it.  Its Scale is
        # the ANIMATION reset default when the caller did not supply one.
        bare_scale = timing.get("scale")
        if bare_scale is None:
            try:
                import cfg_text
                bare_scale = cfg_text._animation_defaults().get("scale")
            except Exception:  # noqa: BLE001 - reported as NF above
                bare_scale = None
        clips = [{"clip": clip, "start": float(timing.get("start") or 0.0),
                  "end": float(timing.get("end") or 0.0),
                  "scale": bare_scale, "loops": 0}]
        timing = dict(timing, looped=timing.get("looped", True))
    # Engine clip_start 0x141dbc702 aborts a clip whose ANIMATION Scale is 0;
    # negative scales are valid times and clip_time wraps them.
    def playable(entry):
        scale = entry.get("scale")
        return scale is not None and float(scale) != 0.0
    playable_clips = [entry for entry in clips if playable(entry)]
    if not playable_clips:
        return clip, 0.0
    looped = bool(timing.get("looped", True))
    if timing.get("starts"):
        import clip_crossfade
        return clip_crossfade.layers(timing, max(elapsed, 0.0))[0][:2]
    speed = float(timing.get("speed") or 1.0)
    t = max(elapsed, 0.0) * (speed if speed > 0.0 else 1.0)
    length = sequence_length(timing, clip)
    if timing.get("alone"):
        entry = playable_clips[0]
        source = entry.get("clip", clip)
        local = t / float(entry.get("scale"))
        return source, clip_time(local, clip_duration(source), 0)
    unwrapped = t
    if length > 0.0:
        if looped:
            t %= length
        else:
            t = min(t, length)
    live = None
    for entry in sorted(playable_clips, key=lambda item: float(item.get("start") or 0.0)):
        start = float(entry.get("start") or 0.0)
        end = 0.0 if looped and _endless(entry) else float(entry.get("end") or 0.0)
        if end <= 0.0:
            end = length if length > 0.0 else float("inf")
        if t >= start and (t < end or (not looped and end >= length)):
            # Engine ActiveClips: the later StartTime for a model wins.
            live = entry
    if live is None:
        # Between windows (a rider's 3 s clip in the horse's 5.3 s idle): the
        # model keeps the clip it last started, under that clip's own loop
        # rule, instead of snapping to its bind pose; before the first window
        # it holds that clip's first frame.
        started = [entry for entry in playable_clips
                   if float(entry.get("start") or 0.0) <= t]
        if not started:
            first = min(playable_clips, key=lambda entry: float(entry.get("start") or 0.0))
            return first.get("clip", clip), 0.0
        live = max(started, key=lambda entry: float(entry.get("start") or 0.0))
    source = live.get("clip", clip)
    start = float(live.get("start") or 0.0)
    if live.get("timing") is not None:
        # A window that plays a whole sequence (a feedback actor's step): the
        # sequence keeps its own clock, clips and wrap inside it.
        return sequence_pose(source, live["timing"], t - start)
    scale = float(live.get("scale"))
    loops = live.get("loops")
    if loops is None:
        return source, 0.0
    loops = int(loops or 0)
    if looped and _endless(live):
        return source, clip_time(unwrapped / scale, clip_duration(source), 0)
    if loops == 0:
        loops = 0 if looped else 1
    return source, clip_time((t - start) / scale, clip_duration(source), loops)


def clip_local_time(clip, timing, elapsed):
    """Seconds into *clip* at *elapsed* wall seconds (``sequence_pose``)."""
    _source, local = sequence_pose(clip, timing, elapsed)
    return local


class _ClockTrack:
    """Stands in for a track so callers can read a package's loop length."""

    def __init__(self, length):
        self._length = length
        self.name = ""
        self.times = [0.0, length]

    def duration(self):
        return self._length


class PackageAnimation:
    """One clip per animated part of a package, each on its own clock.

    ``parts`` maps a composite-rig part index to ``(clip, timing)``. Sampling
    takes wall-clock seconds; every part converts them with its own CFG
    timing, as the engine plays each model's sequence independently.
    """

    is_package = True

    def __init__(self, parts, extra_lengths=()):
        self.parts = dict(parts)
        lengths = [length for length in extra_lengths if length and length > 0.0]
        for clip, timing in self.parts.values():
            timing = timing or {}
            span = sequence_length(timing, clip)
            lengths.append(span / max(float(timing.get("speed") or 1.0), 1e-3))
        self.tracks = [_ClockTrack(max(lengths, default=1.0) or 1.0)]
        self.record_name = ""
        self.duration = self.tracks[0].duration()
        # Where the longest part's repeat begins (feedback_timeline).
        self.lead = next((float(timing.get("lead") or 0.0)
                          for clip, timing in self.parts.values()
                          if timing and timing.get("lead")
                          and sequence_length(timing, clip) == self.duration), 0.0)


class CompositeRig:
    """Several skins of one package as one bone palette.

    Part p's joints occupy ``offsets[p]`` onward. The last slot is the static
    joint: meshes without a skin (walls, props) bind to it with identity.

    *followers* are ``(part, joint)`` pairs: a mesh a BONELINK hangs on that
    joint (a worker's broom). Its vertices are already in world space, at the
    joint's bind spot, while a joint's skinning matrix maps the part's mesh
    space and so carries the part's placement too. A follower slot is
    ``S(t) * S(bind)^-1``: identity at bind, then the joint's motion. Using
    S(t) alone placed every tool held by a placed actor a second time (117
    field_hemp brooms 0.75-1.49 m from the hand).

    A placement moves as ``host · joint · own motion``: the whole movement of
    the part it hangs on, that part's joint, then its own ANIMATION_TRANSFORMs
    (1800 diving_vessel's bell swings on the crane's hook and turns by itself).
    *rigid* entries name the follower they hang on as their fourth item;
    *linked_rigs* and *moved_rigs* say which follower or rigid slot carries a
    part that has its own skeleton. A follower does not take over the size its
    host's own DISTANCESCALE gives it (_host_size); a third item says how many
    links of its host's chain are above both.
    """

    _MIRROR_X = [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
                 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]

    def __init__(self, rigs, rigid=(), followers=(), linked_rigs=(), moved_rigs=()):
        self.rigs = list(rigs)
        # Edge-length diagnostics sample the clip under the placement frame
        # each part was built with, never the viewer's live feedback moves.
        self._base_prefix = [dict(getattr(rig, "root_prefix", {}) or {})
                             for rig in self.rigs]
        # Crowds repeat a few poses: 117 coliseum_no_event shows 106 different
        # ones on 872 parts. sample() poses each once per frame.
        self._twins = _twin_groups(self.rigs)
        self.offsets = []
        names = []
        for rig in self.rigs:
            self.offsets.append(len(names))
            names.extend(rig.names)
        # Rigid slots: parts an ANIMATION_TRANSFORM turns or bobs or a
        # sequence gate shows and hides, each ``(chain, mirrored[, gates[,
        # follower]])`` (motion_delta's chain; package_glb annoGate links).
        self.rigid = [tuple(entry) + ((), (), (), None)[len(entry):] for entry in rigid]
        # Where a feedback actor without a skeleton has walked to, per rigid
        # slot (GlbModel.step_feedback_actors); all zero hides it.
        self.actor_moves = {}
        # The matrix that sizes the main object for the camera (unit_scale),
        # and the slots of its feedback actors, which are sized on their own.
        self.object_size = None
        self.actor_slots = frozenset()
        # Bone slot -> opacity of the feedback actors fading in or out.
        self.fades = {}
        # Rigid slots whose shaders can show them in part (a decal blends, a
        # 117 mesh is dithered): a gate fades these instead of switching them.
        self.fading_slots = frozenset()
        self._gate_fades = {}           # rigid slot -> opacity, those between 0 and 1
        # Per rigid slot, per chain link: ANIMATION_TRANSFORM runtime state
        # (spring phase + previous target position, sub_141c8c6d0).
        self._motion_states = [[{} for _ in chain]
                               for chain, *_rest in self.rigid]
        self._gate_runs = {}
        self._binds = {}
        self.rigid_base = len(names)
        names.extend("" for _ in self.rigid)
        self.followers = list(followers)
        # Skinned parts hung on another part's joint by BONELINK (1800 turret
        # soldiers): (rig part index, follower slot index). Their own skin is
        # posed by their clips and then moved by the host joint's delta.
        self.linked_rigs = [tuple(entry) for entry in linked_rigs]
        self._carrier = {part: ("rigid", slot) for part, slot in moved_rigs}
        for part, slot in self.linked_rigs:
            self._carrier.setdefault(part, ("follower", slot))
        self._unbind = [mat_inverse(self.rigs[part].sample(None, 0.0)[joint])
                        for part, joint, *_above in self.followers]
        self.follower_base = len(names)
        names.extend("" for _ in self.followers)
        self.static_slot = len(names)
        names.append("")
        self.names = names

    def __len__(self):
        return len(self.names)

    def slot_of_name(self):
        return {}

    def _gates_open(self, slot, gates, seconds, night):
        """True while every gate of rigid *slot* shows it."""
        if slot in self.fading_slots:
            return self._fade_slot(slot, gates, seconds, night) > 0.0
        return all(run.shown(seconds, night) for run in self._runs_of(slot, gates))

    def _runs_of(self, slot, gates):
        """The slot's cfg_text.GateRuns, kept: a colour gate blends over frames."""
        from cfg_text import GateRun
        runs = self._gate_runs.get(slot)
        if runs is None:
            runs = self._gate_runs[slot] = [GateRun(gate) for gate in gates]
        return runs

    def gate_runs(self, slot):
        """The cfg_text.GateRuns of rigid *slot*."""
        return self._runs_of(slot, self.rigid[slot][2])

    def _fade_slot(self, slot, gates, seconds, night):
        """How far the gates of rigid *slot* show it now (0..1).

        Each COLOR_TRANSFORM multiplies the instance alpha (117 0x14231dbc0,
        1800 0x141c952b0). Both games' decal_pbr.fx and model_decal.fx blend
        by it; 117's meshes clip by it (shader_sources.fades_by_dither)."""
        opacity = math.prod([run.alpha(seconds, night) for run in self._runs_of(slot, gates)])
        if 0.0 < opacity < 1.0:
            self._gate_fades[slot] = opacity
        else:
            self._gate_fades.pop(slot, None)
        return opacity

    def opacities(self):
        """``{bone slot: opacity}`` of everything half shown in the pose
        sampled last: fading actors and gated parts."""
        out = dict(self.fades)
        for slot, opacity in self._gate_fades.items():
            for bone in self._bones_of(slot):
                out[bone] = out.get(bone, 1.0) * opacity
        return out

    def fades_now(self):
        """Whether ``opacities`` has anything."""
        return bool(self.fades or self._gate_fades)

    def opacity_of_part(self, part):
        """What ``opacities`` says of the first bone of *part*, None for nothing."""
        kind, slot = self._carrier.get(part) or ("", None)
        return self._opacity(self.offsets[part], slot if kind == "rigid" else None)

    def opacity_behind(self, number):
        """The same of the *number*-th thing behind the parts."""
        return self._opacity(self.rigid_base + number, number)

    def _opacity(self, bone, slot):
        gate = self._gate_fades.get(slot)
        own = self.fades.get(bone)
        return own if gate is None else gate if own is None else own * gate

    def _bones_of(self, slot):
        """The bone of rigid *slot* and those of the skeletons it carries."""
        yield self.rigid_base + slot
        for part, carrier in self.carriers():
            if carrier == ("rigid", slot):
                start = self.offsets[part]
                yield from range(start, start + len(self.rigs[part]))

    def sample(self, clip, seconds, context=None):
        """Bone matrices for every part; *seconds* is wall-clock time when
        *clip* is a PackageAnimation, else every part shows its bind pose.
        *context* carries the world inputs of ANIMATION_TRANSFORM alignment
        and spring (light_dir, wind_dir, camera_quat, wall_clock, raycast) and
        ``night`` for the gates of day and night parts."""
        out = []
        shared = {}
        for index, (rig, play) in enumerate(zip(self.rigs, self.plays(clip, seconds))):
            if play is None:
                out.extend(rig.sample(None, 0.0))
                continue
            source, local, live, blend = play
            twins = self._twins[index]
            if twins is None:
                out.extend(rig.sample(source, local, live=live, blend=blend))
                continue
            key = (twins, id(source), local, live,
                   tuple((id(other), *rest) for other, *rest in blend))
            pose = shared.get(key)
            if pose is None:
                pose = shared[key] = rig.sample(source, local, prefixes={}, live=live,
                                                blend=blend)
            out.extend(rig.placed(pose))
        deltas = self.placement_deltas(out, seconds, context,
                                       moving=getattr(clip, "is_package", False))
        for part, carrier in self.carriers():
            delta = deltas.get(carrier)
            if delta is None:
                continue
            start = self.offsets[part]
            for slot in range(start, start + len(self.rigs[part])):
                out[slot] = mat_mul(delta, out[slot])
        if self.object_size is not None:
            out = [matrix if slot in self.actor_slots else mat_mul(self.object_size, matrix)
                   for slot, matrix in enumerate(out)]
        out.extend(self.loose_matrices(deltas))
        return out

    def plays(self, clip, seconds):
        """Per part its ``Play`` *seconds* into the package *clip*, None for a
        part without one."""
        parts = getattr(clip, "parts", {}) if getattr(clip, "is_package", False) else {}
        out = []
        for index in range(len(self.rigs)):
            part = parts.get(index)
            out.append(None if part is None else play_at(*part, seconds))
        return out

    def carriers(self):
        """``(part, carrier)`` of the parts that move with another slot."""
        return [(part, carrier) for part, carrier in self._carrier.items()
                if 0 <= part < len(self.rigs)]

    def carriers_of(self, parts):
        """``carriers`` of these *parts* alone: a crowd asks for one figure at a time."""
        found = self._carrier
        return [(part, found[part]) for part in parts if part in found]

    def loose_matrices(self, deltas):
        """The slots behind the parts: rigid, followers, the static one."""
        out = [deltas["rigid", slot] for slot in range(len(self.rigid))]
        out.extend(deltas["follower", slot] for slot in range(len(self.followers)))
        out.append(list(IDENTITY))
        if self.object_size is None:
            return out
        return [matrix if slot in self.actor_slots else mat_mul(self.object_size, matrix)
                for slot, matrix in enumerate(out, self.rigid_base)]

    def _own_delta(self, slot, seconds, context):
        """What rigid *slot* does by itself: gates, then ANIMATION_TRANSFORMs."""
        chain, mirrored, gates, _follower = self.rigid[slot]
        # As it is, not bool(): a daytime.Moment also answers for dawn and dusk.
        night = (context or {}).get("night", False)
        if gates and not self._gates_open(slot, gates, seconds, night):
            return [0.0] * 16  # collapsed: nothing of it is drawn
        if not chain:
            return list(IDENTITY)
        delta = motion_delta(chain, seconds, context=context, states=self._motion_states[slot],
                             move=self.actor_moves.get(slot))
        if mirrored:
            delta = mat_mul(self._MIRROR_X, mat_mul(delta, self._MIRROR_X))
        return delta

    def behind_host(self, kind, slot, seconds, context):
        """What the matrix of the bone that ("rigid"|"follower", *slot*) hangs on is
        multiplied with to be its own."""
        if kind == "follower":
            return self._unbind[slot]
        return mat_mul(self._unbind[self.rigid[slot][3]],
                       self._own_delta(slot, seconds, context))

    def placement_deltas(self, posed, seconds, context, moving=True, wanted=None):
        """``{("rigid"|"follower", slot): matrix}`` with every host applied: of all,
        or of those *wanted* and what they hang on.

        *posed* holds the parts' own poses, read at the hosts' joints only;
        without *moving* no slot moves by itself. A host can hang on another host,
        so each delta asks for its host's first; a link that leads back to
        itself is taken as still.
        """
        done = {}

        def carried(carrier):
            if carrier is None:
                return None
            if carrier not in done:
                done[carrier] = None  # open: breaks a loop of links
                done[carrier] = resolve(*carrier)
            return done[carrier]

        def resolve(kind, slot):
            if kind == "follower":
                part, joint, *above = self.followers[slot]
                host = carried(self._carrier.get(part))
                if host is not None and not any(host):
                    return host         # hidden with all it carries: no pose needed
                pose = posed[self.offsets[part] + joint]
                size = self._host_size(self._carrier.get(part), *above)
                if size not in (0.0, 1.0):
                    at = mat_mul(host, mat_mul(pose, self._bind_of(part, joint)))[12:15]
                    host = mat_mul(unit_scale.scaling(1.0 / size, at), host)
                delta = mat_mul(pose, self._unbind[slot])
            else:
                delta = (self._own_delta(slot, seconds, context) if moving
                         else list(IDENTITY))
                follower = self.rigid[slot][3]
                host = (self.actor_moves.get(slot) if follower is None
                        else carried(("follower", follower)))
            return delta if host is None else mat_mul(host, delta)

        if wanted is None:
            wanted = (*(("rigid", slot) for slot in range(len(self.rigid))),
                      *(("follower", slot) for slot in range(len(self.followers))))
        for carrier in wanted:
            carried(carrier)
        return done

    def _bind_of(self, part, joint):
        """Where *joint* stands in the mesh of *part*."""
        if (part, joint) not in self._binds:
            self._binds[part, joint] = mat_inverse(self.rigs[part].inverse_bind[joint])
        return self._binds[part, joint]

    def own_size(self, part):
        """How large its own DISTANCESCALE steps draw the skeleton *part* now."""
        return self._host_size(self._carrier.get(part))

    def _host_size(self, carrier, above=0):
        """How large the own DISTANCESCALE steps of the part *carrier* moves draw it
        now, those behind the *above* links it shares with what hangs on it. A
        BONELINK takes a joint's place and turn, never its size (transform_steps)."""
        kind, slot = carrier or ("", 0)
        if kind != "rigid":
            return 1.0
        chain, _mirrored, _gates, follower = self.rigid[slot]
        first = above if follower is None else 0    # a follower's chain starts below them
        return math.prod(state.get("drawn", 1.0) for link, state in zip(
            chain[first:], self._motion_states[slot][first:]) if "size" in link)

    def sample_bind_frame(self, clip, seconds):
        """Pose every part for edge-length checks, without live actor moves.

        A feedback actor's hidden state collapses its root prefix and a fade
        scales it; those are placement transforms, not mesh deformation. This
        keeps each rig's original placed frame and gives rigid/follower slots
        identity matrices, so only the clips themselves can stretch an edge.
        """
        out = []
        parts = getattr(clip, "parts", {}) if getattr(clip, "is_package", False) else {}
        for index, rig in enumerate(self.rigs):
            prefixes = self._base_prefix[index]
            part = parts.get(index)
            if part is None:
                out.extend(rig.sample(None, 0.0, prefixes=prefixes))
                continue
            part_clip, timing = part
            source, local = sequence_pose(part_clip, timing, seconds)
            out.extend(rig.sample(source, local, prefixes=prefixes,
                                  live=(timing or {}).get("live_pose")))
        out.extend(list(IDENTITY) for _ in self.rigid)
        out.extend(list(IDENTITY) for _ in self.followers)
        out.append(list(IDENTITY))
        return out
