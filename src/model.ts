// Pure presentation helpers (no DOM), covered by tests/model.test.ts.

import type { Texts } from "./texts";
import type { Check, Finding, Report } from "./types";

/** One line describing a check's result, e.g. "3 findings" or "Nothing found". */
export function checkSummary(check: Check, t: Texts): string {
  if (check.status === "not_inspected") {
    return t.checkStatus.not_inspected;
  }
  const found = t.findings(check.findings);
  return check.status === "partial" ? t.partly(found) : found;
}

export function formatBytes(bytes: number, t: Texts): string {
  if (bytes < 1024) {
    return t.bytes(bytes);
  }
  let value = bytes;
  let unit = "";
  for (const u of t.units) {
    if (value < 1024) {
      break;
    }
    value /= 1024;
    unit = u;
  }
  return `${value.toFixed(1).replace(".", t.decimalSeparator)} ${unit}`;
}

/** Findings grouped by check, in the report's check order; checks without findings or notes are skipped. */
export function groupFindings(report: Report): { check: Check; findings: Finding[] }[] {
  return report.checks
    .map((check) => ({ check, findings: report.findings.filter((f) => f.check === check.id) }))
    .filter((g) => g.findings.length > 0 || (g.check.notes?.length ?? 0) > 0);
}

/** The headline for a finding: its value, its count, or nothing. */
export function findingHeadline(finding: Finding, t: Texts): string | undefined {
  if (finding.value !== undefined) {
    return finding.value;
  }
  if (finding.count !== undefined) {
    return t.instances(finding.count);
  }
  return undefined;
}

/** A short form of a SHA-256 for display; the full value stays available. */
export function shortHash(hash: string | undefined, t: Texts): string {
  if (!hash) {
    return t.notAvailable;
  }
  return `${hash.slice(0, 12)}…${hash.slice(-6)}`;
}

/** The number of findings summarised for screen readers after an inspection. */
export function announcement(report: Report, t: Texts): string {
  return t.announcement(report.document.file_name, t.reportStatus[report.status], report.findings.length);
}
