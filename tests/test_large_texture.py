"""A texture of the card, large over the 3D view."""
import io
import os
import sys
import tkinter as tk
import unittest
from tkinter import ttk
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

from PIL import Image  # noqa: E402

import anno_asset_browser as browser  # noqa: E402
import auto_hide_bar  # noqa: E402
import exploded_card  # noqa: E402
import image_view  # noqa: E402
import large_texture  # noqa: E402
import mesh_viewer  # noqa: E402
from one_line_label import OneLineLabel  # noqa: E402
from texture_strip import TexturesLine  # noqa: E402

NAMES = ("diff", "norm", "mask")
FILES = tuple(("a.cfg", f"data/x/roof_{name}.psd") for name in NAMES)
ROOF = TexturesLine("Textures", "", FILES)
COLORS = {"fg": "#ffffff", "log_bg": "#101418"}


class LargeTextureTests(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as error:
            self.skipTest(str(error))
        self.root.withdraw()
        self.addCleanup(self.root.destroy)
        self.viewer = viewer = tk.Frame(self.root, width=600, height=500)
        viewer.pack()
        self.asked = []             # (file, what to call with its picture)
        viewer.canvas, viewer.colors = tk.Canvas(viewer), COLORS
        viewer.on_large_texture = lambda file, done: self.asked.append((file, done))
        viewer.cover, viewer._flash_hint = mock.Mock(), mock.Mock()
        self.large = large_texture.LargeTexture(viewer)

    def answer(self, size=(64, 64), there=True):
        """The picture that was asked for last is read; its path."""
        file, done = self.asked[-1]
        done(Image.new("RGB", size) if there else None, False)
        self.root.update_idletasks()
        return file[1]

    def place_said(self):
        """What the bar says of the place among the textures, and the name above it."""
        def below(widget):
            for child in widget.winfo_children():
                if child.winfo_class() == "TLabel":
                    yield str(child.cget("text"))
                yield from below(child)
        said = list(below(self.large._page))
        return said[0], next(text for text in said if " of " in text)

    def test_it_covers_the_view_until_it_is_closed(self):
        self.large.show(ROOF, 1)
        self.assertIsNone(self.large.view)          # it is still being read
        self.assertEqual(self.answer(), FILES[1][1])
        self.assertEqual(self.place_said(), ("roof_norm.psd", "2 of 3"))
        self.viewer.cover.assert_called_once_with(True)
        self.assertEqual(self.large.state(), (ROOF, 1, None))
        page = self.large._page
        head, _view = page.pack_slaves()
        back = head.pack_slaves()[0]
        self.assertEqual(back.cget("text"), large_texture.BACK)
        back.invoke()
        self.assertFalse(page.winfo_exists())
        self.assertIsNone(self.large.view)
        self.assertIsNone(self.large.state())
        self.viewer.cover.assert_called_with(False)

    def test_a_narrow_window_cuts_the_help_and_not_the_buttons(self):
        self.large.show(ROOF, 0)
        self.answer()
        *others, last = self.large.view._facts.master.pack_slaves()
        self.assertEqual(last.cget("text"), image_view.HELP + " · Esc: back")
        self.assertIn("Fit", [str(each.cget("text")) for each in others])

    def test_the_arrows_go_through_the_textures_of_the_material_and_keep_the_place(self):
        self.large.show(ROOF, 2)
        self.answer((200, 200))
        self.large.view._zoom_at(10, 20, 8.0)
        width, left, top = self.large.view.look()
        self.large.show(ROOF, 3, step=1)            # after the last comes the first
        self.assertEqual(self.answer((100, 100)), FILES[0][1])
        self.assertEqual(self.large.view.look(), (width, left, top))
        self.assertEqual(len(self.viewer.winfo_children()), 2)      # the canvas and one page

    def test_over_another_view_the_same_part_of_it_is_shown(self):
        self.large.show(ROOF, 1)
        self.answer()
        self.large.view._zoom_at(10, 20, 8.0)
        state, look = self.large.state(), self.large.view.look()
        other = large_texture.LargeTexture(self.viewer)
        other.show(*state)
        self.assertEqual((other.is_coming(), other.state()), (True, state))
        self.answer()
        self.assertEqual((other.is_coming(), other.view.look()), (False, look))
        other.close()
        other.show(ROOF, 1)                         # a click shows all of it
        self.answer()
        self.assertIsNone(other.view.look())

    def test_textures_of_several_materials_are_shown_whole_each_time(self):
        first_of_each = ROOF._replace(same_kind=True)
        self.large.show(first_of_each, 0)
        self.answer()
        self.large.view._zoom_at(10, 20, 8.0)
        self.large.show(first_of_each, 1, step=1)
        self.answer()
        self.assertIsNone(self.large.view.look())

    def test_of_many_steps_only_the_last_is_read(self):
        self.large.show(ROOF, 0)
        for number in (1, 2, 1):
            self.large.show(ROOF, number, step=1)
        self.assertEqual(len(self.asked), 1)
        self.answer()
        self.assertIsNone(self.large.view)          # that one is not wanted any more
        self.assertEqual([file for file, _done in self.asked], [FILES[0], FILES[1]])
        self.answer()
        self.assertEqual(self.place_said()[1], "2 of 3")

    def test_one_without_a_picture_is_passed_over_in_both_directions(self):
        for step, last in ((1, 2), (-1, 1)):
            self.large.show(ROOF, 0)
            self.answer()
            self.large.show(ROOF, step, step=step)
            self.answer(there=False)
            self.answer()
            self.assertEqual(self.large.state(), (ROOF, last, None))
            self.large.close()

    def test_the_only_picture_stays_and_none_at_all_is_said(self):
        self.large.show(ROOF, 0)
        self.answer(there=False)
        self.viewer._flash_hint.assert_called_once_with(
            large_texture.NOT_READ.format("roof_diff.psd"))
        self.assertIsNone(self.large.state())
        self.large.show(ROOF, 0)
        self.answer()
        self.large.show(ROOF, 1, step=1)
        self.answer(there=False)
        self.answer(there=False)
        self.assertEqual((self.large.state(), len(self.asked)), ((ROOF, 0, None), 4))
        self.viewer._flash_hint.assert_called_once()

    def test_what_was_closed_or_replaced_while_it_is_read_does_not_come(self):
        self.large.show(ROOF, 0)
        self.large.close()
        self.answer()
        self.assertIsNone(self.large.view)
        self.large.show(ROOF, 0)
        self.viewer.destroy()
        self.answer()
        self.assertIsNone(self.large.view)

    def test_nothing_of_the_view_comes_over_it(self):
        viewer = self.viewer
        viewer._label_style, viewer.on_icon, viewer.on_texture = "TLabel", None, None
        viewer._destroyed, viewer._hint_label = False, OneLineLabel(viewer)
        bar = ttk.Frame(viewer)
        viewer._auto_hide = auto_hide_bar.AutoHideBar(bar, None, viewer.canvas)
        card = exploded_card.Card(viewer)
        card.show(("Kiln", "", (("Size", "4 × 2"),)))
        self.large.show(ROOF, 0)
        self.answer()
        card.show(("Another", "", (("Size", "4 × 2"),)))
        mesh_viewer.MeshViewer._flash_hint(viewer, "Copied")
        viewer._auto_hide._show()
        self.assertEqual(viewer.winfo_children(), [     # the lowest first
            viewer.canvas, card._frame, viewer._hint_label, bar, self.large._page])


class ViewerTests(unittest.TestCase):
    def test_a_covered_view_stands_still_and_goes_on_at_once(self):
        viewer = SimpleNamespace(
            canvas=mock.Mock(winfo_viewable=lambda: 1), _cancel_anim=mock.Mock(),
            render=mock.Mock(), _schedule_anim=mock.Mock(),
            winfo_toplevel=lambda: SimpleNamespace(state=lambda: "normal"))
        for covered in (True, False):
            mesh_viewer.MeshViewer.cover(viewer, covered)
            self.assertEqual(mesh_viewer.MeshViewer._viewer_visible(viewer), not covered)
        viewer._cancel_anim.assert_called_once_with()
        viewer.render.assert_called_once_with()
        viewer._schedule_anim.assert_called_once_with()     # one picture does not start the clock


class BrowserTests(unittest.TestCase):
    def read(self, path, read_bytes):
        """What is said of a texture that the archives hold as *path*."""
        posted, done = [], mock.Mock()
        tab = mock.Mock(_texture_file=lambda cfg, name: path, _read_bytes=read_bytes,
                        entries={path: ("archive", "entry")})
        tab.app.queue.put = posted.append
        browser.AssetBrowser._read_large_texture(tab, FILES[1], done)
        done.assert_not_called()                    # only on the UI thread
        (kind, call), = posted
        self.assertEqual(kind, "call")
        call()
        return done.call_args[0]

    def test_a_texture_comes_in_its_own_size_and_with_what_its_alpha_is(self):
        def written(_archive, _entry):
            data = io.BytesIO()
            Image.new("RGBA", (300, 200), (1, 2, 3, 4)).save(data, "PNG")
            return data.getvalue()
        for path, is_data in (("data/x/roof_norm.png", True), ("data/x/roof_diff.png", False)):
            picture, solid = self.read(path, written)
            self.assertEqual((picture.size, picture.mode, solid), ((300, 200), "RGBA", is_data))

    def test_without_a_file_or_with_a_damaged_one_there_is_no_picture(self):
        self.assertEqual(self.read("", mock.Mock())[0], None)
        self.assertEqual(self.read("data/x/roof_norm.png", lambda *_entry: b"no picture")[0], None)

    def test_copy_takes_the_large_texture_and_not_the_view_under_it(self):
        picture = Image.new("RGB", (30, 20))
        shown = mock.Mock(picture=lambda: picture)
        tab = mock.Mock(mesh_viewer=mock.Mock(large_texture=mock.Mock(view=shown)))
        with mock.patch.object(browser.clip_image, "copy") as copy:
            browser.AssetBrowser.copy_picture(tab)
        self.assertIs(copy.call_args[0][0], picture)
        tab.mesh_viewer._gl.capture.assert_not_called()


if __name__ == "__main__":
    unittest.main()
