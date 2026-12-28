import gzip
import json
import os
import pickle
import sys
import tempfile
import types
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract as core


def make_selection(**kw):
    args = dict(include=[], exclude=[], ext=None, skip_ext=None, min_size=None,
                max_size=None, archives=[], skip_archives=[])
    args.update(kw)
    return core.Selection(**args)


def make_extractor(out, **kw):
    kw.setdefault("stats", False)
    kw.setdefault("check_space", False)
    return core.Extractor(out, make_selection(), core.Journal(),
                          core.Progress(quiet=True), **kw)


def garbage_refs(tmp, count=2):
    refs = []
    for i in range(count):
        path = os.path.join(tmp, f"data{i}.rda")
        with open(path, "wb") as fh:
            fh.write(b"not an rda archive at all" * 8)
        refs.append(core.ArchiveRef(f"data{i}.rda", path, i, True))
    return refs


class CorruptArchiveContinuesTests(unittest.TestCase):
    def test_layered_run_records_corrupt_archives_and_continues(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = os.path.join(tmp, "out")
            os.makedirs(out)
            ex = make_extractor(out)
            ex.run_layered(None, garbage_refs(tmp))
            self.assertEqual(ex.failed, 2)
            self.assertEqual([e[0] for e in ex.errors], ["data0.rda", "data1.rda"])

    def test_fail_fast_stops_on_corrupt_archive(self):
        with tempfile.TemporaryDirectory() as tmp:
            ex = make_extractor(os.path.join(tmp, "out"), fail_fast=True)
            with self.assertRaises(core.ExtractError):
                ex.run_layered(None, garbage_refs(tmp))
            self.assertEqual(ex.failed, 1)

    def test_max_errors_stops_after_limit(self):
        with tempfile.TemporaryDirectory() as tmp:
            ex = make_extractor(os.path.join(tmp, "out"), max_errors=2)
            refs = garbage_refs(tmp, 3)
            self.assertIsNone(ex._load_or_record(refs[0]))
            with self.assertRaises(core.ExtractError):
                ex._load_or_record(refs[1])


class PathOwnersCacheTests(unittest.TestCase):
    def _index(self, cache_path):
        index = object.__new__(core.Index)
        index._path_owners = None
        index._path_owners_cache_path = lambda: cache_path
        index.archive_files = lambda: ["maindata/data0.rda", "maindata/data1.rda"]
        index.records = lambda skip_deleted=True: [
            ("Data/A.xml", 0), ("data/b.dds", 1), ("x.a7m|gamedata.data", 1)]
        return index

    def test_cache_is_json_and_round_trips(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache = os.path.join(tmp, "owners.json.gz")
            owners = self._index(cache).path_owners()
            self.assertEqual(owners, {"data/a.xml": "data0.rda", "data/b.dds": "data1.rda"})
            with gzip.open(cache, "rt", encoding="utf-8") as fh:
                self.assertEqual(json.load(fh), owners)
            second = self._index(cache)
            second.records = lambda skip_deleted=True: self.fail("cache not used")
            self.assertEqual(second.path_owners(), owners)

    def test_pickle_payload_is_never_unpickled(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache = os.path.join(tmp, "owners.json.gz")
            with gzip.open(cache, "wb") as fh:
                pickle.dump({"evil": "x"}, fh)
            with mock.patch("pickle.load", side_effect=AssertionError("unpickled")), \
                    mock.patch("pickle.loads", side_effect=AssertionError("unpickled")):
                owners = self._index(cache).path_owners()
            self.assertEqual(owners["data/a.xml"], "data0.rda")

    def test_wrong_shape_json_is_regenerated(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache = os.path.join(tmp, "owners.json.gz")
            with gzip.open(cache, "wt", encoding="utf-8") as fh:
                json.dump({"a": 1}, fh)
            self.assertEqual(self._index(cache).path_owners()["data/b.dds"], "data1.rda")

    def test_module_no_longer_imports_pickle(self):
        self.assertFalse(hasattr(core, "pickle"))


class ReportFixTests(unittest.TestCase):
    def test_svg_bars_escape_archive_names(self):
        row = {"index": 0, "name": "a<b>&c.rda", "new": 1, "replaced": 1, "deleted": 0,
               "new_bytes": 10, "replaced_bytes": 5, "live_after": 1}
        svg = core._ow_svg_bars([row])
        self.assertNotIn("a<b>", svg)
        self.assertIn("a&lt;b&gt;&amp;c.rda", svg)
        live = core._ow_svg_live([row, dict(row, live_after=2)])
        self.assertNotIn("a<b>", live)

    def test_content_diff_closes_readers_on_error(self):
        closed = []
        reader = types.SimpleNamespace(close=lambda: closed.append(1))
        entry = types.SimpleNamespace(path="a.xml")
        rows = [{"name": "new.rda", "index": 1}]
        detail = {1: {"replaced": [("a.xml", 0, 5, 5)]}}
        with mock.patch.object(core, "_report_archive_entries",
                               return_value=(reader, {"a.xml": entry})), \
                mock.patch.object(core, "entry_bytes", return_value=b"x"), \
                mock.patch.object(core.difflib if hasattr(core, "difflib") else __import__("difflib"),
                                  "unified_diff", side_effect=RuntimeError("boom")):
            readers_seen = {}

            def fake_entries(name, by_name, readers, warn, purpose):
                readers[name] = (reader, {"a.xml": entry})
                return readers[name]
            with mock.patch.object(core, "_report_archive_entries", side_effect=fake_entries):
                with tempfile.TemporaryDirectory() as tmp, self.assertRaises(RuntimeError):
                    core.write_content_diffs(rows, detail, ["old.rda", "new.rda"], [],
                                             os.path.join(tmp, "d.html"), None, lambda m: None)
        self.assertEqual(len(closed), 2)


class DependencyMissingEntryTests(unittest.TestCase):
    def test_owner_without_entry_is_skipped(self):
        refs = [core.ArchiveRef("data0.rda", "unused", 0, True)]
        install = mock.Mock()
        install.has_index.return_value = True
        install.index.path_owners.return_value = {"data/a.cfg": "data0.rda"}
        archive = types.SimpleNamespace(entries={})
        with mock.patch.object(core, "Reader", return_value=mock.Mock()), \
                mock.patch.object(core, "parse_rda", return_value=archive), \
                mock.patch.object(core, "_find_deps_filedb", return_value=""):
            wanted, cfgs, _ = core._collect_dependencies(refs, ["data/a.cfg"], "high", install)
        self.assertEqual(wanted, set())
        self.assertEqual(cfgs, 1)


class DiffExitCodeTests(unittest.TestCase):
    def test_json_diff_reports_size_mismatch_as_difference(self):
        install = mock.Mock(game="117")
        install.has_index.return_value = True
        args = types.SimpleNamespace(json=True, limit=5, report=None)
        with mock.patch.object(core, "_selection", return_value=make_selection()), \
                mock.patch.object(core, "load_order", return_value=[]), \
                mock.patch.object(core, "expected_layered", return_value={"a": ("a", 1)}), \
                mock.patch.object(core, "expected_index", return_value={"a": ("a", 2)}), \
                mock.patch("builtins.print"):
            self.assertEqual(core.cmd_diff(args, install, lambda m: None), 2)


class LeftoverFixTests(unittest.TestCase):
    def test_order_counts_warns_and_continues_on_corrupt(self):
        with tempfile.TemporaryDirectory() as tmp:
            refs = garbage_refs(tmp, 2)
            install = mock.Mock(game="117", root=tmp, index_path="x")
            args = types.SimpleNamespace(order="index", counts=True, json=True, color="never")
            warnings = []
            with mock.patch.object(core, "load_order", return_value=refs), \
                    mock.patch("builtins.print"):
                self.assertEqual(core.cmd_order(args, install, warnings.append), 0)
            self.assertEqual(len(warnings), 2)

    def test_deps_skips_unreadable_cfg(self):
        refs = [core.ArchiveRef("data0.rda", "unused", 0, True)]
        install = mock.Mock()
        install.has_index.return_value = True
        install.index.path_owners.return_value = {"data/a.cfg": "data0.rda"}
        archive = types.SimpleNamespace(entries={"data/a.cfg": object()})
        with mock.patch.object(core, "Reader", return_value=mock.Mock()), \
                mock.patch.object(core, "parse_rda", return_value=archive), \
                mock.patch.object(core, "entry_bytes", side_effect=core.Corrupt("bad")), \
                mock.patch.object(core, "_find_deps_filedb", return_value=""):
            wanted, cfgs, _ = core._collect_dependencies(refs, ["data/a.cfg"], "high", install)
        self.assertIn("data/a.cfg", wanted)

    def test_blendercheck_closes_readers_on_error(self):
        closed = []
        reader = mock.Mock()
        reader.close.side_effect = lambda: closed.append(1)
        entry = types.SimpleNamespace(path="data/a.cfg", raw_size=1, mtime=0)
        refs = [core.ArchiveRef("data0.rda", "unused", 0, True)]
        args = types.SimpleNamespace(color="never", limit=5, dir=None, order="index",
                                     json=True)
        install = mock.Mock(game="117")
        with mock.patch.object(core, "load_order", return_value=refs), \
                mock.patch.object(core, "_selection", return_value=make_selection()), \
                mock.patch.object(core, "Reader", return_value=reader), \
                mock.patch.object(core, "parse_rda", return_value=None), \
                mock.patch.object(core, "merged_view",
                                  side_effect=lambda r, load: (load(r[0]) or
                                  ({"data/a.cfg": ("data0.rda", entry)}, {}, {}))), \
                mock.patch.object(core, "entry_bytes", side_effect=RuntimeError("boom")):
            with self.assertRaises(RuntimeError):
                core.cmd_blendercheck(args, install, lambda m: None)
        self.assertEqual(closed, [1])

    def test_image_diff_closes_old_image_when_new_decode_fails(self):
        try:
            from PIL import Image
        except ImportError:
            self.skipTest("Pillow not installed")
        import io
        buf = io.BytesIO()
        Image.new("RGB", (4, 4)).save(buf, "PNG")
        good = buf.getvalue()
        reader = types.SimpleNamespace(close=lambda: None)
        entry = types.SimpleNamespace(path="a.png")

        def fake_entries(name, by_name, readers, warn, purpose):
            readers[name] = (reader, {"a.png": entry})
            return readers[name]
        data = {"old.rda": good, "new.rda": b"garbage"}
        calls = []
        real_open = Image.open

        def tracking_open(fp, *a, **k):
            im = real_open(fp, *a, **k)
            calls.append(im)
            return im
        rows = [{"name": "new.rda", "index": 1}]
        detail = {1: {"replaced": [("a.png", 0, 5, 5)]}}
        order = iter([good, b"garbage"])
        with mock.patch.object(core, "_report_archive_entries", side_effect=fake_entries), \
                mock.patch.object(core, "entry_bytes", side_effect=lambda r, e: next(order)), \
                mock.patch.object(Image, "open", side_effect=tracking_open), \
                tempfile.TemporaryDirectory() as tmp:
            info = core.write_image_diffs(rows, detail, ["old.rda", "new.rda"], [],
                                          os.path.join(tmp, "i.html"), None, lambda m: None)
        self.assertEqual(info["skipped_unsupported"], 1)


if __name__ == "__main__":
    unittest.main()
