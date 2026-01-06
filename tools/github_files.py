"""Put the files that GitHub built for the current commit into build. Needs GitHub CLI.

Only reads: the commit number from Git, the finished files from GitHub.
"""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from builder import output

ROOT = Path(__file__).resolve().parents[1]
BUILD = ROOT / "build"
REPOSITORY = "d9911/PiStream"
WORKFLOW = "release.yml"


def ask(*command: str) -> str:
    result = subprocess.run(
        command, cwd=ROOT, capture_output=True, text=True, check=False
    )
    if result.returncode:
        raise ValueError(result.stderr.strip() or f"{command[0]} failed")
    return result.stdout.strip()


def main() -> None:
    if not shutil.which("gh"):
        raise ValueError(
            "GitHub CLI is missing. Get it from https://cli.github.com and run: gh auth login"
        )
    gh = ("gh", "run")
    where = ("--repo", REPOSITORY)
    commit = ask("git", "rev-parse", "HEAD")
    runs = json.loads(
        ask(
            *(*gh, "list", *where, "--workflow", WORKFLOW, "--commit", commit),
            *("--limit", "1", "--json", "databaseId,url"),
        )
    )
    if not runs:
        raise ValueError(
            f"GitHub has no build of commit {commit[:7]}. Push it and try again in a minute."
        )
    number = str(runs[0]["databaseId"])
    print("Waiting for GitHub:", runs[0]["url"], flush=True)
    finished = subprocess.run(
        [*gh, "watch", number, *where, "--exit-status", "--interval", "30"], check=False
    )
    BUILD.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="github-", dir=BUILD) as directory:
        # One system can fail while the files of the others are ready.
        ask(*gh, "download", number, *where, "--dir", directory)
        # "parts" are unfinished: programs without their installer.
        files = sorted(
            path
            for artifact in Path(directory).iterdir()
            if not artifact.name.startswith("parts-")
            for path in artifact.rglob("*")
            if path.is_file()
        )
        for path in files:
            target = output.place(path.name)
            target.parent.mkdir(exist_ok=True)
            shutil.move(path, target)
            print("Saved:", target.relative_to(ROOT))
    if finished.returncode:
        raise ValueError("Some builds failed. The address above shows the reason.")
    if not files:
        raise ValueError("This run has no files: its version was published before.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
