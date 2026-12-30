#!/usr/bin/env bash
# Pack the Dolisty MSI with its checksum and INSTALL.txt into the zip beside
# it. build-msi.sh does this; CI does it again once the MSI is signed.
#
#   packaging/windows/pack-zip.sh dist/Dolisty-<version>-x64.msi
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$(dirname "$1")"
msi="$(basename "$1")"
zip="${msi%-x64.msi}-windows-x64-msi.zip"
rm -f "$zip"
sha256sum "$msi" > SHA256SUMS.txt
zip -j -9 "$zip" "$msi" SHA256SUMS.txt "$here/INSTALL.txt"
echo "built $PWD/$zip"
