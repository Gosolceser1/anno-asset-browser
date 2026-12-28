"""GameArchive: entry reads, LOD choice and CFG reference resolution without a browser."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import anno_asset_browser  # noqa: E402
import game_archive  # noqa: E402
from game_archive import GameArchive  # noqa: E402


def archive_of(*paths, game="1800", data=None):
    """An archive whose entries are *paths*; read_bytes serves *data* by path."""
    entries = {path.lower(): ("base.rda", path) for path in paths}
    archive = GameArchive(entries, game_source=lambda: game)
    contents = data or {}
    archive.read_bytes = lambda _archive, entry: contents[entry]
    return archive


class ReadTests(unittest.TestCase):
    def test_read_entry_decodes_text(self):
        archive = archive_of("data/a.cfg", data={"data/a.cfg": b"<Config/>"})
        self.assertEqual(archive.read_entry("Data/A.cfg"), "<Config/>")

    def test_read_entry_missing_path_is_empty(self):
        self.assertEqual(archive_of().read_entry("data/none.cfg"), "")

    def test_read_entry_failure_is_logged_and_empty(self):
        archive = archive_of("data/a.cfg")
        archive.read_bytes = mock.Mock(side_effect=OSError("truncated"))
        with mock.patch.object(game_archive, "_dbg_exception") as log:
            self.assertEqual(archive.read_entry("data/a.cfg"), "")
        self.assertEqual(log.call_args.kwargs["path"], "data/a.cfg")

    def test_a_text_is_read_once_until_the_file_changes(self):
        archive = archive_of("data/a.cfg")
        archive.read_bytes = mock.Mock(return_value=b"<One/>")
        self.assertEqual([archive.read_entry(path) for path in ("data/a.cfg", "Data/A.cfg")],
                         ["<One/>"] * 2)
        self.assertEqual(archive.read_bytes.call_count, 1)
        archive.read_bytes = mock.Mock(return_value=b"<Two/>")
        archive.entries["data/a.cfg"] = ("mod.rda", "data/a.cfg")
        self.assertEqual(archive.read_entry("data/a.cfg"), "<Two/>")

    def test_the_kept_texts_have_a_limit(self):
        archive = archive_of("data/a.cfg", "data/b.cfg", "data/long.xml")
        archive.read_bytes = mock.Mock(side_effect=lambda _archive, entry: (
            b"x" * (9 if entry.endswith(".xml") else 4)))
        with mock.patch.multiple(game_archive, KEPT_TEXT=8, KEPT_TEXTS=6):
            for path in ("data/a.cfg", "data/long.xml", "data/a.cfg", "data/b.cfg"):
                archive.read_entry(path)
        self.assertEqual(archive.read_bytes.call_count, 3)
        self.assertEqual(list(archive._texts), ["data/b.cfg"])

    def test_reader_for_unknown_archive_raises(self):
        with self.assertRaises(FileNotFoundError):
            GameArchive().reader_for("missing.rda")


class LifecycleTests(unittest.TestCase):
    def test_replace_closes_old_readers_and_clears_picks(self):
        old_reader = mock.Mock()
        archive = GameArchive({"data/a.rdm": ("a.rda", 1)}, readers={"a.rda": old_reader})
        archive.pick_ref("data/a.rdm", "rdm")
        archive.replace({"data/b.rdm": ("b.rda", 2)}, {}, {"b.rda": "C:/b.rda"})
        old_reader.close.assert_called_once()
        self.assertEqual(archive.pick_cache, {})
        self.assertEqual(archive.pick_ref("data/b.rdm", "rdm"), "data/b.rdm")
        self.assertEqual(archive.archive_paths, {"b.rda": "C:/b.rda"})

    def test_unload_forgets_entries(self):
        reader = mock.Mock()
        archive = GameArchive({"data/a.rdm": ("a.rda", 1)}, readers={"a.rda": reader})
        archive.unload()
        self.assertEqual(archive.entries, {})
        self.assertEqual(archive.readers, {})
        reader.close.assert_called_once()

    def test_close_failure_does_not_stop_the_others(self):
        broken, fine = mock.Mock(), mock.Mock()
        broken.close.side_effect = OSError("locked")
        archive = GameArchive(readers={"a.rda": broken, "b.rda": fine})
        with mock.patch.object(game_archive, "_dbg_exception") as log:
            archive.close_readers()
        fine.close.assert_called_once()
        log.assert_called_once()
        self.assertEqual(archive.readers, {})


class BestLodTests(unittest.TestCase):
    def test_counts_down_from_lod0(self):
        archive = archive_of("data/m_lod0.rdm", "data/m_lod1.rdm")
        self.assertEqual(archive.best_lod("data/m_lod1.rdm"), "data/m_lod0.rdm")

    def test_2070_counts_up(self):
        archive = archive_of("data/m_lod0.rdm", "data/m_lod4.rdm", game="2070")
        self.assertEqual(archive.best_lod("data/m_lod0.rdm"), "data/m_lod4.rdm")

    def test_game_is_read_when_asked(self):
        game = {"id": "1800"}
        archive = GameArchive({"data/m_lod0.rdm": ("a", 1), "data/m_lod4.rdm": ("a", 2)},
                              game_source=lambda: game["id"])
        self.assertEqual(archive.best_lod("data/m_lod4.rdm"), "data/m_lod0.rdm")
        game["id"] = "2070"
        self.assertEqual(archive.best_lod("data/m_lod0.rdm"), "data/m_lod4.rdm")


class PickRefTests(unittest.TestCase):
    def pick(self, archive, target, ext):
        return archive.pick_ref(target, ext, with_confidence=True)

    def test_exact_match_is_verified(self):
        archive = archive_of("data/a/house.cfg")
        self.assertEqual(self.pick(archive, "data/a/house.cfg", "cfg"), ("data/a/house.cfg", ""))

    def test_compiled_texture_twin_is_not_a_guess(self):
        archive = archive_of("data/a/maps/wall_0.dds")
        self.assertEqual(self.pick(archive, "data/a/maps/wall.psd", "psd"),
                         ("data/a/maps/wall_0.dds", ""))

    def test_engine_dev_paths_never_guess(self):
        archive = archive_of("data/a/cube.rdm")
        self.assertEqual(self.pick(archive, "data/dev/cube.rdm", "rdm"), ("", ""))

    def test_root_alias(self):
        archive = archive_of("data/base/graphics/x/house.cfg")
        self.assertEqual(self.pick(archive, "data/graphics/x/house.cfg", "cfg"),
                         ("data/base/graphics/x/house.cfg", "root path alias"))

    def test_lod_companion(self):
        archive = archive_of("data/x/tree_lod0.rdm")
        self.assertEqual(self.pick(archive, "data/x/tree.rdm", "rdm"),
                         ("data/x/tree_lod0.rdm", "LOD companion"))

    def test_lod_companion_in_rdm_folder(self):
        # 117 animal_handler_group.cfg: donkey/donkey_01.rdm ships as
        # donkey/rdm/donkey_01_lod0.rdm (likewise oxen_base_01/02).
        archive = archive_of("data/w/donkey/rdm/donkey_01_lod0.rdm",
                             "data/w/donkey/donkey_01.bfg")
        self.assertEqual(self.pick(archive, "data/w/donkey/donkey_01.rdm", "rdm"),
                         ("data/w/donkey/rdm/donkey_01_lod0.rdm", "LOD companion"))

    def test_missing_named_lod_takes_the_nearest_shipped_level(self):
        # 1800 fortress_square_01_02: CFGs name lod0, the game ships lod1..4.
        archive = archive_of("data/f/rdm/square_lod2.rdm", "data/f/rdm/square_lod1.rdm",
                             "data/f/rdm/square_lod4.rdm")
        self.assertEqual(self.pick(archive, "data/f/rdm/square_lod0.rdm", "rdm"),
                         ("data/f/rdm/square_lod1.rdm", "LOD companion"))
        self.assertEqual(self.pick(archive, "data/f/rdm/square_lod3.rdm", "rdm"),
                         ("data/f/rdm/square_lod2.rdm", "LOD companion"))

    def test_skin_falls_back_to_base(self):
        archive = archive_of("data/base/graphics/roman/units/ship_0.dds")
        picked, reason = self.pick(
            archive, "data/base/graphics/skins/skin_07/roman/units/ship_0.dds", "dds")
        self.assertEqual(picked, "data/base/graphics/roman/units/ship_0.dds")
        self.assertEqual(reason, "skin falls back to base texture")

    def test_unique_basename_relocation(self):
        archive = archive_of("data/dlc03/graphics/farm/barn.cfg")
        self.assertEqual(self.pick(archive, "data/graphics/farm/old/barn.cfg", "cfg"),
                         ("data/dlc03/graphics/farm/barn.cfg", "unique basename match"))

    def test_ambiguous_basename_without_folder_evidence_is_rejected(self):
        archive = archive_of("data/a1/x/barn.cfg", "data/b1/y/barn.cfg")
        # The name-token rule runs after the basename rule and records its own verdict.
        self.assertEqual(self.pick(archive, "data/c1/z/barn.cfg", "cfg"),
                         ("", "ambiguous name-token match"))

    def test_prefixed_rename_needs_a_shared_folder(self):
        archive = archive_of("data/roman/walls/roman_wall_painting_02.rdm")
        self.assertEqual(
            self.pick(archive, "data/roman/walls/wall_painting_02.rdm", "rdm"),
            ("data/roman/walls/roman_wall_painting_02.rdm", "unique name-token match"))
        unrelated = archive_of("data/celtic/walls2/roman_wall_painting_02.rdm")
        self.assertEqual(self.pick(unrelated, "data/egypt/x/wall_painting_02.rdm", "rdm"),
                         ("", ""))

    def test_results_are_cached(self):
        archive = archive_of("data/a/house.cfg")
        with mock.patch.object(archive, "_pick_ref_uncached",
                               wraps=archive._pick_ref_uncached) as uncached:
            archive.pick_ref("data/a/house.cfg", "cfg")
            archive.pick_ref("data/a/house.cfg", "cfg")
        uncached.assert_called_once()


class BrowserForwardingTests(unittest.TestCase):
    """Tools and tests build half-initialised browsers; the archive must still work."""

    def test_half_built_browser_gets_an_archive(self):
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser.app = SimpleNamespace(game="2070")
        browser.entries = {"data/m_lod0.rdm": ("a", 1), "data/m_lod4.rdm": ("a", 2)}
        self.assertIs(browser.archive.entries, browser.entries)
        self.assertEqual(browser._best_lod("data/m_lod0.rdm"), "data/m_lod4.rdm")
        browser._pick_cache = {}
        self.assertEqual(browser._pick_ref("data/m_lod0.rdm", "rdm"), "data/m_lod0.rdm")

    def test_browser_reads_go_through_the_archive(self):
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser.archive = archive_of("data/a.cfg", data={"data/a.cfg": b"<A/>"})
        self.assertEqual(browser._read_entry("data/a.cfg"), "<A/>")
        self.assertEqual(browser._read_bytes("base.rda", "data/a.cfg"), b"<A/>")


class ParallelReadTests(unittest.TestCase):
    """A dozen threads load one building; none waits for another's read."""

    def setUp(self):
        import tempfile
        import anno_rda_extract as core
        self.core = core
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = os.path.join(folder.name, "a.rda")
        self.blocks = [bytes([number]) * (3000 + number) for number in range(200)]
        with open(self.path, "wb") as handle:
            handle.write(b"".join(self.blocks))
        self.places, at = [], 0
        for block in self.blocks:
            self.places.append((at, len(block)))
            at += len(block)

    def test_threads_get_their_own_bytes(self):
        from concurrent.futures import ThreadPoolExecutor
        with self.core.Reader(path=self.path) as reader:
            with ThreadPoolExecutor(12) as pool:
                read = list(pool.map(lambda place: reader.read_at(*place), self.places * 5))
        self.assertEqual(read, self.blocks * 5)
        self.assertEqual(reader._free, [])      # closed: no handle is left

    def test_one_thread_uses_one_handle(self):
        with self.core.Reader(path=self.path) as reader:
            for place in self.places:
                reader.read_at(*place)
            self.assertEqual(len(reader._free), 1)

    def test_a_read_under_way_survives_closing(self):
        reader = self.core.Reader(path=self.path)
        reader.close()
        self.assertEqual(reader.read_at(*self.places[7]), self.blocks[7])
        self.assertEqual(reader._free, [])

    def test_the_lock_is_free_while_bytes_are_read(self):
        archive = game_archive.GameArchive(game_source=lambda: "117")
        archive.archive_paths = {"a": self.path}
        locked = []

        def entry_bytes(_reader, _entry):
            locked.append(archive.read_lock.locked())
            return b"x"
        with mock.patch.object(game_archive.core, "entry_bytes", entry_bytes):
            self.assertEqual(archive.read_bytes("a", None), b"x")
        self.assertEqual(locked, [False])
        archive.close_readers()


if __name__ == "__main__":
    unittest.main()

class RelocatedPickTests(unittest.TestCase):
    def test_a_unique_file_name_in_another_folder_is_found(self):
        archive = archive_of(
            "data/base/graphics/library/wildlife/birds/swan/anim/swan_walk_01.rdm")
        self.assertEqual(
            archive.pick_relocated(
                "data/base/graphics/roman/units/wildlife/swan/anim/swan_walk_01.rdm",
                ".rdm"),
            "data/base/graphics/library/wildlife/birds/swan/anim/swan_walk_01.rdm")

    def test_a_tie_between_folders_is_not_guessed(self):
        archive = archive_of(
            "data/base/graphics/library/animations/muscular/story/x_01.rdm",
            "data/base/graphics/library/animations/plus/story/x_01.rdm")
        self.assertEqual(
            archive.pick_relocated(
                "data/base/graphics/library/animations/lean/story/x_01.rdm", ".rdm"),
            "")

    def test_an_unknown_name_returns_empty(self):
        self.assertEqual(archive_of("data/a/anim/other.rdm").pick_relocated(
            "data/a/anim/missing.rdm", ".rdm"), "")
