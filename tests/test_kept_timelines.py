"""feedback_timeline.KeptTimelines: a package opened in memory keeps its
actors' timelines instead of writing them out and reading them again."""
import json
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import actor_effects  # noqa: E402
import feedback_timeline  # noqa: E402
import package_glb  # noqa: E402
from tests.test_actor_effects import placed, smoke, walker  # noqa: E402


class KeptTimelinesTests(unittest.TestCase):
    def setUp(self):
        self.timeline = walker()
        self.effects = actor_effects.collect(placed(self.timeline), smoke)

    def package(self, timelines):
        """The document of a package whose one effect belongs to the walker."""
        glb, _textures = package_glb.merge_glb_instances(
            {}, [], None, scene_markers={"particles": self.effects}, timelines=timelines)
        doc = glb.doc
        doc["nodes"].append({"extras": json.loads(json.dumps(package_glb.actor_node_extras(
            SimpleNamespace(sequence=None, timeline=self.timeline), timelines=timelines)))})
        return doc

    def held(self, doc):
        effect, = doc["asset"]["extras"]["annoRdaScene"]["particles"]
        return [doc["nodes"][0]["extras"]["annoFeedback"], effect["actor"]["timeline"]]

    def test_a_file_holds_the_timelines_as_before(self):
        for form in self.held(self.package(None)):
            self.assertEqual(form, json.loads(json.dumps(self.timeline.to_extras())))

    def test_the_viewer_gets_the_timelines_themselves(self):
        kept = feedback_timeline.KeptTimelines()
        doc = self.package(kept)
        self.assertNotIn("motion", json.dumps(doc))
        kept.put_back(doc)
        for timeline in self.held(doc):
            self.assertIs(feedback_timeline.read_timeline(timeline), self.timeline)

    def test_put_back_leaves_other_packages_alone(self):
        doc = self.package(None)
        before = json.dumps(doc)
        feedback_timeline.KeptTimelines().put_back(doc)
        self.assertEqual(json.dumps(doc), before)
        feedback_timeline.KeptTimelines().put_back({})


if __name__ == "__main__":
    unittest.main()
