"""An RDM with neither mesh nor animation stops before rdm4 with a plain message.

1800 ships two such stubs (stadium_fence_lod4.rdm 271 B, weaving_machine_
simple_idle_01.rdm 340 B): root META and ANIM pointers are both 0, and rdm4
panics on them ("the input file is not a rdm mesh!").
"""
import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))


def _stub_rdm():
    # First 48 bytes of the shipped stadium_fence_lod4.rdm, zero-padded to its 271 B.
    head = bytes.fromhex(
        "52444d01140000000000000004000000" "1c000000010000003000000058000000"
        "00000000000000000000000000000000")
    return head + bytes(271 - len(head))


class StubRdmTests(unittest.TestCase):
    def test_stub_is_unknown_kind(self):
        import rdm_animation
        self.assertEqual(rdm_animation.rdm_kind(_stub_rdm()), rdm_animation.RDM_KIND_UNKNOWN)

    def test_preview_refuses_with_a_plain_message(self):
        try:
            import anno_asset_browser as browser
        except Exception as exc:  # pragma: no cover - GUI deps missing
            self.skipTest(f"browser module unavailable: {exc}")
        fake = types.SimpleNamespace(_read_bytes=lambda _archive, _entry: _stub_rdm())
        with self.assertRaises(ValueError) as caught:
            browser.AssetBrowser._resolve_preview_rdm(
                fake, "data/dlc11/x/rdm/stadium_fence_lod4.rdm", "a", "e")
        self.assertIn("holds no mesh and no animation", str(caught.exception))
        self.assertNotIsInstance(caught.exception, browser.AnimationClipSelected)


if __name__ == "__main__":
    unittest.main()
