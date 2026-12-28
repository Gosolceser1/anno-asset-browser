"""How the light falls on the guns, their crews and the archers (gl_figure_surface)."""
import re
import sys
import unittest
from array import array
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import artillery  # noqa: E402
import figures  # noqa: E402
import gl_figure_surface as surface  # noqa: E402
import gl_figures  # noqa: E402
import gun_ground  # noqa: E402
import rust_debris  # noqa: E402


def body(text, name):
    """The GLSL function *name* in *text*, without its spaces and remarks."""
    found = re.search(r"\n\w+ " + name + r"\(.*?\n}", text, re.S)
    return re.sub(r"\s+", "", re.sub(r"//[^\n]*", "", found.group(0)))


class SurfaceTests(unittest.TestCase):
    def test_the_formulas_are_those_the_building_is_drawn_with(self):
        building = Path(surface.__file__).with_name("gl_viewer.py").read_text("utf-8")
        for name in ("engine_d_ggx", "engine_g1", "engine_vis_schlick",
                     "engine_fresnel_schlick_spherical", "env_brdf", "tangent_frame"):
            self.assertEqual(body(surface.GLSL, name), body(building, name), name)

    def test_all_it_sets_is_in_the_shader(self):
        for name in gl_figures.UNIFORMS:
            self.assertRegex(gl_figures.VERTEX_SHADER + gl_figures.FRAGMENT_SHADER,
                             rf"\b{name}\b")

    def test_each_game_and_a_studio_world(self):
        light = {"model": 2, "sky": (1, 2, 3), "sun_ao": 0.5, "ao_intensity": 1.0}
        found = surface.shine(light, (7, 8, 9, 4.0), 0.3)
        self.assertEqual((found.game, found.cubes, found.shares), (2, (7, 8, 9, 4.0),
                                                                   (0.5, 0.0, 1.0)))
        self.assertEqual(surface.shine(dict(light, model=1), None, None).cubes, (0, 0, 0, 0.0))
        self.assertEqual(surface.shine(None, (7, 8, 9, 4.0), 0.3).game, 0)

    def test_where_the_camera_stands(self):
        view = (0, 0, 1, 0, 0, 1, 0, 0, -1, 0, 0, 0, 3, -2, 5, 1)     # turned by a quarter
        self.assertEqual(surface.eye_of(view), (-5, 2, 3))

    def test_dyes(self):
        self.assertEqual([surface._dyes(own) for own in (
            {}, {"has_dye": 1}, {"has_dye": 2}, {"has_dye": 2, "dye_channels": 2})], [0, 1, 1, 2])


class Card:
    """Notes what is sent to it and drawn."""

    def __init__(self):
        self.sent, self.drawn = {}, []

    def glUniformMatrix4fv(self, place, count, _turned, numbers):
        self.sent[place] = list(numbers[:16 * count])

    def glDrawArraysInstanced(self, _kind, first, count, copies):
        self.drawn.append((first, count, copies, self.sent["stands"]))


class StandsTests(unittest.TestCase):
    def test_all_bits_of_a_kind_are_drawn_some_at_a_time_in_their_order(self):
        many = 2 * gl_figures.MOST_STANDS + 5
        numbers = array("f", range(16 * many))
        figures_pass = gl_figures.FiguresPass.__new__(gl_figures.FiguresPass)
        figures_pass.gl = card = Card()
        figures_pass._paint_at_once(
            {"u_stands": "stands", "u_joints": "joints"}, SimpleNamespace(joints=1),
            rust_debris.Stands(numbers, array("f", range(16))), 3, 36)
        self.assertEqual([own[:3] for own in card.drawn],
                         [(3, 36, 64), (3, 36, 64), (3, 36, 5)])
        self.assertEqual([at for own in card.drawn for at in own[3]], list(numbers))
        self.assertEqual(card.sent["joints"], list(range(16)))


class FigureTests(unittest.TestCase):
    def model(self):
        triangle = ((0, 0, 0), (1, 0, 0), (0, 1, 0)), ((0, 0), (1, 0), (0, 1))
        return SimpleNamespace(
            triangles=[(*triangle, 0), (*triangle, 1)], vertex_skin=None, skin=None,
            triangle_normals=[((1.0, 0.0, 0.0),) * 3, None],
            material_surfaces={0: {"metallic": 1.0}},
            material_maps={"normal": {0: "n", 1: None}, "metallic_roughness": {1: "m"}})

    def test_it_takes_the_normals_and_maps_of_the_game(self):
        figure = figures.figure(self.model())
        self.assertEqual(list(figure.corners[5:8]), [1.0, 0.0, 0.0])
        at = 3 * figures.FLOATS + 5
        self.assertNotEqual(list(figure.corners[at:at + 3]), [1.0, 0.0, 0.0])
        self.assertEqual(figure.maps, {"normal": {0: "n"}, "metallic_roughness": {1: "m"},
                                       "dye": {}})

    def test_a_gun_in_parts_keeps_them_and_its_painted_ground_is_apart(self):
        whole = figures.figure(self.model())
        [(own, _joints)] = artillery.split(artillery.without(whole, {1}))
        self.assertEqual((own.surfaces, own.maps["normal"]), (whole.surfaces, {0: "n"}))
        self.assertEqual(own.maps["metallic_roughness"], {})
        self.assertEqual([run[0] for run in artillery.only(whole, {1}).runs], [1])

    def test_each_game_has_its_own_earth(self):
        for game, asked in gun_ground.EARTH.items():
            said = []
            browser = SimpleNamespace(_load_material_texture=lambda path, _gun: said.append(path))
            found = gun_ground.load(browser, game, "gun.cfg", (), lambda *a, **k: said.append(k))
            self.assertEqual((said[0], found.earth), (asked, None))
            self.assertIn("NOT FOUND", said[1]["reason"])


if __name__ == "__main__":
    unittest.main()
