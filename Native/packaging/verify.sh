#!/usr/bin/env bash
# Open the freshly built installer and check that it holds a Dolisty that
# starts. usage: verify.sh <target-triple>
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
out="$here/target/installers"
work="$here/target/verify"
rm -rf "$work"
mkdir -p "$work"

case "$1" in
  *linux*)
    image=$(ls "$out"/*.AppImage | head -1)
    chmod +x "$image"
    (cd "$work" && "$image" --appimage-extract >/dev/null)
    test -n "$(find "$work/squashfs-root" -name dolisty -type f)"
    dpkg -c "$out"/*.deb > "$work/deb-files.txt"
    grep -q 'usr/bin/dolisty' "$work/deb-files.txt"
    "$image" --version
    # First start from the AppImage: it must draw a window with an empty list
    # and keep its data in the folder it is given.
    export DOLISTY_HOME="$work/home"
    DOLISTY_SCREENSHOT="$work/first-run.png" timeout 120 xvfb-run -a -s "-screen 0 1240x800x24" "$image"
    test -s "$work/first-run.png"
    echo "AppImage first run ok"
    ;;
  *apple*)
    image=$(ls "$out"/*.dmg | head -1)
    hdiutil attach "$image" -nobrowse -readonly -mountpoint "$work/mnt" >/dev/null
    trap 'hdiutil detach "$work/mnt" >/dev/null || true' EXIT
    app=$(ls -d "$work/mnt"/*.app | head -1)
    "$app/Contents/MacOS/Dolisty" --version
    lipo -info "$app/Contents/MacOS/Dolisty" | grep -q arm64
    lipo -info "$app/Contents/MacOS/Dolisty" | grep -q x86_64
    codesign --verify "$app"
    # First start from the disk image: it must draw a window with an empty
    # list and keep its data in the folder it is given.
    export DOLISTY_HOME="$work/home"
    DOLISTY_SCREENSHOT="$work/first-run.png" "$app/Contents/MacOS/Dolisty" &
    pid=$!
    for _ in $(seq 1 120); do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
    kill "$pid" 2>/dev/null || true
    # Wait for it to quit, so the disk image can be detached: a Dolisty left
    # running on it stays registered with Launch Services and can answer the
    # dolisty: links of verify-open.sh instead of the app under test.
    wait "$pid" 2>/dev/null || true
    test -s "$work/first-run.png"
    echo "Mac first run ok"
    ;;
  *windows*)
    image=$(ls "$out"/*.msi | head -1)
    powershell -NoProfile -Command "\$p = Start-Process msiexec -ArgumentList '/a','\"$(cygpath -w "$image")\"','/qn','TARGETDIR=\"$(cygpath -w "$work/msi")\"' -Wait -PassThru; exit \$p.ExitCode"
    exe=$(find "$work/msi" -name 'dolisty.exe' | head -1)
    test -n "$exe"
    echo "msi holds $exe"
    # Start it for real. CI runners have no OpenGL driver, so this also
    # proves the Direct3D fallback draws a window.
    export DOLISTY_HOME="$work/home"
    DOLISTY_DEMO=1 DOLISTY_SCREENSHOT="$(cygpath -w "$work/first-run.png")" timeout 120 "$exe"
    test -s "$work/first-run.png"
    echo "Windows first run ok"
    ;;
  *) echo "unknown target $1"; exit 1 ;;
esac
