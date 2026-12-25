//! #7593: `convert` of a password-protected file refuses an output that can't carry the password,
//! so nothing protected is written in the clear unasked, and keeps the password on one that can.
use std::process::Command;
use wordcraft_doc::{Document, StoryRef};

#[test]
fn convert_refuses_what_cannot_carry_the_password() {
    let dir = std::env::temp_dir().join(format!("wc-convert-password-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("in.docx");
    wordcraft_engine::io::save_path_with(&input, &Document::from_text("Confidential memo"), Some("fixture-memo"), &Default::default()).unwrap();
    let convert = |out: &std::path::Path| {
        let run = Command::new(env!("CARGO_BIN_EXE_wordcraft-cli"))
            .arg("convert")
            .arg(&input)
            .arg(out)
            .env("WORDCRAFT_PASSWORD", "fixture-memo")
            .output()
            .unwrap();
        (run.status.success(), String::from_utf8_lossy(&run.stderr).into_owned())
    };
    let txt = dir.join("out.txt");
    let (ok, why) = convert(&txt);
    assert!(!ok && why.contains("unencrypted copy"), "{why}");
    assert!(!txt.exists());
    let docx = dir.join("out.docx");
    let (ok, why) = convert(&docx);
    assert!(ok, "{why}");
    let (doc, encrypted) = wordcraft_engine::io::open_path_with(&docx, Some("fixture-memo")).unwrap();
    assert!(encrypted && doc.plain_text(StoryRef::Body).contains("Confidential memo"));
    std::fs::remove_dir_all(dir).unwrap();
}
