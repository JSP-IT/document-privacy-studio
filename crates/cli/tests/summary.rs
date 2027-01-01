//! `--format summary` of the command-line tool.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use document_privacy_fixtures::{MARKER, marked_documents};

/// A folder of its own for one test.
fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create folder");
    dir
}

fn run(args: &[&str], document: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_document-privacy-inspect"))
        .args(args)
        .arg(document)
        .output()
        .expect("run the tool")
}

#[test]
fn a_summary_is_printed_or_written_without_anything_from_the_document() {
    let dir = folder("summary");
    for (name, bytes) in marked_documents() {
        let document = dir.join(&name);
        std::fs::write(&document, bytes).expect("write document");

        let printed = run(&["--format", "summary"], &document);
        assert!(printed.status.success());
        assert!(printed.stderr.is_empty());
        let text = String::from_utf8(printed.stdout).expect("UTF-8");
        assert!(text.contains(r#""format": "document-privacy-summary""#));
        assert!(!text.to_lowercase().contains(&MARKER.to_lowercase()));

        let target = dir.join("privacy-summary.json");
        let out = target.to_str().expect("UTF-8 path");
        let args = ["--format", "summary", "--output", out, "--force"];
        assert!(run(&args, &document).status.success());
        assert_eq!(std::fs::read_to_string(&target).expect("summary"), text);
    }
}

#[test]
fn a_summary_of_an_unsupported_file_keeps_the_exit_status() {
    let document = folder("unsupported").join("ZQMARK.txt");
    std::fs::write(&document, "ZQMARK").expect("write document");
    let out = run(&["--format", "summary"], &document);
    assert_eq!(out.status.code(), Some(3));
    let text = String::from_utf8(out.stdout).expect("UTF-8");
    assert!(text.contains(r#""status": "unsupported""#));
    assert!(!text.contains(MARKER));
}

#[test]
fn a_summary_has_no_language() {
    let args = ["--format", "summary", "--language", "fi"];
    let out = run(&args, Path::new("any.docx"));
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}
