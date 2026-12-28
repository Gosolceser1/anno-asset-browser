"""What can be left out of a picture for a moment, to see what it costs.

A profiler tells where the time goes, not what would be won: with the card as the limit, less
work for Python wins nothing. So the bottleneck finder leaves one thing out at a time.
"""
from __future__ import annotations

import time
from typing import Callable, NamedTuple

import model_triangles
import shared_geometry


SLOWER = 0.002          # seconds


class Try(NamedTuple):
    name: str           # what is left out
    out: Callable       # leaves it out; gives back what puts it in again


def tries(viewer):
    """Those that *viewer*'s picture has something of."""
    renderer, model = viewer._gl, viewer.model
    found = [Try("a quarter of the pixels", lambda: _put(
        renderer.gl, "client_size", _halved(renderer.gl.client_size)))]
    if getattr(viewer.animation, "is_package", False):
        found.append(Try("working out people and moving parts",
                         lambda: _put(viewer, "_show_pose", _nothing)))
    walking = walking_materials(model)
    if walking:
        found.append(Try("drawing the people who walk", lambda: _put(
            viewer, "hidden_materials", set(viewer.hidden_materials) | walking)))
    for name, *methods in (("sun shadow", "_update_shadow_map"),
                           ("lamp shadows", "_update_lamp_shadows"),
                           ("darker corners", "_update_occlusion", "_update_contact_shadows")):
        if all(hasattr(renderer, method) for method in methods):
            found.append(Try(name, _all(renderer, methods)))
    particles = getattr(renderer, "_particles", None)
    if particles is not None and particles.has_effects():
        found.append(Try("smoke, fire and other effects",
                         lambda: _put(particles, "draw", _nothing)))
    if viewer._has_cloth():
        found.append(Try("moving cloth", lambda: _put(viewer, "_step_cloth", _nothing)))
    switches = [("smooth edges", viewer.edge_smoothing)]
    if viewer.show_exploded.get():
        switches += [("names and lines", viewer.show_part_names),
                     ("dust and chips", viewer.show_dust)]
    found += [Try(name, _switch_off(variable)) for name, variable in switches if variable.get()]
    return found


def slower(viewer, seconds=SLOWER):
    """Python works *seconds* longer for each picture. If the pictures then come as much later,
    less work for Python brings them earlier; if not, something else holds them up."""
    def out():
        draws = viewer._render_gpu_frame

        def drawn():
            until = time.perf_counter() + seconds
            while time.perf_counter() < until:
                pass
            return draws()
        return _put(viewer, "_render_gpu_frame", drawn)
    return Try("Python works longer", out)


def walking_materials(model):
    """The materials that the feedback actors of *model* wear."""
    skin = getattr(model, "skin", None)
    actors = getattr(skin, "actor_slots", None)
    corners = getattr(model, "vertex_skin", None)
    if not actors or not corners:
        return set()

    def walks(triangle):
        return any(joint in actors for joint, share in zip(*corners[triangle * 3]) if share > 0)

    found = {model_triangles.material_at(model, run.source)
             for run in model.shared_runs if walks(run.start)}
    for start, stop in shared_geometry.own_ranges(model):
        found |= {material for material, first, _last
                  in model_triangles.between(model, start, stop) if walks(first)}
    return found


def _nothing(*_args, **_more):
    return None


def _put(owner, name, value):
    """Give *owner* another *name*; what takes that back."""
    had, own = name in owner.__dict__, owner.__dict__.get(name)
    setattr(owner, name, value)

    def back():
        if had:
            setattr(owner, name, own)
        else:
            delattr(owner, name)
    return back


def _all(owner, names):
    def out():
        backs = [_put(owner, name, _nothing) for name in names]
        return lambda: [back() for back in backs]
    return out


def _switch_off(variable):
    def out():
        variable.set(False)
        return lambda: variable.set(True)
    return out


def _halved(size):
    return lambda: tuple(max(8, side // 2) for side in size())
