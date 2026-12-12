"""Source/provenance checks only; no benchmark, compiler or network is invoked."""

import json
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest

import export_cloud


MANIFEST = '''[workspace.package]
version = "0.98.0"
[workspace.dependencies]
glyphux-gpu = { version = "0.13.0", default-features = false, features = ["shaping"] }
other = "1"
'''
LOCK = '''version = 4
[[package]]
name = "glyphux"
version = "0.13.0"
source = "registry+test"
checksum = "abc"
[[package]]
name = "glyphux-gpu"
version = "0.13.0"
source = "registry+test"
checksum = "def"
dependencies = ["glyphux"]
[[package]]
name = "other"
version = "1.0.0"
'''


def run(repo, *args):
    subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True)


class ExportTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.sprig = self.root / "sprig"
        self.glyphux = self.root / "glyphux"
        for repo in (self.sprig, self.glyphux):
            repo.mkdir()
            run(repo, "init")
            run(repo, "config", "user.name", "Source export test")
            run(repo, "config", "user.email", "export@example.invalid")
            run(repo, "config", "core.autocrlf", "false")
        (self.sprig / "bench").mkdir()
        self.write(self.sprig / "Cargo.toml", MANIFEST)
        self.write(self.sprig / "Cargo.lock", LOCK)
        self.write(self.sprig / "bench/Cargo.lock", LOCK)
        self.write(self.sprig / "source.rs", "// source\n")
        self.write(self.glyphux / "Cargo.toml", '[workspace.package]\nversion = "0.14.0"\n')
        (self.glyphux / "crates/glyphux-gpu").mkdir(parents=True)
        self.write(self.glyphux / "crates/glyphux-gpu/Cargo.toml", "# package\n")
        for repo in (self.sprig, self.glyphux):
            run(repo, "add", ".")
            run(repo, "-c", "commit.gpgsign=false", "commit", "-m", "Fixture")
        self.write(self.sprig / "Cargo.toml", MANIFEST.replace(
            'version = "0.13.0"',
            f'version = "0.14.0", path = "{self.glyphux.as_posix()}/crates/glyphux-gpu"',
        ))
        local_lock = LOCK.replace("0.13.0", "0.14.0")
        for line in ('source = "registry+test"\n', 'checksum = "abc"\n', 'checksum = "def"\n'):
            local_lock = local_lock.replace(line, "")
        for name in ("Cargo.lock", "bench/Cargo.lock"):
            self.write(self.sprig / name, local_lock)

    @staticmethod
    def write(path, text):
        path.write_text(text, encoding="utf-8")

    def export(self, name="source.tar.gz"):
        return export_cloud.export(self.sprig, self.glyphux, self.root / name)

    def extract(self):
        self.export()
        extracted = self.root / "extracted"
        with tarfile.open(self.root / "source.tar.gz") as archive:
            archive.extractall(extracted, filter="data")
        return extracted

    def test_deterministic_portable_export_preserves_checkouts(self):
        before = (self.sprig / "Cargo.toml").read_bytes()
        self.write(self.sprig / "untracked-secret", "not a source file")
        first, digest = self.export()
        second, other_digest = self.export("second.tar.gz")
        self.assertEqual(first, second)
        self.assertEqual(digest, other_digest)
        self.assertEqual(before, (self.sprig / "Cargo.toml").read_bytes())
        self.assertNotIn("sprig/untracked-secret", first["files"])
        with tarfile.open(self.root / "source.tar.gz") as archive:
            manifest = archive.extractfile("sprig/Cargo.toml").read().decode()
            self.assertIn('../glyphux/crates/glyphux-gpu', manifest)
            self.assertNotIn(self.root.as_posix(), manifest)
            self.assertFalse(any(".git/" in name for name in archive.getnames()))

    def test_rejects_uncommitted_source_in_either_repository(self):
        for repo, name in ((self.sprig, "source.rs"), (self.glyphux, "crates/glyphux-gpu/Cargo.toml")):
            with self.subTest(repo=repo):
                path = repo / name
                old = path.read_bytes()
                path.write_bytes(old + b"// changed\n")
                with self.assertRaisesRegex(ValueError, "Commit source"):
                    self.export()
                path.write_bytes(old)

    def test_rejects_staged_source_change(self):
        self.write(self.sprig / "source.rs", "// changed\n")
        run(self.sprig, "add", "source.rs")
        with self.assertRaisesRegex(ValueError, "Commit source"):
            self.export()

    def test_rejects_unrelated_manifest_change(self):
        path = self.sprig / "Cargo.toml"
        self.write(path, path.read_text(encoding="utf-8").replace('other = "1"', 'other = "2"'))
        with self.assertRaisesRegex(ValueError, "beyond"):
            self.export()

    def test_rejects_wrong_dependency_path(self):
        self.write(self.sprig / "Cargo.toml", MANIFEST)
        with self.assertRaisesRegex(ValueError, "point to"):
            self.export()

    def test_rejects_unrelated_lockfile_change(self):
        path = self.sprig / "bench/Cargo.lock"
        self.write(path, path.read_text(encoding="utf-8").replace("1.0.0", "2.0.0"))
        with self.assertRaisesRegex(ValueError, "must differ only"):
            self.export()

    def test_never_overwrites_an_existing_artifact(self):
        path = self.root / "source.tar.gz"
        path.write_bytes(b"keep")
        with self.assertRaises(FileExistsError):
            self.export()
        self.assertEqual(path.read_bytes(), b"keep")

    def test_verifies_extracted_files_and_detects_tampering(self):
        extracted = self.extract()
        self.assertEqual(export_cloud.verify(extracted)["format"], 1)
        self.write(extracted / "sprig/source.rs", "changed")
        with self.assertRaisesRegex(ValueError, "checksum mismatch"):
            export_cloud.verify(extracted)

    def test_rejects_manifest_path_traversal(self):
        extracted = self.extract()
        path = extracted / "sources.json"
        manifest = json.loads(path.read_text(encoding="utf-8"))
        manifest["files"]["../outside"] = {"sha256": "irrelevant"}
        self.write(path, json.dumps(manifest))
        with self.assertRaisesRegex(ValueError, "Non-portable"):
            export_cloud.verify(extracted)


if __name__ == "__main__":
    unittest.main()
