//! The subcommands: each takes its parsed arguments and the output streams, and returns the exit status.

use std::io::Write;
use std::path::Path;

use serde_json::{Value, json};
use wordcraft_doc::{Document, PartKind, StoryRef};
use wordcraft_engine::{CmdError, Session};

use crate::args::{self, Command, ConvertArgs, FileArgs, JsonArgs, McpArgs, ParityArgs, Password, RenderArgs, RunArgs, TextArgs, ZoteroArgs};
use crate::error::CliError;
use crate::script;
use crate::{Io, errln};

type Result<T> = std::result::Result<T, CliError>;

fn engine_error(e: impl std::fmt::Display) -> CliError {
    CliError::Failed(escape_text(&e.to_string(), false))
}

/// Open a document for a subcommand. A password-protected Word file needs its password
/// ([`password_from`]). As in the app, a document opened with one is saved with it again, so
/// `convert` does not quietly write a copy the password no longer protects.
fn open(path: &Path, password: Option<&str>) -> Result<Session> {
    // A file that gives no page size (HTML, Markdown, plain text) opens on the system region's
    // paper, as in the app: A4 in Italy, Letter in the US (#1381).
    let region = system_region();
    let (doc, encrypted) = wordcraft_engine::io::open_path_in(path, password, &region).map_err(engine_error)?;
    let mut s = session(doc);
    s.path = Some(path.into());
    if encrypted {
        s.password = password.map(wordcraft_engine::io::Password::new);
    }
    Ok(s)
}

/// The password for a protected Word file: `--password`, `--password-file` or `WORDCRAFT_PASSWORD` (clap reads the
/// variable into `--password`; a blank one counts as unset). The file form exists because a password on a command line
/// is readable by every other process on the machine; a trailing newline is dropped so a file written by `echo` works.
/// Never logged, and never named in an error.
pub(crate) fn password_from(open: &Password) -> Result<Option<String>> {
    if let Some(password) = &open.password {
        // Refused only here, where it is used; the error never names the value.
        let text = password.to_str().ok_or_else(|| CliError::Failed("the password is not valid Unicode".into()))?;
        return Ok(Some(text.to_owned()));
    }
    if let Some(path) = &open.password_file {
        let raw =
            std::fs::read_to_string(path).map_err(|e| CliError::Failed(escape_text(&format!("--password-file {}: {e}", path.display()), false)))?;
        return Ok(Some(raw.trim_end_matches(['\r', '\n']).to_string()));
    }
    Ok(None)
}

/// A path the engine takes as text: output paths must be valid Unicode (only the opened file may not be, #1440).
fn unicode(path: &Path) -> Result<&str> {
    path.to_str().ok_or_else(|| CliError::Failed(format!("{}: the file name is not valid Unicode", path.display().to_string().escape_debug())))
}

/// A headless session in the system region: every way the CLI starts one gives `file.new` the
/// same paper (#1381).
fn session(doc: wordcraft_doc::Document) -> Session {
    let mut s = Session::new(doc);
    s.system_region = system_region();
    s
}

/// The system region: locale variables, else the platform's preferred locale with the decimal
/// mark its regional format sets (#11602).
fn system_region() -> wordcraft_engine::Region {
    region_from(|name| std::env::var(name).ok(), sys_locale::get_locale, || craft::i18n::Region::system().decimal)
}

/// [`system_region`] from its inputs. The platform is asked only when no locale variable names
/// the numbers' locale; only then is its decimal mark (a customised Windows or macOS format) the
/// one lengths use.
fn region_from(
    var: impl Fn(&str) -> Option<String>,
    platform: impl FnOnce() -> Option<String>,
    system_mark: impl FnOnce() -> Option<char>,
) -> wordcraft_engine::Region {
    let mark = std::cell::Cell::new(None);
    let mut region = wordcraft_engine::Region::from_locale_vars(var, || {
        mark.set(system_mark());
        platform()
    });
    region.decimal_mark = mark.get();
    region
}

/// The body text for `text`: the plain-text export, so list items keep their bullet or number label.
/// A page or column break prints as a line end, not as the control character a saved file holds.
fn listed_text(doc: &wordcraft_doc::Document) -> std::result::Result<String, String> {
    let bytes = wordcraft_engine::io::save_bytes("out.txt", doc)?;
    let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
    // A form feed that starts a line follows a line end already (or starts the text), so it adds none.
    let text = text.strip_prefix('\u{000C}').unwrap_or(&text).replace("\n\u{000C}", "\n");
    Ok(text.replace(['\u{000C}', '\u{000E}'], "\n"))
}

/// `--author NAME`: the author recorded on tracked changes and comments (`file.setAuthor`).
/// The command also checks whether the open document is protected: this name determines which
/// named editing exceptions the session can use, so the flag must not bypass that check.
fn set_author(s: &mut Session, name: &str) -> std::result::Result<(), String> {
    s.run("file.setAuthor", &json!({"name": name})).map(|_| ()).map_err(|e| escape_text(&format!("--author: {e}"), false))
}

/// `mcp`'s headless backend: a session confined to `roots`, its author `author` when given. The caller confines the
/// process to the same roots first (`confine_process`), which a test must not do.
fn headless_mcp(
    roots: std::sync::Arc<wordcraft_engine::file_access::AutomationRoots>,
    author: Option<&str>,
) -> std::result::Result<wordcraft_mcp::Headless, String> {
    let mut headless = wordcraft_mcp::Headless::default().with_automation_roots(Some(roots));
    // The CLI's region, as every other headless session has it, so the first document and `file.new` share its paper (#4728).
    headless.session.system_region = system_region();
    headless.session.doc = headless.session.normal_document();
    if let Some(name) = author {
        set_author(&mut headless.session, name)?;
    }
    Ok(headless)
}

/// A failed `--strict` export: a strict refusal becomes [`CliError::Strict`] carrying what stderr
/// shows (each line of the report as `error: …`, then its JSON on one line, from
/// `file.strictReport` for `page` of a page image, else the PDF); any other error is an ordinary
/// failure.
fn refusal(s: &mut Session, e: wordcraft_engine::CmdError, markup: bool, page: Option<u64>) -> CliError {
    if !matches!(&e, wordcraft_engine::CmdError::Failed(m) if m.starts_with("strict: ")) {
        return engine_error(e);
    }
    let mut params = json!({"markup": markup});
    if let Some(page) = page {
        params["page"] = json!(page);
    }
    CliError::Strict(match s.run("file.strictReport", &params).map_err(|e| e.to_string()) {
        Ok(json) => {
            let mut text = String::new();
            for line in report_lines(&json) {
                text += &format!("error: {}\n", escape_peer(&line));
            }
            text + &json_line_safe(&json.to_string())
        }
        Err(e) => format!("error: strict: refused, and the report could not be made: {}", escape_text(&e, false)),
    })
}

/// The report's human lines, from its JSON (the engine's `StrictReport::lines`).
fn report_lines(json: &Value) -> Vec<String> {
    wordcraft_engine::strict::lines_from_json(json)
}

/// Explicitly update unlocked fields in a session before saving the document.
///
/// If field updates are disabled by document protection (`CmdError::Disabled`), logs a warning to
/// stderr and continues conversion rather than aborting. Other command failures are converted to
/// [`CliError`] via [`engine_error`].
///
/// # Arguments
///
/// * `s` - The active document [`Session`] whose unlocked fields should be refreshed.
///
/// # Errors
///
/// Returns `Err(CliError)` if the command fails with an error other than `CmdError::Disabled`.
fn update_fields(s: &mut Session, io: &mut Io) -> Result<()> {
    if let Err(e) = s.run("references.updateFields", &json!({})) {
        if matches!(e, CmdError::Disabled(_)) {
            errln!(io, "warning: {e}");
        } else {
            return Err(engine_error(e));
        }
    }
    Ok(())
}

/// At most 400 characters of `s`, for traces.
fn clip(s: &str) -> String {
    match s.char_indices().nth(400) {
        Some((i, _)) => format!("{}…", s.get(..i).unwrap_or(s)),
        None => s.to_string(),
    }
}

/// Text from another program (Zotero, or whatever answered on its port) for one diagnostic
/// line: backslashes, control characters (newline, escape, C1…), line separators and bidi
/// overrides are shown as escapes (`\\`, `\n`, `\u{1b}`), so it can't end its line, drive the
/// terminal or pass for other output.
fn escape_peer(s: &str) -> String {
    escape_text(s, true)
}

/// Whether `c` must not reach a terminal as itself: a control character, a line or paragraph
/// separator, a bidi control, or one that shows nothing (soft hyphen, zero-width characters, word
/// joiners, the byte order mark, tag characters), which can hide or reorder what a line says.
fn is_unsafe_char(c: char) -> bool {
    c.is_control() || is_invisible_format(c) || matches!(c, '\u{e0000}'..='\u{e007f}')
}

/// [`escape_peer`], with backslashes escaped only when `backslash` (error messages quote Windows
/// paths, and a backslash can't forge or hide anything).
fn escape_text(s: &str, backslash: bool) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' if backslash => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if is_unsafe_char(c) => out.extend(c.escape_unicode()),
            c => out.push(c),
        }
    }
    out
}

/// A JSON line safe to print: serde escapes control characters below U+0020 but not the other
/// characters [`is_unsafe_char`] names, which a crafted file could put in a report. They become
/// `\uXXXX` escapes (a surrogate pair above U+FFFF), so the line parses to the same value and
/// can't drive or spoof a terminal.
fn json_line_safe(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        if is_unsafe_char(c) {
            for unit in c.encode_utf16(&mut [0u16; 2]) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn parity_markdown(p: &Value) -> String {
    let mut s = String::from(
        "# Mac-Word feature parity\n\nGenerated by `cargo xtask parity` (`mac-word-cli parity --markdown`): the word-processor feature catalog (`crates/engine/src/catalog.rs`) compared with the live command registry.\n\n",
    );
    s += &format!(
        "**{} of {} catalog features have commands ({}%).**\n\n| Tab | Live | Total |\n|---|---|---|\n",
        p["live"], p["total"], p["percent"]
    );
    for t in p["tabs"].as_array().cloned().unwrap_or_default() {
        s += &format!("| {} | {} | {} |\n", t["tab"].as_str().unwrap_or(""), t["live"], t["total"]);
    }
    let h = &p["headless"];
    s += &format!(
        "\n**Headless ([RFC-0052](https://github.com/storytold/craft-contrib/blob/main/rfcs/0052-headless-reach.md)): {} yes, {} no (window {}, os {}, engine-gap {}), {} partial, {} unknown.** A feature is `headless: yes` when its command is in the engine registry that `mac-word-cli` and the MCP server load, so every live feature above is `yes`; the missing ones carry the hand mark from `HEADLESS` in `crates/engine/src/catalog.rs`, or `unknown`.\n",
        h["yes"],
        h["no"]["window"].as_u64().unwrap_or(0) + h["no"]["os"].as_u64().unwrap_or(0) + h["no"]["engine-gap"].as_u64().unwrap_or(0),
        h["no"]["window"],
        h["no"]["os"],
        h["no"]["engine-gap"],
        h["partial"],
        h["unknown"]
    );
    s += "\n## Missing\n\n";
    for t in p["tabs"].as_array().cloned().unwrap_or_default() {
        let m = t["missing"].as_array().cloned().unwrap_or_default();
        if m.is_empty() {
            continue;
        }
        s += &format!("### {}\n\n", t["tab"].as_str().unwrap_or(""));
        for x in m {
            s += &format!("- {}\n", x.as_str().unwrap_or(""));
        }
        s += "\n";
    }
    s
}

/// Invisible Unicode formatting characters and line/paragraph separators: no glyph, but they can
/// alter how a terminal renders the rest of the line (`char::is_control` covers C0/C1 controls).
fn is_invisible_format(c: char) -> bool {
    matches!(
        c,
        '\u{00ad}' | '\u{061c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
    )
}

const MCP_NEEDS_ROOTS: &str = "mcp: give both --automation-read-root DIR and --automation-write-root DIR: an agent's \
     commands may read only inside the read root and write only inside the write root (the same folder may be both)";

/// Why `mcp --connect` is refused: the running app would not confine the agent's file access.
const MCP_CONNECT_REFUSED: &str = "mcp: --connect is refused: the desktop app does not confine its control channel to \
     automation roots. Use the headless server: mac-word-cli mcp --automation-read-root DIR --automation-write-root DIR";

/// `roots`, when both are given.
fn both_roots(
    roots: Option<std::sync::Arc<wordcraft_engine::file_access::AutomationRoots>>,
) -> Option<std::sync::Arc<wordcraft_engine::file_access::AutomationRoots>> {
    roots.filter(|r| r.read_root().is_some() && r.write_root().is_some())
}

/// Whether the output at `path` is written as a copy (`file.save`'s `copy`): one that can't carry
/// the document's password stays plain, as the usage text says, where a save is refused (#7593).
fn plain_copy(path: &str) -> bool {
    !wordcraft_engine::io::can_encrypt(path)
}

/// Escape an output path for a `wrote <path>` confirmation line: backslashes are escaped on non-Windows
/// platforms (where `\` is a filename character and could otherwise collide with `\n`, `\r`, `\t`, or
/// `\u{...}`), while Windows keeps `\` as the path separator.
fn escape_output_path(path: &str) -> String {
    escape_text(path, !cfg!(windows))
}

/// A metric-font note for a PDF or PNG (stderr): `word` is drawn in `used`, which measures differently.
fn report_missing_metric_font(io: &mut Io, word: &str, used: &str) {
    errln!(
        io,
        "note: {word} is drawn in {}, which measures differently, so lines and pages may not match Word's; uncovered characters may use glyph fallback",
        escape_peer(used)
    );
}

/// The metric-font notes a saved PDF reports (its `metricFontNotices` pairs).
fn report_pdf_metric_font_notices(io: &mut Io, saved: &Value) {
    for pair in saved["metricFontNotices"].as_array().into_iter().flatten() {
        if let (Some(word), Some(used)) = (pair[0].as_str(), pair[1].as_str()) {
            report_missing_metric_font(io, word, used);
        }
    }
}

/// Run one parsed subcommand; the result is the exit status.
pub(crate) fn dispatch(command: Command, io: &mut Io) -> Result<u8> {
    match command {
        Command::Convert(a) => convert(a, io).map(|()| 0),
        Command::Info(a) => info(a, io).map(|()| 0),
        Command::Text(a) => text(a, io).map(|()| 0),
        Command::Inspect(a) => inspect(a, io).map(|()| 0),
        Command::Render(a) => render(a, io).map(|()| 0),
        Command::Run(a) => run_script(a, io).map(|()| 0),
        Command::Commands(a) => commands(a, io).map(|()| 0),
        Command::Parity(a) => parity(a, io).map(|()| 0),
        Command::Mcp(a) => mcp(a, io).map(|()| 0),
        Command::Zotero(a) => zotero(a, io).map(|()| 0),
    }
}

/// Write to stdout and flush. A closed stdout comes back as [`CliError::StdoutClosed`] instead of a panic.
fn write_stdout(io: &mut Io, write: impl FnOnce(&mut dyn Write) -> std::io::Result<()>) -> Result<()> {
    write(&mut *io.out)?;
    io.out.flush()?;
    Ok(())
}

fn convert(a: ConvertArgs, io: &mut Io) -> Result<()> {
    let o = unicode(&a.output)?.to_owned();
    // Before the input is opened: a wrong output type is a usage error, not a file error.
    let lower_output = o.to_ascii_lowercase();
    let to_png = lower_output.ends_with(".png");
    let to_pdf = lower_output.ends_with(".pdf");
    let extension = &output_extension(&lower_output);
    if a.flatten_radio_controls && !wordcraft_engine::io::is_word_package(extension) {
        return Err(CliError::Usage("convert: --flatten-radio-controls needs a .docx, .docm, .dotx or .dotm output".into()));
    }
    if a.strict && !to_png && !to_pdf {
        return Err(CliError::Usage("convert: --strict needs a .pdf or .png output".into()));
    }
    // `--format` names a kind of .xml file only: any other output would ignore it or refuse it after the input was read.
    if a.format.is_some() && !lower_output.ends_with(".xml") {
        // The engine's own wording for this refusal (`--format` is only for an .xml file) is kept, so the reason is still given.
        return Err(CliError::Usage("convert: --format needs an .xml output; it is only for an .xml file".into()));
    }
    let password = password_from(&a.open)?;
    let mut s = open(&a.input, password.as_deref())?;
    if a.update_fields {
        update_fields(&mut s, io)?;
    }
    // Refuse before writing when the output cannot preserve editable radio groups and flattening was not requested.
    if !a.flatten_radio_controls && !to_png && wordcraft_engine::cmd::file::radio_export_warning(&s.doc, &o, &json!({"path": o})).is_err() {
        return Err(CliError::Failed(if wordcraft_engine::io::is_word_package(extension) {
            "convert: Word files cannot keep editable radio groups. Convert to ODT, or add --flatten-radio-controls to write locked radio labels"
                .into()
        } else {
            format!(
                "convert: an .{extension} file cannot keep editable radio groups. Convert to ODT, or to a .docx with --flatten-radio-controls to write locked radio labels"
            )
        }));
    }
    let r = if to_png {
        s.run("file.exportPng", &json!({"path": o, "page": 1, "markup": a.markup, "strict": a.strict}))
    } else {
        let mut params = json!({"path": o, "markup": a.markup, "strict": a.strict});
        if let Some(f) = a.format {
            params["format"] = json!(f.name());
        }
        if a.flatten_radio_controls {
            params["copy"] = json!(true);
            params["flattenRadioControls"] = json!(true);
        }
        if to_pdf {
            params["metricFontNotices"] = json!(true);
        }
        // `convert` writes a separate file and never re-saves the input, so an output that can't carry the password
        // (pdf, html, txt) is a copy and stays plain, as the help says; one that can is still written with it.
        if s.password.is_some() && !wordcraft_engine::io::can_encrypt(&o) {
            params["copy"] = json!(true);
        }
        s.run("file.save", &params)
    };
    let saved = match r {
        Ok(saved) => saved,
        Err(e) => return Err(if a.strict { refusal(&mut s, e, a.markup, to_png.then_some(1)) } else { engine_error(e) }),
    };
    if to_png {
        for (word, used) in wordcraft_engine::cmd::font::first_page_metric_font_notices(&s, a.markup) {
            report_missing_metric_font(io, word, &used);
        }
    } else if to_pdf {
        report_pdf_metric_font_notices(io, &saved);
    }
    let mut output = RunOutput::default();
    report_run_result(io, &mut output, "file.save", &saved, false);
    // The confirmation is a result, so it goes to stdout with the others (#7070).
    write_stdout(io, |w| writeln!(w, "wrote {}", escape_output_path(&o)))
}

fn open_file(a: &FileArgs) -> Result<Session> {
    let password = password_from(&a.open)?;
    open(&a.file, password.as_deref())
}

fn info(a: FileArgs, io: &mut Io) -> Result<()> {
    let mut s = open_file(&a)?;
    let info = serde_json::to_string_pretty(&s.run("file.info", &json!({})).map_err(engine_error)?).unwrap_or_default();
    write_stdout(io, |o| writeln!(o, "{info}"))
}

fn text_with_stories(doc: &Document, body: &str) -> String {
    let mut output = format!("[body]\n{body}");
    for (story, boxes) in doc.header_footer_stories_with_visible_text_boxes() {
        let StoryRef::Part(id) = story else { continue };
        let (kind, box_kind) = match doc.parts.get(&id).map(|part| part.kind) {
            Some(PartKind::Header) => ("header", "header-text-box"),
            Some(PartKind::Footer) => ("footer", "footer-text-box"),
            _ => continue,
        };
        append_story(&mut output, kind, id, &doc.shown_final_text(story));
        for story in boxes {
            if let StoryRef::Part(id) = story {
                append_story(&mut output, box_kind, id, &doc.shown_final_text(story));
            }
        }
    }
    for (&id, comment) in &doc.comments {
        if doc.parts.get(&comment.part).is_some_and(|part| part.kind == PartKind::Comment) {
            append_story(&mut output, "comment", id, &doc.shown_final_text(StoryRef::Part(comment.part)));
        }
    }
    output
}

fn append_story(output: &mut String, kind: &str, id: u32, text: &str) {
    output.push_str(&format!("\n[{kind} {id}]\n{text}"));
}

fn text(a: TextArgs, io: &mut Io) -> Result<()> {
    let s = open_file(&a.input)?;
    let body = listed_text(&s.doc)?;
    let text = if a.include_stories { text_with_stories(&s.doc, &body) } else { body };
    write_stdout(io, |o| writeln!(o, "{text}"))
}

fn inspect(a: FileArgs, io: &mut Io) -> Result<()> {
    let mut s = open_file(&a)?;
    let tree = serde_json::to_string_pretty(&s.run("document.inspect", &json!({})).map_err(engine_error)?).unwrap_or_default();
    write_stdout(io, |o| writeln!(o, "{tree}"))
}

fn render(a: RenderArgs, io: &mut Io) -> Result<()> {
    let o = unicode(&a.output)?.to_owned();
    let password = password_from(&a.open)?;
    let mut s = open(&a.input, password.as_deref())?;
    let mut params = json!({"path": o, "page": a.page, "scale": a.scale, "strict": a.strict});
    if a.strict {
        // The check and its report must see the page as it is written.
        params["markup"] = json!(false);
    }
    let r = match s.run("file.exportPng", &params) {
        Ok(r) => r,
        Err(e) if a.strict => return Err(refusal(&mut s, e, false, Some(a.page))),
        Err(e) => return Err(engine_error(e)),
    };
    write_stdout(io, |o| writeln!(o, "{r}"))
}

fn load_run_script(path: Option<&Path>) -> Result<Option<script::Script>> {
    path.map(|p| script::load(p).map_err(engine_error)).transpose()
}

/// What a `run` writes to stdout: its `--print` results and its save confirmations. Once stdout stops taking them they
/// are dropped, and nothing more is written there. A closed stdout ends them quietly; another write failure is kept and
/// returned after the run's saves, so stdout trouble never skips a save.
#[derive(Default)]
struct RunOutput {
    stopped: bool,
    failure: Option<CliError>,
}

impl RunOutput {
    fn write(&mut self, io: &mut Io, write: impl FnOnce(&mut dyn Write) -> std::io::Result<()>) {
        if self.stopped {
            return;
        }
        match write_stdout(io, write) {
            Ok(()) => {}
            Err(CliError::StdoutClosed) => self.stopped = true,
            Err(e) => {
                self.stopped = true;
                self.failure.get_or_insert(e);
            }
        }
    }
}

/// A command's result under `--print` goes to stdout while it is open. Without `--print`, a command's `warning` goes to
/// stderr.
fn report_run_result(io: &mut Io, out: &mut RunOutput, id: &str, result: &Value, print: bool) {
    if !print {
        if let Some(warning) = result.get("warning").and_then(Value::as_str) {
            errln!(io, "mac-word-cli: warning: {}", escape_text(warning, false));
        }
    } else {
        out.write(io, |o| writeln!(o, "{id}: {result}"));
    }
}

/// The extension of `out` as the writer reads it: what follows the file name's last dot, lower-case, so a
/// file named only `.rtf` is an RTF file.
fn output_extension(out: &str) -> String {
    let file = Path::new(out).file_name().and_then(|name| name.to_str()).unwrap_or("");
    file.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).unwrap_or_default()
}

/// Is `out` a Word package (.docx, .docm, .dotx, .dotm) by its extension?
fn is_word_output(out: &str) -> bool {
    wordcraft_engine::io::is_word_package(&output_extension(out))
}

/// Does `run --flatten-radio-controls` write `out` as a copy with locked radio labels? Only a Word package can.
fn flattens_radios(a: &RunArgs, out: &str) -> bool {
    a.flatten_radio_controls && is_word_output(out)
}

fn run_script(a: RunArgs, io: &mut Io) -> Result<()> {
    // Each --save is checked before any command runs, as convert checks its output: it must name a file, and its name
    // must be valid Unicode (only the opened file may not be, #1440).
    if a.save.iter().any(|p| p.as_os_str().is_empty()) {
        return Err(CliError::Usage("run: --save requires a path".into()));
    }
    let cli_saves = a.save.iter().map(|p| unicode(p).map(str::to_owned)).collect::<Result<Vec<String>>>()?;
    let script = load_run_script(a.script.as_deref())?;
    if let Some(t) = script.as_ref().and_then(|loaded| loaded.template.as_deref())
        && !args::TEMPLATES.contains(&t)
    {
        return Err(CliError::Usage(format!("--script: unknown template `{t}` (blank, sample, letter, resume or report)")));
    }
    // A source named on the command line wins over both of the script's.
    let (mut from_file, mut from_template) = (a.file.clone(), a.template.clone());
    if from_file.is_none() && from_template.is_none() {
        from_file = script.as_ref().and_then(|loaded| loaded.file.as_deref().map(std::path::PathBuf::from));
        from_template = script.as_ref().and_then(|loaded| loaded.template.clone());
    }
    let mut s = match (from_file, from_template) {
        // The password is read only for a document that is opened: a template run never uses it.
        (Some(f), _) => open(&f, password_from(&a.open)?.as_deref())?,
        // Both go through `file.new`, which puts a blank document on the region's paper (#3152).
        // `file.new` opens beside the session's first document, which is then closed: the
        // run starts with one open document.
        (None, t) => {
            let mut s = session(wordcraft_doc::Document::new());
            let first = s.document_id();
            let params = t.map_or_else(|| json!({}), |t| json!({"template": t}));
            s.run("file.new", &params).map_err(engine_error)?;
            s.close_document(first).map_err(engine_error)?;
            s
        }
    };
    if let Some(name) = &a.author {
        set_author(&mut s, name).map_err(CliError::Failed)?;
    }
    // Results are printed while stdout is open; once it stops taking them, the commands and saves still run.
    let mut stdout = RunOutput::default();
    for (n, (id, params)) in script.iter().flat_map(|c| c.commands.iter()).enumerate() {
        let r = s.run(id, params).map_err(|e| engine_error(format!("command {} ({id}): {e}", n + 1)))?;
        report_run_result(io, &mut stdout, id, &r, a.print);
    }
    for args::Cmd { id, params } in &a.cmds {
        let r = s.run(id, params).map_err(|e| engine_error(format!("{id}: {e}")))?;
        report_run_result(io, &mut stdout, id, &r, a.print);
    }
    // The script's saves come first, then the command line's, in the order given.
    let mut outputs: Vec<String> = script.iter().flat_map(|c| c.save.iter().cloned()).collect();
    outputs.extend(cli_saves);
    // Before any save runs, each output's folder and type are checked, and a non-PNG output is serialized once. That
    // does not test that the folder is writable, so a save can still fail after an earlier output has been written. The
    // error then names the output that failed; the saves that completed stay, and their confirmations are on stdout.
    for out in &outputs {
        let parent = Path::new(out).parent().filter(|p| !p.as_os_str().is_empty());
        if let Some(p) = parent.filter(|p| !p.is_dir()) {
            return Err(CliError::Failed(escape_text(&format!("{out}: folder {} does not exist", p.display()), false)));
        }
        if Path::new(out).is_dir() {
            return Err(CliError::Failed(escape_text(&format!("{out}: is a folder, not a file"), false)));
        }
        if !out.to_ascii_lowercase().ends_with(".png") {
            let flatten = flattens_radios(&a, out);
            // Say which flag does the job here, not the library's own parameters.
            if !flatten && wordcraft_engine::cmd::file::radio_export_warning(&s.doc, out, &json!({"path": out})).is_err() {
                let advice = if is_word_output(out) {
                    "Save to ODT, or add --flatten-radio-controls to write locked radio labels"
                } else {
                    "Save to ODT, or to a .docx with --flatten-radio-controls to write locked radio labels"
                };
                let what = if is_word_output(out) { "Word files".to_string() } else { format!("an .{} file", output_extension(out)) };
                return Err(CliError::Failed(escape_text(&format!("{out}: {what} cannot keep editable radio groups. {advice}"), false)));
            }
            let options = wordcraft_engine::io::ExportOptions { flatten_radio_controls: flatten, ..Default::default() };
            wordcraft_engine::io::save_bytes_opts(out, &s.doc, &options).map_err(engine_error)?;
        }
    }
    for out in outputs {
        let r = if out.to_ascii_lowercase().ends_with(".png") {
            let mut v = json!({"path": out});
            if let Some(n) = a.page {
                v["page"] = json!(n);
            }
            if let Some(k) = a.scale {
                v["scale"] = json!(k);
            }
            s.run("file.exportPng", &v)
        } else {
            let mut v = json!({"path": out, "copy": plain_copy(&out)});
            if flattens_radios(&a, &out) {
                v["copy"] = json!(true);
                v["flattenRadioControls"] = json!(true);
            }
            s.run("file.save", &v)
        };
        r.map_err(|e| engine_error(format!("{out}: {e}")))?;
        // The confirmation is a result, so it goes to stdout. A reader that hung up only loses it; the remaining saves run.
        stdout.write(io, |w| writeln!(w, "wrote {}", escape_output_path(&out)));
    }
    match stdout.failure {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn commands(a: JsonArgs, io: &mut Io) -> Result<()> {
    let s = session(wordcraft_doc::Document::new());
    if a.json {
        let list = serde_json::to_string_pretty(&s.registry.describe()).unwrap_or_default();
        write_stdout(io, |o| writeln!(o, "{list}"))
    } else {
        write_stdout(io, |o| {
            for c in s.registry.all() {
                writeln!(o, "{:<32} {:<36} {:<24} {}", c.id, c.label, c.shortcut, c.location)?;
            }
            Ok(())
        })
    }
}

fn parity(a: ParityArgs, io: &mut Io) -> Result<()> {
    let s = session(wordcraft_doc::Document::new());
    let p = wordcraft_engine::catalog::parity(&s.registry);
    if a.markdown {
        write_stdout(io, |o| write!(o, "{}", parity_markdown(&p)))
    } else {
        write_stdout(io, |o| writeln!(o, "{}", serde_json::to_string_pretty(&p).unwrap_or_default()))
    }
}

/// `mcp`: MCP on stdin and stdout over a session without a window, confined to both roots.
fn mcp(a: McpArgs, io: &mut Io) -> Result<()> {
    if a.connect.is_some() {
        return Err(CliError::Usage(MCP_CONNECT_REFUSED.into()));
    }
    let roots = wordcraft_engine::file_access::AutomationRoots::new(a.read_root.as_deref(), a.write_root.as_deref())
        .map_err(|e| CliError::Failed(format!("mcp: {e}")))?;
    // The roots are shown escaped: a folder name can hold a newline or a terminal escape.
    let show = |root: Option<&Path>| root.map_or_else(|| "none".to_string(), |r| escape_output_path(&r.display().to_string()));
    // Shared rule 18 (#7124): an agent entry point never runs unconfined. Every thread of this process, not only the
    // server's: nothing reaches past the roots.
    let roots = both_roots(roots).ok_or_else(|| CliError::Usage(MCP_NEEDS_ROOTS.into()))?;
    wordcraft_engine::file_access::confine_process(roots.clone());
    errln!(io, "mac-word-cli: files confined: read root {}, write root {}", show(roots.read_root()), show(roots.write_root()));
    let backend: Box<dyn wordcraft_mcp::Backend> = Box::new(headless_mcp(roots, a.author.as_deref()).map_err(CliError::Failed)?);
    let mut server = wordcraft_mcp::Server::new(backend);
    let stdin = std::io::stdin();
    // A client that closes our stdout has hung up: `serve` returns BrokenPipe and we end cleanly.
    Ok(server.serve(stdin.lock(), &mut *io.out)?)
}

fn zotero(a: ZoteroArgs, io: &mut Io) -> Result<()> {
    let command =
        wordcraft_zotero::Command::from_name(&a.command).ok_or_else(|| CliError::Usage(format!("unknown Zotero command `{}`", a.command)))?;
    // A non-Unicode --save is refused before Zotero is called, as convert refuses its output.
    let save = a.save.as_deref().map(unicode).transpose()?;
    let mut s = open(&a.file, None)?;
    for args::Cmd { id, params } in &a.cmds {
        s.run(id, params).map_err(|e| engine_error(format!("{id}: {e}")))?;
    }
    let mut opts = wordcraft_zotero::client::Options::default();
    if let Some(p) = a.port {
        opts.addr.set_port(p);
    }
    let mut bridge = wordcraft_zotero::Bridge::new();
    let mut host = wordcraft_zotero::Headless::default();
    let out = wordcraft_zotero::client::run_command(&opts, command, &mut |call| {
        let r = bridge.handle(&mut s, &mut host, call);
        // Each call's trace is printed as it happens, so a command that then fails still shows the calls that led to it.
        if a.trace {
            errln!(io, "← {} {}", escape_peer(&call.method), escape_peer(&clip(&Value::Array(call.args.clone()).to_string())));
            errln!(io, "→ {}", escape_peer(&clip(&String::from_utf8_lossy(&wordcraft_zotero::wire::encode_reply(&r)))));
        }
        r
    })
    .map_err(engine_error)?;
    for alert in &host.alerts {
        errln!(io, "Zotero: {}", escape_peer(alert));
    }
    errln!(io, "{} calls, {}", out.calls, if out.completed { "completed" } else { "ended without completing (cancelled?)" });
    if let Some(o) = save {
        s.run("file.save", &json!({"path": o, "copy": plain_copy(o)})).map_err(engine_error)?;
        match write_stdout(io, |w| writeln!(w, "wrote {}", escape_output_path(o))) {
            Ok(()) | Err(CliError::StdoutClosed) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
