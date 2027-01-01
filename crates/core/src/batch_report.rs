//! The output of a batch: a report with the file names, as JSON, Markdown or
//! HTML, and a summary without them. Neither has a value that was found in a
//! document.
//!
//! The formats are described in `docs/finding-schema.md`.

use serde::Serialize;

use crate::batch::{Batch, BatchDocument, Filter, RuleTotal, Totals, by_rule};
use crate::language::{Labels, Language, Words};
use crate::render::{esc, md, page, pretty, status_class};
use crate::report::{
    CheckStatus, Format, Reason, ReportStatus, Tool, never_inspected, never_inspected_in_pdf,
};
use crate::summary::{Summary, SummaryCheck, SummaryFinding, tool};

/// Name of the format of a batch report.
pub const BATCH_REPORT_FORMAT: &str = "document-privacy-batch-report";
/// Name of the format of a batch summary.
pub const BATCH_SUMMARY_FORMAT: &str = "document-privacy-batch-summary";
/// Version of both.
pub const BATCH_VERSION: u32 = 1;

/// The JSON form of the batch report.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchReport {
    format: &'static str,
    version: u32,
    tool: Tool,
    cancelled: bool,
    totals: Totals,
    /// Set when `documents` and `findings` are not about every document.
    #[serde(skip_serializing_if = "Option::is_none")]
    filter: Option<&'static str>,
    documents: Vec<DocumentRow>,
    findings: Vec<RuleTotal>,
    not_inspected: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DocumentRow {
    number: usize,
    file_name: String,
    format: Format,
    status: ReportStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<Reason>,
    checks: Vec<SummaryCheck>,
    findings: Vec<SummaryFinding>,
}

impl From<BatchDocument> for DocumentRow {
    fn from(d: BatchDocument) -> Self {
        DocumentRow {
            number: d.number,
            file_name: d.file_name,
            format: d.summary.document.format,
            status: d.summary.status,
            reason: d.reason,
            checks: d.summary.checks,
            findings: d.summary.findings,
        }
    }
}

/// The privacy summaries of the documents. Each one is what the document would
/// get alone, and nothing tells which document it is about.
#[derive(Serialize)]
struct BatchSummary<'a> {
    format: &'static str,
    version: u32,
    tool: Tool,
    cancelled: bool,
    totals: Totals,
    documents: Vec<&'a Summary>,
}

impl Batch {
    pub fn report(&self, filter: Filter) -> BatchReport {
        let documents = self.documents(filter);
        let mut not_inspected = never_inspected();
        if documents
            .iter()
            .any(|d| d.summary.document.format == Format::Pdf)
        {
            not_inspected.extend(never_inspected_in_pdf());
        }
        BatchReport {
            format: BATCH_REPORT_FORMAT,
            version: BATCH_VERSION,
            tool: tool(),
            cancelled: self.cancelled(),
            totals: self.totals(),
            filter: filter.as_str(),
            findings: by_rule(&documents),
            documents: documents.into_iter().map(DocumentRow::from).collect(),
            not_inspected: not_inspected.iter().map(|n| n.id).collect(),
        }
    }

    /// Follows `schemas/batch-report-v1.schema.json`. Always in English.
    pub fn to_json(&self, filter: Filter) -> String {
        pretty(&self.report(filter))
    }

    /// Follows `schemas/batch-summary-v1.schema.json`. Always about every document.
    pub fn to_summary(&self) -> String {
        pretty(&BatchSummary {
            format: BATCH_SUMMARY_FORMAT,
            version: BATCH_VERSION,
            tool: tool(),
            cancelled: self.cancelled(),
            totals: self.totals(),
            documents: self.documents.iter().map(|d| &d.summary).collect(),
        })
    }

    pub fn to_markdown(&self, filter: Filter, language: Language) -> String {
        let (report, w, labels) = (self.report(filter), language.words(), language.labels());
        let b = &w.batch;
        let mut out = format!("# {}\n\n", b.title);
        for (name, value) in totals(&report, w) {
            out.push_str(&format!("- **{name}:** {value}\n"));
        }
        for remark in remarks(&report, filter, w, &labels) {
            out.push_str(&format!("- {remark}\n"));
        }
        out.push_str(&format!("\n> {}\n\n## {}\n\n", b.disclaimer, b.documents));
        if report.documents.is_empty() {
            out.push_str(&format!("{}\n", b.nothing_to_show));
        } else {
            out.push_str(&format!(
                "| | {} | {} | {} | {} |\n| ---: | --- | --- | --- | --- |\n",
                b.file, w.format, w.status, w.findings
            ));
        }
        for d in &report.documents {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                d.number,
                md(&d.file_name),
                format_name(d.format),
                w.report_status.of(d.status),
                result(d, w, &labels)
            ));
        }
        if !report.findings.is_empty() {
            out.push_str(&format!(
                "\n## {}\n\n| {} | {} | {} |\n| --- | ---: | ---: |\n",
                b.by_rule, w.rule, b.documents, b.items
            ));
        }
        for f in &report.findings {
            out.push_str(&format!(
                "| {} (`{}`) | {} | {} |\n",
                name(&labels.rules, f.rule),
                f.rule,
                f.documents,
                f.count
            ));
        }
        out.push_str(&format!("\n## {}\n\n", w.not_inspected));
        for id in &report.not_inspected {
            out.push_str(&format!("- {}\n", name(&labels.not_inspected, id)));
        }
        out
    }

    pub fn to_html(&self, filter: Filter, language: Language) -> String {
        let (report, w, labels) = (self.report(filter), language.words(), language.labels());
        let b = &w.batch;
        let mut out = format!("<h1>{}</h1>\n<dl class=\"meta\">\n", esc(b.title));
        for (name, value) in totals(&report, w) {
            out.push_str(&format!("<dt>{}</dt><dd>{}</dd>\n", esc(name), esc(&value)));
        }
        out.push_str("</dl>\n");
        for remark in remarks(&report, filter, w, &labels) {
            out.push_str(&format!("<p>{}</p>\n", esc(&remark)));
        }
        out.push_str(&format!(
            "<p class=\"disclaimer\">{}</p>\n<h2>{}</h2>\n",
            esc(b.disclaimer),
            esc(b.documents)
        ));
        if report.documents.is_empty() {
            out.push_str(&format!("<p>{}</p>\n", esc(b.nothing_to_show)));
        } else {
            out.push_str(&table_start(&["#", b.file, w.format, w.status, w.findings]));
            for d in &report.documents {
                out.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td class=\"status-{}\">{}</td><td>{}</td></tr>\n",
                    d.number,
                    esc(&d.file_name),
                    format_name(d.format),
                    status_class(d.status),
                    esc(w.report_status.of(d.status)),
                    esc(&result(d, w, &labels))
                ));
            }
            out.push_str("</tbody>\n</table>\n");
        }
        if !report.findings.is_empty() {
            out.push_str(&format!("<h2>{}</h2>\n", esc(b.by_rule)));
            out.push_str(&table_start(&[w.rule, b.documents, b.items]));
            for f in &report.findings {
                out.push_str(&format!(
                    "<tr><td>{} (<code>{}</code>)</td><td>{}</td><td>{}</td></tr>\n",
                    esc(name(&labels.rules, f.rule)),
                    f.rule,
                    f.documents,
                    f.count
                ));
            }
            out.push_str("</tbody>\n</table>\n");
        }
        out.push_str(&format!("<h2>{}</h2>\n<ul>\n", esc(w.not_inspected)));
        for id in &report.not_inspected {
            out.push_str(&format!(
                "<li>{}</li>\n",
                esc(name(&labels.not_inspected, id))
            ));
        }
        out.push_str("</ul>\n");
        page(language, b.title, &out)
    }
}

fn table_start(names: &[&str]) -> String {
    let cells: String = names
        .iter()
        .map(|n| format!("<th scope=\"col\">{}</th>", esc(n)))
        .collect();
    format!("<table>\n<thead><tr>{cells}</tr></thead>\n<tbody>\n")
}

fn name<'a>(names: &std::collections::BTreeMap<&str, &'a str>, id: &'a str) -> &'a str {
    names.get(id).copied().unwrap_or(id)
}

fn totals(report: &BatchReport, w: &Words) -> Vec<(&'static str, String)> {
    let t = report.totals;
    let mut out = vec![(w.batch.selected, t.selected.to_string())];
    for (status, count) in [
        (ReportStatus::Complete, t.complete),
        (ReportStatus::Partial, t.partial),
        (ReportStatus::Unsupported, t.unsupported),
        (ReportStatus::Failed, t.failed),
    ] {
        if count > 0 {
            out.push((w.report_status.of(status), count.to_string()));
        }
    }
    if t.not_started > 0 {
        out.push((w.batch.not_started, t.not_started.to_string()));
    }
    if t.other_files > 0 {
        out.push((w.batch.other_files, t.other_files.to_string()));
    }
    out.push((
        w.tool,
        format!("{} {}", report.tool.name, report.tool.version),
    ));
    out
}

/// What makes the report something else than the result of every document.
fn remarks(report: &BatchReport, filter: Filter, w: &Words, labels: &Labels) -> Vec<String> {
    let mut out = Vec::new();
    if report.cancelled {
        out.push(w.batch.cancelled.to_owned());
    }
    match filter {
        Filter::All => {}
        Filter::Incomplete => out.push(w.batch.only_incomplete.to_owned()),
        Filter::Check(check) => out.push(format!(
            "{}: {}",
            w.batch.only,
            name(&labels.checks, check.as_str())
        )),
    }
    out
}

fn format_name(format: Format) -> &'static str {
    match format {
        Format::Docx => "DOCX",
        Format::Xlsx => "XLSX",
        Format::Pptx => "PPTX",
        Format::Odt => "ODT",
        Format::Pdf => "PDF",
        Format::Unsupported | Format::Unknown => "–",
    }
}

/// Why nothing was inspected, or the number of findings of each check.
fn result(d: &DocumentRow, w: &Words, labels: &Labels) -> String {
    if let Some(reason) = d.reason {
        return name(&labels.reasons, reason.as_str()).to_owned();
    }
    let parts: Vec<String> = d
        .checks
        .iter()
        .filter_map(|c| {
            let count = d.findings.iter().filter(|f| f.check == c.check).count();
            let label = name(&labels.checks, c.check.as_str());
            match c.status {
                CheckStatus::Inspected if count == 0 => None,
                CheckStatus::Inspected => Some(format!("{label}: {count}")),
                status => Some(format!(
                    "{label}: {count} ({})",
                    w.check_status.of(status).to_lowercase()
                )),
            }
        })
        .collect();
    if parts.is_empty() {
        w.batch.nothing_found.to_owned()
    } else {
        parts.join("; ")
    }
}
