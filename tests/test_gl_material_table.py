"""The materials of a building in one table on the graphics card."""
import ctypes
import struct
import sys
import types
import unittest
from unittest import mock
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_depth_table  # noqa: E402
import gl_material_table as tables  # noqa: E402
import gl_shader_versions  # noqa: E402
import gl_viewer  # noqa: E402
from gl_bundles import Draw  # noqa: E402

FRAGMENT = gl_shader_versions.source(gl_viewer._FRAGMENT_SHADER, gl_shader_versions.SURFACE)


class LayoutTests(unittest.TestCase):
    def test_no_setting_shares_its_place_or_crosses_a_row(self):
        kinds = tables.declared((gl_viewer._SKINNED_VERTEX_SHADER, FRAGMENT))
        layout, taken = tables.Layout(kinds), set()
        for name, (row, first) in layout.places.items():
            own = {(row, at) for at in range(first, first + tables.SIZES[kinds[name]])}
            self.assertLessEqual(first + tables.SIZES[kinds[name]], 4)
            self.assertFalse(own & taken, name)
            taken |= own

    def test_the_rare_settings_are_the_shaders_own(self):
        kinds = tables.declared((gl_viewer._SKINNED_VERTEX_SHADER, FRAGMENT))
        self.assertLessEqual(set(tables.RARE), set(kinds))

    def test_a_row_holds_what_was_noted(self):
        layout = tables.Layout({"u_a": "vec3", "u_b": "int", "u_c": "float", "u_t": "sampler2D"})
        noted = tables.Noted(types.SimpleNamespace(
            glActiveTexture=lambda _unit: None, glBindTexture=lambda *_which: None))
        place = {name: gl_shader_versions.Location(-1, name) for name in layout.kinds}
        noted.glUniform3f(place["u_a"], 1.0, 2.0, 3.0)
        noted.glUniform1i(place["u_b"], -7)
        noted.glActiveTexture(tables.GL_TEXTURE0 + 5)
        noted.glBindTexture(tables.GL_TEXTURE_2D, 44)
        noted.glUniform1i(place["u_t"], 5)
        row = layout.packed(noted, lambda texture: texture + (1 << 40))

        def at(name, kind):
            line, first = layout.places[name]
            return struct.unpack_from("<" + kind, row, 16 * line + 4 * first)
        self.assertEqual(at("u_a", "3f"), (1.0, 2.0, 3.0))
        self.assertEqual(at("u_b", "i"), (-7,))
        self.assertEqual(at("u_c", "f"), (0.0,))        # not set: as in a new program
        self.assertEqual(at("u_t", "Q"), (44 + (1 << 40),))

    def test_a_setting_that_cannot_be_noted_is_refused(self):
        with self.assertRaises(tables.NoTable):
            tables.Noted(types.SimpleNamespace(glUniform3fv=None)).glUniform3fv


class ShaderTests(unittest.TestCase):
    def test_both_shaders_read_the_table(self):
        layout = tables.Layout({"u_uv_scroll": "float", "u_tex": "sampler2D"})
        for vertex in (gl_viewer._VERTEX_SHADER, gl_viewer._SKINNED_VERTEX_SHADER):
            made = tables.tabled(vertex, FRAGMENT, layout)
            for text in made:
                self.assertTrue(text.startswith("#version 460 core\n"))
                self.assertNotIn("uniform float u_uv_scroll", text)
                self.assertNotIn("uniform sampler2D u_tex;", text)
                self.assertIn("#define u_tex sampler2D(", text)
            self.assertIn("v_material = THIS_MATERIAL;", made[0])
        self.assertIn("uniform sampler2D u_ssao;", made[1])     # the frame's stay uniforms

    def test_an_unexpected_shader_is_refused(self):
        with self.assertRaises(tables.NoTable):
            tables.tabled("void main() {}", FRAGMENT, tables.Layout({}))


class Card:
    def __init__(self):
        self.filled, self.drawn, self.first = {}, [], None

    def __getattr__(self, name):
        if name.startswith("gl"):
            return lambda *_args: None
        raise AttributeError(name)

    def glGenBuffers(self, count, into):
        for index in range(count):
            into[index] = index + 1

    def glBindBuffer(self, _target, buffer):
        self.bound = buffer

    def glBufferData(self, _target, size, data, _usage):
        self.filled[self.bound] = data.value if size == 0 else bytes(
            ctypes.string_at(data, size))

    def glUniform1i(self, _place, first):
        self.first = first

    def glMultiDrawElementsIndirect(self, _kind, _numbers, start, count, _stride):
        self.drawn.append((self.first, start.value or 0, count))


class TableTests(unittest.TestCase):
    def test_draws_of_a_kind_go_together_and_find_their_rows(self):
        card = Card()
        table, copies = tables.Table(card), (9, 4)
        table.set_draws([(False, 5, Draw("main", copies, 8, 3, (0, 6))),
                         (False, 6, Draw("main", None, 0, 1, (6, 3))),
                         (True, 7, Draw("main", None, 0, 1, (9, 3))),
                         (False, 8, Draw("main", None, 0, 1, (12, 3)))])
        read = []
        table.draw(0, lambda name, source: read.append(source))
        self.assertEqual(struct.unpack("<4I", card.filled[2]), (6, 8, 7, 5))
        self.assertEqual(struct.unpack("<20I", card.filled[3]),
                         (3, 1, 6, 0, 0, 3, 1, 12, 0, 0, 3, 1, 9, 0, 0, 6, 3, 0, 0, 2))
        self.assertEqual(card.drawn, [(0, 0, 2), (2, 40, 1), (3, 60, 1)])
        self.assertEqual(read, [None, None, copies])


class DepthTableTests(unittest.TestCase):
    def test_every_setting_of_the_shadow_pass_has_a_place(self):
        """What the pass sets for a material and the shader reads is in the table."""
        for vertex in (gl_viewer._SHADOW_VERTEX_SHADER, gl_viewer._SKINNED_SHADOW_VERTEX_SHADER):
            _vertex, fragment, layout = gl_depth_table.sources(
                vertex, gl_viewer._SHADOW_FRAGMENT_SHADER)
            declared = tables.declared((vertex, gl_viewer._SHADOW_FRAGMENT_SHADER))
            frame = {"u_pieces_apart", "u_piece_moves"}     # the exploded view sets them
            material = {name for name in declared if name.startswith(("u_ripple", "u_piece"))}
            material -= frame
            material |= {"u_tex", "u_factor", "u_mode", "u_alpha_cutoff", "u_caster_offset"}
            self.assertEqual(material - set(layout.kinds), set())
            self.assertIn("uniform vec2 u_dither;", fragment)

    def test_walls_in_stories_are_drawn_together_for_each_story(self):
        whole, cut, high = ({"start": at, "count": count, "many": many}
                            for at, count, many in ((0, 3, 1), (3, 6, 2), (12, 3, 3)))
        groups = [(types.SimpleNamespace(material=1, runs=[(9, 3)], draws=[]), None, (1,)),
                  (types.SimpleNamespace(material=2, runs=[], draws=[cut, whole, high]), None, (2,))]
        card, told = Card(), []

        def each_story(count):
            for story in range(count):
                told.append((story, len(card.drawn)))
                yield story
        renderer = types.SimpleNamespace(
            gl=card, vao=1, table_stands=lambda: (1, 2, 3), read_copies=lambda *_which: None,
            _place_levels=lambda: None,
            _piece_moves=lambda: types.SimpleNamespace(
                stories=lambda block: block["many"], each_story=each_story),
            table_draws=lambda block: [Draw("main", None, 0, 1, (block["start"], block["count"]))],
            wall_draw=lambda run: Draw("main", None, 0, 1, run))
        renderer.draws_by_story = types.MethodType(
            gl_viewer.GLMeshRenderer.draws_by_story, renderer)
        layout = tables.Layout({"u_mode": "int"})
        run = gl_depth_table.Run(card, types.SimpleNamespace(layout=layout, first=0))
        place = gl_shader_versions.Location(0, "u_mode")
        run.draw(renderer, types.SimpleNamespace(groups=(None, groups)),
                 lambda _material, mode: renderer.gl.glUniform1i(place, mode), int)
        # Walls 9 and 0, then 3 and 12, again 3 and 12, and 12 alone.
        self.assertEqual(struct.unpack("<7I", card.filled[2]), (0, 1, 1, 1, 1, 1, 1))
        self.assertEqual(struct.unpack("<35I", card.filled[3])[2::5], (9, 0, 3, 12, 3, 12, 12))
        self.assertEqual(card.drawn, [(0, 0, 2), (2, 40, 2), (4, 80, 2), (6, 120, 1)])
        self.assertEqual(told, [(0, 1), (1, 2), (2, 3)])
        self.assertEqual(struct.unpack("<8i", card.filled[1]), (1, 0, 0, 0, 2, 0, 0, 0))
        self.assertIs(renderer.gl, card)


class ViewerTests(unittest.TestCase):
    def test_a_building_without_shared_meshes_can_use_it(self):
        """Its renderer never makes the buffer of the copies' places."""
        draws, moves = [], types.SimpleNamespace(cut=0, stories=lambda _block: 1)
        block = {"material": 1, "start": 0, "count": 3}
        item = (0.0, block, (1.0,) * 4, 0, 5, 0.5)
        made = gl_viewer._TabledRun(types.SimpleNamespace(
            set_draws=lambda own, stories: draws.extend(own),
            follow=lambda _levels: None, calls=[], stories=[]), None, [item[1:]], [(item, (0, False))])
        viewer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        viewer._block_states = types.SimpleNamespace(table=made)
        viewer._piece_moves = lambda: moves
        viewer._place_levels = lambda: types.SimpleNamespace(stands=0)
        self.assertEqual(viewer._draw_tabled([item]), [])
        self.assertEqual([draw.corners for _cull, _row, draw in draws], [(0, 3)])

    def test_an_opened_building_keeps_its_draw_lists(self):
        """What is cut comes in a new pair with every question."""
        made, moves, numbers, split = [], mock.Mock(), object(), object()
        type(moves).cut = mock.PropertyMock(side_effect=lambda: (numbers, split))
        moves.stories.return_value = 1
        item = (0.0, {"material": 1, "start": 0, "count": 3}, (1.0,) * 4, 0, 5, 0.5)
        viewer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        viewer._block_states = types.SimpleNamespace(table=gl_viewer._TabledRun(
            types.SimpleNamespace(set_draws=lambda *own: made.append(own),
                                  follow=lambda _levels: None, calls=[], stories=[]),
            None, [item[1:]], [(item, (0, False))]))
        viewer._piece_moves = lambda: moves
        viewer._place_levels = lambda: types.SimpleNamespace(stands=0)
        for _picture in range(3):
            viewer._draw_tabled([item])
        self.assertEqual(len(made), 1)


if __name__ == "__main__":
    unittest.main()
