#!/usr/bin/env bash
# The app's version, which every release is named after ("dolisty-v<version>").
# It is written in seven places; this keeps them in step.
#
#   Scripts/version.sh            print the version (Native/Cargo.toml's)
#   Scripts/version.sh check      fail unless every place has the same version
#   Scripts/version.sh bump       set the next patch version (0.5.6 -> 0.5.7)
#   Scripts/version.sh bump minor 0.5.6 -> 0.6.0   (and "major": 1.0.0)
#   Scripts/version.sh set 0.6.0  set that version
#
# The build number (Android versionCode, Apple CURRENT_PROJECT_VERSION) is
# major*10000 + minor*100 + patch, so 0.5.6 is build 506.
#
# Releases: merging a develop -> master pull request publishes the version
# develop has, and only if that version has no release yet. So bump it on
# develop (in a pull request of its own) before opening the release PR.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo_version() { # the [package] version of a Cargo.toml
  sed -n 's/^version *= *"\(.*\)"/\1/p' "$1" | head -n1
}
lock_version() { # the version of package $2 in Cargo.lock $1
  awk -v name="$2" '$0 == "name = \"" name "\"" { found = 1; next }
    found && /^version = / { gsub(/"/, "", $3); print $3; exit }' "$1"
}
build_of() { # 0.5.6 -> 506
  local IFS=.; set -- $1
  echo $(( $1 * 10000 + $2 * 100 + $3 ))
}

current() { cargo_version Native/Cargo.toml; }

check() {
  local v b bad=0
  v=$(current) b=$(build_of "$v")
  if ! [[ $v =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Native/Cargo.toml: version \"$v\" is not major.minor.patch" >&2; exit 1
  fi
  expect() { # file, what, found, wanted
    if [ "$3" != "$4" ]; then
      echo "$1: $2 is \"$3\", expected \"$4\"" >&2; bad=1
    fi
  }
  expect Native/Cargo.lock "dolisty" "$(lock_version Native/Cargo.lock dolisty)" "$v"
  expect Mobile/core/Cargo.toml "version" "$(cargo_version Mobile/core/Cargo.toml)" "$v"
  expect Mobile/core/Cargo.lock "dolisty" "$(lock_version Mobile/core/Cargo.lock dolisty)" "$v"
  expect Mobile/core/Cargo.lock "dolisty-mobile" "$(lock_version Mobile/core/Cargo.lock dolisty-mobile)" "$v"
  expect Mobile/android/app/build.gradle.kts "versionName" \
    "$(sed -n 's/^ *versionName = "\(.*\)"/\1/p' Mobile/android/app/build.gradle.kts)" "$v"
  expect Mobile/android/app/build.gradle.kts "versionCode" \
    "$(sed -n 's/^ *versionCode = \([0-9]*\)/\1/p' Mobile/android/app/build.gradle.kts)" "$b"
  expect Apple/Scripts/make-project.py "VERSION" \
    "$(sed -n "s/^VERSION = '\(.*\)'/\1/p" Apple/Scripts/make-project.py)" "$v"
  expect Apple/Scripts/make-project.py "BUILD" \
    "$(sed -n "s/^BUILD = '\(.*\)'/\1/p" Apple/Scripts/make-project.py)" "$b"
  local pbx=Apple/Dolisty.xcodeproj/project.pbxproj
  expect $pbx "MARKETING_VERSION" \
    "$(sed -n 's/^[[:space:]]*MARKETING_VERSION = \(.*\);/\1/p' $pbx | sort -u | tr '\n' ' ' | sed 's/ $//')" "$v"
  expect $pbx "CURRENT_PROJECT_VERSION" \
    "$(sed -n 's/^[[:space:]]*CURRENT_PROJECT_VERSION = \(.*\);/\1/p' $pbx | sort -u | tr '\n' ' ' | sed 's/ $//')" "$b"
  if [ $bad -ne 0 ]; then
    echo "Run Scripts/version.sh set $v to put every place on $v." >&2; exit 1
  fi
  echo "$v"
}

set_version() {
  local old new="$1" ob nb
  [[ $new =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "not a major.minor.patch version: $new" >&2; exit 2; }
  old=$(current) nb=$(build_of "$new")
  # The [package] version (the first "version =" line) of each crate.
  sed -i "0,/^version = \".*\"/s//version = \"$new\"/" Native/Cargo.toml Mobile/core/Cargo.toml
  for pkg in dolisty dolisty-mobile; do
    for lock in Native/Cargo.lock Mobile/core/Cargo.lock; do
      sed -i "/^name = \"$pkg\"\$/{n;s/^version = \".*\"/version = \"$new\"/}" "$lock"
    done
  done
  sed -i -e "s/^\( *versionName = \)\".*\"/\1\"$new\"/" \
         -e "s/^\( *versionCode = \)[0-9]*/\1$nb/" Mobile/android/app/build.gradle.kts
  sed -i -e "s/^VERSION = '.*'/VERSION = '$new'/" \
         -e "s/^BUILD = '.*'/BUILD = '$nb'/" Apple/Scripts/make-project.py
  sed -i -e "s/^\([[:space:]]*MARKETING_VERSION = \).*;/\1$new;/" \
         -e "s/^\([[:space:]]*CURRENT_PROJECT_VERSION = \).*;/\1$nb;/" Apple/Dolisty.xcodeproj/project.pbxproj
  check > /dev/null
  echo "$old -> $new (build $nb)"
}

case "${1:-}" in
  "") current ;;
  check) check ;;
  set) set_version "${2:?usage: Scripts/version.sh set <major.minor.patch>}" ;;
  bump)
    IFS=. read -r ma mi pa <<< "$(current)"
    case "${2:-patch}" in
      patch) set_version "$ma.$mi.$((pa + 1))" ;;
      minor) set_version "$ma.$((mi + 1)).0" ;;
      major) set_version "$((ma + 1)).0.0" ;;
      *) echo "bump what? patch, minor or major" >&2; exit 2 ;;
    esac ;;
  *) sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
