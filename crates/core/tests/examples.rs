//! The committed demo documents and example reports match what the code
//! produces, and every rule is documented.
//!
//! After an intended change, regenerate with:
//! `UPDATE_EXAMPLES=1 cargo test -p document-privacy-core --test examples`

use std::path::PathBuf;

use document_privacy_core::batch::{Filter, inspect_batch, select};
use document_privacy_core::{Language, Limits, inspect_bytes, render, rules};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn check_file(path: PathBuf, expected: &[u8]) {
    if std::env::var_os("UPDATE_EXAMPLES").is_some() {
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create dir");
        std::fs::write(&path, expected).expect("write example");
        return;
    }
    let actual = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(
        actual == expected,
        "{} is out of date; run UPDATE_EXAMPLES=1 cargo test -p document-privacy-core --test examples",
        path.display()
    );
}

/// Entry names and uncompressed contents, in archive order. The ZIP container
/// bytes themselves can differ by platform (for example in the stored file
/// attributes), so demo documents are compared by content. Embedded ZIP
/// packages, such as a workbook inside a presentation, are expanded the same
/// way.
fn entries(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    if bytes.starts_with(b"%PDF") {
        return vec![("PDF".to_owned(), bytes.to_vec())];
    }
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("valid zip");
    let mut out = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).expect("entry");
        let mut content = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut content).expect("read entry");
        let name = f.name().expect("entry name").into_owned();
        if content.starts_with(b"PK\x03\x04") {
            for (inner, inner_content) in entries(&content) {
                out.push((format!("{name}!/{inner}"), inner_content));
            }
        } else {
            out.push((name, content));
        }
    }
    out
}

#[test]
fn demo_documents_and_reports_are_up_to_date() {
    let update = std::env::var_os("UPDATE_EXAMPLES").is_some();
    for (name, bytes) in document_privacy_fixtures::demo_documents() {
        let path = repo().join("examples/documents").join(name);
        if update {
            std::fs::create_dir_all(path.parent().expect("parent")).expect("create dir");
            std::fs::write(&path, &bytes).expect("write example");
        }
        let committed = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(
            entries(&committed) == entries(&bytes),
            "{} is out of date; run UPDATE_EXAMPLES=1 cargo test -p document-privacy-core --test examples",
            path.display()
        );
        // Reports describe the committed files, so their size and hash match on
        // every platform.
        let report = inspect_bytes(name, &committed, &Limits::default());
        let reports = repo().join("examples/reports");
        check_file(
            reports.join(format!("{name}.json")),
            render::to_json(&report).as_bytes(),
        );
        check_file(
            reports.join("summary").join(format!("{name}.json")),
            render::to_summary(&report).as_bytes(),
        );
        for (folder, language) in [
            (reports.clone(), Language::En),
            (reports.join("fi"), Language::Fi),
        ] {
            check_file(
                folder.join(format!("{name}.md")),
                render::to_markdown(&report, language).as_bytes(),
            );
            check_file(
                folder.join(format!("{name}.html")),
                render::to_html(&report, language).as_bytes(),
            );
        }
    }
}

/// One report and one summary of all the demo documents, as the command-line
/// tool makes them of the folder.
#[test]
fn the_batch_examples_are_up_to_date() {
    let limits = Limits::default();
    let folder = repo().join("examples/documents");
    let selection = select(&[folder], &limits, || true).expect("documents");
    let batch = inspect_batch(&selection, &limits, |_| std::ops::ControlFlow::Continue(()));
    let examples = repo().join("examples/reports/batch");
    for (name, text) in [
        ("batch-report.json", batch.to_json(Filter::All)),
        (
            "batch-report.md",
            batch.to_markdown(Filter::All, Language::En),
        ),
        (
            "batch-report.html",
            batch.to_html(Filter::All, Language::En),
        ),
        (
            "fi/batch-report.md",
            batch.to_markdown(Filter::All, Language::Fi),
        ),
        (
            "fi/batch-report.html",
            batch.to_html(Filter::All, Language::Fi),
        ),
        ("batch-summary.json", batch.to_summary()),
    ] {
        check_file(examples.join(name), text.as_bytes());
    }
}

/// Nothing of the English report is left in the Finnish one, and what is not a
/// text is the same.
#[test]
fn finnish_reports_have_every_text_in_finnish() {
    for (name, bytes) in document_privacy_fixtures::demo_documents() {
        let english = inspect_bytes(name, &bytes, &Limits::default());
        let finnish = Language::Fi.report(&english);
        assert_ne!(english.document.format_label, finnish.document.format_label);
        assert_eq!(english.document.sha256, finnish.document.sha256);
        for (en, fi) in english.checks.iter().zip(&finnish.checks) {
            assert_eq!((en.id, en.findings), (fi.id, fi.findings));
            assert_ne!(en.label, fi.label);
        }
        assert_eq!(english.findings.len(), finnish.findings.len());
        for (en, fi) in english.findings.iter().zip(&finnish.findings) {
            assert_eq!((en.id, en.count), (fi.id, fi.count));
            assert_eq!(en.locations, fi.locations);
            assert_ne!(en.title, fi.title, "{}", en.id);
            assert_ne!(en.explanation, fi.explanation, "{}", en.id);
        }
        for (en, fi) in english.not_inspected.iter().zip(&finnish.not_inspected) {
            assert_ne!(en.description, fi.description, "{}", en.id);
        }
        let html = render::to_html(&english, Language::Fi);
        assert!(html.contains("<html lang=\"fi\">"));
        assert!(render::to_html(&english, Language::En).contains("<html lang=\"en\">"));
    }
}

#[test]
fn every_rule_is_documented() {
    let doc = std::fs::read_to_string(repo().join("docs/finding-schema.md"))
        .expect("docs/finding-schema.md");
    for rule in rules::ALL {
        assert!(
            doc.contains(&format!("`{}`", rule.id)),
            "{} is not documented",
            rule.id
        );
    }
}
