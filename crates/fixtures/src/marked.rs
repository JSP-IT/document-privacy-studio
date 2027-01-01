//! Documents in which everything that could tell something about a person or
//! the document has [`MARKER`] in it, for testing that an output has none of it.

use crate::pdf::preview;
use crate::{Package, TINY_PNG, demo_docx, demo_odt, demo_pdf, demo_pptx, demo_xlsx};

/// In every name, text, date, path, link and part name that a marked document
/// has of its own. Nothing else in the repository has it.
pub const MARKER: &str = "ZQMARK";

/// A document of every format with its file name. Together they make the
/// inspector use every rule.
pub fn marked_documents() -> Vec<(String, Vec<u8>)> {
    vec![
        (format!("{MARKER}-file-name.docm"), marked_docx()),
        (format!("{MARKER}-file-name.xlsx"), marked_xlsx()),
        (format!("{MARKER}-file-name.pptx"), marked_pptx()),
        (format!("{MARKER}-file-name.odt"), marked_odt()),
        (format!("{MARKER}-file-name.pdf"), marked_pdf()),
    ]
}

/// Puts `ZQMARK-what` in the place of each text.
fn mark(package: Package, texts: &[(&str, &str)]) -> Package {
    texts.iter().fold(package, |p, (from, what)| {
        p.replace(from, &format!("{MARKER}-{what}"))
    })
}

/// Adds content types to `[Content_Types].xml`: the part and its type.
fn typed(package: Package, parts: &[(&str, &str)]) -> Package {
    let overrides: String = parts
        .iter()
        .map(|(name, kind)| {
            format!(r#"<Override PartName="/{name}" ContentType="application/vnd.{kind}"/>"#)
        })
        .collect();
    package.replace("</Types>", &format!("{overrides}</Types>"))
}

/// Custom properties with a marked name and a marked value.
const CUSTOM: &str = r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><property pid="2" name="ZQMARK-property-name"><vt:lpwstr>ZQMARK-property-value</vt:lpwstr></property></Properties>"#;
const CUSTOM_TYPE: (&str, &str) = (
    "docProps/custom.xml",
    "openxmlformats-officedocument.custom-properties+xml",
);

fn marked_docx() -> Vec<u8> {
    let package = mark(
        demo_docx(),
        &[
            ("ada.lovelace@example.com", "account-id"),
            ("Ada Lovelace", "author"),
            ("Charles Babbage", "last-modified-by"),
            ("Example Engines Ltd", "company"),
            ("Mary Somerville", "manager"),
            ("Notes on the Analytical Engine (demo)", "title"),
            ("Synthetic demo document", "subject"),
            ("demo; synthetic; metadata", "keywords"),
            ("2026-03-01T09:15:00Z", "created"),
            ("2026-03-04T16:40:00Z", "modified"),
            ("2026-03-03T08:00:00Z", "printed"),
            ("Example Office Writer", "application"),
            ("Example-Letterhead.dotx", "template"),
            ("C:/Users/ada", "link-target-path"),
            ("https://example.com/engine", "hyperlink"),
            ("Project code", "property-name"),
            ("DEMO-0042", "property-value"),
            ("00A1B2C3", "rsid"),
            ("Check this against the lecture notes.", "comment-text"),
            ("Bernoulli numbers ", "inserted-text"),
            ("anything at all ", "deleted-text"),
            ("Internal: budget figures are still draft.", "hidden-text"),
            ("See the published notes.", "body-text"),
        ],
    )
    .replace("<cp:revision>7<", "<cp:revision>ZQMARK-revision<")
    .replace("\"CB\"", "\"ZQMARK-initials\"")
    .replace(
        "</Company>",
        "</Company><HyperlinkBase>file:///ZQMARK-hyperlink-base/</HyperlinkBase>",
    )
    .replace(
        "openxmlformats-officedocument.wordprocessingml.document.main+xml",
        "ms-word.document.macroEnabled.main+xml",
    );
    let printer = "word/printerSettings/ZQMARK-printer.bin";
    let package = typed(
        package,
        &[(
            printer,
            "openxmlformats-officedocument.wordprocessingml.printerSettings",
        )],
    )
    .with(printer, "ZQMARK-printer-name")
    .with("word/ZQMARK-vbaProject.bin", "ZQMARK-macro-code")
    .with("word/activeX/ZQMARK-control.xml", "<ZQMARK/>")
    .with(
        "word/embeddings/ZQMARK-embedded.xlsx",
        "ZQMARK-embedded-content",
    )
    .with("customXml/item1-ZQMARK.xml", "<ZQMARK/>")
    .with("_xmlsignatures/ZQMARK-signature.xml", "<ZQMARK/>")
    .with("../ZQMARK-unsafe.txt", "ZQMARK")
    .with("word/ZQMARK-twice.xml", "<ZQMARK/>")
    .with("word/ZQMARK-TWICE.xml", "<ZQMARK/>")
    .with("word/ZQMARK-encrypted.bin", "ZQMARK");
    encrypted(package.zip_stored(), "word/ZQMARK-encrypted.bin")
}

/// Sets the encryption flag of an entry in its local and its central header.
fn encrypted(mut zip: Vec<u8>, name: &str) -> Vec<u8> {
    // Signature of a header, and where its flags and its name are.
    for (signature, flags, name_at) in [(b"PK\x03\x04", 6, 30), (b"PK\x01\x02", 8, 46)] {
        let start = (0..zip.len() - name_at - name.len())
            .find(|&i| {
                zip[i..].starts_with(signature) && zip[i + name_at..].starts_with(name.as_bytes())
            })
            .expect("header of the entry");
        zip[start + flags] |= 1;
    }
    zip
}

fn marked_xlsx() -> Vec<u8> {
    let package = mark(
        demo_xlsx(),
        &[
            ("Grace Hopper", "author"),
            ("Alan Turing", "last-modified-by"),
            ("Example Computing Lab", "company"),
            ("Quarterly figures (demo)", "title"),
            ("Synthetic demo workbook", "subject"),
            ("2026-03-01T09:15:00Z", "created"),
            ("2026-03-04T16:40:00Z", "modified"),
            ("Example Office Sheets", "application"),
            ("Salaries (demo)", "hidden-sheet"),
            ("Lookup", "very-hidden-sheet"),
            ("Budget", "linked-sheet"),
            (
                "C:/Users/grace/Documents/budget-2026.xlsx",
                "link-target-path",
            ),
            ("Numbers are synthetic.", "comment-text"),
        ],
    )
    .replace("name=\"Summary\"", "name=\"ZQMARK-sheet\"");
    let macro_sheet = "xl/macrosheets/ZQMARK-macros.xml";
    let headers = "xl/revisions/ZQMARK-headers.xml";
    let log = "xl/revisions/ZQMARK-log.xml";
    typed(
        package,
        &[
            CUSTOM_TYPE,
            (macro_sheet, "ms-excel.macrosheet+xml"),
            (
                headers,
                "openxmlformats-officedocument.spreadsheetml.revisionHeaders+xml",
            ),
            (
                log,
                "openxmlformats-officedocument.spreadsheetml.revisionLog+xml",
            ),
        ],
    )
    .with(CUSTOM_TYPE.0, CUSTOM)
    .with(macro_sheet, "<ZQMARK/>")
    .with(
        headers,
        r#"<headers xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><header userName="ZQMARK-revision-author"/></headers>"#,
    )
    .with(log, "<ZQMARK/>")
    .zip()
}

fn marked_pptx() -> Vec<u8> {
    // The embedded workbook has the texts of its own demo document.
    let package = mark(
        demo_pptx()
            .without("ppt/embeddings/Demo_Workbook.xlsx")
            .with("ppt/embeddings/ZQMARK-embedded.xlsx", "ZQMARK"),
        &[
            ("Katherine Johnson", "author"),
            ("Dorothy Vaughan", "last-modified-by"),
            ("Example Flight Research", "company"),
            ("Roadmap (demo)", "title"),
            ("Draft pricing (hidden demo slide)", "hidden-slide-text"),
            ("Synthetic demo presentation", "subject"),
            ("2026-03-01T09:15:00Z", "created"),
            ("2026-03-04T16:40:00Z", "modified"),
            ("Example Office Slides", "application"),
            ("fileserver.example/marketing", "link-target-path"),
            (
                "Mention that the launch date is not public yet.",
                "notes-text",
            ),
            ("Is this date confirmed?", "comment-text"),
        ],
    );
    typed(package, &[CUSTOM_TYPE])
        .with(CUSTOM_TYPE.0, CUSTOM)
        .zip()
}

fn marked_odt() -> Vec<u8> {
    mark(
        demo_odt(),
        &[
            ("Ada Lovelace", "author"),
            ("Charles Babbage", "last-modified-by"),
            ("Mary Somerville", "printed-by"),
            ("2026-02-10T08:30:00", "created"),
            ("2026-02-12T17:05:00", "modified"),
            ("2026-02-11T09:00:00", "printed"),
            ("PT3H25M", "editing-time"),
            ("ExampleOffice/1.0", "application"),
            ("Meeting notes (demo)", "title"),
            ("Synthetic demo document", "subject"),
            ("home/ada/Templates", "link-target-path"),
            ("Letterhead", "template-title"),
            ("../shared/logo.png", "linked-image"),
            ("https://example.org/minutes", "hyperlink"),
            ("Project code", "property-name"),
            ("DEMO-0042", "property-value"),
            ("Office-Printer-3rd-Floor", "printer"),
            ("Old wording.", "deleted-text"),
            ("and minutes", "inserted-text"),
            ("Who takes the minutes?", "comment-text"),
        ],
    )
    .replace(">synthetic<", ">ZQMARK-keyword<")
    .replace(
        "<text:hidden-paragraph ",
        r#"<script:event-listener script:event-name="ZQMARK-event" script:macro-name="ZQMARK-macro"/><text:hidden-paragraph "#,
    )
    .with("Object ZQMARK/content.xml", "<ZQMARK/>")
    .with("Basic/Standard/ZQMARK-module.xml", "<ZQMARK/>")
    .with("Scripts/python/ZQMARK-script.py", "ZQMARK")
    .with("META-INF/documentsignatures.xml", "<ZQMARK/>")
    .with("Thumbnails/thumbnail.png", TINY_PNG)
    .zip()
}

fn marked_pdf() -> Vec<u8> {
    [
        ("Ada Lovelace", "author"),
        ("Charles Babbage", "comment-author"),
        ("Mary Somerville", "field-value"),
        ("reviewer", "field-name"),
        ("Synthetic demo document", "subject"),
        ("demo, synthetic", "keywords"),
        ("ExampleWriter 1.0", "application"),
        ("ExamplePDF 2.3", "producer"),
        ("D:20260401090000Z", "created"),
        ("D:20260402103000Z", "modified"),
        ("D:20260403081500Z", "modified-later"),
        ("/Company", "property-name"),
        ("Example Engines Ltd", "property-value"),
        ("uuid:00000000-0000-4000-8000-000000000042", "document-id"),
        ("2026-04-02T10:30:00Z", "history"),
        ("Is this number right?", "comment-text"),
        ("https://example.org/report", "hyperlink"),
        ("budget.csv", "attachment"),
        ("item,sum", "attached"),
        ("Draft notes", "layer"),
        ("A page with text.", "page-text"),
        ("A note of the draft.", "hidden-text"),
        ("Recognised text", "invisible-text"),
    ]
    .iter()
    .fold(demo_pdf(), |pdf, (from, what)| {
        let name = if from.starts_with('/') { "/" } else { "" };
        pdf.replace(from, &format!("{name}{MARKER}-{what}"))
    })
    .replace("Report \\(demo\\)", "ZQMARK-title")
    .replace("Report (demo)", "ZQMARK-xmp-title")
    .replace(
        "/Type /Catalog",
        "/Type /Catalog /OpenAction 20 0 R /AA << /WP 20 0 R >>",
    )
    .replace(
        "/Resources << /XObject",
        "/PieceInfo << /ZQMARK-application-data << /Private (ZQMARK) >> >> /Thumb 25 0 R /Annots [21 0 R 22 0 R 23 0 R 24 0 R] /Resources << /XObject",
    )
    .with(20, "<< /S /JavaScript /JS (ZQMARK) >>")
    .with(
        21,
        "<< /Type /Annot /Subtype /RichMedia /F 2 /Rect [0 0 1 1] /NM (ZQMARK) >>",
    )
    .with(
        22,
        r"<< /Type /Annot /Subtype /Link /Rect [0 0 1 1] /A << /S /Launch /F (C:\\Users\\ZQMARK-linked-file) >> >>",
    )
    .with(
        23,
        "<< /Type /Annot /Subtype /Widget /FT /Sig /T (ZQMARK) /Rect [0 0 1 1] /V << /Type /Sig /Name (ZQMARK-signer) /Reason (ZQMARK-reason) /ByteRange [0 1 2 3] /Contents <00> >> >>",
    )
    .with(
        24,
        "<< /Type /Annot /Subtype /Widget /FT /Tx /Ff 8192 /T (ZQMARK-password-field) /V (ZQMARK-password) /Rect [0 0 1 1] >>",
    )
    .with(25, preview())
    .stream(26, "/Type /Metadata /Subtype /XML", "<ZQMARK/>")
    .write()
}
