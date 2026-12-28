"""Uniform locations of a program, asked for when first needed."""


class Locations(dict):
    """Name -> location, asked for once (-1: not used)."""

    def __init__(self, gl, program):
        super().__init__()
        self.gl, self.program = gl, program

    def __missing__(self, name):
        self[name] = self.gl.glGetUniformLocation(self.program, name.encode("ascii"))
        return self[name]

    def get(self, name, _default=-1):
        """dict.get would not ask for a name it has not seen."""
        return self[name]


class Sent:
    """What uniforms were last set to: a program keeps them, so the same again is not
    sent. A name that is set through this must never be set in another way."""

    def __init__(self):
        self._programs = {}     # id of the locations -> (they, name -> values)

    def to(self, loc):
        """``put(name, send, *values)`` for the program with the locations *loc*, which
        is the current one; *send* is the gl call for one value, or several."""
        known = self._programs.setdefault(id(loc), (loc, {}))[1]

        def put(name, send, *values):
            if known.get(name) != values:
                send(loc[name], *values)
                known[name] = values
        return put
