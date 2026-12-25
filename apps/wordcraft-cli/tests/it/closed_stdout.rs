//! Readers closing stdout early must not panic (#508). Listing and MCP stop quietly;
//! validation retains its verdict exit status.

use std::io::{Read, Write};
use std::process::{Command, Stdio};

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_wordcraft-cli"))
}

#[test]
fn commands_json_into_a_closed_pipe_exits_quietly() {
    let mut child = cli().args(["commands", "--json"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // The listing is far larger than a pipe buffer: read a little, then hang up like `head -c`.
    let mut stdout = child.stdout.take().unwrap();
    let mut first = [0u8; 16];
    stdout.read_exact(&mut first).unwrap();
    drop(stdout);
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "status {:?}, stderr: {stderr}", out.status);
    assert!(!stderr.contains("panicked"), "stderr: {stderr}");
}

#[test]
fn mcp_server_ends_cleanly_when_its_client_closes_stdout() {
    // The server starts only with both roots (#7124); the temporary folder serves as both.
    let root = std::env::temp_dir();
    let mut child = cli()
        .arg("mcp")
        .arg("--automation-read-root")
        .arg(&root)
        .arg("--automation-write-root")
        .arg(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let mut stdin = child.stdin.take().unwrap();
    // The reply to this request has nowhere to go.
    let _ = stdin.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n");
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "status {:?}, stderr: {stderr}", out.status);
    assert!(!stderr.contains("panicked"), "stderr: {stderr}");
}

/// A reader that hangs up while `run --print` prints still gets every save the run asked for; the run ends quietly with 0.
#[test]
fn run_print_into_a_closed_pipe_still_saves() {
    let dir = std::env::temp_dir().join(format!("wordcraft-closed-save-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (input, out) = (dir.join("in.docx"), dir.join("out.docx"));
    let bytes = wordcraft_engine::io::save_bytes("in.docx", &wordcraft_doc::Document::from_text("Control")).unwrap();
    std::fs::write(&input, bytes).unwrap();
    // Close the only reader before spawning, so the first printed result reliably gets BrokenPipe.
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let run =
        cli().arg("run").arg("--file").arg(&input).args(["--cmd", "caret.docEnd", "--print", "--save"]).arg(&out).stdout(writer).output().unwrap();
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "status {:?}, stderr: {stderr}", run.status);
    assert!(out.is_file(), "{} was not saved: {stderr}", out.display());
    assert!(!stderr.contains("panicked"), "{stderr}");
    std::fs::remove_dir_all(&dir).unwrap();
}
