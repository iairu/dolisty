#!/usr/bin/env node
// Vercel "Ignored Build Step" for the dolisty.app project (website/vercel.json
// runs it as `node ../Scripts/vercel_ignore_build.mjs` from website/).
//
// Vercel skips the deployment when this exits 0 and builds it when it exits 1.
// Only two kinds of deployment are built:
//   * production: pushes to master (the develop -> master release merges and
//     the website job's follow-up commits);
//   * previews of a feature branch that has an open pull request into develop.
// Everything else is skipped: pushes to develop (vercel.json also turns Git
// deployments off for it), develop -> master release pull requests, pushed
// branches with no pull request yet and pull requests into any other branch. Vercel does not deploy again when a pull request is opened later,
// so push once more after opening it to get a preview.
//
// The pull request's base branch is read from the GitHub API (the repository
// is public; set GITHUB_TOKEN in the Vercel project to avoid the anonymous
// rate limit). When the API can't be reached, a deployment Vercel tied to a
// pull request is built and one without is skipped.

const TARGET = "develop";
const env = process.env;
const ref = env.VERCEL_GIT_COMMIT_REF || "";
const prId = env.VERCEL_GIT_PULL_REQUEST_ID || "";
const owner = env.VERCEL_GIT_REPO_OWNER || "iairu";
const repo = env.VERCEL_GIT_REPO_SLUG || "dolisty";

const build = (why) => { console.log(`Building: ${why}`); process.exit(1); };
const skip = (why) => { console.log(`Skipping: ${why}`); process.exit(0); };

if (env.VERCEL_ENV === "production") build(`production deployment of ${ref}`);
if (!env.VERCEL_GIT_PROVIDER) build("not a Git deployment (CLI or deploy hook)");
// develop and master only ever get previews as the head of a release PR.
if (ref === "develop" || ref === "master") skip(`${ref} gets no preview deployments`);

async function gh(path) {
  const headers = { Accept: "application/vnd.github+json", "User-Agent": "vercel-ignore-build" };
  if (env.GITHUB_TOKEN) headers.Authorization = `Bearer ${env.GITHUB_TOKEN}`;
  const res = await fetch(`https://api.github.com/repos/${owner}/${repo}/${path}`, {
    headers,
    signal: AbortSignal.timeout(10000),
  });
  if (!res.ok) throw new Error(`GitHub API ${res.status} for ${path}`);
  return res.json();
}

try {
  if (prId) {
    const pr = await gh(`pulls/${encodeURIComponent(prId)}`);
    if (pr.base.ref === TARGET) build(`PR #${prId} ${pr.head.ref} -> ${pr.base.ref}`);
  }
  // The branch may have been pushed before its PR was opened, or Vercel may
  // have tied it to a PR into another branch: look for any open PR from it.
  const prs = await gh(`pulls?state=open&per_page=100&head=${encodeURIComponent(`${owner}:${ref}`)}`);
  const hit = prs.find((p) => p.base.ref === TARGET);
  if (hit) build(`PR #${hit.number} ${ref} -> ${hit.base.ref}`);
  skip(`${ref} has no open pull request into ${TARGET}`);
} catch (err) {
  if (prId) build(`could not check PR #${prId} (${err.message}); building since it is a pull request`);
  skip(`could not look up pull requests for ${ref} (${err.message})`);
}
