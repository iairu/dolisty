#!/usr/bin/env python3
"""Turn a plain-text license into the RTF the MSI wizard's license page shows.

Usage: license-rtf.py LICENSE License.rtf
"""
import sys


def escape(text: str) -> str:
    out = []
    for ch in text:
        if ch in "\\{}":
            out.append("\\" + ch)
        elif ord(ch) < 128:
            out.append(ch)
        else:
            # RTF takes UTF-16 code units as signed 16-bit decimals.
            units = ch.encode("utf-16-le")
            for i in range(0, len(units), 2):
                unit = int.from_bytes(units[i:i + 2], "little", signed=True)
                out.append("\\u%d?" % unit)
    return "".join(out)


def main() -> None:
    src, dst = sys.argv[1], sys.argv[2]
    with open(src, encoding="utf-8") as f:
        text = f.read().strip()
    # A blank line separates paragraphs; single newlines are just wrapping.
    paragraphs = [" ".join(p.split()) for p in text.split("\n\n")]
    body = "\\par\\par\n".join(escape(p) for p in paragraphs)
    rtf = (
        "{\\rtf1\\ansi\\ansicpg1252\\deff0"
        "{\\fonttbl{\\f0\\fswiss\\fcharset0 Tahoma;}}\n"
        "\\viewkind4\\uc1\\pard\\f0\\fs16 " + body + "\\par\n}\n"
    )
    with open(dst, "w", encoding="ascii", newline="\r\n") as f:
        f.write(rtf)


if __name__ == "__main__":
    main()
