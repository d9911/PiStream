# PiStreamTerminal

<img src="assets/icons/pistream-512.png" alt="PiStreamTerminal" width="112">

[English](README.md) · [Русский](docs/README.ru.md) · [Español](docs/README.es.md)

[![Check](https://github.com/d9911/PiStream/actions/workflows/check.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/check.yml)
[![Windows](https://github.com/d9911/PiStream/actions/workflows/windows.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/windows.yml)
![version: 0.3.0](https://img.shields.io/badge/version-0.3.0-E00B41)
[![License: GPL v3](https://img.shields.io/badge/license-GPL_v3-A42E2B?logo=gplv3&logoColor=white)](LICENSE)
![Last commit](https://img.shields.io/github/last-commit/d9911/PiStream?color=FF385C)

![macOS: 11+](https://img.shields.io/badge/macOS-11%2B-000000?logo=apple&logoColor=white)
![Windows: x64](https://img.shields.io/badge/Windows-x64-0078D4)
![Linux: X11 | Wayland](https://img.shields.io/badge/Linux-X11_%7C_Wayland-FCC624?logo=linux&logoColor=black)

![Rust: 1.94+](https://img.shields.io/badge/Rust-1.94%2B-B7410E?logo=rust&logoColor=white)
![GUI: egui | eframe 0.35](https://img.shields.io/badge/GUI-egui_%7C_eframe_0.35-E00B41)
![OpenGL: glow](https://img.shields.io/badge/OpenGL-glow-5586A4?logo=opengl&logoColor=white)
![GMP | MPFR: rug 1.30](https://img.shields.io/badge/GMP_%7C_MPFR-rug_1.30-A42E2B?logo=gnu&logoColor=white)
![Tokio: 1.54](https://img.shields.io/badge/Tokio-1.54-2B5B84?logo=tokio&logoColor=white)
![architecture: hexagonal](https://img.shields.io/badge/architecture-hexagonal-3C6E71)

![π: 3.14159265358979…](https://img.shields.io/badge/%CF%80-3.14159265358979%E2%80%A6-FF385C)
![digits: 1 to 1,000,000](https://img.shields.io/badge/digits-1_to_1%2C000%2C000-E00B41)
![algorithms: 4](https://img.shields.io/badge/algorithms-4-FF385C)
![Chudnovsky: binary splitting](https://img.shields.io/badge/Chudnovsky-binary_splitting-8E2DE2?logo=latex&logoColor=white)
![Gauss–Legendre: AGM](https://img.shields.io/badge/Gauss%E2%80%93Legendre-AGM-5F2EEA?logo=latex&logoColor=white)
![Machin: 1706](https://img.shields.io/badge/Machin-1706-B8860B?logo=latex&logoColor=white)

![precision: arbitrary](https://img.shields.io/badge/precision-arbitrary-0B7A75)
![checked against: MPFR](https://img.shields.io/badge/checked_against-MPFR-0B7A75)
![Clippy: deny warnings](https://img.shields.io/badge/Clippy-deny_warnings-B7410E?logo=rust&logoColor=white)
![themes: light | dark](https://img.shields.io/badge/themes-light_%7C_dark-444B5A)
![works: offline](https://img.shields.io/badge/works-offline-2E8B57)
![telemetry: none](https://img.shields.io/badge/telemetry-none-2E8B57)

**How many digits of π do you need?** Pick any number from one to a million: PiStreamTerminal computes it in its own window, on your computer, without the internet.

![100,000 digits in the light theme, then a million digits with another algorithm in the dark theme, then the history](docs/demo.gif)

## Install

Take the installer for your system from the [latest release](https://github.com/d9911/PiStream/releases/latest):

| System | File |
| --- | --- |
| macOS 11+, Apple silicon | `PiStreamTerminal-…-macos-arm64.dmg` |
| macOS 11+, Intel | `PiStreamTerminal-…-macos-x86_64.dmg` |
| Windows x64 | `PiStreamTerminal-…-windows-x86_64-setup.exe` |
| Ubuntu 22.04 and later | `pistreamterminal_…_amd64.deb` or `…_arm64.deb` |
| Other Linux | `PiStreamTerminal-…-linux-….tar.gz` |

Before the first computation the program asks you to accept the [terms and disclaimer](packaging/terms/en.txt); on Windows the installer asks this.

The installers have no paid signature, so the system warns about an unknown developer. On macOS allow the program in **System Settings → Privacy & Security → Open Anyway**. `SHA256SUMS` in the release lets you check the file.

**Updating:** press **Проверить обновления** (Check for updates) in the program. It finds the new version on GitHub, downloads the installer, checks its SHA-256, and opens it; on Linux it shows the command to run. Without this press the program does not go online.

## Run from the source code

Get the project, then open the file for your system. It opens the program; if there is no ready build, it makes one first.

| System | File | How to open |
| --- | --- | --- |
| macOS | [`PiStream-macOS.command`](PiStream-macOS.command) | double-click |
| Windows | [`PiStream-Windows.bat`](PiStream-Windows.bat) | double-click |
| Linux | [`PiStream-Linux.sh`](PiStream-Linux.sh) | `./PiStream-Linux.sh` in a terminal, or **Run as a Program** in the file manager |

The first start compiles GMP and the program and takes several minutes. Later starts are quick.

Before the first start you need [Rust](https://rustup.rs) 1.94 or later and C tools:

- **macOS:** `xcode-select --install`
- **Windows:** [MSYS2](https://www.msys2.org), then in its MINGW64 window `pacman -S --needed diffutils m4 make mingw-w64-x86_64-gcc`
- **Ubuntu:** `sudo apt-get install build-essential m4 diffutils`; if a library is still missing, the full list is in [INSTALLERS.md](docs/INSTALLERS.md)

If something is missing, the file says what to install. It installs no system programs itself; on Windows it only adds the Rust target `x86_64-pc-windows-gnu`.

If macOS blocks a file from a downloaded ZIP, allow it in **System Settings → Privacy & Security**, or get the project with `git clone`.

Prefer the console? Add `--cli`: `./PiStream-Linux.sh --cli`, `./PiStream-macOS.command --cli`, or `PiStream-Windows.bat --cli`.

## Features

- Computes from 1 to 1,000,000 digits after the decimal point and rounds the last one.
- Offers four algorithms, so you can compare them on the same number.
- Keeps the window responsive: the computation runs in its own thread and stops with a button or Esc.
- Copies the whole number or saves it as `.txt`. The window itself shows the first 2,000 digits.
- Remembers the last 12 results until you close the program.
- Has a light and a dark theme. The interface is in Russian.
- Starts a computation with Cmd+Enter or Ctrl+Enter.

## Screenshots

| Light theme | Dark theme |
| --- | --- |
| ![Light theme](docs/screenshots/light.png) | ![Dark theme](docs/screenshots/dark.png) |

| Four algorithms | A million digits on the way |
| --- | --- |
| ![Four algorithms](docs/screenshots/algorithms.png) | ![A million digits on the way](docs/screenshots/running.png) |

| A million digits, done | History of the session |
| --- | --- |
| ![A million digits, done](docs/screenshots/million.png) | ![History of the session](docs/screenshots/history.png) |

| Terms before the first start | A new version is out |
| --- | --- |
| ![Terms before the first start](docs/screenshots/terms.png) | ![A new version is out](docs/screenshots/update.png) |

## The mathematics

**Chudnovsky** adds about 14 digits with every term. *Binary splitting* computes the same sum as a tree of whole numbers; the direct version adds the terms one by one.

$$\frac{1}{\pi}=12\sum_{k=0}^{\infty}\frac{(-1)^k\,(6k)!\,(13591409+545140134k)}{(3k)!\,(k!)^3\,640320^{3k+3/2}}$$

**Gauss–Legendre (AGM)** starts from $a_0=1,\ b_0=\tfrac{1}{\sqrt2},\ t_0=\tfrac14,\ p_0=1$ and roughly doubles the number of correct digits at each step. The console version calls it “Borwein”.

$$\pi\approx\frac{(a_n+b_n)^2}{4t_n}$$

**Machin's formula** of 1706 needs only two arctangents.

$$\frac{\pi}{4}=4\arctan\frac{1}{5}-\arctan\frac{1}{239}$$

## Speed

| Algorithm | 1,000 | 10,000 | 100,000 | 1,000,000 |
| --- | ---: | ---: | ---: | ---: |
| Chudnovsky, binary splitting | 0.0001 s | 0.0009 s | 0.022 s | 0.69 s |
| Gauss–Legendre, AGM | 0.0001 s | 0.0020 s | 0.076 s | 1.40 s |
| Machin | 0.0026 s | 0.74 s | 92.9 s | — |
| Chudnovsky, direct | 0.0003 s | 0.070 s | — | — |

Median of three runs on 23 December 2026: a cloud machine with two cores of an Intel Xeon 2.10 GHz, Linux, Rust 1.97, release build. A dash means it was not measured. Your computer will show different times.

## Development

| Command | What it does |
| --- | --- |
| `make dev` | build and open the window |
| `make cli` | console version |
| `make check` | formatting, strict Clippy, and tests |
| `make build` | installer for the current system |
| `cargo bench` | benchmarks |

On Windows use `./package.ps1 dev`, `cli`, `check`, or `build`. Installers, requirements, and what was tested: [INSTALLERS.md](docs/INSTALLERS.md) (in Russian). The console version also has Ultra Scale, a mode that writes the digits to a file as it goes.

The tests compare all four algorithms with the π constant of the MPFR library at 1, 5, 10, 50, 100, and 1,000 digits.

### Publishing a version

`make release VERSION=0.4.0` writes the version into every file and prints the Git commands. After the tag `v0.4.0` is pushed, GitHub builds the installers for all systems, tests them, and publishes the release; the programs people already have then see the update. To rehearse without publishing, run the **Release** workflow by hand on the Actions tab.

## Structure

```text
PiStream-macOS.command   start on macOS
PiStream-Windows.bat     start on Windows
PiStream-Linux.sh        start on Linux
src/
  calculation.rs         the four algorithms, can be cancelled
  desktop/               window, themes, history
  bin/pistream-cli.rs    console version
  domain/ ports/ adapters/   hexagonal core of the console version
tests/ benches/          integration tests and benchmarks
scripts/                 launcher, packaging, helper scripts
packaging/ assets/       installer settings and icons
resources/               notes about architecture and tests
docs/                    translations, screenshots, installers, archive
```

## Author and license

Denis Gutsuliak · [d9911.org](https://d9911.org/) · 2025–2026

License: [GNU GPL v3](LICENSE). GMP and MPFR come through the crate [gmp-mpfr-sys](https://crates.io/crates/gmp-mpfr-sys) under their own licenses; installers include the license texts of the libraries.
