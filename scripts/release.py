"""Version numbers and the update list of a release. Changes files only; Git stays with the owner.

bump 1.2.3         writes the version everywhere and prints the commands that publish it
manifest DIR TAG   run by GitHub: writes latest.json and SHA256SUMS next to the installers
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
READMES = ("README.md", "docs/README.ru.md", "docs/README.es.md")
VERSION = r"\d+\.\d+\.\d+"
# The key is the system and processor as the application itself names them.
INSTALLERS = {
    "macos-aarch64": "PiStreamTerminal-{}-macos-arm64.dmg",
    "macos-x86_64": "PiStreamTerminal-{}-macos-x86_64.dmg",
    "windows-x86_64": "PiStreamTerminal-{}-windows-x86_64-setup.exe",
    "linux-x86_64": "pistreamterminal_{}_amd64.deb",
    "linux-aarch64": "pistreamterminal_{}_arm64.deb",
}


def current(root: Path) -> str:
    match = re.search(
        rf'^version = "({VERSION})"$', (root / "Cargo.toml").read_text("utf-8"), re.M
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
        "Cargo.toml": (rf'^version = "{VERSION}"$', f'version = "{version}"'),
        "Cargo.lock": (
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


def manifest(root: Path, folder: Path, tag: str) -> None:
    version = current(root)
    if tag != f"v{version}":
        raise ValueError(f"Tag {tag} does not match version {version} in Cargo.toml")
    files = {}
    for platform, template in INSTALLERS.items():
        path = folder / template.format(version)
        if not path.is_file():
            raise ValueError(f"Installer is missing: {path.name}")
        files[platform] = {
            "name": path.name,
            "size": path.stat().st_size,
            "sha256": digest(path),
        }
    (folder / "latest.json").write_text(
        json.dumps({"version": version, "files": files}, indent=2) + "\n", "utf-8"
    )
    published = sorted(p for p in folder.iterdir() if p.name != "SHA256SUMS")
    (folder / "SHA256SUMS").write_text(
        "".join(f"{digest(path)}  {path.name}\n" for path in published), "utf-8"
    )


def digest(path: Path) -> str:
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("bump").add_argument("version")
    publish = actions.add_parser("manifest")
    publish.add_argument("folder", type=Path)
    publish.add_argument("tag")
    args = parser.parse_args()
    if args.action == "manifest":
        manifest(ROOT, args.folder, args.tag)
        return
    bump(ROOT, args.version)
    print(f"Version {args.version} is written. To publish it, run:\n")
    print("  git add -A")
    print(f'  git commit -m "chore: release {args.version}"')
    print(f"  git tag v{args.version}")
    print(f"  git push origin master v{args.version}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
