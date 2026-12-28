"""The games' shader source as a list of plain calculations.

A program without a GPU (Blender's node editor) cannot run HLSL. This module works
through a function of the shipped source, already spelled as ``hlsl_glsl`` gives it,
and writes down every calculation it makes; ``node_program`` turns that list into
nodes. All numbers and formulas in the list are the source's own.

A step is ``[operation, argument, ...]``. An argument is a number, a triple, a name,
or ``[step, output]``. Steps with a known result are worked out here, steps that lead
to nothing are dropped.
"""
from __future__ import annotations

import math
import re

from hlsl_glsl import NotFound

SIZES = {"float": 1, "int": 1, "bool": 1, "vec2": 2, "vec3": 3, "vec4": 4}
_IGNORED = {"const", "DYNAMIC_BRANCH_HINT", "STATIC_LOOP_HINT", "in", "uniform"}
_TOKEN = re.compile(r"\s+|((?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?[fh]?|\w+"
                    r"|&&|\|\||[-+*/=!<>]=|\S)")
_LEVELS = (("||",), ("&&",), ("==", "!="), ("<", ">", "<=", ">="), ("+", "-"), ("*", "/"))


def _each(function):
    return lambda *triples: [function(*parts) for parts in zip(*triples)]


def _unit(v):
    length = math.sqrt(sum(part * part for part in v))
    return [part / length for part in v] if length else [0.0, 0.0, 0.0]


def _sign(x):
    return float((x > 0) - (x < 0))


def _divide(a, b):
    return a / b if b else 0.0


# What each operation gives; the Blender side has a node for every one of them.
NUMBERS = {
    "add": lambda a, b: a + b, "sub": lambda a, b: a - b, "mul": lambda a, b: a * b,
    "div": _divide, "pow": lambda a, b: a ** b if a > 0 or b > 0 else 0.0,
    "min": min, "max": max, "abs": abs, "sign": _sign, "greater": lambda a, b: float(a > b),
    "sqrt": lambda a: math.sqrt(max(a, 0.0)), "saturate": lambda a: min(max(a, 0.0), 1.0),
    "mix": lambda a, b, t: a + (b - a) * t,
    "dot": lambda a, b: sum(x * y for x, y in zip(a, b)),
}
TRIPLES = {
    "vadd": _each(NUMBERS["add"]), "vsub": _each(NUMBERS["sub"]),
    "vmul": _each(NUMBERS["mul"]), "vdiv": _each(_divide), "vmin": _each(min),
    "vmax": _each(max), "vabs": _each(abs), "vsign": _each(_sign),
    "scale": lambda v, f: [part * f for part in v],
    "vmix": lambda a, b, t: [x + (y - x) * t for x, y in zip(a, b)],
    "vpow": lambda v, e: [NUMBERS["pow"](part, e) for part in v],
    "cross": lambda a, b: [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
                           a[0] * b[1] - a[1] * b[0]],
    "normalize": _unit, "combine": lambda x, y, z: [x, y, z],
}


class Value:
    """1 to 4 numbers: *v* is a number or a triple, *w* the fourth."""

    def __init__(self, size, v, w=None):
        self.size, self.v, self.w = size, v, w


class Program:
    """Collects the steps."""

    def __init__(self):
        self.steps, self._known = [], {}

    def step(self, operation, *arguments, output=0):
        work = NUMBERS.get(operation) or TRIPLES.get(operation)
        if work and not any(_is_step(argument) for argument in arguments):
            return work(*arguments)
        plain = _shortcut(operation, arguments)
        if plain is not None:
            return plain
        key = repr((operation, arguments))
        if key not in self._known:
            self._known[key] = len(self.steps)
            self.steps.append([operation, *arguments])
        return [self._known[key], output]

    def finished(self, outputs):
        """``{"steps", "outputs"}`` with only what *outputs* need."""
        needed, waiting = set(), [ref[0] for ref in outputs.values() if _is_step(ref)]
        while waiting:
            index = waiting.pop()
            if index not in needed:
                needed.add(index)
                waiting += [part[0] for part in self.steps[index][1:] if _is_step(part)]
        places = {old: new for new, old in enumerate(sorted(needed))}

        def moved(part):
            return [places[part[0]], part[1]] if _is_step(part) else part

        return {"steps": [[self.steps[old][0], *map(moved, self.steps[old][1:])]
                          for old in sorted(needed)],
                "outputs": {name: moved(ref) for name, ref in outputs.items()}}


def _is_step(argument):
    return isinstance(argument, list) and len(argument) == 2


def _shortcut(operation, arguments):
    """The argument that a step would only hand on, or None."""
    first, *rest = arguments
    if operation in ("mul", "div", "scale", "pow") and rest[0] == 1:
        return first
    if operation == "mul" and first == 1:
        return rest[0]
    if operation in ("add", "sub") and rest[0] == 0:
        return first
    if operation == "add" and first == 0:
        return rest[0]
    if operation in ("mix", "vmix") and rest[1] in (0, 1):
        return rest[0] if rest[1] else first
    return None


# --- reading ----------------------------------------------------------------

class _Reader:
    """Tokens to nested tuples."""

    def __init__(self, text, types):
        self.tokens = [found[1] for found in _TOKEN.finditer(text)
                       if found[1] and found[1] not in _IGNORED]
        self.at, self.types = 0, types

    def peek(self, ahead=0):
        at = self.at + ahead
        return self.tokens[at] if at < len(self.tokens) else ""

    def take(self, wanted=None):
        token = self.peek()
        if wanted is not None and token != wanted or not token:
            raise NotFound(f"{wanted or 'more'} before {' '.join(self.tokens[self.at:][:8])!r}")
        self.at += 1
        return token

    def accept(self, token):
        if self.peek() != token:
            return False
        self.at += 1
        return True

    def functions(self):
        while self.peek():
            self.take()                                     # what it returns
            name, parameters = self.take(), []
            self.take("(")
            while not self.accept(")"):
                way = self.take() if self.peek() in ("out", "inout") else "in"
                parameters.append((way, self.take(), self.take()))
                self.accept(",")
            yield name, parameters, self.block()

    def block(self):
        self.take("{")
        parts = []
        while not self.accept("}"):
            parts.append(self.statement())
        return parts

    def statement(self):
        if self.peek() == "{":
            return "block", self.block()
        if self.accept("if"):
            self.take("(")
            question = self.expression()
            self.take(")")
            yes = self.statement()
            return "if", question, yes, self.statement() if self.accept("else") else None
        if self.accept("return"):
            made = "return", self.expression()
        elif self.peek() in self.types:
            kind, names = self.take(), []
            while True:
                names.append((self.take(), self.expression() if self.accept("=") else None))
                if not self.accept(","):
                    break
            made = "new", kind, names
        else:
            made = self.assignment()
        self.take(";")
        return made

    def assignment(self):
        target = self.expression()
        sign = self.peek()
        if sign in ("=", "+=", "-=", "*=", "/="):
            self.take()
            value = self.expression()
            return "set", target, value if sign == "=" else ("two", sign[0], target, value)
        return "do", target

    def expression(self, level=0):
        if level == len(_LEVELS):
            return self.single()
        left = self.expression(level + 1)
        while self.peek() in _LEVELS[level]:
            left = "two", self.take(), left, self.expression(level + 1)
        return left

    def single(self):
        if self.peek() in ("-", "+", "!"):
            return "one", self.take(), self.single()
        token = self.take()
        if token == "(":
            made = self.expression()
            self.take(")")
        elif token[0].isdigit() or token[0] == ".":
            made = "number", float(token.rstrip("fh"))
        else:
            made = "name", token
        while self.peek() in (".", "[", "("):
            sign = self.take()
            if sign == ".":
                made = "part", made, self.take()
            elif sign == "[":
                made = "row", made, self.expression()
                self.take("]")
            else:
                arguments = []
                while not self.accept(")"):
                    arguments.append(self.expression())
                    self.accept(",")
                made = "call", made[1], arguments
        return made


# --- working through --------------------------------------------------------

class Shader:
    """Runs functions of the shipped source on unknown values.

    *functions*: their text; *structs*: ``{name: {field: type}}``; *names*: what the
    shader reads from outside, ``{name: value}``."""

    def __init__(self, functions, structs, names):
        self.program, self.structs, self.names = Program(), structs, names
        self.types = {*SIZES, "mat3", *structs}
        self.functions = {}
        for name, parameters, body in _Reader(functions, self.types).functions():
            self.functions.setdefault(name, []).append((parameters, body))

    def run(self, body, variables):
        """Works through *body*, statements in braces; its variables afterwards."""
        self._block(_Reader(body, self.types).block(), variables)
        return variables

    def _block(self, statements, scope):
        for statement in statements:
            result = self._statement(statement, scope)
            if result is not None:
                return result
        return None

    def _statement(self, statement, scope):
        kind = statement[0]
        if kind == "block":
            return self._block(statement[1], scope)
        if kind == "return":
            return self.value(statement[1], scope)
        if kind == "if":
            return self._branch(statement, scope)
        if kind == "new":
            for name, first in statement[2]:
                scope[name] = (self._empty(statement[1]) if first is None else
                               self._sized(self.value(first, scope), SIZES.get(statement[1])))
        elif kind == "set":
            self._assign(statement[1], self.value(statement[2], scope), scope)
        else:
            self.value(statement[1], scope)
        return None

    def _branch(self, statement, scope):
        """A known question picks its side. Else both are worked out and mixed."""
        _kind, question, yes, no = statement
        answer = self.value(question, scope).v
        if not _is_step(answer):
            side = yes if answer else no
            return None if side is None else self._statement(side, scope)
        ends = []
        for side in (yes, no):
            ends.append(dict(scope))
            if side is not None and self._statement(side, ends[-1]) is not None:
                raise NotFound("a branch without a return in it")
        for name, before in scope.items():
            left, right = (end[name] for end in ends)
            if left is not right:
                if not isinstance(before, Value):
                    raise NotFound(f"a branch that leaves {name} alone")
                scope[name] = self._mix(right, left, Value(1, answer))
        return None

    def _empty(self, kind):
        if kind in self.structs:
            return {name: self._empty(field) for name, field in self.structs[kind].items()}
        if kind == "mat3":
            return [Value(3, [0.0] * 3)] * 3
        size = SIZES[kind]
        return Value(size, 0.0 if size == 1 else [0.0] * 3, 0.0 if size == 4 else None)

    def value(self, node, scope):
        kind = node[0]
        if kind == "number":
            return Value(1, node[1])
        if kind == "name":
            for names in (scope, self.names):
                if node[1] in names:
                    return names[node[1]]
            raise NotFound(node[1])
        if kind == "part":
            base = self.value(node[1], scope)
            return base[node[2]] if isinstance(base, dict) else self._swizzle(base, node[2])
        if kind == "row":
            return self.value(node[1], scope)[self._index(node[2], scope)]
        if kind == "one":
            value = self.value(node[2], scope)
            if node[1] == "!" and not _is_step(value.v):
                return Value(1, float(not value.v))
            return value if node[1] == "+" else self._two("*", value, Value(1, -1.0))
        if kind == "two":
            return self._two(node[1], self.value(node[2], scope), self.value(node[3], scope))
        return self._call(node[1], node[2], scope)

    def _index(self, node, scope):
        return int(self.value(node, scope).v)

    def _assign(self, target, value, scope):
        kind = target[0]
        if kind == "name":
            before = scope[target[1]]
            scope[target[1]] = (self._sized(value, before.size)
                                if isinstance(before, Value) else value)
            return
        base = self.value(target[1], scope)
        if kind == "row":
            base = list(base)
            base[self._index(target[2], scope)] = self._sized(value, 3)
        elif isinstance(base, dict):
            base = {**base, target[2]: self._sized(value, base[target[2]].size)}
        else:
            parts = [self._part(base, index) for index in range(base.size)]
            for index, letter in enumerate(target[2]):
                parts[_place(letter)] = self._part(value, index)
            base = self._joined(parts)
        self._assign(target[1], base, scope)

    # sizes

    def _part(self, value, index):
        if value.size == 1:
            return value.v
        if index == 3:
            return value.w
        if _is_step(value.v):
            step = self.program.steps[value.v[0]]
            if step[0] == "combine":
                return step[1 + index]
            return self.program.step("separate", value.v, output=index)
        return value.v[index]

    def _joined(self, parts):
        if len(parts) == 1:
            return Value(1, parts[0])
        steps = [part[0] if _is_step(part) and part[1] == index else None
                 for index, part in enumerate(parts[:3])]
        if len(parts) > 2 and steps[0] is not None and steps == [steps[0]] * 3 and (
                self.program.steps[steps[0]][0] == "separate"):
            triple = self.program.steps[steps[0]][1]        # taken apart, unchanged
        else:
            triple = self.program.step("combine", *(parts + [0.0])[:3])
        return Value(len(parts), triple, parts[3] if len(parts) == 4 else None)

    def _swizzle(self, value, letters):
        places = [_place(letter) for letter in letters]
        if places == [0, 1, 2] and value.size > 2:
            return Value(3, value.v)
        if places == list(range(value.size)):
            return value
        return self._joined([self._part(value, place) for place in places])

    def _sized(self, value, size):
        if size is None or not isinstance(value, Value) or value.size == size:
            return value
        if value.size == 1:
            return Value(size, self.program.step("combine", *[value.v] * 3 if size > 2
                                                 else [value.v, value.v, 0.0]),
                         value.v if size == 4 else None)
        return self._joined([self._part(value, index) for index in range(size)])

    # calculations

    def _both(self, number, triple, *values, last=None):
        """Operation *number* on single numbers or *triple* on all parts at once;
        *last*: a single number that goes with either."""
        size = max(value.size for value in values)
        extra = () if last is None else (last,)
        if size == 1:
            return Value(1, self.program.step(number, *(value.v for value in values), *extra))
        values = [self._sized(value, size) for value in values]
        made = self.program.step(triple, *(value.v for value in values), *extra)
        return Value(size, made, self.program.step(number, *(value.w for value in values), *extra)
                     if size == 4 else None)

    def _two(self, sign, left, right):
        if sign == "*":
            if right.size == 1 and left.size > 1:
                left, right = right, left
            if left.size == 1 and right.size > 1:
                return Value(right.size, self.program.step("scale", right.v, left.v),
                             self.program.step("mul", right.w, left.v)
                             if right.size == 4 else None)
        if sign in "+-*/":
            name = {"+": "add", "-": "sub", "*": "mul", "/": "div"}[sign]
            return self._both(name, "v" + name, left, right)
        if sign == ">":
            return self._both("greater", None, left, right)
        if sign == "<":
            return self._both("greater", None, right, left)
        raise NotFound(f"a calculation without {sign}")

    def _mix(self, a, b, t):
        if t.size != 1:
            raise NotFound("mix with one share")
        return self._both("mix", "vmix", a, b, last=t.v)

    def _power(self, base, exponent):
        if base.size == 1:
            return self._both("pow", None, base, exponent)
        parts = [self._part(exponent, index) for index in range(base.size)]
        if all(part == parts[0] for part in parts) and base.size == 3:
            return Value(3, self.program.step("vpow", base.v, parts[0]))
        return self._joined([self.program.step("pow", self._part(base, index), part)
                             for index, part in enumerate(parts)])

    def _call(self, name, nodes, scope):
        if name in ("ddx", "ddy", "dFdx", "dFdy"):          # the program that draws does it
            return Value(3, [0.0] * 3)
        if name.startswith("SAMPLETEXTURE2D"):
            return self._sampled(name, nodes, scope)
        if name in self.functions:
            return self._function(name, nodes, scope)
        values = [self.value(node, scope) for node in nodes]
        if name in SIZES:
            parts = [self._part(value, index) for value in values for index in range(value.size)]
            return self._sized(self._joined(parts), SIZES[name])
        if name == "MatrixFromRowVectors":
            return values
        if name == "MUL":
            return self._product(*values)
        if name == "mix":
            return self._mix(*values)
        if name == "pow":
            return self._power(*values)
        if name == "saturate" and values[0].size > 1:
            low = self._both("max", "vmax", values[0], Value(1, 0.0))
            return self._both("min", "vmin", low, Value(1, 1.0))
        if name == "dot":
            a, b = values
            return Value(1, self.program.step("dot", *(self._sized(value, min(a.size, 3)).v
                                                       for value in values)))
        if name in ("cross", "normalize"):
            return Value(3, self.program.step(name, *(value.v for value in values)))
        if name in NUMBERS:
            return self._both(name, "v" + name, *values)
        raise NotFound(name)

    def _product(self, left, right):
        if isinstance(left, list):
            return self._joined([self.program.step("dot", row.v, right.v) for row in left])
        rows = [self._two("*", Value(1, self._part(left, index)), row)
                for index, row in enumerate(right)]
        return self._two("+", self._two("+", rows[0], rows[1]), rows[2])

    def _sampled(self, name, nodes, scope):
        picture, at = nodes[0][1], self.value(nodes[2], scope).v
        picture = self.names.get(picture, picture)
        what = (("texture_level", picture, self.value(nodes[3], scope).v, at)
                if name.endswith("_LOD") else ("texture", picture, at))
        return Value(4, self.program.step(*what), self.program.step(*what, output=1))

    def _function(self, name, nodes, scope):
        values = [scope.get(node[1], self.names.get(node[1], node[1]))
                  if node[0] == "name" else self.value(node, scope) for node in nodes]
        parameters, body = self._version(name, values)
        inside = {}
        for (way, kind, own), value in zip(parameters, values):
            if isinstance(value, str) or kind not in self.types:
                inside[own] = value                         # a texture goes by its name
            else:
                inside[own] = (self._empty(kind) if way == "out"
                               else self._sized(value, SIZES.get(kind)))
        outer = self.names
        self.names = {**outer, **{own: value for own, value in inside.items()
                                  if isinstance(value, str)}}
        result = self._block(body, inside)
        self.names = outer
        for (way, _kind, own), node in zip(parameters, nodes):
            if way != "in":
                self._assign(node, inside[own], scope)
        return result

    def _version(self, name, values):
        """The version whose parameters have the sizes of *values*."""
        best = None
        for version in self.functions[name]:
            kinds = [SIZES.get(kind) for _way, kind, _name in version[0]]
            if len(kinds) != len(values):
                continue
            wrong = sum(isinstance(value, Value) and size != value.size
                        for size, value in zip(kinds, values))
            if best is None or wrong < best[0]:
                best = wrong, version
        if best is None:
            raise NotFound(name)
        return best[1]


def _place(letter):
    place = "xyzw".find(letter)
    return place if place >= 0 else "rgba".index(letter)
