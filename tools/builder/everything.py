"""Every file of a release for Windows, Linux and macOS on one computer."""

from __future__ import annotations

import platform
import subprocess
import sys
import time
from pathlib import Path

from . import cross, linux, output, report, windows
from .common import NAME, VERSION
from .macos_image import mac_packages

SYSTEMS = ("windows", "linux", "macos")
Programs = dict[str, Path]


def build(systems: list[str]) -> int:
    """One system that fails does not stop the others."""
    started = time.monotonic()
    report.say(f"{NAME} {VERSION}, files for: {', '.join(systems)}")
    report.say(f"Full log: {report.LOG}")
    # Better now than after a quarter of an hour.
    output.require_closed([output.DIST])
    targets = [target for target in cross.TARGETS if target.system in systems]
    environment, failed = cross.prepare(targets)
    macs: dict[str, Programs] = {}
    crates: set[str] = set()
    for number, target in enumerate(targets, 1):
        if target.rust in failed:
            continue
        report.step(f"[{number}/{len(targets)}] {target.system} {target.label}")
        begun = time.monotonic()
        try:
            programs, used = cross.compile_for(target, environment)
            if target.system == "macos":
                # The packages for macOS need the programs for both processors.
                macs[target.label] = programs
                crates |= used
            else:
                show(pack(target, programs, used))
            report.say(f"   done in {report.clock(begun)}")
        except (OSError, ValueError, subprocess.CalledProcessError) as error:
            failed[target.rust] = reason(error)
            report.say(f"   FAILED: {failed[target.rust]}")
    if macs:
        report.step("macOS packages")
        try:
            show(
                output.package(
                    lambda stage: (None, mac_packages(stage, macs, crates)), "macos"
                )
            )
        except (OSError, ValueError) as error:
            failed["macOS packages"] = reason(error)
    report.step(f"Finished in {report.clock(started)}")
    return output.summary(failed)


def pack(target: cross.Target, programs: Programs, crates: set[str]) -> list[Path]:
    maker = linux.linux_package if target.system == "linux" else windows.windows_package
    machine = platform.machine().lower()
    machine = {"amd64": "x86_64", "arm64": "aarch64"}.get(machine, machine)
    system = {"win32": "windows", "linux": "linux"}.get(sys.platform)
    # The unpacked program stays in build only for this computer.
    own = system == target.system and target.rust.startswith(machine + "-")

    def create(stage: Path) -> tuple[Path | None, list[Path]]:
        application, files = maker(stage, programs, crates, target.label)
        return application if own else None, files

    return output.package(create, target.rust)


def show(files: list[Path]) -> None:
    for path in files:
        report.say(f"   new  {path.name}")


def reason(error: Exception) -> str:
    """The lines that say what went wrong, without the long command of the linker."""
    text = getattr(error, "stderr", None) or str(error)
    lines = [line.strip() for line in str(text).splitlines() if line.strip()]
    signs = ("error", "not found", "panicked")
    found = [line for line in lines if any(sign in line.lower() for sign in signs)]
    found = found or lines[-3:]
    return "\n".join(line[:300] for line in found[:3])
