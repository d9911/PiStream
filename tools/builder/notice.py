"""What the installers tell a person before and after the installation, in 11 languages."""

from __future__ import annotations

import re

from .common import APP, PACKAGING, ROOT, VERSION

FOLDER = PACKAGING / "notice"
LANGUAGES = sorted(path.stem for path in FOLDER.glob("*.txt"))


def part(language: str, name: str) -> str:
    """`before`, `after` or `labels` of packaging/notice/LANGUAGE.txt."""
    text = (FOLDER / f"{language}.txt").read_text("utf-8")
    found = re.search(
        rf"^\[{name}\]\n(.*?)(?=^\[\w+\]\n|\Z)", text, re.MULTILINE | re.DOTALL
    )
    if not found:
        raise ValueError(f"No part [{name}] in {language}.txt")
    return found[1].strip().replace("{version}", VERSION) + "\n"


def terms(language: str) -> str:
    """The terms in the language of a person, and under them the whole license in English."""
    own = (APP / f"assets/terms/{language}.txt").read_text("utf-8")
    return f"{own.rstrip()}\n\n{'—' * 24}\n\n{license_text()}"


def license_text() -> str:
    """The GNU GPL from the file LICENSE. Lines are joined, because a window wraps them itself."""
    text = (ROOT / "LICENSE").read_text("utf-8").split("\n---\n")[0]
    if "TERMS AND CONDITIONS" not in text or "16. Limitation of Liability" not in text:
        raise ValueError("LICENSE does not hold the text of the GNU GPL 3")
    paragraphs = []
    for block in re.split(r"\n\s*\n", text.rstrip()):
        lines = [line.strip() for line in block.strip("\n").splitlines()]
        # Titles and examples stand apart from the edge and keep their lines.
        paragraphs.append(("\n" if block[:1].isspace() else " ").join(lines))
    return "\n\n".join(paragraphs) + "\n"
