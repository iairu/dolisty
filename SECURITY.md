# Security policy

## Reporting a vulnerability

Please report security problems **privately** through GitHub's
[private vulnerability reporting](https://github.com/iairu/dolisty/security/advisories/new),
not in a public issue.

* We reply within 7 days.
* We aim to ship a fix for a confirmed serious issue within 30 days, and tell
  you before it is published.
* We credit you in the advisory and release notes if you want.

Useful details: the Dolisty version (Settings → About), your operating system,
steps to reproduce and what an attacker could gain.

## Supported versions

Only the newest `dolisty-v*` release gets security fixes. The legacy web app
(2DoListy) gets fixes only for serious issues.

## Scope

* The desktop app (`Native/`), the phone apps (`Mobile/`), the web app (`Web/`)
  and the website (`website/`).
* Especially: the sync protocol (`Native/src/core/sync.rs`, `Native/src/net.rs`),
  the importers, attachment handling and the Ollama client.

Out of scope: problems that need an attacker who already controls your device
or user account, and the security of an Ollama server you point Dolisty at.

## Checks before a release

* `Scripts/package_scan.sh` looks for known vulnerabilities in the packages
  Dolisty is built from. It runs on every release pull request, and a finding
  stops the release.
* CodeQL looks for security mistakes in the code (Security > Code scanning).
* `Native/tests/damaged.rs` breaks exports, emails, calendars, pictures and
  backups at random and reads them. Nothing may crash.
* Every GitHub action is named by its commit, so a moved tag changes nothing.

## How Dolisty protects your data

See [dolisty.app/trust](https://dolisty.app/trust) for the data
inventory, the privacy notice and an honest SOC 2 readiness report.
