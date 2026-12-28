"""Blender-style Outliner + Properties side panel for the mesh viewer.

The tree groups the preview's materials by the source file they came from
(the .rdm, falling back to the .cfg), so a 779-part package reads as a list
of files with their materials underneath, the way Blender's Outliner shows
the io_annocfg import.  The eye column hides / shows a part; selecting a
material row selects it in the viewport (orange outline) and fills the
Properties box with everything the viewer knows about it.

Keys on the viewport (Blender's): N toggles the panel, H hides the
selection, Alt+H shows everything, / isolates the selection.
"""
import html
import re
import posixpath
import tkinter as tk
from tkinter import ttk
from tkinter import font as tkfont

import tree_style
from entry_hint import EntryHint
from one_line_label import fit_middle
from part_titles import words
from ui_fonts import sized

from ifo_markers import mirror_x as ifo_mirror_x
from ifo_markers import summary as ifo_summary

EYE_ON = "●"
EYE_OFF = "○"  # ○

LEVEL = re.compile(r"_lod\d+$")
SORTS = {"#0": "Part", "tris": "Triangles"}     # the headings a click sorts by

# Material-info keys shown first, with friendly labels; everything else the
# model carries follows under its raw key so nothing is hidden from debugging.
_LABELS = (
    ("material_name", "Material"),
    ("model_path", "Model file"),
    ("cfg_path", "CFG"),
    ("shader_name", "Shader"),
    ("shader_id", "ShaderID"),
    ("material_source", "Source"),
    ("rdm_material_index", "RDM group"),
    ("cfg_material_index", "CFG material"),
    ("material_lod", "LOD"),
    ("alpha_mode", "Alpha"),
    ("alpha_cutoff", "Alpha cutoff"),
    ("double_sided", "Double-sided"),
    ("cutout", "Cutout"),
    ("cloth", "Cloth"),
    ("diffuse_path", "Diffuse"),
    ("diffuse_color", "Diffuse colour"),
)


# What the panel lists unless "More" asks for everything.
_USUAL = {"Triangles": "Triangles", "Material": "Material", "Model file": "Model",
          "Shader": "Shader", "Diffuse": "Texture", "LOD": "LOD", "Alpha": "Alpha",
          "Double-sided": "Double-sided", "Cloth": "Cloth"}


def file_title(path: str) -> str:
    """A part's row: its file name in plain words, "" for no file."""
    return words(posixpath.splitext(posixpath.basename(path))[0]) if path else ""


def file_titles(paths) -> list[str]:
    """The rows of *paths*, side by side: files that would read the same get
    what their names differ in, two of one name a number."""
    plain = [file_title(path) for path in paths]
    stems = [LEVEL.sub("", posixpath.splitext(posixpath.basename(path))[0]).split("_")
             for path in paths]
    titles = []
    for title, stem in zip(plain, stems):
        alike = [other for name, other in zip(plain, stems) if name == title]
        shared = set.intersection(*map(set, alike))
        own = [part for part in stem if part not in shared] if title else []
        titles.append(" ".join([title, *own]))
    return [f"{title} ({titles[:at].count(title) + 1})"
            if title and titles.count(title) > 1 else title for at, title in enumerate(titles)]


def is_ground(model, materials) -> bool:
    """A decal the .cfg lays under the object, not a part of a model file."""
    infos = getattr(model, "material_info", {}) or {}
    return all(not info.get("model_path") and info.get("material_name") == "anno_decal"
               for info in (infos.get(m) or {} for m in materials))


def part_labels(names) -> list[str]:
    """One file's material *names* in plain words, without what all of them
    share: "pbr_ut_walls_248b7a7e_5" beside "pbr_ut_props_248b7a7e_2" is
    "walls". Two that would read the same keep their numbers."""
    split = [name.split("_") for name in names]
    shared = set.intersection(*map(set, split)) if len(split) > 1 else set()
    kept = ["_".join(part for part in parts if part not in shared) or name
            for name, parts in zip(names, split)]
    plain = [words(name) for name in kept]
    return [text if plain.count(text) == 1 else name.replace("_", " ")
            for text, name in zip(plain, kept)]


def material_names(model, materials) -> list[str]:
    names = getattr(model, "material_names", {}) or {}
    infos = getattr(model, "material_info", {}) or {}
    return [html.unescape(str((infos.get(m) or {}).get("material_name") or names.get(m)
                              or f"material {m + 1}"))        # the CFG is XML: &lt;Default&gt;
            for m in materials]


def part_title(model, material) -> str:
    """What the material *material* is called in the list."""
    for _path, materials in group_parts(model):
        if material in materials:
            return part_labels(material_names(model, materials))[materials.index(material)]
    return ""


def row_name(model, material) -> str:
    """What the list calls the row of *material*: its file's name where that
    is the row, its own among several of one file."""
    for path, materials in group_parts(model):
        if material in materials:
            if is_ground(model, materials):
                return "ground"
            if len(materials) == 1 and path:
                return file_title(path)
    return part_title(model, material)


def usual_properties(rows) -> list[tuple[str, str]]:
    """The few of ``material_properties`` that say what a part is; files by
    their names, without the folders."""
    return [(_USUAL[label], posixpath.basename(value.replace("\\", "/")))
            for label, value in rows if label in _USUAL]


def part_key(info: dict) -> str:
    """The file a material belongs to: its model, else its cfg, else none."""
    return (info.get("model_path") or info.get("cfg_path") or "").replace("\\", "/")


def material_triangles(model) -> dict[int, int]:
    counts = {}
    for _points, _tex, material in getattr(model, "triangles", ()) or ():
        counts[material] = counts.get(material, 0) + 1
    return counts


def group_parts(model) -> list[tuple[str, list[int]]]:
    """[(file path, [material index, ...]), ...] in first-seen order."""
    infos = getattr(model, "material_info", {}) or {}
    groups = {}
    for index in sorted(getattr(model, "materials", ()) or ()):
        key = part_key(infos.get(index) or {})
        groups.setdefault(key, []).append(index)
    return list(groups.items())


def scene_groups(model) -> list[tuple[str, list[tuple[str, list[int]]]]]:
    """A scene's parts per asset: [(asset cfg, group_parts rows), ...] in
    first-seen order, from ``model.scene_assets`` ({model or cfg path, lower:
    asset}); [] when the model is not a scene. Parts no asset claims (the
    sea, the ground) group under ""."""
    assets = getattr(model, "scene_assets", None) or {}
    if not assets:
        return []
    infos = getattr(model, "material_info", {}) or {}
    grouped = {}
    for path, materials in group_parts(model):
        info = infos.get(materials[0]) or {}
        asset = ""
        for key in (info.get("model_path"), info.get("cfg_path"), path):
            asset = assets.get(str(key or "").replace("\\", "/").lower(), "")
            if asset:
                break
        grouped.setdefault(asset, []).append((path, materials))
    return list(grouped.items())


def _fmt(value):
    if isinstance(value, float):
        return f"{value:.3f}"
    if isinstance(value, (list, tuple)):
        if value and all(isinstance(v, (int, float)) for v in value):
            return "(" + ", ".join(_fmt(float(v)) for v in value) + ")"
        return ", ".join(str(v if not isinstance(v, (list, tuple)) else v[0])
                         for v in value)
    return str(value)


def material_properties(model, index: int, triangles: int | None = None) -> list[tuple[str, str]]:
    """[(label, value)] for one material — what Blender's N-panel would show."""
    info = (getattr(model, "material_info", {}) or {}).get(index) or {}
    rows = [("Index", str(index))]
    if triangles is not None:
        rows.append(("Triangles", f"{triangles:,}"))
    seen = set()
    for key, label in _LABELS:
        seen.add(key)
        value = info.get(key)
        if value in (None, "", (), []) or value is False:
            continue
        if key in ("rdm_material_index", "cfg_material_index") and isinstance(value, int):
            value = value + 1
        rows.append((label, "yes" if value is True else _fmt(value)))
    textures = getattr(model, "embedded_textures", None)
    if textures is not None and not info.get("diffuse_path"):
        rows.append(("Diffuse", "embedded" if index in textures else "none"))
    for key in sorted(info):
        value = info[key]
        if key in seen or value in (None, "", (), [], {}, False):
            continue
        rows.append((key, _fmt(value)))
    return rows


class OutlinerPanel(ttk.Frame):
    def __init__(self, master, viewer, colors=None):
        try:
            super().__init__(master, style="Panel.TFrame", padding=(0, 0))
            self._styled = True
        except tk.TclError:
            super().__init__(master, padding=(0, 0))
            self._styled = False
        self.viewer = viewer
        self.colors = colors or {}
        self._item_material = {}
        self._material_item = {}
        self._file_items = {}
        self._item_ifo = {}  # tree item -> index into model.anno_ifo["boxes"]
        self._ifo_root = None
        self._syncing = False
        self._names = {}            # row -> its whole name
        self._sorted = ""           # the heading the list is sorted by
        self._everything = False    # Details: all fields, not the usual ones
        self._last_item = None  # last row synced, to ignore Tk's queued echo
        self._tris = {}
        self._filter_var = tk.StringVar(value="")
        self._hairlines = []
        self._build()
        self.refresh()

    # -- layout --------------------------------------------------------
    def _build(self):
        self.columnconfigure(1, weight=1)
        self.rowconfigure(0, weight=1)
        border = self.colors.get("border", "#373e48")
        left_rule = tk.Frame(self, width=1, bg=border, bd=0, highlightthickness=0)
        left_rule.grid(row=0, column=0, sticky="ns")
        self._hairlines.append(left_rule)

        frame_kw = {"style": "Panel.TFrame"} if self._styled else {}
        heading_kw = {"style": "PaneHeading.TLabel"} if self._styled else {}
        btn_kw = {"style": "Compact.TButton"} if self._styled else {}

        inner = ttk.Frame(self, padding=(6, 5), **frame_kw)
        inner.grid(row=0, column=1, sticky="nsew")
        inner.columnconfigure(0, weight=1)
        inner.rowconfigure(2, weight=3)
        inner.rowconfigure(5, weight=2)

        head = ttk.Frame(inner, **frame_kw)
        head.grid(row=0, column=0, sticky="ew")
        self._count = ttk.Label(head, text="Parts", **heading_kw)
        self._count.pack(side="left")
        self._all_button = ttk.Button(head, text="Show all", width=8,
                                      command=self.show_all, **btn_kw)
        self._all_button.pack(side="right")
        self._only_button = ttk.Button(head, text="Show only", width=9,
                                       command=self.isolate_selected, **btn_kw)
        self._only_button.pack(side="right", padx=(0, 3))

        filter_row = ttk.Frame(inner, **frame_kw)
        filter_row.grid(row=1, column=0, sticky="ew", pady=(4, 4))
        filter_row.columnconfigure(0, weight=1)
        self.filter_entry = ttk.Entry(filter_row, textvariable=self._filter_var)
        self.filter_entry.grid(row=0, column=0, sticky="ew")
        EntryHint(self.filter_entry, self._filter_var, "Search parts")
        self.filter_entry.bind("<KeyRelease>", lambda _e: self.refresh())
        self.filter_entry.bind("<Escape>", self._clear_filter)
        self._filter_clear_btn = ttk.Button(
            filter_row, text="×", width=2, command=self._clear_filter, **btn_kw)
        self._filter_clear_btn.grid(row=0, column=1, padx=(3, 0))
        self._filter_clear_btn.grid_remove()

        tree_wrap = ttk.Frame(inner, **frame_kw)
        tree_wrap.grid(row=2, column=0, sticky="nsew", pady=(0, 5))
        tree_wrap.columnconfigure(0, weight=1)
        tree_wrap.rowconfigure(0, weight=1)
        self._configure_tree_style()
        self.tree = ttk.Treeview(tree_wrap, columns=("eye", "tris"),
                                 show="tree headings", selectmode="browse",
                                 style="Outliner.Treeview")
        self.tree.heading("#0", text="Part", anchor="w", command=lambda: self._sort_by("#0"))
        self.tree.heading("eye", text="")
        self.tree.heading("tris", text="Triangles", anchor="e",
                          command=lambda: self._sort_by("tris"))
        self.tree.column("#0", width=204, stretch=True)
        self.tree.column("eye", width=26, anchor="center", stretch=False)
        numbers = max(tkfont.Font(font=sized("TkDefaultFont", 9, "bold")).measure("Triangles ▾"),
                      tkfont.nametofont("TkDefaultFont").measure("888,888")) + 14
        self.tree.column("tris", width=numbers, anchor="e", stretch=False)
        scroll = ttk.Scrollbar(tree_wrap, orient="vertical", command=self.tree.yview)
        self.tree.configure(yscrollcommand=scroll.set)
        self.tree.tag_configure("hidden", foreground=self.colors.get("dis_fg", "#77808c"))
        self.tree.bind("<Configure>", lambda _e: self.after_idle(self._fit_names))
        self.tree.grid(row=0, column=0, sticky="nsew")
        scroll.grid(row=0, column=1, sticky="ns")
        self.tree.bind("<ButtonRelease-1>", self._on_tree_click)
        self.tree.bind("<<TreeviewSelect>>", self._on_tree_select)
        self.tree.bind("<KeyPress-h>", lambda _e: self.hide_selected())
        self.tree.bind("<space>", self._toggle_selected)
        self.tree.bind("<Alt-KeyPress-h>", self._viewer_key)
        for key in ("n", "slash", "r", "l", "w", "o", "F12"):
            self.tree.bind(f"<KeyPress-{key}>", self._viewer_key)

        mid_rule = tk.Frame(inner, height=1, bg=border, bd=0, highlightthickness=0)
        mid_rule.grid(row=3, column=0, sticky="ew", pady=(0, 5))
        self._hairlines.append(mid_rule)

        details = ttk.Frame(inner, **frame_kw)
        details.grid(row=4, column=0, sticky="ew", pady=(0, 3))
        ttk.Label(details, text="Details", **heading_kw).pack(side="left")
        self._more_button = ttk.Button(details, text="More", width=5,
                                       command=self._toggle_details, **btn_kw)
        self._more_button.pack(side="right")
        props_wrap = ttk.Frame(inner, **frame_kw)
        props_wrap.grid(row=5, column=0, sticky="nsew")
        props_wrap.columnconfigure(0, weight=1)
        props_wrap.rowconfigure(0, weight=1)
        prop_bg = self.colors.get("input", self.colors.get("panel", "#161d26"))
        self.props = tk.Text(
            props_wrap, height=11, width=36, wrap="word", borderwidth=0,
            highlightthickness=1, highlightbackground=border,
            highlightcolor=self.colors.get("accent", "#3d7ea6"),
            padx=6, pady=5,
            bg=prop_bg,
            fg=self.colors.get("fg", "#d7dee8"),
            selectbackground=self.colors.get("accent", "#3d7ea6"),
            selectforeground=self.colors.get("accent_fg", "#ffffff"),
            font="TkDefaultFont")
        props_scroll = ttk.Scrollbar(props_wrap, orient="vertical", command=self.props.yview)
        self.props.configure(yscrollcommand=props_scroll.set)
        self.props.grid(row=0, column=0, sticky="nsew")
        props_scroll.grid(row=0, column=1, sticky="ns")
        self.props.tag_configure("label", foreground=self.colors.get("soft", "#9fb3c8"))
        self.props.configure(state="disabled")

    def _configure_tree_style(self):
        if hasattr(self, "tree"):
            self.tree.tag_configure("hidden", foreground=self.colors.get("dis_fg", "#77808c"))
        tree_style.paint(self, self.colors)

    def apply_theme(self, colors):
        self.colors = colors or {}
        self._configure_tree_style()
        border = self.colors.get("border", "#373e48")
        for line in self._hairlines:
            try:
                line.configure(bg=border)
            except tk.TclError:
                pass
        prop_bg = self.colors.get("input", self.colors.get("panel", "#161d26"))
        try:
            self.props.configure(
                bg=prop_bg,
                fg=self.colors.get("fg", "#d7dee8"),
                highlightbackground=border,
                highlightcolor=self.colors.get("accent", "#3d7ea6"),
                selectbackground=self.colors.get("accent", "#3d7ea6"),
                selectforeground=self.colors.get("accent_fg", "#ffffff"))
            self.props.tag_configure("label", foreground=self.colors.get("soft", "#9fb3c8"))
        except tk.TclError:
            pass

    def _clear_filter(self, _event=None):
        if self._filter_var.get():
            self._filter_var.set("")
            self.refresh()
            return "break"
        return None

    def _toggle_details(self):
        self._everything = not self._everything
        self._more_button.configure(text="Less" if self._everything else "More")
        self.sync_selection()

    def _sort_by(self, column):
        """A heading: by its column, and a second time in the model's order."""
        self._sorted = "" if self._sorted == column else column
        for name, text in SORTS.items():
            self.tree.heading(name, text=f"{text} ▾" if name == self._sorted else text)
        self.refresh()

    def _in_order(self, rows, count, name):
        """*rows* the way the heading asks: most triangles first, or by name."""
        order = getattr(self, "_sorted", "")
        if order == "tris":
            return sorted(rows, key=count, reverse=True)
        return sorted(rows, key=lambda row: name(row).lower()) if order else rows

    def _show_state(self):
        """How many parts are listed, and the buttons that would do something."""
        if not hasattr(self, "_count"):
            return
        every = len(getattr(self.viewer.model, "materials", ()) or ())
        listed = len(self._material_item)
        self._count.configure(text=(
            "No part matches" if not listed and self._filter_var.get().strip()
            else f"{listed} of {every} parts" if listed < every
            else f"{every} part{'' if every == 1 else 's'}"))
        chosen = self.viewer.selected_material is not None or any(
            self._materials_of(item) for item in self.tree.selection())
        self._only_button.state(["!disabled" if chosen else "disabled"])
        self._all_button.state(["!disabled" if self.viewer.hidden_materials else "disabled"])

    # -- content -------------------------------------------------------
    def _viewer_key(self, event):
        """The viewer's own shortcuts work in the list as well."""
        self.viewer._key(event)
        return "break"

    def refresh(self):
        model = self.viewer.model
        self.tree.delete(*self.tree.get_children())
        self._item_material.clear()
        self._material_item.clear()
        self._file_items.clear()
        self._item_ifo.clear()
        self._ifo_root = None
        self._tris = material_triangles(model)
        infos = getattr(model, "material_info", {}) or {}
        hidden = self.viewer.hidden_materials
        query = (self._filter_var.get() if hasattr(self, "_filter_var") else "").strip().lower()
        clear_btn = getattr(self, "_filter_clear_btn", None)
        if clear_btn is not None:
            try:
                if query:
                    clear_btn.grid()
                else:
                    clear_btn.grid_remove()
            except tk.TclError:
                pass
        self._asset_items = {}
        scene = scene_groups(model)
        rows = self._titled("", group_parts(model))
        if scene:
            rows = []
            for asset, parts in scene:
                every = [m for _path, materials in parts for m in materials]
                asset_item = self.tree.insert(
                    "", "end", text=posixpath.basename(asset) or "(other)", open=True,
                    values=(self._eye(any(m not in hidden for m in every)),
                            f"{sum(self._tris.get(m, 0) for m in every):,}"))
                self._file_items[asset_item] = every
                self._asset_items[asset_item] = asset
                rows.extend(self._titled(asset_item, parts))
        for parent, path, materials, label in self._in_order(
                rows, lambda row: sum(self._tris.get(m, 0) for m in row[2]), lambda row: row[3]):
            file_name = posixpath.basename(path)
            mat_rows = []
            full = material_names(model, materials)
            for material, name, shown in zip(materials, full, part_labels(full)):
                info = infos.get(material) or {}
                shader = str(info.get("shader_name") or "")
                if (not query or query in label.lower() or query in file_name.lower()
                        or query in path.lower()
                        or query in name.lower() or query in shown.lower()
                        or query in shader.lower()):
                    mat_rows.append((material, shown))
            if query and not mat_rows:
                continue
            mat_rows = self._in_order(mat_rows, lambda row: self._tris.get(row[0], 0),
                                      lambda row: row[1])
            shown_mats = [m for m, _n in mat_rows] if query else materials
            tris = sum(self._tris.get(m, 0) for m in shown_mats)
            file_item = self.tree.insert(
                parent, "end", text=label, open=bool(query),
                values=(self._eye(any(m not in hidden for m in shown_mats)), f"{tris:,}"))
            self._file_items[file_item] = shown_mats
            if len(materials) == 1:         # one row, not a file and its only part
                self._item_material[file_item] = materials[0]
                self._material_item[materials[0]] = file_item
                continue
            for material, name in mat_rows:
                item = self.tree.insert(
                    file_item, "end", text=name,
                    values=(self._eye(material not in hidden),
                            f"{self._tris.get(material, 0):,}"))
                self._item_material[item] = material
                self._material_item[material] = item
        if scene and query:
            for asset_item in list(self._asset_items):
                if not self.tree.get_children(asset_item):
                    self.tree.delete(asset_item)
                    self._file_items.pop(asset_item, None)
                    self._asset_items.pop(asset_item, None)
        self._insert_ifo(getattr(model, "anno_ifo", None), query=query)
        if hidden:
            self._update_eyes()
        self._names = {}
        self._fit_names()
        self.sync_selection()

    def _fit_names(self):
        """Names too long for the column are cut in their middle: the parts of
        one object often differ only at the end. Details has the whole name."""
        if not hasattr(self, "_count") or not self.winfo_exists():
            return
        width = self.tree.column("#0", "width")
        measure = tkfont.nametofont("TkDefaultFont").measure
        step = self.winfo_pixels(str(ttk.Style(self).lookup("Treeview", "indent") or 20))

        def fit(item, depth):
            for child in self.tree.get_children(item):
                name = self._names.setdefault(child, self.tree.item(child, "text"))
                self.tree.item(child, text=fit_middle(name, width - step * depth - 8, measure))
                fit(child, depth + 1)
        fit("", 1)

    def _titled(self, parent, parts):
        """(parent row, path, materials, title) for each of *parts*."""
        titles = file_titles(["ground" if is_ground(self.viewer.model, materials) else path
                              for path, materials in parts])
        return [(parent, path, materials, title or "(no source file)")
                for (path, materials), title in zip(parts, titles)]

    def _insert_ifo(self, markers, query=""):
        """A "Gameplay markers" group: one row per dummy / hit box / bounds box."""
        boxes = (markers or {}).get("boxes") or ()
        if not boxes:
            return
        matched = [
            (index, box) for index, box in enumerate(boxes)
            if not query or query in "gameplay markers (ifo)"
            or query in str(box.get("name", "")).lower()
            or query in str(box.get("kind", "")).lower()
        ]
        if not matched:
            return
        self._ifo_root = self.tree.insert(
            "", "end", text="Gameplay markers", open=bool(query),
            values=(self._eye(self._ifo_shown()), f"{len(matched)}"))
        for index, box in matched:
            item = self.tree.insert(
                self._ifo_root, "end", text=f"{box['name']}  ·  {box['kind']}",
                values=("", ""))
            self._item_ifo[item] = index

    def _ifo_shown(self):
        variable = getattr(self.viewer, "show_ifo", None)
        return bool(variable is not None and variable.get())

    @staticmethod
    def _eye(on):
        return EYE_ON if on else EYE_OFF

    def _materials_of(self, item):
        if item in self._item_material:
            return [self._item_material[item]]
        return list(self._file_items.get(item, ()))

    def _update_eyes(self):
        hidden = self.viewer.hidden_materials
        shown = {item: any(m not in hidden for m in materials)
                 for item, materials in self._file_items.items()}
        shown.update((item, material not in hidden)
                     for item, material in self._item_material.items())
        for item, on in shown.items():
            self.tree.item(item, values=(self._eye(on), self.tree.set(item, "tris")),
                           tags=() if on else ("hidden",))
        if self._ifo_root:
            self.tree.set(self._ifo_root, "eye", self._eye(self._ifo_shown()))

    # -- events --------------------------------------------------------
    def _on_tree_click(self, event):
        if self.tree.identify_column(event.x) != "#1":
            return
        item = self.tree.identify_row(event.y)
        if not item:
            return
        if item == self._ifo_root:
            self.viewer.set_ifo_shown(not self._ifo_shown())
            return
        self._toggle(item)

    def _toggle_selected(self, _event=None):
        """Space: show or hide the row the keyboard is on."""
        for item in self.tree.selection():
            self._toggle(item)
        return "break"

    def _toggle(self, item):
        materials = self._materials_of(item)
        hidden = self.viewer.hidden_materials
        if any(m not in hidden for m in materials):
            self.viewer.set_hidden(hidden | set(materials))
        else:
            self.viewer.set_hidden(hidden - set(materials))

    def _on_tree_select(self, _event=None):
        if self._syncing:
            return
        selection = self.tree.selection()
        if not selection:
            return
        item = selection[0]
        if item == self._last_item:
            return  # echo of our own selection_set (Tk queues the event)
        self._last_item = item
        if item in self._item_ifo:
            self.show_ifo_box(self._item_ifo[item])
        elif item == self._ifo_root:
            markers = getattr(self.viewer.model, "anno_ifo", None) or {}
            self._write([("File", markers.get("path", "")),
                         *((kind, str(count)) for kind, count in
                           sorted(ifo_summary(markers).items()))])
        elif item in self._item_material:
            self.viewer.select_material(self._item_material[item])
        else:
            self.show_file(item)
        self._show_state()

    # -- actions -------------------------------------------------------
    def hide_selected(self):
        selection = self.tree.selection()
        materials = set(self._materials_of(selection[0])) if selection else set()
        if not materials and self.viewer.selected_material is not None:
            materials = {self.viewer.selected_material}
        if materials:
            self.viewer.set_hidden(self.viewer.hidden_materials | materials)

    def show_all(self):
        self.viewer.set_hidden(set())

    def isolate_selected(self):
        selection = self.tree.selection()
        keep = set(self._materials_of(selection[0])) if selection else set()
        if not keep and self.viewer.selected_material is not None:
            keep = {self.viewer.selected_material}
        if not keep:
            return
        others = set(self.viewer.model.materials) - keep
        self.viewer.set_hidden(set() if others == self.viewer.hidden_materials else others)

    # -- viewer -> panel -----------------------------------------------
    def hidden_changed(self):
        self._update_eyes()
        self._show_state()

    def sync_selection(self):
        material = self.viewer.selected_material
        item = self._material_item.get(material)
        self._last_item = item
        self._syncing = True
        try:
            if item:
                self.tree.see(item)
                self.tree.selection_set(item)
            else:
                self.tree.selection_set(())
        finally:
            self._syncing = False
        self._show_state()
        if material is None:
            self._write([("", "Click a part in the view or the list.")])
        else:
            rows = material_properties(self.viewer.model, material, self._tris.get(material, 0))
            name = getattr(self, "_names", {}).get(item, "")
            self._write([("Part", name)] * bool(name)
                        + (rows if self._everything else usual_properties(rows)))

    def show_file(self, item):
        materials = self._file_items.get(item, ())
        asset = getattr(self, "_asset_items", {}).get(item)
        if asset is not None:
            self._write([("Scene asset", asset or "(not part of an asset)"),
                         ("Materials", str(len(materials))),
                         ("Triangles", f"{sum(self._tris.get(m, 0) for m in materials):,}")])
            return
        path = ""
        for path, group in group_parts(self.viewer.model):
            if list(group) == list(materials):
                break
        rows = [("Part", self._names.get(item, "")),
                ("File", (path if self._everything else posixpath.basename(path)) or "(none)"),
                ("Materials", str(len(materials))),
                ("Triangles", f"{sum(self._tris.get(m, 0) for m in materials):,}")]
        self._write(rows)

    def show_ifo_box(self, index: int) -> None:
        """Highlight one IFO box in the view and list its values."""
        markers = getattr(self.viewer.model, "anno_ifo", None) or {}
        box = markers["boxes"][index]
        self.viewer.select_ifo(index)
        self._update_eyes()

        def triple(values):
            return ", ".join(f"{value:.3f}" for value in values)
        # The file's own values: undo the viewer's X mirror when it was applied.
        source = ifo_mirror_x({"boxes": [box]})["boxes"][0] if markers.get("mirrored") else box
        self._write([("Name", box["name"]), ("Kind", box["kind"]),
                     ("Position", triple(source["pos"])),
                     ("Rotation xyzw", triple(source["rot"])),
                     ("Extents", triple(source["extents"])),
                     ("File", markers.get("path", ""))])

    def _write(self, rows):
        self.props.configure(state="normal")
        self.props.delete("1.0", "end")
        for label, value in rows:
            if label:
                self.props.insert("end", f"{label}: ", "label")
            self.props.insert("end", f"{value}\n")
        self.props.configure(state="disabled")
