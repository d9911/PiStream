"""Puts finished files into build: installers, programs without installation and their list."""

from __future__ import annotations

import json
import os
import platform
import subprocess
import sys
import tempfile
import threading
import time
from collections.abc import Callable, Iterable, Iterator
from contextlib import contextmanager
from pathlib import Path
from typing import Any

import release

from . import report
from .common import DIST, NAME, ROOT, VERSION, WORK, run

Create = Callable[[Path], tuple[Path | None, list[Path]]]
# Names of the files made by this start of the build.
FRESH: set[str] = set()
# Systems are packed at the same time, but only one of them changes build.
ONE_AT_A_TIME = threading.Lock()


def place(name: str) -> Path:
    """Files of a release lie in two folders, everything else directly in build."""
    folder = release.FOLDERS.get(name.replace(VERSION, "{}"), "")
    return DIST / folder / name


def opened_programs() -> list[Path]:
    """Programs that were started from build."""
    if sys.platform == "win32":
        question = (
            "Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith($env:PISTREAM_BUILD) }"
            " | Select-Object -ExpandProperty Path"
        )
        listed = run(
            *("powershell.exe", "-NoProfile", "-Command", question),
            env=dict(os.environ, PISTREAM_BUILD=str(DIST) + os.sep),
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
        ).stdout
        return [Path(line.strip()) for line in listed.splitlines() if line.strip()]
    if sys.platform == "darwin":
        listed = run("/bin/ps", "-axo", "comm=", capture_output=True, text=True).stdout
        paths = [Path(line.strip()) for line in listed.splitlines()]
    else:
        paths = []
        for entry in Path("/proc").glob("[0-9]*/exe"):
            try:
                paths.append(entry.resolve())
            except (OSError, RuntimeError):
                continue
    return [path for path in paths if path.is_relative_to(DIST)]


def require_closed(targets: Iterable[Path]) -> None:
    """A program that is open cannot be replaced; other copies do not matter."""
    places = set(targets)
    for path in opened_programs():
        if not places.isdisjoint((path, *path.parents)):
            raise ValueError(f"Close this program and build again: {path}")


def replace(stage: Path, outputs: list[Path]) -> None:
    """Move finished files to build. After an error the previous ones are put back."""
    targets = {source: place(source.name) for source in outputs}
    # Every place is checked before the first file is replaced.
    if any(target.is_symlink() for target in targets.values()):
        raise ValueError("A link in build is not replaced; the previous files are kept")
    require_closed(targets.values())
    backup = stage / "previous"
    backup.mkdir()
    saved: list[tuple[Path, Path]] = []
    moved: list[Path] = []
    try:
        for source, target in targets.items():
            target.parent.mkdir(parents=True, exist_ok=True)
            if target.exists():
                previous = backup / source.name
                target.rename(previous)
                saved.append((previous, target))
            source.rename(target)
            moved.append(target)
    except BaseException:
        for target in reversed(moved):
            target.rename(stage / ("incomplete-" + target.name))
        for previous, target in reversed(saved):
            previous.rename(target)
        raise


@contextmanager
def only_program() -> Iterator[None]:
    """Two builds started in two windows do not replace the same files together."""
    with (WORK / "package.lock").open("a+b") as lock:
        if os.name == "nt":
            msvcrt: Any = __import__("msvcrt")
            lock.write(b"0")
            lock.flush()
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl

            fcntl.flock(lock.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield


def package(create: Create, target: str) -> list[Path]:
    """Build in a temporary folder; replace the finished files only when all of them are ready."""
    if WORK.is_symlink() or DIST.is_symlink():
        raise ValueError("The build folders must be ordinary project directories")
    WORK.mkdir(parents=True, exist_ok=True)
    DIST.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(
        prefix="package-", dir=WORK, ignore_cleanup_errors=True
    ) as directory:
        stage = Path(directory)
        application, files = create(stage)
        if not files or not all(path.is_file() for path in files):
            raise ValueError("A file was not made; the previous ones are kept")
        outputs = list(files)
        if application:
            outputs += [application, describe(stage, application, files, target)]
        with ONE_AT_A_TIME, only_program():
            replace(stage, outputs)
            FRESH.update(path.name for path in files)
    return [place(path.name) for path in files]


def describe(stage: Path, application: Path, files: list[Path], target: str) -> Path:
    """The file from which the command Start learns what to open."""
    about = {
        "name": NAME,
        "version": VERSION,
        "target": target,
        "host": platform.platform(),
        "application": application.name,
        "files": [path.name for path in files],
    }
    path = stage / "package.json"
    path.write_text(json.dumps(about, indent=2) + "\n", "utf-8")
    return path


def summary(failed: dict[str, str]) -> int:
    """The table of all files; with a complete set also checksums and the text for a release."""
    titles = {
        "installers": "INSTALLERS: put the program into the system, updates replace it there",
        "portable": "PORTABLE: open without installation",
    }
    missing = 0
    for folder, title in titles.items():
        report.say(f"\n{title}\nbuild{os.sep}{folder}")
        for file in release.FILES:
            name = file.name.format(VERSION)
            if release.FOLDERS[file.name] != folder:
                continue
            path = place(name)
            if not path.is_file():
                missing += 1
                report.say(f"  {'MISSING':19}{'':11}{name}")
                continue
            made = path.stat().st_mtime
            date = time.strftime("%Y-%m-%d %H:%M", time.localtime(made))
            mark = "new" if name in FRESH else f"old {date[5:]}"
            size = f"{path.stat().st_size / 1_000_000:.1f} MB"
            report.say(f"  {mark:19}{size:>8}   {name}")
    total = len(release.FILES)
    report.say(
        f"\nNew: {len(FRESH)}, old: {total - missing - len(FRESH)}, missing: {missing}"
    )
    if not missing and not failed:
        names = [file.name.format(VERSION) for file in release.FILES]
        lines = [
            f"{release.digest(place(name))}  {place(name).relative_to(DIST).as_posix()}\n"
            for name in names
        ]
        (DIST / release.CHECKSUMS).write_text("".join(lines), "utf-8")
        text = release.notes(ROOT, DIST, f"v{VERSION}")
        (DIST / "DOWNLOADS.md").write_text(text + "\n", "utf-8")
        report.say(f"All {total} files are ready. Checksums: {release.CHECKSUMS}")
    elif missing and sys.platform != "win32":
        report.say("Windows installers are made only on Windows.")
    for name, why in failed.items():
        report.say(f"\nNOT BUILT: {name}\n{why}")
    report.say(f"\nFull log: {report.LOG}")
    return int(bool(failed))
