# Releasing Mac-Word

## Manual GitHub Actions build

Open [Mac-Word arm64 build](https://github.com/manikpruthi/mac-word/actions/workflows/mac-word-build.yml)
in GitHub Actions, select **Run workflow** on `main`, and open the resulting run. The CLI equivalent
is `gh workflow run mac-word-build.yml --ref main` with repository Actions write access.

The workflow runs `cargo xtask ci` on `ubuntu-24.04` (formatting, Clippy, workspace tests,
i18n/language checks, asset attribution, crate layering, and wasm check). In parallel, `macos-15`
runs native `wordcraft-fonts`, `wordcraft-engine` safe-save, and `wordcraft` desktop tests, runs
`./package.sh` to build and package the Apple Silicon (`arm64`) release DMG, verifies single-architecture
`arm64` Mach-O binaries, ad-hoc code signatures, `hdiutil verify`, and `--version`, and uploads
`MacWord-<version>-macos-arm64` (containing `Mac-Word-<version>-macos-arm64.dmg` and its `.sha256`
checksum) with 7-day retention. To fit within the hosted `macos-15` runner's 7 GiB RAM and job
timeout without dropping tests or caching the Rust `target/` directory, CI sets thin LTO and 16
codegen units for its release/bench profile (`CARGO_PROFILE_RELEASE_LTO=thin`,
`CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`); local `./package.sh` builds keep `Cargo.toml`'s
`lto = "fat"` release settings. Both jobs use the pinned Rust toolchain (`rust-toolchain.toml`),
`packaging/ci-fonts.sh`, and `packaging/ci-i18n.sh`. No signing or notarization secrets are used, and
no GitHub Release is published automatically.

Download `MacWord-<version>-macos-arm64` from **Artifacts** on the successful run, verify the
`.sha256` checksum, open the DMG, and drag **Mac-Word** to **Applications**. Because the app is
ad-hoc signed and not notarized, first launch requires right-click › **Open** (or Gatekeeper approval).

## Local validation and DMG

For the workspace checks, install Rust via `rustup` and use the pinned toolchain, fonts, and
language data:

```sh
rustup component add rustfmt clippy
rustup target add wasm32-unknown-unknown
export CRAFT_FONTS_DIR="$(mktemp -d)"
export CRAFT_I18N_DIR="$(mktemp -d)"
bash packaging/ci-fonts.sh "$CRAFT_FONTS_DIR"
bash packaging/ci-i18n.sh "$CRAFT_I18N_DIR"
export CRAFT_FONTS_REQUIRED=1
export CRAFT_I18N_REQUIRED=1
cargo xtask ci
```

Note: on macOS, `LastResort.otf` maps Plane 4, so the `strict_export` and `wordcraft-cli` strict
tests that probe uncovered Plane 4 characters skip only when `CRAFT_FONTS_DIR` is unset and pass on
Linux (`ubuntu-24.04`).

For a local Apple Silicon release build on a Mac with Xcode Command Line Tools:

1. Bump the version if needed: `cargo xtask version set <version>` (the single source of truth is
   `[workspace.package] version` in `Cargo.toml`).
2. Run `./package.sh`. It runs `./build.sh release` (Apple Silicon `arm64`, ad-hoc signed) and writes
   `release/Mac-Word-<version>-macos-arm64.dmg` with an `Applications` link.
3. Open the DMG, install **Mac-Word**, and smoke-test interactively on a real Mac (window launch,
   Metal rendering, opening/saving `.docx`, **Insert › Screenshot** permission prompt, and Menu/Finder
   Open With).
4. Publishing a GitHub Release is a separate manual action after local verification.

The scripts under `packaging/` for Windows, Linux and FreeBSD are inherited from upstream WordCraft
and are not part of Mac-Word releases.
