"""The .fc turn element keeps the tag name the games ship (TurnToDummyId)."""
import importlib
import os
import sys
import types
import unittest
import xml.etree.ElementTree as etree

ADDON = os.path.join(os.path.dirname(__file__), os.pardir, "tools", "blender-addons", "io_annocfg")


def load_encoder():
    """The encoder module without the add-on's own start-up, which needs Blender."""
    package = types.ModuleType("annocfg_feedback_test")
    package.__path__ = [ADDON]
    sys.modules[package.__name__] = package
    return importlib.import_module(package.__name__ + ".simple_anno_feedback_encoding")


class TurnElementTest(unittest.TestCase):
    def export(self, body):
        config = object.__new__(load_encoder().FeedbackConfig)
        config.node = etree.fromstring(f"<c><SequenceElements>{body}</SequenceElements></c>")
        config.start_dummy_group = ""
        config.feedback_encoding = types.SimpleNamespace(dummy_id_by_name={"door": "7"})
        config.extract_sequence()
        return {child.tag: child.text for child in config.sequence_elements[0]}

    def test_both_kinds_of_turn_use_the_shipped_tag(self):
        angle = self.export("<TurnAngle><TurnAngleF>1.5</TurnAngleF>"
                            "<TurnSequence>idle01</TurnSequence></TurnAngle>")
        dummy = self.export("<TurnToDummy><TurnToDummy>door</TurnToDummy>"
                            "<TurnSequence>idle01</TurnSequence></TurnToDummy>")
        self.assertEqual((angle["TurnToDummyId"], dummy["TurnToDummyId"]), ("0", "7"))


if __name__ == "__main__":
    unittest.main()
