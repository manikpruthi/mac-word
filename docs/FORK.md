# Mac-Word fork notes

Mac-Word is a fork of [storytold/wordcraft](https://github.com/storytold/wordcraft), originally
forked from `ae5c65b9dd11faf359ce039a2a487e57e3d824a2` (2026-11-03) and updated with upstream
changes through commit `18b29644b` (2026-12-25, WordCraft 0.22.0), released here as version **1.0.0**. The upstream
remote is `upstream`; no changes are pushed back to it.

## How Mac-Word was assembled

Two AI-made forks of WordCraft at the same upstream commit were compared on 2026-11-03:

| Fork | Score | Strengths | Weaknesses |
|---|---:|---|---|
| `DeepSeek-Word` | 7/10 | Measured memory work with a benchmark script; font-catalog cache; Arrange All, Side by Side, Synchronous Scrolling, Insert › Screenshot; full README and fork docs; built and ran | Synchronous Scrolling fought itself with documents of different lengths; About dropped the dictionary licence texts; a hard-coded author name in every saved document; a 24 MB picture cache that re-decoded photos on every re-render |
| `Alpha-Word` | 5/10 | Thorough rebrand across all packaging; robust tests on machines without the language data or with a French dictionary; `xattr -cr` before signing; Arrange All | No measurements (mimalloc added on an unmeasured claim); env vars renamed without the old names; README's icon is an `.icns` in an `<img>` (doesn't render on GitHub); one screenshot; not yet built |

`mac-word` started from `DeepSeek-Word`, took `Alpha-Word`'s test fixes and signing fix, then
fixed the bugs above and cut GPU memory (see [memory.md](memory.md)).

## Identity changes

| Area | Upstream | Mac-Word |
|---|---|---|
| Product name | WordCraft | Mac-Word |
| Version | 0.22.0 | 1.0.0 |
| Bundle id | `ai.storyteller.wordcraft` | `com.manikpruthi.mac-word` |
| Executable | `WordCraft` (`wordcraft`) | `Mac-Word` (`wordcraft` package, packaged binary renamed) |
| CLI | `wordcraft-cli` | `mac-word-cli` (packaged rename; package name unchanged) |
| Settings | `~/Library/Application Support/WordCraft` | `~/Library/Application Support/Mac-Word` |
| Logs | `logs/wordcraft.log` | `logs/mac-word.log` |
| About | contributor and model tabs, upstream links | Single Mac-Word page with “From Manik Pruthi”, version and licence |
| Default comment/track-changes author | WordCraft User | The macOS account's full name (`id -F`) until one is set in File › Options; `Mac-Word User` in the CLI and MCP server |
| Icons | WordCraft artwork | Original folded-page artwork (`assets/app-icon/mac-word.svg`) |
| Update checks | craft-update at startup and Help menu | Removed entirely (dependency, UI, command and URLs) |
| Third-party UI | Discord button, ArtCraft links | Removed |
| Brand assets | `docs/brand/` | Removed (the upstream licence requires forks to remove them) |

Internal Rust crate and module names remain `wordcraft-*`. They are not user-visible, they keep
upstream diffs readable, and renaming them would make future upstream merges much harder. The
user-facing surface — process, bundle, window title, menus, About, settings, logs, PDF metadata,
MCP server name and CLI messages — says Mac-Word.

## Update and telemetry removal

The fork removes:

- the `craft-update` workspace dependency and its uses in the desktop app and UI;
- `crates/ui-egui/src/updates_ui.rs` (startup check, manual check, update prompt, restart helper);
- the `ui.checkForUpdates` / `help.checkForUpdates` commands and the Help-tab button;
- the Windows `--finish-update` self-update helper in `apps/wordcraft/src/main.rs`;
- the `UPDATE_APP` descriptor and every upstream update URL.

There is no update check, no background version request, no telemetry and no account system.

Environment variables support the Mac-Word names first and the upstream names for compatibility:
`MACWORD_PROFILE_DIR` / `WORDCRAFT_PROFILE_DIR`, `MACWORD_CONTROL_PORT` /
`WORDCRAFT_CONTROL_PORT`, `MACWORD_NO_PREFS` / `WORDCRAFT_NO_PREFS`, `MACWORD_CONTROL_KEY` /
`WORDCRAFT_CONTROL_KEY`, and `MACWORD_DICTIONARIES` / `WORDCRAFT_DICTIONARIES`. The default custom
dictionary folder is `~/Library/Application Support/Mac-Word/dictionaries`.

## Feature additions

- **View › Window › Arrange All / View Side by Side / Synchronous Scrolling**: adopted from upstream
  WordCraft (`crates/engine/src/windows.rs`, `cmd/view.rs`, `crates/ui-egui/src/windows/arrange.rs`),
  replacing Mac-Word's initial implementation with multi-window pickers and document-point sync scrolling.
- **Insert › Screenshot**: interactive selection through macOS's `screencapture`, inserted as a
  picture. The engine command only asks for it; the desktop front end runs the capture on its own
  thread (the window keeps drawing) and inserts the result with `insert.picture`. Screen
  Recording permission is requested by the system on first use.
- **Word file types**: `.docm`, `.dotm`, `.dot`, `.mht`/`.mhtml` and Word XML are registered in
  `Info.plist` next to `.docx`, `.dotx`, `.doc`, `.odt`, `.rtf`, Markdown, HTML and text, with
  imported declarations of their public type identifiers, so they resolve on a Mac without Word.
  Which types Word registers was checked with REA in Word's `Info.plist`, an exception to the
  upstream clean-room rule (bundle file listings only) made at the owner's request: only
  the identifiers and extensions, which interoperability needs, were used; the descriptions are
  Mac-Word's own wording. Mac-Word stays an `Alternate` handler: it never becomes
  the default app without a click in File › Options › General.

The parity checklist is regenerated with `cargo xtask parity`; `Insert › Screenshot` raises the live
feature count by one above upstream.

## The 0.22 sync (December 2026)

The 4,123 upstream commits after `6c6ac698` were merged by hand as a three-way merge against the
fork, not copied over it. Where both sides changed the same thing:

- **Saving**: upstream's file stamps replace the fork's own disk-revision code, with the device and
  inode added. The fork's rules stay: no overwrite of a file changed on disk, no unprotected copy
  without consent, and a new password only takes effect after the save succeeded.
- **Canvas**: upstream's page source draws the fork's 512 px tiles and previews.
- **Fonts**: upstream's bounded caches, with the fork's saved catalog, parallel scan and Thai fallback.
- **Windows**: upstream's hidden root window (closing a window closes that window). eframe can't
  capture such windows, so a run with `--control` keeps the visible root and `ui.screenshot` works;
  `MACWORD_HIDDEN_ROOT=1` gives a scripted run the windows a person gets, as the benchmarks do.
- **Ribbon**: below 1440 points the Clipboard and Editing buttons show icons alone and style tiles are
  narrower, so the Styles gallery stays open at the fork's 1280×820 window.
- **Default font**: new documents use the bundled Inter, as upstream now does. Documents that ask for
  Aptos on a Mac without it are drawn in Inter too, so their lines can break differently.

Left out: `crates/validate` and its corpus (about 230,000 lines used only by upstream's CLI), the
updater, Discord, the ArtCraft Launcher agent link, upstream's workflows, `PRIVACY.md`,
`docs/progress/` and agent instruction files. Upstream's docs may still mention them.

## Memory and start-up changes

See [memory.md](memory.md) for measurements and reproduction steps. In short:

- undo depth 500 → 100;
- image and vector decode caches 128 MB each → 64 MB each, 128 entries;
- one frame in flight (two window drawables instead of three) and the integrated GPU on dual-GPU Macs;
- wgpu's indirect-draw validation off on every Mac (the app issues no indirect draws);
- page canvas uses upstream `craft::pages::ui::PageView` (`WordPages` in `crates/ui-egui/src/canvas/source.rs`) with zero-copy `bytemuck::try_cast_vec` pixel handoff (one copy fewer per rendered strip/page);
- the caret stops blinking, shown, 5 seconds after the last key, click or caret move: a window
  that keeps redrawing keeps about 50 MB of Metal memory in use;
- glyph outline cache 50,000 → 10,000;
- renderer worker threads up to 8 → up to 4;
- eframe's duplicate system-font fallback disabled;
- default window 1440×920 → 1280×820;
- installed-font catalog cached in `font-catalog.json` in the settings folder, validated against
  every font folder and file timestamp;
- first font scan parallelised across up to 8 threads;
- release profile: fat LTO, one codegen unit, symbols stripped.

## Building and testing

```sh
# native, with full language data
CRAFT_I18N_DIR="$PWD/../craft-i18n" cargo build --release -p wordcraft -p wordcraft-cli

# arm64 app and DMG
./build.sh release
./package.sh

# checks
CRAFT_I18N_DIR="$PWD/../craft-i18n" cargo xtask ci
```

`build.sh` uses `$HOME/Library/Caches/MacWordBuild` by default; `MACWORD_BUILD_DIR` overrides it.
`package.sh` writes `release/Mac-Word-1.0.0-macos-arm64.dmg`.

## Pulling upstream changes

```sh
git fetch upstream
git log --oneline HEAD..upstream/main
git diff upstream/main --stat
```

Keep internal crate names and the command ids intact when merging: the engine, tests and parity
catalog assume them. Re-apply the update-removal patch if upstream adds new updater code, and keep
the Mac-Word strings and packaging files. Run `cargo xtask parity` after merging catalog changes.

## Known differences from Word

Mac-Word is not a complete Word implementation; the ranked gaps live in [gaps.md](gaps.md) and the
generated [parity checklist](parity-checklist.md). The most visible are external services and
inputs (Online Pictures/Video, 3D Models, Add-ins, Dictate, Translate, Ink to Math) and full
Block Authors. Charts and SmartArt made in Word are displayed read-only; macros are preserved but
not executed.
