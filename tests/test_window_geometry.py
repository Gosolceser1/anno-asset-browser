import os, sys, unittest
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
import anno_rda_gui as g

AREAS = [(0, 0, 3840, 2088), (3840, 0, 3840, 2088)]


class WindowGeometryTests(unittest.TestCase):
    def _inside_primary(self, geo):
        w, h, x, y = g.parse_geometry(geo)
        self.assertLessEqual(x + w + 16, 3840)
        self.assertLessEqual(y + h + 40, 2088)

    def test_saved_maximized_size_is_not_restored_as_normal_window(self):
        self._inside_primary(g.fit_geometry("3840x2054+40+40", AREAS))

    def test_window_pushed_to_edge_stays_on_primary_monitor(self):
        self._inside_primary(g.fit_geometry("1500x900+3000+40", AREAS))

    def test_default_is_centred(self):
        self._inside_primary(g.fit_geometry(None, AREAS))


if __name__ == "__main__":
    unittest.main()
