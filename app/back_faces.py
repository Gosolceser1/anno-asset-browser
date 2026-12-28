"""Faces that look away from the camera lie a hair further back in the depth of the picture.

The games do not draw them (CullMode CCW), the viewer does while "Walls seen from inside" is on. A
wall without thickness has its outside and its inside in one plane, cut into other triangles: with
both drawn, now one and now the other was in front (user: "hipodrome has flickering issues on the
walls"). So the side that is seen always wins, as in the games. A rule of the viewer.
"""
from __future__ import annotations

FURTHER = 4e-6      # of the depth from -1 to 1: more than the rounding, less than a wall's thickness

# ``set_back(clip, normal, to_eye)``: *clip* is gl_Position; the other two in one space.
GLSL = f"""
vec4 set_back(vec4 clip, vec3 normal, vec3 to_eye) {{
    if (dot(normal, to_eye) < 0.0) clip.z += {FURTHER} * clip.w;
    return clip;
}}
"""
