"""Build, start and check PiStreamTerminal. Local work only; Git stays with the owner."""

from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path

from builder import cross, everything, linux, macos, output, report, windows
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


def build(processor: str = "") -> Path:
    """The files for this system; a Mac also builds for the other processor of Macs."""
    if doctor():
        raise ValueError("Resolve doctor diagnostics before building.")
    target = macos.target(processor) if processor else host_target()
    label = target.split("-", 1)[0]
    other = target != host_target()
    if other:
        run("rustup", "target", "add", target)

    def create(stage: Path) -> tuple[Path, list[Path]]:
        with cargo_environment() as environment:
            if other:
                environment = macos.other_processor(target, environment)
            artifacts, packages = compile_release(
                target, environment, *(cross.CROSS_FEATURE if other else ())
            )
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

    files = output.package(create, target)
    for path in files:
        print("Ready:", path)
    return files[0]


def in_tools(*arguments: str) -> int | None:
    """Start the action again in the Python that has Zig and the packaging tools."""
    if Path(sys.prefix).resolve() == cross.TOOLS.resolve():
        return None
    command = [str(cross.python()), "-B", str(Path(__file__).resolve()), *arguments]
    return subprocess.call(command, cwd=APP)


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
    "build": "every file for this system, into build; on a Mac also: build arm64",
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
    parser.add_argument(
        "systems",
        nargs="*",
        help="for all: windows linux macos; for build on a Mac: arm64 or x86_64",
    )
    args = parser.parse_args()
    if args.action in ("all", "build", "local", "start"):
        report.begin()
    if args.action == "build" and args.systems:
        if sys.platform != "darwin" or len(args.systems) != 1:
            raise ValueError("Only a Mac builds for a chosen processor, one at a time")
        macos.target(args.systems[0])
    if args.action == "all":
        if unknown := set(args.systems) - set(everything.SYSTEMS):
            raise ValueError(f"Unknown system: {', '.join(sorted(unknown))}")
        if (code := in_tools("all", *args.systems)) is not None:
            return code
        return everything.build(args.systems or list(everything.SYSTEMS))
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
        if (code := in_tools(args.action)) is not None:
            return code
        targets = [target for target in cross.TARGETS if target.system == "windows"]
        failed = everything.compile_all(
            targets,
            lambda target, programs, crates: print(
                "Programs:", windows.save_programs(target.label, programs, crates)
            ),
        )
        if failed:
            raise ValueError("; ".join(failed.values()))
        return 0
    if args.action == "windows-package":
        if sys.platform != "win32":
            raise ValueError("The installer is made on Windows")
        for label in windows.ARCHITECTURES:
            output.package(
                lambda stage, label=label: windows.windows_prepared(stage, label), label
            )
        return 0
    if args.action in ("check", "test", "lint", "fmt", "fmt-check"):
        checks: dict[str, list[list[str]]] = {
            "test": [
                [CARGO, "test", "--locked"],
                [sys.executable, "-m", "unittest", "discover", "-s", str(TESTS)],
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
                [
                    str(TOOL_PYTHON),
                    str(Path(__file__).resolve()),
                    args.action,
                    *args.systems,
                ],
                cwd=APP,
            )
        if args.action == "universal":
            if sys.platform != "darwin":
                raise ValueError("The universal application is joined on macOS")
            output.package(
                lambda stage: macos.universal_package(stage, DIST),
                "universal-apple-darwin",
            )
            return 0
        installer = build(*args.systems[:1])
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
