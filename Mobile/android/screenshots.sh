#!/bin/bash
# Screenshots of the app with the sample tasks (see Demo.kt), on the
# emulator CI starts: Today, a task and its mind map, the board, calendar,
# matrix and timeline, the game pages, settings, a theme, and the dark look.
set -e
DOLISTY_ABIS=x86_64 ./gradlew :app:installDebug --console=plain
adb shell pm grant app.dolisty android.permission.POST_NOTIFICATIONS || true
mkdir -p build/shots
shot() { # name, extra am arguments
  adb shell am force-stop app.dolisty
  adb shell am start -W -n app.dolisty/.MainActivity --ez dolisty.demo true "${@:2}" > /dev/null
  sleep 6
  adb exec-out screencap -p > "build/shots/$1.png"
}
adb shell cmd uimode night no
shot android-today --es dolisty.list today --es dolisty.mode list
shot android-drawer --es dolisty.list today --es dolisty.mode list --ez dolisty.drawer true
shot android-task --ez dolisty.openTask true
shot android-mindmap --ez dolisty.openTask true --ez dolisty.mindMap true
shot android-board --es dolisty.list project:Work --es dolisty.mode board
shot android-calendar --es dolisty.list upcoming --es dolisty.mode calendar
shot android-matrix --es dolisty.list today --es dolisty.mode matrix
shot android-timeline --es dolisty.list upcoming --es dolisty.mode timeline
shot android-focus --es dolisty.list page:focus
shot android-habits --es dolisty.list page:habits
shot android-karma --es dolisty.list page:karma
shot android-stats --es dolisty.list page:stats
shot android-settings --es dolisty.list settings
shot android-theme-nord --es dolisty.theme nord --es dolisty.list today --es dolisty.mode list
shot android-theme-sakura --es dolisty.theme sakura --es dolisty.list project:Work --es dolisty.mode board
adb shell cmd uimode night yes
shot android-today-dark --es dolisty.theme system --es dolisty.list today --es dolisty.mode list
ls -la build/shots
