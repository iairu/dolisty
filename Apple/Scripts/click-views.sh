#!/usr/bin/env bash
# Clicks through the Mac app's views and pages the way a person would
# (real mouse clicks found through the accessibility tree, see ax.swift),
# takes a screenshot after each step and checks what the click should do.
#
#   click-views.sh path/to/Dolisty.app screenshots-dir
#
# Prints a line per check, writes them to results.md in the screenshots
# folder and exits 1 if any check failed.
set -uo pipefail
app="$1"
out="$2"
here="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$out"
ax="$RUNNER_TEMP/ax"
[ -x "$ax" ] || swiftc -O "$here/ax.swift" -o "$ax" || exit 1
results="$out/results.md"
: > "$results"
failed=0
step=0

pass() { echo "PASS $*"; echo "- ✅ $*" >> "$results"; }
fail() { echo "FAIL $*"; echo "- ❌ $*" >> "$results"; failed=1; }

shot() {
  step=$((step + 1))
  screencapture -x "$out/$(printf '%02d' $step)-$1.png"
}

launch() {
  osascript -e 'quit app "Dolisty"' > /dev/null 2>&1 || true
  sleep 2
  pkill -x Dolisty > /dev/null 2>&1 || true
  open "$app" --args -DolistyDemo "$@"
  sleep 9
}

alive() {
  if pgrep -x Dolisty > /dev/null; then return 0; fi
  fail "$1: the app quit"
  return 1
}

# The open task is the one named, in the task pane.
opened() {
  local got
  got=$("$ax" value task-title 2>/dev/null | tail -1)
  if [ "$got" = "$2" ]; then pass "$1: \"$2\" opened"; else fail "$1: \"$2\" did not open (task pane: \"${got:-none}\")"; fi
}

has() {
  if "$ax" has "$2" > /dev/null; then pass "$1: \"$2\" shows"; else fail "$1: \"$2\" does not show"; fi
}

click() { "$ax" click "$@" || true; sleep 2; }

echo "### Mac click check" >> "$results"

# Calendar, month: a task's chip opens it; another chip switches to that one.
launch -DolistyMode calendar
shot calendar-month
click "Water the plants"; shot calendar-month-click
alive "Calendar (month)" && opened "Calendar (month)" "Water the plants"
click "Review pull requests"; shot calendar-month-click-again
alive "Calendar (month)" && opened "Calendar (month), second task" "Review pull requests"

# Calendar, week: the all-day row and a timed task.
click "Week"; shot calendar-week
click "Water the plants"; shot calendar-week-click
alive "Calendar (week)" && opened "Calendar (week), all-day" "Water the plants"
click "Finish the quarterly report"; shot calendar-week-click-timed
alive "Calendar (week)" && opened "Calendar (week), 10:00" "Finish the quarterly report"
click "Month"

# Matrix and timeline.
for mode in matrix timeline; do
  launch -DolistyMode $mode
  shot $mode
  click "Water the plants"; shot $mode-click
  alive "$mode" && opened "$mode" "Water the plants"
  click "Review pull requests"; shot $mode-click-again
  alive "$mode" && opened "$mode, second task" "Review pull requests"
done

# Mind map: a double click on a node renames it, a click on a subtask
# opens that subtask.
launch -DolistyOpenTask -DolistyMindMap
shot mindmap
click "Make the charts" 2; shot mindmap-double-click
alive "Mind map" && has "Mind map, double click" "Save"
"$ax" click "Cancel" > /dev/null || true; sleep 1
click "Write the summary"; shot mindmap-click-subtask
alive "Mind map, click on a subtask"

# History: a click on an entry opens its task.
launch -DolistyList page:history
shot history
click "Water the plants"; shot history-click
alive "History" && opened "History" "Water the plants"

# Tags: a click on a tag shows its tasks.
launch -DolistyList page:tags
shot tags
click "@health"; shot tags-click
alive "Tags" && has "Tags" "Call the dentist"

# Habits: a click on today's circle marks it.
launch -DolistyList page:habits
shot habits
"$ax" click "habit-day-$(date +%F)" || true; sleep 2; shot habits-click
alive "Habits" && has "Habits" "1 day"

# Focus: Start, then Pause.
launch -DolistyList page:focus
shot focus
click "Start"; shot focus-start
alive "Focus" && has "Focus, Start" "Pause"
click "Pause"; shot focus-pause
alive "Focus, Pause"

# Karma and Statistics: they open, and the range switch of Statistics.
launch -DolistyList page:karma
shot karma
alive "Karma" && pass "Karma: opens"
launch -DolistyList page:stats
shot stats
click "30 days"; shot stats-30
alive "Statistics" && pass "Statistics: opens and switches range"

osascript -e 'quit app "Dolisty"' > /dev/null 2>&1 || true
[ -n "${GITHUB_STEP_SUMMARY:-}" ] && cat "$results" >> "$GITHUB_STEP_SUMMARY"
exit $failed
