"""Sends the graphics card only the material settings that change.

Drawing one block takes about a hundred settings (uniforms and textures), and
most equal those of the block drawn before. The first time a material is drawn
its settings are sent as usual and written down; later only the differences to
the previous material are sent.

The settings themselves stay where they are made (gl_viewer): this module only
compares them. A setting that changes with time must not be made inside a
recorded function.
"""
from __future__ import annotations

UNIFORMS = ("glUniform1i", "glUniform1f", "glUniform2f", "glUniform3f", "glUniform4f")
# Differences are kept per pair of neighbours. The order of blended blocks
# follows the camera, so there can be many pairs: start again at this many a material.
PAIRS_PER_MATERIAL = 8


class _Recorder:
    """Stands in for the GL functions: passes every call on and writes down
    the uniforms and texture bindings."""

    def __init__(self, gl, texture0):
        self._gl = gl
        self._texture0 = texture0
        self.unit = texture0
        self.settings = {}
        for name in UNIFORMS:
            setattr(self, name, self._uniform(name))

    def __getattr__(self, name):
        return getattr(self._gl, name)

    def _uniform(self, name):
        send, settings = getattr(self._gl, name), self.settings

        def uniform(location, *values):
            send(location, *values)
            if location >= 0:       # -1: the program has no such uniform
                settings[location] = (send, (location, *values))
        return uniform

    def glActiveTexture(self, unit):
        self._gl.glActiveTexture(unit)
        self.unit = unit

    def glBindTexture(self, target, texture):
        self._gl.glBindTexture(target, texture)
        self.settings["texture", self.unit, target] = (
            self._gl.glBindTexture, (target, texture))


class MaterialStates:
    """The recorded settings of one program's materials."""

    def __init__(self, texture0):
        self.texture0 = texture0
        self.stamp = None
        self.activate = None    # glActiveTexture
        self.clear()

    def clear(self):
        """Forget all materials: their textures or values may be others now."""
        self.recorded = {}      # key -> (settings, what set_up returned)
        self.changes = {}       # (key before, key) -> [(function, arguments)]
        self.groups = None      # (what they were made for, depth_groups.Groups)
        if self.__dict__.get("bundles", (None, None))[1] is not None:
            self.bundles[1].destroy()
        if self.__dict__.get("table") is not None:
            self.table.table.destroy()
        self.table = None           # what GLMeshRenderer._make_table made of the run
        self.bundles = None, None   # (what they were made for, gl_bundles.Bundles of those)
        self.before = None

    def begin(self, stamp):
        """Start a run of blocks. Other code may have set anything since the
        last one, so the first block sends everything. *stamp*: what all the
        settings depend on besides their key."""
        self.before = None
        if stamp != self.stamp:
            self.clear()
            self.stamp = stamp

    def forget_current(self):
        """Something else bound a texture in the middle of a run."""
        self.before = None

    def apply(self, owner, key, set_up):
        """Make the settings that ``set_up()`` makes through ``owner.gl``;
        returns what it returned. Texture unit 0 is active afterwards."""
        found = self.recorded.get(key)
        if found is None:
            return self._record(owner, key, set_up)
        if self.before != key:
            changes = self.changes.get((self.before, key))
            if changes is None:
                changes = self._changes_to(key)
            for send, arguments in changes:
                send(*arguments)
            self.before = key
        return found[1]

    def _record(self, owner, key, set_up):
        gl = owner.gl
        self.before = None          # in case set_up fails half way
        self.activate = gl.glActiveTexture
        recorder = owner.gl = _Recorder(gl, self.texture0)
        try:
            result = set_up()
        finally:
            owner.gl = gl
        gl.glActiveTexture(self.texture0)
        self.recorded[key] = (recorder.settings, result)
        self.before = key
        return result

    def _changes_to(self, key):
        """What to send for *key* after the block drawn before."""
        settings = self.recorded[key][0]
        old = self.recorded[self.before][0] if self.before is not None else {}
        changes, bound = [], False
        for name, setting in settings.items():
            if name in old and old[name][1] == setting[1]:
                continue
            if isinstance(name, tuple):
                changes.append((self.activate, (name[1],)))
                bound = True
            changes.append(setting)
        if bound:
            changes.append((self.activate, (self.texture0,)))
        if len(self.changes) >= PAIRS_PER_MATERIAL * len(self.recorded):
            self.changes.clear()
        self.changes[self.before, key] = changes
        return changes
