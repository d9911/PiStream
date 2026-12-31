"""Every file of a release for Windows, Linux and macOS on one computer, several systems at once."""

from __future__ import annotations

import ctypes
import os
import platform
import subprocess
import sys
import time
from collections.abc import Callable
from concurrent.futures import Future, ThreadPoolExecutor, as_completed
from pathlib import Path

from . import cross, linux, output, report, windows
from .board import Board, Line
from .common import NAME, VERSION
from .macos_image import mac_packages

SYSTEMS = ("windows", "linux", "macos")
Programs = dict[str, Path]
# What to do with the finished programs of one system.
Finish = Callable[[cross.Target, Programs, set[str]], None]
MAC = "macos packages"
# One build of a system is comfortable with so many threads and gigabytes of memory.
THREADS, MEMORY = 4, 4


def build(systems: list[str]) -> int:
    """One system that fails does not stop the others."""
    started = time.monotonic()
    report.say(f"{NAME} {VERSION}, files for: {', '.join(systems)}")
    report.say(f"Full log: {report.LOG}")
    # Better now than after a quarter of an hour.
    output.require_closed([output.DIST])
    targets = [target for target in cross.TARGETS if target.system in systems]
    failed = compile_all(targets, pack)
    report.step(f"Finished in {report.clock(started)}")
    return output.summary(failed)


def compile_all(targets: list[cross.Target], finish: Finish) -> dict[str, str]:
    """Compile and finish every system. Returns the reasons of failures."""
    environment, natives = cross.prepare(targets)
    together = min(len(targets), at_once())
    # A little more than there are cores: a build often waits for its longest part.
    jobs = max(2, (os.cpu_count() or 2) * 3 // (2 * together))
    report.step(f"Building {len(targets)} systems, {together} at a time")
    failed: dict[str, str] = {}
    macs: dict[str, tuple[Programs, set[str]]] = {}

    def make(target: cross.Target, line: Line) -> None:
        # Compiling GMP takes longer than everything else, but only the first time.
        first = 0.6 if natives.missing(target) else 0.0
        if first:
            natives.build(
                target, jobs, lambda state, part: line.update(state, part * first)
            )

        def watch(why: str, done: int, all_parts: int) -> None:
            state = f"compiling {done} of {all_parts}"
            if why:
                state = why
            elif done >= all_parts - 3:
                state = "last part, the program itself"
            line.update(state, first + (0.9 - first) * done / all_parts * 0.9)

        line.update("compiling", first)
        programs, crates = cross.compile_for(target, environment, jobs, watch)
        if target.system == "macos":
            # The packages for macOS need the programs for both processors.
            macs[target.label] = (programs, crates)
        else:
            line.update("packing", 0.9)
            finish(target, programs, crates)

    def make_macs(line: Line) -> None:
        line.update("packing", 0.1)
        programs = {label: files for label, (files, _) in macs.items()}
        crates = set[str]().union(*(used for _, used in macs.values()))
        output.package(
            lambda stage: (None, mac_packages(stage, programs, crates)), "macos"
        )

    names = {target: f"{target.system} {target.label}" for target in targets}
    waiting = [target for target in targets if target.system == "macos"]
    with (
        Board([*names.values(), *([MAC] if waiting else [])]) as board,
        ThreadPoolExecutor(together) as pool,
    ):

        def follow(line: Line, work: Callable[[], None]) -> None:
            try:
                work()
            except (OSError, ValueError, subprocess.CalledProcessError) as error:
                failed[line.name] = reason(error)
                line.finish("FAILED")
            else:
                line.finish("done")

        def start(target: cross.Target) -> Future[None]:
            line = board[names[target]]
            return pool.submit(follow, line, lambda: make(target, line))

        jobs_of = {start(target): target for target in targets}
        try:
            for job in as_completed(jobs_of):
                job.result()
                if jobs_of[job] in waiting:
                    waiting.remove(jobs_of[job])
                    if not waiting and macs:
                        line = board[MAC]
                        last = pool.submit(follow, line, lambda: make_macs(line))
            if MAC in board.lines and macs:
                last.result()
            elif MAC in board.lines:
                board[MAC].finish("nothing to pack")
        except BaseException:
            # Ctrl+C: what has not begun does not begin.
            pool.shutdown(wait=False, cancel_futures=True)
            raise
    return failed


def at_once() -> int:
    """How many systems this computer builds at the same time."""
    chosen = os.environ.get("PISTREAM_PARALLEL", "")
    if chosen.isdecimal() and int(chosen) > 0:
        return int(chosen)
    by_threads = (os.cpu_count() or 2) // THREADS
    return max(1, min(by_threads, memory() // MEMORY))


def memory() -> int:
    """Gigabytes in this computer."""
    if sys.platform != "win32":
        return os.sysconf("SC_PHYS_PAGES") * os.sysconf("SC_PAGE_SIZE") // 10**9

    class Status(ctypes.Structure):
        _fields_ = [
            ("length", ctypes.c_ulong),
            ("load", ctypes.c_ulong),
            *((f"value{number}", ctypes.c_ulonglong) for number in range(7)),
        ]

    status = Status()
    status.length = ctypes.sizeof(status)
    if not ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
        return MEMORY
    # The first value is the whole physical memory in bytes.
    return int(status.value0) // 10**9


def pack(target: cross.Target, programs: Programs, crates: set[str]) -> None:
    maker = linux.linux_package if target.system == "linux" else windows.windows_package
    machine = platform.machine().lower()
    machine = {"amd64": "x86_64", "arm64": "aarch64"}.get(machine, machine)
    system = {"win32": "windows", "linux": "linux"}.get(sys.platform)
    # The unpacked program stays in build only for this computer.
    own = system == target.system and target.rust.startswith(machine + "-")

    def create(stage: Path) -> tuple[Path | None, list[Path]]:
        application, files = maker(stage, programs, crates, target.label)
        return application if own else None, files

    output.package(create, target.rust)


def reason(error: Exception) -> str:
    """The lines that say what went wrong, without the long command of the linker."""
    text = getattr(error, "stderr", None) or str(error)
    lines = [line.strip() for line in str(text).splitlines() if line.strip()]
    signs = ("error", "not found", "panicked")
    found = [line for line in lines if any(sign in line.lower() for sign in signs)]
    found = found or lines[-3:]
    return "\n".join(line[:300] for line in found[:3])
