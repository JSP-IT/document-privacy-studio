//! `document-privacy-inspect`: inspect documents from the command line.
//!
//! Documents are opened read-only. A report is written to standard output or,
//! with `--output`, to a new file (never to an inspected file, and an existing
//! file only with `--force`).

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use document_privacy_core::batch::{Filter, MAX_DOCUMENTS, SelectError, inspect_batch, select};
use document_privacy_core::report::ReportStatus;
use document_privacy_core::{Language, Limits, inspect_path, render};

const USAGE: &str = "\
Usage: document-privacy-inspect [--format markdown|json|html|summary]
                                [--language en|fi]
                                [--output FILE [--force]] DOCUMENT
       document-privacy-inspect [options] [--batch] [--only CHECK] [--quiet]
                                DOCUMENT|FOLDER...

Inspects DOCX, XLSX, PPTX, ODT and PDF files for privacy-relevant metadata, read-only.
Several documents, or a folder with its subfolders, are a batch: one report that
has a row for each document, with the kinds and numbers of findings but not the
values. A document that cannot be inspected does not stop the others.

Options:
  --format FORMAT   Report format: markdown (default), json or html; or summary,
                    the privacy summary: JSON with the kinds and numbers of
                    findings, without names, values or the file name. It does not
                    prove that a document is free of personal data
  --language LANG   Language of a markdown or html report: en (default) or fi.
                    A json report is always in English, and a summary has no texts
  --output FILE     Write the report to FILE instead of standard output
  --force           Allow --output to replace an existing file
  --batch           Make a batch report even of one document
  --only CHECK      In a batch report, show only the documents with findings in
                    one check (people, properties, comments, tracked_changes,
                    external_references, embedded_objects, macros, hidden_content
                    or archive), or only those that were not inspected completely
                    (incomplete)
  --quiet           Do not show the progress of a batch
  --help            Show this help
  --version         Show the version

The progress of a batch goes to standard error. Ctrl+C stops it, and then no report
is written.

Exit status: 0 inspected (complete or partial), 2 usage or output error,
3 unsupported format, 4 the file could not be inspected, 5 some documents of a
batch were not inspected.";

#[derive(Clone, Copy, PartialEq)]
enum OutputFormat {
    Markdown,
    Json,
    Html,
    Summary,
}

struct Args {
    format: OutputFormat,
    language: Language,
    output: Option<PathBuf>,
    force: bool,
    /// More than one document or folder, or `--batch`.
    batch: bool,
    only: Filter,
    quiet: bool,
    input: Vec<PathBuf>,
}

fn parse_args() -> Result<Option<Args>, String> {
    let mut format = OutputFormat::Markdown;
    let mut language = Language::En;
    let mut output = None;
    let mut force = false;
    let mut batch = false;
    let mut only = None;
    let mut quiet = false;
    let mut input = Vec::new();
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("{USAGE}");
                return Ok(None);
            }
            Some("--version" | "-V") => {
                println!("document-privacy-inspect {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            Some("--format") => {
                format = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("markdown" | "md") => OutputFormat::Markdown,
                    Some("json") => OutputFormat::Json,
                    Some("html") => OutputFormat::Html,
                    Some("summary") => OutputFormat::Summary,
                    _ => return Err("--format needs markdown, json, html or summary".into()),
                };
            }
            Some("--language") => {
                language = args
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .ok_or("--language needs en or fi")?;
            }
            Some("--output" | "-o") => {
                output = Some(PathBuf::from(
                    args.next().ok_or("--output needs a file name")?,
                ));
            }
            Some("--force") => force = true,
            Some("--batch") => batch = true,
            Some("--quiet" | "-q") => quiet = true,
            Some("--only") => {
                only = Some(
                    args.next()
                        .and_then(|s| s.to_str()?.parse::<Filter>().ok())
                        .ok_or("--only needs the id of a check, or incomplete")?,
                );
            }
            Some(s) if s.starts_with('-') && s.len() > 1 => {
                return Err(format!("unknown option {s}"));
            }
            _ => input.push(PathBuf::from(&arg)),
        }
    }
    if input.is_empty() {
        return Err("no document given".into());
    }
    let batch = batch || input.len() > 1 || input[0].is_dir();
    if !batch && (only.is_some() || quiet) {
        return Err("--only and --quiet are for a batch; add --batch".into());
    }
    if only.is_some() && format == OutputFormat::Summary {
        return Err("a summary is always about every document; use --only with the others".into());
    }
    if force && output.is_none() {
        return Err("--force only applies to --output".into());
    }
    if format == OutputFormat::Json && language != Language::En {
        return Err(
            "a json report is always in English; use --language with markdown or html".into(),
        );
    }
    if format == OutputFormat::Summary && language != Language::En {
        return Err("a summary has no texts; use --language with markdown or html".into());
    }
    Ok(Some(Args {
        format,
        language,
        output,
        force,
        batch,
        only: only.unwrap_or_default(),
        quiet,
        input,
    }))
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(Some(a)) => a,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if args.batch {
        return inspect_several(&args);
    }
    let input = &args.input[0];
    let report = inspect_path(input, &Limits::default());
    let text = match args.format {
        OutputFormat::Markdown => render::to_markdown(&report, args.language),
        OutputFormat::Json => render::to_json(&report),
        OutputFormat::Html => render::to_html(&report, args.language),
        OutputFormat::Summary => render::to_summary(&report),
    };
    if let Err(e) = write(&args, &text, [input.as_path()]) {
        eprintln!("error: {e}");
        return ExitCode::from(2);
    }
    match report.status {
        ReportStatus::Complete | ReportStatus::Partial => ExitCode::SUCCESS,
        ReportStatus::Unsupported => ExitCode::from(3),
        ReportStatus::Failed => ExitCode::from(4),
    }
}

fn inspect_several(args: &Args) -> ExitCode {
    let limits = Limits::default();
    let selection = match select(&args.input, &limits, || true) {
        Ok(s) if s.entries.is_empty() => {
            eprintln!("error: there are no documents to inspect");
            return ExitCode::from(2);
        }
        Ok(s) => s,
        // Nothing cancels the selection here.
        Err(SelectError::TooMany | SelectError::Cancelled) => {
            eprintln!("error: more than {MAX_DOCUMENTS} documents; choose a smaller folder");
            return ExitCode::from(2);
        }
    };
    let batch = inspect_batch(&selection, &limits, |p| {
        if !args.quiet {
            eprintln!("[{}/{}] {}", p.number, p.total, p.name);
        }
        ControlFlow::Continue(())
    });
    let text = match args.format {
        OutputFormat::Markdown => batch.to_markdown(args.only, args.language),
        OutputFormat::Json => batch.to_json(args.only),
        OutputFormat::Html => batch.to_html(args.only, args.language),
        OutputFormat::Summary => batch.to_summary(),
    };
    if let Err(e) = write(
        args,
        &text,
        selection.entries.iter().map(|e| e.path.as_path()),
    ) {
        eprintln!("error: {e}");
        return ExitCode::from(2);
    }
    if batch.all_inspected() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(5)
    }
}

/// Prints the text or writes it to the file of `--output`, but not over a document.
fn write<'a>(
    args: &Args,
    text: &str,
    inspected: impl IntoIterator<Item = &'a Path>,
) -> Result<(), String> {
    let Some(out) = &args.output else {
        print!("{text}");
        return Ok(());
    };
    if inspected.into_iter().any(|path| same_file(out, path)) {
        return Err("the report would overwrite the inspected document".into());
    }
    let result = if args.force {
        std::fs::write(out, text)
    } else {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(out)
            .and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes()))
    };
    result.map_err(|e| format!("cannot write {}: {e}", out.display()))
}
