"""The compiled parts are optional (rust_library)."""
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import rust_library  # noqa: E402


class LibraryTests(unittest.TestCase):
    def setUp(self):
        patch = mock.patch.dict(rust_library._known, clear=True)
        patch.start()
        self.addCleanup(patch.stop)

    def test_a_missing_or_broken_library_is_none(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertIsNone(rust_library.load("nothing", 1, folder))
            Path(folder, "anno_broken.dll").write_bytes(b"no library")
            self.assertIsNone(rust_library.load("broken", 1, folder))

    def test_another_version_is_none(self):
        library = mock.Mock()
        library.anno_some_version.return_value = 2
        with mock.patch.object(rust_library.ctypes, "CDLL", return_value=library):
            self.assertIsNone(rust_library.load("some", 1))
            self.assertIs(rust_library.load("some", 2), library)

    def test_it_can_be_switched_off(self):
        with mock.patch.dict(rust_library.os.environ, {rust_library.OFF: "1"}), \
                mock.patch.object(rust_library.ctypes, "CDLL") as opened:
            self.assertIsNone(rust_library.load("some", 1))
        opened.assert_not_called()


if __name__ == "__main__":
    unittest.main()
