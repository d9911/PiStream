# 📜 Changelog

Each part is also the text of its release on GitHub, so describe a version here before publishing it.

## 0.3.1 — 2026-12-30

### ✨ New

- 📦 19 files instead of a few installers: Windows (installer, single EXE, ZIP), macOS (Apple silicon, Intel and both in one), Linux on x64 and ARM64 (AppImage, DEB, RPM, Arch package, TAR.GZ).
- 🔄 On Linux the updates button offers the same kind of package that you installed and shows the command for it: `apt`, `dnf`, `pacman`, AppImage or an archive.
- 🏗️ GitHub builds every file, installs the main ones on a clean system, computes 1,000 digits with them and publishes the release by itself.

### 🧹 Changed

- 🗂️ The Rust project moved to `app`, all commands to `command`, build scripts to `tools`. Finished files appear in `build` instead of `dist`.
- 🪟 The build on Windows takes the GNU version of Rust by itself. GMP could not be built with the usual MSVC version.
- 📚 New README in English, Russian and Spanish.

## 0.3.0 — 2026-12-23

- 📦 Installers for macOS, Windows and Ubuntu.
- 🔄 The program finds a new version on GitHub, downloads it and compares the checksum.
- 📜 Terms of use before the first computation.
- ▶️ Files that build and open the program with a double click.

## 0.2.0 — 2026-10-22

- 🪟 The program got a window: four algorithms, light and dark themes, history, copying and saving.
- 🍎 A macOS application, and on 26 October packages for Windows and Ubuntu.

## 0.1.0 — 2025-09-09

- 🖥️ Console version: four algorithms, saving to a file and the Ultra Scale mode. On 10 September its core became hexagonal.
