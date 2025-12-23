# ⌨️ Commands

Windows: double-click the `.cmd` file. macOS and Linux: use the `.command` file with the same name, for example `sh command/Build.command`.

| | File | What it does |
| --- | --- | --- |
| ▶️ | `Start` | opens the program; the first start builds it |
| 🖥️ | `Console` | the version for the terminal; results go to `build` |
| 🧰 | `Setup` | finds the tools for building and offers to install the missing ones |
| 📦 | `Build` | prepares the computer if needed and builds the files for Windows, Linux and macOS into `build`; a Mac builds its own files |
| ✅ | `Check` | formatting, Clippy and tests |
| ☁️ | `Download` | waits for GitHub and puts the files of all systems into `build` |
| 🏷️ | `Release` | writes a new version and prints the Git commands; runs no Git itself |

The commands ask once before they install anything. On Windows they use `winget`, on Ubuntu `apt`, for Rust the official installer.

`Download` needs [GitHub CLI](https://cli.github.com).

With GNU Make there are also shorter steps: `make -C command help`.
