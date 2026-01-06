"""Version numbers and the files of a release. Changes files only; Git stays with the owner.

bump [1.2.3]       writes the version everywhere and prints the commands that publish it
check              the version has its notes in docs/CHANGELOG.md; prints the version
manifest DIR TAG   run by GitHub: writes latest.json and SHA256SUMS.txt next to the files
notes DIR TAG      run by GitHub: prints the text of the release
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
CARGO_TOML, CARGO_LOCK = "app/Cargo.toml", "app/Cargo.lock"
CHANGELOG = "docs/CHANGELOG.md"
LANGUAGES = ("es", "pt", "de", "fr", "ko", "ja", "zh", "hi", "uk", "ru")
READMES = ("README.md", *(f"docs/README.{code}.md" for code in LANGUAGES))
VERSION = r"\d+\.\d+\.\d+"
CHECKSUMS = "SHA256SUMS.txt"
DOWNLOADS = "https://github.com/d9911/PiStream/releases/download"


class File(NamedTuple):
    system: str
    name: str
    about: str
    # The name under which the application asks for its update.
    update: str | None = None


# Every file of a release. A release without one of them is not published.
FILES = (
    *(
        File(f"🪟 {system}", f"PiStreamTerminal-{{}}-windows-{label}{end}", about, key)
        for system, label, update in (
            ("Windows 10 and 11, x64: Intel and AMD", "x86_64", "windows-x86_64"),
            ("Windows 11, ARM64: Snapdragon", "arm64", "windows-aarch64"),
            ("Windows 10, 32-bit", "x86", "windows-x86"),
        )
        for end, about, key in (
            ("-setup.exe", "**installer**", update),
            (".exe", "one file, no installation", None),
            (".zip", "window and console version, no installation", None),
        )
    ),
    *(
        File(
            f"🍎 macOS 11+, {system}",
            f"PiStreamTerminal-{{}}-macos-{label}.{end}",
            about,
            key,
        )
        for system, label, update in (
            ("Apple silicon: M1 and newer", "arm64", "macos-aarch64"),
            ("Intel", "x86_64", "macos-x86_64"),
            ("both processors", "universal", None),
        )
        for end, about, key in (
            ("pkg", "**installer**", None),
            ("dmg", "disk image: drag the program to Applications", update),
            ("zip", "application in an archive", None),
        )
    ),
    *(
        File(f"🐧 Linux, {system}", name, about, f"linux-{label}{kind}")
        for system, label, debian in (
            ("Intel and AMD", "x86_64", "amd64"),
            ("ARM64", "aarch64", "arm64"),
        )
        for name, about, kind in (
            (
                f"PiStreamTerminal-{{}}-linux-{label}-setup.run",
                "**installer** for any system, without administrator rights",
                "-setup",
            ),
            (
                f"pistreamterminal_{{}}_{debian}.deb",
                "**installer** for Ubuntu, Debian, Mint",
                "",
            ),
            (
                f"PiStreamTerminal-{{}}-linux-{label}.rpm",
                "**installer** for Fedora",
                "-rpm",
            ),
            (
                f"PiStreamTerminal-{{}}-linux-{label}.pkg.tar.zst",
                "**installer** for Arch Linux",
                "-arch",
            ),
            (
                f"PiStreamTerminal-{{}}-linux-{label}.AppImage",
                "any system, one file, no installation",
                "-appimage",
            ),
            (
                f"PiStreamTerminal-{{}}-linux-{label}.tar.gz",
                "archive, no installation",
                "-tar",
            ),
        )
    ),
)
PORTABLE = (".zip", ".AppImage", ".tar.gz", "-x86_64.exe", "-arm64.exe", "-x86.exe")
# {name of a file: its folder in build}
FOLDERS = {
    file.name: "portable" if file.name.endswith(PORTABLE) else "installers"
    for file in FILES
}


def locate(folder: Path, file: File, version: str) -> Path:
    """GitHub keeps all files together, build has two folders."""
    name = file.name.format(version)
    own = folder / FOLDERS[file.name] / name
    return own if own.is_file() else folder / name


def current(root: Path) -> str:
    match = re.search(
        rf'^version = "({VERSION})"$', (root / CARGO_TOML).read_text("utf-8"), re.M
    )
    if not match:
        raise ValueError("Cargo.toml has no version like 1.2.3")
    return match[1]


def number(version: str) -> tuple[int, ...]:
    if not re.fullmatch(VERSION, version):
        raise ValueError(f"Expected a version like 1.2.3, got: {version or 'nothing'}")
    return tuple(map(int, version.split(".")))


def bump(root: Path, version: str) -> None:
    before = current(root)
    if number(version) <= number(before):
        raise ValueError(f"The new version must be higher than {before}")
    replacements = {
        CARGO_TOML: (rf'^version = "{VERSION}"$', f'version = "{version}"'),
        CARGO_LOCK: (
            rf'(?<=^name = "PiStreamTerminal"\n)version = "{VERSION}"$',
            f'version = "{version}"',
        ),
    }
    for name in READMES:
        replacements[name] = (
            rf"^!\[version: {VERSION}\]\((.*?/version-){VERSION}-",
            rf"![version: {version}](\g<1>{version}-",
        )
    texts = {}
    # Every file is checked before the first one is written.
    for name, (pattern, replacement) in replacements.items():
        text, count = re.subn(
            pattern, replacement, (root / name).read_text("utf-8"), count=1, flags=re.M
        )
        if not count:
            raise ValueError(f"No version found in {name}")
        texts[name] = text
    for name, text in texts.items():
        (root / name).write_text(text, "utf-8", newline="\n")


def changes(root: Path, version: str) -> str:
    """The part of the changelog about one version."""
    text = (root / CHANGELOG).read_text("utf-8")
    match = re.search(
        rf"^## {re.escape(version)}\b[^\n]*\n(.*?)(?=^## |\Z)", text, re.M | re.S
    )
    if not match or not match[1].strip():
        raise ValueError(f"Describe version {version} in {CHANGELOG} first")
    return match[1].strip()


def tagged(root: Path, tag: str) -> str:
    version = current(root)
    if tag != f"v{version}":
        raise ValueError(f"Tag {tag} does not match version {version} in Cargo.toml")
    return version


def manifest(root: Path, folder: Path, tag: str) -> None:
    version = tagged(root, tag)
    updates = {}
    for file in FILES:
        path = locate(folder, file, version)
        if not path.is_file():
            raise ValueError(f"File is missing: {path.name}")
        if file.update:
            updates[file.update] = {
                "name": path.name,
                "size": path.stat().st_size,
                "sha256": digest(path),
            }
    (folder / "latest.json").write_text(
        json.dumps({"version": version, "files": updates}, indent=2) + "\n", "utf-8"
    )
    published = sorted(p for p in folder.iterdir() if p.name != CHECKSUMS)
    (folder / CHECKSUMS).write_text(
        "".join(f"{digest(path)}  {path.name}\n" for path in published), "utf-8"
    )


def notes(root: Path, folder: Path, tag: str) -> str:
    version = tagged(root, tag)
    rows = []
    for file in FILES:
        name = file.name.format(version)
        size = locate(folder, file, version).stat().st_size / 1_000_000
        rows.append(
            f"| {file.system} | [{name}]({DOWNLOADS}/{tag}/{name}) | {file.about} | {size:.1f} MB |"
        )
    return "\n".join(
        [
            changes(root, version),
            "",
            "## 📦 Files",
            "",
            "| System | File | What it is | Size |",
            "| --- | --- | --- | ---: |",
            *rows,
            "",
            "The files have no paid signature, so Windows and macOS warn about an unknown developer. "
            f"The [README](https://github.com/d9911/PiStream/tree/{tag}#-install) shows how to open them. "
            f"`{CHECKSUMS}` lets you check a download.",
        ]
    )


def digest(path: Path) -> str:
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("bump").add_argument("version", nargs="?")
    actions.add_parser("check")
    for name in ("manifest", "notes"):
        publish = actions.add_parser(name)
        publish.add_argument("folder", type=Path)
        publish.add_argument("tag")
    args = parser.parse_args()
    if args.action == "manifest":
        manifest(ROOT, args.folder, args.tag)
    elif args.action == "notes":
        print(notes(ROOT, args.folder, args.tag))
    elif args.action == "check":
        changes(ROOT, current(ROOT))
        print(current(ROOT))
    else:
        version = args.version or input(f"Now {current(ROOT)}. New version: ").strip()
        bump(ROOT, version)
        print(f"Version {version} is written. Describe it in {CHANGELOG}, then run:\n")
        print("  git add -A")
        print(f'  git commit -m "chore: release {version}"')
        print("  git push origin master")
        print("\nGitHub builds all files and publishes the release by itself.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
