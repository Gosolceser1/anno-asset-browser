"""Anno 117 material parameter declarations (``data/shaders/materials/*.fxm``).

The 117 install ships 23 text ``.fxm`` files in ``shaders.rda``; each declares
one material class (Cloth, ModelCommon, ModelPlant, ModelWater, ...), its
sections and every parameter's type, min, max, default, define and texture
default.  The engine reads this interface from the shipped files; the viewer
must not type those defaults into Python.  This module parses the DSL and
exposes the declarations as a schema keyed by material and parameter name.

A malformed file or unreadable entry is logged as ``NF-MATERIAL-PARAM`` and
skipped; missing defaults stay ``None`` (no substitute value).
"""
from __future__ import annotations

import math
import posixpath
import re
from dataclasses import dataclass, field

import rust_effects

try:
    import debug_tools
except Exception:  # pragma: no cover - the app always has it
    debug_tools = None

MATERIALS_PREFIX = "data/shaders/materials/"


def _log(tag, message, **fields):
    if debug_tools is None:
        return
    try:
        debug_tools.log(tag, message, **fields)
    except Exception:  # noqa: BLE001 - logging must never break a read
        pass


class FxmParseError(ValueError):
    pass


@dataclass(frozen=True)
class Call:
    name: str
    args: tuple


@dataclass(frozen=True)
class MaterialParameter:
    material: str
    section: str
    kind: str
    name: str
    default: object = None
    minimum: object = None
    maximum: object = None
    define: str | None = None
    properties: tuple = ()

    @property
    def is_flag(self):
        return self.kind in {"bool", "define"}


@dataclass
class MaterialDefinition:
    name: str
    path: str = ""
    sections: dict = field(default_factory=dict)   # section -> {name: param}
    parameters: dict = field(default_factory=dict)  # name -> param

    def parameter(self, name):
        return self.parameters.get(name)


@dataclass
class MaterialSchema:
    materials: dict = field(default_factory=dict)   # material -> MaterialDefinition
    paths: tuple = ()
    # 1800 effect path -> ordered template keys {key: default text or None}
    effect_templates: dict = field(default_factory=dict)

    def material(self, name):
        definition = self.materials.get(name)
        if definition is None and not str(name).startswith("m"):
            # Anno 1800's material blocks are named mModelCommon, mCloth, ...
            definition = self.materials.get("m" + str(name))
        return definition

    def parameter(self, material, name):
        definition = self.material(material)
        return definition.parameter(name) if definition is not None else None

    def default(self, material, name):
        param = self.parameter(material, name)
        return param.default if param is not None else None

    def float_default(self, material, name):
        value = self.default(material, name)
        if isinstance(value, bool) or value is None:
            return None
        if isinstance(value, (int, float)):
            return float(value)
        return None

    def int_default(self, material, name):
        value = self.default(material, name)
        if isinstance(value, bool) or value is None:
            return None
        if isinstance(value, int):
            return value
        if isinstance(value, float) and value.is_integer():
            return int(value)
        return None

    def bool_default(self, material, name):
        value = self.default(material, name)
        return value if isinstance(value, bool) else None

    def texture_default(self, material, name):
        value = self.default(material, name)
        return value if isinstance(value, str) else None

    def effect_template(self, effect_path):
        path = str(effect_path or "").replace("\\", "/").lower()
        return self.effect_templates.get(path) or {}


_TOKEN = re.compile(r"""
    (?P<ws>\s+)
  | (?P<line>//[^\n]*)
  | (?P<block>/\*.*?\*/)
  | (?P<string>"(?:\\.|[^"\\])*")
  | (?P<number>[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?)
  | (?P<ident>[A-Za-z_][A-Za-z0-9_]*)
  | (?P<punct>[{},=()\[\]:])
""", re.X | re.S)


def _tokenize(text):
    tokens = []
    pos = 0
    length = len(text)
    while pos < length:
        match = _TOKEN.match(text, pos)
        if match is None:
            if text[pos] in ";\r\n\t ":
                pos += 1
                continue
            raise FxmParseError(f"unexpected character {text[pos]!r} at {pos}")
        pos = match.end()
        kind = match.lastgroup
        if kind in ("ws", "line", "block"):
            continue
        tokens.append((kind, match.group()))
    return tokens


class _Parser:
    def __init__(self, text, path=""):
        self.tokens = _tokenize(text)
        self.index = 0
        self.path = path

    def peek(self):
        return self.tokens[self.index] if self.index < len(self.tokens) else (None, None)

    def take(self):
        token = self.peek()
        if token[0] is None:
            raise FxmParseError("unexpected end of file")
        self.index += 1
        return token

    def expect(self, value):
        kind, token = self.take()
        if token != value:
            raise FxmParseError(f"expected {value!r}, got {token!r} ({kind}) in {self.path}")
        return token

    def ident(self):
        kind, token = self.take()
        if kind != "ident":
            raise FxmParseError(f"expected identifier, got {token!r} in {self.path}")
        return token

    def parse(self):
        schema = MaterialSchema()
        while self.peek()[0] is not None:
            kind, token = self.take()
            if kind == "ident" and token == "material":
                definition = self.parse_material()
                schema.materials[definition.name] = definition
            else:
                raise FxmParseError(f"expected 'material', got {token!r} in {self.path}")
        return schema

    def skip_annotations(self):
        """Skip ``[option: ...]`` / ``[required: ...]`` DSL annotations."""
        while self.peek() == ("punct", "["):
            depth = 0
            while True:
                kind, token = self.take()
                if token == "[":
                    depth += 1
                elif token == "]":
                    depth -= 1
                    if depth == 0:
                        break

    def parse_material(self):
        name = self.ident()
        self.skip_annotations()
        self.expect("{")
        definition = MaterialDefinition(name=name, path=self.path)
        while True:
            self.skip_annotations()
            kind, token = self.peek()
            if kind is None:
                raise FxmParseError(f"missing '}}' closing material {name} in {self.path}")
            if kind == "punct" and token == "}":
                self.take()
                break
            if kind == "ident" and token == "section":
                self.take()
                section = self.ident()
                self.skip_annotations()
                self.expect("{")
                self.parse_section(definition, section)
            else:
                self.parse_parameter(definition, "Common")
        return definition

    def parse_section(self, definition, section):
        while True:
            self.skip_annotations()
            kind, token = self.peek()
            if kind is None:
                raise FxmParseError(f"missing '}}' closing section {section}")
            if kind == "punct" and token == "}":
                self.take()
                return
            self.parse_parameter(definition, section)

    def parse_parameter(self, definition, section):
        kind = self.ident()
        name = self.ident()
        self.skip_annotations()
        self.expect("{")
        properties = self.parse_properties()
        props = dict(properties)
        param = MaterialParameter(
            material=definition.name,
            section=section,
            kind=kind,
            name=name,
            default=props.get("default"),
            minimum=props.get("min"),
            maximum=props.get("max"),
            define=props.get("define") if isinstance(props.get("define"), str)
            else (props.get("define").name if isinstance(props.get("define"), Call) else None),
            properties=tuple(properties),
        )
        definition.parameters[name] = param
        definition.sections.setdefault(section, {})[name] = param

    def parse_properties(self):
        properties = []
        while True:
            self.skip_annotations()
            kind, token = self.peek()
            if kind is None:
                raise FxmParseError("missing '}' closing parameter block")
            if kind == "punct" and token == "}":
                self.take()
                return properties
            if kind == "punct" and token in (",",):
                self.take()
                continue
            key = self.ident()
            self.expect("=")
            value = self.parse_value()
            properties.append((key, value))

    def parse_value(self):
        kind, token = self.peek()
        if kind == "string":
            self.take()
            return bytes(token[1:-1], "utf-8").decode("unicode_escape")
        if kind == "number":
            self.take()
            if any(c in token for c in ".eE"):
                value = float(token)
                return value if math.isfinite(value) else None
            return int(token)
        if kind == "ident":
            self.take()
            if token == "true":
                return True
            if token == "false":
                return False
            if self.peek() == ("punct", "("):
                self.take()
                args = []
                while True:
                    if self.peek() == ("punct", ")"):
                        self.take()
                        break
                    args.append(self.parse_value())
                    if self.peek() == ("punct", ","):
                        self.take()
                call = Call(token, tuple(args))
                if token == "color":
                    # color(r,g,b[,a]) or color(v): keep as tuple of numbers.
                    return tuple(a for a in args if isinstance(a, (int, float)))
                return call
            return token
        raise FxmParseError(f"unexpected value {token!r} in {self.path}")


def parse_fxm(text, path=""):
    """Parse one ``.fxm`` document into a ``MaterialSchema``."""
    return _Parser(text or "", path).parse()


def fxm_paths(entries, prefix=MATERIALS_PREFIX):
    return sorted(str(key) for key in entries
                  if str(key).startswith(prefix) and str(key).endswith(".fxm"))


def load_schema(entries, read_entry, prefix=MATERIALS_PREFIX):
    """Read all shipped ``.fxm`` files through *read_entry* into one schema."""
    schema = MaterialSchema(paths=tuple(fxm_paths(entries, prefix)))
    for path in schema.paths:
        try:
            data = read_entry(path)
        except Exception as exc:  # noqa: BLE001 - reported and skipped
            _log("materials.params", f"cannot read {path}: {exc}",
                 level="WARN", code="NF-MATERIAL-PARAM", path=path)
            continue
        if isinstance(data, (bytes, bytearray, memoryview)):
            text = bytes(data).decode("utf-8", "replace")
        else:
            text = str(data or "")
        if not text.strip():
            _log("materials.params", f"{path} is empty",
                 level="WARN", code="NF-MATERIAL-PARAM", path=path)
            continue
        try:
            parsed = parse_fxm(text, path)
        except FxmParseError as exc:
            _log("materials.params", f"cannot parse {path}: {exc}",
                 level="WARN", code="NF-MATERIAL-PARAM", path=path)
            continue
        schema.materials.update(parsed.materials)
    return schema


# ---------------------------------------------------------------------------
# Anno 1800: material { ... } blocks in the shipped .fx / .fxh sources.
#
# The engine's material manager reads them with the ANTLR grammar literal table
# in Anno1800.exe (lexer literals 0x145f09538..0x145f098b8, decoded in the Old
# project's EngineMaterialVocabulary.cs); the material text is C-preprocessed
# first (sub_1423b03c0: #include/#define/#if...).  Values are read from the
# installed executable and the shipped archive sources; missing ones are
# reported as NF-MATERIAL-PARAM and yield no schema entry.
# ---------------------------------------------------------------------------

FX_FOLDER = "data/shaders/fx/"

# Keyword literal addresses in Anno1800.exe (UTF-32, 0xFFFFFFFF terminated).
_FX_KEYWORD_ADDRESSES = {
    "material": 0x145F095E0,
    "category": 0x145F09780,
    "define": 0x145F09738,
}
_FX_TYPE_ADDRESSES = (
    0x145F09538, 0x145F09548, 0x145F09580, 0x145F095A8,
    0x145F09608, 0x145F09678, 0x145F096A0, 0x145F096C8,
    0x145F096E0, 0x145F09700, 0x145F09718, 0x145F09758,
    0x145F098A0,
)
# Vector/color component suffix literals of sub_141ecd7f0 (.x .y .z .w,
# .r .g .b) in Anno1800.exe (Old EngineMaterialTemplate.cs).
_FX_VECTOR_ADDRESSES = (0x14520DB80, 0x14520DBFC, 0x14520DC00, 0x14520DC04)
_FX_COLOR_ADDRESSES = (0x14520DC08, 0x14520DBBC, 0x14520DBC0)
_FX_KEYWORDS_CACHE = {}


def _fx_read_cstr(executable, address):
    data, _where = executable.read(address, 16)
    if data is None:
        return None
    end = data.find(b"\0")
    if end <= 0:
        return None
    try:
        value = data[:end].decode("ascii")
    except UnicodeDecodeError:
        return None
    return value if value.isprintable() else None


def load_fx_keywords(executable):
    """Read the 1800 material-grammar literals from *executable*, or None."""
    if executable is None:
        _log("materials.params",
             "Anno1800.exe is not open; material grammar literals NOT FOUND",
             level="WARN", code="NF-MATERIAL-PARAM", what="fx.keywords")
        return None
    key = (getattr(executable, "path", ""), id(executable))
    if key in _FX_KEYWORDS_CACHE:
        return _FX_KEYWORDS_CACHE[key]
    values = {}
    for role, address in _FX_KEYWORD_ADDRESSES.items():
        value, reason = executable.utf32_string(address)
        if value is None:
            _log("materials.params",
                 f"material grammar literal {role} at 0x{address:x}: {reason}",
                 level="WARN", code="NF-MATERIAL-PARAM", what="fx.keywords",
                 address=f"0x{address:x}")
            _FX_KEYWORDS_CACHE[key] = None
            return None
        values[role] = value
    types = set()
    for address in _FX_TYPE_ADDRESSES:
        value, reason = executable.utf32_string(address)
        if value is None:
            _log("materials.params",
                 f"material grammar type literal at 0x{address:x}: {reason}",
                 level="WARN", code="NF-MATERIAL-PARAM", what="fx.keywords",
                 address=f"0x{address:x}")
            _FX_KEYWORDS_CACHE[key] = None
            return None
        types.add(value)
    values["types"] = frozenset(types)
    vectors = []
    for address in _FX_VECTOR_ADDRESSES:
        value = _fx_read_cstr(executable, address)
        if value is None:
            _log("materials.params",
                 f"material component literal at 0x{address:x} unreadable",
                 level="WARN", code="NF-MATERIAL-PARAM", what="fx.components")
            _FX_KEYWORDS_CACHE[key] = None
            return None
        vectors.append(value)
    colors = []
    for address in _FX_COLOR_ADDRESSES:
        value = _fx_read_cstr(executable, address)
        if value is None:
            _log("materials.params",
                 f"material color literal at 0x{address:x} unreadable",
                 level="WARN", code="NF-MATERIAL-PARAM", what="fx.components")
            _FX_KEYWORDS_CACHE[key] = None
            return None
        colors.append(value)
    values["vector_suffixes"] = {
        count: tuple(vectors[:count]) for count in range(2, len(vectors) + 1)}
    values["color_suffixes"] = tuple(colors)
    _FX_KEYWORDS_CACHE[key] = values
    return values


def _fx_open_executable(install_root=None):
    import engine_runtime
    root = engine_runtime.installed_root("1800", install_root)
    path = engine_runtime.executable_path("1800", root) if root else None
    if not path:
        return None
    return engine_runtime.GameExecutable.open(path)


def _fx_strip_comment(line):
    cut = len(line)
    for marker in ("//", "/*"):
        index = line.find(marker)
        if 0 <= index < cut:
            cut = index
    return line[:cut]


def _fx_first_word(text):
    end = 0
    while end < len(text) and (text[end].isalnum() or text[end] == "_"):
        end += 1
    return text[:end]


def _fx_join_continuations(source):
    pending = []
    for line in str(source).replace("\r\n", "\n").replace("\r", "\n").split("\n"):
        if line.endswith("\\"):
            pending.append(line[:-1] + " ")
            continue
        pending.append(line)
        yield "".join(pending)
        pending.clear()
    if pending:
        yield "".join(pending)


class _FxCondition:
    """Evaluator of #if expressions in the engine's material preprocessor."""

    def __init__(self, expression, defines):
        self.text = expression.split("//", 1)[0]
        self.position = 0
        self.defines = defines

    def error(self, message):
        raise FxmParseError(message)

    def skip_space(self):
        while (self.position < len(self.text)
               and self.text[self.position].isspace()):
            self.position += 1

    def skip(self, token):
        self.skip_space()
        if self.text.startswith(token, self.position):
            self.position += len(token)
            return True
        return False

    def evaluate(self):
        try:
            return self.or_expr() != 0
        except FxmParseError:
            return False

    def or_expr(self):
        value = self.and_expr()
        while self.skip("||"):
            right = self.and_expr()
            value = 1 if (value != 0 or right != 0) else 0
        return value

    def and_expr(self):
        value = self.compare()
        while self.skip("&&"):
            right = self.compare()
            value = 1 if (value != 0 and right != 0) else 0
        return value

    def compare(self):
        value = self.unary()
        while True:
            if self.skip("=="):
                value = 1 if value == self.unary() else 0
            elif self.skip("!="):
                value = 1 if value != self.unary() else 0
            elif self.skip(">="):
                value = 1 if value >= self.unary() else 0
            elif self.skip("<="):
                value = 1 if value <= self.unary() else 0
            elif self.skip(">"):
                value = 1 if value > self.unary() else 0
            elif self.skip("<"):
                value = 1 if value < self.unary() else 0
            else:
                return value

    def unary(self):
        if self.skip("!"):
            return 0 if self.unary() != 0 else 1
        if self.skip("("):
            inner = self.or_expr()
            self.skip(")")
            return inner
        self.skip_space()
        word = _fx_first_word(self.text[self.position:])
        if not word:
            self.error("missing operand")
        self.position += len(word)
        if word == "defined":
            paren = self.skip("(")
            self.skip_space()
            name = _fx_first_word(self.text[self.position:])
            self.position += len(name)
            if paren:
                self.skip(")")
            return 1 if name in self.defines else 0
        try:
            return int(word)
        except ValueError:
            raw = self.defines.get(word)
            try:
                return int(raw) if raw is not None else 0
            except ValueError:
                return 0


_FX_BLOCK_COMMENT = re.compile(r"/\*.*?\*/", re.S)


def _fx_source_lines(source):
    """*source* with block comments blanked (their newlines kept) and
    backslash continuations joined, as a list of lines."""
    # C removes block comments before directive processing; a commented-out
    # #else/#endif in prop_terrain_object.fxh otherwise breaks the #if stack.
    source = _FX_BLOCK_COMMENT.sub(lambda found: "\n" * found.group(0).count("\n"), source)
    return list(_fx_join_continuations(source))


def _fx_include_target(rest):
    """What an #include names; *rest*: what follows the word."""
    open_at = min([i for i in (rest.find("\""), rest.find("<")) if i >= 0] or [-1])
    if open_at < 0:
        return rest
    closers = [i for i in (rest.find("\"", open_at + 1), rest.find(">", open_at + 1))
               if i > open_at]
    return rest[open_at + 1:closers[0]] if closers else rest[open_at + 1:]


_FX_INCLUDE = re.compile(r"#[ \t]*include\b([^\r\n]*)")


def _fx_with_includes(paths, read_source, resolve_include):
    """``({path: text}, {(file, target): path})`` of *paths* and all they include, whatever
    their conditions say; a file that is not there has no text."""
    files, includes, open_paths = {}, {}, list(paths)
    while open_paths:
        path = open_paths.pop()
        source = None if path in files else read_source(path)
        if source is None:
            continue
        files[path] = source
        for found in _FX_INCLUDE.finditer(source):
            target = _fx_include_target(_fx_strip_comment(found.group(1)).strip())
            resolved = includes[path, target] = resolve_include(path, target)
            open_paths.append(resolved)
    return files, includes


def _fx_materials_of(paths, read_source, resolve_include, keywords):
    """``(path, entries, problems)`` of each effect of *paths* that is there."""
    paths = [path for path in paths if read_source(path)]
    found = rust_effects.read(
        lambda: _fx_with_includes(paths, read_source, resolve_include), paths, keywords)
    if found is not None:
        yield from ((path, *told) for path, told in zip(paths, found))
        return
    prepared = {}
    for path in paths:
        source, output, problems = read_source(path), [], []
        _fx_preprocess(path, source, read_source, resolve_include, {},
                       output, problems, prepared=prepared)
        entries, more = parse_fx_materials("\n".join(output), keywords, path)
        yield path, entries, problems + more


def _fx_preprocess(path, source, read_source, resolve_include, defines,
                   output, problems, depth=0, prepared=None):
    """*prepared* ({path: lines}) keeps each file's comment strip and line
    join for later includes of the same file in this schema load (an include
    such as functions.fxh is preprocessed once per effect, 89 effects)."""
    if depth > 64:
        problems.append(f"{path}: include depth limit")
        return
    if prepared is None:
        lines = _fx_source_lines(source)
    else:
        lines = prepared.get(path)
        if lines is None or lines[0] is not source:
            lines = prepared[path] = (source, _fx_source_lines(source))
        lines = lines[1]
    stack = []  # (taking, taken, parent)

    def live():
        if not stack:
            return True
        taking, _taken, parent = stack[-1]
        return taking and parent

    for raw_line in lines:
        line = raw_line.lstrip()
        if not line.startswith("#"):
            if live():
                output.append(raw_line)
            continue
        directive = _fx_strip_comment(line[1:]).lstrip()
        word = _fx_first_word(directive)
        rest = directive[len(word):].strip()
        if word in ("ifdef", "ifndef"):
            parent = live()
            value = (rest.split()[0] in defines if rest.split() else False)
            value = value if word == "ifdef" else not value
            stack.append((value, value, parent))
        elif word == "if":
            parent = live()
            value = parent and _FxCondition(rest, defines).evaluate()
            stack.append((value, value, parent))
        elif word == "elif":
            if not stack:
                problems.append(f"{path}: #elif without #if")
                continue
            _taking, taken, parent = stack.pop()
            value = (not taken and parent
                     and _FxCondition(rest, defines).evaluate())
            stack.append((value, taken or value, parent))
        elif word == "else":
            if not stack:
                problems.append(f"{path}: #else without #if")
                continue
            _taking, taken, parent = stack.pop()
            stack.append((not taken, True, parent))
        elif word == "endif":
            if not stack:
                problems.append(f"{path}: #endif without #if")
            else:
                stack.pop()
        elif word == "define" and live():
            name = _fx_first_word(rest)
            if name:
                defines[name] = rest[len(name):].strip()
        elif word == "undef" and live():
            defines.pop(_fx_first_word(rest), None)
        elif word == "include" and live():
            target = _fx_include_target(rest)
            resolved = resolve_include(path, target)
            included = read_source(resolved) if resolved else None
            if included is None:
                problems.append(f"{path}: #include \"{target}\" not found")
                continue
            _fx_preprocess(resolved, included, read_source, resolve_include,
                           defines, output, problems, depth + 1, prepared)
    if stack:
        problems.append(f"{path}: unclosed #if/#ifdef/#ifndef")


def preprocessed(text, switches=()):
    """HLSL *text* with only the branches that the defined *switches* leave;
    its includes are not followed."""
    lines = []
    _fx_preprocess("", text.replace("\r", ""), lambda _path: None, lambda _path, _target: None,
                   dict.fromkeys(switches, "1"), lines, [])
    return "\n".join(lines)


# One pass of the scanner below: group 1 is a token, an empty group 1 is
# whitespace or a comment. Same rules: "//" to the end of the line, "/*" to
# "*/" (or the end), a quoted string to the next quote (or the end), a run of
# \w or "." (str.isalnum or "_" or "."), "-" followed by a digit and its run,
# else one character.
_FX_TOKEN = re.compile(
    r'\s+|//[^\n]*\n?|/\*.*?(?:\*/|\Z)'
    r'|("[^"]*(?:"|\Z)|[\w.]+|-(?=\d)[\w.]+|.)', re.S)


def _fx_tokenize(text):
    """Tokens of a preprocessed effect source (regex scanner; the same
    tokens as the per-character loop _fx_tokenize_chars, about 10x faster)."""
    return [token for token in _FX_TOKEN.findall(text) if token]


def _fx_tokenize_chars(text):
    tokens = []
    i = 0
    length = len(text)
    while i < length:
        ch = text[i]
        if ch.isspace():
            i += 1
            continue
        if ch == "/" and i + 1 < length and text[i + 1] == "/":
            end = text.find("\n", i + 2)
            i = length if end < 0 else end + 1
            continue
        if ch == "/" and i + 1 < length and text[i + 1] == "*":
            end = text.find("*/", i + 2)
            i = length if end < 0 else end + 2
            continue
        if ch == '"':
            end = text.find('"', i + 1)
            if end < 0:
                end = length - 1
            tokens.append(text[i:end + 1])
            i = end + 1
            continue
        if ch.isalnum() or ch in "_.":
            start = i
            i += 1
            while i < length and (text[i].isalnum() or text[i] in "_."):
                i += 1
            tokens.append(text[start:i])
            continue
        if ch == "-" and i + 1 < length and text[i + 1].isdigit():
            start = i
            i += 1
            while i < length and (text[i].isalnum() or text[i] in "_."):
                i += 1
            tokens.append(text[start:i])
            continue
        tokens.append(ch)
        i += 1
    return tokens


def _fx_read_fields(tokens, index, fields):
    while index < len(tokens) and tokens[index] != "}":
        if tokens[index] == ",":
            index += 1
            continue
        key = tokens[index]
        index += 1
        if index < len(tokens) and tokens[index] == "=":
            index += 1
            value = []
            depth = 0
            while index < len(tokens) and not (
                    depth == 0 and tokens[index] in (",", "}")):
                if tokens[index] == "(":
                    depth += 1
                elif tokens[index] == ")":
                    depth -= 1
                value.append(tokens[index])
                index += 1
            fields[key] = "".join(value).strip('"')
    return index + 1


def parse_fx_materials(text, keywords, path=""):
    """Material entries of one preprocessed 1800 effect source.

    Returns ``(entries, problems)`` where each entry is
    ``(kind, name, fields, material)`` in source order.
    """
    tokens = _fx_tokenize(text or "")
    entries = []
    problems = []
    i = 0
    while i < len(tokens):
        if (tokens[i] != keywords["material"] or i + 2 >= len(tokens)
                or tokens[i + 2] != "{"):
            i += 1
            continue
        material = tokens[i + 1]
        j = i + 3
        while j < len(tokens) and tokens[j] != "}":
            head = tokens[j]
            if head == ";":
                j += 1
                continue
            if head == keywords["category"] and j + 1 < len(tokens):
                entries.append(("category", tokens[j + 1], {}, material))
                j += 2
                continue
            if ((head == keywords["define"]
                 or head in keywords["types"]) and j + 1 < len(tokens)):
                name = tokens[j + 1]
                fields = {}
                j += 2
                if j < len(tokens) and tokens[j] == "{":
                    j = _fx_read_fields(tokens, j + 1, fields)
                kind = "define" if head == keywords["define"] else head
                entries.append((kind, name, fields, material))
                continue
            problems.append(f"{path}: material {material}: unexpected token {head!r}")
            j += 1
        i = j
    return entries, problems


def _fx_default_value(raw):
    text = (raw or "").strip()
    if not text:
        return None
    if text.lower() == "true":
        return True
    if text.lower() == "false":
        return False
    if text.startswith('"') and text.endswith('"') and len(text) >= 2:
        return text[1:-1]
    call = re.match(r"^([A-Za-z_]\w*)\s*\((.*)\)$", text, re.S)
    if call:
        name = call.group(1)
        args = []
        for part in call.group(2).split(","):
            part = part.strip()
            if not part:
                continue
            try:
                number = float(part)
            except ValueError:
                args.append(part)
            else:
                args.append(number)
        if name == "color":
            return tuple(a for a in args if isinstance(a, (int, float)))
        return Call(name, tuple(args))
    try:
        if re.match(r"^[-+]?\d+$", text):
            return int(text)
        return float(text)
    except ValueError:
        return text


def _fx_properties(entry):
    kind, name, fields, _material = entry
    props = []
    for key, raw in fields.items():
        if key in ("min", "max", "default"):
            value = _fx_default_value(raw)
        elif key == "type":
            value = raw.strip().lower()
        else:
            value = raw
        props.append((key, value))
    return props


def _fx_scalar_default(raw):
    if raw is None:
        return None
    value = str(raw).strip()
    if value.lower() == "true":
        return "1"
    if value.lower() == "false":
        return "0"
    if value.startswith('"') and value.endswith('"') and len(value) >= 2:
        return value[1:-1]
    return value


def _fx_default_arguments(raw):
    value = str(raw).strip()
    open_at = value.find("(")
    close_at = value.rfind(")")
    if open_at < 0 or close_at <= open_at:
        return [_fx_scalar_default(value)]
    inner = value[open_at + 1:close_at]
    return [_fx_scalar_default(part.strip())
            for part in inner.split(",") if part.strip()]


def _fx_template_keys(entries, keywords):
    """Ordered template key -> default text (components split as the engine
    property reader sub_141ecd7f0 reads them)."""
    template = {}
    vectors = keywords.get("vector_suffixes") or {}
    colors = keywords.get("color_suffixes") or ()
    for kind, name, fields, _material in entries:
        if kind == "category":
            continue
        raw = fields.get("default")
        suffixes = ()
        if kind == "color":
            suffixes = tuple(colors)
        elif kind.startswith(("float", "int")) and kind[-1:] in "234":
            suffixes = tuple(vectors.get(int(kind[-1]), ()))
        if not suffixes:
            template[name] = _fx_scalar_default(raw)
            continue
        arguments = None if raw is None else _fx_default_arguments(raw)
        for index, suffix in enumerate(suffixes):
            if arguments is None:
                value = None
            elif len(arguments) == 1:
                value = arguments[0]
            elif index < len(arguments):
                value = arguments[index]
            else:
                value = None
            template[name + suffix] = value
    return template


def _fx_definitions(entries, path):
    definitions = {}
    for entry in entries:
        kind, name, fields, material = entry
        if kind == "category":
            continue
        props = _fx_properties(entry)
        values = dict(props)
        definition = definitions.setdefault(material, MaterialDefinition(
            name=material, path=path))
        parameter = MaterialParameter(
            material=material,
            section="Common",
            kind=kind,
            name=name,
            default=values.get("default"),
            minimum=values.get("min"),
            maximum=values.get("max"),
            define=values.get("define") if isinstance(values.get("define"), str)
            else None,
            properties=tuple(props),
        )
        definition.parameters[name] = parameter
        definition.sections.setdefault("Common", {})[name] = parameter
    return definitions


def _effect_material(text, keywords, path):
    """Parse a preprocessed source into MaterialDefinitions keyed by name."""
    entries, problems = parse_fx_materials(text, keywords, path)
    return _fx_definitions(entries, path), problems


def load_fx_schema(entries, read_entry, game="1800", keywords=None,
                   executable=None, install_root=None):
    """Read the 1800 shipped .fx material declarations into a MaterialSchema."""
    schema = MaterialSchema()
    if keywords is None:
        if executable is None:
            executable = _fx_open_executable(install_root)
        keywords = load_fx_keywords(executable)
    if keywords is None:
        return schema
    source_cache = {}

    def read_source(path):
        if path in source_cache:
            return source_cache[path]
        try:
            data = read_entry(path)
        except Exception:  # noqa: BLE001 - reported as missing include/file
            data = None
        if isinstance(data, (bytes, bytearray, memoryview)):
            text = bytes(data).decode("utf-8", "replace")
        else:
            text = str(data or "")
        source_cache[path] = text or None
        return source_cache[path]

    def resolve_include(from_path, target):
        directory = posixpath.dirname(from_path)
        resolved = posixpath.normpath(posixpath.join(directory, target.replace("\\", "/")))
        return resolved.lower()

    paths = sorted(str(key) for key in entries
                   if str(key).startswith(FX_FOLDER) and str(key).endswith(".fx"))
    schema.paths = tuple(paths)
    for path, entries_parsed, problems in _fx_materials_of(
            paths, read_source, resolve_include, keywords):
        definitions = _fx_definitions(entries_parsed, path)
        schema.effect_templates[path.lower()] = _fx_template_keys(
            entries_parsed, keywords)
        if problems:
            _log("materials.params",
                 f"{path}: {len(problems)} material grammar issue(s): "
                 + "; ".join(problems[:3]),
                 level="WARN", code="NF-MATERIAL-PARAM", path=path,
                 problems=problems[:10])
        for name, definition in definitions.items():
            existing = schema.materials.get(name)
            if existing is None:
                schema.materials[name] = definition
            else:
                for param_name, parameter in definition.parameters.items():
                    existing.parameters.setdefault(param_name, parameter)
                    existing.sections.setdefault("Common", {}).setdefault(
                        param_name, parameter)
    return schema
