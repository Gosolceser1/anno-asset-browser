"""Builds a list of calculations taken from the games' shaders (``hlsl_nodes``) as
Blender nodes.

One copy in the app and one in the add-on (``tests/test_vendored_sync.py``).
"""
from __future__ import annotations

import bpy

COLOR, NORMAL, GLOSS = "Color", "Normal", "Gloss"
_OUTPUTS = (("albedo", COLOR, "NodeSocketColor"), ("normalWS", NORMAL, "NodeSocketVector"),
            ("gloss", GLOSS, "NodeSocketFloat"))
_MATH = {"add": "ADD", "sub": "SUBTRACT", "mul": "MULTIPLY", "div": "DIVIDE", "pow": "POWER",
         "min": "MINIMUM", "max": "MAXIMUM", "abs": "ABSOLUTE", "sign": "SIGN",
         "greater": "GREATER_THAN", "sqrt": "SQRT", "saturate": "ADD",
         "sin": "SINE", "cos": "COSINE", "frac": "FRACT", "fmod": "MODULO"}
_VECTOR = {"vadd": "ADD", "vsub": "SUBTRACT", "vmul": "MULTIPLY", "vdiv": "DIVIDE",
           "vmin": "MINIMUM", "vmax": "MAXIMUM", "vabs": "ABSOLUTE", "vsign": "SIGN",
           "cross": "CROSS_PRODUCT", "dot": "DOT_PRODUCT", "normalize": "NORMALIZE",
           "scale": "SCALE", "vsin": "SINE", "vfrac": "FRACTION", "length": "LENGTH"}
# What a material without this texture has instead: a flat surface.
_FLAT = (0.5, 0.5, 1.0, 1.0)


def chosen(programs, switches_on):
    """The program made for exactly the switches that are on, or None."""
    known = {name for program in programs for name in program["switches"]}
    wanted = known & set(switches_on)
    return next((program for program in programs if set(program["switches"]) == wanted), None)


def raw_image(image):
    """*image* with its numbers as the file has them, for the shader's own gamma."""
    if image.colorspace_settings.name == "Non-Color" and image.alpha_mode == "CHANNEL_PACKED":
        return image
    name = f"{image.name} (raw)"
    copy = bpy.data.images.get(name)
    if copy is None or copy.filepath != image.filepath:
        copy = image.copy()
        copy.name = name
        copy.colorspace_settings.name = "Non-Color"
        copy.alpha_mode = "CHANNEL_PACKED"
    return copy


def smaller_image(image, level):
    """*image* halved *level* times: Blender cannot ask for one mip level."""
    if level == 0:
        return image
    import numpy

    name = f"{image.name} (level {level})"
    made = bpy.data.images.get(name)
    if made is not None:
        return made
    width, height = image.size
    pixels = numpy.empty(width * height * 4, dtype=numpy.float32)
    image.pixels.foreach_get(pixels)
    pixels = pixels.reshape(height, width, 4)
    for _halving in range(level):
        for axis in (0, 1):
            size = pixels.shape[axis]
            if size > 1:
                even = pixels.take(range(0, size // 2 * 2, 2), axis)
                pixels = (even + pixels.take(range(1, size // 2 * 2, 2), axis)) / 2.0
    height, width = pixels.shape[:2]
    made = bpy.data.images.new(name, width, height, alpha=True, float_buffer=True,
                               is_data=True)
    made.alpha_mode = "CHANNEL_PACKED"
    made.pixels.foreach_set(pixels.astype(numpy.float32).ravel())
    made.pack()
    return made


def group(name, program, settings, images, side):
    """A node group with *program*'s colour, normal and gloss.

    *settings*: ``{name: number}``; *images*: ``{texture name: image or None}``;
    *side*: -1.0 when the model is mirrored against the game's x, else 1.0."""
    tree = bpy.data.node_groups.new(name, "ShaderNodeTree")
    try:
        builder = _Builder(tree, settings, images, side)
        values = builder.run(program)
        end = tree.nodes.new("NodeGroupOutput")
        end.location = (builder.right + 250.0, 0.0)
        for key, label, kind in _OUTPUTS:
            tree.interface.new_socket(name=label, in_out="OUTPUT", socket_type=kind)
            value = values[key]
            builder.put(builder.to_blender(value) if label == NORMAL else value,
                        end.inputs[label])
    except Exception:
        bpy.data.node_groups.remove(tree)
        raise
    return tree


class _Builder:
    def __init__(self, tree, settings, images, side):
        self.tree, self.settings, self.images, self.side = tree, settings, images, side
        self.right, self._column = 0.0, {}
        self._places = {}

    def run(self, program):
        made = []
        for operation, *arguments in program["steps"]:
            made.append(self._step(operation, [self._found(part, made) for part in arguments]))
        return {name: self._found(value, made) for name, value in program["outputs"].items()}

    @staticmethod
    def _found(part, made):
        return made[part[0]][part[1]] if isinstance(part, list) and len(part) == 2 else part

    def put(self, value, socket):
        if isinstance(value, bpy.types.NodeSocket):
            self.tree.links.new(value, socket)
        else:
            socket.default_value = value

    def _node(self, kind, *inputs, **settings):
        node = self.tree.nodes.new(kind)
        for name, value in settings.items():
            setattr(node, name, value)
        left = 0.0
        for index, value in enumerate(inputs):
            if value is None:
                continue
            self.put(value, node.inputs[index])
            if isinstance(value, bpy.types.NodeSocket):
                left = max(left, value.node.location.x + 200.0)
        row = self._column.get(left, 0)
        self._column[left] = row + 1
        node.location = (left, -row * 180.0)
        node.hide = kind != "ShaderNodeTexImage"
        self.right = max(self.right, left)
        return node

    def _step(self, operation, values):
        if operation in _MATH:
            values = values + [0.0] if operation == "saturate" else values
            node = self._node("ShaderNodeMath", *values, operation=_MATH[operation],
                              use_clamp=operation == "saturate")
            return node.outputs[0],
        if operation == "scale":
            node = self._node("ShaderNodeVectorMath", values[0], None, None, values[1],
                              operation="SCALE")
            return node.outputs[0],
        if operation in _VECTOR:
            node = self._node("ShaderNodeVectorMath", *values, operation=_VECTOR[operation])
            return node.outputs[1 if operation in ("dot", "length") else 0],
        if operation == "vpow":
            return self._node("ShaderNodeGamma", *values).outputs[0],
        if operation in ("mix", "vmix"):
            return self._mixed(operation, *values),
        if operation == "combine":
            return self._node("ShaderNodeCombineXYZ", *values).outputs[0],
        if operation == "separate":
            return tuple(self._node("ShaderNodeSeparateXYZ", *values).outputs)
        if operation == "setting":
            return self.settings[values[0]],
        if operation == "place":
            return self._place(values[0]),
        if operation == "texture":
            return self._texture(self.images[values[0]], values[1], values[0])
        if operation == "texture_level":
            name, level, at = values
            image = self.images[name]
            return self._texture(image and smaller_image(image, int(level)), at,
                                 f"{name} level {int(level)}")
        raise ValueError(f"no node for {operation}")

    def _mixed(self, operation, a, b, share):
        vector = operation == "vmix"
        node = self._node("ShaderNodeMix", data_type="VECTOR" if vector else "FLOAT",
                          clamp_factor=False)
        kind = "VECTOR" if vector else "VALUE"
        first, second = (socket for socket in node.inputs
                         if socket.type == kind and socket.name in ("A", "B"))
        for value, socket in ((share, node.inputs[0]), (a, first), (b, second)):
            self.put(value, socket)
        self._place_after(node, (a, b, share))
        return next(socket for socket in node.outputs if socket.type == kind)

    def _place_after(self, node, values):
        ends = [value.node.location.x + 200.0 for value in values
                if isinstance(value, bpy.types.NodeSocket)]
        node.location.x = max(ends, default=0.0)
        self.right = max(self.right, node.location.x)

    def _texture(self, image, at, label):
        if image is None:
            return _FLAT[:3], _FLAT[3]
        # The games count a picture's rows from the top, Blender from the bottom.
        turned = self._node("ShaderNodeVectorMath", at, (1.0, -1.0, 1.0), (0.0, 1.0, 0.0),
                            operation="MULTIPLY_ADD")
        node = self._node("ShaderNodeTexImage", turned.outputs[0], image=image, label=label)
        return node.outputs["Color"], node.outputs["Alpha"]

    # places: the games' x, height and depth from Blender's x, -y and z

    def _place(self, name):
        if name not in self._places:
            self._places[name] = self._made_place(name)
        return self._places[name]

    def _made_place(self, name):
        if name == "TexCoord":
            uv = self._node("ShaderNodeTexCoord").outputs["UV"]
            return self._node("ShaderNodeVectorMath", uv, (1.0, -1.0, 0.0), (0.0, 1.0, 0.0),
                              operation="MULTIPLY_ADD").outputs[0]
        geometry = self._places.get("geometry")
        if geometry is None:
            geometry = self._places["geometry"] = self._node("ShaderNodeNewGeometry")
        if name == "PositionWS":
            return self._to_game(geometry.outputs["Position"])
        if name == "NormalWS":
            return self._to_game(geometry.outputs["Normal"])
        if name == "cCamPosition":      # only the direction to it is asked for
            return self._to_game(self._node(
                "ShaderNodeVectorMath", geometry.outputs["Position"],
                geometry.outputs["Incoming"], operation="ADD").outputs[0])
        # A normal map of one colour gives the axis along the picture's u or v, which
        # the games count downward: against Blender's.
        axis = {"TangentWS": TANGENT_COLOR, "BitangentWS": BITANGENT_COLOR}[name]
        return self._to_game(self._node("ShaderNodeNormalMap", 1.0, axis).outputs[0])

    def _to_game(self, vector):
        parts = self._node("ShaderNodeSeparateXYZ", vector).outputs
        across = self._node("ShaderNodeMath", parts[0], self.side, operation="MULTIPLY")
        depth = self._node("ShaderNodeMath", parts[1], -1.0, operation="MULTIPLY")
        return self._node("ShaderNodeCombineXYZ", across.outputs[0], parts[2],
                          depth.outputs[0]).outputs[0]

    def to_blender(self, vector):
        parts = self._node("ShaderNodeSeparateXYZ", vector).outputs
        across = self._node("ShaderNodeMath", parts[0], self.side, operation="MULTIPLY")
        depth = self._node("ShaderNodeMath", parts[2], -1.0, operation="MULTIPLY")
        return self._node("ShaderNodeCombineXYZ", across.outputs[0], depth.outputs[0],
                          parts[1]).outputs[0]


TANGENT_COLOR = (1.0, 0.5, 0.5, 1.0)
BITANGENT_COLOR = (0.5, 0.0, 0.5, 1.0)
