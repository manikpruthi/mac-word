# Mac-Word workspace

- Run `cargo xtask ci` for portable checks. Use the Rust version in `rust-toolchain.toml`, the pinned
  fonts from `bash packaging/ci-fonts.sh <directory>`, and the pinned language data from
  `bash packaging/ci-i18n.sh <directory>`. Set `CRAFT_FONTS_DIR` and `CRAFT_I18N_DIR` to those
  absolute paths with `CRAFT_FONTS_REQUIRED=1` and `CRAFT_I18N_REQUIRED=1` for full coverage. See
  [the build and release guide](docs/releasing.md).
- The **Mac-Word arm64 build** workflow runs only by manual dispatch from GitHub Actions or
  `gh workflow run mac-word-build.yml --ref main`. It runs `cargo xtask ci` on `ubuntu-24.04` and
  runs native font, file-save, and desktop tests plus the arm64 release build and DMG packaging on
  Apple Silicon `macos-15`. The DMG and its `.sha256` checksum are uploaded under **Artifacts** on
  the successful run as `MacWord-<version>-macos-arm64` for seven days.
- Build the local arm64 DMG with `./package.sh` on an Apple Silicon Mac, or `./build.sh` for a local
  debug app. Keep interactive macOS UI checks and any GitHub Release publication manual.
