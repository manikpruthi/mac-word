# Releasing Mac-Word

**GitHub Actions only.** Run compilation, build-producing checks and tests, and packaging through the manually dispatched [Mac-Word arm64 build](https://github.com/manikpruthi/mac-word/actions/workflows/mac-word-build.yml) workflow. Releases target Apple Silicon only.

Do not run Cargo builds, tests, checks, Clippy, or `cargo xtask ci`, `./build.sh`, or `./package.sh` on the Mini or MacBook. Do not fall back to a local build if CI is unavailable or fails. Ask before making any local-build exception. Local smoke testing means installing and opening the downloaded CI artifact, not compiling it.

### Local build, when the owner asks for one

```bash
bash packaging/ci-fonts.sh ~/Library/Caches/MacWordBuildDeps/craft-fonts
```

```bash
bash packaging/ci-i18n.sh ~/Library/Caches/MacWordBuildDeps/craft-i18n
```

```bash
CRAFT_FONTS_DIR=~/Library/Caches/MacWordBuildDeps/craft-fonts CRAFT_I18N_DIR=~/Library/Caches/MacWordBuildDeps/craft-i18n CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 ./package.sh
```

`build.sh` signs with the personal certificate when the login keychain already holds it, so privacy
grants carry over from the installed app; otherwise it signs ad hoc, and macOS asks for them again.
`MACWORD_REQUIRE_PERSONAL_SIGN=1` stops instead of signing ad hoc. The script never creates or
imports a certificate. With warm dependencies a release build takes about three minutes on a
12-core Mac.

## Manual GitHub Actions build

Open [Mac-Word arm64 build](https://github.com/manikpruthi/mac-word/actions/workflows/mac-word-build.yml)
in GitHub Actions, select **Run workflow** on `main`, and open the resulting run. The CLI equivalent
is `gh workflow run mac-word-build.yml --ref main` with repository Actions write access.

The workflow runs these jobs at the same time:

- the steps of `cargo xtask ci`, split over four `ubuntu-24.04` runners: lint (formatting, Clippy,
  asset attribution, crate layering), interface tests, every other test, and the wasm check;
- native `wordcraft-fonts`, `wordcraft-engine` safe-save and `wordcraft` desktop tests on `macos-15`,
  optimised but without link-time optimisation, because those binaries are thrown away;
- the release DMG on another `macos-15` runner.

Compiled dependencies (not this repository's crates) are cached between runs. Before the split the
native tests alone took 78 of the macOS job's 115 minutes. A new dispatch of the same branch cancels
the one still running. `personal-sign` runs only after every other job has passed.

The packaging job runs `./package.sh` to build and package the Apple Silicon (`arm64`) release DMG, verifies single-architecture
`arm64` Mach-O binaries, ad-hoc code signatures, `hdiutil verify`, and `--version`, and uploads
`MacWord-<version>-macos-arm64` (containing `Mac-Word-<version>-macos-arm64.dmg` and its `.sha256`
checksum) with 7-day retention. To fit within the hosted `macos-15` runner's 7 GiB RAM and job
timeout without dropping tests, CI sets thin LTO and 16
codegen units for the packaged release (`CARGO_PROFILE_RELEASE_LTO=thin`,
`CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`). All jobs use the pinned Rust toolchain (`rust-toolchain.toml`),
`packaging/ci-fonts.sh`, and `packaging/ci-i18n.sh`. No signing or notarization secrets are used, and
no GitHub Release is published automatically.

Download `MacWord-<version>-macos-arm64` from **Artifacts** on the successful run, verify the
`.sha256` checksum, open the DMG, and drag **Mac-Word** to **Applications**. Because the app is
ad-hoc signed and not notarized, first launch requires right-click › **Open** (or Gatekeeper approval).

## Verify the downloaded app

Install and open the CI artifact on Apple Silicon for any manual UI checks. A failed run must be fixed and rerun on GitHub; it does not authorize a local build. Publishing a GitHub Release is a separate manual action.
