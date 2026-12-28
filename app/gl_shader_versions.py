"""The versions of the scene shader, one for each family of materials.

A graphics card allows a shader 32 textures, and all materials together need
as many. The scene's fragment shader is one text; what only blended ground,
only water or only rocks need stands between ``#ifdef GROUND``, ``#ifdef WATER``
or ``#ifdef STONE`` and ``#endif``. Each version is that text with its own parts only.

``SharedSettings`` brings what a whole frame has in common (camera, light,
shadow) to every version.
"""
from __future__ import annotations

import re
from collections import Counter
from contextlib import contextmanager

SURFACE = "surface"     # models, glass, decals, lines and everything flat
GROUND = "ground"       # SPLAT_MAP_ENABLED: up to four layers and their normals
WATER = "water"         # model_water.fx
STONE = "stone"         # rocks in the landscape's stone (terrain_stone_1800)
VERSIONS = (SURFACE, GROUND, WATER, STONE)
TABLE = "table"         # SURFACE with its materials in a buffer (gl_material_table)
WATER_KIND = 1          # gl_viewer.shader_kind

_WORD = re.compile(r"\w+")
_COMMENT = re.compile(r"//[^\n]*")
_PART = re.compile(r"^#ifdef (GROUND|WATER|STONE)\n(.*?)(?:^#else\n(.*?))?^#endif\n", re.M | re.S)


def source(text, version):
    """The shader *text* with the parts of *version* only."""
    return _PART.sub(
        lambda part: part[2] if part[1].lower() == version else part[3] or "", text)


def version_for(kind, has_splat, flat, stone=None):
    """The version that draws a material of *kind*; *flat*: in one colour."""
    if kind == WATER_KIND and not flat:
        return WATER
    if stone and not flat:
        return STONE
    return GROUND if has_splat else SURFACE


def used_names(sources):
    """The names that shader *sources* do more with than declare them."""
    found = set()
    for text in sources:
        words = Counter(_WORD.findall(_COMMENT.sub("", text)))
        found.update(word for word, times in words.items() if times > 1)
    return found


class Location(int):
    """A uniform's place in one program (-1: it has none), with its name."""

    def __new__(cls, place, name):
        made = super().__new__(cls, place)
        made.name = name
        return made


def locations(gl, program, names):
    """``{name: Location}`` of *names* in *program*."""
    return {name: Location(gl.glGetUniformLocation(program, name.encode()), name)
            for name in names}


class SharedSettings:
    """The uniforms that all versions have in common, by name.

    ``recording`` notes the uniforms set meanwhile, also those the current
    program lacks; ``give`` sets them in another program once it is used.
    """

    FUNCTIONS = ("glUniform1i", "glUniform1f", "glUniform2i", "glUniform2f", "glUniform3f",
                 "glUniform4f", "glUniform1fv", "glUniform2fv", "glUniform3fv", "glUniform4fv",
                 "glUniform2iv", "glUniform3i", "glUniform4uiv", "glUniformMatrix3fv",
                 "glUniformMatrix4fv")

    def __init__(self):
        self._settings = {}     # name -> (GL function, arguments after the location)
        self._state = 0         # counts the recordings
        self._given = {}        # program -> the state it has

    @contextmanager
    def recording(self, gl):
        """Note every uniform set through *gl*, by whoever holds it. Lists
        are noted by reference: pass a new one each time."""
        original = {name: getattr(gl, name) for name in self.FUNCTIONS if hasattr(gl, name)}
        for name, function in original.items():
            setattr(gl, name, self._noting(function))
        try:
            yield
        finally:
            for name, function in original.items():
                setattr(gl, name, function)
            self._state += 1

    def _noting(self, function):
        def uniform(location, *arguments):
            function(location, *arguments)
            name = getattr(location, "name", None)
            if name is not None:
                self._settings[name] = (function, arguments)
        return uniform

    def give(self, program, places):
        """Set in *program*, the current one, what changed since its last use."""
        if self._given.get(program) == self._state:
            return
        for name, (function, arguments) in self._settings.items():
            place = places.get(name, -1)
            if place >= 0:
                function(place, *arguments)
        self._given[program] = self._state
