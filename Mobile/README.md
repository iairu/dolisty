# Dolisty for phones

Native apps for Android (Kotlin, Jetpack Compose) and iPhone (SwiftUI) on
top of the desktop app's own Rust code. Everything that is not a screen
comes from `Native/`: the data file, quick add (`Call Anna tomorrow 9am p1
#Work`), repeat rules, reminders, translations and Wi-Fi sync. `core/` wraps
it for the phones with [UniFFI](https://mozilla.github.io/uniffi-rs/), which
writes the Kotlin and Swift bindings.

```
Mobile/
  core/       Rust: the phone API over Native/ (cargo test runs its tests)
  android/    Android Studio / Gradle project
  ios/        XcodeGen project (project.yml) and the SwiftUI app
  strings/    the phones' own texts (en.json) -> strings.xml and Localizable.xcstrings
```

## What the apps do

* Lists: Inbox, Today, Upcoming, Someday, Logbook, projects, saved filters and
  tags, with subtasks, search, swipe to complete or delete.
* Quick add with a live preview of what it reads, and a task screen for the
  date and time, repeat, priority, project, tags, reminders, place, Someday
  and subtasks.
* **Reminders** that come with the app closed: the coming two weeks of
  reminders are handed to the system (Android alarms, iOS scheduled
  notifications), with a Done button.
* **Location reminders**: "remind me when I arrive at / leave a place". The
  app asks for location access only when the first one is set. Android
  watches places with the system location service (no Google Play services
  needed) and asks for "Allow all the time" so reminders come with the app
  closed. iOS needs only "While using the app": iOS itself watches the
  place and delivers the reminder. The desktop keeps and shows location
  reminders but cannot fire them.
* **Voice capture**, recognised on the phone: the microphone button turns
  speech into quick-add text ("priority one" becomes `p1`, "9 a.m."
  becomes `9am`). Android uses its on-device recogniser where the phone has
  one, otherwise the system recogniser asked to stay offline. iOS uses
  on-device recognition only, and says so when the language has no
  on-device model.
* **Sync with the desktop app over Wi-Fi**: same pairing code, same
  encrypted protocol. Android finds computers by itself; an iPhone cannot
  send broadcasts without a special Apple entitlement, so type the
  computer's address (the desktop's Settings → Sync shows it) under
  Computers. Sync runs while the app is open.
* Settings, JSON backup export and import, karma.
* The interface in every language of `i18n/`, following the phone's
  language. The phone texts are part of the shared catalogs
  (`python3 Scripts/i18n.py` lists them in `i18n/en.json`); run
  `python3 Mobile/strings/generate.py` (the Android build and the iOS workflow run it) to write `strings.xml` and `Localizable.xcstrings`.

## Installing

Every push builds both apps on GitHub Actions ([mobile.yml](../.github/workflows/mobile.yml));
download them from the run's artifacts, or from a `dolisty-v*` release.

### iPhone without a Mac

The workflow builds an unsigned `Dolisty-ios-unsigned.ipa`. iOS only runs
signed apps, so sign it with your own Apple ID while installing it, from
Windows:

1. Install [Sideloadly](https://sideloadly.io/) on Windows (it also asks for
   the iTunes and iCloud apps from Apple's site, not the Microsoft Store
   versions).
2. Connect the iPhone by cable, trust the computer, and drag the .ipa into
   Sideloadly. Sign in with your Apple ID.
3. On the iPhone, turn on Settings → Privacy & Security → Developer Mode
   (iOS 16 and later), and trust your Apple ID under Settings → General →
   VPN & Device Management.

With a free Apple ID the app has to be refreshed every 7 days (Sideloadly
can do that over Wi-Fi), and at most 3 such apps can be installed at once.
A paid Apple Developer account ($99 a year) lifts both limits and allows
TestFlight; with one, add its signing secrets to the workflow.

### Android

Install `Dolisty-android.apk` on any Android 8 or newer phone (allow
installing from your browser or file manager when asked). Windows Subsystem
for Android is no longer supported by Microsoft, so to try it on a computer
use the emulator of [Android Studio](https://developer.android.com/studio)
instead: drag the APK onto the running emulator.

CI builds are signed with a throwaway key, so a new build may need the old
one uninstalled first. Set `DOLISTY_KEYSTORE`, `DOLISTY_KEYSTORE_PASSWORD`,
`DOLISTY_KEY_ALIAS` and `DOLISTY_KEY_PASSWORD` to sign with your own.

## Building

Android (any OS): the Android SDK and NDK, Rust with
`rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`
and `cargo install cargo-ndk`. Then open `Mobile/android` in Android Studio,
or:

```sh
cd Mobile/android
./gradlew assembleDebug          # builds the Rust core first
DOLISTY_ABIS=x86_64 ./gradlew connectedDebugAndroidTest   # on an emulator
```

iPhone (a Mac with Xcode 16 or newer):

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
Mobile/build-ios-core.sh         # Rust core -> ios/Frameworks/DolistyCore.xcframework
brew install xcodegen && (cd Mobile/ios && xcodegen)
open Mobile/ios/Dolisty.xcodeproj
```

The Rust core alone: `cd Mobile/core && cargo test`.

## Later

Sharing lists with other people's accounts is left for later; it needs a
way to reach people outside your own network, which Dolisty does not have
yet.
