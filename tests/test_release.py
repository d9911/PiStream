import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
sys.dont_write_bytecode = True
import release  # noqa: E402


class ReleaseTest(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        (self.root / "docs").mkdir()
        for name in ("Cargo.toml", "Cargo.lock", *release.READMES):
            shutil.copyfile(ROOT / name, self.root / name)

    def test_bump_changes_only_the_version_of_the_project(self) -> None:
        release.bump(self.root, "99.0.1")
        for name in ("Cargo.toml", "Cargo.lock", *release.READMES):
            before = (ROOT / name).read_text("utf-8").splitlines()
            after = (self.root / name).read_text("utf-8").splitlines()
            changed = [new for old, new in zip(before, after, strict=True) if old != new]
            self.assertEqual(len(changed), 1, name)
            self.assertIn("99.0.1", changed[0])

    def test_bump_refuses_an_old_or_malformed_version(self) -> None:
        for version in ("", "0.0.1", release.current(ROOT), "v99.0.0", "99.0"):
            with self.assertRaises(ValueError):
                release.bump(self.root, version)

    def test_manifest_needs_every_installer_and_the_right_tag(self) -> None:
        version = release.current(self.root)
        folder = self.root / "files"
        folder.mkdir()
        with self.assertRaises(ValueError):
            release.manifest(self.root, folder, f"v{version}")
        for template in release.INSTALLERS.values():
            (folder / template.format(version)).write_bytes(b"abc")
        with self.assertRaises(ValueError):
            release.manifest(self.root, folder, "v0.0.0")
        release.manifest(self.root, folder, f"v{version}")
        latest = json.loads((folder / "latest.json").read_text())
        self.assertEqual(latest["version"], version)
        self.assertEqual(set(latest["files"]), set(release.INSTALLERS))
        self.assertEqual(latest["files"]["linux-x86_64"]["size"], 3)
        self.assertEqual(len((folder / "SHA256SUMS").read_text().splitlines()), 6)


if __name__ == "__main__":
    unittest.main()
