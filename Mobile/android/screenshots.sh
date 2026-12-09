#!/bin/bash
# Screenshots of the app with the sample tasks (see Demo.kt), on the
# emulator CI starts: the Today list, a task, and both in the dark.
set -e
DOLISTY_ABIS=x86_64 ./gradlew installDebug --console=plain
adb shell pm grant app.dolisty android.permission.POST_NOTIFICATIONS || true
mkdir -p build/shots
shot() { # name, extra am arguments
  adb shell am force-stop app.dolisty
  adb shell am start -W -n app.dolisty/.MainActivity --ez dolisty.demo true "${@:2}" > /dev/null
  sleep 6
  adb exec-out screencap -p > "build/shots/$1.png"
}
adb shell cmd uimode night no
shot android-today
shot android-task --ez dolisty.openTask true
adb shell cmd uimode night yes
shot android-today-dark
ls -la build/shots
