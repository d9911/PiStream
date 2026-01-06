"""Programs for other systems, compiled on this computer. Zig is the C compiler and the linker.

GMP, MPFR and MPC are compiled once for every system and kept in app/target/packaging/cross.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import time
import venv
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from typing import NamedTuple

from . import macos_sdk, report
from .common import CARGO, PACKAGING, WORK, run
from .compile import compile_release


class Target(NamedTuple):
    rust: str
    # The name of the same system in the world of GNU, for GMP.
    gnu: str
    system: str
    # The processor in the names of the files.
    label: str


TARGETS = (
    Target("x86_64-pc-windows-gnu", "x86_64-w64-mingw32", "windows", "x86_64"),
    Target("aarch64-pc-windows-gnullvm", "aarch64-w64-mingw32", "windows", "arm64"),
    Target("i686-pc-windows-gnu", "i686-w64-mingw32", "windows", "x86"),
    Target("x86_64-unknown-linux-gnu", "x86_64-unknown-linux-gnu", "linux", "x86_64"),
    Target(
        "aarch64-unknown-linux-gnu", "aarch64-unknown-linux-gnu", "linux", "aarch64"
    ),
    Target("x86_64-apple-darwin", "x86_64-apple-darwin", "macos", "x86_64"),
    Target("aarch64-apple-darwin", "aarch64-apple-darwin", "macos", "arm64"),
)
# Ubuntu 22.04, Debian 12 and newer systems. The same number is in cross_tool.rs.
GLIBC = "2.35"
CROSS = WORK / "cross"
TOOLS = CROSS / "tools"
PROGRAMS = CROSS / "bin"
NATIVE = CROSS / "native"
LOGS = CROSS / "logs"
TEMPORARY = CROSS / "temporary"
REQUIREMENTS = PACKAGING / "cross.txt"
WINDOWS = os.name == "nt"
EXE = ".exe" if WINDOWS else ""
RUSTC = os.environ.get("RUSTC", "rustc")


# What is compiled at the moment, for the screen.
NOW: dict[str, str] = {}


def python() -> Path:
    """Python with the tools for building. They are downloaded once, 110 MB."""
    program = TOOLS / ("Scripts/python.exe" if WINDOWS else "bin/python")
    ready = TOOLS / "installed.txt"
    wanted = REQUIREMENTS.read_text("utf-8")
    if not (
        program.is_file() and ready.is_file() and ready.read_text("utf-8") == wanted
    ):
        report.step("Downloading Zig and the packaging tools, about 110 MB, only once")
        venv.create(TOOLS, with_pip=True, clear=True)
        run(
            *(
                program,
                "-m",
                "pip",
                "install",
                "--quiet",
                "--disable-pip-version-check",
            ),
            *("--require-hashes", "--only-binary", ":all:", "-r", REQUIREMENTS),
        )
        ready.write_text(wanted, "utf-8")
    return program


def rust(*question: str) -> str:
    return run(RUSTC, *question, capture_output=True, text=True).stdout.strip()


def environment() -> dict[str, str]:
    """Paths of the compilers, the same for GMP and for Cargo."""
    import ziglang

    host = next(
        line.removeprefix("host: ")
        for line in rust("-vV").splitlines()
        if line.startswith("host: ")
    )
    own = Path(rust("--print", "sysroot")) / "lib/rustlib" / host / "bin"
    if not (own / f"llvm-nm{EXE}").is_file():
        report.quiet("rustup", "component", "add", "llvm-tools")
    zig = Path(ziglang.__file__).with_name("zig" + EXE)
    result = dict(
        os.environ,
        CARGO_ZIGBUILD_ZIG_PATH=str(zig),
        PISTREAM_ZIG=str(zig),
        PISTREAM_ZIGBUILD=str(Path(sys.executable).with_name("cargo-zigbuild" + EXE)),
        PISTREAM_NM=str(own / f"llvm-nm{EXE}"),
        PISTREAM_LLD=str(own / f"rust-lld{EXE}"),
        PISTREAM_TEMP=str(TEMPORARY),
        GMP_MPFR_SYS_CACHE=str(NATIVE),
    )
    # A compiler chosen for this computer must not build for another one.
    for name in ("CC", "CFLAGS", "CXX", "CXXFLAGS", "AR", "LD", "LDFLAGS"):
        result.pop(name, None)
    return result


def programs(targets: list[Target]) -> None:
    """Put cross_tool.rs under the names that configure scripts and Cargo ask for."""
    source = Path(__file__).with_name("cross_tool.rs")
    PROGRAMS.mkdir(parents=True, exist_ok=True)
    tool = CROSS / f"cross-tool{EXE}"
    report.quiet(RUSTC, "--edition", "2021", "-O", "-o", tool, source)
    names = [
        f"{target.gnu}-{part}"
        for target in targets
        for part in ("gcc", "ar", "ranlib", "nm")
    ]
    for name in (*names, "macos-ld"):
        shutil.copy2(tool, PROGRAMS / (name + EXE))


def add_rust_targets(targets: list[Target]) -> None:
    if "CARGO_UNSTABLE_BUILD_STD" in os.environ:
        return
    missing = [
        target.rust
        for target in targets
        if not Path(rust("--print", "target-libdir", "--target", target.rust)).is_dir()
    ]
    if missing:
        report.quiet("rustup", "target", "add", *missing, status="downloading")


def source_of_gmp(selected: dict[str, str]) -> tuple[Path, str]:
    """The folder and the version of the crate that carries the sources of GMP."""
    answer = run(
        *(CARGO, "metadata", "--format-version", "1", "--locked"),
        env=selected,
        capture_output=True,
        text=True,
    ).stdout
    crate = next(
        p for p in json.loads(answer)["packages"] if p["name"] == "gmp-mpfr-sys"
    )
    return Path(crate["manifest_path"]).parent, crate["version"]


def native_libraries(targets: list[Target], selected: dict[str, str]) -> dict[str, str]:
    """Compile GMP, MPFR and MPC where they are missing. Returns the reasons of failures."""
    crate, version = source_of_gmp(selected)
    sources = CROSS / f"src-{version}"
    if " " in str(CROSS):
        raise ValueError("GMP cannot be built in a path with spaces. Move the project.")
    # The places where the crate looks for finished libraries.
    places = {
        t: NATIVE / version.rpartition(".")[0] / t.rust / version for t in targets
    }
    missing = [t for t, place in places.items() if not (place / "mpc.h").is_file()]
    if not missing:
        return {}
    if not sources.is_dir():
        # Relative paths: MSYS2 and the crate can be on different drives.
        partial = sources.with_suffix(".part")
        shutil.rmtree(partial, ignore_errors=True)
        for name in ("gmp", "mpfr", "mpc"):
            folder = next(crate.glob(f"{name}-*-c"))
            shutil.copytree(folder, partial / name)
        fix_for_macos(partial / "gmp/mpn/x86_64/aors_n.asm")
        partial.rename(sources)
    LOGS.mkdir(parents=True, exist_ok=True)
    cores = os.cpu_count() or 2
    workers = max(1, min(len(missing), cores // 2))
    report.step(
        f"Compiling GMP, MPFR and MPC for {len(missing)} systems. "
        "This is the longest step, and it is done only once"
    )
    started = time.monotonic()
    failed: dict[str, str] = {}
    ready: list[Target] = []

    def status() -> str:
        return f"{len(ready)} of {len(missing)} ready, now: {', '.join(sorted(NOW.values()))}"

    with report.Pulse(status), ThreadPoolExecutor(workers) as pool:
        jobs = {
            pool.submit(
                native_library,
                t,
                places[t],
                sources,
                selected,
                max(1, cores // workers),
            ): t
            for t in missing
        }
        for job in as_completed(jobs):
            target = jobs[job]
            error = job.exception()
            NOW.pop(target.rust, None)
            if error is None:
                ready.append(target)
                report.say(
                    f"   {report.clock(started):>6}  ready: {target.system} {target.label}"
                )
            elif isinstance(error, (OSError, subprocess.CalledProcessError)):
                failed[target.rust] = f"GMP was not built, see {log_of(target)}"
                report.say(f"   {report.clock(started):>6}  FAILED: {target.rust}")
            else:
                raise error
    return failed


def log_of(target: Target) -> Path:
    return LOGS / f"gmp-{target.rust}.log"


def fix_for_macos(file: Path) -> None:
    """Linkers of macOS do not accept the one-byte jump from one function of GMP into another."""
    text = file.read_text("utf-8")
    jump = "\tjrcxz\tL(lt4)\n"
    before, after = text.split(jump, 1)
    end = "\tjmp\tL(mid)\n"
    # The short jump stays inside its own function and is continued by a long one.
    inside, rest = after.split(end, 1)
    text = before + "\tjrcxz\tL(far)\n" + inside + end + "L(far):\tjmp\tL(lt4)\n" + rest
    file.write_text(text, "utf-8", newline="\n")


def native_library(
    target: Target, place: Path, sources: Path, selected: dict[str, str], jobs: int
) -> None:
    work = CROSS / f"gmp-{target.rust}"
    shutil.rmtree(work, ignore_errors=True)
    environment = dict(selected, PATH=str(PROGRAMS) + os.pathsep + selected["PATH"])
    # Windows moves programs in memory by itself, and the assembler of GMP has no other way there.
    position = (
        "--without-pic"
        if target.system == "windows" and target.label != "x86_64"
        else "--with-pic"
    )
    common = ["--disable-shared", position, "--host", target.gnu]
    if WINDOWS:
        environment["MSYSTEM"] = "MINGW64"
        # Never the same as the host, so nothing foreign is started to look what it does.
        common += ["--build", "x86_64-pc-msys"]
    steps = {
        "gmp": ["--enable-fat"],
        # Paths of Windows in the lists of dependencies would confuse make.
        "mpfr": [
            "--disable-dependency-tracking",
            "--enable-thread-safe",
            "--disable-decimal-float",
            "--disable-float128",
            "--with-gmp-build=../gmp",
        ],
        "mpc": [
            "--disable-dependency-tracking",
            *("--with-mpfr-include=../ready", "--with-mpfr-lib=../ready"),
            *("--with-gmp-include=../ready", "--with-gmp-lib=../ready"),
        ],
    }
    # The last file is copied last: its presence means that the set is complete.
    ready = {
        "libgmp.a": work / "gmp/.libs/libgmp.a",
        "gmp.h": work / "gmp/gmp.h",
        "libmpfr.a": work / "mpfr/src/.libs/libmpfr.a",
        "mpfr.h": sources / "mpfr/src/mpfr.h",
        "libmpc.a": work / "mpc/src/.libs/libmpc.a",
        "mpc.h": sources / "mpc/src/mpc.h",
    }
    with log_of(target).open("wb") as log:
        for name, options in steps.items():
            if name == "mpc":
                # Both the folder of MPC and the src inside it have to find these as "../ready".
                for parent in (work, work / "mpc"):
                    (parent / "ready").mkdir(parents=True)
                    for file in list(ready)[:4]:
                        shutil.copyfile(ready[file], parent / "ready" / file)
            NOW[target.rust] = f"{name.upper()} for {target.system} {target.label}"
            folder = work / name
            folder.mkdir(parents=True, exist_ok=True)
            configure = " ".join(
                [f"../../{sources.name}/{name}/configure", *common, *options]
            )
            for command in (["sh", "-c", configure], ["make", f"-j{jobs}"]):
                log.write(f"\n$ {' '.join(command)}\n".encode())
                log.flush()
                run(
                    *command,
                    cwd=folder,
                    env=environment,
                    stdin=subprocess.DEVNULL,
                    stdout=log,
                    stderr=subprocess.STDOUT,
                )
    place.mkdir(parents=True, exist_ok=True)
    for name, source in ready.items():
        shutil.copyfile(source, place / name)
    shutil.rmtree(work, ignore_errors=True)


def compile_for(
    target: Target, selected: dict[str, str]
) -> tuple[dict[str, Path], set[str]]:
    """Cargo build for one system. Returns the programs and the names of the packages."""
    selected = dict(selected)
    if target.system != "macos":
        suffix = f".{GLIBC}" if target.system == "linux" else ""
        builder = [selected["PISTREAM_ZIGBUILD"], "zigbuild"]
        return compile_release(
            target.rust + suffix, selected, *CROSS_FEATURE, builder=builder
        )
    zig = Path(selected["PISTREAM_ZIG"]).parent
    name = target.rust.replace("-", "_")
    linker = f"CARGO_TARGET_{name.upper()}"
    selected.update(
        {
            "SDKROOT": str(macos_sdk.write(CROSS / "MacOSX.sdk", zig)),
            "MACOSX_DEPLOYMENT_TARGET": "11.0",
            f"CC_{name}": str(PROGRAMS / f"{target.gnu}-gcc{EXE}"),
            f"AR_{name}": str(PROGRAMS / f"{target.gnu}-ar{EXE}"),
            f"{linker}_LINKER": str(PROGRAMS / f"macos-ld{EXE}"),
            # Apple silicon starts only signed programs. The packager signs them again.
            f"{linker}_RUSTFLAGS": "-Clinker-flavor=ld64.lld "
            "-Clink-arg=-adhoc_codesign -Clink-arg=--error-limit=0",
        }
    )
    return compile_release(target.rust, selected, *CROSS_FEATURE)


CROSS_FEATURE = ("--features", "cross")


def prepare(targets: list[Target]) -> tuple[dict[str, str], dict[str, str]]:
    """Everything that the programs need. Returns the environment and the failures of GMP."""
    TEMPORARY.mkdir(parents=True, exist_ok=True)
    add_rust_targets(targets)
    report.quiet(CARGO, "fetch", "--locked", status="downloading")
    selected = environment()
    programs(targets)
    return selected, native_libraries(targets, selected)
