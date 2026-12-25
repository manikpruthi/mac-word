# Mac-Word

A native, RAM-lean, Microsoft Word-compatible word processor for macOS — forked from
[WordCraft](https://github.com/storytold/wordcraft) and maintained by **Manik Pruthi**.

<p align="center">
  <img src="docs/screenshots/main.png" alt="Mac-Word showing the Home ribbon, the Navigation pane, styles gallery and a formatted two-page document" width="100%">
</p>

<table>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/review.png" alt="The Review tab with Track Changes on, comment balloons and spelling suggestions" width="100%"><p align="center"><sub><b>Review.</b> Track changes, comment balloons, accept and reject, spelling and grammar.</sub></p></td>
<td width="50%" valign="top"><img src="docs/screenshots/backstage.png" alt="The File tab with templates and recent documents" width="100%"><p align="center"><sub><b>File.</b> Templates, recent documents, document properties, export and print.</sub></p></td>
</tr>
</table>

Mac-Word is the full WordCraft word processor — ribbon, styles, tables, references, review, mail
merge, `.docx` read/write and PDF export — rebranded for macOS, with its update machinery removed
and its memory and start-up paths tuned for an 8 GB MacBook. See
[Differences from WordCraft](#differences-from-wordcraft). It is a native app: pure Rust with a
[Metal](https://developer.apple.com/metal/)-rendered [egui](https://github.com/emilk/egui) interface.
There is no Electron, no web view and no bundled browser.

## Features

- **Word's interface.** Ribbon tabs, Quick Access Toolbar, Backstage File page, rulers, Navigation
  pane, Styles gallery with live previews, status bar, context menus and Word's keyboard shortcuts.
- **Writing.** Fast typing with IME, smart quotes, AutoCorrect, automatic lists, word/sentence/
  paragraph selection, drag-select, clipboard with formatting, undo/redo, Find & Replace with regex.
- **Formatting.** Fonts, sizes, bold/italic/underline, strike, sub/superscript, caps, highlight,
  colours, character spacing, Format Painter, Change Case and Clear Formatting.
- **Paragraphs and pages.** Alignment, indents, spacing, tabs and leaders, borders, shading,
  keep-with-next, widow/orphan control, margins, orientation, columns, sections, headers and
  footers, page numbers, watermarks, page borders, line numbers and hyphenation.
- **Styles and themes.** Word's built-in style set, create/modify/update styles, style sets and themes.
- **Lists and tables.** Bullets, numbering, multilevel lists, tables with banded styles, merged
  cells, repeated header rows, sorting, formulas and text ↔ table conversion.
- **Objects.** Pictures (crop, recolour, transparency, styles), shapes, text boxes, icons, charts,
  SmartArt, drawing canvas, floating position and text wrapping.
- **References.** Tables of contents, footnotes and endnotes, citations (APA, MLA, Chicago, IEEE),
  bibliography, captions, table of figures, cross-references, index and table of authorities.
- **Review.** Comments in margin balloons or a pane, track changes, accept/reject, document
  compare, restrict editing, accessibility checker, document inspector, thesaurus and word count.
- **Mailings.** Mail merge from CSV and spreadsheet recipient lists, merge fields, address blocks,
  greeting lines, rules, preview and finish-to-document; envelopes and labels.
- **Files.** Opens and saves `.docx`, `.docm`, `.dotx` and `.dotm`; imports legacy `.doc`/`.dot`,
  `.odt`, `.rtf`, `.html`, `.mht`, Word XML, `.md`, `.tex` and `.txt`; exports PDF with selectable
  text, links and bookmarks, plus HTML/Markdown/RTF/ODT/TXT. Every Word file type the app opens is
  registered with macOS under its public type identifier, so Finder's Open With offers Mac-Word
  for all of them without making it the default.
- **View.** Print, Web, Draft, Outline and Read modes, dark mode, Focus, Full Screen, zoom, and a
  native window per document with **Arrange All**, **View Side by Side** and **Synchronous
  Scrolling**.
- **Insert › Screenshot** takes an interactive screen selection and inserts it
  as a picture; the window keeps drawing while you pick the area.
- **Agents and automation.** Every action is a command: a JSON control channel, an MCP server and a
  command-line tool (`mac-word-cli`). No telemetry and no update checks.

The honest area-by-area parity picture is kept in [docs/target-app-parity.md](docs/target-app-parity.md),
[docs/gaps.md](docs/gaps.md) and the generated [parity checklist](docs/parity-checklist.md).

## Requirements

- Apple Silicon (`arm64`), macOS 11 (Big Sur) or later.
- To build from source: Rust (pinned in `rust-toolchain.toml`) through `rustup`, Xcode Command Line
  Tools (`lipo`, `codesign`, `hdiutil`), and about 8 GB of free disk space for an `arm64` release
  build.
- Optional full language data: check out [craft-i18n](https://github.com/storytold/craft-i18n) at the
  commit in `craft-i18n.rev` into `../craft-i18n`, run `bash packaging/ci-i18n.sh <dir>`, or set
  `CRAFT_I18N_DIR` to its absolute path. Without it the app builds with the English interface and
  English proofing, and only the built-in hyphenation rules.

## Install

**GitHub Actions only.** Run compilation, build-producing checks and tests, and packaging through the manually dispatched [Mac-Word arm64 build](https://github.com/manikpruthi/mac-word/actions/workflows/mac-word-build.yml) workflow. Releases target Apple Silicon only.

Do not run Cargo builds, tests, checks, Clippy, or `cargo xtask ci`, `./build.sh`, or `./package.sh` on the Mini or MacBook. Do not fall back to a local build if CI is unavailable or fails. Ask before making any local-build exception. Local smoke testing means installing and opening the downloaded CI artifact, not compiling it.

On GitHub, open **Actions → Mac-Word arm64 build → Run workflow** for the intended ref. Open the successful run and download `MacWord-<version>-macos-arm64` under **Artifacts** within seven days. Verify the DMG against its included SHA-256 checksum before installing. The app is ad-hoc signed and not notarized. See [the build and release guide](docs/releasing.md) for validation, installation and the owner-approved local build.

## Permissions

- **Files and folders**: normal macOS file access; the app is not sandboxed, so it opens files by
  path, from Finder, from the command line and by drag and drop.
- **Screen Recording**: needed the first time you use **Insert › Screenshot** (the system asks).
  The capture is performed by macOS's own `screencapture` tool, not by screen-reading code in the app.
- **Printing**: through the system print dialog and spooler; no extra permission.
- **Automation**: the optional localhost control channel is off unless started with `--control`.

## Usage

| Action | Shortcut |
|---|---|
| Save / Save As / Open / New | ⌘S / ⌘⇧S / ⌘O / ⌘N |
| Print / Find | ⌘P / ⌘F |
| Bold / Italic / Underline | ⌘B / ⌘I / ⌘U |
| Undo / Redo | ⌘Z / ⌘⇧Z |
| Cut / Copy / Paste | ⌘X / ⌘C / ⌘V |
| Select all / Find next | ⌘A / ⌘G |
| Spelling & Grammar | F7 |
| Repeat last action | F4 |
| Field codes | ⌥F9 |
| New window / Switch windows | View › Window |
| Arrange All / Side by Side / Sync Scrolling | View › Window |
| Full screen | ⌃⌘F or F11 |

For strict export checks use `mac-word-cli convert in.docx out.pdf --strict` (or `render --strict`), and for MCP server runs pass `--automation-read-root DIR --automation-write-root DIR`.

Everything in the ribbon is also a command; `mac-word-cli commands` lists all of them.

## How it works

Mac-Word keeps WordCraft's layered Rust architecture:

| Layer | Crate | Job |
|---|---|---|
| L0 | `wordcraft-geom` | units and measurements |
| L1 | `wordcraft-doc`, `wordcraft-fonts` | document model and edit primitives; fonts, shaping and fallback |
| L2 | `wordcraft-layout`, `wordcraft-docx`, `wordcraft-formats` | line breaking, pagination, tables, notes; OOXML; ODT/RTF/HTML/Markdown/TeX/TXT |
| L3 | `wordcraft-render`, `wordcraft-pdf` | `vello_cpu` page rasteriser; PDF through Krilla |
| L4 | `wordcraft-engine` | session, undo, command registry, feature catalog, samples, I/O |
| L5 | `wordcraft-mcp` | MCP server |
| L6 | `wordcraft-ui-egui` | native Metal interface |
| apps | `wordcraft`, `wordcraft-cli`, `wordcraft-web` | desktop, command line, browser |

The UI is thin: it reads `Session` state and acts only through command ids, so the ribbon,
keyboard, control channel, CLI and MCP all reach the same behaviour. Layering is enforced by
`cargo xtask layers`; the word processor never depends on system UI or a browser.

## Memory and speed

The app is built for an 8 GB Mac. On the 40-section, 17,000-word benchmark document, the
Apple-silicon release used 119 MB at 100% zoom and 113 MB at 300%. The original release
used 143 MB and 216 MB at those zoom levels. Run `scripts/bench-foreground.py`
to measure the app's physical footprint after each zoom level settles.

The editing canvas draws 512-pixel tiles at screen resolution over small page previews. It keeps
sharp tiles for the viewport and small previews for nearby pages. The caret stops blinking
5 seconds after the last key, click or caret move (as Word does on Windows' default settings), which
lets Metal release its upload memory while the window is idle. The window keeps at most two
drawables, dual-GPU Macs stay on the integrated GPU, and each rendered tile goes to the GPU without
an extra copy. The installed-font catalog is cached between launches, so only the first launch
scans the fonts. Full methodology, cache limits and reproduction commands are in
[docs/memory.md](docs/memory.md).

On macOS, the ribbon and mini toolbar load the installed-font picker catalog when you
interact with a font box. Document fonts and missing-font warnings are available on opening.
Ribbon gallery previews use small textures sized to each preview. The desktop bundle tells
the macOS allocator to release unused memory sooner.

## Differences from WordCraft

- **Identity.** Named Mac-Word, version 1.0.0, bundle id `com.manikpruthi.mac-word`, with settings
  and logs under Mac-Word. The cobalt folded-page Dock icon stays blue in the Default and Dark
  icon styles, including while the app is closed. Help › About and File › About show a single Mac-Word page
  with Manik Pruthi, the version and the licence. Dictionary licences open in the standalone
  Language data dialog through `ui.dialog`.
- **Private.** No update checks, self-updater, update URLs, Discord or ArtCraft links: the app
  never phones home.
- **Windows.** Drag the empty area of the title bar to move the window. AutoSave sits clear of
  the macOS window buttons. View › Window offers Arrange All, View Side by Side and Synchronous Scrolling. While
  scrolling in sync, the window being scrolled leads and its partner moves by the same distance, as
  in Word.
- **Insert › Screenshot** through macOS's `screencapture`, run by the desktop front end on its own
  thread so the window keeps drawing while an area is picked.
- **Authoring name.** Comments and tracked changes are signed with the Mac account's full name until
  a User Name is set.
- **File types.** `.docx`, `.docm`, `.dotx`, `.dotm`, `.doc`, `.dot`, `.mht` and Word XML are
  registered with macOS under their public type identifiers.
- **Memory.** Tiled page rendering, an idle caret, two window drawables, integrated GPU on dual-GPU
  Macs, a 64 MB decoded-picture cache, undo depth 100, a 10,000-glyph cache, four render workers and
  a cached font catalog.
- **Saving.** A file another program changed is never overwritten: Mac-Word asks for Save As. A
  password-protected document leaves as plain text only after you confirm an unprotected copy.
- **Left out of upstream 0.22.** The updater, Discord and ArtCraft Launcher links, the launcher's
  agent switch, and the stand-alone OOXML validator command. `mac-word-cli mcp` works without a
  window, inside the two folders it is given.
- **Build.** Apple Silicon (`arm64`) default in `build.sh` / `package.sh`, fat LTO with one codegen unit and stripped
  symbols; extended attributes are cleared before signing. Tests that need the full language data
  skip cleanly without it.

Measured memory and start-up numbers, the methodology and the exact cache limits are in
[docs/memory.md](docs/memory.md). Details of the rebrand and how to pull upstream changes are in
[docs/FORK.md](docs/FORK.md).

## Project layout

```
build.sh / package.sh        arm64 app + DMG
assets/app-icon/             original Mac-Word icon (generator in packaging/icons/)
apps/wordcraft/              desktop app (binary is shipped as Mac-Word)
apps/wordcraft-cli/          command-line tool (shipped as mac-word-cli)
apps/wordcraft-web/          WebAssembly build
crates/                      engine, document, layout, rendering, formats, MCP, UI
docs/screenshots/            README screenshots
docs/                        architecture, parity, gaps and fork documentation
packaging/macos/             Info.plist template (Word file types) and entitlements
scripts/bench-memory.py      start-up and memory benchmark used for docs/memory.md
contributors/                upstream contributor data (the Contributors page)
xtask/                       local checks (`cargo xtask ci`) and version bumps
```

## Known gaps

Mac-Word inherits WordCraft's alpha-stage gaps, and this fork deliberately does not bundle
external services. Not implemented: Online Pictures, Online Video, 3D Models, Office Add-ins,
Dictate, Translate, Ink Equation / Ink to Math, and full Block Authors. Charts and SmartArt created
in Mac-Word are editable; charts and SmartArt from Word are drawn but remain read-only. Macro
(`.docm`) content is preserved but not executed. VBA, cloud storage, real-time co-authoring and PDF
reflow are out of scope for this initial release. The same list, ranked, is in
[docs/gaps.md](docs/gaps.md).

Known limitations of this build:

- Some messages from deep in the file readers (encrypted-file and Zotero errors, a few log lines)
  and the `Application` property written into saved `.docx` files still say WordCraft.
- Over the control channel or MCP, `view.sideBySide` with a single window answers `value: true`;
  the app then reports that a second window is needed and turns the mode off.
- Ad-hoc signed, not notarized: the first launch needs right-click › Open.

## Fork and upstream

Mac-Word is a fork of [storytold/wordcraft](https://github.com/storytold/wordcraft) (MIT OR
Apache-2.0). The upstream remote is kept for comparison:

```sh
git remote -v                 # upstream → https://github.com/storytold/wordcraft
git fetch upstream
git diff upstream/main --stat
```

Upstream documentation (architecture, parity checklists, format notes, agent API) remains in
`docs/` and is maintained alongside the code. Internal crate names still say `wordcraft-*`; they
are not user-visible and keeping them makes upstream merges tractable. User-visible names, paths,
metadata, logs and the bundle are Mac-Word.

## License

Mac-Word is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option,
like the upstream project. Original WordCraft code is copyright the WordCraft contributors;
Mac-Word changes are copyright © 2026 Manik Pruthi. Required notices are in [NOTICE](NOTICE);
bundled fonts and other third-party assets keep their own licences, listed with author and source
in [ATTRIBUTION.md](ATTRIBUTION.md).
