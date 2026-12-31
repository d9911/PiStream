"""Windows installer, archive and single file."""

from __future__ import annotations

import os
import shutil
from pathlib import Path

from . import notice, report
from .common import (
    APP,
    BIN,
    CONFIG,
    DIST,
    LICENSES,
    NAME,
    PACKAGING,
    VERSION,
    public_resources,
    third_party_licenses,
)


# Where the installer agrees to work. The 32-bit program also runs on 64-bit Windows.
ARCHITECTURES = {"x86_64": "x64compatible", "arm64": "arm64", "x86": "x86compatible"}


def inno() -> str | None:
    result = os.environ.get("ISCC") or shutil.which("ISCC") or shutil.which("ISCC.exe")
    if result:
        return result
    for variable in ("ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"):
        for suffix in ("Inno Setup 6/ISCC.exe", "Programs/Inno Setup 6/ISCC.exe"):
            candidate = Path(os.environ.get(variable, "")) / suffix
            if candidate.is_file():
                return str(candidate)
    return None


def imported_libraries(program: Path) -> list[str]:
    """Names of the DLLs that a Windows program asks for when it starts."""
    data = program.read_bytes()

    def number(at: int, size: int = 4) -> int:
        return int.from_bytes(data[at : at + size], "little")

    header = number(0x3C)
    if data[:2] != b"MZ" or data[header : header + 4] != b"PE\0\0":
        raise ValueError(f"{program.name} is not a Windows program")
    options = header + 24
    # The list of directories starts later in a 64-bit program.
    directories = options + (112 if number(options, 2) == 0x20B else 96)
    sections = options + number(header + 20, 2)

    def position(address: int) -> int:
        for index in range(number(header + 6, 2)):
            section = sections + 40 * index
            size, start, stored, offset = (
                number(section + at) for at in (8, 12, 16, 20)
            )
            if start <= address < start + max(size, stored):
                return address - start + offset
        raise ValueError(f"Damaged import table in {program.name}")

    names = []
    # The import table is the second directory; delayed imports are the fourteenth.
    for directory, entry_size, name_at in ((1, 20, 12), (13, 32, 4)):
        address = number(directories + 8 * directory)
        entry = position(address) if address else 0
        while entry and number(entry + name_at):
            start = position(number(entry + name_at))
            names.append(data[start : data.index(b"\0", start)].decode("ascii"))
            entry += entry_size
    return names


def check_libraries(bundle: Path) -> None:
    """The programs must start on a clean Windows: with its own libraries only."""
    system = Path(os.environ.get("SystemRoot", "/")) / "System32"
    for program in bundle.glob("*.exe"):
        for name in imported_libraries(program):
            lower = name.lower()
            foreign = lower.startswith(
                ("vcruntime", "msvcp", "libgcc", "libstdc", "libwinpthread")
            )
            if lower.startswith(("api-ms-win-", "ext-ms-win-")):
                continue
            if foreign or (os.name == "nt" and not (system / name).exists()):
                raise ValueError(
                    f"{program.name} needs {name}, which Windows does not have"
                )


def save_programs(label: str, artifacts: dict[str, Path], packages: set[str]) -> Path:
    """Compiled on Linux. The installer is made later on Windows from this folder."""
    output = DIST / "windows-programs" / label
    shutil.rmtree(output, ignore_errors=True)
    output.mkdir(parents=True)
    for source in artifacts.values():
        shutil.copy2(source, output / source.name)
    third_party_licenses(output / LICENSES, packages)
    return output


def windows_prepared(stage: Path, label: str) -> tuple[Path, list[Path]]:
    source = DIST / "windows-programs" / label
    programs = {name: source / f"{name}.exe" for name in (BIN, *CONFIG["cli_binaries"])}
    if not all(path.is_file() for path in programs.values()):
        raise ValueError(f"No programs in {source}")
    return windows_package(stage, programs, set(), label, source / LICENSES)


def windows_package(
    stage: Path,
    artifacts: dict[str, Path],
    packages: set[str],
    label: str,
    notices: Path | None = None,
) -> tuple[Path, list[Path]]:
    folder = CONFIG["windows_directory"] if label == "x86_64" else f"windows-{label}"
    bundle = stage / folder
    bundle.mkdir()
    for name, source in artifacts.items():
        filename = CONFIG["windows_executable"] if name == BIN else name + ".exe"
        shutil.copy2(source, bundle / filename)
    public_resources(bundle, packages, notices)
    check_libraries(bundle)
    terms = stage / "terms"
    terms.mkdir()
    shutil.copyfile(APP / "assets/terms/version.txt", terms / "version.txt")
    for language in notice.LANGUAGES:
        # Inno Setup reads Unicode text only with a byte order mark.
        (terms / f"{language}.txt").write_text(notice.terms(language), "utf-8-sig")
        for name in ("before", "after"):
            text = notice.part(language, name)
            (terms / f"{language}-{name}.txt").write_text(text, "utf-8-sig")
    archive = Path(
        shutil.make_archive(
            str(stage / f"{NAME}-{VERSION}-windows-{label}"), "zip", stage, bundle.name
        )
    )
    single = stage / f"{NAME}-{VERSION}-windows-{label}.exe"
    shutil.copy2(bundle / CONFIG["windows_executable"], single)
    if os.name != "nt":
        # Inno Setup works only on Windows.
        return bundle, [archive, single]
    compiler = inno()
    if not compiler:
        raise ValueError("Inno Setup 6.3+ is required")
    installer_name = f"{NAME}-{VERSION}-windows-{label}-setup"
    report.quiet(
        compiler,
        f"/DAppName={NAME}",
        f"/DAppVersion={VERSION}",
        f"/DAppId={CONFIG['identifier']}",
        f"/DExeName={CONFIG['windows_executable']}",
        f"/DAppArch={ARCHITECTURES[label]}",
        f"/DTermsDir={terms}",
        f"/DNoticeDir={terms}",
        f"/DPictureDir={PACKAGING / 'windows'}",
        f"/DBundleDir={bundle}",
        f"/DOutputDir={stage}",
        f"/DOutputName={installer_name}",
        f"/DIconFile={APP / CONFIG['windows_icon']}",
        PACKAGING / "installer.iss",
        # The screen belongs to the lines of all systems.
        watch=lambda _why, _done, _all: None,
    )
    return bundle, [stage / (installer_name + ".exe"), archive, single]
