"""Behaviour of the two largest user-facing reports in anno_rda_extract.

`run_verify` is driven end to end against a real install built in a temp folder
(RDA archives plus a file_h.db index, from the builders in test_rda_format) and a
real extracted folder. `_ow_html` is fed the row/total shapes cmd_overwrites builds.
"""

import contextlib
import io
import json
import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import anno_rda_extract as core
from test_rda_format import (BlockSpec, FileSpec, TempDirTestCase, build_index, build_rda,
                             write_file)

# Final content after both archives: data1.rda replaces a.xml, b.txt stays from data0.rda.
FINAL_FILES = {"data/a.xml": b"ALPHA-2", "data/b.txt": b"bravo"}


class RunVerifyTests(TempDirTestCase):
    def setUp(self):
        super().setUp()
        maindata = os.path.join(self.tmp, "game", "maindata")
        os.makedirs(maindata)
        write_file(os.path.join(maindata, "data0.rda"), build_rda(core.V22, [BlockSpec([
            FileSpec("data/a.xml", b"alpha"), FileSpec("data/b.txt", b"bravo")])]))
        write_file(os.path.join(maindata, "data1.rda"), build_rda(core.V22, [BlockSpec([
            FileSpec("data/a.xml", FINAL_FILES["data/a.xml"])])]))
        self.install = core.Install(os.path.join(self.tmp, "game"), "117")
        self.addCleanup(self.install.close)
        write_file(self.install.index_path, build_index(
            ["maindata/data0.rda", "maindata/data1.rda"],
            [("data/a.xml", 1, 0, len(FINAL_FILES["data/a.xml"])),
             ("data/b.txt", 0, 0, len(FINAL_FILES["data/b.txt"]))]))
        self.out = os.path.join(self.tmp, "extracted")
        for rel, data in FINAL_FILES.items():
            self._write_extracted(rel, data)
        self.warnings = []

    def _write_extracted(self, rel, data):
        path = os.path.join(self.out, *rel.split("/"))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        write_file(path, data)
        return path

    def _verify(self, *extra):
        args = core.build_parser().parse_args(["verify", "-d", self.out, *extra])
        stdout = io.StringIO()
        with contextlib.redirect_stdout(stdout):
            rc = core.run_verify(args, self.install, self.warnings.append)
        return rc, stdout.getvalue()

    def _verify_json(self, *extra):
        rc, text = self._verify("--json", *extra)
        return rc, json.loads(text)

    def test_matching_folder_is_clean_against_the_index(self):
        rc, result = self._verify_json()

        self.assertEqual(rc, 0)
        self.assertTrue(result["clean"])
        self.assertEqual(result["compared_with"], "index")
        self.assertEqual((result["expected"], result["found"]), (2, 2))
        self.assertEqual(self.warnings, [])

    def test_matching_folder_is_clean_with_content_hashes(self):
        rc, result = self._verify_json("--hash")

        self.assertEqual(rc, 0)
        self.assertTrue(result["clean"])
        self.assertEqual(result["compared_with"], "layered")
        self.assertEqual((result["hash_differs"], result["unreadable"]), (0, 0))

    def test_size_mismatch_is_reported_and_not_clean(self):
        self._write_extracted("data/b.txt", b"bravo, longer")

        rc, result = self._verify_json()

        self.assertEqual(rc, 2)
        self.assertFalse(result["clean"])
        self.assertEqual(result["size_differs"], 1)
        self.assertEqual(result["examples"]["size_differs"], ["data/b.txt"])

    def test_same_size_different_content_needs_hash(self):
        self._write_extracted("data/b.txt", b"BRAVO")

        rc_sizes, by_size = self._verify_json()
        rc_hash, by_hash = self._verify_json("--hash")

        self.assertEqual((rc_sizes, by_size["clean"]), (0, True))
        self.assertEqual(rc_hash, 2)
        self.assertEqual(by_hash["examples"]["hash_differs"], ["data/b.txt"])

    def test_missing_and_extra_files_are_reported(self):
        os.remove(os.path.join(self.out, "data", "b.txt"))
        self._write_extracted("data/stray.dds", b"old extract")

        rc, result = self._verify_json()

        self.assertEqual(rc, 2)
        self.assertEqual(result["examples"]["missing"], ["data/b.txt"])
        self.assertEqual(result["examples"]["extra"], ["data/stray.dds"])

    def test_unreadable_file_makes_the_result_not_clean(self):
        real_hash_file = core._hash_file
        locked = os.path.join(self.out, "data", "b.txt")

        def hash_file(path, algo="sha1"):
            if os.path.normcase(path) == os.path.normcase(locked):
                raise PermissionError(13, "Permission denied")
            return real_hash_file(path, algo)

        report = os.path.join(self.tmp, "verify.tsv")
        with mock.patch.object(core, "_hash_file", side_effect=hash_file):
            rc_json, result = self._verify_json("--hash")
            rc_text, text = self._verify("--hash", "--color", "never", "--report", report)

        self.assertEqual(rc_json, 2)
        self.assertFalse(result["clean"])
        self.assertEqual(result["unreadable"], 1)
        self.assertEqual(result["hash_differs"], 0)
        self.assertEqual(result["examples"]["unreadable"], ["data/b.txt"])
        self.assertEqual(rc_text, 2)
        self.assertIn("unreadable, content not checked", text)
        self.assertIn("clean: no", text)
        with open(report, encoding="utf-8") as fh:
            rows = [line.split("\t") for line in fh.read().splitlines()]
        self.assertEqual(rows[0], ["kind", "path", "expected_size", "actual_size"])
        self.assertEqual([row[:2] for row in rows[1:]], [["unreadable", "data/b.txt"]])

    def test_text_output_lists_differences(self):
        os.remove(os.path.join(self.out, "data", "a.xml"))

        rc, text = self._verify("--color", "never")

        self.assertEqual(rc, 2)
        self.assertIn("missing 1", text)
        self.assertIn("    data/a.xml", text)
        self.assertIn("clean: no", text)

    def test_missing_folder_is_an_error(self):
        os.rename(self.out, self.out + "-gone")

        with self.assertRaises(core.ExtractError):
            self._verify()


def _row(index, name, new=0, replaced=0, deleted=0, replaced_bytes=0, live_after=0):
    return {"index": index, "name": name, "new": new, "replaced": replaced,
            "deleted": deleted, "new_bytes": new * 10, "replaced_bytes": replaced_bytes,
            "live_after": live_after}


class OverwriteHtmlTests(unittest.TestCase):
    EVIL_ARCHIVE = "zz_<b>patch</b>&1.rda"
    EVIL_PATH = "data/<script>alert(1)</script>.xml"

    def _html(self, **kw):
        names = ["data0.rda", self.EVIL_ARCHIVE, "data2.rda"]
        rows = [_row(0, names[0], new=3, live_after=3),
                _row(1, names[1], new=1, replaced=2, deleted=1, replaced_bytes=300,
                     live_after=3),
                _row(2, names[2], new=1, live_after=4)]
        totals = {"final_files": 4, "overwritten": {"a", "b"}, "replaced": 2,
                  "replaced_bytes": 300, "deleted": 1}
        detail = {1: {"replaced": [(self.EVIL_PATH, 0, 100, 120),
                                   ("data/plain.xml", 0, 50, 180)],
                      "deleted": [("data/gone.txt", 7)]}}
        top_files = [("data/plain.xml", 2, 0, 1, 180, 230, "data/plain.xml")]
        args = dict(game="117", label="Anno 117 <test>", rows=rows, totals=totals,
                    folders=[("data/<odd>", 300)], top_files=top_files, names=names,
                    focus_name=None, focus_rows=[], focus_deletes=[],
                    filters="all files", generated="2026-12-07 12:00", detail=detail)
        args.update(kw)
        return core._ow_html(**args)

    def test_names_and_paths_are_escaped(self):
        html = self._html()

        for raw in (self.EVIL_ARCHIVE, self.EVIL_PATH, "Anno 117 <test>", "data/<odd>"):
            self.assertNotIn(raw, html)
        self.assertIn("zz_&lt;b&gt;patch&lt;/b&gt;&amp;1.rda", html)
        self.assertIn("data/&lt;script&gt;alert(1)&lt;/script&gt;.xml", html)
        self.assertIn("Anno 117 &lt;test&gt;", html)
        self.assertNotIn("<script>alert", html)

    def test_lists_overwrites_and_deletions_of_each_archive(self):
        html = self._html()

        self.assertEqual(html.count("<details id='a"), 1)
        self.assertIn("<details id='a1'>", html)
        self.assertIn("<a href='#a1'>", html)
        self.assertIn("2 replaced · 1 deleted", html)
        detail = html[html.index("<details id='a1'>"):]
        detail = detail[:detail.index("</details>")]
        # largest old size first, each with previous archive, sizes and delta
        self.assertLess(detail.index("data/&lt;script"), detail.index("data/plain.xml"))
        self.assertIn("<td>data0.rda</td><td class='n'>50</td><td class='n'>180</td>"
                      "<td class='n'>+130</td>", detail)
        self.assertIn("<td class='n'>100</td><td class='n'>120</td><td class='n'>+20</td>",
                      detail)
        self.assertIn("<td class='p'>data/gone.txt</td><td class='n'>7</td>", detail)

    def test_html_limit_truncates_with_a_note(self):
        html = self._html(html_limit=1)

        detail = html[html.index("<details id='a1'>"):]
        detail = detail[:detail.index("</details>")]
        self.assertIn("data/&lt;script", detail)
        self.assertNotIn("data/plain.xml", detail)
        self.assertIn("1 more replaced files with --csv", detail)

    def test_no_replacements_says_so(self):
        html = self._html(detail={}, rows=[_row(0, "data0.rda", new=2, live_after=2)])

        self.assertIn("no replacements in this selection", html)
        self.assertNotIn("<details id='a", html)

    def test_focus_archive_gets_its_own_section(self):
        html = self._html(focus_name=self.EVIL_ARCHIVE,
                          focus_rows=[("data/plain.xml", 0, 50, 180)],
                          focus_deletes=[("data/gone.txt", 7)])

        self.assertIn('<details id="focus">', html)
        self.assertIn("<a href='#focus'>focus: zz_&lt;b&gt;patch", html)
        self.assertNotIn("<details id='a1'>", html)

    def test_report_links_are_attribute_escaped(self):
        html = self._html(diff_href="it's-diffs.html", diff_files=3)

        self.assertIn("<a href='it&#x27;s-diffs.html'>content diffs (3)</a>", html)


if __name__ == "__main__":
    unittest.main()
