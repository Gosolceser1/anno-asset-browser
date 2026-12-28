"""The parts of a large object, found by a second Python.

Taking the Hippodrome apart is six seconds of work. As a thread of the viewer it took
eighteen, and all that time every picture had to wait for its turn with the interpreter. A
process of its own has its own. It gets what the pieces depend on, the bare geometry and a
few tables but no textures, in pieces small enough that the picture does not notice.

This is the viewer's own; the games have no exploded view.
"""
from __future__ import annotations

import os
import pickle
import subprocess
import sys

import cut_edges
import exploded_labels
import gl_exploded
import model_parts
import model_triangles
import quick_load
import shared_geometry
import texture_facts
import view_state
from model_triangles import batches
from moving_pieces import MovingPieces

LEAST = 100_000         # triangles; fewer are done before a process has started
AT_ONCE = 500           # so many rows or blocks go over at a time
# What the pieces, their names and their cuts are made from, besides the triangles.
PLAIN = ("terrain_cutouts", "part_hosts", "corner_grounds")
BY_ROW = ("material_info", "part_ways")
LISTS = ("part_runs", "shared_runs")
_HERE = os.path.dirname(os.path.abspath(__file__))


class Bare:
    """What a GlbModel has of that."""

    def __init__(self):
        self.surface = model_triangles.Surface()
        self.vertex_skin = shared_geometry.CornerSkins()
        self.skin = None        # whether it has one is all that is asked

    @property
    def triangles(self):
        return self.surface.view("triangles")


def found_in(model, bones, direction, yaw):
    """The MovingPieces of *model* that opens in *direction* for a camera turned by *yaw*, its
    gl_exploded.Numbers, its exploded_labels.Names, its cut_edges and its texture_facts.areas,
    one after the other; None alone for one without parts."""
    split = model_parts.split(model, bones)
    if split is not None:
        split.triangles_by_piece        # the dust asks for them when the pieces fly
        split.things.triangles_of(0)    # and the first click for what these are found by
    yield split and MovingPieces(split, direction, yaw=yaw)
    if split is not None:
        yield gl_exploded.numbers(model, split.piece_of, split.things, split.copies)
        yield exploded_labels.names_of(model, split)
        yield cut_edges.of(model, split)
        yield texture_facts.areas(model)


class Search:
    """The way to the parts of one model."""

    def __init__(self):
        self._process, self._stopped = None, False

    def find(self, model, bones, direction, yaw, failed=None):
        """``found_in`` of all this as a list, None when it was stopped; *model* itself is told
        the last of it. Where no process can do it, it is done here; *failed* is told why."""
        found = self._find(model, bones, direction, yaw, failed)
        if found and found[0] is not None:
            texture_facts.know(model, found.pop())
        return found

    def _find(self, model, bones, direction, yaw, failed):
        surface = getattr(model, "surface", None)
        # The Hippodrome's process takes 1.5 GB, 750 bytes a triangle.
        if (isinstance(surface, model_triangles.Surface) and len(surface) >= LEAST
                and view_state.room_for(len(surface))):
            try:
                return self._from_process(model, bones, direction, yaw)
            except Exception as exc:  # noqa: BLE001 - then it is done here
                if not self._stopped and failed is not None:
                    failed(exc)
            finally:
                self._end()
        return None if self._stopped else list(found_in(model, bones, direction, yaw))

    def stop(self):
        """Nobody waits for it any more."""
        self._stopped = True
        process = self._process
        if process is not None:
            process.kill()

    def _from_process(self, model, bones, direction, yaw):
        self._process = process = _started()
        if self._stopped:
            process.kill()
        send = pickle.Pickler(process.stdin, pickle.HIGHEST_PROTOCOL).dump
        for message in _told(model, bones):
            send(message)
        send((direction, yaw))
        process.stdin.flush()
        take, found = pickle.Unpickler(process.stdout).load, []
        while (message := take())[0] == "found":
            found.append(message[1])
        if message[0] != "done":
            raise RuntimeError(message[1])
        return found

    def _end(self):
        process, self._process = self._process, None
        if process is None:
            return
        process.kill()
        process.wait()
        for pipe in (process.stdin, process.stdout):
            try:
                pipe.close()
            except OSError:
                pass        # it was gone before all was written


def _started():
    python = sys.executable
    if os.path.basename(python).lower() == "pythonw.exe":
        console = os.path.join(os.path.dirname(python), "python.exe")
        python = console if os.path.exists(console) else python
    flags = (getattr(subprocess, "CREATE_NO_WINDOW", 0)
             | getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0))
    return subprocess.Popen(
        [python, "-I", "-c", f"import sys; sys.path.insert(0, {_HERE!r}); "
         "import parts_worker; parts_worker.serve()"],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        creationflags=flags)


def _told(model, bones):
    """The messages that ``_heard`` makes a Bare of."""
    for name in PLAIN:
        if hasattr(model, name):
            yield "set", name, getattr(model, name)
    yield "set", "skin", getattr(model, "skin", None) is not None or None
    for name in BY_ROW:
        rows = getattr(model, name, None)
        if rows is not None:
            yield "set", name, {}
            for some in batches(rows.items(), AT_ONCE // 10):
                yield "rows", name, some
    for name in LISTS:
        rows = getattr(model, name, None)
        if rows is not None:
            yield "set", name, []
            for some in batches(rows, AT_ONCE):
                yield "more", name, some
    for some in model.surface.bare(AT_ONCE):
        yield "blocks", None, some
    skins = getattr(model, "vertex_skin", None)
    if isinstance(skins, shared_geometry.CornerSkins):
        for step in skins.told(AT_ONCE):
            yield "skins", None, step
    elif skins is not None:
        yield "set", "vertex_skin", skins
    if bones:
        for some in batches(bones, AT_ONCE):
            yield "bones", None, some
    yield "done", None, None


def _heard(take):
    """``(Bare, bones)`` from the messages that *take* gives."""
    model, bones, records = Bare(), [], []
    while True:
        kind, name, value = take()
        if kind == "set":
            setattr(model, name, value)
        elif kind == "rows":
            getattr(model, name).update(value)
        elif kind == "more":
            getattr(model, name).extend(value)
        elif kind == "blocks":
            model.surface.take(value)
        elif kind == "skins":
            model.vertex_skin.hear(value, records)
        elif kind == "bones":
            bones.extend(value)
        else:
            return model, bones or None


def serve():
    """The other process: one model in, its parts out."""
    out, sys.stdout = sys.stdout.buffer, sys.stderr     # what somebody prints is no answer
    send = pickle.Pickler(out, pickle.HIGHEST_PROTOCOL)
    with quick_load.undisturbed():
        try:
            take = pickle.Unpickler(sys.stdin.buffer).load
            for found in found_in(*_heard(take), *take()):
                send.dump(("found", found))
                out.flush()
            send.dump(("done", None))
        except Exception as exc:  # noqa: BLE001 - the viewer tells it, and tries itself
            send.dump(("error", f"{type(exc).__name__}: {exc}"))
        out.flush()
    os._exit(0)         # to take a million objects apart first would be for nothing
