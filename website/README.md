# Dolisty website

The promotional site for Dolisty at https://dolisty.app. Plain HTML, CSS and a little JavaScript, no build step on Vercel.

* `index.html`: the main page.
* `trust.html` (served at `/trust`): privacy notice for GDPR and CCPA, the data inventory, how to use your rights, and an honest SOC 2 readiness report. Update its "Last updated" date and the data inventory whenever the apps start handling data differently. Colours, type and the logo follow the Dolisty brand book (Tick Red `#E8321F`, Bricolage Grotesque, Instrument Sans, JetBrains Mono).
* `vs/*.html` (served at `/vs/todoist`, `/vs/ticktick`, `/vs/microsoft-to-do`, `/vs/things-3`, `/vs/any-do`): one comparison page per app. Generated, do not edit by hand.
* `feature-gaps.html` (served at `/feature-gaps`): the feature research comparing Dolisty with ten to-do and notes apps, ported from the "Dolisty feature gaps" report with its own styling (Hanken Grotesk, self-hosted in `assets/fonts/`) and the site header on top. Update its data arrays (`D` and `G`) when features ship.
* `letters/not-the-best.html` and `letters/take-our-code.html` (served at `/letters/...`): two open letters to other to-do app makers, linked from the Letters section of the home page.
* `brand.html` (served at `/brand`): the brand book: logo, colour, type, interface and voice. `assets/brand/` holds the original logo shown in its first chapter.
* `404.html`: the not-found page (generated).
* `sitemap.xml` (generated), `robots.txt` and `llms.txt` (a plain summary for AI search tools).
* `assets/site.css`: shared styles for the subpages.
* `assets/shots/`: app screenshots in light and dark, taken from the `dolisty-screenshots` artifact of the Dolisty workflow (demo data, 1240 × 800). The page shows the dark ones when the visitor's system is in dark mode.
* `assets/og.png` and `assets/og/*.png`: the link preview images (1200 × 630), one per page. Regenerate them with `node Scripts/website_og.mjs` after a score, version or headline changes; it also writes `_Assets/github-social-preview.png` for the repository's social preview.
* `assets/video/`: the intro video and the Dropbox sync how-to (H.264 MP4, no sound, with a WebP poster each), shown in the Watch section of the home page. The masters are 1080p; these copies are re-encoded for the web.
* Icons: `favicon.ico`, `apple-touch-icon.png` (also under `assets/`, and `apple-touch-icon-precomposed.png` for older iPhones) and `assets/icon-512.png` use the glass home-screen icon described in the brand book; the flat `assets/icon.svg` stays the browser tab icon. The web app's copies live in `Native/web/` (sources for `trunk build`) and `app/` (the built output). Keep both in step.
* `assets/fonts/`: the three brand fonts, self-hosted so a visit sends nothing to Google (SIL Open Font License).
* `.well-known/security.txt`: where to report vulnerabilities.
* `vercel.json`: caching and security headers (HSTS, Content-Security-Policy on every page, Permissions-Policy), and a permanent redirect from `dolisty.vercel.app` to `dolisty.app`. Add any new external host the pages call to `connect-src`, and give a new page its own CSP entry.

The download buttons ask the GitHub API for the newest release whose tag starts with `dolisty-v` (exactly `dolisty-v<major>.<minor>.<patch>`; a commit-suffixed tag such as `dolisty-v0.5.5-613fbc9` is ignored) and link straight to its `.msi`, `.zip`, `.AppImage`, `.deb`, `.apk`, `.dmg` and `.ipa`, so a new release needs no edit here. The links written in the HTML (what visitors see without JavaScript, and what the JSON-LD version is read from) are kept current by CI: after every release, the `website` job in `.github/workflows/builds.yml` runs `node Scripts/website_release_links.mjs <tag>` and `node Scripts/website_seo.mjs` and commits the result to master. A platform missing from that release keeps its older link. To do it by hand, run the same two commands (with no tag, the first takes the newest release).

Preview locally with any static server, for example `python3 -m http.server -d website`.

Deploy: a Vercel project with **Root Directory** set to `website` and **Framework Preset** set to Other. No build command or output directory is needed.

Vercel builds only production (pushes to master) and previews of branches with an open pull request into `develop` or `master`. `vercel.json` sets `ignoreCommand` to `Scripts/vercel_ignore_build.mjs`, which asks the GitHub API for the branch's open pull requests and skips every other deployment; Dependabot branches are not deployed at all. Vercel does not deploy again when a pull request is opened, so push once more after opening one to get a preview.

## SEO

The comparison data lives in `feature-gaps.html` (its `APPS` and `D` arrays); the script copies the rows for the home page's six apps into `CMP` in `index.html`, so both pages show the same percentages, and writes the whole comparison into the repository's `README.md` (between `<!--GAPS-->` markers). Do not edit `CMP` by hand. The FAQ on the home page is the source of truth for the FAQ. After changing either, run

```
node Scripts/website_seo.mjs
```

It prerenders the comparison table into `index.html` (so it reads without JavaScript), rewrites the JSON-LD block (Organization, WebSite, SoftwareApplication, WebApplication, SoftwareSourceCode, FAQPage), regenerates `vs/*.html`, `404.html` and `sitemap.xml`, and prints the scores. Commit the results.

It also writes the JSON-LD for the hand-written pages (`feature-gaps`, the letters, `trust`: WebPage, BreadcrumbList and Article) from each page's own title, description, canonical URL and `og:image`, so edit those in the page and run the script. Dates come from git: `datePublished` is the commit that added the file and `dateModified` and the sitemap's `lastmod` are its last commit (today while it has uncommitted changes), so run it just before committing.

Every page has a unique title and description, a canonical URL on dolisty.app, Open Graph and Twitter cards, and one `h1`. Keep titles under about 60 characters and descriptions under about 160. URLs have no trailing slash (`vercel.json` redirects one away) except `/app/`, which needs it for the web app's scope. The site is English only, so `hreflang` lists `en` and `x-default`; add per-language URLs if the site is ever translated.
