import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.dont_write_bytecode = True
import release  # noqa: E402

VERSIONED = (release.CARGO_TOML, release.CARGO_LOCK, *release.READMES)


class ReleaseTest(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        (self.root / "docs").mkdir()
        (self.root / "app").mkdir()
        for name in (*VERSIONED, release.CHANGELOG):
            shutil.copyfile(ROOT / name, self.root / name)

    def test_bump_changes_only_the_version_of_the_project(self) -> None:
        release.bump(self.root, "99.0.1")
        for name in VERSIONED:
            before = (ROOT / name).read_text("utf-8").splitlines()
            after = (self.root / name).read_text("utf-8").splitlines()
            changed = [
                new for old, new in zip(before, after, strict=True) if old != new
            ]
            self.assertEqual(len(changed), 1, name)
            self.assertIn("99.0.1", changed[0])

    def test_bump_refuses_an_old_or_malformed_version(self) -> None:
        for version in ("", "0.0.1", release.current(ROOT), "v99.0.0", "99.0"):
            with self.assertRaises(ValueError):
                release.bump(self.root, version)

    def test_manifest_needs_every_file_and_the_right_tag(self) -> None:
        version = release.current(self.root)
        folder = self.root / "files"
        folder.mkdir()
        with self.assertRaises(ValueError):
            release.manifest(self.root, folder, f"v{version}")
        for file in release.FILES:
            (folder / file.name.format(version)).write_bytes(b"abc")
        with self.assertRaises(ValueError):
            release.manifest(self.root, folder, "v0.0.0")
        release.manifest(self.root, folder, f"v{version}")
        latest = json.loads((folder / "latest.json").read_text())
        self.assertEqual(latest["version"], version)
        # Programs of version 0.3.0 ask for these five names.
        for system in (
            "macos-aarch64",
            "macos-x86_64",
            "windows-x86_64",
            "windows-aarch64",
            "windows-x86",
        ):
            self.assertIn(system, latest["files"])
        self.assertTrue(latest["files"]["linux-x86_64"]["name"].endswith("_amd64.deb"))
        self.assertTrue(latest["files"]["linux-aarch64"]["name"].endswith("_arm64.deb"))
        self.assertEqual(latest["files"]["linux-x86_64-rpm"]["size"], 3)
        listed = (folder / release.CHECKSUMS).read_text().splitlines()
        self.assertEqual(len(listed), len(release.FILES) + 1)
        text = release.notes(self.root, folder, f"v{version}")
        for file in release.FILES:
            self.assertIn(f"/v{version}/{file.name.format(version)})", text)

    def test_release_needs_a_description(self) -> None:
        self.assertTrue(release.changes(self.root, release.current(self.root)))
        with self.assertRaises(ValueError):
            release.changes(self.root, "99.0.0")


if __name__ == "__main__":
    unittest.main()
