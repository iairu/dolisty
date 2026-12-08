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

Only the newest `dolisty-v*` release gets security fixes. The legacy web and
Tauri apps (2DoListy) get fixes only for serious issues.

## Scope

* The desktop app (`Native/`), the phone apps (`Mobile/`), the web app (`Web/`)
  and the website (`website/`).
* Especially: the sync protocol (`Native/src/core/sync.rs`, `Native/src/net.rs`),
  the importers, attachment handling and the Ollama client.

Out of scope: problems that need an attacker who already controls your device
or user account, and the security of an Ollama server you point Dolisty at.

## How Dolisty protects your data

See [dolisty.vercel.app/trust](https://dolisty.vercel.app/trust) for the data
inventory, the privacy notice and an honest SOC 2 readiness report.
