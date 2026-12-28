"""The 3D viewer's View and Light menus.

The bar under the view holds only what plays the asset. Everything else is
here, each entry with its key, so the menus are also the list of shortcuts.
"""
from __future__ import annotations

import re
import tkinter as tk

import ground_grid
import ifo_markers
from studio_lighting import GAME_WORLD

SPEEDS = ("0.1x", "0.25x", "0.5x", "1x", "2x")
SHADINGS = (("rendered", "In-game look"), ("material", "Plain materials"))


def counted(number, one, more=""):
    """"1 light", "3 lights"; "no lights"."""
    return f"{number or 'no'} {one if number == 1 else more or one + 's'}"


def bones_note(viewer):
    return f"In orange: {counted(len(getattr(viewer.model.skin, 'names', None) or ()), 'bone')}"


def markers_note(viewer):
    """What the view draws for them (_build_overlays), with its colours."""
    model = viewer.model
    lights = counted(len(getattr(model, "anno_lights", None) or ()), "light")
    effects = counted(len(getattr(model, "anno_particles", None) or ()),
                      "smoke, fire or other effect", "smoke, fire and other effects")
    return f"Yellow: {lights}. Blue: {effects}"


def ifo_note(viewer):
    counts = ifo_markers.summary(getattr(viewer.model, "anno_ifo", None) or {})
    said = []
    for kind, number in counts.items():
        name = re.sub(r"(?<=[a-z])(?=[A-Z])", " ", kind).lower()
        many = {"dummy": "dummies"}.get(name, name + ("es" if name.endswith("x") else "s"))
        said.append(counted(number, name, many))
    return "Lines of the .ifo file: " + ", ".join(said)


SIDES_NOTE = "Blue: the front of a surface. Red: its back. Grey: floors, seen from both sides"
INSIDE_NOTE = "Walls now show only from their front, as in the game: look from inside or below"


def _submenu(menu, label, paint):
    child = tk.Menu(menu, tearoff=False)
    paint(child)
    menu.add_cascade(label=label, menu=child)
    return child


def fill_view(menu, viewer, *, levels, plays, markers, plot, ground, apart, paint):
    """Add the entries for *viewer*. *levels*: names of the detail levels, if
    there is a choice; *plays*: it has a skeleton that plays; *markers*: its
    .ifo names dummies, blockers or lights; *plot*: that names the ground it
    takes; *ground*: its ground can move; *apart*: it has a mesh that comes
    apart; *paint*: gives a submenu the theme's colours."""
    def switch(label, variable, command, key="", into=menu):
        into.add_checkbutton(label=label, variable=variable, command=command,
                             accelerator=key)

    def telling(variable, command, note, when=True):
        """*command*, then *note*(viewer) over the picture once the switch is *when*:
        some of these change little that is seen at once. Switched back, it goes."""
        def run():
            command()
            if bool(variable.get()) == when:
                viewer._flash_hint(note(viewer))
            elif viewer._hint_label.cget("text") == note(viewer):
                viewer._hint_label.place_forget()
        return run

    menu.add_command(label="Reset camera", command=viewer.reset, accelerator="F")
    switch("Perspective", viewer.perspective, viewer._on_projection, "5")
    if levels:
        detail = _submenu(menu, "Detail level", paint)
        for name in levels:
            detail.add_radiobutton(label=name, value=name, variable=viewer.lod_choice,
                                   command=viewer._on_lod)
    if plays:
        menu.add_separator()
        speed = _submenu(menu, "Speed", paint)
        for name in SPEEDS:
            speed.add_radiobutton(label=name, value=name, variable=viewer.anim_speed,
                                  command=viewer._on_speed)
        menu.add_command(label="One frame back", command=lambda: viewer.step_frames(-1),
                         accelerator="Left")
        menu.add_command(label="One frame on", command=lambda: viewer.step_frames(1),
                         accelerator="Right")
    menu.add_separator()
    grid = _submenu(menu, "Ground grid", paint)
    for look in ground_grid.LOOKS:
        grid.add_radiobutton(label=look, value=look, variable=viewer.grid_look,
                             command=viewer._on_grid,
                             accelerator="G" if look == ground_grid.OFF else "")
    if plot:
        grid.add_separator()
        switch("Building plot", viewer.show_plot, viewer._on_grid, into=grid)
    if ground:
        switch("Ground height", viewer.show_ground, viewer._on_ground_shown)
    if apart:
        switch("Exploded view", viewer.show_exploded, viewer.exploded.shown, "E")
        shows = _submenu(menu, "Exploded view shows", paint)
        switch("Names and lines", viewer.show_part_names, viewer.render, into=shows)
        switch("Facts", viewer.show_part_facts, viewer.render, into=shows)
        switch("Dust and weight", viewer.show_dust, viewer.render, into=shows)
        switch("Film camera", viewer.film_camera, viewer.exploded.shows.switch_film, into=shows)
        switch("Parts tree", viewer.show_parts_tree, viewer.exploded.show_tree, into=shows)
        switch("Slicing plane and round hole", viewer.show_slice, viewer.slicing.shown, "C")
    menu.add_separator()
    # Dimmed when the menu opens without a selected or a hidden part; they do
    # nothing then. Windows draws truly disabled entries embossed.
    def frame():
        if viewer.selected_material is not None:
            viewer.frame_selected()

    part_entries = []
    for label, command, key in (
            ("Zoom to the selected part", frame, "."),
            ("Hide the selected part", viewer.hide_selected, "H"),
            ("Show only the selected part", viewer.isolate_selected, "/")):
        menu.add_command(label=label, command=command, accelerator=key)
        part_entries.append(menu.index("end"))
    menu.add_command(label="Show all parts", command=viewer.show_all_parts,
                     accelerator="Alt+H")
    show_all = menu.index("end")
    menu.add_separator()
    inspect = _submenu(menu, "Inspect", paint)
    switch("Parts and materials", viewer.show_outliner, viewer._on_outliner, "N", inspect)
    switch("Wireframe", viewer.wireframe, viewer._on_wireframe, "W", inspect)
    switch("Light and particle markers", viewer.show_overlays,
           telling(viewer.show_overlays, viewer.render, markers_note), "O", inspect)
    if plays:
        switch("Bones", viewer.show_bones,
               telling(viewer.show_bones, viewer._on_bones, bones_note), into=inspect)
    if markers:
        switch("Dummies, blockers and lights", viewer.show_ifo,
               telling(viewer.show_ifo, viewer._on_ifo, ifo_note), into=inspect)
    switch("Front and back of surfaces", viewer.face_orientation,
           telling(viewer.face_orientation, viewer._on_face_orientation,
                   lambda _viewer: SIDES_NOTE), into=inspect)
    switch("Walls seen from inside", viewer.back_faces,
           telling(viewer.back_faces, viewer.render, lambda _viewer: INSIDE_NOTE, when=False),
           into=inspect)
    switch("Times over the picture", viewer.show_speed, viewer._on_speed_line, into=inspect)
    switch("Trace slow frames", viewer.trace_frames, viewer.on_trace_frames, into=inspect)
    inspect.add_command(label="Find what slows it down", command=viewer.find_bottleneck)
    menu.add_separator()
    menu.add_command(label="Save picture (PNG)", command=viewer.save_render,
                     accelerator="F12")
    # The browser owns the clipboard's part and sets on_copy.
    menu.add_command(label="Copy picture", accelerator="Ctrl+C",
                     command=lambda: getattr(viewer, "on_copy", lambda: None)())

    def refresh():
        colors = viewer.colors
        plain, dim = colors.get("fg", ""), colors.get("dis_fg", colors.get("soft", ""))
        for index in part_entries:
            menu.entryconfigure(
                index, foreground=plain if viewer.selected_material is not None else dim)
        menu.entryconfigure(show_all, foreground=plain if viewer.hidden_materials else dim)
        if apart:
            viewer.exploded.expect()

    menu.configure(postcommand=refresh)


def part_menu(viewer, name, paint):
    """What a right click in the view offers: for the part *name* under it, or
    for the whole view when that is ""."""
    menu = tk.Menu(viewer, tearoff=False)
    if name:
        menu.add_command(label=name)
        menu.entryconfigure(0, foreground=viewer.colors.get("soft", ""))
        menu.add_separator()
        for label, command, key in (("Zoom to it", viewer.frame_selected, "."),
                                    ("Hide it", viewer.hide_selected, "H"),
                                    ("Show only it", viewer.isolate_selected, "/")):
            menu.add_command(label=label, command=command, accelerator=key)
    else:
        menu.add_command(label="Reset camera", command=viewer.reset, accelerator="F")
    if viewer.hidden_materials:
        menu.add_command(label="Show all parts", command=viewer.show_all_parts,
                         accelerator="Alt+H")
    menu.add_checkbutton(label="Parts and materials", variable=viewer.show_outliner,
                         command=viewer._on_outliner, accelerator="N")
    menu.add_separator()
    menu.add_command(label="Copy picture", accelerator="Ctrl+C",
                     command=lambda: getattr(viewer, "on_copy", lambda: None)())
    menu.add_command(label="Save picture (PNG)", command=viewer.save_render, accelerator="F12")
    paint(menu)
    return menu


def light_name(world):
    """"Game day" for the game's own light, whose name is just "Game"."""
    return "Game day" if world == GAME_WORLD else world.capitalize()


def fill_light(menu, viewer, *, worlds, night_note, paint):
    """Look, world and light settings. *worlds*: groups of names, the game's
    own light, then the studio pictures. *night_note*: what the asset shows at
    night alone, "" for nothing. *paint*: gives a submenu the theme's colours."""
    for mode, label in SHADINGS:
        menu.add_radiobutton(
            label=label, value=mode, variable=viewer.shading_mode, accelerator="R",
            command=lambda: viewer.set_shading_mode(viewer.shading_mode.get()))
    menu.add_separator()
    def choices(into, names):
        for name in names:
            into.add_radiobutton(label=light_name(name), value=name,
                                 variable=viewer.studio_world, command=viewer._on_world)

    game, studio = worlds
    choices(menu, game)
    choices(_submenu(menu, "Studio light", paint), studio)
    studio_at = menu.index("end")
    menu.add_separator()
    if night_note:
        menu.add_command(label=night_note, command=viewer.toggle_night)
    menu.add_checkbutton(label="Edge smoothing", variable=viewer.edge_smoothing,
                         command=viewer.render)
    menu.add_checkbutton(label="V-sync, every picture equally long", variable=viewer.v_sync,
                         command=viewer._on_v_sync)
    menu.add_checkbutton(label="Depth blur and contact shadows",
                         variable=viewer.post_fx, command=viewer.render)
    menu.add_command(label="Light settings…", command=viewer.show_lighting)

    def refresh():
        """The one in use is named, as its mark is inside the submenu."""
        now = viewer.studio_world.get()
        menu.entryconfigure(studio_at, label="Studio light" + (
            f": {light_name(now)}" if now in studio else ""))

    menu.configure(postcommand=refresh)
