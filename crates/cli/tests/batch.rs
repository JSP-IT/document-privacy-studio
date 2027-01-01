//! Several documents and folders with the command-line tool.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use document_privacy_fixtures as fx;

/// A folder with a good, a damaged and an unsupported document.
fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("batch-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create folder");
    let good = fx::demo_docx().zip();
    std::fs::write(dir.join("a.docx"), &good).expect("write");
    std::fs::write(dir.join("b.docx"), &good[..good.len() / 2]).expect("write");
    std::fs::write(dir.join("c.rtf"), "{\\rtf1 }").expect("write");
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_document-privacy-inspect"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run the tool")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("UTF-8")
}

#[test]
fn a_folder_has_a_row_for_every_document() {
    let dir = folder("folder");
    let out = run(&dir, &["."]);
    assert_eq!(out.status.code(), Some(5));
    assert_eq!(
        text(&out.stderr),
        "[1/3] a.docx\n[2/3] b.docx\n[3/3] c.rtf\n"
    );
    let report = text(&out.stdout);
    for row in [
        "| 1 | a.docx | DOCX | Complete",
        "| 2 | b.docx | – | Failed",
        "| 3 | c.rtf | – | Unsupported",
    ] {
        assert!(report.contains(row), "{report}");
    }
    assert!(!report.contains("Ada Lovelace"));
    // Nothing was changed or added.
    assert_eq!(std::fs::read_dir(&dir).expect("folder").count(), 3);
}

#[test]
fn files_can_be_listed_and_filtered() {
    let dir = folder("files");
    let out = run(
        &dir,
        &["--quiet", "--only", "incomplete", "a.docx", "b.docx"],
    );
    assert_eq!(out.status.code(), Some(5));
    assert!(out.stderr.is_empty());
    let report = text(&out.stdout);
    assert!(
        report.contains("b.docx") && !report.contains("a.docx"),
        "{report}"
    );

    let out = run(&dir, &["--batch", "--format", "json", "a.docx"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stdout).contains("\"document-privacy-batch-report\""));
    // One document without the option is the same as before.
    let out = run(&dir, &["--format", "json", "a.docx"]);
    assert!(text(&out.stdout).contains("\"schema_version\""));
}

#[test]
fn a_batch_summary_has_no_file_names() {
    let dir = folder("summary");
    let out = run(&dir, &["--format", "summary", "--output", "s.json", "."]);
    assert_eq!(out.status.code(), Some(5));
    let summary = std::fs::read_to_string(dir.join("s.json")).expect("summary");
    assert!(summary.contains("\"document-privacy-batch-summary\""));
    for private in ["a.docx", "b.docx", "c.rtf", "Ada"] {
        assert!(!summary.contains(private), "{private}");
    }
}

#[test]
fn a_batch_never_writes_over_a_document() {
    let dir = folder("overwrite");
    let before = std::fs::read(dir.join("b.docx")).expect("read");
    let out = run(&dir, &["--force", "--output", "b.docx", "--quiet", "."]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(std::fs::read(dir.join("b.docx")).expect("read"), before);
}

#[test]
fn wrong_options_are_told() {
    let dir = folder("usage");
    for args in [
        &["--only", "comments", "a.docx"][..],
        &["--only", "nothing", "."],
        &["--only", "comments", "--format", "summary", "."],
        &["--language", "fi", "--format", "json", "."],
    ] {
        let out = run(&dir, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty());
    }
    std::fs::create_dir(dir.join("empty")).expect("folder");
    let out = run(&dir, &["empty"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("no documents"));
}
