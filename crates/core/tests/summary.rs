//! The privacy summary has nothing from the document: not one of the marks that
//! are everywhere in the marked documents, and no text that is not an id or a
//! name of this program.

use std::collections::BTreeSet;

use document_privacy_core::report::{
    CheckId, ReportStatus, never_inspected, never_inspected_in_pdf,
};
use document_privacy_core::summary::{SUMMARY_FORMAT, SUMMARY_TOOL_NAME};
use document_privacy_core::{Limits, Report, Summary, inspect_bytes, inspect_path, render, rules};
use document_privacy_fixtures::{self as fx, MARKER, marked_documents};
use serde_json::{Value, json};

fn inspect(name: &str, bytes: &[u8]) -> Report {
    inspect_bytes(name, bytes, &Limits::default())
}

fn collect(value: &Value, keys: &mut BTreeSet<String>, texts: &mut BTreeSet<String>) {
    match value {
        Value::String(s) => {
            texts.insert(s.clone());
        }
        Value::Array(a) => a.iter().for_each(|v| collect(v, keys, texts)),
        Value::Object(o) => {
            for (k, v) in o {
                keys.insert(k.clone());
                collect(v, keys, texts);
            }
        }
        _ => {}
    }
}

/// Fails if the summary has anything else than the fields of the format and the
/// ids and names of this program.
fn assert_nothing_from_the_document(report: &Report) -> Value {
    let text = render::to_summary(report);
    assert!(
        !text.to_lowercase().contains(&MARKER.to_lowercase()),
        "{text}"
    );
    if let Some(hash) = &report.document.sha256 {
        assert!(!text.contains(hash.as_str()));
    }

    let summary: Value = serde_json::from_str(&text).expect("valid JSON");
    let (mut keys, mut texts) = (BTreeSet::new(), BTreeSet::new());
    collect(&summary, &mut keys, &mut texts);
    let expected = [
        "format",
        "version",
        "tool",
        "name",
        "document",
        "status",
        "checks",
        "check",
        "findings",
        "rule",
        "count",
        "notInspected",
    ];
    for key in &keys {
        assert!(expected.contains(&key.as_str()), "unexpected field {key}");
    }
    let mut known: BTreeSet<&str> = [
        SUMMARY_FORMAT,
        SUMMARY_TOOL_NAME,
        env!("CARGO_PKG_VERSION"),
        // Formats, statuses of a report and of a check.
        "docx",
        "xlsx",
        "pptx",
        "odt",
        "pdf",
        "unsupported",
        "unknown",
        "complete",
        "partial",
        "failed",
        "inspected",
        "not_inspected",
    ]
    .into();
    known.extend(CheckId::ALL.iter().map(|c| c.as_str()));
    known.extend(rules::ALL.iter().map(|r| r.id));
    known.extend(never_inspected().iter().map(|n| n.id));
    known.extend(never_inspected_in_pdf().iter().map(|n| n.id));
    for text in &texts {
        assert!(known.contains(text.as_str()), "unexpected text {text:?}");
    }
    summary
}

#[test]
fn a_summary_has_nothing_from_a_marked_document() {
    let mut used = BTreeSet::new();
    for (name, bytes) in marked_documents() {
        let report = inspect(&name, &bytes);
        assert_eq!(
            report.status,
            ReportStatus::Complete,
            "{name}: {:#?}",
            report.checks
        );
        used.extend(report.findings.iter().map(|f| f.id));

        // The marks do reach the report, so the test would notice them here.
        let full = render::to_json(&report);
        let mut marks = vec![
            "author",
            "title",
            "subject",
            "created",
            "modified",
            "application",
            "property-name",
            "property-value",
            "file-name",
        ];
        if !name.ends_with(".pdf") {
            marks.extend(["last-modified-by", "link-target-path"]);
        }
        marks.extend(match name.rsplit('.').next() {
            Some("docm") => vec![
                "company",
                "manager",
                "account-id",
                "template",
                "hyperlink",
                "hyperlink-base",
                "embedded",
                "vbaProject",
                "signature",
                "unsafe",
                "twice",
                "encrypted",
            ],
            Some("xlsx") => vec![
                "company",
                "hidden-sheet",
                "very-hidden-sheet",
                "revision-author",
            ],
            Some("pptx") => vec!["company", "embedded"],
            Some("pdf") => vec![
                "comment-author",
                "signer",
                "reason",
                "producer",
                "document-id",
                "history",
                "hyperlink",
                "linked-file",
                "attachment",
                "field-name",
                "field-value",
                "password-field",
                "layer",
                "application-data",
            ],
            _ => vec![
                "printed-by",
                "printer",
                "keyword",
                "hyperlink",
                "linked-image",
                "macro",
                "module",
                "script",
            ],
        });
        for mark in marks {
            let mark = format!("{MARKER}-{mark}").to_lowercase();
            assert!(
                full.to_lowercase().contains(&mark),
                "{name}: the report has no {mark}"
            );
        }

        let summary = assert_nothing_from_the_document(&report);
        assert_eq!(
            summary["findings"].as_array().expect("findings").len(),
            report.findings.len()
        );
        // The label and the number of notes are not in it either.
        assert_eq!(
            summary["checks"][0],
            json!({"check": "people", "status": "inspected"})
        );
    }
    // A new rule needs a marked document that makes the inspector use it.
    let all: BTreeSet<&str> = rules::ALL.iter().map(|r| r.id).collect();
    assert_eq!(
        all.difference(&used).collect::<Vec<_>>(),
        Vec::<&&str>::new()
    );
}

#[test]
fn a_summary_of_an_incomplete_inspection_has_no_reasons() {
    // A part that cannot be read is named in the notes of the report.
    let broken = "word/ZQMARK-comments.xml";
    let partial = fx::demo_docx()
        .without("word/comments.xml")
        .replace("/word/comments.xml", &format!("/{broken}"))
        .with(broken, "<ZQMARK>")
        .zip();
    let report = inspect("ZQMARK.docx", &partial);
    assert!(render::to_json(&report).contains(broken));
    let summary = assert_nothing_from_the_document(&report);
    assert_eq!(summary["status"], "partial");
    assert_eq!(
        summary["checks"][2],
        json!({"check": "comments", "status": "partial"})
    );

    let summary = assert_nothing_from_the_document(&inspect("ZQMARK.pdf", b"%PDF-1.7 ZQMARK"));
    assert_eq!(summary["status"], "failed");
    assert_eq!(summary["document"], json!({"format": "unknown"}));
    assert_eq!(summary["findings"], json!([]));

    let missing = std::path::Path::new("no-such-folder/ZQMARK.docx");
    let summary = assert_nothing_from_the_document(&inspect_path(missing, &Limits::default()));
    assert_eq!(summary["status"], "failed");
    assert_eq!(summary["document"], json!({"format": "unknown"}));
}

#[test]
fn counts_are_numbers_of_items() {
    let report = inspect("demo.docx", &fx::demo_docx().zip());
    let count = |summary: &Summary, rule: &str| {
        let found: Vec<u64> = summary
            .findings
            .iter()
            .filter(|f| f.rule == rule)
            .map(|f| f.count)
            .collect();
        assert_eq!(found.len(), 1, "{rule}");
        found[0]
    };
    let summary = Summary::of(&report);
    assert_eq!(count(&summary, "ooxml.core.creator"), 1); // one value
    assert_eq!(count(&summary, "ooxml.core.dates"), 3); // a list
    assert_eq!(count(&summary, "ooxml.comments"), 2); // a count
    assert!(summary.findings.iter().all(|f| f.count > 0));

    // Two findings of one rule become one entry.
    let mut twice = report.clone();
    twice.findings.extend(report.findings);
    let twice = Summary::of(&twice);
    assert_eq!(twice.findings.len(), summary.findings.len());
    assert_eq!(count(&twice, "ooxml.core.creator"), 2);
    assert_eq!(count(&twice, "ooxml.comments"), 4);
}

#[test]
fn the_format_is_as_documented() {
    let summary = render::to_summary(&inspect("demo.docx", &fx::demo_docx().zip()));
    let start = format!(
        r#"{{
  "format": "document-privacy-summary",
  "version": 1,
  "tool": {{
    "name": "Document Privacy Studio",
    "version": "{}"
  }},
  "document": {{
    "format": "docx"
  }},
  "status": "complete",
  "checks": [
    {{
      "check": "people",
      "status": "inspected"
    }},"#,
        env!("CARGO_PKG_VERSION")
    );
    assert!(summary.starts_with(&start), "{summary}");
}
