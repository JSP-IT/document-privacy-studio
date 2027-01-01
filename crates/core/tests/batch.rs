//! Inspecting several documents: what is chosen from folders, that one document
//! does not stop the others, and that no output has a value from a document.

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use document_privacy_core::batch::{
    Batch, Filter, MAX_DOCUMENTS, SelectError, Selection, inspect_batch, select,
};
use document_privacy_core::report::{CheckId, Reason, ReportStatus};
use document_privacy_core::{Language, Limits, inspect_path, render};
use document_privacy_fixtures::{self as fx, MARKER, marked_documents};
use serde_json::{Value, json};

/// A new, empty folder for one test.
fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("batch-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create folder");
    dir
}

fn write(dir: &Path, name: &str, bytes: impl AsRef<[u8]>) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("create folder");
    std::fs::write(path, bytes).expect("write file");
}

fn choose(paths: &[PathBuf]) -> Selection {
    select(paths, &Limits::default(), || true).expect("selection")
}

fn inspect(selection: &Selection) -> Batch {
    inspect_batch(selection, &Limits::default(), |_| ControlFlow::Continue(()))
}

fn names(selection: &Selection) -> Vec<&str> {
    selection.entries.iter().map(|e| e.name.as_str()).collect()
}

/// Good, damaged, hostile and unsupported files.
fn mixed(name: &str) -> PathBuf {
    let dir = folder(name);
    let good = fx::demo_docx().zip();
    write(&dir, "1-good.docx", &good);
    write(&dir, "2-cut.docx", &good[..good.len() / 2]);
    write(&dir, "3-empty.xlsx", b"");
    write(
        &dir,
        "4-bomb.docx",
        fx::minimal_docx()
            .with(
                "word/document.xml",
                "<!DOCTYPE x [<!ENTITY a \"aaaa\">]><x>&a;</x>",
            )
            .zip(),
    );
    write(&dir, "5-old.doc", b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1 old");
    write(&dir, "6-paper.rtf", b"{\\rtf1 }");
    write(&dir, "sub/7-good.odt", fx::demo_odt().zip());
    write(&dir, "notes.txt", b"text");
    dir
}

#[test]
fn a_folder_gives_its_documents_in_order_and_counts_the_other_files() {
    let dir = mixed("select");
    let chosen = choose(std::slice::from_ref(&dir));
    assert_eq!(
        names(&chosen),
        [
            "1-good.docx",
            "2-cut.docx",
            "3-empty.xlsx",
            "4-bomb.docx",
            "5-old.doc",
            "6-paper.rtf",
            "sub/7-good.odt"
        ]
    );
    assert_eq!(chosen.other_files, 1);

    // Files that are chosen themselves stay in order, whatever they are, and nothing is there twice.
    let chosen = choose(&[
        dir.join("notes.txt"),
        dir.join("5-old.doc"),
        dir.join("notes.txt"),
        dir.join("sub"),
        dir.join("missing.docx"),
    ]);
    assert_eq!(
        names(&chosen),
        ["notes.txt", "5-old.doc", "7-good.odt", "missing.docx"]
    );
}

#[cfg(unix)]
#[test]
fn links_in_a_folder_are_not_followed() {
    let dir = folder("links");
    write(&dir, "a.docx", fx::minimal_docx().zip());
    std::os::unix::fs::symlink(&dir, dir.join("again")).expect("link to a folder");
    std::os::unix::fs::symlink(dir.join("a.docx"), dir.join("b.docx")).expect("link to a file");
    let chosen = choose(&[dir]);
    assert_eq!(names(&chosen), ["a.docx"]);
    assert_eq!(chosen.other_files, 2);
}

#[test]
fn choosing_can_be_cancelled_and_has_a_limit() {
    let dir = mixed("cancel-select");
    let cancelled = select(&[dir], &Limits::default(), || false);
    assert_eq!(cancelled, Err(SelectError::Cancelled));
    let many: Vec<PathBuf> = (0..=MAX_DOCUMENTS)
        .map(|i| format!("no-such-folder/{i}.docx").into())
        .collect();
    let too_many = select(&many, &Limits::default(), || true);
    assert_eq!(too_many, Err(SelectError::TooMany));
}

#[test]
fn one_document_does_not_stop_the_others() {
    let dir = mixed("mixed");
    let batch = inspect(&choose(&[dir.clone(), dir.join("missing.docx")]));
    let rows: Vec<_> = batch
        .documents
        .iter()
        .map(|d| (d.number, d.summary.status, d.reason))
        .collect();
    assert_eq!(
        rows,
        [
            (1, ReportStatus::Complete, None),
            (2, ReportStatus::Failed, Some(Reason::Damaged)),
            (3, ReportStatus::Unsupported, Some(Reason::UnsupportedType)),
            (4, ReportStatus::Partial, None),
            (
                5,
                ReportStatus::Unsupported,
                Some(Reason::LegacyOrEncrypted)
            ),
            (6, ReportStatus::Unsupported, Some(Reason::UnsupportedType)),
            (7, ReportStatus::Complete, None),
            (8, ReportStatus::Failed, Some(Reason::Unreadable)),
        ]
    );
    let report: Value = serde_json::from_str(&batch.to_json(Filter::All)).expect("JSON");
    assert_eq!(
        report["totals"],
        json!({"selected": 8, "complete": 2, "partial": 1, "unsupported": 3, "failed": 2, "notStarted": 0, "otherFiles": 1})
    );
    assert_eq!(report["cancelled"], false);
    assert_eq!(report["documents"][1]["reason"], "damaged");
    assert!(!batch.all_inspected());
}

#[test]
fn a_cancelled_batch_says_so_and_keeps_what_it_has() {
    let chosen = choose(&[mixed("cancel")]);
    let mut seen = Vec::new();
    let batch = inspect_batch(&chosen, &Limits::default(), |p| {
        if p.number == 3 {
            return ControlFlow::Break(());
        }
        seen.push((p.number, p.total, p.name.to_owned()));
        ControlFlow::Continue(())
    });
    assert_eq!(
        seen,
        [(1, 7, "1-good.docx".into()), (2, 7, "2-cut.docx".into())]
    );
    assert!(batch.cancelled());
    assert!(!batch.all_inspected());
    assert_eq!(batch.totals().not_started, 5);
    for language in [Language::En, Language::Fi] {
        let text = batch.to_markdown(Filter::All, language);
        let said = match language {
            Language::En => "cancelled before every document",
            Language::Fi => "Tarkistus keskeytettiin",
        };
        assert!(text.contains(said), "{text}");
    }
    assert!(batch.to_summary().contains("\"cancelled\": true"));
}

/// The names of the files are in the reports and nothing else of the documents;
/// the summary does not have even them.
#[test]
fn outputs_have_nothing_from_marked_documents() {
    let dir = folder("marked");
    for (name, bytes) in marked_documents() {
        write(&dir, &name, bytes);
    }
    // The name of a broken part, a tag or a type can be in the detail of a report.
    let broken = fx::minimal_docx()
        .with("[Content_Types].xml", "<ZQMARK></ZQOTHER>")
        .zip();
    write(&dir, &format!("{MARKER}-broken.docx"), broken);
    let type_name = fx::minimal_odt()
        .with("mimetype", "application/ZQMARK")
        .zip();
    write(&dir, &format!("{MARKER}-type.odt"), type_name);

    let chosen = choose(&[dir]);
    let batch = inspect(&chosen);
    assert_eq!(batch.documents.len(), 7);
    for filter in [
        Filter::All,
        Filter::Incomplete,
        Filter::Check(CheckId::People),
    ] {
        for text in [
            batch.to_json(filter),
            batch.to_markdown(filter, Language::En),
            batch.to_markdown(filter, Language::Fi),
            batch.to_html(filter, Language::En),
            batch.to_html(filter, Language::Fi),
        ] {
            assert!(text.contains(MARKER));
            let without_names = names(&chosen)
                .iter()
                .fold(text, |t, name| t.replace(name, ""));
            assert!(
                !without_names
                    .to_lowercase()
                    .contains(&MARKER.to_lowercase()),
                "{without_names}"
            );
            assert!(!without_names.contains("batch-marked"), "the folder");
        }
    }
    assert!(
        !batch
            .to_summary()
            .to_lowercase()
            .contains(&MARKER.to_lowercase())
    );
}

/// Each summary in the batch summary is the version 1 file of that document.
#[test]
fn a_batch_summary_has_the_summaries_of_the_documents() {
    let chosen = choose(&[mixed("summaries")]);
    let batch: Value = serde_json::from_str(&inspect(&chosen).to_summary()).expect("JSON");
    assert_eq!(batch["format"], "document-privacy-batch-summary");
    assert_eq!(batch["version"], 1);
    let documents = batch["documents"].as_array().expect("documents");
    assert_eq!(documents.len(), chosen.entries.len());
    for (entry, summary) in chosen.entries.iter().zip(documents) {
        let alone = render::to_summary(&inspect_path(&entry.path, &Limits::default()));
        let alone: Value = serde_json::from_str(&alone).expect("JSON");
        assert_eq!(&alone, summary, "{}", entry.name);
    }
}

#[test]
fn filters_keep_what_may_have_findings() {
    let batch = inspect(&choose(&[mixed("filter")]));
    let numbers =
        |filter| -> Vec<usize> { batch.documents(filter).iter().map(|d| d.number).collect() };
    assert_eq!(numbers(Filter::All), [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(numbers(Filter::Incomplete), [2, 3, 4, 5, 6]);
    // Nothing was found in document 4, but its body could not be read.
    assert_eq!(
        numbers(Filter::Check(CheckId::TrackedChanges)),
        [1, 2, 3, 4, 5, 6, 7]
    );
    assert_eq!(numbers(Filter::Check(CheckId::People)), [1, 2, 3, 5, 6, 7]);

    let report: Value =
        serde_json::from_str(&batch.to_json(Filter::Check(CheckId::People))).expect("JSON");
    assert_eq!(report["filter"], "people");
    assert_eq!(report["totals"]["selected"], 7);
    for list in [&report["findings"], &report["documents"][0]["findings"]] {
        let list = list.as_array().expect("findings");
        assert!(!list.is_empty());
        assert!(list.iter().all(|f| f["check"] == "people"));
    }
    assert_eq!(
        report["documents"][0]["checks"],
        json!([{"check": "people", "status": "inspected"}])
    );
    let text = batch.to_markdown(Filter::Check(CheckId::People), Language::Fi);
    assert!(
        text.contains("jäi kesken: Henkilöt ja tunnisteet"),
        "{text}"
    );
}

#[test]
fn names_are_escaped_and_every_text_is_in_finnish() {
    let dir = folder("names");
    write(&dir, "a_b [x](y) &amp;.docx", fx::demo_docx().zip());
    let batch = inspect(&choose(&[dir]));
    let markdown = batch.to_markdown(Filter::All, Language::En);
    assert!(markdown.contains("a\\_b \\[x\\](y) \\&amp;.docx"));
    let html = batch.to_html(Filter::All, Language::Fi);
    assert!(html.contains("a_b [x](y) &amp;amp;.docx"));
    assert!(html.contains("<html lang=\"fi\">"));

    let (en, fi) = (Language::En.labels(), Language::Fi.labels());
    for (en, fi) in [
        (&en.checks, &fi.checks),
        (&en.rules, &fi.rules),
        (&en.reasons, &fi.reasons),
        (&en.not_inspected, &fi.not_inspected),
    ] {
        assert!(en.keys().eq(fi.keys()));
        for (id, text) in en {
            // A name that is the same in both.
            assert!(text != &fi[id] || *id == "pdf.javascript", "{id}");
        }
    }
    assert_eq!(en.reasons.len(), Reason::ALL.len());
}
