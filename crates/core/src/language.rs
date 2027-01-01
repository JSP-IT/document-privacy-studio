//! The languages of a report that is meant for reading.
//!
//! An inspection always makes an English report, because its JSON form is a
//! versioned format. [`Language::report`] translates a finished report by rule
//! id, check id or the English text. The Finnish texts are in `texts/fi.json`,
//! which the user interface reads too; its tests check that no text is missing.
//!
//! Labels and values can also come from the document. Which ones are this
//! crate's own depends on the rule (see [`Finnish::item`]), so that a name such
//! as "Comments" in a document stays as it is.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::report::{
    Check, CheckId, CheckStatus, Finding, Item, NotInspected, Reason, Report, ReportStatus,
    never_inspected, never_inspected_in_pdf,
};
use crate::rules;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Fi,
}

impl Language {
    /// The language code, as in the `lang` attribute of HTML.
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Fi => "fi",
        }
    }

    /// The report in this language. Ids, counts and what comes from the
    /// document stay as they are. The report must be as the inspection made it.
    pub fn report(self, report: &Report) -> Cow<'_, Report> {
        match self {
            Language::En => Cow::Borrowed(report),
            Language::Fi => Cow::Owned(FINNISH.report(report)),
        }
    }

    /// What ids are called, for showing a batch, which has only ids.
    pub fn labels(self) -> Labels {
        let fi = (self == Language::Fi).then_some(&*FINNISH);
        let pick = |table: fn(&Finnish) -> &BTreeMap<&'static str, &'static str>,
                    id: &'static str,
                    english: &'static str| {
            let text = fi.and_then(|f| table(f).get(id).copied());
            (id, text.unwrap_or(english))
        };
        Labels {
            checks: CheckId::ALL
                .iter()
                .map(|c| pick(|f| &f.checks, c.as_str(), c.label()))
                .collect(),
            rules: rules::ALL
                .iter()
                .map(|r| {
                    let text = fi.and_then(|f| f.rules.get(r.id)).map(|t| t.title);
                    (r.id, text.unwrap_or(r.title))
                })
                .collect(),
            reasons: Reason::ALL
                .iter()
                .map(|r| pick(|f| &f.reasons, r.as_str(), r.text()))
                .collect(),
            not_inspected: never_inspected()
                .iter()
                .chain(&never_inspected_in_pdf())
                .map(|n| pick(|f| &f.not_inspected, n.id, n.description))
                .collect(),
        }
    }

    pub(crate) fn words(self) -> &'static Words {
        match self {
            Language::En => &ENGLISH,
            Language::Fi => &FINNISH.words,
        }
    }
}

/// The names of checks and rules and the texts of reasons and uninspected things, by id.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Labels {
    pub checks: BTreeMap<&'static str, &'static str>,
    pub rules: BTreeMap<&'static str, &'static str>,
    pub reasons: BTreeMap<&'static str, &'static str>,
    pub not_inspected: BTreeMap<&'static str, &'static str>,
}

impl FromStr for Language {
    type Err = ();

    fn from_str(code: &str) -> Result<Self, ()> {
        [Language::En, Language::Fi]
            .into_iter()
            .find(|l| l.code() == code)
            .ok_or(())
    }
}

/// What the HTML and Markdown reports say around the findings.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    pub report_title: &'static str,
    pub format: &'static str,
    pub size: &'static str,
    /// The unit after the number one.
    pub byte: &'static str,
    pub bytes: &'static str,
    pub status: &'static str,
    pub detail: &'static str,
    pub tool: &'static str,
    pub schema: &'static str,
    pub disclaimer: &'static str,
    pub checks: &'static str,
    pub check: &'static str,
    pub findings: &'static str,
    pub note: &'static str,
    pub value: &'static str,
    pub count: &'static str,
    pub more_entries: &'static str,
    pub rule: &'static str,
    /// Comes right before the names of the parts, with its space.
    pub found_in: &'static str,
    pub not_inspected: &'static str,
    pub report_status: ReportStatusWords,
    pub check_status: CheckStatusWords,
    pub batch: BatchWords,
}

/// What a report of several documents says.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BatchWords {
    pub title: &'static str,
    pub disclaimer: &'static str,
    pub cancelled: &'static str,
    /// Before the name of a check, when the report is not about all documents.
    pub only: &'static str,
    pub only_incomplete: &'static str,
    pub selected: &'static str,
    pub not_started: &'static str,
    pub other_files: &'static str,
    pub documents: &'static str,
    pub file: &'static str,
    pub nothing_found: &'static str,
    pub nothing_to_show: &'static str,
    pub by_rule: &'static str,
    pub items: &'static str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReportStatusWords {
    complete: &'static str,
    partial: &'static str,
    unsupported: &'static str,
    failed: &'static str,
}

impl ReportStatusWords {
    pub fn of(&self, status: ReportStatus) -> &'static str {
        match status {
            ReportStatus::Complete => self.complete,
            ReportStatus::Partial => self.partial,
            ReportStatus::Unsupported => self.unsupported,
            ReportStatus::Failed => self.failed,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CheckStatusWords {
    inspected: &'static str,
    partial: &'static str,
    not_inspected: &'static str,
}

impl CheckStatusWords {
    pub fn of(&self, status: CheckStatus) -> &'static str {
        match status {
            CheckStatus::Inspected => self.inspected,
            CheckStatus::Partial => self.partial,
            CheckStatus::NotInspected => self.not_inspected,
        }
    }
}

static ENGLISH: Words = Words {
    report_title: "Privacy inspection",
    format: "Format",
    size: "Size",
    byte: "bytes",
    bytes: "bytes",
    status: "Status",
    detail: "Detail",
    tool: "Tool",
    schema: "report schema",
    disclaimer: "This report lists metadata and structures that Document Privacy Studio recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed, and formats change. Review the document itself before sharing it.",
    checks: "Checks",
    check: "Check",
    findings: "Findings",
    note: "Note",
    value: "Value",
    count: "Count",
    more_entries: "…more entries not listed",
    rule: "Rule",
    found_in: "found in ",
    not_inspected: "Not inspected by this version",
    report_status: ReportStatusWords {
        complete: "Complete: every check ran",
        partial: "Partial: some checks did not run completely",
        unsupported: "Unsupported: nothing was inspected",
        failed: "Failed: the file could not be inspected",
    },
    check_status: CheckStatusWords {
        inspected: "Inspected",
        partial: "Partly inspected",
        not_inspected: "Not inspected",
    },
    batch: BatchWords {
        title: "Privacy inspection of several documents",
        disclaimer: "This report has the names of the files and the kinds and numbers of findings, but not the values that were found. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed. Review the documents themselves before sharing them.",
        cancelled: "The inspection was cancelled before every document was inspected.",
        only: "Only documents with findings in this check, or in which it did not run completely",
        only_incomplete: "Only documents that were not inspected completely",
        selected: "Documents chosen",
        not_started: "Not started",
        other_files: "Other files in the folders, not inspected",
        documents: "Documents",
        file: "File",
        nothing_found: "Nothing found",
        nothing_to_show: "No documents.",
        by_rule: "Findings in all these documents",
        items: "Items",
    },
};

static FINNISH: LazyLock<Finnish> = LazyLock::new(|| {
    // Part of the program, and read by every test of the Finnish report.
    serde_json::from_str(include_str!("../texts/fi.json")).expect("texts/fi.json is valid")
});

/// `texts/fi.json`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'static"))]
struct Finnish {
    words: Words,
    /// Units of 1024, 1024² and 1024³ bytes.
    units: [&'static str; 3],
    /// By check id.
    checks: BTreeMap<&'static str, &'static str>,
    /// Why a document of a batch was not inspected, by id.
    reasons: BTreeMap<&'static str, &'static str>,
    /// By the id of the uninspected thing.
    not_inspected: BTreeMap<&'static str, &'static str>,
    /// By rule id.
    rules: BTreeMap<&'static str, RuleTexts>,
    formats: BTreeMap<&'static str, &'static str>,
    /// Labels and values that the inspectors give to the details of a finding.
    items: Table,
    /// Why something was not inspected.
    messages: Table,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleTexts {
    title: &'static str,
    explanation: &'static str,
}

impl Finnish {
    fn report(&self, report: &Report) -> Report {
        let mut out = report.clone();
        if let Some(label) = self.formats.get(out.document.format_label.as_str()) {
            out.document.format_label = (*label).to_owned();
        }
        out.status_detail = out.status_detail.map(|d| self.message(&d));
        for check in &mut out.checks {
            self.check(check);
        }
        for finding in &mut out.findings {
            self.finding(finding);
        }
        for NotInspected { id, description } in &mut out.not_inspected {
            *description = self.not_inspected.get(id).unwrap_or(description);
        }
        out
    }

    fn check(&self, check: &mut Check) {
        if let Some(label) = self.checks.get(check.id.as_str()) {
            check.label = label;
        }
        for note in &mut check.notes {
            *note = self.note(note);
        }
    }

    fn finding(&self, finding: &mut Finding) {
        if let Some(texts) = self.rules.get(finding.id) {
            finding.title = texts.title;
            finding.explanation = texts.explanation;
        }
        // The other values are from the document.
        if matches!(
            finding.id,
            "ooxml.app.total_editing_time"
                | "ooxml.docx.track_changes_on"
                | "odf.settings.record_changes"
        ) {
            finding.value = finding.value.as_deref().map(|v| self.own(v));
        }
        for item in &mut finding.items {
            self.item(finding.id, item);
        }
    }

    /// Translates the label and the value of a detail, if they are this
    /// crate's own words in the findings of the rule.
    fn item(&self, rule: &str, item: &mut Item) {
        let Item { label, value } = item;
        match rule {
            "ooxml.core.dates"
            | "ooxml.core.descriptive"
            | "odf.meta.dates"
            | "odf.meta.descriptive"
            | "odf.meta.editing_statistics"
            | "ooxml.rels.external_resources"
            | "ooxml.rels.file_paths"
            | "odf.links.external_resources"
            | "odf.links.file_paths"
            | "odf.hidden.text"
            | "pdf.info.dates"
            | "pdf.info.descriptive"
            | "pdf.info.application"
            | "pdf.links.hyperlinks"
            | "pdf.invisible_text"
            | "pdf.pages_without_text" => *label = self.own(label),
            "pdf.links.external_resources" | "pdf.links.file_paths" => {
                *label = self.own(label);
                *value = self.name(value);
            }
            "odf.macros.event_listeners" => {
                if label == "event" || label == "Link to a macro" {
                    *label = self.own(label);
                }
            }
            "ooxml.custom.properties" | "odf.meta.user_defined" => *label = self.name(label),
            "ooxml.docx.tracked_changes" | "odf.tracked_changes" => {
                *label = self.own(label);
                *value = self.own(value);
            }
            "ooxml.people.list"
            | "ooxml.comments"
            | "odf.annotations"
            | "ooxml.xlsx.revision_log"
            | "ooxml.xlsx.hidden_sheets"
            | "ooxml.pptx.hidden_slides"
            | "odf.embedded.objects"
            | "pdf.annotations"
            | "pdf.application_data"
            | "pdf.hidden_layers"
            | "odf.macros.basic"
            | "odf.macros.scripts"
            | "archive.duplicate_entry_names"
            | "archive.encrypted_entries" => {
                *label = self.name(label);
                *value = self.own(value);
            }
            "pdf.signatures" | "pdf.form_fields" => {
                *label = self.name(label);
                // The rest is from the document.
                if matches!(
                    value.as_str(),
                    "signature" | "long text" | "password, not shown here"
                ) {
                    *value = self.own(value);
                }
            }
            "pdf.attachments" => {
                *label = self.name(label);
                *value = if value == "attached file" {
                    self.own(value)
                } else {
                    self.size(value)
                };
            }
            "archive.unsafe_entry_names" => *value = self.message(value),
            "ooxml.embedded.objects" | "ooxml.macros.vba_project" | "ooxml.thumbnail" => {
                *value = self.size(value);
            }
            _ => {}
        }
    }

    fn own(&self, text: &str) -> String {
        self.items
            .translate(text)
            .unwrap_or_else(|| text.to_owned())
    }

    /// A name from the document, or the note that there is none.
    fn name(&self, text: &str) -> String {
        if text == "(no name)" {
            self.own(text)
        } else {
            text.to_owned()
        }
    }

    /// A sentence of the inspectors. An unknown one, such as an error of the
    /// operating system, stays.
    fn message(&self, text: &str) -> String {
        self.messages
            .translate(text)
            .unwrap_or_else(|| text.to_owned())
    }

    /// A note of a check: a sentence, or the name of a part and what is wrong
    /// with it.
    fn note(&self, note: &str) -> String {
        if let Some(whole) = self.messages.translate(note) {
            return whole;
        }
        for (i, _) in note.match_indices(": ") {
            if let Some(problem) = self.messages.translate(&note[i + 2..]) {
                return format!("{}: {problem}", &note[..i]);
            }
        }
        note.to_owned()
    }

    /// "1.5 KiB" or "12 bytes", as the inspectors write a size.
    fn size(&self, text: &str) -> String {
        let Some((number, unit)) = text.split_once(' ') else {
            return text.to_owned();
        };
        let unit = match unit {
            "bytes" if number == "1" => self.words.byte,
            "bytes" => self.words.bytes,
            "KiB" => self.units[0],
            "MiB" => self.units[1],
            _ => return text.to_owned(),
        };
        format!("{} {unit}", number.replace('.', ","))
    }
}

/// English texts and their translations. In a text, `{n}` stands for a number,
/// `{e}` for another text of the table or anything else, and any other `{name}`
/// for something that stays as it is.
#[derive(Deserialize)]
#[serde(
    from = "BTreeMap<&'static str, &'static str>",
    bound(deserialize = "'de: 'static")
)]
struct Table {
    exact: BTreeMap<&'static str, &'static str>,
    patterns: Vec<(Pattern, Pattern)>,
}

impl From<BTreeMap<&'static str, &'static str>> for Table {
    fn from(texts: BTreeMap<&'static str, &'static str>) -> Self {
        let (patterns, exact) = texts
            .into_iter()
            .partition::<BTreeMap<_, _>, _>(|(english, _)| english.contains('{'));
        let mut patterns: Vec<(Pattern, Pattern)> = patterns
            .into_iter()
            .map(|(english, translation)| (Pattern::new(english), Pattern::new(translation)))
            .collect();
        // The most exact text first.
        patterns.sort_by_key(|(english, _)| std::cmp::Reverse(english.fixed_length()));
        Table { exact, patterns }
    }
}

impl Table {
    fn translate(&self, text: &str) -> Option<String> {
        if let Some(translation) = self.exact.get(text) {
            return Some((*translation).to_owned());
        }
        self.patterns.iter().find_map(|(english, translation)| {
            let values = english.values(text)?;
            let mut out = translation.start.to_owned();
            for (name, after) in &translation.rest {
                let value = english
                    .rest
                    .iter()
                    .zip(&values)
                    .find(|((n, _), _)| n == name)
                    .map_or("", |(_, value)| *value);
                let translated = (*name == "e").then(|| self.translate(value)).flatten();
                out.push_str(translated.as_deref().unwrap_or(value));
                out.push_str(after);
            }
            Some(out)
        })
    }
}

/// A text with named gaps, such as "The file could not be read: {e}".
struct Pattern {
    /// What comes before the first gap.
    start: &'static str,
    /// The name of each gap and what comes after it.
    rest: Vec<(&'static str, &'static str)>,
}

impl Pattern {
    fn new(text: &'static str) -> Self {
        let mut pieces = text.split('{');
        Pattern {
            start: pieces.next().unwrap_or_default(),
            rest: pieces.filter_map(|p| p.split_once('}')).collect(),
        }
    }

    fn fixed_length(&self) -> usize {
        self.start.len()
            + self
                .rest
                .iter()
                .map(|(_, after)| after.len())
                .sum::<usize>()
    }

    /// What is in each gap, if this is the text.
    fn values<'t>(&self, text: &'t str) -> Option<Vec<&'t str>> {
        fn fill<'t>(gaps: &[(&str, &str)], text: &'t str, values: &mut Vec<&'t str>) -> bool {
            let Some(((name, after), more)) = gaps.split_first() else {
                return text.is_empty();
            };
            let fits = |value: &str| {
                *name != "n" || !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit())
            };
            if more.is_empty() {
                return text
                    .strip_suffix(after)
                    .filter(|value| fits(value))
                    .map(|value| values.push(value))
                    .is_some();
            }
            for (i, _) in text.rmatch_indices(after) {
                if fits(&text[..i]) {
                    values.push(&text[..i]);
                    if fill(more, &text[i + after.len()..], values) {
                        return true;
                    }
                    values.pop();
                }
            }
            false
        }
        let mut values = Vec::with_capacity(self.rest.len());
        fill(&self.rest, text.strip_prefix(self.start)?, &mut values).then_some(values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(rule: &str, label: &str, value: &str) -> (String, String) {
        let mut item = Item {
            label: label.to_owned(),
            value: value.to_owned(),
        };
        FINNISH.item(rule, &mut item);
        (item.label, item.value)
    }

    #[track_caller]
    fn check_item(rule: &str, english: (&str, &str), finnish: (&str, &str)) {
        let (label, value) = item(rule, english.0, english.1);
        assert_eq!((label.as_str(), value.as_str()), finnish, "{rule}");
    }

    #[test]
    fn details_are_translated_by_rule_and_never_what_comes_from_the_document() {
        for (rule, english, finnish) in [
            (
                "ooxml.core.dates",
                ("Created", "2026-01-02"),
                ("Luotu", "2026-01-02"),
            ),
            (
                "ooxml.core.descriptive",
                ("Title", "Comments"),
                ("Otsikko", "Comments"),
            ),
            (
                "ooxml.custom.properties",
                ("Title", "hidden"),
                ("Title", "hidden"),
            ),
            (
                "ooxml.comments",
                ("hidden", "1 comment"),
                ("hidden", "1 kommentti"),
            ),
            (
                "ooxml.comments",
                ("(no name)", "3 comments"),
                ("(ei nimeä)", "3 kommenttia"),
            ),
            (
                "ooxml.docx.tracked_changes",
                ("Author: hidden", "2 changes"),
                ("Tekijä: hidden", "2 muutosta"),
            ),
            (
                "ooxml.docx.tracked_changes",
                ("Author: 5 changes", "2 changes"),
                ("Tekijä: 5 changes", "2 muutosta"),
            ),
            (
                "odf.tracked_changes",
                ("Author: (no name)", "1 change"),
                ("Tekijä: (ei nimeä)", "1 muutos"),
            ),
            (
                "ooxml.rels.external_resources",
                ("External relationship (x)", "hidden"),
                ("Muu ulkoinen viittaus (x)", "hidden"),
            ),
            (
                "ooxml.people.list",
                ("Ada", "user id ada@example.com, provider AD"),
                ("Ada", "käyttäjätunnus ada@example.com, palvelu AD"),
            ),
            (
                "ooxml.people.list",
                ("Ada", "user id 5 comments"),
                ("Ada", "käyttäjätunnus 5 comments"),
            ),
            (
                "ooxml.people.list",
                ("Ada", "provider None"),
                ("Ada", "palvelu None"),
            ),
            (
                "ooxml.embedded.objects",
                ("a.bin", "1.5 KiB"),
                ("a.bin", "1,5 kt"),
            ),
            (
                "ooxml.embedded.objects",
                ("a.bin", "1 bytes"),
                ("a.bin", "1 tavu"),
            ),
            (
                "ooxml.embedded.objects",
                ("a.bin", "12 bytes"),
                ("a.bin", "12 tavua"),
            ),
            (
                "odf.macros.event_listeners",
                ("hidden", "x"),
                ("hidden", "x"),
            ),
        ] {
            check_item(rule, english, finnish);
        }
    }

    #[test]
    fn messages_are_translated_with_what_is_inside_them() {
        for (english, finnish) in [
            (
                "Inspection stopped: the ZIP archive lists 9000 entries, more than the limit of 4096.",
                "Tarkistus keskeytyi: ZIP-paketissa on 9000 tiedostoa, ja suurin sallittu määrä on 4096.",
            ),
            // What the system says stays as it is.
            (
                "The file could not be opened: Permission denied (os error 13)",
                "Tiedostoa ei voitu avata: Permission denied (os error 13)",
            ),
            // A placeholder in a value is not filled.
            (
                "The file could not be opened: {e} {limit}",
                "Tiedostoa ei voitu avata: {e} {limit}",
            ),
            ("Something new.", "Something new."),
            ("", ""),
        ] {
            assert_eq!(FINNISH.message(english), finnish);
        }
    }

    #[test]
    fn notes_keep_the_name_of_the_part() {
        for (english, finnish) in [
            (
                "word/a: b.xml: the XML is not well-formed: unexpected end tag",
                "word/a: b.xml: XML-osa on virheellinen: odottamaton lopputunniste",
            ),
            (
                "settings.xml: Not inspected: the part is encrypted (the document is password-protected).",
                "settings.xml: Ei tarkistettu: osa on salattu (asiakirja on suojattu salasanalla).",
            ),
            (
                "Only the first 200 of 300 parts of one kind were read.",
                "Samanlaisista osista luettiin vain ensimmäiset 200. Niitä on kaikkiaan 300.",
            ),
            ("something else: entirely", "something else: entirely"),
        ] {
            assert_eq!(FINNISH.note(english), finnish);
        }
    }

    #[test]
    fn languages_have_codes() {
        assert_eq!("fi".parse(), Ok(Language::Fi));
        assert_eq!(Language::default().code(), "en");
        assert_eq!("sv".parse::<Language>(), Err(()));
    }
}
