#!/bin/bash

# iOS Build is Currently Disabled
# This script is kept for reference when iOS support is re-enabled

echo "⚠️  iOS Build Currently Disabled"
echo ""
echo "   iOS builds have been disabled in the pipeline."
echo "   The app now focuses on macOS and Web platforms only."
echo ""
echo "   To re-enable iOS support, you would need to:"
echo "   1. Restore iOS build jobs in .github/workflows/release.yml"
echo "   2. Re-add iOS entitlements to Apple/2DOListy/2DOListy.entitlements"
echo "   3. Restore iOS-specific build configurations in Xcode project"
echo ""

exit 1
