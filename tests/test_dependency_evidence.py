import json
from pathlib import Path
import tempfile
import unittest

from dependency_evidence import frontend_inventory, notice_files, locked_crates, copy_mpl_archive


class DependencyEvidenceTests(unittest.TestCase):
    def test_explicit_notice_and_hash(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "pkg"
            source.mkdir()
            (source / "LICENSE").write_text("License text", encoding="utf-8")
            (source / "terms").write_text("Explicit terms", encoding="utf-8")
            result = notice_files(source, root / "out", "terms")
            self.assertEqual(set(result), {"LICENSE", "terms"})
            self.assertTrue(all(len(value) == 64 for value in result.values()))

    def test_archive_checksum(self):
        import hashlib
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "registry" / "src" / "index" / "demo-1.0.0"
            source.mkdir(parents=True)
            archive = root / "registry" / "cache" / "index" / "demo-1.0.0.crate"
            archive.parent.mkdir(parents=True)
            archive.write_bytes(b"fixture")
            package = {"name": "demo", "version": "1.0.0"}
            checksum = hashlib.sha256(b"fixture").hexdigest()
            self.assertEqual(copy_mpl_archive(package, source, checksum, root / "out"), archive.name)
            with self.assertRaises(ValueError):
                copy_mpl_archive(package, source, "0"*64, root / "out")

    def test_client_inventory_rejects_unlocked_package(self):
        with tempfile.TemporaryDirectory() as tmp:
            app = Path(tmp)
            (app / "build").mkdir()
            packages = {"": {}}
            rows = []
            for name in ("three", "svelte", "@tauri-apps/api"):
                rel = "node_modules/" + name
                dest = app / rel
                dest.mkdir(parents=True)
                (dest / "package.json").write_text(json.dumps({"name": name, "version": "1.0.0"}))
                packages[rel] = {"version": "1.0.0", "integrity": "sha512-test"}
                rows.append({"name": name, "version": "1.0.0", "identifier": "MIT", "text": "test"})
            (app / "package-lock.json").write_text(json.dumps({"packages": packages}))
            path = app / "build" / "third-party-licenses.json"
            path.write_text(json.dumps(rows))
            self.assertEqual(len(frontend_inventory(app)[0]), 3)
            rows[0]["version"] = "2.0.0"
            path.write_text(json.dumps(rows))
            with self.assertRaises(ValueError):
                frontend_inventory(app)
