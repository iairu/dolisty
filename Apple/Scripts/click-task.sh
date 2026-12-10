#!/usr/bin/env bash
# Clicks a task's title in the running Mac app the way a person would (a
# real mouse click at the title's place on screen), so CI can check that a
# click opens the task. Usage: click-task.sh "Task title"
set -euo pipefail
title="$1"
# Where the title is, from the accessibility tree.
pos=$(osascript <<OSA
tell application "System Events" to tell process "Dolisty"
  set frontmost to true
  repeat with e in (entire contents of front window)
    try
      if (role of e is "AXStaticText") and (value of e is "$title") then
        set {x, y} to position of e
        set {w, h} to size of e
        return ((x + w / 2) as integer as text) & " " & ((y + h / 2) as integer as text)
      end if
    end try
  end repeat
end tell
return ""
OSA
)
[ -n "$pos" ] || { echo "no task titled \"$title\" on screen"; exit 1; }
echo "clicking \"$title\" at $pos"
swift - $pos <<'SWIFT'
import CoreGraphics
import Foundation
let args = CommandLine.arguments.dropFirst().compactMap { Double($0) }
let point = CGPoint(x: args[0], y: args[1])
for type in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
    CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)?.post(tap: .cghidEventTap)
    usleep(120_000)
}
SWIFT
