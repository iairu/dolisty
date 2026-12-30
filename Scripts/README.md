# Scripts

Helper scripts for the Dolisty apps, the website and the legacy Svelte web app.
Each script explains its options in the comment at its top.

| Script | What it does |
|--------|--------------|
| `version.sh` | Prints, checks or bumps the app version in every place it is written |
| `../Native/bench/speed.py` | Measures the desktop app with 10,000 tasks, against limits or another build |
| `package_scan.sh` | Looks for known vulnerabilities in the crates and npm packages Dolisty uses |
| `package_extension.sh` | Packs the Send to Dolisty browser extension (`Extension/`) into a zip with the app's version |
| `release_dolisty.sh` | Builds the Dolisty installers locally and publishes them as a GitHub release |
| `build_web_app.sh` | Builds the WebAssembly app (`Native/`) into `website/app` |
| `test.py` | Runs the tests, goes on after failures and crashes, lists them all; `--failed` runs only those again |
| `sign_release.ps1` | Signs a release with the key only the maintainer has (see `docs/RELEASING.md`) |
| `release_downloads.mjs` | Puts the download links on top of a release's notes and completes its checksums |
| `winget_manifest.mjs` | Writes the winget manifest of a release |
| `i18n.py` | Keeps the translation catalogs in `i18n/` in step with the code |
| `website_docs.mjs` | Builds the documentation at dolisty.app/docs from `docs/` |
| `website_seo.mjs` | Builds the comparison pages, JSON-LD, 404 page and sitemap of dolisty.app |
| `website_og.mjs` | Renders the link preview images and the GitHub social preview |
| `website_release_links.mjs` | Points dolisty.app's download links at a GitHub release |
| `vercel_ignore_build.mjs` | Vercel's "Ignored Build Step" for dolisty.app |
| `build_web.sh` | Builds the legacy Svelte web app (`Web/`) into `Web/dist/` |
| `launch_web.sh` | Runs the legacy Svelte web app with the Vite dev server |
| `clean_svelte_cache.sh` | Removes the legacy web app's build output and caches |
