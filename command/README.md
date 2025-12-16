# ⌨️ Commands

Windows: double-click the `.cmd` file. macOS and Linux: use the `.command` file with the same name, for example `sh command/Build.command`.

| | File | What it does |
| --- | --- | --- |
| ▶️ | `Start` | opens the program; the first start builds it |
| 🖥️ | `Console` | the version for the terminal; results go to `build` |
| 🧰 | `Setup` | adds the Rust parts and lists the tools that are missing |
| 📦 | `Build` | builds every file for this system into `build` |
| ✅ | `Check` | formatting, Clippy and tests |
| ☁️ | `Download` | waits for GitHub and puts the files of all systems into `build` |
| 🏷️ | `Release` | writes a new version and prints the Git commands; runs no Git itself |

`Download` needs [GitHub CLI](https://cli.github.com).

With GNU Make there are also shorter steps: `make -C command help`.
