"""The Light settings window: Blender's viewport shading controls for the viewer."""
from __future__ import annotations

import math
import tkinter as tk
from tkinter import ttk

from studio_lighting import GAME_WORLDS, StudioSettings
from tooltip import ToolTip

# setting, label, slider ends, least and most the value may be
SLIDERS = (
    ("rotation", "Direction", (-180.0, 180.0), (-180.0, 180.0)),
    ("strength", "Strength", (0.0, 2.0), (0.0, math.inf)),
    ("opacity", "Background", (0.0, 1.0), (0.0, 1.0)),
    ("blur", "Background blur", (0.0, 1.0), (0.0, 1.0)),
)


def shown_text(settings, name):
    """The value as read and typed: degrees, or per cent of the usual."""
    value = shown_value(settings, name)
    return f"{value:.0f}°" if name == "rotation" else f"{value * 100:.0f} %"


def typed_value(name, text):
    """The number *text* means for *name*, NaN when it is none."""
    try:
        value = float(text.strip().rstrip("°%").strip().replace(",", "."))
    except ValueError:
        return math.nan
    return value if name == "rotation" else value / 100


def shown_value(settings, name):
    value = getattr(settings, name)
    return math.degrees(value) if name == "rotation" else value


def set_value(settings, name, value):
    """Store a slider's or typed value, kept inside Blender's range."""
    least, most = next(row[3] for row in SLIDERS if row[0] == name)
    value = min(most, max(least, float(value)))
    setattr(settings, name, math.radians(value) if name == "rotation" else value)


class LightingPanel(tk.Toplevel):
    """Edits *state* (studio_lighting.ShadingState); *on_change* redraws and
    *on_world* also tells the viewer the shown world changed."""

    def __init__(self, master, state, on_change, on_world, colors=None):
        super().__init__(master)
        self.title("Light settings")
        self.transient(master.winfo_toplevel())
        self.resizable(False, False)
        self.state_shown = state
        self._on_change, self._on_world = on_change, on_world
        self._filling = False
        self._scales, self._entries, self._names = {}, {}, {}
        body = ttk.Frame(self, style="Panel.TFrame", padding=(12, 10))
        body.pack(fill="both", expand=True)
        body.columnconfigure(1, weight=1)
        self._scene_lights = self._check(body, 0, "The object's own lamps",
                                         self._set_scene_lights)
        self._scene_world = self._check(body, 1, "The game's own light",
                                        self._set_scene_world)
        for row, (name, label, ends, _range) in enumerate(SLIDERS, start=3):
            self._names[name] = ttk.Label(body, text=label, style="Panel.TLabel")
            self._names[name].grid(row=row, column=0, sticky="w")
            scale = ttk.Scale(body, from_=ends[0], to=ends[1], length=180,
                              style="Panel.Horizontal.TScale",
                              command=lambda value, key=name: self._slid(key, value))
            scale.grid(row=row, column=1, sticky="ew", padx=8, pady=3)
            scale.bind("<Double-Button-1>", lambda _event, key=name: self._usual(key))
            ToolTip(scale, "Double-click: back to the usual value", colors)
            entry = ttk.Entry(body, width=7, justify="right")
            entry.grid(row=row, column=2)
            for event in ("<Return>", "<FocusOut>"):
                entry.bind(event, lambda _event, key=name: self._typed(key))
            self._scales[name], self._entries[name] = scale, entry
        self._world_space = self._check(body, 2, "Light stays in place when the view turns",
                                        self._set_world_space)
        self._reset = ttk.Button(body, text="Reset", command=self._on_reset)
        self._reset.grid(row=7, column=2, sticky="e", pady=(8, 0))
        self._why_off = ttk.Label(body, text="These are for studio light. Switch off\nthe game's own light to use them.",
                                  style="PanelSoft.TLabel")
        self.bind("<Escape>", lambda _event: self.destroy())
        self.apply_theme(colors or {})
        self.refresh()

    def apply_theme(self, colors):
        self.configure(bg=colors.get("panel", "#242930"))

    def refresh(self):
        """Show the state's values; a studio world's settings only apply there."""
        state = self.state_shown
        self._filling = True
        try:
            self._mark(self._scene_lights, state.scene_lights[state.mode])
            self._mark(self._scene_world, state.world in GAME_WORLDS)
            self._mark(self._world_space, state.settings.world_space)
            usable = ["disabled" if state.world in GAME_WORLDS else "!disabled"]
            for widget in (self._world_space, self._reset, *self._scales.values(),
                           *self._entries.values()):
                widget.state(["!disabled"])
            for name, *_rest in SLIDERS:
                self._scales[name].set(shown_value(state.settings, name))
                self._write(name)
            for widget in (self._world_space, *self._scales.values(),
                           *self._entries.values(), *self._names.values()):
                widget.state(usable)
            self._show_reset()
            if usable == ["disabled"]:
                self._why_off.grid(row=7, column=0, columnspan=2, sticky="w", pady=(8, 0))
            else:
                self._why_off.grid_remove()
        finally:
            self._filling = False

    # -- internals ------------------------------------------------------
    @staticmethod
    def _check(body, row, text, command):
        # Without a Tk variable: the widget keeps its own "selected" state.
        box = ttk.Checkbutton(body, text=text, style="Panel.TCheckbutton", variable="",
                              command=command)
        box.grid(row=row, column=0, columnspan=3, sticky="w", pady=2)
        return box

    @staticmethod
    def _mark(box, on):
        box.state(["!alternate", "selected" if on else "!selected"])

    def _show_reset(self):
        """Reset is there to use when something differs from the usual."""
        state = self.state_shown
        self._reset.state(["disabled" if state.world in GAME_WORLDS
                           or state.settings == StudioSettings() else "!disabled"])

    def _write(self, name):
        entry = self._entries[name]
        entry.delete(0, "end")
        entry.insert(0, shown_text(self.state_shown.settings, name))

    def _usual(self, name):
        """A double click on a slider: its value alone goes back."""
        if self._scales[name].instate(["!disabled"]):
            setattr(self.state_shown.settings, name, getattr(StudioSettings(), name))
            self.refresh()
            self._on_change()
        return "break"

    def _slid(self, name, value):
        if self._filling:
            return
        set_value(self.state_shown.settings, name, value)
        self._write(name)
        self._show_reset()
        self._on_change()

    def _typed(self, name):
        if self._filling or self._entries[name].instate(["disabled"]):
            return
        settings = self.state_shown.settings
        text = self._entries[name].get()
        if text.strip() == shown_text(settings, name):
            return
        value = typed_value(name, text)
        if math.isfinite(value):
            set_value(settings, name, value)
        self.refresh()
        self._on_change()

    def _set_scene_lights(self):
        state = self.state_shown
        state.scene_lights[state.mode] = not state.scene_lights[state.mode]
        self.refresh()
        self._on_change()

    def _set_scene_world(self):
        state = self.state_shown
        state.scene_world[state.mode] = not state.scene_world[state.mode]
        self.refresh()
        self._on_world()

    def _set_world_space(self):
        settings = self.state_shown.settings
        settings.world_space = not settings.world_space
        self.refresh()
        self._on_change()

    def _on_reset(self):
        self.state_shown.settings = StudioSettings()
        self.refresh()
        self._on_change()
