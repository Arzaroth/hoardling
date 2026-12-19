from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase

from hoardling.connectors import connectors, unpack


class Connectors(TestCase):
    def test_pinned_modules_build_in_memory(self):
        with connectors() as core:
            for name in ("fortuneo", "caissedepargne"):
                backend = core.build_backend(name, {"login": "000", "password": "000"})
                self.assertEqual(backend.NAME, name)
                self.assertIsNone(core.storage)
                self.assertTrue(callable(backend.iter_accounts))
                self.assertTrue(callable(backend.iter_history))

    def test_changed_archive_is_never_loaded(self):
        with TemporaryDirectory() as folder:
            cache = Path(folder)
            (cache / "caissedepargne.tar.gz").write_bytes(b"unexpected")
            with self.assertRaises(ValueError):
                unpack(cache / "modules", cache)
            self.assertFalse((cache / "modules").exists())
