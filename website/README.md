# Dolisty website

The one-page promotional site for Dolisty. Plain HTML, CSS and a little JavaScript, no build step.

* `index.html`: the whole page. Colours, type and the logo follow the Dolisty brand book (Tick Red `#E8321F`, Bricolage Grotesque, Instrument Sans, JetBrains Mono).
* `assets/shots/`: app screenshots in light and dark, taken from the `dolisty-screenshots` artifact of the Dolisty workflow (demo data, 1240 × 800). The page shows the dark ones when the visitor's system is in dark mode.
* `assets/og.png`: the link preview image.
* `vercel.json`: caching and security headers.

The download buttons ask the GitHub API for the newest release whose tag starts with `dolisty-v` and link straight to its `.msi`, `.zip`, `.AppImage` and `.deb`. Until such a release exists they point to the releases page.

Preview locally with any static server, for example `python3 -m http.server -d website`.

Deploy: a Vercel project with **Root Directory** set to `website` and **Framework Preset** set to Other. No build command or output directory is needed.
