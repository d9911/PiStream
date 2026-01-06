"""What the installers tell a person before and after the installation, in 11 languages."""

from __future__ import annotations

import re

from .common import APP, PACKAGING, VERSION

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
    return (APP / f"assets/terms/{language}.txt").read_text("utf-8")
