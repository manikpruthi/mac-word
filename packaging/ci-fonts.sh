#!/usr/bin/env bash
# Fetch the reviewed craft-fonts checkout used for full glyph-coverage builds and tests.
set -euo pipefail

destination="${1:?Supply a directory for the pinned fonts}"
revision=24784f1552471dad877558495d2f3acfc50430c5
sha256=7e3f036238f9be9f11aa886b4ae067915a9d3d7fc34a9edef459c4371d0f365c
archive="$(mktemp)"
trap 'rm -f "$archive"' EXIT

curl --fail --silent --show-error --location --retry 3 \
    "https://codeload.github.com/storytold/craft-fonts/tar.gz/$revision" -o "$archive"
printf '%s  %s\n' "$sha256" "$archive" | shasum -a 256 -c -
mkdir -p "$destination"
tar -xzf "$archive" --strip-components=1 -C "$destination"
