// The list of several inspected documents. As in view.ts, every text goes to
// textContent; the names of files are untrusted too.

import type { BatchView } from "./api";
import type { Language } from "./language";
import { TEXTS, type Texts } from "./texts";
import type { BatchDocument, BatchFilter, BatchReport, Format, Labels } from "./types";
import { el } from "./view";

export interface BatchActions {
  filter: (filter: BatchFilter) => void;
  open: (number: number) => void;
}

const FORMATS: Record<Format, string> = {
  docx: "DOCX",
  xlsx: "XLSX",
  pptx: "PPTX",
  odt: "ODT",
  pdf: "PDF",
  unsupported: "–",
  unknown: "–",
};

function summary(report: BatchReport, t: Texts): HTMLElement {
  const n = report.totals;
  const rows: [string, number][] = [
    [t.selected, n.selected],
    [t.reportStatus.complete, n.complete],
    [t.reportStatus.partial, n.partial],
    [t.reportStatus.unsupported, n.unsupported],
    [t.reportStatus.failed, n.failed],
    [t.notStarted, n.notStarted],
    [t.otherFiles, n.otherFiles],
  ];
  return el(
    "section",
    { class: "summary", "aria-labelledby": "report-title" },
    el("h2", { id: "report-title", tabindex: "-1" }, t.batchTitle),
    el(
      "dl",
      {},
      ...rows
        .filter(([, count], i) => i === 0 || count > 0)
        .flatMap(([name, count]) => [el("dt", {}, name), el("dd", {}, String(count))]),
    ),
    report.cancelled ? el("p", { class: "detail" }, t.cancelled) : null,
    el("p", { class: "disclaimer" }, t.batchDisclaimer),
  );
}

function filterList(filter: BatchFilter, labels: Labels, t: Texts, change: BatchActions["filter"]): HTMLElement {
  const list = el("select", { id: "filter" });
  const add = (value: string, text: string): void => {
    list.append(el("option", { value }, text));
  };
  add("all", t.showAll);
  add("incomplete", t.showIncomplete);
  for (const [id, name] of Object.entries(labels.checks)) {
    add(id, t.showCheck(name));
  }
  list.value = filter;
  list.addEventListener("change", () => change(list.value as BatchFilter));
  return el(
    "div",
    { class: "filter" },
    el("label", { for: "filter" }, t.show),
    list,
    filter === "all" || filter === "incomplete" ? null : el("p", { class: "muted" }, t.filterNote),
  );
}

/** Why nothing was inspected, or the number of findings of each check. */
function result(d: BatchDocument, labels: Labels, t: Texts): HTMLElement | string {
  if (d.reason) {
    return labels.reasons[d.reason];
  }
  const lines = d.checks.flatMap(({ check, status }) => {
    const count = d.findings.filter((f) => f.check === check).length;
    if (status === "inspected") {
      return count > 0 ? [`${labels.checks[check]}: ${count}`] : [];
    }
    return [`${labels.checks[check]}: ${count} (${t.checkStatus[status].toLowerCase()})`];
  });
  return lines.length > 0 ? el("ul", {}, ...lines.map((line) => el("li", {}, line))) : t.findings(0);
}

function head(...names: string[]): HTMLElement {
  return el("thead", {}, el("tr", {}, ...names.map((name) => el("th", { scope: "col" }, name))));
}

function documents(report: BatchReport, labels: Labels, t: Texts, open: BatchActions["open"]): HTMLElement {
  if (report.documents.length === 0) {
    return el("p", { class: "empty-result" }, t.nothingToShow);
  }
  const rows = report.documents.map((d) => {
    const button = el(
      "button",
      { type: "button", class: "link", "data-number": String(d.number), "aria-label": t.openReport(d.fileName) },
      d.fileName,
    );
    button.addEventListener("click", () => open(d.number));
    return el(
      "tr",
      {},
      el("td", {}, String(d.number)),
      el("td", { class: "name" }, button),
      el("td", {}, FORMATS[d.format]),
      el("td", {}, el("span", { class: `status-${d.status}` }, t.reportStatus[d.status])),
      el("td", {}, result(d, labels, t)),
    );
  });
  return el(
    "div",
    { class: "table" },
    el("table", {}, head("#", t.file, t.format, t.status, t.findingsColumn), el("tbody", {}, ...rows)),
  );
}

function byRule(report: BatchReport, labels: Labels, t: Texts): HTMLElement | null {
  if (report.findings.length === 0) {
    return null;
  }
  const rows = report.findings.map((f) =>
    el(
      "tr",
      {},
      el("td", {}, labels.rules[f.rule] ?? f.rule, " ", el("code", {}, f.rule)),
      el("td", {}, String(f.documents)),
      el("td", {}, String(f.count)),
    ),
  );
  return el(
    "section",
    { "aria-labelledby": "rules-title" },
    el("h2", { id: "rules-title" }, t.byRule),
    el("div", { class: "table" }, el("table", {}, head(t.rule, t.documents, t.items), el("tbody", {}, ...rows))),
  );
}

/** Builds the list. `report` has the documents that the filter shows. */
export function renderBatch(
  report: BatchReport,
  labels: BatchView["labels"],
  language: Language,
  actions: BatchActions,
): HTMLElement {
  const t = TEXTS[language];
  const names = labels[language];
  return el(
    "div",
    { class: "report batch" },
    summary(report, t),
    el(
      "section",
      { "aria-labelledby": "documents-title" },
      el("h2", { id: "documents-title" }, t.documents),
      filterList(report.filter ?? "all", names, t, actions.filter),
      documents(report, names, t, actions.open),
    ),
    byRule(report, names, t),
    el(
      "details",
      { class: "not-inspected" },
      el("summary", {}, t.notInspected),
      el("ul", {}, ...report.notInspected.map((id) => el("li", {}, names.notInspected[id] ?? id))),
    ),
  );
}
