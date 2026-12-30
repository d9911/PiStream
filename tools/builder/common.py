"""Paths, settings and small helpers shared by the packagers."""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
APP = ROOT / "app"
PACKAGING = ROOT / "tools/packaging"
CONFIG = json.loads((PACKAGING / "app.json").read_text("utf-8"))
PACKAGE = tomllib.loads((APP / "Cargo.toml").read_text("utf-8"))["package"]
NAME, BIN, VERSION = CONFIG["name"], CONFIG["binary"], PACKAGE["version"]
# Finished files go to build, everything temporary stays next to the Cargo output.
DIST, WORK = ROOT / "build", APP / "target/packaging"
TOOLS = WORK / "tools"
TOOL_PYTHON = TOOLS / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
LICENSES = "third-party-licenses"
CARGO = os.environ.get("CARGO", "cargo")


def run(*args: str | Path, **options: Any) -> subprocess.CompletedProcess[Any]:
    options.setdefault("cwd", APP)
    return subprocess.run([str(a) for a in args], check=True, **options)


def host_target() -> str:
    output = run("rustc", "-vV", capture_output=True, text=True).stdout
    host = next(
        line.removeprefix("host: ")
        for line in output.splitlines()
        if line.startswith("host: ")
    )
    if sys.platform == "win32":
        return str(CONFIG["windows_target"])
    if (sys.platform == "darwin" and "apple-darwin" not in host) or (
        sys.platform.startswith("linux") and "linux-gnu" not in host
    ):
        raise ValueError("Use a native Rust toolchain for the current OS.")
    return str(host)


def public_resources(
    destination: Path, packages: set[str], notices: Path | None = None
) -> None:
    """Terms and licenses that travel with every package."""
    destination.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "LICENSE", destination / "LICENSE")
    shutil.copytree(APP / "assets/terms", destination / "terms")
    shutil.copy2(APP / "assets/fonts/OFL.txt", destination / "FONTS-LICENSE.txt")
    output = destination / LICENSES
    if notices:
        shutil.copytree(notices, output)
    else:
        third_party_licenses(output, packages)


def third_party_licenses(notices: Path, packages: set[str]) -> None:
    notices.mkdir()
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    for package in sorted(packages):
        match = re.search(r"#([^#@]+)@([^@]+)$", package)
        if not match or not package.startswith("registry+"):
            continue
        crate = "-".join(match.groups())
        for folder in (cargo_home / "registry/src").glob(f"*/{crate}"):
            for source in folder.rglob("*"):
                if source.is_file() and any(
                    source.name.upper().startswith(word)
                    for word in ("LICENSE", "COPYING", "NOTICE")
                ):
                    # One level: disk images and Windows do not like deep folders.
                    name = "-".join(source.relative_to(folder).parts)
                    output = notices / crate / name
                    output.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(source, output)
    (notices / "cargo-packages.json").write_text(
        json.dumps(sorted(packages), indent=2) + "\n"
    )
