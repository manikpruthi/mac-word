#!/bin/bash
# Regenerate the layered icon for macOS 26 and later with full Xcode.
set -euo pipefail
cd "$(dirname "$0")/../.."

icon_dir=assets/app-icon
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

xcrun actool "$icon_dir/MacWordIcon.icon" --compile "$stage" \
    --platform macosx --target-device mac --minimum-deployment-target 26.0 \
    --app-icon MacWordIcon --output-partial-info-plist "$stage/Info.plist" \
    --errors --warnings --output-format human-readable-text
test -s "$stage/Assets.car"
cp "$stage/Assets.car" "$icon_dir/Assets.car"
