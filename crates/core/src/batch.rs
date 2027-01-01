//! Inspecting several documents, one after another.
//!
//! Every document goes through the same inspection as when it is inspected
//! alone. A document that is broken, unsupported or cannot be read gets its own
//! row that says so, and the others are still inspected.
//!
//! Of each document only its name and its privacy summary are kept, so a batch
//! never has a value that was found, and a large one does not fill the memory.

use std::collections::{BTreeMap, HashSet};
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::Serialize;

use crate::inspect::{inspect_path, stopped_report};
use crate::limits::Limits;
use crate::report::{CheckId, CheckStatus, Reason, Report, ReportStatus};
use crate::summary::{Summary, SummaryFinding};
use crate::text::clean_value;

/// Most documents in one batch.
pub const MAX_DOCUMENTS: usize = 10_000;

/// What is taken from a folder: the documents that can be inspected, and those
/// that only get a row saying that they were not. A file that was chosen itself
/// is inspected whatever its name is.
const DOCUMENT_EXTENSIONS: &[&str] = &[
    // Supported
    "docx", "docm", "dotx", "dotm", "xlsx", "xlsm", "xltx", "xltm", "xlam", "pptx", "pptm", "potx",
    "potm", "ppsx", "ppsm", "odt", "ott", // Not supported
    "doc", "dot", "xls", "xlt", "xlsb", "ppt", "pps", "pot", "ods", "ots", "odp", "otp", "odg",
    "fodt", "fods", "fodp", "rtf", "pdf",
];

/// A document to inspect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    /// The file name, or the path inside the chosen folder with `/` between the
    /// folders. Never where the chosen file or folder is.
    pub name: String,
}

/// The documents of the chosen files and folders.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    pub entries: Vec<Entry>,
    /// Files in the folders that are not documents, and links, which are not followed.
    pub other_files: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectError {
    /// More than [`MAX_DOCUMENTS`].
    TooMany,
    Cancelled,
}

/// Finds the documents of files and folders. Files stay in the given order; the
/// documents of a folder and its subfolders come in the order of their names.
pub fn select(
    paths: &[PathBuf],
    limits: &Limits,
    mut keep_going: impl FnMut() -> bool,
) -> Result<Selection, SelectError> {
    let mut found = Selection::default();
    let mut seen = HashSet::new();
    for path in paths {
        let first = found.entries.len();
        let mut folders = Vec::new();
        if path.is_dir() {
            folders.push((path.clone(), String::new()));
        } else {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            add(&mut found, &mut seen, path.clone(), &name, limits)?;
        }
        while let Some((folder, prefix)) = folders.pop() {
            if !keep_going() {
                return Err(SelectError::Cancelled);
            }
            let Ok(content) = std::fs::read_dir(&folder) else {
                // Its row says that it could not be read.
                let name = if prefix.is_empty() { "/" } else { &prefix };
                add(&mut found, &mut seen, folder, name, limits)?;
                continue;
            };
            for file in content.flatten() {
                if !keep_going() {
                    return Err(SelectError::Cancelled);
                }
                let name = format!("{prefix}{}", file.file_name().to_string_lossy());
                // The type of the entry itself: links are not followed.
                match file.file_type() {
                    Ok(t) if t.is_dir() => folders.push((file.path(), format!("{name}/"))),
                    Ok(t) if t.is_file() && is_document(&file.path()) => {
                        add(&mut found, &mut seen, file.path(), &name, limits)?;
                    }
                    _ => found.other_files += 1,
                }
            }
        }
        found.entries[first..].sort_by(|a, b| a.name.cmp(&b.name));
    }
    Ok(found)
}

fn is_document(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| DOCUMENT_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// Adds a document, unless it has been chosen already.
fn add(
    found: &mut Selection,
    seen: &mut HashSet<PathBuf>,
    path: PathBuf,
    name: &str,
    limits: &Limits,
) -> Result<(), SelectError> {
    if !seen.insert(path.canonicalize().unwrap_or_else(|_| path.clone())) {
        return Ok(());
    }
    if found.entries.len() >= MAX_DOCUMENTS {
        return Err(SelectError::TooMany);
    }
    found.entries.push(Entry {
        path,
        name: clean_value(name, limits.max_value_chars),
    });
    Ok(())
}

/// Comes right before a document is inspected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress<'a> {
    /// From 1.
    pub number: usize,
    pub total: usize,
    pub name: &'a str,
}

/// The result of a batch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    /// The inspected documents, in the order of the selection.
    pub documents: Vec<BatchDocument>,
    /// How many were chosen. More than `documents` if the batch was cancelled.
    pub selected: usize,
    pub other_files: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchDocument {
    /// The place in the selection, from 1.
    pub number: usize,
    /// See [`Entry::name`].
    pub file_name: String,
    /// Why nothing was inspected.
    pub reason: Option<Reason>,
    /// The privacy summary, which has nothing from the document.
    pub summary: Summary,
}

/// Inspects the documents. `progress` is called before each one and can stop the
/// batch there; what has been inspected is then in the result.
pub fn inspect_batch(
    selection: &Selection,
    limits: &Limits,
    progress: impl FnMut(Progress) -> ControlFlow<()>,
) -> Batch {
    inspect_with(selection, progress, |path| inspect_path(path, limits))
}

fn inspect_with(
    selection: &Selection,
    mut progress: impl FnMut(Progress) -> ControlFlow<()>,
    inspect: impl Fn(&Path) -> Report,
) -> Batch {
    let total = selection.entries.len();
    let mut documents = Vec::new();
    for (i, Entry { path, name }) in selection.entries.iter().enumerate() {
        let number = i + 1;
        let step = Progress {
            number,
            total,
            name,
        };
        if progress(step).is_break() {
            break;
        }
        // A fault in this program that one document brings out does not stop the others.
        let report = catch_unwind(AssertUnwindSafe(|| inspect(path)))
            .unwrap_or_else(|_| stopped_report(name));
        documents.push(BatchDocument {
            number,
            file_name: name.clone(),
            reason: report.reason,
            summary: Summary::of(&report),
        });
    }
    Batch {
        documents,
        selected: total,
        other_files: selection.other_files,
    }
}

/// How many documents there are of each kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub selected: usize,
    pub complete: usize,
    pub partial: usize,
    pub unsupported: usize,
    pub failed: usize,
    /// Not inspected because the batch was cancelled.
    pub not_started: usize,
    pub other_files: u64,
}

/// What a rule found in all documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RuleTotal {
    pub rule: &'static str,
    pub check: CheckId,
    pub documents: usize,
    /// How many items all of them have.
    pub count: u64,
}

/// Which documents to show. The totals of a batch are always about all of them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    /// Documents with findings in this check, with only that check. A document
    /// in which the check did not run completely is there too: it may have some.
    Check(CheckId),
    /// Documents that were not inspected completely.
    Incomplete,
}

impl Filter {
    /// The id in reports and options, if not every document is shown.
    pub fn as_str(self) -> Option<&'static str> {
        match self {
            Filter::All => None,
            Filter::Check(check) => Some(check.as_str()),
            Filter::Incomplete => Some("incomplete"),
        }
    }
}

impl FromStr for Filter {
    type Err = ();

    fn from_str(id: &str) -> Result<Self, ()> {
        match id {
            "all" => Ok(Filter::All),
            "incomplete" => Ok(Filter::Incomplete),
            _ => CheckId::ALL
                .into_iter()
                .find(|c| c.as_str() == id)
                .map(Filter::Check)
                .ok_or(()),
        }
    }
}

impl Batch {
    pub fn cancelled(&self) -> bool {
        self.documents.len() < self.selected
    }

    /// True when every chosen document was inspected, completely or partly.
    pub fn all_inspected(&self) -> bool {
        let t = self.totals();
        t.complete + t.partial == t.selected
    }

    pub fn totals(&self) -> Totals {
        let mut totals = Totals {
            selected: self.selected,
            not_started: self.selected - self.documents.len(),
            other_files: self.other_files,
            ..Totals::default()
        };
        for document in &self.documents {
            *match document.summary.status {
                ReportStatus::Complete => &mut totals.complete,
                ReportStatus::Partial => &mut totals.partial,
                ReportStatus::Unsupported => &mut totals.unsupported,
                ReportStatus::Failed => &mut totals.failed,
            } += 1;
        }
        totals
    }

    /// The documents that the filter shows.
    pub fn documents(&self, filter: Filter) -> Vec<BatchDocument> {
        self.documents
            .iter()
            .filter(|d| match filter {
                Filter::All => true,
                Filter::Incomplete => d.summary.status != ReportStatus::Complete,
                Filter::Check(check) => {
                    d.summary.findings.iter().any(|f| f.check == check)
                        || d.summary
                            .checks
                            .iter()
                            .any(|c| c.check == check && c.status != CheckStatus::Inspected)
                }
            })
            .cloned()
            .map(|mut d| {
                if let Filter::Check(check) = filter {
                    d.summary.checks.retain(|c| c.check == check);
                    d.summary.findings.retain(|f| f.check == check);
                }
                d
            })
            .collect()
    }
}

/// The findings of the documents by rule, in the order of the checks and the rules.
pub fn by_rule(documents: &[BatchDocument]) -> Vec<RuleTotal> {
    let mut totals: BTreeMap<(CheckId, &'static str), RuleTotal> = BTreeMap::new();
    for &SummaryFinding { rule, check, count } in documents.iter().flat_map(|d| &d.summary.findings)
    {
        let total = totals.entry((check, rule)).or_insert(RuleTotal {
            rule,
            check,
            documents: 0,
            count: 0,
        });
        total.documents += 1;
        total.count = total.count.saturating_add(count);
    }
    totals.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fault_in_one_document_does_not_stop_the_others() {
        let entry = |name: &str| Entry {
            path: name.into(),
            name: name.into(),
        };
        let selection = Selection {
            entries: vec![entry("a"), entry("bad"), entry("c")],
            other_files: 0,
        };
        let batch = inspect_with(
            &selection,
            |_| ControlFlow::Continue(()),
            |path| {
                assert!(!path.ends_with("bad"), "a fault for the test");
                inspect_path(path, &Limits::default())
            },
        );
        let reasons: Vec<_> = batch.documents.iter().map(|d| d.reason).collect();
        assert_eq!(
            reasons,
            [
                Some(Reason::Unreadable),
                Some(Reason::Stopped),
                Some(Reason::Unreadable)
            ]
        );
    }

    #[test]
    fn filters_have_ids() {
        for filter in [Filter::Incomplete, Filter::Check(CheckId::Comments)] {
            let id = filter.as_str().expect("id");
            assert_eq!(id.parse(), Ok(filter));
        }
        assert_eq!("all".parse(), Ok(Filter::All));
        assert_eq!("other".parse::<Filter>(), Err(()));
    }
}
