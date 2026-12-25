#!/usr/bin/env bash
# Fetch the reviewed craft-i18n checkout pinned in craft-i18n.rev.
set -euo pipefail

destination="${1:?Supply a directory for the pinned language data}"
root="$(cd "$(dirname "$0")/.." && pwd)"
revision="$(tr -d '[:space:]' < "$root/craft-i18n.rev")"
expected_revision=02f5956811881daad9ea25c87501671b1e140a97
if [ "$revision" != "$expected_revision" ]; then
    echo "Expected craft-i18n.rev $expected_revision, found $revision" >&2
    exit 1
fi
sha256=5af421ef9e710711cbc82fd835d98943ece08ceb9b486a9d67068fd5e971c090
archive="$(mktemp)"
trap 'rm -f "$archive"' EXIT

curl --fail --silent --show-error --location --retry 3 \
    "https://codeload.github.com/storytold/craft-i18n/tar.gz/$revision" -o "$archive"
printf '%s  %s\n' "$sha256" "$archive" | shasum -a 256 -c -
mkdir -p "$destination"
tar -xzf "$archive" --strip-components=1 -C "$destination"
