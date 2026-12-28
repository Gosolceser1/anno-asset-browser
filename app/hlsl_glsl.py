"""Parts of the games' shipped shader source as GLSL.

The games ship their effects as HLSL text. A pass that needs one function of an
effect takes that function's own text, so every number and formula in it is the
game's; only the words the two languages spell differently are changed here.
"""
from __future__ import annotations

import re

import shader_sources

_WORDS = {"float2": "vec2", "float3": "vec3", "float4": "vec4", "float2x2": "mat2",
          "float3x3": "mat3",
          "float4x4": "mat4", "int2": "ivec2", "uint2": "ivec2",
          "lerp": "mix", "frac": "fract", "uint": "int",
          "INSTANCE_ID_TYPE": "int", "VERTEX_ID_TYPE": "int",
          # reserved in GLSL
          "input": "in_", "output": "out_"}
_WORD = re.compile(r"\b(%s)\b" % "|".join(_WORDS))
_SEMANTIC = re.compile(r"\s*:\s*(?:SV_|TEXCOORD|COLOR)\w*(?:\s*\(\s*\d+\s*\))?")
_ARRAY = re.compile(r"\bfloat2\s+(\w+)\[(\d+)\]\s*=\s*\{([^{}]*)\}")

# What HLSL has built in. MUL takes a row vector there and a column vector here,
# and a matrix built row by row there is built column by column here.
HEAD = """
#define MUL(v, m) ((m) * (v))
#define STATIC_LOOP_HINT
#define DYNAMIC_BRANCH_HINT
#define clip(x) if ((x) < 0.0) discard
vec4 AbsPow(vec4 f, float e) { return pow(abs(f), vec4(e)); }
""" + "".join("%s saturate(%s x) { return clamp(x, 0.0, 1.0); }\n" % (kind, kind)
              for kind in ("float", "vec2", "vec3", "vec4"))


class NotFound(LookupError):
    """The shipped source has no such part."""


def converted(text):
    """HLSL *text* without comments, spelled as GLSL."""
    text = _ARRAY.sub(r"vec2 \1[\2] = vec2[\2](\3)", text)
    return _WORD.sub(lambda found: _WORDS[found[0]], _SEMANTIC.sub("", text))


class Source:
    """One shader file's text, to take named parts from."""

    def __init__(self, text):
        self.text = shader_sources.strip_comments(text)

    def function(self, name, returns=r"(?:void|bool|u?int|float[234]?)"):
        """Every version of function *name* on the ordinary number types, or on
        the struct *returns*."""
        found = [self._block(match) for match in re.finditer(
            rf"^[ \t]*{returns}\s+{name}\s*\([^)]*\)[^;{{]*\{{",
            self.text, re.M)]
        # A parameter's semantic can hold brackets: SV_Position, TEXCOORD(0).
        return self._some(name, found)

    def struct(self, name):
        return self._some(name, [self._block(match) + ";" for match in re.finditer(
            rf"\bstruct\s+{name}\s*\{{", self.text)][:1])

    def define(self, name):
        found = re.search(rf"^[ \t]*#define\s+{name}[ \t]+(.+?)[ \t\r]*$", self.text, re.M)
        return self._some(name, [f"#define {name} {found[1]}"] if found else [])

    def _block(self, match):
        depth, at = 1, match.end()
        while depth:
            at += 1
            if at > len(self.text):
                raise NotFound(match[0].strip())
            depth += {"{": 1, "}": -1}.get(self.text[at - 1], 0)
        return self.text[match.start():at].strip()

    @staticmethod
    def _some(name, parts):
        if not parts:
            raise NotFound(name)
        return converted("\n".join(parts)) + "\n"
