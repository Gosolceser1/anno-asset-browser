import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import ifo_markers
from anno_asset_browser import AssetBrowser
import package_glb

# Trimmed from 1800 workshop_07.ifo (Name first) and 117
# residence_tier03_estate01.ifo (Name last, fixed-point twins next to floats).
IFO_1800 = """<Info>
  <Dummy><Name>transporter_spawn</Name>
    <Position><xf>-2.5</xf><yf>0</yf><zf>-1.5</zf></Position>
    <Rotation><xf>0</xf><yf>-0.9674273</yf><zf>0</zf><wf>0.253301</wf></Rotation>
    <Extents><xf>0.1</xf><yf>0.1</yf><zf>0.1</zf></Extents></Dummy>
  <IntersectBox><Name>Hitbox1</Name>
    <Position><xf>1</xf><yf>2</yf><zf>0</zf></Position>
    <Rotation><xf>0</xf><yf>0</yf><zf>0</zf><wf>1</wf></Rotation>
    <Extents><xf>1</xf><yf>2</yf><zf>3</zf></Extents></IntersectBox>
  <BuildBlocker>
    <Position><xf>-3</xf><zf>2</zf></Position><Position><xf>3</xf><zf>2</zf></Position>
    <Position><xf>3</xf><zf>-2</zf></Position><Position><xf>-3</xf><zf>-2</zf></Position>
  </BuildBlocker>
</Info>"""

IFO_117 = """<Info>
  <BoundingBox><Name>BoundingBox</Name>
    <Position><x>0</x><xf>-0.1</xf><yf>1.1</yf><zf>0.1</zf></Position>
    <Rotation><w>4096</w><xf>0</xf><yf>0</yf><zf>0</zf><wf>1</wf></Rotation>
    <Extents><x>2048</x><xf>2</xf><yf>2</yf><zf>2</zf></Extents></BoundingBox>
  <Dummy><Position><xf>0</xf><yf>3.4</yf><zf>0</zf></Position>
    <Rotation><xf>0</xf><yf>0</yf><zf>0</zf><wf>1</wf></Rotation>
    <Extents><xf>0.1</xf><yf>0.1</yf><zf>0.1</zf></Extents>
    <Name>infolayer</Name></Dummy>
  <UnevenBlocker><Position><zf>-1.25</zf><xf>-0.5</xf></Position>
    <Position><xf>1</xf><zf>1</zf></Position></UnevenBlocker>
  <FeedbackArea><XZ><Data><Line>101</Line></Data></XZ></FeedbackArea>
</Info>"""


class ParseTests(unittest.TestCase):
    def test_1800_boxes_and_footprint(self):
        markers = ifo_markers.parse_ifo(IFO_1800)
        self.assertEqual([(b["kind"], b["name"]) for b in markers["boxes"]],
                         [("Dummy", "transporter_spawn"), ("IntersectBox", "Hitbox1")])
        self.assertEqual(markers["boxes"][0]["pos"], (-2.5, 0.0, -1.5))
        self.assertEqual(markers["outlines"][0]["points"],
                         [(-3.0, 2.0), (3.0, 2.0), (3.0, -2.0), (-3.0, -2.0)])

    def test_117_reads_floats_and_name_after_fields(self):
        markers = ifo_markers.parse_ifo(IFO_117)
        names = {b["kind"]: b["name"] for b in markers["boxes"]}
        self.assertEqual(names, {"BoundingBox": "BoundingBox", "Dummy": "infolayer"})
        bound = next(b for b in markers["boxes"] if b["kind"] == "BoundingBox")
        self.assertEqual(bound["extents"], (2.0, 2.0, 2.0))  # not the 2048 fixed point
        self.assertEqual(markers["outlines"][0]["points"], [(-0.5, -1.25), (1.0, 1.0)])

    def test_every_shipped_box_and_outline_kind_is_read(self):
        # Kinds counted over every shipped IFO of both games (game-data-scan
        # section 6); HitBox is 117's, ExtraBlocker/AirBlocker 1800's.
        outline = "<Position><xf>1</xf></Position><Position><zf>2</zf></Position><Position />"
        text = ("<Info><HitBox><Name>hit</Name><Position /><Extents><xf>1</xf></Extents></HitBox>"
                + "".join(f"<{kind}>{outline}</{kind}>" for kind in (
                    "QuayArea", "InvisibleQuayArea", "WaterBlocker", "PathBlocker",
                    "PriorityFeedbackBlocker", "ExtraBlocker", "AirBlocker"))
                + "<WaterBlocker><Position /></WaterBlocker></Info>")
        markers = ifo_markers.parse_ifo(text)
        self.assertEqual([box["kind"] for box in markers["boxes"]], ["HitBox"])
        self.assertEqual(len(markers["outlines"]), 7)  # the single-point one is skipped
        # An omitted component is zero: <Position /> is the origin.
        self.assertEqual(markers["outlines"][0]["points"], [(1.0, 0.0), (0.0, 2.0), (0.0, 0.0)])
        for kind in ifo_markers.BOX_KINDS + ifo_markers.OUTLINE_KINDS:
            self.assertIn(kind, ifo_markers.COLORS)
        self.assertTrue(ifo_markers.overlay_groups(markers))

    def test_bad_xml_raises_parse_error(self):
        with self.assertRaises(ifo_markers.IfoParseError):
            ifo_markers.parse_ifo("<Info><Dummy>")


class GeometryTests(unittest.TestCase):
    def test_mirror_negates_x_and_conjugates_rotation(self):
        mirrored = ifo_markers.mirror_x(ifo_markers.parse_ifo(IFO_1800))
        spawn = mirrored["boxes"][0]
        self.assertEqual(spawn["pos"], (2.5, 0.0, -1.5))
        self.assertAlmostEqual(spawn["rot"][1], 0.9674273)
        self.assertEqual(mirrored["outlines"][0]["points"][0], (3.0, 2.0))

    def test_box_has_twelve_edges_spanning_its_extents(self):
        box = ifo_markers.parse_ifo(IFO_1800)["boxes"][1]
        segments = ifo_markers.box_segments(box)
        self.assertEqual(len(segments), 12)
        xs = [p[0] for seg in segments for p in seg]
        self.assertAlmostEqual(min(xs), 0.0)
        self.assertAlmostEqual(max(xs), 2.0)

    def test_dummy_adds_axis_cross_and_outline_closes(self):
        markers = ifo_markers.parse_ifo(IFO_1800)
        self.assertEqual(len(ifo_markers.box_segments(markers["boxes"][0])), 15)
        loop = ifo_markers.outline_segments(markers["outlines"][0])
        self.assertEqual(len(loop), 4)
        self.assertEqual(loop[-1][1], loop[0][0])

    def test_overlay_groups_colour_kinds_and_highlight(self):
        markers = ifo_markers.parse_ifo(IFO_1800)
        groups = dict(ifo_markers.overlay_groups(markers, highlight=0))
        self.assertIn((1.0, 1.0, 1.0), groups)
        self.assertIn(ifo_markers.COLORS["BuildBlocker"], groups)
        self.assertNotIn(ifo_markers.COLORS["Dummy"], groups)
        self.assertEqual(ifo_markers.summary(markers),
                         {"Dummy": 1, "IntersectBox": 1, "BuildBlocker": 1})

    def test_the_build_area_is_around_every_build_blocker(self):
        def outline(kind, *points):
            return {"kind": kind, "points": list(points)}

        markers = {"outlines": [outline("BuildBlocker", (-2.0, 0.0), (1.0, 5.0)),
                                outline("BuildBlocker", (1.0, 0.0), (3.0, 2.0)),
                                outline("FeedbackBlocker", (-9.0, -9.0), (9.0, 9.0))]}
        self.assertEqual(ifo_markers.build_area(markers), (5.0, 5.0))
        self.assertIsNone(ifo_markers.build_area({"outlines": markers["outlines"][2:]}))
        self.assertIsNone(ifo_markers.build_area(None))


class SceneMarkerMirrorTests(unittest.TestCase):
    def test_lights_and_particles_follow_the_package_mirror(self):
        markers = {"lights": [{"name": "Light", "pos": [-1.63, 0.63, -1.81], "range": 2}],
                   "particles": [{"name": "smoke", "pos": [2.0, 5.0, 1.0]}]}
        mirrored = package_glb.mirror_scene_markers(markers)
        self.assertEqual(mirrored["lights"][0]["pos"], [1.63, 0.63, -1.81])
        self.assertEqual(mirrored["lights"][0]["range"], 2)
        self.assertEqual(mirrored["particles"][0]["pos"], [-2.0, 5.0, 1.0])
        self.assertEqual(markers["lights"][0]["pos"][0], -1.63)  # input untouched

    def test_light_star_has_three_axes(self):
        self.assertEqual(len(ifo_markers.light_segments([{"pos": [0, 1, 0]}])), 3)


if __name__ == "__main__":
    unittest.main()
