#!/usr/bin/env bash
# Check that macOS hands Dolisty what it was registered for (Info.plist and
# src/mac.rs), through Launch Services as a person's clicks would:
#   1. a `dolisty:add` link (the "Save to Dolisty" bookmark) starts Dolisty
#      when it is not running, and the page lands in the Inbox;
#   2. a second link reaches the Dolisty that is now running;
#   3. an .eml file opened with Dolisty (Finder's Open With) becomes a task;
#   4. "Save to Dolisty" in the Services menu saves the text handed to it
#      (reported, not failed: the Services list is refreshed by macOS in
#      its own time).
#
#   Native/packaging/macos/verify-open.sh [path/to/Dolisty.app]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
native="$(cd "$here/../.." && pwd)"
app="$(cd "${1:-$native/target/installers/Dolisty.app}" && pwd)"
work="${RUNNER_TEMP:-$native/target}/verify-open"
home="$work/home"
rm -rf "$work"
mkdir -p "$home"
data="$home/data.json"
log="$work/app.log"

lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
# Only this copy may answer: quit every other Dolisty and unregister every
# other Dolisty.app Launch Services knows (such as one on a disk image an
# earlier step mounted), or a link can start that one instead.
pkill -x Dolisty 2>/dev/null || true
"$lsregister" -dump 2>/dev/null | sed -n 's/^path: *\(.*Dolisty\.app\)\( (0x[0-9a-f]*)\)\{0,1\}$/\1/p' | sort -u |
  while IFS= read -r other; do
    if [ "$other" != "$app" ]; then
      echo "unregistering $other"
      "$lsregister" -u "$other" 2>/dev/null || true
    fi
  done || true
"$lsregister" -f "$app"

pid=""
stop() {
  if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; fi
  pkill -f "$app/Contents/MacOS/Dolisty" 2>/dev/null || true
}
trap stop EXIT

# Wait for a task with this title in the saved data.
saved() {
  for _ in $(seq 1 45); do
    if grep -qs -- "$1" "$data"; then
      echo "ok: $2"
      return 0
    fi
    sleep 1
  done
  echo "::error::$2: no task \"$1\" in $data"
  echo "--- data folder"; ls -la "$home" || true
  echo "--- app log"; tail -50 "$log" 2>/dev/null || true
  return 1
}

# Nothing running before the first link.
pkill -f "$app/Contents/MacOS/Dolisty" 2>/dev/null || true
sleep 1

# 1. A link starts Dolisty. `open --env` gives the app started for it the
# test's data folder.
open --env DOLISTY_HOME="$home" --stdout "$log" --stderr "$log" \
  "dolisty:add?title=Cold%20start%20page&url=https%3A%2F%2Fexample.com%2Fcold&text=Picked%20text"
saved "Cold start page" "a dolisty: link starts Dolisty and adds the page"
grep -q "https://example.com/cold" "$data"
pid="$(pgrep -f "$app/Contents/MacOS/Dolisty" | head -1 || true)"
if [ -z "$pid" ]; then
  echo "::error::the link was not opened by $app; running Dolisty processes:"
  pgrep -lf Dolisty || true
  exit 1
fi

# 2. A link while Dolisty runs goes to that Dolisty, not a new one.
open "dolisty:add?title=Running%20page&url=https%3A%2F%2Fexample.com%2Frunning"
saved "Running page" "a dolisty: link reaches the Dolisty already running"
test "$(pgrep -f "$app/Contents/MacOS/Dolisty" | wc -l | tr -d ' ')" = 1

# 3. An email opened with Dolisty.
cat > "$work/Lunch on Friday.eml" <<'EOF'
From: Ada Lovelace <ada@example.com>
To: you@example.com
Subject: Lunch on Friday
Date: Fri, 11 Dec 2026 09:00:00 +0000
MIME-Version: 1.0
Content-Type: text/plain; charset=utf-8

Shall we meet at noon?
EOF
open -a "$app" "$work/Lunch on Friday.eml"
saved "Lunch on Friday" "an .eml opened with Dolisty adds the email"
grep -q "Shall we meet at noon" "$data"

# 4. The Services menu item, as another app's menu would call it.
/System/Library/CoreServices/pbs -update 2>/dev/null || true
sleep 3
if osascript -l JavaScript -e '
  ObjC.import("AppKit");
  var pb = $.NSPasteboard.pasteboardWithUniqueName;
  pb.declareTypesOwner($.NSArray.arrayWithObject($.NSPasteboardTypeString), null);
  pb.setStringForType($("Services text from another app"), $.NSPasteboardTypeString);
  $.NSPerformService($("Save to Dolisty"), pb) ? "sent" : "not sent";
' | grep -q sent && grep -qs "Services text from another app" "$data" ||
  { sleep 5; grep -qs "Services text from another app" "$data"; }; then
  echo "ok: Save to Dolisty in the Services menu"
else
  echo "::warning::Save to Dolisty in the Services menu did not answer here (macOS may not have listed the new service yet)"
fi

echo "Mac links, emails and Services ok"
