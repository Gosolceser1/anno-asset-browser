"""The exploded view of another LOD goes on where the one before was: ExplodedTool.state
and restore."""
import os
import sys
import unittest
from unittest import mock

sys.path[:0] = [os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"),
                os.path.dirname(os.path.abspath(__file__))]

import asset_facts  # noqa: E402
import exploded_tool  # noqa: E402
from part_rows import PartRows  # noqa: E402
from test_same_piece import (  # noqa: E402
    BARREL, FINE, GROUND, IRON, LAMP, SHUTTER, UPPER, WALL, lod, thing_at)

COARSE = (2, IRON, [BARREL]), (1, WALL, [LAMP, UPPER, GROUND])      # its shutter is painted on
FACTS = asset_facts.Facts("House", "", (), (("GUID", "7"),))


def tool_on(made):
    """An ExplodedTool in a viewer of the model *made* that is still behind another one."""
    viewer = mock.Mock(model=made, explosion=None, selected_material=None, yaw=0.3, lods_of=None,
                       engine_files=None, _destroyed=False, _gl_failed=False, _covered=True)
    viewer.bones_now.return_value = None
    viewer.posed_lights.return_value = []
    viewer.select_material.side_effect = (
        lambda material: setattr(viewer, "selected_material", material))
    tool = exploded_tool.ExplodedTool(viewer)
    tool.control, tool.frame, tool.card = mock.Mock(), mock.Mock(), mock.Mock()
    tool._frame_camera, tool._make_room = mock.Mock(), mock.Mock()
    return tool


def ready(tool):
    """*tool* once its search is over and what it found is in the picture."""
    tool._worker.join(20)
    tool._look()
    with mock.patch.object(tool, "_busy", return_value=False), mock.patch.object(tool, "show_tree"):
        tool.after_frame()
    return tool


def opened(made):
    """The tool of a view of *made*, taken apart, where the facts are known."""
    tool = tool_on(made)
    tool._told(FACTS)
    tool.choose(1.0)
    ready(tool).viewer.explosion.open_to(1.0, at_once=True)
    return tool


def click(tool, number, name, point):
    """A click on *number* at *point* of the closed model, on the material called *name*."""
    explosion, gl = tool.viewer.explosion, tool.viewer._gl
    gl.picked_piece = number
    gl.picked_point = tuple(a + b for a, b in zip(point, explosion.offset_of(number)))
    material = next(own for own, info in tool.viewer.model.material_info.items()
                    if info["material_name"] == name)
    tool.viewer.selected_material = tool.clicked(material)


def title(tool):
    return tool._content[1] and tool._content[1][0]


class NextViewTests(unittest.TestCase):
    def setUp(self):
        self.fine, _explosion = lod(*FINE)
        self.coarse, _explosion = lod(*COARSE, names=(IRON, WALL))
        self.first = opened(self.fine)

    def followed(self, by=None, tool=None):
        """The tool of the next view, of the model *by*, once it looks like *tool*."""
        new = tool_on(by or self.coarse)
        new.restore((tool or self.first).state())
        self.assertTrue(new.is_coming())
        self.assertFalse(ready(new).is_coming())
        self.assertEqual(new.viewer.explosion.amount, new.amount)       # nothing glides
        self.assertEqual(new.viewer.explosion.offsets, list(new.viewer.explosion.goal()))
        return new

    def pick(self, box, name=WALL):
        click(self.first, thing_at(self.first.viewer.explosion, box), name, box[0])

    def test_a_small_thing_stays_clicked(self):
        self.pick(BARREL, IRON)
        new = self.followed()
        barrel = thing_at(new.viewer.explosion, BARREL)
        self.assertEqual(new.chosen_pieces(), {barrel})
        self.assertEqual((new.viewer.selected_material, title(new)), (0, title(self.first)))
        self.assertEqual(title(new), "iron")
        self.assertEqual(new._entry, {"text": "entry 2"})
        self.assertEqual(self.followed(self.fine, new).chosen_pieces(),
                         self.first.chosen_pieces())

    def test_the_clicked_floor_stays_clicked(self):
        for floor, height in enumerate((1.5, 3.5)):
            number = self.first.viewer.explosion.way.group.units[0][floor][0]
            click(self.first, number, WALL, (3.5, height, 0.0))
            new = self.followed()
            self.assertEqual((new._clicked, title(new)), ((0, floor), title(self.first)))
            self.assertEqual(new.viewer.selected_material, 1)

    def test_a_row_of_the_parts_list_stays_chosen(self):
        def rows(tool):
            return PartRows(tool.viewer.explosion, tool.labels, tool.viewer.model.triangles)
        annex = ((4.01, 0, 0), (7, 1.9, 4))
        self.first = opened(lod((1, WALL, [GROUND, annex, UPPER, LAMP]))[0])
        by = lod((1, WALL, [LAMP, annex, UPPER, GROUND]))[0]
        of_all = {rows(self.first).key_of(number) for number in range(4)}
        self.assertEqual({(piece is None, thing is None) for _part, _unit, piece, thing in of_all},
                         {(True, True), (False, True), (False, False)})
        for key in {*of_all, (0, 0, None, None), (0, None, None, None)}:
            self.first.choose_row(rows(self.first), key)
            new = self.followed(by)
            chosen = new.chosen_key(rows(new))
            self.assertEqual([number is None for number in chosen],
                             [number is None for number in key])
            self.assertEqual((chosen[:2], title(new)), (key[:2], title(self.first)))
            self.assertEqual({new.viewer.model.material_info[own]["material_name"]
                              for own in new._outlined}, {WALL})

    def test_what_is_open_alone_stays_open_and_the_way_back_is_the_same(self):
        self.first.choose(0.6)
        self.first.viewer.explosion.open_to(0.6, at_once=True)
        self.first.open_there(0, 1)
        for inside in (1.0, 0.3):
            self.first.choose(inside)
            new = self.followed()
            explosion = new.viewer.explosion
            self.assertEqual((explosion.part, explosion.unit, new.amount), (0, 1, inside))
            self.assertTrue(new.go_back())
            self.assertEqual((explosion.part, new.amount), (None, 0.6))

    def test_where_what_was_open_alone_is_missing_all_of_it_is_as_open_as_before(self):
        self.first.choose(0.6)
        self.first.viewer.explosion.open_to(0.6, at_once=True)
        shutter = thing_at(self.first.viewer.explosion, SHUTTER)
        self.first.open_there(*PartRows(
            self.first.viewer.explosion, None, self.fine.triangles).key_of(shutter))
        self.first.choose(0.8)
        new = self.followed()
        self.assertEqual((new.viewer.explosion.part, new.amount), (None, 0.6))
        new.choose(0.5)
        again = self.followed(self.fine, new)
        self.assertEqual((again.viewer.explosion.part, again.amount), (0, 0.8))
        while again.viewer.explosion.part is not None:      # first to the floor it is on
            self.assertTrue(again.go_back())
        self.assertEqual(again.amount, 0.5)

    def test_what_a_lod_does_not_have_is_told_and_clicked_again_in_one_that_has_it(self):
        self.pick(SHUTTER)
        new = self.followed()
        new.viewer._flash_hint.assert_called_once_with(exploded_tool.NOT_HERE)
        self.assertEqual((new._clicked, new.viewer.selected_material, title(new)),
                         (None, None, "House"))
        again = self.followed(self.fine, self.followed(tool=new))
        self.assertEqual(again.chosen_pieces(), self.first.chosen_pieces())
        new.let_go()                    # but not after the user did something else there
        self.assertIsNone(self.followed(self.fine, new)._clicked)

    def test_nothing_clicked_is_nothing_clicked(self):
        self.first.viewer.selected_material = 0     # chosen in the list of materials
        new = tool_on(self.coarse)
        new.viewer.selected_material = 1            # its number there: ViewState gave it
        new.restore(self.first.state())
        ready(new)
        self.assertEqual((new._clicked, new.viewer.selected_material), (None, 1))
        new.viewer._flash_hint.assert_not_called()

    def test_it_can_catch_up_with_what_was_clicked_meanwhile(self):
        self.pick(LAMP)
        new = self.followed()
        self.pick(BARREL, IRON)
        new.restore(self.first.state())
        self.assertEqual(new.chosen_pieces(), {thing_at(new.viewer.explosion, BARREL)})
        self.assertIsNone(new._worker)      # nothing is looked for a second time

    def test_a_search_that_had_begun_before_finds_it_too(self):
        self.pick(BARREL, IRON)
        new = tool_on(self.coarse)
        new.expect()                        # the View menu was open
        new.restore(self.first.state())
        self.assertEqual(ready(new).chosen_pieces(),
                         {thing_at(new.viewer.explosion, BARREL)})

    def test_the_facts_are_not_asked_for_twice(self):
        self.assertIs(self.followed()._about, FACTS)
        new = self.followed()
        new.viewer.on_facts.assert_not_called()
        self.first._heard = False           # the answer is still to come
        new = tool_on(self.coarse)
        new.restore(self.first.state())
        new.viewer.on_facts.assert_called_once_with(new._told)

    def test_it_does_not_wait_for_what_cannot_be_found(self):
        new = tool_on(self.coarse)
        with mock.patch("parts_worker.model_parts.split", side_effect=ValueError("broken")), \
                mock.patch("exploded_tool.debug_tools.log"):
            new.restore(self.first.state())
            new._worker.join(20)
        new._look()
        self.assertFalse(new.is_coming())

    def test_nothing_is_said_while_another_view_is_in_front(self):
        new = tool_on(self.coarse)
        with mock.patch("exploded_tool.SAY_AFTER", -1.0), \
                mock.patch.object(new, "expect"):       # it takes long
            new.restore(self.first.state())
            new.viewer._flash_hint.assert_not_called()
            new.viewer._covered = False
            new._look()
        new.viewer._flash_hint.assert_called_once_with(
            exploded_tool.FINDING, exploded_tool.FINDING_MS)


if __name__ == "__main__":
    unittest.main()
