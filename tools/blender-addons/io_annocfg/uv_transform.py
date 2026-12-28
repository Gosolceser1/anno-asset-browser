"""Anno 117 material UV transform (model_common.fxh ApplyUVTransform).

uv' = (rotate(uv - centre, cTexRotation) + centre) * cTexTiling * flip + cTexOffset,
applied in the vertex shader to the UV every material texture samples with.
The Blender add-on carries an identical copy (io_annocfg/uv_transform.py).
"""
import math

GLTF_EXTENSION = "KHR_texture_transform"


def affine(record):
    """(m00, m01, m10, m11, offset u, offset v) of uv' = M * uv + offset."""
    flip_u = -1.0 if record["flip"][0] else 1.0
    flip_v = -1.0 if record["flip"][1] else 1.0
    scale_u = record["tiling"][0] * flip_u
    scale_v = record["tiling"][1] * flip_v
    angle = math.radians(record["rotation"])
    sin, cos = math.sin(angle), math.cos(angle)
    centre = 0.5 if record["about_center"] else 0.0
    return (cos * scale_u, -sin * scale_u, sin * scale_v, cos * scale_v,
            (centre - centre * cos + centre * sin) * scale_u + record["offset"][0],
            (centre - centre * sin - centre * cos) * scale_v + record["offset"][1])


def apply(matrix, uv):
    """One UV pair through an ``affine`` matrix."""
    a, b, c, d, u, v = matrix
    return (a * uv[0] + b * uv[1] + u, c * uv[0] + d * uv[1] + v)


def normal_matrix(record):
    """Row-major 2x2 for tangent-space normals (ApplyUVTransformToNormalTS).

    The engine flips and turns the normal back by -cTexRotation and leaves
    tiling out, so tiling never changes the normal map's strength.
    """
    flip_u = -1.0 if record["flip"][0] else 1.0
    flip_v = -1.0 if record["flip"][1] else 1.0
    angle = math.radians(-record["rotation"])
    sin, cos = math.sin(angle), math.cos(angle)
    return (cos * flip_u, -sin * flip_v, sin * flip_u, cos * flip_v)


def direction_matrix(matrix):
    """Row-major 2x2 for tangent-space directions (ApplyUVTransformToDirectionTS):
    the linear part of an ``affine`` matrix, or None when it cannot be inverted."""
    a, b, c, d = matrix[:4]
    return (a, b, c, d) if abs(a * d - b * c) > 1e-12 else None


def _rotation_scale(a, b, c, d):
    """(angle, scale u, scale v) with M = rotate(angle) * scale, or None.

    None when M skews: unequal tiling with a rotation that is no quarter turn.
    """
    len_u, len_v = math.hypot(a, c), math.hypot(b, d)
    if abs(a * b + c * d) > 1e-5 * max(len_u * len_v, 1e-12):
        return None
    if len_u > 0.0:
        angle, scale_u = math.atan2(c, a), len_u
        scale_v = (a * d - b * c) / len_u
    else:
        angle, scale_u, scale_v = math.atan2(-b, d), 0.0, len_v
    if abs(angle) > math.pi / 2 + 1e-6:
        # A half turn is two negative scales; keeps plain flips unrotated.
        angle -= math.copysign(math.pi, angle)
        scale_u, scale_v = -scale_u, -scale_v
    return angle, scale_u, scale_v


def to_gltf(record):
    """KHR_texture_transform of the record, or None when it would skew."""
    a, b, c, d, u, v = affine(record)
    parts = _rotation_scale(a, b, c, d)
    if parts is None:
        return None
    # glTF's rotation matrix is [cos sin; -sin cos], the inverse turn.
    return {"offset": [u, v], "rotation": -parts[0], "scale": [parts[1], parts[2]]}


def from_gltf(transform):
    """``affine`` matrix of a KHR_texture_transform object."""
    u, v = transform.get("offset") or (0.0, 0.0)
    scale_u, scale_v = transform.get("scale") or (1.0, 1.0)
    angle = float(transform.get("rotation") or 0.0)
    sin, cos = math.sin(angle), math.cos(angle)
    return (cos * scale_u, sin * scale_v, -sin * scale_u, cos * scale_v, float(u), float(v))


def to_blender(record):
    """(location, z rotation, scale) of a Blender Mapping node, or None.

    Blender's V runs upwards (v' = 1 - v), the game's and glTF's downwards.
    """
    a, b, c, d, u, v = affine(record)
    parts = _rotation_scale(a, -b, -c, d)
    if parts is None:
        return None
    return (u + b, 1.0 - d - v), parts[0], (parts[1], parts[2])
