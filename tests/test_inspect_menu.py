"""The Inspect menu: each entry switches, draws and says what it shows."""
import os
import sys
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import gl_viewer  # noqa: E402
import viewer_menu  # noqa: E402

SWITCHES = {"Parts and materials": ("show_outliner", "_on_outliner"),
            "Wireframe": ("wireframe", "_on_wireframe"),
            "Light and particle markers": ("show_overlays", "render"),
            "Bones": ("show_bones", "_on_bones"),
            "Dummies, blockers and lights": ("show_ifo", "_on_ifo"),
            "Front and back of surfaces": ("face_orientation", "_on_face_orientation"),
            "Walls seen from inside": ("back_faces", "render"),
            "Times over the picture": ("show_speed", "_on_speed_line"),
            "Trace slow frames": ("trace_frames", "on_trace_frames")}


class InspectMenu(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        self.root.withdraw()
        self.viewer = mock.Mock(selected_material=None, hidden_materials=set(), colors={})
        self.viewer.model = SimpleNamespace(
            skin=SimpleNamespace(names=("a", "b")), anno_lights=[{}], anno_particles=[{}] * 3,
            anno_ifo={"boxes": [{"kind": "Dummy"}] * 2 + [{"kind": "HitBox"}], "outlines": []})
        for name in ("perspective", *(name for name, _on in SWITCHES.values())):
            setattr(self.viewer, name, tk.BooleanVar(self.root, name == "back_faces"))
        self.viewer.grid_look = tk.StringVar(self.root)
        self.viewer._hint_label.cget.side_effect = lambda _what: (
            self.viewer._flash_hint.call_args.args[0] if self.viewer._flash_hint.called else "")
        menu = tk.Menu(self.root, tearoff=False)
        viewer_menu.fill_view(menu, self.viewer, levels=(), plays=True, markers=True,
                              plot=False, ground=False, apart=False, paint=lambda _menu: None)
        self.inspect = menu.nametowidget(menu.entrycget("Inspect", "menu"))

    def test_every_entry_switches_and_calls_its_command(self):
        labels = [self.inspect.entrycget(at, "label")
                  for at in range(self.inspect.index("end") + 1)]
        self.assertEqual(labels, [*SWITCHES, "Find what slows it down"])
        self.inspect.invoke("end")
        self.viewer.find_bottleneck.assert_called_once_with()
        for label, (name, command) in SWITCHES.items():
            before = getattr(self.viewer, name).get()
            getattr(self.viewer, command).reset_mock()
            self.inspect.invoke(label)
            self.assertEqual(getattr(self.viewer, name).get(), not before, label)
            getattr(self.viewer, command).assert_called_once_with()

    def test_it_says_what_it_shows_until_it_is_switched_back(self):
        for label, said in (("Light and particle markers",
                             "Yellow: 1 light. Blue: 3 smoke, fire and other effects"),
                            ("Bones", "In orange: 2 bones"),
                            ("Dummies, blockers and lights",
                             "Lines of the .ifo file: 2 dummies, 1 hit box"),
                            ("Front and back of surfaces", viewer_menu.SIDES_NOTE),
                            ("Walls seen from inside", viewer_menu.INSIDE_NOTE)):
            self.viewer._flash_hint.reset_mock()
            self.viewer._hint_label.place_forget.reset_mock()
            self.inspect.invoke(label)
            self.viewer._flash_hint.assert_called_once_with(said)
            self.viewer._hint_label.place_forget.assert_not_called()
            self.inspect.invoke(label)
            self.viewer._flash_hint.assert_called_once()
            self.viewer._hint_label.place_forget.assert_called_once_with()

    def test_none_is_said_in_words(self):
        self.assertEqual(viewer_menu.counted(0, "light"), "no lights")


class Markers(unittest.TestCase):
    def test_every_light_and_effect_has_its_marker(self):
        """Not only the first 32 and 48, as it was."""
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl = mock.MagicMock()
        renderer.background = (0.1, 0.1, 0.1)
        renderer.vao = renderer.vbo = renderer._overlay_vao = renderer._overlay_vbo = 1
        renderer._overlay_key = None
        renderer.model = SimpleNamespace()
        viewer = SimpleNamespace(center=(0, 0, 0), radius=5.0, exploded=None, explosion=None,
                                 yaw=0.0, pitch=0.0, zoom=1.0)
        light = (0, 0, 0), 5.0, 1.0, (0, 0, 9)

        def vertices(number, effects):
            """Of the lines for so many lights and effects."""
            renderer._overlay_key = None
            renderer.model.anno_particles = [{"pos": (i, 0, 0)} for i in range(effects)]
            renderer._build_overlays(viewer, [{"pos": (0, i, 0)} for i in range(number)])
            return [sum(count for _start, count, color in renderer._overlay_batches
                        if color == wanted)
                    for wanted in ((0.95, 0.72, 0.28), (0.42, 0.78, 0.92))]

        with mock.patch.object(renderer, "_compute_scene_light", return_value=light), \
                mock.patch.multiple(renderer, create=True, _sun_dir=(0, 1, 0),
                                    _scene_light_pos=(0, 5, 0)):
            one = vertices(1, 1)
            self.assertEqual(vertices(40, 70), [40 * one[0], 70 * one[1]])


if __name__ == "__main__":
    unittest.main()
