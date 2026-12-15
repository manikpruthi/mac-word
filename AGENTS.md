# Mac-Word workspace

**GitHub Actions only.** Run compilation, build-producing checks and tests, and packaging through the manually dispatched [Mac-Word arm64 build](https://github.com/manikpruthi/mac-word/actions/workflows/mac-word-build.yml) workflow. Releases target Apple Silicon only.

Do not run Cargo builds, tests, checks, Clippy, or `cargo xtask ci`, `./build.sh`, or `./package.sh` on the Mini or MacBook. Do not fall back to a local build if CI is unavailable or fails. Ask before making any local-build exception. Local smoke testing means installing and opening the downloaded CI artifact, not compiling it.

Dispatch the workflow manually and wait for it to pass. Download `MacWord-<version>-macos-arm64` from **Artifacts** within seven days. Verify the DMG against its included SHA-256 checksum before installing. See [the build and release guide](docs/releasing.md). Do not publish a GitHub Release as part of the build.
