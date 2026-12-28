import mmap
import os
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract as core


class IndexLifecycleTests(unittest.TestCase):
    def test_short_document_closes_handle_before_raising(self):
        handle = mock.Mock()
        handle.fileno.side_effect = OSError("no fileno")
        handle.read.return_value = b"short"
        with mock.patch.object(core.os.path, "getsize", return_value=5), \
                mock.patch("builtins.open", return_value=handle):
            with self.assertRaises(core.Corrupt):
                core.Index("short.db")
        handle.close.assert_called_once()

    def test_close_releases_handle_and_mapping_once(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "file.db")
            with open(path, "wb") as fh:
                fh.write(b"x" * 64)
            index = object.__new__(core.Index)
            index.path = path
            index.size = 64
            index._closed = False
            index._fh = open(path, "rb")
            index.buf = mmap.mmap(index._fh.fileno(), 0, access=mmap.ACCESS_READ)
            index._finalizer = core.weakref.finalize(
                index, core._close_index_resources, index.buf, index._fh)

            index.close()
            index.close()

            self.assertTrue(index._closed)
            self.assertEqual(index.buf, b"")
            self.assertIsNone(index._fh)

    def test_install_close_releases_lazy_index(self):
        install = core.Install("C:/example", "117")
        index = mock.Mock()
        install._index = index

        install.close()
        install.close()

        index.close.assert_called_once()
        self.assertIsNone(install._index)


if __name__ == "__main__":
    unittest.main()
