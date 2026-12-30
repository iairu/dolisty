#!/usr/bin/env python3
"""Make the fonts in Native/web/fonts: what the web app fetches when neither
Dolisty nor the browser can draw a script (Native/src/web/fonts.rs).

They are parts of the Noto fonts (SIL Open Font License), here from Debian's
fonts-noto-cjk and fonts-noto-core. The Chinese, Japanese and Korean ones hold
the characters of the national standards in everyday use, to stay small.

    pip install fonttools
    python3 Scripts/web_fonts.py
"""

import pathlib
import subprocess
import sys

OUT = pathlib.Path(__file__).resolve().parent.parent / "Native/web/fonts"
NOTO = pathlib.Path("/usr/share/fonts/truetype/noto")
CJK = pathlib.Path("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc")


def rows(codec, first, last, low=range(0xA1, 0xFF)):
    """The characters of a two-byte character set, from row to row."""
    out = set()
    for a in range(first, last + 1):
        for b in low:
            try:
                out.update(map(ord, bytes([a, b]).decode(codec)))
            except UnicodeDecodeError:
                pass
    return out


# Punctuation, kana and full-width forms.
COMMON = set(range(0x3000, 0x3100)) | set(range(0xFF01, 0xFFEF))
BIG5_LOW = [*range(0x40, 0x7F), *range(0xA1, 0xFF)]
CJK_FONTS = {
    # name: (face in the collection, characters)
    "ja": (0, rows("euc_jp", 0xA1, 0xF4)),
    "ko": (1, rows("euc_kr", 0xB0, 0xC8) | set(range(0x3131, 0x3164))),
    "zh-CN": (2, rows("gb2312", 0xA1, 0xF7)),
    "zh-TW": (3, rows("big5", 0xA4, 0xC6, BIG5_LOW)),
}
OTHERS = ["Devanagari", "Bengali", "Tamil", "Thai"]


def subset(source, out, *more):
    subprocess.run(
        [
            sys.executable,
            "-m",
            "fontTools.subset",
            str(source),
            f"--output-file={OUT / out}",
            "--no-hinting",
            "--name-IDs=0,1,2,13,14",
            "--drop-tables+=vhea,vmtx,VORG,DSIG,GDEF" if "ttc" in str(source) else "--drop-tables+=DSIG",
            *more,
        ],
        check=True,
    )


OUT.mkdir(exist_ok=True)
for name, (face, chars) in CJK_FONTS.items():
    # Latin letters come from Dolisty's own fonts.
    wanted = {c for c in chars | COMMON if c >= 0x1100}
    listed = OUT / "chars.txt"
    listed.write_text("".join(map(chr, sorted(wanted))), encoding="utf-8")
    subset(CJK, f"{name}.otf", f"--font-number={face}", f"--text-file={listed}", "--layout-features=")
    listed.unlink()
for script in OTHERS:
    subset(NOTO / f"NotoSans{script}-Regular.ttf", f"{script.lower()}.ttf", "--unicodes=*", "--layout-features=*")
for f in sorted(OUT.iterdir()):
    print(f"{f.stat().st_size:>9} {f.name}")
