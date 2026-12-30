#!/usr/bin/env bash
# Look for known vulnerabilities in the packages Dolisty is built from: the
# Rust crates of the desktop and web app and of the phone core (RustSec
# advisories) and the npm packages of the legacy web app.
#
#   Scripts/package_scan.sh
#
# Needs cargo-audit (cargo install cargo-audit --locked) and npm. Fails when
# it finds one. If an advisory does not concern Dolisty, add its number to
# IGNORE below with the reason; prefer updating the package.
set -uo pipefail
cd "$(dirname "$0")/.."

IGNORE=(
)

args=()
for id in ${IGNORE[@]+"${IGNORE[@]}"}; do args+=(--ignore "$id"); done

failed=0
for lock in Native/Cargo.lock Mobile/core/Cargo.lock; do
  echo "== $lock"
  cargo audit --file "$lock" ${args[@]+"${args[@]}"} || failed=1
done
echo "== Web/package-lock.json"
(cd Web && npm audit --package-lock-only --audit-level=moderate) || failed=1

if [ "$failed" -ne 0 ]; then
  echo "::error::A package with a known vulnerability (see above), or the scan could not run. Update the package on develop."
fi
exit "$failed"
