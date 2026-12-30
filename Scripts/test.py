#!/usr/bin/env python3
"""Run the tests and list every failure at the end.

    python3 Scripts/test.py                 every suite below
    python3 Scripts/test.py desktop clippy  only these
    python3 Scripts/test.py --failed        only what failed the last time
    python3 Scripts/test.py -k reminder     only tests with this in their name

Suites:
    desktop  Native/: unit tests, UI tests and the tests of the servers
    core     Native/ without the window, as the phone apps use it
    phone    Mobile/core
    clippy   Native/ without warnings

`cargo test` stops at the first test program that fails, and a test that
crashes takes the ones after it along. This goes on in both cases: after a
crash (or a hang) the tests that had not finished run one at a time, so the
one to blame is named and the rest still count. Failures are kept in
Native/target/test-failures.json for --failed.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KEPT = ROOT / "Native" / "target" / "test-failures.json"
# suite: folder, what to build, whether its examples in comments run too
SUITES = {
    "desktop": ("Native", [], True),
    "core": ("Native", ["--no-default-features", "--lib"], False),
    "phone": ("Mobile/core", [], True),
}
RESULT = re.compile(r"^test (.+?)(?: - should panic)? \.\.\. (?:.*\b)?(ok|FAILED|ignored)\b")
STARTED = re.compile(r"^test (.+?)(?: - should panic)? \.\.\. ")
# Longer than any test program takes; a single test gets the second one.
PROGRAM_SECONDS, TEST_SECONDS = 1200, 180
AT_ONCE = 200  # names on one command line (Windows allows 32,767 characters)

github = bool(os.environ.get("GITHUB_ACTIONS"))


def build(suite):
    """The suite's test programs as {name: (path, folder)}, or None."""
    folder, args, _ = SUITES[suite]
    p = subprocess.run(
        ["cargo", "test", "--locked", "--no-run", "--message-format=json-render-diagnostics", *args],
        cwd=ROOT / folder, stdout=subprocess.PIPE, text=True, encoding="utf-8")
    if p.returncode:
        return None
    programs = {}
    for line in p.stdout.splitlines():
        if not line.startswith("{"):
            continue
        m = json.loads(line)
        if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
            name = f'{m["target"]["kind"][0]}:{m["target"]["name"]}'
            programs[name] = (m["executable"], Path(m["manifest_path"]).parent)
    return programs


def run(program, args, seconds):
    """Its output, and how it ended: 'ok', 'failed', or a crash in words."""
    path, folder = program
    env = {**os.environ, "CARGO_MANIFEST_DIR": str(folder)}
    try:
        p = subprocess.run([path, *args], cwd=folder, env=env, timeout=seconds,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    except subprocess.TimeoutExpired as e:
        return (e.stdout or b"").decode("utf-8", "replace"), f"no end after {seconds} s"
    text = p.stdout.decode("utf-8", "replace")
    how = {0: "ok", 101: "failed"}.get(p.returncode, f"crashed (exit code {p.returncode})")
    return text, how


def results(text):
    return {m[1]: m[2] for m in map(RESULT.match, text.splitlines()) if m}


def why(text, test):
    """What a failed test printed."""
    m = re.search(rf"^---- {re.escape(test)} stdout ----\n(.*?)(?=^---- |^failures:$|\Z)", text, re.S | re.M)
    return m[1].strip() if m else ""


def names(program, only, part):
    text, how = run(program, ["--list", "--format", "terse"], TEST_SECONDS)
    if how != "ok":
        return None, f"--list {how}\n{text[-2000:]}"
    found = [l[: -len(": test")] for l in text.splitlines() if l.endswith(": test")]
    return [n for n in found if (only is None or n in only) and part in n], ""


def run_program(program, wanted, everything):
    """Run these tests of one program: (passed, {test: what went wrong})."""
    failed, passed, left = {}, 0, list(wanted)
    alone = False
    while left:
        batch = left if everything and not alone else left[:AT_ONCE]
        args = [] if batch is left and everything and not alone else ["--exact", *batch]
        if alone:
            args += ["--test-threads=1"]
        text, how = run(program, args, PROGRAM_SECONDS)
        seen = results(text)
        if how not in ("ok", "failed"):
            # Why a test failed is told at the end, which a crash cuts off.
            seen = {n: r for n, r in seen.items() if r != "FAILED" or why(text, n)}
        for test, result in seen.items():
            if result == "FAILED":
                failed[test] = why(text, test)
            else:
                passed += 1
        rest = [n for n in batch if n not in seen]
        if how in ("ok", "failed"):
            for n in rest:  # says it is fine, yet never mentioned the test
                failed[n] = "gave no result"
            left = left[len(batch):] if len(batch) < len(left) else []
            continue
        if not alone:
            print(f"  {how}; running the {len(rest)} unfinished tests one at a time")
            alone = True
            left = rest + [n for n in left if n not in batch]
            continue
        # One at a time: the last test it began is the one to blame.
        begun = [m[1] for m in map(STARTED.match, text.splitlines()) if m and m[1] not in seen]
        blame = begun[-1] if begun and begun[-1] in rest else (rest[0] if rest else None)
        if blame is None:
            failed["(after the tests)"] = f"{how}\n{text[-2000:]}"
            break
        failed[blame] = f"{how}\n{text[-2000:].strip()}"
        done = {*seen, blame}
        left = [n for n in left if n not in done]
    return passed, failed


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("suites", nargs="*", metavar="suite", help="desktop, core, phone, clippy")
    ap.add_argument("--failed", action="store_true", help="only what failed the last time")
    ap.add_argument("-k", metavar="text", default="", help="only tests with this in their name")
    o = ap.parse_args()
    suites = o.suites or [*SUITES, "clippy"]
    for s in suites:
        if s not in SUITES and s != "clippy":
            ap.error(f"no suite {s}")
    if o.k:
        suites = [s for s in suites if s != "clippy"]
    kept = json.loads(KEPT.read_text(encoding="utf-8")) if KEPT.exists() else []
    if o.failed:
        suites = [s for s in suites if any(f["suite"] == s for f in kept)]
        if not suites:
            print("Nothing failed the last time.")
            return 0

    failures, ran, total, start = [], set(), 0, time.time()

    def fail(suite, program, test, text):
        failures.append({"suite": suite, "program": program, "test": test, "why": text})
        print(f"  FAILED {test}", flush=True)

    for suite in suites:
        print(f"== {suite}", flush=True)
        before = [f for f in kept if f["suite"] == suite]
        # A failure of the whole suite (it did not build) means all of it.
        whole = not o.failed or any(not f["program"] or not f["test"] for f in before)
        if suite == "clippy":
            ran.add((suite, ""))
            if subprocess.run(["cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings"],
                              cwd=ROOT / "Native").returncode:
                fail(suite, "", "clippy", "see its warnings above")
            continue
        programs = build(suite)
        if programs is None:
            fail(suite, "", "", "did not build, see above")
            ran.add((suite, None))
            continue
        for name, program in programs.items():
            only = None if whole else {f["test"] for f in before if f["program"] == name}
            if only is not None and not only:
                continue
            wanted, problem = names(program, only, o.k)
            if wanted is None:
                fail(suite, name, "", problem)
                continue
            if not o.k and whole:
                ran.add((suite, name))
            ran.update((suite, name, n) for n in wanted)
            if not wanted:
                continue
            passed, failed = run_program(program, wanted, only is None and not o.k)
            total += passed
            print(f"  {name}: {passed} passed, {len(failed)} failed", flush=True)
            for test, text in failed.items():
                fail(suite, name, test, text)
        folder, _, doc = SUITES[suite]
        if doc and not o.k and (whole or any(f["program"] == "doc" for f in before)):
            ran.add((suite, "doc"))
            if subprocess.run(["cargo", "test", "--locked", "--doc", "--quiet"], cwd=ROOT / folder,
                              stdout=subprocess.PIPE if not github else None).returncode:
                fail(suite, "doc", "examples in comments", "run cargo test --doc")

    # What did not run this time stays on the list.
    built = {s for s in suites if (s, None) not in ran}
    def again(f):
        if not f["program"]:
            return f["suite"] in built or (f["suite"], None) in ran
        return (f["suite"], f["program"]) in ran or (f["suite"], f["program"], f["test"]) in ran
    KEPT.parent.mkdir(parents=True, exist_ok=True)
    KEPT.write_text(json.dumps(failures + [f for f in kept if not again(f)], indent=1), encoding="utf-8")

    print(f"\n{total} passed, {len(failures)} failed in {time.time() - start:.0f} s")
    for f in failures:
        title = " ".join(x for x in (f["suite"], f["program"], f["test"]) if x)
        print(f"\n---- {title}\n{f['why']}")
        if github:
            line = f["why"].replace("%", "%25").replace("\r", "").replace("\n", "%0A")
            print(f"::error title={title.replace(':', ' ').replace(',', ' ')}::{line[:4000]}")
    if failures:
        print("\nFailed:")
        for f in failures:
            print("  " + " ".join(x for x in (f["suite"], f["program"], f["test"]) if x))
        print("\npython3 Scripts/test.py --failed  runs only these")
    if github and os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as out:
            out.write(f"{total} tests passed, {len(failures)} failed\n\n")
            out.writelines(f"- `{f['suite']} {f['program']} {f['test']}`\n" for f in failures)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(errors="replace")
    sys.exit(main())
