import re
import unittest
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[2]


class DocsTest(unittest.TestCase):
    def test_local_links_and_pictures_exist(self) -> None:
        pages = [
            ROOT / "README.md",
            *ROOT.glob("command/*.md"),
            *ROOT.glob("docs/*.md"),
        ]
        for page in pages:
            text = re.sub(r"```.*?```", "", page.read_text("utf-8"), flags=re.S)
            links = re.findall(r"\]\(([^)\s]+)\)", text)
            links += re.findall(r'(?:src|href)="([^"]+)"', text)
            for link in links:
                if re.match(r"[a-z][a-z0-9+.-]*:|#", link, re.I):
                    continue
                target = page.parent / unquote(link.split("#")[0])
                self.assertTrue(target.exists(), f"{page.name}: {link}")

    def test_every_command_works_on_all_systems(self) -> None:
        commands = ROOT / "command"
        windows = {path.stem for path in commands.glob("*.cmd")}
        self.assertEqual(windows, {path.stem for path in commands.glob("*.command")})
        text = (commands / "README.md").read_text("utf-8")
        for name in windows:
            self.assertIn(f"`{name}`", text)


if __name__ == "__main__":
    unittest.main()
