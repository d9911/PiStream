"""macOS application, disk image and archive."""

from __future__ import annotations

import os
import plistlib
import shutil
from pathlib import Path
from typing import Any

from . import macos_pkg
from .common import (
    APP,
    BIN,
    CONFIG,
    LICENSES,
    NAME,
    PACKAGING,
    VERSION,
    WORK,
    public_resources,
    run,
)


# {the processor in the names of the files: the name of the system for Rust and GMP}
TARGETS = {"arm64": "aarch64-apple-darwin", "x86_64": "x86_64-apple-darwin"}


def target(processor: str) -> str:
    if processor not in TARGETS:
        raise ValueError(f"Unknown processor of a Mac: {processor}")
    return TARGETS[processor]


def other_processor(target: str, environment: dict[str, str]) -> dict[str, str]:
    """GMP looks for a compiler with the name of the system it is built for."""
    processor = next(name for name, system in TARGETS.items() if system == target)
    programs = WORK / "other-processor"
    programs.mkdir(parents=True, exist_ok=True)
    compiler = programs / f"{target}-gcc"
    compiler.write_text(f'#!/bin/sh\nexec clang -arch {processor} "$@"\n', "utf-8")
    compiler.chmod(0o755)
    path = str(programs) + os.pathsep + environment["PATH"]
    return dict(environment, PATH=path)


def mac_libraries(app: Path, binaries: list[Path]) -> None:
    frameworks = app / "Contents/Frameworks"
    frameworks.mkdir()
    pending = list(binaries)
    seen: set[Path] = set()
    while pending:
        binary = pending.pop()
        if binary in seen:
            continue
        seen.add(binary)
        dependencies = run(
            "otool", "-L", binary, capture_output=True, text=True
        ).stdout.splitlines()
        for line in dependencies:
            # A universal file has one heading for each processor.
            if not line.startswith("\t"):
                continue
            dependency = line.strip().split(" (", 1)[0]
            if dependency.startswith(
                (
                    "/System/Library/",
                    "/usr/lib/",
                    "@rpath/",
                    "@loader_path/",
                    "@executable_path/",
                )
            ):
                if (
                    dependency.startswith("@")
                    and not (frameworks / Path(dependency).name).exists()
                ):
                    raise ValueError(
                        f"Unresolved application library: {dependency}; use a self-contained release toolchain."
                    )
                continue
            source = Path(dependency)
            if not source.is_file():
                raise ValueError(f"Missing linked library: {source}")
            output = frameworks / source.name
            if not output.exists():
                shutil.copyfile(source, output)
                output.chmod(0o755)
                run("install_name_tool", "-id", "@rpath/" + source.name, output)
                pending.append(output)
            run(
                "install_name_tool",
                "-change",
                dependency,
                "@rpath/" + source.name,
                binary,
            )
    for binary in binaries:
        if any(frameworks.iterdir()):
            run(
                "install_name_tool",
                "-add_rpath",
                "@executable_path/../Frameworks",
                binary,
            )


def mac_package(
    stage: Path,
    artifacts: dict[str, Path],
    packages: set[str],
    label: str,
    notices: Path | None = None,
) -> tuple[Path, list[Path]]:
    from dmgbuild import build_dmg

    label = "arm64" if label == "aarch64" else label
    app = stage / f"{NAME}.app"
    executables = app / "Contents/MacOS"
    resources = app / "Contents/Resources"
    executables.mkdir(parents=True)
    for name, source in artifacts.items():
        shutil.copy2(source, executables / name)
    public_resources(resources, packages, notices)
    plist = plistlib.loads((PACKAGING / "macos/Info.plist").read_bytes())
    # The version comes from Cargo.toml.
    plist.update(CFBundleShortVersionString=VERSION, CFBundleVersion=VERSION)
    (app / "Contents/Info.plist").write_bytes(plistlib.dumps(plist))
    shutil.copyfile(APP / CONFIG["mac_icon"], resources / plist["CFBundleIconFile"])
    mac_libraries(app, [executables / name for name in artifacts])
    identity = os.environ.get(CONFIG["signing_variable"], "-")
    run("codesign", "--force", "--deep", "--sign", identity, app)
    run("codesign", "--verify", "--deep", "--strict", app)
    dmg = stage / f"{NAME}-{VERSION}-macos-{label}.dmg"

    def verify_copy(mount_point: str, _options: Any) -> None:
        run("codesign", "--verify", "--deep", "--strict", Path(mount_point) / app.name)

    build_dmg(
        str(dmg),
        NAME,
        settings={
            "files": [str(app)],
            "symlinks": {"Applications": "/Applications"},
            "icon": str(APP / CONFIG["mac_icon"]),
            "background": str(PACKAGING / "macos/window.png"),
            "window_rect": ((180, 180), (760, 480)),
            "icon_locations": {app.name: (208, 268), "Applications": (552, 268)},
            "icon_size": 100,
            "text_size": 14,
            "default_view": "icon-view",
            "format": "UDZO",
            "show_toolbar": False,
            "show_status_bar": False,
            "show_sidebar": False,
            "include_icon_view_settings": True,
            "create_hook": verify_copy,
        },
    )
    run("hdiutil", "verify", dmg)
    archive = stage / f"{NAME}-{VERSION}-macos-{label}.zip"
    run("ditto", "-c", "-k", "--norsrc", "--keepParent", app, archive)
    return app, [installer(stage, app, label), dmg, archive]


def installer(stage: Path, app: Path, label: str) -> Path:
    """The same installer as in macos_pkg.py, made by the tools of Apple."""
    root, pages, parts = (
        stage / name for name in ("pkg-root", "pkg-pages", "pkg-parts")
    )
    parts.mkdir()
    run("ditto", app, root / app.name)
    macos_pkg.write_resources(pages)
    components = parts / "components.plist"
    rules = {"RootRelativeBundlePath": app.name, "BundleIsRelocatable": False}
    components.write_bytes(plistlib.dumps([rules]))
    run(
        *("pkgbuild", "--root", root, "--component-plist", components),
        *("--identifier", CONFIG["identifier"], "--version", VERSION),
        *("--install-location", "/Applications", parts / f"{NAME}.pkg"),
    )
    size = sum(path.stat().st_size for path in app.rglob("*") if path.is_file())
    page = stage / "distribution.xml"
    text = macos_pkg.distribution(macos_pkg.HOSTS[label], size // 1024)
    page.write_text(text, "utf-8")
    output = stage / f"{NAME}-{VERSION}-macos-{label}.pkg"
    run(
        *("productbuild", "--distribution", page, "--resources", pages),
        *("--package-path", parts, output),
    )
    return output


def universal_package(stage: Path, folder: Path) -> tuple[Path, list[Path]]:
    """One application for both processors, from the finished archives of each of them."""
    apps = []
    for label in ("arm64", "x86_64"):
        archive = folder / "portable" / f"{NAME}-{VERSION}-macos-{label}.zip"
        if not archive.is_file():
            raise ValueError(f"Build both processors first, missing: {archive.name}")
        run("ditto", "-x", "-k", archive, stage / label)
        apps.append(stage / label / f"{NAME}.app/Contents")
        if any((apps[-1] / "Frameworks").glob("*")):
            raise ValueError("Bundled libraries cannot be joined for two processors")
    artifacts = {}
    for name in (BIN, *CONFIG["cli_binaries"]):
        artifacts[name] = stage / name
        run(
            "lipo",
            "-create",
            *(app / "MacOS" / name for app in apps),
            "-output",
            stage / name,
        )
        run("lipo", stage / name, "-verify_arch", "arm64", "x86_64")
    notices = apps[0] / "Resources" / LICENSES
    return mac_package(stage, artifacts, set(), "universal", notices)
