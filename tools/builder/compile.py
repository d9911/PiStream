"""Cargo build of the application, including GMP in folders with spaces."""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path
from typing import Any

from .common import APP, BIN, CARGO, CONFIG, WORK, host_target, run


@contextmanager
def cargo_environment() -> Iterator[dict[str, str]]:
    """Give GMP a space-free spelling of the same selected Cargo output directory."""
    environment = dict(os.environ)
    metadata = json.loads(
        run(
            CARGO,
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--locked",
            env=environment,
            capture_output=True,
            text=True,
        ).stdout
    )
    target = Path(metadata["target_directory"])
    if " " not in str(target):
        yield environment
        return
    target.mkdir(parents=True, exist_ok=True)
    if os.name == "nt":
        import ctypes

        windows_ctypes: Any = ctypes
        kernel = windows_ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.QueryDosDeviceW.argtypes = [
            ctypes.c_wchar_p,
            ctypes.c_wchar_p,
            ctypes.c_uint,
        ]
        kernel.QueryDosDeviceW.restype = ctypes.c_uint

        def device(letter: str) -> str | None:
            buffer = ctypes.create_unicode_buffer(32768)
            return (
                buffer.value
                if kernel.QueryDosDeviceW(letter, buffer, len(buffer))
                else None
            )

        letter = next(
            (
                chr(code) + ":"
                for code in range(ord("Z"), ord("D") - 1, -1)
                if device(chr(code) + ":") is None
            ),
            None,
        )
        if letter is None:
            raise ValueError(
                "GMP path contains spaces and no unused temporary SUBST drive is available."
            )
        run("subst.exe", letter, target)
        owned = device(letter)
        environment["CARGO_TARGET_DIR"] = letter + "\\"
        flag = "--cfg=pistream_build_drive_" + letter[0].lower()
        # A different drive letter must not reuse cached native link-search paths.
        if "CARGO_ENCODED_RUSTFLAGS" in environment:
            environment["CARGO_ENCODED_RUSTFLAGS"] += "\x1f" + flag
        else:
            environment["RUSTFLAGS"] = (
                environment.get("RUSTFLAGS", "") + " " + flag
            ).strip()
        print(
            f"GMP build alias: {letter} -> {target}; original storage retained",
            flush=True,
        )
        try:
            yield environment
        finally:
            if device(letter) == owned:
                run("subst.exe", letter, "/D")
        return
    # Autoconf/libtool resolve symlinks, so aliases cannot hide a spaced pwd.
    # Seed the crate's supported native-library cache from a real space-free dir;
    # the application build still uses the exact Cargo target directory selected above.
    environment.setdefault("GMP_MPFR_SYS_CACHE", str(WORK / "native-cache"))
    if environment["GMP_MPFR_SYS_CACHE"] in ("", "_"):
        raise ValueError("Paths with spaces require an enabled GMP_MPFR_SYS_CACHE")
    graph = json.loads(
        run(
            CARGO,
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--filter-platform",
            host_target(),
            env=environment,
            capture_output=True,
            text=True,
        ).stdout
    )
    package = next(item for item in graph["packages"] if item["name"] == "gmp-mpfr-sys")
    features = next(
        item["features"]
        for item in graph["resolve"]["nodes"]
        if item["id"] == package["id"]
    )
    with tempfile.TemporaryDirectory(prefix="pistream-gmp-", dir="/tmp") as directory:
        native = Path(directory)
        shutil.copytree(Path(package["manifest_path"]).parent, native / "gmp")
        (native / "src").mkdir()
        (native / "src/lib.rs").write_text("")
        (native / "Cargo.toml").write_text(
            '[package]\nname="pistream-native-cache"\nversion="0.0.0"\nedition="2021"\n'
            '[dependencies]\ngmp-mpfr-sys={path="gmp",default-features=false,features='
            + json.dumps(features)
            + "}\n"
        )
        # Pin the cache build's transitive Rust dependencies to the project lockfile.
        shutil.copyfile(APP / "Cargo.lock", native / "Cargo.lock")
        native_environment = dict(environment, CARGO_TARGET_DIR=str(native / "target"))
        print(
            "Preparing locked GMP/MPFR cache; application target retained:",
            target,
            flush=True,
        )
        run(
            CARGO,
            "build",
            "--offline",
            "--manifest-path",
            native / "Cargo.toml",
            "--target",
            host_target(),
            env=native_environment,
        )
        yield environment


def run_and_show(command: list[str], environment: dict[str, str]) -> str:
    """Show the progress of Cargo at once and return its report about the finished files."""
    shown = []
    with tempfile.TemporaryFile("w+", encoding="utf-8") as report:
        with subprocess.Popen(
            [str(part) for part in command],
            cwd=APP,
            env=environment,
            stdout=report,
            stderr=subprocess.PIPE,
            encoding="utf-8",
            errors="replace",
        ) as process:
            for line in process.stderr or ():
                print(line, file=sys.stderr, end="", flush=True)
                shown.append(line)
        if process.returncode:
            text = "".join(shown[-200:])
            raise subprocess.CalledProcessError(
                process.returncode, command[:2], stderr=text
            )
        report.seek(0)
        return report.read()


def compile_release(
    target: str,
    selected_environment: dict[str, str],
    *options: str,
    builder: list[str] | None = None,
) -> tuple[dict[str, Path], set[str]]:
    environment = dict(selected_environment)
    if sys.platform == "darwin":
        environment.setdefault("MACOSX_DEPLOYMENT_TARGET", "11.0")
    args = [
        *(builder or [CARGO, "build"]),
        "--release",
        "--locked",
        "--target",
        target,
        "--message-format=json-render-diagnostics",
        *options,
    ]
    binaries = [BIN, *CONFIG.get("cli_binaries", [])]
    for binary in binaries:
        args.extend(["--bin", binary])
    report = run_and_show(args, environment)
    artifacts: dict[str, Path] = {}
    packages: set[str] = set()
    for line in report.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if message.get("reason") == "compiler-message":
            print(
                message.get("message", {}).get("rendered", ""), file=sys.stderr, end=""
            )
        if message.get("reason") == "compiler-artifact":
            packages.add(message["package_id"])
            if message.get("executable") and message["target"]["name"] in binaries:
                artifacts[message["target"]["name"]] = Path(message["executable"])
    if set(artifacts) != set(binaries):
        raise ValueError(
            "Cargo did not report all requested executables. Previous packages were preserved."
        )
    return artifacts, packages
