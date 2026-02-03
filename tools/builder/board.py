"""Several builds at the same time, each with its own line on the screen.

In a window the lines are redrawn in place. A file or GitHub gets a short report twice a minute.
"""

from __future__ import annotations

import shutil
import sys
import threading
import time
from types import TracebackType

from . import report

BAR = 24
REDRAW = 0.4


class Line:
    """One system. The part is an estimate from 0 to 1."""

    def __init__(self, name: str) -> None:
        self.name = name
        self.state = "waiting"
        self.part = 0.0
        self.started = 0.0
        self.time = ""

    def update(self, state: str, part: float) -> None:
        self.started = self.started or time.monotonic()
        # An estimate never goes back.
        self.state, self.part = state, max(self.part, min(part, 1.0))

    def finish(self, state: str) -> None:
        self.time = report.clock(self.started) if self.started else ""
        if state == "done":
            self.part = 1.0
        self.state = state

    def running(self) -> bool:
        return bool(self.started) and not self.time

    def text(self, width: int) -> str:
        filled = round(self.part * BAR)
        bar = "█" * filled + "░" * (BAR - filled)
        spent = self.time or (report.clock(self.started) if self.started else "")
        line = (
            f"  {self.name:16} {bar} {self.part * 100:3.0f} %  {spent:>6}  {self.state}"
        )
        # A wrapped line would spoil the place of all others.
        return line[: max(20, width - 1)]


class Board:
    def __init__(self, names: list[str]) -> None:
        self.lines = {name: Line(name) for name in names}
        self.live = sys.stdout.isatty() and report.accepts_movement()
        self.drawn = 0
        self.stopped = threading.Event()
        self.thread = threading.Thread(target=self.work, daemon=True)

    def __getitem__(self, name: str) -> Line:
        return self.lines[name]

    def add(self, name: str) -> Line:
        line = self.lines[name] = Line(name)
        return line

    def draw(self) -> None:
        width = shutil.get_terminal_size((100, 30)).columns
        texts = [line.text(width) for line in list(self.lines.values())]
        # Up to the first line, then every line is cleared to its end and written again.
        up = f"\x1b[{self.drawn}A" if self.drawn else ""
        report.show(up + "\n".join(text + "\x1b[K" for text in texts))
        self.drawn = len(texts)

    def work(self) -> None:
        while not self.stopped.wait(REDRAW if self.live else report.PULSE):
            if self.live:
                self.draw()
                continue
            for line in list(self.lines.values()):
                if line.running():
                    report.show(line.text(160))

    def __enter__(self) -> Board:
        if self.live:
            self.draw()
        self.thread.start()
        return self

    def __exit__(
        self,
        kind: type[BaseException] | None,
        error: BaseException | None,
        trace: TracebackType | None,
    ) -> None:
        self.stopped.set()
        self.thread.join()
        if self.live:
            self.draw()
        else:
            for line in self.lines.values():
                report.show(line.text(160))
        for line in self.lines.values():
            report.log(line.text(160))
