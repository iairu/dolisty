#!/usr/bin/env python3
"""How fast is Dolisty with 10,000 tasks? Needs only Python 3.

    python3 Native/bench/speed.py target/release/dolisty
    python3 Native/bench/speed.py NEW --against OLD

Opens the real window with made-up tasks in a folder of its own and measures:

  start     from starting the program to its first picture, in ms
  idle      processor time while nothing happens, in % of one core
  memory    after the start, in MB
  list …    Dolisty's work for one frame, in ms, while a list of 3,000 tasks
            scrolls, a search is typed, a task is dragged, and the calendar
            and the board are used. "slow" is the 95th of 100 frames.

It fails (exit code 1) when a number is above its limit in limits.json, or,
with --against, clearly worse than the other build. Both builds are run in
turns, and the better of the rounds counts, so that other work on the
computer matters less. Use release builds: others are several times slower.
Both need the speed test inside (Dolisty 0.9.2 or newer).

On Linux without a display it starts its own (Xvfb), which draws in software.
Leave the mouse alone while it runs on your own screen.
"""

import argparse
import ctypes
import datetime
import json
import os
import pathlib
import random
import shutil
import subprocess
import sys
import tempfile
import time

TASKS = 10_000
# The window is left alone for 10 s after its first frame (src/ui/speed.rs).
# Dolisty settles in the first of them.
IDLE_FROM, IDLE_TO = 6.0, 9.0
SCENES = ["list", "search", "drag", "calendar", "board"]
# Worse than the other build: by this factor and also by this much.
WORSE = 1.25
AT_LEAST = {"start": 150, "idle": 0.5, "memory": 15}
AT_LEAST_FRAME = 1.0
UNITS = {"start": "ms", "idle": "%", "memory": "MB"}


def made_up_tasks():
    """The same 10,000 tasks every time, around today."""
    pick = random.Random(7)
    today = datetime.date.today()
    now = datetime.datetime.now(datetime.timezone.utc)
    stamp = lambda days: (now - datetime.timedelta(days=days)).isoformat()
    what = "Write Call Plan Buy Fix Read Send Review Book Clean".split()
    about = "the report|Anna about the garden|a train to Brno|the kitchen tap|chapter seven|the invoice|quarterly numbers|birthday presents|the bicycle|holiday photos".split("|")
    projects = [{"id": f"p{i}", "name": f"Project {i + 1}", "sortOrder": i, "updatedAt": stamp(90)} for i in range(40)]
    sections = [
        {"id": f"p{p}s{s}", "name": name, "projectId": f"p{p}", "sortOrder": s, "updatedAt": stamp(90)}
        for p in range(40)
        for s, name in enumerate(["Next", "Waiting", "Later"])
    ]
    tasks = []
    for i in range(TASKS):
        # The first project holds 3,000, the inbox 1,000.
        project = "p0" if i % 10 < 3 else None if i % 10 == 3 else f"p{pick.randrange(1, 40)}"
        made = pick.randrange(1, 200)
        task = {
            "id": f"t{i}",
            "title": f"{pick.choice(what)} {pick.choice(about)} {i}",
            "priority": pick.choice([1, 2, 3, 4, 4, 4]),
            "kanbanOrder": i,
            "createdDate": stamp(made),
            "updatedAt": stamp(pick.randrange(made)),
            "tags": pick.sample(["home", "work", "errand", "phone", "reading"], pick.choice([0, 0, 1, 2])),
        }
        if project:
            task["projectId"] = project
            task["sectionId"] = f"{project}s{pick.randrange(3)}"
        if pick.random() < 0.6:
            # None due today: a reminder would come up in between.
            days = pick.choice([-1, 1]) * pick.randrange(1, 120)
            task["dueDate"] = (today + datetime.timedelta(days=days)).isoformat()
        if pick.random() < 0.3:
            task["notes"] = "Ask for the details first. " * pick.randrange(1, 6)
        if pick.random() < 0.25:
            task["isChecked"] = True
            task["completedAt"] = task["updatedAt"]
        # Subtasks, within the same project.
        if i >= 10 and pick.random() < 0.15 and "parentId" not in tasks[i - 10]:
            above = tasks[i - 10]
            if above.get("projectId") == project:
                task["parentId"] = above["id"]
                task.pop("sectionId", None)
                if "sectionId" in above:
                    task["sectionId"] = above["sectionId"]
        tasks.append(task)
    return {"version": 2, "tasks": tasks, "projects": projects, "sections": sections}


def used(process):
    """Processor time in seconds and memory in MB of a running program."""
    if sys.platform.startswith("linux"):
        fields = pathlib.Path(f"/proc/{process.pid}/stat").read_text().rpartition(")")[2].split()
        ticks = os.sysconf("SC_CLK_TCK")
        pages = int(pathlib.Path(f"/proc/{process.pid}/statm").read_text().split()[1])
        return (int(fields[11]) + int(fields[12])) / ticks, pages * os.sysconf("SC_PAGE_SIZE") / 1e6
    if sys.platform == "win32":
        return used_windows(process)
    out = subprocess.run(["ps", "-o", "time=,rss=", "-p", str(process.pid)], capture_output=True, text=True, check=True)
    clock, rss = out.stdout.split()
    seconds = 0.0
    for part in clock.replace("-", ":").split(":"):
        seconds = seconds * 60 + float(part)
    return seconds, int(rss) * 1024 / 1e6


def used_windows(process):
    from ctypes import wintypes

    class Memory(ctypes.Structure):
        _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
            (name, ctypes.c_size_t) for name in ("peak", "now", "a", "b", "c", "d", "e", "f")
        ]

    handle = wintypes.HANDLE(int(process._handle))
    times = [wintypes.FILETIME() for _ in range(4)]
    memory = Memory(cb=ctypes.sizeof(Memory))
    kernel = ctypes.windll.kernel32
    if not kernel.GetProcessTimes(handle, *map(ctypes.byref, times)):
        raise ctypes.WinError()
    if not kernel.K32GetProcessMemoryInfo(handle, ctypes.byref(memory), memory.cb):
        raise ctypes.WinError()
    spent = sum((t.dwHighDateTime << 32) + t.dwLowDateTime for t in times[2:])
    return spent / 1e7, memory.now / 1e6


def wait_for(file, process, seconds):
    end = time.monotonic() + seconds
    while not file.exists():
        if process.poll() is not None and not file.exists():
            sys.exit(f"Dolisty ended without {file.name}. Is this a build with the speed test, 0.9.2 or newer?")
        if time.monotonic() > end:
            sys.exit(f"no {file.name} within {seconds} s. Is this a build with the speed test, 0.9.2 or newer?")
        time.sleep(0.002)


def measure(program, data, graphics):
    """One run of a build: every number by its name, and the frames in full."""
    with tempfile.TemporaryDirectory(prefix="dolisty-speed-", ignore_cleanup_errors=True) as folder:
        folder = pathlib.Path(folder)
        home, out = folder / "home", folder / "out"
        home.mkdir(), out.mkdir()
        (home / "data.json").write_text(data, encoding="utf-8")
        env = dict(os.environ, DOLISTY_HOME=str(home), DOLISTY_SPEED=str(out), DOLISTY_SIZE="1280x800")
        # Of its own, so that a Dolisty in use is not taken for this one.
        if sys.platform.startswith("linux"):
            env.update(XDG_RUNTIME_DIR=str(folder), XDG_CONFIG_HOME=str(folder))
            env.pop("DBUS_SESSION_BUS_ADDRESS", None)
        args = [str(program)] + ([f"--graphics={graphics}"] if graphics else [])
        began = time.monotonic()
        process = subprocess.Popen(args, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            wait_for(out / "started", process, 60)
            first = time.monotonic()
            time.sleep(IDLE_FROM)
            from_cpu, _ = used(process)
            from_time = time.monotonic()
            time.sleep(IDLE_TO - IDLE_FROM)
            to_cpu, memory = used(process)
            to_time = time.monotonic()
            wait_for(out / "frames.json", process, 120)
            frames = json.loads((out / "frames.json").read_text())
            process.wait(20)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
    numbers = {
        "start": (first - began) * 1000,
        "idle": (to_cpu - from_cpu) / (to_time - from_time) * 100,
        "memory": memory,
    }
    for scene in SCENES:
        if not frames[scene]["worked"]:
            sys.exit(f"{scene}: the input did not reach Dolisty, so its time says nothing")
        for name, kind in ((scene, "app"), (f"{scene} whole", "whole")):
            times = sorted(frames[scene][kind])
            if times:
                numbers[name] = times[len(times) // 2]
                numbers[f"{name} slow"] = times[len(times) * 95 // 100]
    return numbers


def own_display():
    """A display for a computer without one (Linux)."""
    if not sys.platform.startswith("linux") or os.environ.get("DISPLAY") or os.environ.get("WAYLAND_DISPLAY"):
        return None
    if not shutil.which("Xvfb"):
        sys.exit("no display, and no Xvfb to make one with")
    read, write = os.pipe()
    server = subprocess.Popen(
        ["Xvfb", "-displayfd", str(write), "-screen", "0", "1280x800x24"],
        pass_fds=[write], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    os.close(write)
    with os.fdopen(read) as pipe:
        number = pipe.readline().strip()
    if not number:
        sys.exit("Xvfb did not start")
    os.environ["DISPLAY"] = f":{number}"
    return server


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("build", type=pathlib.Path, help="the Dolisty program to measure")
    ask.add_argument("--against", type=pathlib.Path, metavar="BUILD", help="another build, to compare with")
    ask.add_argument("--rounds", type=int, default=2, help="how often to run each build (2)")
    ask.add_argument("--limits", type=pathlib.Path, default=pathlib.Path(__file__).with_name("limits.json"))
    ask.add_argument("--graphics", help="passed on to Dolisty, such as software")
    ask.add_argument("--json", type=pathlib.Path, metavar="FILE", help="also write the numbers to a file")
    args = ask.parse_args()
    builds = [b.resolve() for b in (args.build, args.against) if b]
    for build in builds:
        if not build.is_file():
            sys.exit(f"no program at {build}")
    limits = json.loads(args.limits.read_text())
    data = json.dumps(made_up_tasks())
    display = own_display()
    rounds = {build: [] for build in builds}
    try:
        for _ in range(max(args.rounds, 1)):
            for build in rounds:
                rounds[build].append(measure(build, data, args.graphics))
    finally:
        if display:
            display.terminate()
            display.wait()
    best = [{name: min(r[name] for r in rounds[b]) for name in rounds[b][0]} for b in builds]
    if args.json:
        args.json.write_text(json.dumps({str(b): n for b, n in zip(builds, best)}, indent=2) + "\n")

    failed = []
    print(f"{'':22}{'this build':>12}{'other build' if args.against else '':>14}{'limit':>9}")
    for name, value in best[0].items():
        limit = limits.get(name)
        unit = UNITS.get(name, "ms")
        line = f"{name:22}{value:>9.1f} {unit:2}"
        notes = []
        if limit is not None and value > limit:
            notes.append("ABOVE THE LIMIT")
        other = ""
        if args.against:
            before = best[1][name]
            other = f"{before:.1f} {unit:2}"
            # The slowest frames and the driver's part vary too much to judge.
            judged = name in AT_LEAST or name in SCENES
            if judged and value > before * WORSE and value - before > AT_LEAST.get(name, AT_LEAST_FRAME):
                notes.append(f"WORSE THAN BEFORE by {value - before:.1f} {unit}")
        print(f"{line}{other:>14}{'' if limit is None else limit:>9}  {', '.join(notes)}".rstrip())
        failed += [f"{name}: {note.lower()}" for note in notes]
    if failed:
        sys.exit("\nToo slow. " + "; ".join(failed))
    print("\nAll within the limits.")


if __name__ == "__main__":
    main()
