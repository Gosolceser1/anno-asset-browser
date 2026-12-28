"""What the user set up in one 3D view, carried into the view that replaces it.

A LOD, sequence, game state or scene change makes a new viewer for the same
asset. Everything the user chose in the old one goes along: the camera with
the point it turns about, the clock, the display choices, and the hidden and
selected parts, which are found again by their names because another LOD
numbers its materials differently.
"""
from __future__ import annotations

import ctypes
import time
from dataclasses import dataclass, replace

import crowd_start

CAMERA = ("yaw", "pitch", "zoom", "pan", "center", "radius",
          "_base_zoom", "_projection_bounds", "_initial_fit_done", "_last_fit_size",
          "_outline", "_framed_radius", "_aside")
# Tk variables of the viewer, and the method to call when one was changed.
SWITCHES = {"perspective": "_on_projection", "wireframe": "_on_wireframe",
            "show_overlays": "", "back_faces": "", "edge_smoothing": "", "post_fx": "",
            "v_sync": "_on_v_sync", "show_speed": "_on_speed_line",
            "face_orientation": "", "show_bones": "_on_bones", "show_ifo": "_on_ifo",
            "show_outliner": "_on_outliner", "show_ground": "_on_ground_shown",
            "show_part_names": "", "show_part_facts": "", "show_parts_tree": "",
            "show_dust": "", "film_camera": ""}

BYTES_PER_TRIANGLE = 900    # the package cache's own estimate (_package_mesh_cache_put)
SPARE = 6                   # building one takes several times what it keeps


@dataclass
class ViewState:
    camera: dict
    moved: bool                 # the user turned, moved or zoomed the camera
    switches: dict
    speed: str | None
    playing: bool
    seconds: float
    hidden: set
    selected: tuple | None
    focused: bool
    lighting: str = ""          # where the lighting window stood, "" when closed
    exploded: tuple | None = None   # how far it is apart (ExplodedTool.state)
    sliced: tuple | None = None     # where it is cut open (SliceTool.state)
    texture: tuple | None = None    # the one that is open large (LargeTexture.state)

    @classmethod
    def of(cls, viewer):
        """The state of *viewer* now, but the user's own view while the film camera moves."""
        if hasattr(viewer, "exploded"):
            viewer.exploded.film.leave()
        names = _names(viewer.model)
        panel = getattr(viewer, "lighting_panel", None)
        return cls(
            camera={key: _copied(getattr(viewer, key, None)) for key in CAMERA},
            moved=bool(getattr(viewer, "_has_interacted", False)),
            switches={key: bool(getattr(viewer, key).get()) for key in SWITCHES
                      if getattr(viewer, key, None) is not None},
            speed=viewer.anim_speed.get() if hasattr(viewer, "anim_speed") else None,
            playing=bool(viewer.play.get()), seconds=viewer._anim_time,
            hidden={names[material] for material in viewer.hidden_materials if material in names},
            selected=names.get(viewer.selected_material),
            focused=_has_focus(viewer.canvas),
            exploded=viewer.exploded.state() if hasattr(viewer, "exploded") else None,
            sliced=viewer.slicing.state() if hasattr(viewer, "slicing") else None,
            texture=viewer.large_texture.state() if hasattr(viewer, "large_texture") else None,
            lighting=(panel.geometry() if panel is not None and panel.winfo_exists() else ""))

    def framed_anew(self):
        """The same state, but the viewer fits everything into the picture
        again, seen from the same side."""
        return replace(self, moved=False, camera={
            key: value for key, value in self.camera.items() if key in ("yaw", "pitch")})

    def give(self, viewer, same_clock=True):
        """Set *viewer* up like the one this came from. *same_clock*: go on at
        the same moment (not when it plays another sequence)."""
        self._give_camera(viewer)
        for key, value in self.switches.items():
            variable = getattr(viewer, key, None)
            if variable is not None and bool(variable.get()) != value:
                variable.set(value)
                if SWITCHES[key]:
                    getattr(viewer, SWITCHES[key])()
        if self.speed is not None and hasattr(viewer, "anim_speed"):
            viewer.anim_speed.set(self.speed)
        if self.sliced is not None:
            viewer.slicing.restore(self.sliced)
        self._give_parts(viewer)
        if self.exploded is not None:       # it knows better which part was clicked
            viewer.exploded.restore(self.exploded)
        viewer.play.set(self.playing)
        self._give_clock(viewer, same_clock)
        viewer._sync_play_button()
        if self.lighting:
            viewer.show_lighting()
            viewer.lighting_panel.geometry(self.lighting)
        if self.focused:
            viewer.canvas.focus_set()
        if self.texture is not None:
            viewer.large_texture.show(*self.texture)

    def catch_up(self, old, new, same_clock=True):
        """Give *new*, which got this state of *old*, what the user did in there since: moved
        the camera, clicked, opened or closed something."""
        now = ViewState.of(old)
        if now.camera.keys() == self.camera.keys() and now._look() != self._look():
            now._give_camera(new)       # not when all was to be framed anew
            now._give_parts(new)
            if now.exploded is not None:
                new.exploded.restore(now.exploded)
            elif self.exploded is not None:
                new.show_exploded.set(False)
                new.exploded.shown()
        now._give_clock(new, same_clock)

    def _look(self):
        return self.camera, self.moved, self.hidden, self.selected, self.exploded

    def _give_camera(self, viewer):
        for key, value in self.camera.items():
            setattr(viewer, key, _copied(value))
        viewer._has_interacted = self.moved

    def _give_clock(self, viewer, same_clock):
        viewer._anim_time = (self.seconds if same_clock
                             else crowd_start.of(viewer.model))
        viewer._anim_start = time.perf_counter() - viewer._anim_time / viewer._speed()

    def _give_parts(self, viewer):
        names = _names(viewer.model)
        hidden = {material for material, name in names.items() if name in self.hidden}
        if hidden != viewer.hidden_materials:
            viewer.set_hidden(hidden)
        selected = next((material for material, name in names.items()
                         if name == self.selected and material not in hidden), None)
        if selected != viewer.selected_material:
            viewer.select_material(selected)


def _copied(value):
    return list(value) if isinstance(value, list) else value


def _has_focus(widget):
    try:
        return widget.focus_get() is widget
    except (KeyError, RuntimeError):    # KeyError: a ttk popdown Tkinter has no object for
        return False


def _names(model):
    """material index -> what names it in every LOD of the same asset."""
    found, used = {}, {}
    for material in sorted(getattr(model, "materials", None) or ()):
        info = (getattr(model, "material_info", None) or {}).get(material) or {}
        name = (info.get("cfg_path") or "", info.get("material_name") or "",
                info.get("diffuse_path") or "")
        used[name] = used.get(name, 0) + 1
        found[material] = (*name, used[name])
    return found


def _exchange(old, new, given, same_clock):
    """Take *old* away and let *new*, which is behind it, go on in its place (``swap``)."""
    focused, texture = _has_focus(old.canvas), old.large_texture.state()
    if new.winfo_exists():
        given.catch_up(old, new, same_clock)
        if new.selected_material is not None and new.on_select:
            new.on_select(new.selected_material)    # the window names it again
        if texture is None:     # it may have been open when the new view was made
            new.large_texture.close()
        elif new.large_texture.state() is None:     # or closed
            new.large_texture.show(*texture)
        if new.large_texture.view is None:
            new.cover(False)
    old.destroy()
    if focused and new.winfo_exists():
        new.canvas.focus_set()


def _play_on(viewer):
    """Let *viewer* go on from the moment where it was stopped."""
    if viewer._anim_after is None and viewer.is_moving():
        viewer._anim_start = time.perf_counter() - viewer._anim_time / viewer._speed()
        viewer._schedule_anim()


def room_for_another(model):
    """Is there memory for a second *model* of this size next to it?"""
    return room_for(len(model.triangles) * SPARE)


def room_for(triangles):
    """Is there memory for this many *triangles*?"""
    free = _free_memory()
    return free is None or triangles * BYTES_PER_TRIANGLE < free


def _free_memory():
    """Free physical memory in bytes, None where Windows does not say."""
    class Status(ctypes.Structure):
        _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [
            (name, ctypes.c_ulonglong) for name in (
                "total", "free", "page_total", "page_free", "virtual_total",
                "virtual_free", "extended")]
    status = Status(length=ctypes.sizeof(Status))
    try:
        known = ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status))
    except (AttributeError, OSError):
        return None
    return status.free if known else None


def swap(old, new, after, given, same_clock=True, tries=400):
    """Show *new* where *old* is without an empty moment: the old view stays in front until
    the new one has drawn, and shows the texture that is open, or the pieces as far apart and
    the card of the one that was clicked. *given*: the ViewState of *old* that *new* got,
    *same_clock* as in its ``give``; *after(ms, call)* is Tk's timer."""
    old._cancel_anim()      # its pictures would delay the first one of the other
    new.lower(old)          # not old.lift(): that may be waiting behind another one itself
    new.cover(True)         # it plays once it is seen

    def look(left):
        if not old.winfo_exists():
            return
        waits = left and new.winfo_exists() and not new._gl_failed
        if waits and not new._gpu_stats.get("frames"):
            after(25, lambda: look(left - 1))
        elif waits and (new.large_texture.is_coming() or new.exploded.is_coming()):
            _play_on(old)       # what is still to come is made beside the drawing
            if new.exploded.takes_long():
                old.exploded.say_finding()
            after(25, lambda: look(left - 1))
        else:
            _exchange(old, new, given, same_clock)

    look(tries)
