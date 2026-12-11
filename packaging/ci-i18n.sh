#!/usr/bin/env bash
# Fetch the reviewed craft-i18n checkout pinned in craft-i18n.rev.
set -euo pipefail

destination="${1:?Supply a directory for the pinned language data}"
root="$(cd "$(dirname "$0")/.." && pwd)"
revision="$(tr -d '[:space:]' < "$root/craft-i18n.rev")"
expected_revision=e56d26244bbac099bfd42e23fb12f78a4be418a7
if [ "$revision" != "$expected_revision" ]; then
    echo "Expected craft-i18n.rev $expected_revision, found $revision" >&2
    exit 1
fi
sha256=5f02e8f1380ab5a6ced4b61c04509d9cccfcdfe5805edcb16b23992d90769814
archive="$(mktemp)"
trap 'rm -f "$archive"' EXIT

curl --fail --silent --show-error --location --retry 3 \
    "https://codeload.github.com/storytold/craft-i18n/tar.gz/$revision" -o "$archive"
printf '%s  %s\n' "$sha256" "$archive" | shasum -a 256 -c -
mkdir -p "$destination"
tar -xzf "$archive" --strip-components=1 -C "$destination"
