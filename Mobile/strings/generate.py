#!/usr/bin/env python3
"""Writes the phone apps' text: Android strings.xml for each language and
the iOS string catalog (Localizable.xcstrings).

    python3 Mobile/strings/generate.py

Mobile/strings/en.json names each text the phone screens show (resource
name -> English). The translations come from the shared catalogs in
i18n/<code>.json, keyed by the English text like every other Dolisty text
(`python3 Scripts/i18n.py` lists these texts in i18n/en.json too). A text
with no translation shows in English. `{name}` slots become numbered
format arguments (%1$s on Android, %1$@ on iOS), always passed as strings.
"""
import json
import os
import re
from xml.sax.saxutils import escape

here = os.path.dirname(os.path.abspath(__file__))
mobile = os.path.dirname(here)
root = os.path.dirname(mobile)
with open(os.path.join(here, 'en.json'), encoding='utf-8') as f:
    en = json.load(f)

langs = {'en': {}}
catalogs = os.path.join(root, 'i18n')
for name in sorted(os.listdir(catalogs)):
    if name.endswith('.json') and name != 'en.json':
        with open(os.path.join(catalogs, name), encoding='utf-8') as f:
            langs[name[:-5]] = json.load(f)

SLOT = re.compile(r'\{([a-z_]+)\}')


def slots(text):
    out = []
    for m in SLOT.finditer(text):
        if m.group(1) not in out:
            out.append(m.group(1))
    return out


def numbered(text, order, mark):
    return SLOT.sub(lambda m: '%%%d$%s' % (order.index(m.group(1)) + 1, mark), text)


def translated(code, key):
    english = en[key]
    if code == 'en':
        return english
    value = langs[code].get(english)
    if not isinstance(value, str) or not value.strip():
        return None
    # A translation that lost or invented a slot is not used.
    if sorted(slots(value)) != sorted(slots(english)):
        return None
    return value


def android_dir(code):
    if code == 'en':
        return 'values'
    if '-' in code:
        lang, region = code.split('-', 1)
        return 'values-%s-r%s' % (lang, region.upper())
    return 'values-' + code


def android_escape(s):
    s = escape(s).replace("'", "\\'").replace('"', '\\"').replace('\n', '\\n')
    if s.startswith('@') or s.startswith('?'):
        s = '\\' + s
    return s


res = os.path.join(mobile, 'android', 'app', 'src', 'main', 'res')
for code in langs:
    rows = []
    for key in en:
        value = translated(code, key)
        if value is None:
            continue
        rows.append('    <string name="%s">%s</string>' % (key, android_escape(numbered(value, slots(en[key]), 's'))))
    d = os.path.join(res, android_dir(code))
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, 'strings.xml'), 'w', encoding='utf-8') as f:
        f.write('<?xml version="1.0" encoding="utf-8"?>\n')
        f.write('<!-- Written by Mobile/strings/generate.py. Edit Mobile/strings/en.json and i18n/%s.json instead. -->\n' % code)
        f.write('<resources>\n' + '\n'.join(rows) + '\n</resources>\n')

os.makedirs(os.path.join(res, 'xml'), exist_ok=True)
with open(os.path.join(res, 'xml', 'locales_config.xml'), 'w', encoding='utf-8') as f:
    f.write('<?xml version="1.0" encoding="utf-8"?>\n')
    f.write('<locale-config xmlns:android="http://schemas.android.com/apk/res/android">\n')
    for code in langs:
        f.write('    <locale android:name="%s" />\n' % code)
    f.write('</locale-config>\n')

IOS_CODE = {'zh-CN': 'zh-Hans', 'zh-TW': 'zh-Hant'}
catalog = {'sourceLanguage': 'en', 'version': '1.0', 'strings': {}}
for key in en:
    locs = {}
    for code in langs:
        value = translated(code, key)
        if value is not None:
            locs[IOS_CODE.get(code, code)] = {
                'stringUnit': {'state': 'translated', 'value': numbered(value, slots(en[key]), '@')}
            }
    catalog['strings'][key] = {'extractionState': 'manual', 'localizations': locs}
out = os.path.join(mobile, 'ios', 'Dolisty', 'Localizable.xcstrings')
os.makedirs(os.path.dirname(out), exist_ok=True)
with open(out, 'w', encoding='utf-8') as f:
    json.dump(catalog, f, ensure_ascii=False, indent=2, sort_keys=True)
    f.write('\n')

done = {code: sum(1 for k in en if translated(code, k) is not None) for code in langs}
print('%d texts; translated: %s' % (len(en), ', '.join('%s %d' % kv for kv in done.items())))
