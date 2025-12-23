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

import release
from builder import cross, linux, macos, windows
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
from builder.macos_image import mac_packages

TESTS = ROOT / "tools/tests"
HINTS = {
    "win32": "open command\\Setup.cmd",
    "darwin": "sh command/Setup.command",
    "linux": "sh command/Setup.command",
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
                [str(TOOL_PYTHON), "-c", "import dmgbuild"],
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
    stage: Path, application: Path | None, installers: list[Path], target: str
) -> None:
    if not application:
        replace(stage, installers)
        return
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
    replace(stage, [application, *installers, manifest])


def replace(stage: Path, outputs: list[Path]) -> None:
    """Move finished files to build. After an error the previous ones are put back."""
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


def package(
    create: Callable[[Path], tuple[Path | None, list[Path]]], target: str
) -> Path:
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


def build_all(systems: list[str]) -> int:
    """Every file of a release that this computer can make. One system does not stop another."""
    if Path(sys.prefix).resolve() != cross.TOOLS.resolve():
        # Continue in the Python that has Zig and the packaging tools.
        command = [
            str(cross.python()),
            "-B",
            str(Path(__file__).resolve()),
            "all",
            *systems,
        ]
        return subprocess.call(command, cwd=APP)
    targets = [target for target in cross.TARGETS if target.system in systems]
    environment, failed = cross.prepare(targets)
    for system in systems:
        artifacts, packages = {}, set()
        for target in targets:
            if target.system != system or target.rust in failed:
                continue
            print(f"\nCompiling for {system}, {target.label}...", flush=True)
            try:
                programs, used = cross.compile_for(target, environment)
                artifacts[target.label] = programs
                packages |= used
                if system != "macos":
                    maker = (
                        linux.linux_package
                        if system == "linux"
                        else windows.windows_package
                    )
                    pack(maker, programs, used, target)
            except (OSError, ValueError, subprocess.CalledProcessError) as error:
                failed[target.rust] = reason(error)
                print(f"FAILED: {target.rust}: {failed[target.rust]}", flush=True)
        if system == "macos" and artifacts:
            try:
                pack_for_macos(artifacts, packages)
            except (OSError, ValueError) as error:
                failed["macOS packages"] = reason(error)
    return summary(failed)


def pack(
    maker: Callable[..., tuple[Path, list[Path]]],
    programs: dict[str, Path],
    packages: set[str],
    target: cross.Target,
) -> None:
    def create(stage: Path) -> tuple[Path | None, list[Path]]:
        application, installers = maker(stage, programs, packages, target.label)
        # The unpacked program stays in build only for this computer.
        machine = {"amd64": "x86_64", "arm64": "aarch64"}.get(
            platform.machine().lower(), platform.machine().lower()
        )
        own = {"win32": "windows", "linux": "linux"}.get(sys.platform) == target.system
        same = target.rust.partition("-")[0] == machine
        return application if own and same else None, installers

    package(create, target.rust)


def pack_for_macos(artifacts: dict[str, dict[str, Path]], packages: set[str]) -> None:
    def create(stage: Path) -> tuple[Path | None, list[Path]]:
        return None, mac_packages(stage, artifacts, packages)

    package(create, "macos")


def reason(error: Exception) -> str:
    """The first lines that say what went wrong, without the long command of the linker."""
    output = getattr(error, "stderr", None) or str(error)
    lines = [line.strip() for line in str(output).splitlines()]
    found = [line for line in lines if "error" in line.lower()] or lines[-3:]
    return "\n".join(line[:300] for line in found[:3])


def summary(failed: dict[str, str]) -> int:
    """The table of all files; with a complete set also checksums and the text for a release."""
    print("\nFiles in build:")
    names = [file.name.format(VERSION) for file in release.FILES]
    missing = [name for name in names if not (DIST / name).is_file()]
    for name in names:
        path = DIST / name
        size = (
            f"{path.stat().st_size / 1_000_000:6.1f} MB"
            if path.is_file()
            else "  missing"
        )
        print(f"  {size}  {name}")
    if not missing and not failed:
        lines = [f"{release.digest(DIST / name)}  {name}\n" for name in names]
        (DIST / release.CHECKSUMS).write_text("".join(lines), "utf-8")
        text = release.notes(ROOT, DIST, f"v{VERSION}")
        (DIST / "DOWNLOADS.md").write_text(text + "\n", "utf-8")
        print(f"All {len(names)} files are ready. Checksums: {release.CHECKSUMS}")
    elif missing and sys.platform != "win32":
        print("The installers for Windows are made only on Windows.")
    for name, why in failed.items():
        print(f"\nNOT BUILT: {name}\n{why}", file=sys.stderr)
    return int(bool(failed))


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
    "all": "every file for Windows, Linux and macOS; or: all windows linux macos",
    "local": "build and open the installer",
    "run": "open the finished program without building",
    "start": "build and open the finished program",
    "universal": "macOS: join the archives of both processors from build",
    "windows-programs": "Linux: compile the programs for every Windows",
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
    parser.add_argument("systems", nargs="*", help="only for all: windows linux macos")
    args = parser.parse_args()
    if args.action == "all":
        known = ["windows", "linux", "macos"]
        if unknown := set(args.systems) - set(known):
            raise ValueError(f"Unknown system: {', '.join(sorted(unknown))}")
        return build_all(args.systems or known)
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
        if Path(sys.prefix).resolve() != cross.TOOLS.resolve():
            command = [
                str(cross.python()),
                "-B",
                str(Path(__file__).resolve()),
                args.action,
            ]
            return subprocess.call(command, cwd=APP)
        targets = [target for target in cross.TARGETS if target.system == "windows"]
        environment, failed = cross.prepare(targets)
        if failed:
            raise ValueError("; ".join(failed.values()))
        for target in targets:
            print(
                "Programs:",
                windows.save_programs(
                    target.label, *cross.compile_for(target, environment)
                ),
            )
        return 0
    if args.action == "windows-package":
        if sys.platform != "win32":
            raise ValueError("The installer is made on Windows")
        for label in windows.ARCHITECTURES:
            package(
                lambda stage, label=label: windows.windows_prepared(stage, label), label
            )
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
                setup()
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
        # The output of Cargo is already on the screen.
        if error.stderr and "cargo" not in str(error.cmd):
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
