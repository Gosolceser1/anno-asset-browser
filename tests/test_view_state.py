"""A new view of the same asset takes over what the user set up in the old."""
import sys
import time
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import view_state  # noqa: E402

try:
    import anno_asset_browser as browser_module
except Exception:  # noqa: BLE001 - needs Pillow and Tk
    browser_module = None


class _Var:
    def __init__(self, value):
        self.value = value

    def get(self):
        return self.value

    def set(self, value):
        self.value = value


class _Viewer:
    """The parts of MeshViewer that the state is read from."""

    def __init__(self, names):
        self.model = SimpleNamespace(
            materials=dict.fromkeys(range(len(names))),
            material_info={i: {"material_name": name} for i, name in enumerate(names)})
        self.yaw, self.pitch, self.zoom, self.pan = 0.0, 0.0, 1.0, [0.0, 0.0]
        self.center, self.radius = [0.0, 0.0, 0.0], 1.0
        self._has_interacted = False
        self.play, self.anim_speed = _Var(True), _Var("1x")
        self.wireframe, self.show_overlays = _Var(False), _Var(False)
        self.hidden_materials, self.selected_material = set(), None
        self.outliner = self.lighting_panel = None
        self._anim_time = self._anim_start = 0.0
        self.canvas = SimpleNamespace(focus_get=lambda: None)
        self.calls = []

    def set_hidden(self, hidden):
        self.hidden_materials = set(hidden)

    def select_material(self, material):
        self.selected_material = material

    def on_select(self, material):
        self.calls.append(f"material {material}")

    def cover(self, covered):
        self.calls.append("covered" if covered else "seen")

    def _speed(self):
        return float(self.anim_speed.get().rstrip("x"))

    def _sync_play_button(self):
        self.calls.append("button")

    def _on_wireframe(self):
        self.calls.append("wireframe")


class ViewStateTests(unittest.TestCase):
    def _old(self):
        old = _Viewer(["wall", "roof", "door"])
        old.yaw, old.zoom, old.center, old.radius = 1.5, 3.0, [4.0, 5.0, 6.0], 0.7
        old._has_interacted = True
        old.play.set(False)
        old.anim_speed.set("0.5x")
        old.wireframe.set(True)
        old._anim_time = 7.0
        old.hidden_materials, old.selected_material = {1}, 2
        return old

    def test_everything_goes_along_and_parts_are_found_by_name(self):
        new = _Viewer(["door", "wall", "roof"])     # another LOD, another order
        view_state.ViewState.of(self._old()).give(new)
        self.assertEqual((new.yaw, new.zoom, new.center, new.radius),
                         (1.5, 3.0, [4.0, 5.0, 6.0], 0.7))
        self.assertEqual((new.hidden_materials, new.selected_material), ({2}, 0))
        self.assertEqual((new.play.get(), new.anim_speed.get(), new._anim_time),
                         (False, "0.5x", 7.0))
        self.assertTrue(new.wireframe.get())
        self.assertIn("wireframe", new.calls)

    def test_a_texture_that_is_open_large_stays_open(self):
        old, new, shown = self._old(), _Viewer(["wall"]), []
        old.large_texture = SimpleNamespace(state=lambda: ("its line", 2))
        new.large_texture = SimpleNamespace(show=lambda *texture: shown.append(texture))
        view_state.ViewState.of(old).give(new)
        old.large_texture = SimpleNamespace(state=lambda: None)
        view_state.ViewState.of(old).give(new)
        self.assertEqual(shown, [("its line", 2)])

    def _pair(self, texture=None):
        """The views of a swap: *old* with the large *texture* open, *new* that got its state;
        ``new.coming``: what it still waits for, a texture or the pieces."""
        old, new = self._old(), _Viewer(["door", "wall", "roof"])
        old.gone, new.coming = [], set()
        old._cancel_anim, new.lower = lambda: None, lambda behind: self.assertIs(behind, old)
        old.destroy = lambda: old.gone.append(True)
        old.winfo_exists, new.winfo_exists = lambda: not old.gone, lambda: True
        new._gl_failed, new._gpu_stats = False, {}
        old.large_texture = SimpleNamespace(state=lambda: texture)
        new.large_texture = SimpleNamespace(
            is_coming=lambda: "texture" in new.coming, view=texture and "its picture",
            state=lambda: texture, show=lambda *shown: new.calls.append(("shows", *shown)),
            close=lambda: new.calls.append("texture closed"))
        film = SimpleNamespace(leave=lambda: None)
        old.exploded = SimpleNamespace(film=film, state=lambda: ("how far", "what is clicked"))
        new.exploded = SimpleNamespace(
            film=film,
            is_coming=lambda: "pieces" in new.coming, restore=lambda state: new.calls.append(state))
        given = view_state.ViewState.of(old)
        given.give(new)
        new.calls.clear()
        old._anim_after, old.is_moving = None, lambda: True
        old._schedule_anim = lambda: old.calls.append("plays on")
        old.exploded.say_finding = lambda: old.calls.append("said")
        new.exploded.takes_long = lambda: False
        return old, new, given

    def test_the_old_view_plays_on_while_only_the_pieces_are_looked_for(self):
        old, new, given = self._pair()
        new.coming, later = {"pieces"}, []
        view_state.swap(old, new, lambda _ms, call: later.append(call), given)
        later.pop()()
        self.assertEqual(old.calls, [])     # the new one is not drawn yet: it needs the card
        new._gpu_stats["frames"] = 1
        later.pop()()
        self.assertEqual(old.calls, ["plays on"])
        since = time.perf_counter() - old._anim_start
        self.assertAlmostEqual(old._anim_time, since * old._speed(), delta=0.5)     # where it stopped
        old._anim_after = "after#1"         # and now its own ticks go on
        later.pop()()
        new.exploded.takes_long = lambda: True
        later.pop()()
        self.assertEqual(old.calls, ["plays on", "said"])

    def test_a_texture_opened_meanwhile_goes_along_and_the_view_is_not_stuck_under_it(self):
        old, new, given = self._pair()
        view_state.swap(old, new, lambda _ms, call: call(), given, tries=0)
        self.assertIn("seen", new.calls)
        old, new, given = self._pair()
        old.large_texture.state = lambda: ("its line", 1, None)
        new._gpu_stats["frames"] = 1
        view_state.swap(old, new, lambda _ms, call: call(), given)
        self.assertIn(("shows", "its line", 1, None), new.calls)
        self.assertIn("seen", new.calls)        # until the picture of it is there

    def test_the_old_view_stays_until_the_new_one_shows_the_same(self):
        for in_the_old in (("its line", 2, None), None):    # None: it was closed just now
            old, new, given = self._pair(in_the_old)
            new.coming = {"texture", "pieces"}
            later = []
            view_state.swap(old, new, lambda _ms, call: later.append(call), given)
            self.assertEqual(new.calls, ["covered"])        # nobody sees it play yet
            new._gpu_stats["frames"] = 1        # it has drawn, but its texture is not read
            for came in ("texture", "pieces"):
                later.pop()()
                self.assertEqual((len(later), old.gone), (1, []))
                new.coming.remove(came)
            later.pop()()
            self.assertEqual((later, old.gone), ([], [True]))
            self.assertEqual(new.calls[1:], ["material 0"] + (
                [] if in_the_old else ["texture closed", "seen"]))

    def test_what_the_user_does_in_the_old_view_meanwhile_goes_along(self):
        old, new, given = self._pair()
        new._gpu_stats["frames"] = 1
        new.coming, later = {"pieces"}, []
        new.radius, new._anim_time = 0.9, 8.5   # its own, and it was not seen that long
        view_state.swap(old, new, lambda _ms, call: later.append(call), given)
        later.pop()()
        old.yaw, old.selected_material = 2.5, None
        old.exploded.state = lambda: ("how far", "another one")
        new.coming = set()
        later.pop()()
        self.assertEqual((new.yaw, new.selected_material, new.radius, new._anim_time),
                         (2.5, None, 0.7, 7.0))
        self.assertIn(("how far", "another one"), new.calls)

    def test_a_new_view_keeps_its_own_when_nothing_was_done_in_the_old(self):
        old, new, given = self._pair()
        new._gpu_stats["frames"], new.radius = 1, 0.9
        view_state.swap(old, new, None, given)
        self.assertEqual(new.radius, 0.9)
        self.assertNotIn(("how far", "what is clicked"), new.calls)

    def test_an_exploded_view_that_was_closed_meanwhile_stays_closed(self):
        old, new, given = self._pair()
        new._gpu_stats["frames"], new.show_exploded = 1, _Var(True)
        new.exploded.shown = lambda: new.calls.append("closed")
        old.exploded.state = lambda: None
        view_state.swap(old, new, None, given)
        self.assertIn("closed", new.calls)
        self.assertFalse(new.show_exploded.get())

    def test_another_sequence_starts_at_its_beginning(self):
        new = _Viewer(["wall"])
        view_state.ViewState.of(self._old()).give(new, same_clock=False)
        self.assertEqual(new._anim_time, 0.0)

    def test_the_state_keeps_no_list_of_the_old_view(self):
        old = self._old()
        state = view_state.ViewState.of(old)
        old.center[0] = 99.0
        self.assertEqual(state.camera["center"][0], 4.0)


@unittest.skipIf(browser_module is None, "needs Pillow and Tk")
class BrowserViewTests(unittest.TestCase):
    def _browser(self, exact):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path, browser.current_model_path = "data/a.cfg", "x"
        browser._viewer_shows = ("data/a.cfg", "x")
        browser.mesh_viewer = SimpleNamespace(
            winfo_exists=lambda: 1, model=SimpleNamespace(ground={"exact": exact}))
        browser.started = []
        browser._start_cfg_package_preview = browser.started.append
        return browser

    def test_moving_the_ground_builds_nothing_again(self):
        browser = self._browser(exact=True)
        browser.set_ground(-0.5)
        self.assertEqual(browser.started, [])
        self.assertEqual(browser._picked_ground("data/a.cfg"), -0.5)

    def test_people_who_need_new_paths_are_built_again(self):
        browser = self._browser(exact=False)
        browser.set_ground(-0.5)
        self.assertEqual(browser.started, ["data/a.cfg"])

    def test_the_view_already_open_is_recognised(self):
        browser = self._browser(exact=True)
        self.assertTrue(browser._shows_current())
        self.assertFalse(browser._shows_current("y"))
        browser.mesh_viewer = None
        self.assertFalse(browser._shows_current())


if __name__ == "__main__":
    unittest.main()
