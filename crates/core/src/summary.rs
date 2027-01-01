//! The privacy summary: what kinds of things an inspection found and how many,
//! without anything that the document itself says.
//!
//! It is a type of its own, filled field by field from the report, and not a
//! report with values taken out. A field that is added to the report later is
//! therefore not in the summary unless somebody adds it here as well.
//!
//! Every text in it is a `&'static str`, a text of this program. A text read
//! from a document is a `String`, so the compiler does not accept one here. Keep
//! it that way.
//!
//! The format is described in `docs/finding-schema.md` and
//! `schemas/privacy-summary-v1.schema.json`. Other programs read it: changing or
//! removing a field needs a new version.

use serde::Serialize;

use crate::report::{CheckId, CheckStatus, Finding, Format, Report, ReportStatus, Tool};

/// Name of the format, as written into every summary.
pub const SUMMARY_FORMAT: &str = "document-privacy-summary";
/// Version of the format.
pub const SUMMARY_VERSION: u32 = 1;
/// Name of the application, as written into every summary.
pub const SUMMARY_TOOL_NAME: &str = "Document Privacy Studio";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub format: &'static str,
    pub version: u32,
    pub tool: Tool,
    pub document: SummaryDocument,
    pub status: ReportStatus,
    /// One entry per check, in the order of the report.
    pub checks: Vec<SummaryCheck>,
    /// One entry per rule that found something.
    pub findings: Vec<SummaryFinding>,
    /// Ids of the things this version never inspects.
    pub not_inspected: Vec<&'static str>,
}

/// Only the format: the name, the size and the hash could tell which document it is.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct SummaryDocument {
    pub format: Format,
}

/// Without the notes, which name parts of the document.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct SummaryCheck {
    pub check: CheckId,
    pub status: CheckStatus,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct SummaryFinding {
    pub rule: &'static str,
    pub check: CheckId,
    /// How many items were found, at least 1.
    pub count: u64,
}

impl Summary {
    pub fn of(report: &Report) -> Summary {
        let mut findings: Vec<SummaryFinding> = Vec::new();
        for finding in &report.findings {
            let count = instances(finding);
            // A document can have two parts of the same kind, and a finding for each.
            match findings.iter_mut().find(|f| f.rule == finding.id) {
                Some(same) => same.count = same.count.saturating_add(count),
                None => findings.push(SummaryFinding {
                    rule: finding.id,
                    check: finding.check,
                    count,
                }),
            }
        }
        Summary {
            format: SUMMARY_FORMAT,
            version: SUMMARY_VERSION,
            tool: tool(),
            document: SummaryDocument {
                format: report.document.format,
            },
            status: report.status,
            checks: report
                .checks
                .iter()
                .map(|c| SummaryCheck {
                    check: c.id,
                    status: c.status,
                })
                .collect(),
            findings,
            not_inspected: report.not_inspected.iter().map(|n| n.id).collect(),
        }
    }
}

pub(crate) fn tool() -> Tool {
    Tool {
        name: SUMMARY_TOOL_NAME,
        version: env!("CARGO_PKG_VERSION"),
    }
}

/// The count of a finding that counts things, the number of details of one that
/// lists them (for example dates), and 1 for a finding about one value.
fn instances(finding: &Finding) -> u64 {
    finding.count.unwrap_or(finding.items.len() as u64).max(1)
}
