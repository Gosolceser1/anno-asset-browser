"""The shadow and depth passes, with their materials in a table (gl_material_table).

These passes draw walls of one look together (depth_groups), but each texture with holes was
still a look of its own: 300 draws for the Coliseum's sun shadow. From the table all of them
are drawn in a few calls. One program does it all; the walls that the exploded view cuts into
stories are drawn once for each story, all of them together.

Not in here: the passes with programs of their own (Anno 117's lamp shadows, Anno 1800's
ambient occlusion). They go the older way.
"""
from __future__ import annotations

import ctypes

import depth_groups
import gl_material_table as tables
from gl_shader_versions import locations

# What GLMeshRenderer._draw_opaque_depth sets for each material.
SETTINGS = ("u_tex", "u_factor", "u_mode", "u_alpha_cutoff", "u_caster_offset",
            "u_ripple_on", "u_ripple_tiling", "u_ripple_speed", "u_ripple_mesh_intensity",
            "u_ripple_normal_intensity", "u_ripple_scroll", "u_ripple_vertex_color",
            "u_wind_ripple", "u_pieces_on", "u_piece_position", "u_piece_rotation",
            "u_piece_ranges", "u_piece_frames", "u_piece_signs", "u_piece_turns",
            "u_piece_repeat")


class Program:
    """One depth program that reads the table."""

    def __init__(self, gl, program, layout):
        self.program, self.layout = program, layout
        self.first = gl.glGetUniformLocation(program, tables.FIRST.encode())


def sources(vertex, fragment):
    """``(vertex, fragment, layout)`` of the two shader texts, reading the table."""
    kinds = tables.declared((vertex, fragment))
    layout = tables.Layout({name: kinds[name] for name in SETTINGS if name in kinds})
    return *tables.tabled(vertex, fragment, layout), layout


class Run:
    """The table and the draws of one pass; ``MaterialStates.table`` of its states."""

    def __init__(self, gl, program):
        self.table, self.program = tables.Table(gl), program
        self._groups, self._stands = None, None

    def draw(self, renderer, states, set_material, handle_of):
        """Draw the groups of *states*."""
        groups = states.groups[1]
        if self._groups is not groups:
            self.table.set_materials(
                [self._row(renderer, group.material, look, set_material, handle_of)
                 for group, _corners, look in groups] or [bytes(16)])
            self._groups, self._stands = groups, None
        stands = renderer.table_stands()
        if self._stands is None or not depth_groups.same(self._stands, stands):
            self._choose_draws(renderer, groups)
            self._stands = stands
        self.table.follow(renderer._place_levels())
        self.table.draw(self.program.first, renderer.read_copies,
                        renderer._piece_moves().each_story)
        renderer.gl.glBindVertexArray(renderer.vao)

    def _row(self, renderer, material, look, set_material, handle_of):
        gl = renderer.gl
        noted = renderer.gl = tables.Noted(gl)
        try:
            set_material(material, *look)
        finally:
            renderer.gl = gl
        left = [name for name, _values in noted.values.items()
                if name not in self.program.layout.kinds and name in SETTINGS]
        if left:
            raise tables.NoTable(f"no place for {left}")
        return self.program.layout.packed(noted, handle_of)

    def _choose_draws(self, renderer, groups):
        walls, blocks = [], []
        for number, (group, _corners, _look) in enumerate(groups):
            walls.extend((False, number, renderer.wall_draw(run)) for run in group.runs)
            blocks.extend((block, False, number) for block in group.draws)
        draws, stories = renderer.draws_by_story(blocks)
        self.table.set_draws(walls + draws, stories)


def build(renderer, vertex, fragment, label, names):
    """``(program, {name: Location}, Program or None)`` of a depth program; None: this
    driver has no table, and the program is the plain one."""
    from gl_viewer import GLUnavailable, _dbg_viewer
    gl, made = renderer.gl, None
    if not renderer.__dict__.get("_table_refused"):
        try:
            renderer.texture_handles()
            *texts, layout = sources(vertex, fragment)
            made = Program(gl, renderer._build_program(*texts, label + " table"), layout)
        except (tables.NoTable, GLUnavailable) as exc:
            renderer._table_refused = True
            _dbg_viewer("no material table: the parts are drawn one by one", level="WARN",
                        reason=str(exc)[:600])
    program = renderer._build_program(vertex, fragment, label) if made is None else made.program
    return program, locations(gl, program, names), made
