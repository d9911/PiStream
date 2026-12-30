"""Build, start and check PiStreamTerminal. Local work only; Git stays with the owner."""

from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path
from typing import Any

from builder import linux, macos, windows
from builder.common import (
    APP,
    BIN,
    CARGO,
    CONFIG,
    DIST,
    NAME,
    PACKAGING,
    ROOT,
    TOOL_PYTHON,
    TOOLS,
    VERSION,
    WORK,
    host_target,
    run,
)
from builder.compile import cargo_environment, compile_release

TESTS = ROOT / "tools/tests"
HINTS = {
    "win32": """
  winget install Rustlang.Rustup Python.Python.3.13 JRSoftware.InnoSetup MSYS2.MSYS2
  C:\\msys64\\usr\\bin\\pacman -S --needed diffutils m4 make mingw-w64-x86_64-gcc
Then open command\\Setup.cmd again.""",
    "darwin": "xcode-select --install, Rust from https://rustup.rs, then command/Setup.command",
    "linux": "sudo sh tools/linux-packages.sh, Rust from https://rustup.rs",
}


def doctor() -> int:
    print(f"{NAME} {VERSION} | {platform.system()} / {platform.machine()}", flush=True)
    missing = [name for name in (CARGO, "rustc", "rustup") if not shutil.which(name)]
    if not missing:
        print(run("rustc", "--version", capture_output=True, text=True).stdout.strip())
        print("Target:", host_target())
    if sys.platform == "darwin":
        missing.extend(
            name
            for name in (
                "codesign",
                "hdiutil",
                "otool",
                "install_name_tool",
                "ditto",
                "cc",
                *CONFIG.get("extra_build_tools", []),
            )
            if not shutil.which(name)
        )
        if not TOOL_PYTHON.exists():
            missing.append("project DMG tools: run setup")
        else:
            result = subprocess.run(
                [str(TOOL_PYTHON), "-c", "import dmgbuild; from PIL import Image"],
                cwd=APP,
                capture_output=True,
                check=False,
            )
            if result.returncode:
                missing.append("DMG Python dependencies: run setup")
    elif sys.platform == "win32":
        if not windows.inno():
            missing.append("Inno Setup 6.3+ (ISCC.exe)")
        required = (
            ("gcc", "make", "m4", "diff", "windres")
            if "gnu" in CONFIG["windows_target"]
            else ("cl.exe", "rc.exe")
        )
        missing.extend(name for name in required if not shutil.which(name))
    elif sys.platform.startswith("linux"):
        missing.extend(
            name
            for name in (
                *CONFIG["linux_build_tools"],
                *CONFIG.get("extra_build_tools", []),
            )
            if not shutil.which(name)
        )
        for package in CONFIG.get("linux_pkgconfig", ["xkbcommon"]):
            if (
                shutil.which("pkg-config")
                and subprocess.run(
                    ["pkg-config", "--exists", package], check=False
                ).returncode
            ):
                missing.append(f"pkg-config dependency: {package}")
    else:
        missing.append("native macOS, Windows or Ubuntu host")
    for item in missing:
        print("MISSING:", item)
    if missing:
        print("How to install:", HINTS.get(sys.platform, HINTS["linux"]))
    print(
        "Read-only diagnostics. No system packages, services, permissions or credentials changed."
    )
    return int(bool(missing))


def setup() -> None:
    if sys.platform == "darwin":
        if WORK.is_symlink():
            raise ValueError("app/target/packaging must not be a symlink")
        WORK.mkdir(parents=True, exist_ok=True)
        if not TOOL_PYTHON.exists():
            run(sys.executable, "-m", "venv", TOOLS)
        run(
            TOOL_PYTHON,
            "-m",
            "pip",
            "install",
            "-r",
            PACKAGING / "macos/requirements.txt",
        )
    if sys.platform == "win32":
        toolchain = os.environ.get(
            "RUSTUP_TOOLCHAIN", "stable-" + CONFIG["windows_target"]
        )
        run(
            "rustup",
            "toolchain",
            "install",
            toolchain,
            "--profile",
            "minimal",
            "--no-self-update",
        )
    else:
        run("rustup", "target", "add", host_target())
    run("rustup", "component", "add", "rustfmt", "clippy")
    print("The parts of the project are ready. Checking the tools of the system:")


def require_closed() -> None:
    if sys.platform == "darwin":
        processes = run(
            "/bin/ps", "-axo", "comm=", capture_output=True, text=True
        ).stdout.splitlines()
        if any(line.strip().startswith(str(DIST) + "/") for line in processes):
            raise ValueError(
                f"Close the generated {NAME} application before rebuilding. No process was stopped."
            )
    elif sys.platform == "win32":
        run(
            "powershell.exe",
            "-NoProfile",
            "-Command",
            f"if (Get-Process -Name {','.join(repr(name) for name in [BIN, *CONFIG.get('cli_binaries', [])])} -ErrorAction SilentlyContinue) {{ Write-Error 'Close {NAME} before rebuilding'; exit 1 }}",
        )
    else:
        for entry in Path("/proc").glob("[0-9]*/exe"):
            try:
                if entry.resolve().is_relative_to(DIST):
                    raise ValueError(
                        f"Close {NAME} before rebuilding. No process was stopped."
                    )
            except (OSError, RuntimeError):
                continue


def promote(
    stage: Path, application: Path, installers: list[Path], target: str
) -> None:
    manifest = stage / "package.json"
    manifest.write_text(
        json.dumps(
            {
                "name": NAME,
                "version": VERSION,
                "target": target,
                "host": platform.platform(),
                "application": application.name,
                "installers": [path.name for path in installers],
            },
            indent=2,
        )
        + "\n"
    )
    outputs = [application, *installers, manifest]
    # Validate every destination before replacing even the first output.
    for source in outputs:
        if (DIST / source.name).is_symlink():
            raise ValueError(
                "Refusing to replace an output symlink; previous packages preserved"
            )
    require_closed()
    backup = stage / "previous-release"
    backup.mkdir()
    saved: list[tuple[Path, Path]] = []
    moved: list[Path] = []
    try:
        for source in outputs:
            destination = DIST / source.name
            if destination.exists():
                previous = backup / source.name
                destination.rename(previous)
                saved.append((previous, destination))
            source.rename(destination)
            moved.append(destination)
    except BaseException:
        for destination in reversed(moved):
            destination.rename(stage / ("incomplete-" + destination.name))
        for previous, destination in reversed(saved):
            previous.rename(destination)
        raise


def package(create: Callable[[Path], tuple[Path, list[Path]]], target: str) -> Path:
    """Build in a temporary folder and replace the finished files only when all of them are ready."""
    if WORK.is_symlink() or DIST.is_symlink():
        raise ValueError("The build folders must be ordinary project directories")
    require_closed()
    WORK.mkdir(parents=True, exist_ok=True)
    DIST.mkdir(exist_ok=True)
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
        with tempfile.TemporaryDirectory(prefix="package-", dir=WORK) as directory:
            stage = Path(directory)
            application, installers = create(stage)
            if not installers or not all(path.is_file() for path in installers):
                raise ValueError("Installer missing; previous output preserved")
            promote(stage, application, installers, target)
    for installer in installers:
        print("Package:", DIST / installer.name)
    return DIST / installers[0].name


def build() -> Path:
    if doctor():
        raise ValueError("Resolve doctor diagnostics before building.")
    target = host_target()
    label = target.split("-", 1)[0]

    def create(stage: Path) -> tuple[Path, list[Path]]:
        with cargo_environment() as environment:
            artifacts, packages = compile_release(target, environment)
        packager = (
            macos.mac_package
            if sys.platform == "darwin"
            else (
                windows.windows_package
                if sys.platform == "win32"
                else linux.linux_package
            )
        )
        return packager(stage, artifacts, packages, label)

    return package(create, target)


def open_path(path: Path) -> None:
    if sys.platform == "darwin":
        run("open", path)
    elif sys.platform == "win32":
        os.startfile(str(path))
    else:
        run("xdg-open", path)


def run_release() -> None:
    manifest = json.loads((DIST / "package.json").read_text())
    path = DIST / manifest["application"]
    if sys.platform == "darwin":
        open_path(path)
    else:
        executable = path / (CONFIG["windows_executable"] if os.name == "nt" else BIN)
        if not executable.is_file():
            raise ValueError("Release missing; run build first")
        subprocess.Popen(
            [str(executable)], cwd=executable.parent, start_new_session=True
        )


ACTIONS = {
    "help": "this list",
    "doctor": "show which tools are missing, changes nothing",
    "setup": "add the Rust parts and, on macOS, the DMG tools",
    "dev": "open the window from the sources",
    "cli": "console version from the sources, results go to build",
    "build": "every file for this system, into build",
    "local": "build and open the installer",
    "run": "open the finished program without building",
    "start": "build and open the finished program",
    "universal": "macOS: join the archives of both processors from build",
    "windows-programs": "Linux: compile the Windows programs with MinGW",
    "windows-package": "Windows: installer and archive from those programs",
    "check": "formatting, Clippy and tests",
    "test": "tests only",
    "lint": "Clippy only",
    "fmt": "format the code",
    "fmt-check": "check the formatting only",
}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", nargs="?", default="help", choices=ACTIONS)
    args = parser.parse_args()
    if args.action == "help":
        print(f"{NAME} {VERSION}\n")
        for action, meaning in ACTIONS.items():
            print(f"  {action:17} {meaning}")
        print("\nFinished files:", DIST)
        return 0
    if args.action == "setup":
        if shutil.which("rustup"):
            setup()
        return doctor()
    if args.action == "doctor":
        return doctor()
    if args.action == "windows-programs":
        print("Programs:", windows.windows_programs(CONFIG["windows_target"]))
        return 0
    if args.action == "windows-package":
        if sys.platform != "win32":
            raise ValueError("The installer is made on Windows")
        package(windows.windows_prepared, CONFIG["windows_target"])
        return 0
    if args.action in ("check", "test", "lint", "fmt", "fmt-check"):
        checks = {
            "test": [
                [CARGO, "test", "--locked"],
                [sys.executable, "-m", "unittest", "discover", "-s", TESTS],
            ],
            "lint": [
                [
                    CARGO,
                    "clippy",
                    "--locked",
                    "--all-targets",
                    "--all-features",
                    "--",
                    "-D",
                    "warnings",
                ]
            ],
            "fmt": [[CARGO, "fmt", "--all"]],
            "fmt-check": [[CARGO, "fmt", "--all", "--", "--check"]],
        }
        commands = (
            checks["fmt-check"] + checks["lint"] + checks["test"]
            if args.action == "check"
            else checks[args.action]
        )
        with cargo_environment() as environment:
            for command in commands:
                run(*command, env=environment)
        return 0
    if args.action in ("dev", "cli"):
        binary = (
            BIN
            if args.action == "dev"
            else next(iter(CONFIG.get("cli_binaries", [])), None)
        )
        if not binary:
            raise ValueError("This application has no separate CLI")
        with cargo_environment() as environment:
            manifest = str(APP / "Cargo.toml")
            command = [CARGO, "run", "--locked", "--manifest-path", manifest]
            # The console version saves its results into the current folder.
            DIST.mkdir(exist_ok=True)
            return subprocess.call(
                [*command, "--bin", binary], cwd=DIST, env=environment
            )
    if args.action in ("build", "local", "start", "universal"):
        if sys.platform == "darwin" and Path(sys.prefix) != TOOLS:
            if not TOOL_PYTHON.is_file():
                raise ValueError("Run setup first to prepare project-only DMG tools")
            return subprocess.call(
                [str(TOOL_PYTHON), str(Path(__file__).resolve()), args.action], cwd=APP
            )
        if args.action == "universal":
            if sys.platform != "darwin":
                raise ValueError("The universal application is joined on macOS")
            package(
                lambda stage: macos.universal_package(stage, DIST),
                "universal-apple-darwin",
            )
            return 0
        installer = build()
        if args.action == "local":
            open_path(installer)
        elif args.action == "start":
            run_release()
        return 0
    run_release()
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except subprocess.CalledProcessError as error:
        if error.stderr:
            print(error.stderr, file=sys.stderr)
        if error.stdout:
            for line in error.stdout.splitlines():
                try:
                    message = json.loads(line)
                    if message.get("reason") == "compiler-message":
                        print(message["message"].get("rendered", ""), file=sys.stderr)
                except ValueError:
                    print(line, file=sys.stderr)
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
    except (OSError, ValueError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
