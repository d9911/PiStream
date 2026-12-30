# 📜 Changelog

Each part is also the text of its release on GitHub, so describe a version here before publishing it.

## 0.3.2 — 2026-12-30

### ✨ New

- 📦 The first release with files for Windows, macOS and Linux: 30 of them. New are Windows on ARM64 (Snapdragon) and the old 32-bit Windows 10.
- 🧭 Real installers for every system: `setup.exe` for Windows, `.pkg` for macOS, `setup.run`, DEB, RPM and a package for Arch on Linux. The wizards say what will be installed, show the terms and the first steps in your language; on Windows and with `setup.run` you choose the folder.
- 🏗️ `command\Build.cmd` builds the files for every system on one Windows computer, without GitHub.
- 🔄 Updates from the program. An installed copy on Windows updates itself and opens again, an AppImage replaces its own file and opens again, macOS shows the disk image, Linux packages show the command to run.
- 🔔 The program can look for updates by itself: at every start, once a day or once a week. This is off until you turn it on, and until then the program makes no requests. When a new version is out, a button with its number appears at the top.
- 🌍 The window speaks 11 languages: English, Spanish, Portuguese, German, French, Korean, Japanese, Chinese, Hindi, Ukrainian and Russian. It starts in the language of your system, and in English if there is no translation. Choose another one at the top of the window, also on the very first screen. The console version is still in Russian.
- 📚 The README and the terms are in the same 11 languages.
- ⚙️ A settings page behind the gear, with sections: appearance and language, updates, about the project. A dot on the gear means that a new version is out. The program remembers your choice.
- 🧰 The build commands find the tools on your computer and offer to install the missing ones. On Windows they also find Python from `uv`.

### 🧹 Changed

- 🥧 The letter π looks like π. The old font drew it like the Cyrillic “п”.
- 📜 The terms mention the automatic check, so the program asks you to accept them once more. A silent installation on Windows no longer counts as consent.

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
