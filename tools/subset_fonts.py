"""Cut the fonts of app/assets/fonts to the letters that the translations use.

Run it after changing a Chinese, Japanese, Korean or Hindi text; a test names the missing letters.
Needs `pip install fonttools` and downloads the Noto fonts (SIL Open Font License) from GitHub.
"""

from __future__ import annotations

import io
import re
import urllib.request
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

APP = Path(__file__).resolve().parents[1] / "app"
CJK = "https://raw.githubusercontent.com/notofonts/noto-cjk/Sans2.004/Sans/SubsetOTF"
NOTO = "https://raw.githubusercontent.com/notofonts/notofonts.github.io/main/fonts"
FONTS = {
    "zh": ("chinese.otf", f"{CJK}/SC/NotoSansSC-Regular.otf"),
    "ja": ("japanese.otf", f"{CJK}/JP/NotoSansJP-Regular.otf"),
    "ko": ("korean.otf", f"{CJK}/KR/NotoSansKR-Regular.otf"),
    "hi": (
        "hindi.ttf",
        f"{NOTO}/NotoSansDevanagari/hinted/ttf/NotoSansDevanagari-Regular.ttf",
    ),
}


# The font of egui draws the number like the Cyrillic letter "п".
PI = ("pi.ttf", f"{NOTO}/NotoSans/hinted/ttf/NotoSans-Light.ttf")


def letters(code: str) -> set[int]:
    language = APP / "src/desktop/language"
    text = (language / f"{code}.rs").read_text("utf-8")
    text += (APP / f"assets/terms/{code}.txt").read_text("utf-8")
    # The language names itself in the list for everybody.
    text += "".join(
        re.findall(r'=> "([^"]+)"', (language / "mod.rs").read_text("utf-8"))
    )
    # Latin and Cyrillic come from the font of egui.
    return {ord(letter) for letter in text if ord(letter) >= 0x0900}


def cut(name: str, address: str, unicodes: set[int]) -> None:
    with urllib.request.urlopen(address, timeout=120) as response:
        font = TTFont(io.BytesIO(response.read()))
    options = subset.Options(layout_features=["*"], hinting=False, notdef_outline=True)
    cutter = subset.Subsetter(options)
    cutter.populate(unicodes=unicodes & set(font.getBestCmap()))
    cutter.subset(font)
    if name == PI[0]:
        # The first font sets the height of every line: keep the one of Ubuntu Light.
        size = font["head"].unitsPerEm
        font["hhea"].ascent, font["hhea"].descent = (
            round(0.932 * size),
            round(-0.189 * size),
        )
        font["hhea"].lineGap = round(0.028 * size)
        for table, field in (
            ("sTypoAscender", "ascent"),
            ("sTypoDescender", "descent"),
        ):
            setattr(font["OS/2"], table, getattr(font["hhea"], field))
        font["OS/2"].sTypoLineGap = font["hhea"].lineGap
    output = APP / "assets/fonts" / name
    font.save(output)
    print(f"{name}: {output.stat().st_size / 1000:.0f} kB")


def main() -> None:
    cut(*PI, {ord("π")})
    for code, source in FONTS.items():
        cut(*source, letters(code))


if __name__ == "__main__":
    main()
