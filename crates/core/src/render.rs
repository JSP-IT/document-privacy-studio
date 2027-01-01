//! Report output: JSON, Markdown and a self-contained HTML page.
//!
//! All three are deterministic for the same input. Values were already cleaned
//! (control and bidirectional characters made visible, length limited) when the
//! findings were created; here they are additionally escaped for the target
//! format. The HTML page contains no scripts, loads nothing and carries a
//! restrictive Content-Security-Policy.
//!
//! The JSON report is a versioned format and always in English. The other two
//! can be in any [`Language`]; a translated report goes through the same code
//! and the same escaping as the English one.
//!
//! The privacy summary is JSON as well, but not a report: see [`crate::summary`].

use serde::Serialize;

use crate::language::{Language, Words};
use crate::report::{Check, Finding, Report, ReportStatus};
use crate::summary::Summary;

/// Pretty-printed JSON, following `schemas/inspection-report-v1.schema.json`.
pub fn to_json(report: &Report) -> String {
    pretty(report)
}

/// The privacy summary of a report as pretty-printed JSON, following
/// `schemas/privacy-summary-v1.schema.json`. It has no values from the document.
pub fn to_summary(report: &Report) -> String {
    pretty(&Summary::of(report))
}

pub(crate) fn pretty(value: &impl Serialize) -> String {
    let mut s =
        serde_json::to_string_pretty(value).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"));
    s.push('\n');
    s
}

fn findings_of<'a>(report: &'a Report, check: &'a Check) -> impl Iterator<Item = &'a Finding> {
    report.findings.iter().filter(move |f| f.check == check.id)
}

/// The size of the document in bytes, as a number and a word.
fn size(bytes: u64, w: &Words) -> String {
    format!("{bytes} {}", if bytes == 1 { w.byte } else { w.bytes })
}

/// Markdown report.
pub fn to_markdown(report: &Report, language: Language) -> String {
    let report = &*language.report(report);
    let w = language.words();
    let mut out = String::new();
    let d = &report.document;
    out.push_str(&format!("# {}: {}\n\n", w.report_title, md(&d.file_name)));
    out.push_str(&format!("- **{}:** {}\n", w.format, md(&d.format_label)));
    out.push_str(&format!("- **{}:** {}\n", w.size, size(d.size_bytes, w)));
    if let Some(h) = &d.sha256 {
        out.push_str(&format!("- **SHA-256:** `{h}`\n"));
    }
    out.push_str(&format!(
        "- **{}:** {}\n",
        w.status,
        w.report_status.of(report.status)
    ));
    if let Some(detail) = &report.status_detail {
        out.push_str(&format!("- **{}:** {}\n", w.detail, md(detail)));
    }
    out.push_str(&format!(
        "- **{}:** {} {} ({} {})\n\n",
        w.tool, report.tool.name, report.tool.version, w.schema, report.schema_version
    ));
    out.push_str(&format!("> {}\n\n", w.disclaimer));

    out.push_str(&format!(
        "## {}\n\n| {} | {} | {} |\n| --- | --- | --- |\n",
        w.checks, w.check, w.status, w.findings
    ));
    for check in &report.checks {
        out.push_str(&format!(
            "| {} | {} | {} |\n",
            check.label,
            w.check_status.of(check.status),
            check.findings
        ));
    }
    out.push('\n');
    for check in &report.checks {
        let findings: Vec<&Finding> = findings_of(report, check).collect();
        if findings.is_empty() && check.notes.is_empty() {
            continue;
        }
        out.push_str(&format!("## {}\n\n", check.label));
        for note in &check.notes {
            out.push_str(&format!("*{}:* {}\n\n", w.note, md(note)));
        }
        for f in findings {
            out.push_str(&format!("### {}\n\n", f.title));
            if let Some(v) = &f.value {
                out.push_str(&format!("**{}:** {}\n\n", w.value, md(v)));
            }
            if let Some(n) = f.count {
                out.push_str(&format!("**{}:** {n}\n\n", w.count));
            }
            for i in &f.items {
                out.push_str(&format!("- {}: {}\n", md(&i.label), md(&i.value)));
            }
            if f.items_truncated {
                out.push_str(&format!("- {}\n", w.more_entries));
            }
            if !f.items.is_empty() {
                out.push('\n');
            }
            out.push_str(&format!("{}\n\n", f.explanation));
            if !f.locations.is_empty() {
                let locs: Vec<String> = f
                    .locations
                    .iter()
                    .map(|l| format!("`{}`", code(l)))
                    .collect();
                out.push_str(&format!(
                    "{} `{}` · {}{}\n\n",
                    w.rule,
                    f.id,
                    w.found_in,
                    locs.join(", ")
                ));
            } else {
                out.push_str(&format!("{} `{}`\n\n", w.rule, f.id));
            }
        }
    }
    out.push_str(&format!("## {}\n\n", w.not_inspected));
    for n in &report.not_inspected {
        out.push_str(&format!("- {}\n", n.description));
    }
    out
}

/// Escapes Markdown punctuation so values render literally.
pub(crate) fn md(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            // Values never start a line, so list and heading markers need no escaping;
            // `(` after an escaped `]` cannot form a link.
            '\\' | '`' | '*' | '_' | '[' | ']' | '#' | '|' | '<' | '>' | '~' | '&' => {
                out.push('\\');
                out.push(ch);
            }
            '\n' | '\r' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

/// Inline code cannot contain backticks.
fn code(s: &str) -> String {
    s.replace('`', "'")
}

/// Self-contained HTML report.
pub fn to_html(report: &Report, language: Language) -> String {
    let report = &*language.report(report);
    let w = language.words();
    let d = &report.document;
    let mut body = String::new();
    body.push_str(&format!(
        "<h1>{}: {}</h1>\n",
        esc(w.report_title),
        esc(&d.file_name)
    ));
    body.push_str("<dl class=\"meta\">\n");
    body.push_str(&format!(
        "<dt>{}</dt><dd>{}</dd>\n",
        esc(w.format),
        esc(&d.format_label)
    ));
    body.push_str(&format!(
        "<dt>{}</dt><dd>{}</dd>\n",
        esc(w.size),
        esc(&size(d.size_bytes, w))
    ));
    if let Some(h) = &d.sha256 {
        body.push_str(&format!(
            "<dt>SHA-256</dt><dd><code>{}</code></dd>\n",
            esc(h)
        ));
    }
    body.push_str(&format!(
        "<dt>{}</dt><dd class=\"status-{}\">{}</dd>\n",
        esc(w.status),
        status_class(report.status),
        esc(w.report_status.of(report.status))
    ));
    if let Some(detail) = &report.status_detail {
        body.push_str(&format!(
            "<dt>{}</dt><dd>{}</dd>\n",
            esc(w.detail),
            esc(detail)
        ));
    }
    body.push_str(&format!(
        "<dt>{}</dt><dd>{} {} ({} {})</dd>\n</dl>\n",
        esc(w.tool),
        esc(report.tool.name),
        esc(report.tool.version),
        esc(w.schema),
        esc(report.schema_version)
    ));
    body.push_str(&format!(
        "<p class=\"disclaimer\">{}</p>\n",
        esc(w.disclaimer)
    ));

    body.push_str(&format!("<h2>{}</h2>\n<table>\n<thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th><th scope=\"col\">{}</th></tr></thead>\n<tbody>\n", esc(w.checks), esc(w.check), esc(w.status), esc(w.findings)));
    for check in &report.checks {
        body.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            esc(check.label),
            w.check_status.of(check.status),
            check.findings
        ));
    }
    body.push_str("</tbody>\n</table>\n");

    for check in &report.checks {
        let findings: Vec<&Finding> = findings_of(report, check).collect();
        if findings.is_empty() && check.notes.is_empty() {
            continue;
        }
        body.push_str(&format!("<section>\n<h2>{}</h2>\n", esc(check.label)));
        for note in &check.notes {
            body.push_str(&format!(
                "<p class=\"note\">{}: {}</p>\n",
                esc(w.note),
                esc(note)
            ));
        }
        for f in findings {
            body.push_str("<article>\n");
            body.push_str(&format!("<h3>{}</h3>\n", esc(f.title)));
            if let Some(v) = &f.value {
                body.push_str(&format!(
                    "<p class=\"value\"><span>{}:</span> {}</p>\n",
                    esc(w.value),
                    esc(v)
                ));
            }
            if let Some(n) = f.count {
                body.push_str(&format!(
                    "<p class=\"value\"><span>{}:</span> {n}</p>\n",
                    esc(w.count)
                ));
            }
            if !f.items.is_empty() {
                body.push_str("<ul>\n");
                for i in &f.items {
                    body.push_str(&format!(
                        "<li><span>{}</span>: {}</li>\n",
                        esc(&i.label),
                        esc(&i.value)
                    ));
                }
                if f.items_truncated {
                    body.push_str(&format!("<li>{}</li>\n", esc(w.more_entries)));
                }
                body.push_str("</ul>\n");
            }
            body.push_str(&format!("<p>{}</p>\n", esc(f.explanation)));
            let locs: Vec<String> = f
                .locations
                .iter()
                .map(|l| format!("<code>{}</code>", esc(l)))
                .collect();
            body.push_str(&format!(
                "<p class=\"rule\">{} <code>{}</code>{}</p>\n",
                esc(w.rule),
                esc(f.id),
                if locs.is_empty() {
                    String::new()
                } else {
                    format!(" · {}{}", esc(w.found_in), locs.join(", "))
                }
            ));
            body.push_str("</article>\n");
        }
        body.push_str("</section>\n");
    }
    body.push_str(&format!("<h2>{}</h2>\n<ul>\n", esc(w.not_inspected)));
    for n in &report.not_inspected {
        body.push_str(&format!("<li>{}</li>\n", esc(n.description)));
    }
    body.push_str("</ul>\n");

    page(
        language,
        &format!("{}: {}", w.report_title, d.file_name),
        &body,
    )
}

/// A whole HTML page with the styles of a report. `title` is text, `body` is HTML.
pub(crate) fn page(language: Language, title: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\">\n\
<meta name=\"referrer\" content=\"no-referrer\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>{}</title>\n<style>\n{}</style>\n</head>\n<body>\n<main>\n{}</main>\n</body>\n</html>\n",
        language.code(),
        esc(title),
        STYLE,
        body
    )
}

pub(crate) fn status_class(status: ReportStatus) -> &'static str {
    match status {
        ReportStatus::Complete => "complete",
        ReportStatus::Partial => "partial",
        ReportStatus::Unsupported => "unsupported",
        ReportStatus::Failed => "failed",
    }
}

const STYLE: &str = "body{font-family:system-ui,-apple-system,\"Segoe UI\",sans-serif;line-height:1.5;margin:0;color:#1b1f24;background:#fff}
main{max-width:52rem;margin:0 auto;padding:1.5rem}
h1{font-size:1.5rem;overflow-wrap:anywhere}h2{font-size:1.2rem;margin-top:2rem;border-bottom:1px solid #d0d7de}h3{font-size:1rem;margin:0 0 .25rem}
dl.meta{display:grid;grid-template-columns:max-content 1fr;gap:.25rem 1rem}dt{font-weight:600}dd{margin:0;overflow-wrap:anywhere}
.disclaimer{background:#f6f8fa;border-left:4px solid #57606a;padding:.75rem 1rem}
table{border-collapse:collapse;width:100%}th,td{text-align:left;padding:.3rem .5rem;border-bottom:1px solid #d0d7de}
article{border:1px solid #d0d7de;border-radius:6px;padding:.75rem 1rem;margin:.75rem 0}
.value span,li span{font-weight:600}.rule,.note{color:#57606a;font-size:.9rem}li,p{overflow-wrap:anywhere}
code{font-family:ui-monospace,Consolas,monospace;font-size:.9em}
@media (prefers-color-scheme:dark){body{background:#0d1117;color:#e6edf3}.disclaimer{background:#161b22;border-color:#8b949e}h2,th,td,article{border-color:#30363d}.rule,.note{color:#8b949e}}
";

/// Escapes text for HTML element content and attribute values.
pub(crate) fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_escaping() {
        assert_eq!(
            esc("<script>\"x\"&'y'"),
            "&lt;script&gt;&quot;x&quot;&amp;&#39;y&#39;"
        );
    }

    #[test]
    fn markdown_escaping() {
        assert_eq!(
            md("[x](javascript:alert(1)) | *b*"),
            "\\[x\\](javascript:alert(1)) \\| \\*b\\*"
        );
        assert_eq!(md("<img src=x> &amp;"), "\\<img src=x\\> \\&amp;");
        assert_eq!(md("a\nb"), "a b");
    }
}
