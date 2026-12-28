"""What the first building would wait for is read before, once, and for the open game only."""
import os
import sys
import threading
import types
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import anno_asset_browser  # noqa: E402
import effect_lookup  # noqa: E402
import first_tables  # noqa: E402
import game_archive  # noqa: E402
import material_params  # noqa: E402


def at_once(asked, count=4):
    """What *asked* returns to *count* threads that call it at the same time."""
    start, found = threading.Barrier(count), []

    def ask():
        start.wait()
        found.append(asked())
    threads = [threading.Thread(target=ask) for _ in range(count)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    return found


class ReadTests(unittest.TestCase):
    def setUp(self):
        self.asked, self.failures = [], []
        self.browser = types.SimpleNamespace(
            app=types.SimpleNamespace(install_path="C:/game"), _game_id=lambda: "1800",
            _MOVEMENT_FIELDS={"1800": ("f/", "Walking", {"speed": "S", "turn_speed": "T"})},
            _asset_movement_values=lambda kind: self.asked.append(("assets", kind)),
            _sequence_id_table=lambda: self.asked.append("sequences"),
            _movement_numbers_cached=lambda kind: self.asked.append(kind),
            archive=types.SimpleNamespace(
                material_schema=lambda root: self.asked.append(("materials", root))))
        patched = mock.patch.object(effect_lookup, "load_lookup",
                                    lambda game, root: self.asked.append((game, root)))
        patched.start()
        self.addCleanup(patched.stop)

    def read(self, still_open=lambda: True):
        first_tables.read(self.browser, still_open,
                          lambda name, exc: self.failures.append((name, str(exc))))

    def test_every_table(self):
        self.read()
        self.assertEqual(self.asked, [
            ("assets", "speed"), ("1800", "C:/game"), ("materials", "C:/game"), "sequences",
            "speed", "turn_speed"])

    def test_not_for_a_game_that_was_closed(self):
        self.read(lambda: len(self.asked) < 2)
        self.assertEqual(len(self.asked), 2)

    def test_one_that_fails_does_not_stop_the_others(self):
        def broken(_kind):
            raise OSError("cut off")
        self.browser._asset_movement_values = broken
        self.read()
        self.assertEqual(self.failures, [("assets", "cut off")])
        self.assertIn("sequences", self.asked)

    def test_a_game_without_movement_values(self):
        self.browser._MOVEMENT_FIELDS = {}
        self.read()
        self.assertEqual(self.asked[-1], "sequences")
        self.assertEqual(self.failures, [])


class BrowserTests(unittest.TestCase):
    def browser(self, files):
        browser = anno_asset_browser.AssetBrowser.__new__(anno_asset_browser.AssetBrowser)
        browser.app = types.SimpleNamespace(game="117", install_path="")
        browser._asset_cache_fingerprint = "one"
        browser.entries = {path: ("a.rda", path) for path in files}
        browser._read_bytes = lambda _archive, path: files[path].encode()
        return browser

    def test_once_for_each_state_of_the_archives(self):
        browser = self.browser({})
        with mock.patch.object(first_tables, "read") as read:
            browser._read_first_tables()
            browser._read_first_tables()
            self.assertEqual(read.call_count, 1)
            browser._asset_cache_fingerprint = "two"
            browser._read_first_tables()
            self.assertEqual(read.call_count, 2)
            still_open = read.call_args.args[1]
            self.assertTrue(still_open())
            browser.app.game = "1800"
            self.assertFalse(still_open())

    def test_nothing_is_kept_when_the_game_was_closed_meanwhile(self):
        path = "data/base/config/export/assets.xml"
        browser = self.browser({path: "<Assets/>"})
        read = browser._read_bytes

        def closes(archive, entry):
            data = read(archive, entry)
            browser.app.game, browser.entries = "1800", {}
            return data
        browser._read_bytes = closes
        with self.assertRaises(RuntimeError):
            browser._assets_xml_pass("117", path)
        self.assertEqual(browser.__dict__.get("_movement_asset_cache", {}), {})
        self.assertEqual(browser.__dict__.get("_sequence_ids_by_game", {}), {})

    def test_a_file_that_was_not_there_is_looked_for_again(self):
        browser = self.browser({})
        self.assertEqual(browser._small_game_xml("117", "x.xml"), "")
        browser.entries = {"x.xml": ("a.rda", "x.xml")}
        browser._read_bytes = mock.Mock(return_value=b"<X/>")
        self.assertEqual([browser._small_game_xml("117", "x.xml") for _ in range(2)],
                         ["<X/>"] * 2)
        self.assertEqual(browser._read_bytes.call_count, 1)


class OnceTests(unittest.TestCase):
    """Who asks for a table while it is made waits for it."""

    def test_the_materials(self):
        archive = game_archive.GameArchive({"a": 1}, game_source=lambda: "117")
        made = []

        def load(*_args):
            made.append(threading.get_ident())
            return material_params.MaterialSchema()
        with mock.patch.object(material_params, "load_schema", load):
            found = at_once(archive.material_schema)
        self.assertEqual(len(made), 1)
        self.assertTrue(all(schema is found[0] for schema in found))

    def test_the_materials_of_a_closed_game_are_not_those_of_the_next(self):
        archive = game_archive.GameArchive({"a": 1}, game_source=lambda: "117")

        def load(*_args):
            archive.unload()
            return material_params.MaterialSchema()
        with mock.patch.object(material_params, "load_schema", load):
            old = archive.material_schema()
        self.assertIsNot(archive.material_schema(), old)

    def test_the_effects(self):
        made, executable = [], object()

        def decode(game, _executable):
            made.append(game)
            return effect_lookup.EffectLookup(game, None, {}, {}, {})
        with mock.patch.object(effect_lookup, "decode_lookup", decode), \
                mock.patch.dict(effect_lookup._CACHE, clear=True):
            found = at_once(lambda: effect_lookup.load_lookup("117", executable=executable))
        self.assertEqual(made, ["117"])
        self.assertTrue(all(lookup is found[0] for lookup in found))


if __name__ == "__main__":
    unittest.main()
