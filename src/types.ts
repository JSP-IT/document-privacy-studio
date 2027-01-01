// TypeScript view of the inspection report (schema 1.0).
// Source of truth: crates/core/src/report.rs and schemas/inspection-report-v1.schema.json.

export type Format = "docx" | "xlsx" | "pptx" | "odt" | "pdf" | "unsupported" | "unknown";
export type ReportStatus = "complete" | "partial" | "unsupported" | "failed";
export type CheckStatus = "inspected" | "partial" | "not_inspected";
export type CheckId =
  | "people"
  | "properties"
  | "comments"
  | "tracked_changes"
  | "external_references"
  | "embedded_objects"
  | "macros"
  | "hidden_content"
  | "archive";

export interface Item {
  label: string;
  value: string;
}

export interface Finding {
  id: string;
  check: CheckId;
  title: string;
  explanation: string;
  value?: string;
  count?: number;
  items?: Item[];
  items_truncated?: boolean;
  locations: string[];
}

export interface Check {
  id: CheckId;
  label: string;
  status: CheckStatus;
  findings: number;
  notes?: string[];
}

export interface DocumentInfo {
  file_name: string;
  size_bytes: number;
  sha256?: string;
  format: Format;
  format_label: string;
}

export interface NotInspected {
  id: string;
  description: string;
}

export interface Report {
  $schema: string;
  schema_version: string;
  tool: { name: string; version: string };
  document: DocumentInfo;
  status: ReportStatus;
  status_detail?: string;
  checks: Check[];
  findings: Finding[];
  not_inspected: NotInspected[];
}

/** `summary` is the privacy summary; the others are forms of the report. */
export type ExportFormat = "json" | "html" | "markdown" | "summary";

// The report of several documents. Source of truth: crates/core/src/batch_report.rs.

export type Reason =
  | "unreadable"
  | "too_large"
  | "legacy_or_encrypted"
  | "unsupported_type"
  | "damaged"
  | "stopped";

/** Which documents of a batch are shown: all, those with a check, or those not inspected completely. */
export type BatchFilter = "all" | "incomplete" | CheckId;

export interface BatchDocument {
  number: number;
  fileName: string;
  format: Format;
  status: ReportStatus;
  reason?: Reason;
  checks: { check: CheckId; status: CheckStatus }[];
  findings: { rule: string; check: CheckId; count: number }[];
}

export interface BatchReport {
  format: string;
  version: number;
  tool: { name: string; version: string };
  cancelled: boolean;
  totals: {
    selected: number;
    complete: number;
    partial: number;
    unsupported: number;
    failed: number;
    notStarted: number;
    otherFiles: number;
  };
  filter?: BatchFilter;
  documents: BatchDocument[];
  findings: { rule: string; check: CheckId; documents: number; count: number }[];
  notInspected: string[];
}

/** What the ids of a batch report are called. */
export interface Labels {
  checks: Record<CheckId, string>;
  rules: Record<string, string>;
  reasons: Record<Reason, string>;
  notInspected: Record<string, string>;
}
