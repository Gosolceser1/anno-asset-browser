"""What the card says of an object's .ifo."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import ifo_facts
from exploded_layout import Box


def marker(kind, name, pos=(0.0, 0.0, 0.0), extents=(0.1, 0.1, 0.1), rot=(0, 0, 0, 1)):
    return {"kind": kind, "name": name, "pos": pos, "extents": extents, "rot": rot}


def said(boxes, pieces=(), mirrored=True):
    model = SimpleNamespace(anno_ifo={"boxes": boxes, "mirrored": mirrored})
    return {line.label: line for line in ifo_facts.lines(model, pieces)}


class IfoFactsTests(unittest.TestCase):
    def test_it_says_whether_the_model_is_in_its_box(self):
        box = marker("BoundingBox", "BoundingBox", (0.0, 1.0, 0.0), (3.0, 1.0, 2.5))
        inside, out = Box((-2, 0, -2), (2, 2, 2)), Box((-2, 0, -2), (2, 2.5, 2))
        self.assertEqual(said([box], [inside])["Bounding box"].text,
                         "6 × 5, 2 high; the model fits")
        self.assertEqual(said([box], [inside, out])["Bounding box"].text,
                         "6 × 5, 2 high; the model is 0.5 outside")
        self.assertEqual(said([box])["Bounding box"].text, "6 × 5, 2 high")
        turned = dict(box, rot=(0, 0.7, 0, 0.7))
        self.assertEqual(said([turned], [out])["Bounding box"].text, "6 × 5, 2 high")

    def test_points_are_counted_by_what_they_are_for(self):
        names = ["FireDummy_100", "FireDummy01", "DamageImpact12", "RiotDummy_01",
                 "transporter_spawn", "infolayer"]
        line = said([marker("Dummy", name, (1.5, 0.0, -2.0)) for name in names])["Points in .ifo"]
        self.assertEqual(line.text, "2 fire, 1 damage impact, 1 riot and 2 more")
        self.assertEqual(line.copied.splitlines()[0], "FireDummy_100\t-1.5, 0, -2")

    def test_without_an_ifo_nothing_is_said(self):
        self.assertEqual(ifo_facts.lines(SimpleNamespace(anno_ifo=None)), ())


if __name__ == "__main__":
    unittest.main()
