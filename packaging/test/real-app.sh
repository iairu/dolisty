#!/usr/bin/env bash
# Use the real package as a person would: install the last release, add
# tasks, update to this build, use its window, kill it in the middle of
# saving, start it again, remove it. No task may get lost on the way.
#
#   packaging/test/real-app.sh <package> [<package of an older release>]
#
# <package> is an .AppImage, a .deb (installed with sudo when not root) or a
# Mac .dmg. Linux needs xvfb. The tasks go to a folder of the test's own;
# on a Mac an installed Dolisty in /Applications is a reason to stop.
# Windows has packaging/windows/verify-install.ps1 for the same.
set -euo pipefail
here="$(cd "$(dirname "$0")/../.." && pwd)"
package="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
previous="${2:-}"
[ -z "$previous" ] || previous="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
version="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$here/Native/Cargo.toml" | head -n1)"

work="$(mktemp -d)"
export DOLISTY_HOME="$work/home"
# The desktop entries of the test stay out of this user's own.
export XDG_DATA_HOME="$work/share"
export APPIMAGE_EXTRACT_AND_RUN=1
mkdir -p "$DOLISTY_HOME" "$XDG_DATA_HOME"
data="$DOLISTY_HOME/data.json"
pid="" screen="" installed=""
sudo=""; [ "$(id -u)" = 0 ] || sudo=sudo

ok() { echo "ok    $*"; }
fail() {
  echo "FAILED $*" >&2
  [ -z "${GITHUB_ACTIONS:-}" ] || echo "::error::$(basename "$package"): $*"
  tail -n 30 "$work"/*.log >&2 2>/dev/null || true
  exit 1
}

# ---- installing, per kind of package: sets $app to the program

case "$package" in
  *.deb)
    if dpkg -s dolisty > /dev/null 2>&1; then echo "Dolisty is installed here already; not touching it" >&2; exit 1; fi
    install() { $sudo env DEBIAN_FRONTEND=noninteractive apt-get install -y "$1" > "$work/apt.log" 2>&1 || fail "apt could not install $1"; installed=1; app=/usr/bin/dolisty; }
    remove() { $sudo dpkg -r dolisty > /dev/null; installed=""; [ ! -e /usr/bin/dolisty ]; }
    ;;
  *.AppImage)
    # One file that is replaced by the next, at a path with a space.
    app="$work/My Apps/Dolisty.AppImage"
    install() { mkdir -p "$(dirname "$app")"; rm -f "$app"; cp "$1" "$app"; chmod +x "$app"; }
    remove() { rm "$app"; }
    ;;
  *.dmg)
    if [ -e /Applications/Dolisty.app ]; then echo "/Applications/Dolisty.app is there already; not touching it" >&2; exit 1; fi
    app=/Applications/Dolisty.app/Contents/MacOS/Dolisty
    install() {
      hdiutil attach "$1" -nobrowse -readonly -mountpoint "$work/mnt" > /dev/null
      rm -rf /Applications/Dolisty.app
      installed=1
      cp -R "$work/mnt/Dolisty.app" /Applications/
      hdiutil detach "$work/mnt" > /dev/null
    }
    remove() { rm -rf /Applications/Dolisty.app; installed=""; }
    ;;
  *) echo "unknown package $package" >&2; exit 2 ;;
esac

# ---- the running app

start() {
  rm -f "$DOLISTY_HOME/links.sock"
  "$app" > "$work/app.log" 2>&1 &
  pid=$!
  # It listens for links once its window works.
  for _ in $(seq 1 120); do
    if [ -S "$DOLISTY_HOME/links.sock" ]; then started_well; return 0; fi
    kill -0 "$pid" 2>/dev/null || fail "Dolisty quit as it started"
    sleep 0.25
  done
  fail "no window after 30 seconds"
}
# Killed within its first 5 seconds, Dolisty takes that for a start that
# failed, and the next one asks in a dialog whether to start safely.
started_well() {
  for _ in $(seq 1 80); do
    [ -e "$DOLISTY_HOME/starting" ] || return 0
    sleep 0.25
  done
  fail "the start does not count as a good one after 20 seconds"
}

# The program itself, not only the AppImage's or a shell's process around it.
stop_hard() {
  # shellcheck disable=SC2046  # one argument each
  kill -9 "$pid" $(children "$pid") 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  pid=""
}
children() { local c; for c in $(pgrep -P "$1" || true); do echo "$c"; children "$c"; done; }

cleanup() {
  if [ -n "$pid" ]; then stop_hard; fi
  if [ -n "$installed" ]; then remove || true; fi
  [ -z "$screen" ] || kill "$screen" 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT

has() { grep -qsF -- "\"$1\"" "$data"; }
wait_for() {
  for _ in $(seq 1 80); do if has "$1"; then return 0; fi; sleep 0.25; done
  fail "\"$1\" was not saved"
}
# The file is whole, and holds every task a line of tasks.txt names.
check_data() {
  python3 - "$data" "$work/tasks.txt" "$1" <<'PY' || fail "$1"
import json, sys
titles = {t["title"] for t in json.load(open(sys.argv[1], encoding="utf-8"))["tasks"]}
lost = [l for l in open(sys.argv[2], encoding="utf-8").read().splitlines() if l not in titles]
if lost:
    sys.exit(f"lost: {lost}")
print(f"ok    {sys.argv[3]}")
PY
}
add() { "$app" add "$1" > /dev/null || fail "dolisty add"; echo "$1" >> "$work/tasks.txt"; }

if [ "$(uname)" = Linux ] && [ -z "${DISPLAY:-}" ]; then
  Xvfb -displayfd 3 -screen 0 1280x900x24 3> "$work/display" > /dev/null 2>&1 &
  screen=$!
  for _ in $(seq 1 40); do [ -s "$work/display" ] && break; sleep 0.25; done
  DISPLAY=":$(cat "$work/display")"; export DISPLAY
fi

: > "$work/tasks.txt"
if [ -n "$previous" ]; then
  install "$previous"
  old="$("$app" --version)"
  add "Before the update"
  start; stop_hard
  install "$package"
  [ "$("$app" --version)" = "dolisty $version" ] || fail "after the update it is $("$app" --version)"
  check_data "the update from $old kept the tasks"
else
  install "$package"
  [ "$("$app" --version)" = "dolisty $version" ] || fail "it is $("$app" --version), not $version"
fi
add "From the terminal"

case "$package" in *.AppImage)
  # An entry in the applications menu follows the AppImage to a new place.
  entry="$XDG_DATA_HOME/applications/app.dolisty.desktop.desktop"
  mkdir -p "$(dirname "$entry")"; printf '[Desktop Entry]\nExec=/gone\n' > "$entry"
esac

start
ok "the window opens"
case "$package" in *.AppImage)
  grep -qF "Exec=\"$app\"" "$entry" || fail "the menu entry does not start $app"
  if command -v desktop-file-validate > /dev/null; then desktop-file-validate "$entry" || fail "the menu entry is not valid"; fi
  ok "the menu entry follows the AppImage"
esac
"$app" "dolisty:add?title=From%20a%20link" || fail "a second Dolisty did not hand its link over"
wait_for "From a link"; echo "From a link" >> "$work/tasks.txt"
ok "a second Dolisty hands its link to the window"

# Killed at any moment, also in the middle of a save: whatever was in the
# file stays there, and the file is always whole.
for round in 1 2 3 4 5 6; do
  "$app" "dolisty:add?title=Saved%20$round" || fail "link in round $round"
  wait_for "Saved $round"; echo "Saved $round" >> "$work/tasks.txt"
  "$app" "dolisty:add?title=Cut%20off%20$round" || fail "link in round $round"
  sleep "0.$((round * 13 + 10))"
  stop_hard
  check_data "killed while saving, round $round" > /dev/null
  start
done
check_data "killed 6 times, nothing lost"
stop_hard

remove || fail "it could not be removed"
check_data "removed; the tasks stay"
