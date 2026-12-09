#!/usr/bin/env python3
"""Keep the translation catalogs in i18n/ in step with the code.

    python3 Scripts/i18n.py            # rewrite i18n/en.json from the code, report coverage
    python3 Scripts/i18n.py --missing sk   # print the English texts Slovak lacks, as JSON
    python3 Scripts/i18n.py --prune    # also drop texts the code no longer uses

The code marks text with t("..."), tf!("...", ...), tn!("one", "other", n)
and mark("..."): see Native/src/i18n.rs. i18n/en.json lists every text
(plural texts as [one, other]); the other files map that English text to
the translation.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = [ROOT / "Native" / "src", ROOT / "Mobile" / "core" / "src"]
# The phone apps' own screens: their English text, by resource name.
MOBILE = ROOT / "Mobile" / "strings" / "en.json"
# The Apple apps also use the shared texts directly: T("English text").
APPLE = ROOT / "Apple"
# And the Android app: T("English text") in Kotlin.
ANDROID = ROOT / "Mobile" / "android" / "app" / "src" / "main"
SWIFT = re.compile(r'(?<![A-Za-z0-9_])T\(\s*' + r'"((?:[^"\\]|\\.)*)"', re.S)
OUT = ROOT / "i18n"

STR = r'"((?:[^"\\]|\\.)*)"'
SINGLE = re.compile(r'(?<![A-Za-z0-9_])(?:t|mark|tr|t_dyn)\(\s*' + STR, re.S)
FORMAT = re.compile(r'(?<![A-Za-z0-9_])tf!\(\s*' + STR, re.S)
PLURAL = re.compile(r'(?<![A-Za-z0-9_])tn!\(\s*' + STR + r'\s*,\s*' + STR, re.S)
SWIFT_PLURAL = re.compile(r'(?<![A-Za-z0-9_])TN\(\s*' + STR + r'\s*,\s*' + STR, re.S)


def unescape(s):
    return json.loads('"' + s.replace("\n", "\\n") + '"')


def collect():
    single, plural = {}, {}
    for base in SOURCES:
        for path in sorted(base.rglob("*.rs")):
            if path.name == "i18n.rs":
                continue
            text = path.read_text(encoding="utf-8")
            # Leave out comments.
            text = "\n".join(l for l in text.split("\n") if not l.lstrip().startswith("//"))
            # Continuation lines in Rust strings: "a \<newline>   b" is "a b".
            text = re.sub(r'\\\n\s*', '', text)
            for m in SINGLE.finditer(text):
                single[unescape(m.group(1))] = None
            for m in FORMAT.finditer(text):
                single[unescape(m.group(1))] = None
            for m in PLURAL.finditer(text):
                plural[unescape(m.group(2))] = unescape(m.group(1))
    for path in sorted(list(APPLE.rglob("*.swift")) + list(ANDROID.rglob("*.kt"))):
        if "Core" in path.parts:
            continue
        source = path.read_text(encoding="utf-8")
        for m in SWIFT.finditer(source):
            single[unescape(m.group(1))] = None
        for m in SWIFT_PLURAL.finditer(source):
            plural[unescape(m.group(2))] = unescape(m.group(1))
    if MOBILE.exists():
        for text in json.loads(MOBILE.read_text(encoding="utf-8")).values():
            single[text] = None
    return single, plural


def main():
    args = sys.argv[1:]
    single, plural = collect()
    keys = set(single) | set(plural)
    en = {k: k for k in sorted(single) if k not in plural}
    for other, one in sorted(plural.items()):
        en[other] = [one, other]
    en = dict(sorted(en.items(), key=lambda kv: kv[0].lower()))
    if "--missing" in args:
        code = args[args.index("--missing") + 1]
        have = json.loads((OUT / f"{code}.json").read_text(encoding="utf-8"))
        print(json.dumps({k: v for k, v in en.items() if k not in have}, ensure_ascii=False, indent=2))
        return
    (OUT / "en.json").write_text(json.dumps(en, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{len(keys)} texts ({len(plural)} with plural forms)")
    for path in sorted(OUT.glob("*.json")):
        if path.stem == "en":
            continue
        cat = json.loads(path.read_text(encoding="utf-8"))
        stale = [k for k in cat if k not in keys and not k.startswith("@")]
        if "--prune" in args and stale:
            for k in stale:
                del cat[k]
            path.write_text(json.dumps(cat, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        have = sum(1 for k in keys if k in cat)
        print(f"  {path.stem:6} {have:5}/{len(keys)}  {100 * have // max(1, len(keys)):3}%"
              + (f"  ({len(stale)} unused{', dropped' if '--prune' in args else ''})" if stale else ""))


if __name__ == "__main__":
    main()
