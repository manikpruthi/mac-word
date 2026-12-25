#!/bin/bash
# Builds "Mac-Word.app" for Apple Silicon (arm64) into $HOME/Library/Caches/MacWordBuild.
# Usage: ./build.sh [debug|release]  (default: debug)
# Signs with the personal certificate when the keychain already holds it, so privacy grants
# survive an update; ad-hoc otherwise. MACWORD_REQUIRE_PERSONAL_SIGN=1 refuses the ad-hoc build.
set -euo pipefail
cd "$(dirname "$0")"

APP_NAME="Mac-Word"
APP_EXECUTABLE="Mac-Word"
BUNDLE_ID="com.manikpruthi.mac-word"
BUILD_DIR="${MACWORD_BUILD_DIR:-$HOME/Library/Caches/MacWordBuild}"
APP="$BUILD_DIR/$APP_NAME.app"
MODE="${1:-debug}"

if [ "$MODE" = "release" ] || [ "$MODE" = "--release" ]; then
    PROFILE_ARGS=(--release)
    PROFILE_DIR="release"
else
    PROFILE_ARGS=()
    PROFILE_DIR="debug"
fi

VERSION="$(awk '/^\[/ { p = ($0 == "[workspace.package]"); next } p && $1 == "version" { gsub(/[" ]/, "", $3); print $3; exit }' Cargo.toml)"
SHORT_VERSION="${VERSION%%-*}"
export MACOSX_DEPLOYMENT_TARGET=11.0
export MACWORD_BUILD_SHA="${MACWORD_BUILD_SHA:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}"
export MACWORD_BUILD_DATE="${MACWORD_BUILD_DATE:-$(date -u +%Y-%m-%d)}"
if [ -z "${CRAFT_I18N_DIR:-}" ] && [ -d "../craft-i18n/language-data" ]; then
    export CRAFT_I18N_DIR="$(cd ../craft-i18n && pwd)"
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$BUILD_DIR/target}"

# The certificate the installed app is signed with. Only its public fingerprint is here.
SIGN_SHA1="B5A7080245F1506326A1C2E6323612DA91B01575"
if security find-identity -p codesigning | grep -Fq "$SIGN_SHA1"; then
    SIGN_IDENTITY="$SIGN_SHA1"
    REQUIREMENT="identifier \"$BUNDLE_ID\" and certificate leaf = H\"$SIGN_SHA1\""
elif [ "${MACWORD_REQUIRE_PERSONAL_SIGN:-0}" = 1 ]; then
    echo "The personal signing certificate ($SIGN_SHA1) is not in the keychain" >&2
    exit 1
else
    SIGN_IDENTITY="-"
    REQUIREMENT="identifier \"$BUNDLE_ID\""
fi

TARGET=aarch64-apple-darwin
rustup target list --installed | grep -qx "$TARGET" || rustup target add "$TARGET"

echo "Compiling $APP_NAME $VERSION for $TARGET ($MODE)…"
# One at a time: built together, the command line's dependency features would reach the app.
cargo build --locked ${PROFILE_ARGS[@]+"${PROFILE_ARGS[@]}"} -p wordcraft --target "$TARGET"
cargo build --locked ${PROFILE_ARGS[@]+"${PROFILE_ARGS[@]}"} -p wordcraft-cli --target "$TARGET"

BIN_DIR="$CARGO_TARGET_DIR/$TARGET/$PROFILE_DIR"
for bin in "$BIN_DIR/wordcraft" "$BIN_DIR/wordcraft-cli"; do
    architectures="$(lipo -archs "$bin")"
    if [ "$architectures" != arm64 ]; then
        echo "Expected arm64 for $bin, found $architectures" >&2
        exit 1
    fi
    echo "$bin: $architectures"
done

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN_DIR/wordcraft" "$APP/Contents/MacOS/$APP_EXECUTABLE"
cp "$BIN_DIR/wordcraft-cli" "$BUILD_DIR/mac-word-cli"

cp assets/app-icon/mac-word.icns "$APP/Contents/Resources/$APP_EXECUTABLE.icns"
cp assets/app-icon/Assets.car "$APP/Contents/Resources/Assets.car"
cp NOTICE ATTRIBUTION.md LICENSE-MIT LICENSE-APACHE "$APP/Contents/Resources/"
if [ -n "${CRAFT_FONTS_DIR:-}" ]; then
    for license in "$CRAFT_FONTS_DIR"/fonts/*/OFL.txt; do
        if [ -f "$license" ]; then
            family="$(basename "$(dirname "$license")")"
            cp "$license" "$APP/Contents/Resources/OFL-$family.txt"
        fi
    done
fi
sed -e "s/@VERSION@/$VERSION/g" -e "s/@SHORT_VERSION@/$SHORT_VERSION/g" -e "s/@BUILD_SHA@/$MACWORD_BUILD_SHA/g" \
    packaging/macos/Info.plist.in >"$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleExecutable $APP_EXECUTABLE" -c "Set :CFBundleIconFile $APP_EXECUTABLE" "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist" >/dev/null
printf 'APPL????' >"$APP/Contents/PkgInfo"

# A source file copied in can carry extended attributes, which codesign --strict rejects.
xattr -cr "$APP"
codesign --force --sign "$SIGN_IDENTITY" --timestamp=none --options runtime --entitlements packaging/macos/entitlements.plist \
    --requirements "=designated => $REQUIREMENT" "$APP"
codesign --force --sign "$SIGN_IDENTITY" --timestamp=none "$BUILD_DIR/mac-word-cli"
codesign --verify --strict "$APP"
codesign --verify --strict "$BUILD_DIR/mac-word-cli"

touch "$BUILD_DIR/.metadata_never_index"
echo "Built $APP (signed with: $SIGN_IDENTITY)"
