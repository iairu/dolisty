# Dolisty website

The one-page promotional site for Dolisty. Plain HTML, CSS and a little JavaScript, no build step.

* `index.html`: the main page.
* `trust.html` (served at `/trust`): privacy notice for GDPR and CCPA, the data inventory, how to use your rights, and an honest SOC 2 readiness report. Update its "Last updated" date and the data inventory whenever the apps start handling data differently. Colours, type and the logo follow the Dolisty brand book (Tick Red `#E8321F`, Bricolage Grotesque, Instrument Sans, JetBrains Mono).
* `assets/shots/`: app screenshots in light and dark, taken from the `dolisty-screenshots` artifact of the Dolisty workflow (demo data, 1240 × 800). The page shows the dark ones when the visitor's system is in dark mode.
* `assets/og.png`: the link preview image.
* `assets/fonts/`: the three brand fonts, self-hosted so a visit sends nothing to Google (SIL Open Font License).
* `.well-known/security.txt`: where to report vulnerabilities.
* `vercel.json`: caching and security headers (HSTS, Content-Security-Policy on `/` and `/trust`, Permissions-Policy). Add any new external host the pages call to `connect-src`.

The download buttons ask the GitHub API for the newest release whose tag starts with `dolisty-v` and link straight to its `.msi`, `.zip`, `.AppImage` and `.deb`. Until such a release exists they point to the releases page.

Preview locally with any static server, for example `python3 -m http.server -d website`.

Deploy: a Vercel project with **Root Directory** set to `website` and **Framework Preset** set to Other. No build command or output directory is needed.
