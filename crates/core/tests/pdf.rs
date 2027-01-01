//! PDF files: what is found, what is told not to be inspected, and damaged and
//! hostile files.

use std::time::Instant;

use document_privacy_core::report::{
    Check, CheckId, CheckStatus, Finding, Format, Report, ReportStatus,
};
use document_privacy_core::{Language, Limits, inspect_bytes, render};
use document_privacy_fixtures::{Pdf, deflate, demo_pdf, minimal_pdf, stream};

fn inspect(bytes: &[u8]) -> Report {
    inspect_bytes("test.pdf", bytes, &Limits::default())
}

fn check(report: &Report, id: CheckId) -> &Check {
    report.checks.iter().find(|c| c.id == id).expect("check")
}

fn find<'a>(report: &'a Report, id: &str) -> Option<&'a Finding> {
    report.findings.iter().find(|f| f.id == id)
}

/// The labels and values of a finding, or its value.
#[track_caller]
fn details(report: &Report, id: &str) -> String {
    let finding = find(report, id).unwrap_or_else(|| panic!("no {id}"));
    let items = finding.items.iter();
    let mut items: Vec<String> = items.map(|i| format!("{}={}", i.label, i.value)).collect();
    items.extend(finding.value.clone());
    items.join("; ")
}

/// Every check has the note, so nothing looks like it was inspected completely.
#[track_caller]
fn assert_told_everywhere(report: &Report, text: &str) {
    assert_eq!(report.status, ReportStatus::Partial);
    for check in &report.checks {
        assert_eq!(check.status, CheckStatus::Partial, "{:?}", check.id);
        assert!(
            check.notes.iter().any(|n| n.contains(text)),
            "{:?}",
            check.notes
        );
    }
}

#[track_caller]
fn assert_failed(report: &Report, text: &str) {
    assert_eq!(report.status, ReportStatus::Failed);
    let detail = report.status_detail.as_deref().unwrap_or("");
    assert!(detail.contains(text), "{detail}");
    assert!(report.findings.is_empty());
}

fn with_limits(bytes: &[u8], change: impl Fn(&mut Limits)) -> Report {
    let mut limits = Limits::default();
    change(&mut limits);
    inspect_bytes("test.pdf", bytes, &limits)
}

// --- What is found -------------------------------------------------------------------------

#[test]
fn demo_pdf_metadata_is_identified() {
    let r = inspect(&demo_pdf().write());
    assert_eq!(r.document.format, Format::Pdf);
    assert_eq!(r.status, ReportStatus::Complete, "{:#?}", r.checks);
    for (id, expected) in [
        ("pdf.info.author", "Ada Lovelace"),
        ("pdf.xmp.creator", "Ada Lovelace"),
        // From the later version of the file.
        (
            "pdf.info.dates",
            "Created=D:20260401090000Z; Modified=D:20260403081500Z",
        ),
        (
            "pdf.info.descriptive",
            "Title=Report (demo); Subject=Synthetic demo document; Keywords=demo, synthetic",
        ),
        (
            "pdf.info.application",
            "Application=ExampleWriter 1.0; PDF producer=ExamplePDF 2.3",
        ),
        ("pdf.info.custom", "Company=Example Engines Ltd"),
        (
            "pdf.xmp.properties",
            "CreatorTool=ExampleWriter 1.0; title=Report (demo); DocumentID=uuid:00000000-0000-4000-8000-000000000042",
        ),
        (
            "pdf.xmp.history",
            "2026-04-01T09:00:00Z=created, ExampleWriter 1.0; 2026-04-02T10:30:00Z=converted",
        ),
        ("pdf.annotations", "Charles Babbage=1 comment"),
        (
            "pdf.links.hyperlinks",
            "Hyperlink=https://example.org/report",
        ),
        ("pdf.attachments", "budget.csv=18 bytes"),
        ("pdf.form_fields", "reviewer=Mary Somerville"),
        ("pdf.hidden_layers", "Draft notes=hidden"),
        ("pdf.pages_without_text", "Pages=2"),
        ("pdf.invisible_text", "Pages=3"),
    ] {
        assert_eq!(details(&r, id), expected, "{id}");
    }
    assert_eq!(
        find(&r, "pdf.earlier_versions").and_then(|f| f.count),
        Some(1)
    );
    assert_eq!(r.findings.len(), 16);
    // What is written on the pages or in the comment is not in the report.
    let json = render::to_json(&r);
    for text in ["A page with text", "Is this number right", "paper,12"] {
        assert!(!json.contains(text), "{text}");
    }
}

#[test]
fn compressed_files_have_the_same_findings() {
    // Without the later version, which only the plain file has.
    let plain = demo_pdf().replace("D:20260403081500Z", "D:20260402103000Z");
    let mut expected = inspect(&plain.write()).findings;
    expected.retain(|f| f.id != "pdf.earlier_versions");
    let r = inspect(&plain.write_compressed());
    assert_eq!(r.status, ReportStatus::Complete, "{:#?}", r.checks);
    assert_eq!(r.findings, expected);
}

#[test]
fn a_clean_pdf_still_tells_what_was_not_inspected() {
    let r = inspect(&minimal_pdf().write());
    assert_eq!(r.status, ReportStatus::Complete);
    assert!(r.findings.is_empty(), "{:#?}", r.findings);
    let ids: Vec<&str> = r.not_inspected.iter().map(|n| n.id).collect();
    for id in [
        "body_text",
        "pdf_pictures",
        "pdf_covered_text",
        "pdf_other_contents",
    ] {
        assert!(ids.contains(&id), "{id}");
    }
    let text = render::to_markdown(&r, Language::En);
    assert!(text.contains("not a guarantee"));
    assert!(text.contains("no text recognition (OCR)"));
}

#[test]
fn text_is_found_wherever_a_page_can_have_it() {
    let form = |content: &str| {
        minimal_pdf()
            .replace("/Font <<", "/XObject << /X 7 0 R >> /Font <<")
            .stream(5, "", "q /X Do Q")
            .stream(7, "/Type /XObject /Subtype /Form /BBox [0 0 9 9]", content)
    };
    let page = |content: &str| minimal_pdf().stream(5, "", content);
    for (pdf, without, invisible) in [
        (page("BT [(a) 20 (b)] TJ ET"), false, false),
        (page("BT (a) ' ET"), false, false),
        (page("BT () Tj ET"), true, false),
        (page("% (a) Tj"), true, false),
        (page("BI /W 2 ID (a) Tj \nEI Q"), true, false),
        (page("BI /W 2 ID \x01\x02 EI BT (a) Tj ET"), false, false),
        // The state ends with its `Q`.
        (page("q 3 Tr Q BT (a) Tj ET"), false, false),
        (page("3 Tr BT (a) Tj 0 Tr (b) Tj ET"), false, true),
        (form("BT (a) Tj ET"), false, false),
        (form("BT 3 Tr (a) Tj ET"), false, true),
        // A picture that uses itself.
        (form("/X Do"), true, false),
    ] {
        let r = inspect(&pdf.write());
        assert_eq!(r.status, ReportStatus::Complete, "{pdf:?}");
        assert_eq!(find(&r, "pdf.pages_without_text").is_some(), without);
        assert_eq!(find(&r, "pdf.invisible_text").is_some(), invisible);
    }
}

#[test]
fn actions_are_named_and_never_run() {
    let pdf = minimal_pdf()
        .with(
            10,
            r"<< /S /Launch /Win << /F (C:\\Users\\ada\\tool.exe) >> >>",
        )
        .with(
            11,
            "<< /S /GoToR /F << /Type /Filespec /F (other.pdf) >> /D [0 /Fit] >>",
        )
        .with(
            12,
            "<< /S /SubmitForm /F << /FS /URL /F (https://example.org/form) >> >>",
        )
        .with(
            13,
            "<< /S /JavaScript /JS (app.alert\\(1\\)) /Next 10 0 R >>",
        )
        .replace("/Type /Catalog", "/Type /Catalog /OpenAction 13 0 R");
    let r = inspect(&pdf.write());
    assert_eq!(
        details(&r, "pdf.links.external_resources"),
        r"Action that opens a file=C:\Users\ada\tool.exe; Link to another file=other.pdf; Address where the form is sent=https://example.org/form"
    );
    assert_eq!(
        details(&r, "pdf.links.file_paths"),
        r"Action that opens a file=C:\Users\ada\tool.exe"
    );
    assert!(find(&r, "pdf.javascript").is_some());
    assert!(find(&r, "pdf.automatic_actions").is_some());
    assert!(!render::to_json(&r).contains("app.alert"));
}

#[test]
fn passwords_of_a_form_are_not_shown() {
    let pdf = minimal_pdf().with(
        7,
        "<< /Type /Annot /Subtype /Widget /FT /Tx /Ff 8192 /T (pin) /V (Hunter-2) /Rect [0 0 1 1] >>",
    );
    let r = inspect(&pdf.write());
    assert_eq!(
        details(&r, "pdf.form_fields"),
        "pin=password, not shown here"
    );
    assert!(!render::to_json(&r).contains("Hunter-2"));
}

#[test]
fn values_are_escaped() {
    let pdf = minimal_pdf().with(
        2,
        "<< /Author <FEFF003C0062003E202E0061> /Title (<script>alert\\(1\\)</script>) >>",
    );
    let r = inspect(&pdf.write());
    assert_eq!(details(&r, "pdf.info.author"), "<b>[U+202E]a");
    for language in [Language::En, Language::Fi] {
        let html = render::to_html(&r, language);
        assert!(!html.contains("<script") && !html.contains("<b>"));
    }
}

// --- What is told not to be inspected ------------------------------------------------------

#[test]
fn encrypted_files_are_not_inspected() {
    let bytes = demo_pdf().with(30, "<< /Filter /Standard /V 1 >>").write();
    let text =
        String::from_utf8_lossy(&bytes).replace("/Root 1 0 R", "/Root 1 0 R /Encrypt 30 0 R");
    for bytes in [text.as_bytes(), &text.as_bytes()[..text.len() - 40]] {
        let r = inspect(bytes);
        assert_eq!(r.status, ReportStatus::Unsupported);
        assert_eq!(r.document.format, Format::Unsupported);
        assert!(
            r.status_detail
                .as_deref()
                .unwrap_or("")
                .contains("encrypted")
        );
        assert!(r.findings.is_empty());
        let not_inspected = |c: &Check| c.status == CheckStatus::NotInspected;
        assert!(r.checks.iter().all(not_inspected));
    }
}

#[test]
fn unsupported_parts_make_a_check_partial() {
    let hidden = |pdf: Pdf, note: &str| {
        let r = inspect(&pdf.write());
        let hidden = check(&r, CheckId::HiddenContent);
        assert_eq!(hidden.status, CheckStatus::Partial);
        assert!(hidden.notes[0].contains(note), "{:?}", hidden.notes);
        let fi = Language::Fi.report(&r);
        assert_ne!(
            check(&fi, CheckId::HiddenContent).notes,
            hidden.notes,
            "the note has no Finnish text"
        );
        assert_eq!(check(&r, CheckId::People).status, CheckStatus::Inspected);
        // It is not known that the page has no text.
        assert!(find(&r, "pdf.pages_without_text").is_none());
    };
    let form = "/Type /Catalog /AcroForm << /Fields [] /XFA (x) >>";
    hidden(
        minimal_pdf().replace("/Type /Catalog", form),
        "XFA form, which is not supported",
    );
    hidden(
        minimal_pdf().stream(5, "/Filter /LZWDecode", "x"),
        "not known if they have text",
    );
    hidden(
        minimal_pdf().replace("/Kids [4 0 R]", "/Kids [4 0 R 99 0 R]"),
        "not known if they have text",
    );
}

// --- Damaged files -------------------------------------------------------------------------

#[test]
fn a_damaged_table_is_made_again() {
    for (bytes, name) in [
        (demo_pdf().write(), "plain"),
        (demo_pdf().write_compressed(), "compressed"),
    ] {
        let end = bytes.len() - 40;
        let r = inspect(&bytes[..end]);
        assert_eq!(r.status, ReportStatus::Partial, "{name}");
        let archive = &check(&r, CheckId::Archive).notes[0];
        assert!(archive.contains("they were searched for"), "{archive}");
        let changes = &check(&r, CheckId::TrackedChanges).notes[0];
        assert!(changes.contains("Earlier versions"), "{changes}");
        assert_eq!(details(&r, "pdf.info.author"), "Ada Lovelace");
        assert_eq!(details(&r, "pdf.form_fields"), "reviewer=Mary Somerville");
        // The newest version of the object, as when the table is good.
        if name == "plain" {
            assert!(details(&r, "pdf.info.dates").contains("20260403081500"));
        }
        let fi = render::to_markdown(&r, Language::Fi);
        assert!(!fi.contains("damaged") && !fi.contains("Earlier"), "{fi}");
    }
}

#[test]
fn moved_objects_are_searched_for() {
    let mut bytes = demo_pdf().write();
    let entry = bytes
        .windows(6)
        .position(|w| w == b"\n12 1\n")
        .expect("the entry of object 12");
    bytes[entry + 6..entry + 16].copy_from_slice(b"0000000020");
    let r = inspect(&bytes);
    assert_eq!(check(&r, CheckId::Archive).status, CheckStatus::Partial);
    assert_eq!(details(&r, "pdf.annotations"), "Charles Babbage=1 comment");
}

#[test]
fn an_unreadable_object_is_told_in_every_check() {
    for broken in ["<< /A (", "<< /Type /Annot", "[1 2 >>", "}"] {
        let r = inspect(&demo_pdf().with(12, broken).write());
        assert_told_everywhere(&r, "of its objects could not be read");
        // The others are inspected.
        assert_eq!(details(&r, "pdf.info.author"), "Ada Lovelace");
        assert!(find(&r, "pdf.annotations").is_none());
    }
}

#[test]
fn a_file_without_a_document_fails() {
    for bytes in [
        &b"%PDF-1.7"[..],
        b"%PDF-1.7\nstartxref\n9\n%%EOF",
        b"%PDF-1.7\n1 0 obj\n<< /Type /Page >>\nendobj\n",
    ] {
        assert_failed(&inspect(bytes), "the PDF is damaged");
    }
}

/// Cuts and changes the files everywhere. Nothing may stop the program.
#[test]
fn damaged_files_never_stop_the_program() {
    for original in [demo_pdf().write(), demo_pdf().write_compressed()] {
        for cut in (5..original.len()).step_by(37) {
            inspect(&original[..cut]);
        }
        for (i, byte) in b"<>[]()/%0 9x\xFF"
            .iter()
            .cycle()
            .enumerate()
            .take(original.len())
            .skip(5)
            .step_by(7)
        {
            let mut changed = original.clone();
            changed[i] = *byte;
            inspect(&changed);
        }
    }
}

// --- Hostile files -------------------------------------------------------------------------

#[test]
fn loops_end() {
    let start = Instant::now();
    for pdf in [
        // A page tree that has itself.
        minimal_pdf().replace("/Kids [4 0 R]", "/Kids [3 0 R 4 0 R 3 0 R]"),
        // References that lead to each other.
        minimal_pdf()
            .replace(
                "/Type /Catalog",
                "/Type /Catalog /Names 8 0 R /AcroForm 8 0 R",
            )
            .with(8, "9 0 R")
            .with(9, "8 0 R"),
        // A stream whose length is itself.
        minimal_pdf().with(7, "<< /Length 7 0 R >>\nstream\nx\nendstream"),
    ] {
        inspect(&pdf.write());
    }
    // A table whose previous one is itself.
    let bytes = minimal_pdf().write();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let table = text.rfind("xref\n0 1").expect("table");
    let looped = text.replace("/Size", &format!("/Prev {} /Size", table + 2));
    inspect(looped.as_bytes());
    assert!(start.elapsed().as_secs() < 20);
}

/// An object stream that needs one of its own objects to be read.
#[test]
fn an_object_stream_does_not_need_itself() {
    let bytes = demo_pdf().write_compressed();
    let marker = b"/Type /ObjStm";
    let at = bytes
        .windows(marker.len())
        .position(|w| w == marker)
        .expect("object stream");
    let mut changed = bytes.clone();
    let filter = b"/Filter /FlateDecode";
    let filter_at = at
        + bytes[at..]
            .windows(filter.len())
            .position(|w| w == filter)
            .expect("filter");
    changed[filter_at..filter_at + filter.len()].copy_from_slice(b"/Filter 2 0 R       ");
    let r = inspect(&changed);
    assert_ne!(r.status, ReportStatus::Complete);
}

#[test]
fn decompression_bombs_are_stopped() {
    let bomb = deflate(&vec![b' '; 4 * 1024 * 1024]);
    let pdf = demo_pdf().stream(5, "/Filter /FlateDecode", &bomb);
    let r = with_limits(&pdf.write(), |l| l.max_pdf_stream_bytes = 1024 * 1024);
    // One page is not known, and the rest is inspected.
    assert_eq!(
        check(&r, CheckId::HiddenContent).status,
        CheckStatus::Partial
    );
    assert_eq!(details(&r, "pdf.invisible_text"), "Pages=3");

    let r = with_limits(&pdf.write(), |l| l.max_pdf_total_bytes = 1024 * 1024);
    assert_told_everywhere(&r, "more than the limit of 1048576 bytes uncompressed");
    assert_eq!(details(&r, "pdf.info.author"), "Ada Lovelace");

    // Packed twice, and in the place of the metadata.
    let twice = deflate(&bomb);
    let pdf = demo_pdf().stream(7, "/Type /Metadata /Filter [/Fl /Fl]", &twice);
    let r = with_limits(&pdf.write(), |l| l.max_pdf_stream_bytes = 1024 * 1024);
    assert_told_everywhere(&r, "1 of its objects");
}

#[test]
fn objects_pages_time_and_size_have_limits() {
    let pdf = demo_pdf().write();
    let r = with_limits(&pdf, |l| l.max_pdf_objects = 5);
    assert_failed(&r, "more objects than the limit of 5");
    // The number in an object stream is only a claim.
    let claim = minimal_pdf().stream(7, "/Type /ObjStm /N 99999999 /First 0", "");
    let text = String::from_utf8_lossy(&claim.write()).replace("startxref", "");
    assert!(inspect(text.as_bytes()).status != ReportStatus::Complete);

    let r = with_limits(&pdf, |l| l.max_pdf_pages = 2);
    let notes = &check(&r, CheckId::HiddenContent).notes;
    assert!(notes[0].contains("only on the first 2 pages"), "{notes:?}");
    assert!(find(&r, "pdf.invisible_text").is_none());

    let r = with_limits(&pdf, |l| l.max_pdf_seconds = 0);
    assert_failed(&r, "more than the limit of 0 seconds");

    let r = with_limits(&pdf, |l| l.max_pdf_bytes = 100);
    assert_failed(&r, "larger than the limit of 100 bytes");
}

/// Many streams that each are within the limit are not within the total.
#[test]
fn a_page_cannot_use_one_stream_again_and_again() {
    let content = deflate(&vec![b' '; 1024 * 1024]);
    let pdf = minimal_pdf()
        .with(5, format!("[{}]", "7 0 R ".repeat(100_000)))
        .with(7, stream("/Filter /FlateDecode", &content));
    let start = Instant::now();
    let r = with_limits(&pdf.write(), |l| l.max_pdf_total_bytes = 16 * 1024 * 1024);
    assert_told_everywhere(&r, "The inspection was not finished");
    assert!(start.elapsed().as_secs() < 20);
}
