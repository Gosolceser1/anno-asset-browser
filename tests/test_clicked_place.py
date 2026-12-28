"""The CFG entry of a clicked part: read as the file writes it, and found again
among parts that share a mesh."""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
import cfg_entry  # noqa: E402
import clicked_facts  # noqa: E402
import clicked_place  # noqa: E402


def position(x, y, z):
    return (f"<Position.x>{x}</Position.x>\r\n<Position.y>{y}</Position.y>\r\n"
            f"<Position.z>{z}</Position.z>\r\n")


def placing(where):
    return (f"<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>\r\n"
            f"<Conditions>0</Conditions>\r\n{where}</Config>")


PROP = f"<ConfigType>PROP</ConfigType><FileName>a.prp</FileName>{position('0.50', '1', '-2')}"
FILE = (f"<ConfigType>FILE</ConfigType><Transformer>{placing(position(1, 2, 3))}</Transformer>"
        "<Materials><Config><Name>wood</Name></Config></Materials><Name>bucket</Name>")
BARREL = [((0, 0, 0), (1, 0, 0), (0, 1, 0)), ((0, 0, 0), (0, 0, 1), (0, 1, 0))]


def moved(triangles, along):
    return [tuple((x + along, y, z) for x, y, z in corners) for corners in triangles]


class EntryTests(unittest.TestCase):
    def test_a_position_is_the_text_of_the_file(self):
        found = cfg_entry.of(PROP)
        self.assertEqual(found["position"], ["0.50", "1", "-2"])
        self.assertIn(found["text"], PROP.replace("\r\n", "\n"))
        self.assertNotIn("name", found)

    def test_an_entry_has_its_own_name_not_that_of_a_material(self):
        found = cfg_entry.of(FILE)
        self.assertEqual((found["name"], found["position"]), ("bucket", ["1", "2", "3"]))

    def test_what_several_transforms_place_has_no_position_of_its_own(self):
        two = placing(position(1, 2, 3)) + placing(position(4, 5, 6))
        self.assertNotIn("position", cfg_entry.of(f"<Transformer>{two}</Transformer>"))
        self.assertEqual(cfg_entry.of(""), {})

    def test_a_container_tells_where_its_prop_is(self):
        header = ("<ConfigType>PROPCONTAINER</ConfigType><Name>sacks</Name>"
                  f"<Transformer>{placing(position(1, 2, 3))}</Transformer>")
        still = cfg_entry.of(PROP.replace("0.50", "0").replace(">1<", ">0<").replace("-2", "0"))
        held = cfg_entry.within(still, header)
        self.assertNotIn("position", held)
        self.assertEqual(held["container"]["position"], ["1", "2", "3"])
        said = [line.label for line in clicked_facts.lines(SimpleNamespace(), 7, held)]
        self.assertEqual(said, ["Container", "Container at"])
        both = cfg_entry.within(cfg_entry.of(PROP), header)
        self.assertEqual(both["position"], ["0.50", "1", "-2"])
        self.assertEqual(both["container"]["name"], "sacks")

    def test_a_container_that_is_not_moved_leaves_the_position(self):
        header = f"<Name>x</Name><Transformer>{placing(position(0, 0, 0))}</Transformer>"
        held = cfg_entry.within(cfg_entry.of(PROP), header)
        self.assertEqual(held["position"], ["0.50", "1", "-2"])
        self.assertEqual(held["container"], {"name": "x"})
        own = cfg_entry.of(PROP)
        self.assertIs(cfg_entry.within(own, "<ConfigType>PROPCONTAINER</ConfigType>"), own)

    def test_only_what_was_placed_has_an_entry(self):
        self.assertEqual(cfg_entry.by_placement([
            {"placement_index": 2, "entry": {"name": "a"}}, {"placement_index": None,
             "entry": {"name": "b"}}, {"placement_index": 3, "entry": {}}]), {2: {"name": "a"}})


class PlaceTests(unittest.TestCase):
    def setUp(self):
        triangles = BARREL + moved(BARREL, 5)
        self.model = SimpleNamespace(
            triangles=[(corners, None, 7) for corners in triangles],
            part_runs=[(0, 2, 1), (2, 2, 4)], material_info={7: {"cfg_path": "a/b.cfg"}},
            part_entries={1: {"name": "one"}, 4: cfg_entry.of(FILE)})

    def entry(self, material, point):
        return clicked_place.entry(
            self.model, clicked_place.placements(self.model, material, point))

    def test_each_of_two_equal_parts_is_found(self):
        self.assertEqual(clicked_place.placements(self.model, 7, (0.2, 0.2, 0.0)), {1})
        self.assertEqual(clicked_place.placements(self.model, 7, (5.0, 0.2, 0.3)), {4})

    def test_what_has_another_material_there_is_not_meant(self):
        self.model.triangles[1] = self.model.triangles[1][0], None, 8
        self.assertEqual(clicked_place.placements(self.model, 8, None), {1})
        self.assertEqual(clicked_place.placements(self.model, 9, None), set())

    def test_a_point_beside_them_is_not_guessed(self):
        self.assertEqual(clicked_place.placements(self.model, 7, (3.0, 0.2, 0.0)), set())
        self.assertEqual(self.entry(7, (3.0, 0.2, 0.0)), {})
        self.assertEqual(self.entry(7, None), {})

    def test_the_only_part_needs_no_point(self):
        self.model.part_runs = [(0, 4, 4)]
        self.assertEqual(clicked_place.placements(self.model, 7, None), {4})

    def test_two_in_the_same_place_answer_only_when_they_agree(self):
        self.model.triangles = [(corners, None, 7) for corners in BARREL + BARREL]
        self.assertEqual(clicked_place.placements(self.model, 7, (0.2, 0.2, 0.0)), {1, 4})
        self.assertEqual(self.entry(7, (0.2, 0.2, 0.0)), {})
        self.model.part_entries[1] = dict(self.model.part_entries[4])
        self.assertEqual(self.entry(7, (0.2, 0.2, 0.0))["name"], "bucket")

    def test_the_card_shows_it_short_and_copies_the_lines(self):
        entry = self.entry(7, (5.0, 0.2, 0.3))
        said = {line.label: line for line in clicked_facts.lines(self.model, 7, entry)}
        self.assertEqual(said["Entry"].text, "bucket")
        self.assertEqual(said["Position"].text, "1.000, 2.000, 3.000")
        self.assertEqual(said["Position"].copied, entry["text"])
        self.assertNotIn("Position", {line.label for line in clicked_facts.lines(self.model, 7)})

    def test_the_uses_of_a_mesh_are_counted_once_for_a_model(self):
        self.model.triangles[3] = self.model.triangles[3][0], None, 8
        self.model.material_info = {7: {"model_path": "a.rdm"}, 8: {"model_path": "b.rdm"}}
        # As a CFG places them: a part of two materials, one that is empty, in any order.
        self.model.part_runs = [(3, 1, 4), (0, 2, 1), (2, 1, 4), (2, 0, 9)]
        self.assertEqual([clicked_facts._uses(self.model, path) for path in
                          ("a.rdm", "b.rdm", "c.rdm", "")], [(2, 2), (1, 1), (0, 0), (0, 0)])
        self.model.triangles = None         # not looked at again
        self.assertEqual(clicked_facts._uses(self.model, "a.rdm"), (2, 2))


if __name__ == "__main__":
    unittest.main()
