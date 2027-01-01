// @vitest-environment happy-dom

// Several documents on the whole page; only the calls to the Rust side are replaced.

import { readFileSync } from "node:fs";
import { beforeEach, describe, expect, it, vi } from "vitest";
import fi from "../crates/core/texts/fi.json";
import type { BatchView, Handlers, Reports } from "../src/api";
import type { BatchReport, Labels, Report } from "../src/types";

const read = (path: string): string => readFileSync(`${process.cwd()}/${path}`, "utf8");
const demo = JSON.parse(read("examples/reports/demo.docx.json")) as Report;
const example = JSON.parse(read("examples/reports/batch/batch-report.json")) as BatchReport;
const [first, ...others] = example.documents;
if (!first) {
  throw new Error("the example has no documents");
}
const failed = {
  ...first,
  number: 2,
  fileName: "sub/<b>broken</b>.docx",
  format: "unknown" as const,
  status: "failed" as const,
  reason: "damaged" as const,
  checks: first.checks.map((c) => ({ ...c, status: "not_inspected" as const })),
  findings: [],
};
const report: BatchReport = {
  ...example,
  cancelled: true,
  totals: { ...example.totals, selected: 7, failed: 1, notStarted: 1 },
  documents: [first, failed, ...others.map((d) => ({ ...d, number: d.number + 1 }))],
};
const finnish: Labels = {
  checks: fi.checks,
  rules: Object.fromEntries(Object.entries(fi.rules).map(([id, { title }]) => [id, title])),
  reasons: fi.reasons,
  notInspected: fi.not_inspected,
};
const english: Labels = {
  checks: Object.fromEntries(demo.checks.map((c) => [c.id, c.label])) as Labels["checks"],
  rules: Object.fromEntries(demo.findings.map((f) => [f.id, f.title])),
  reasons: { ...fi.reasons, damaged: "The file is damaged." },
  notInspected: Object.fromEntries(demo.not_inspected.map((n) => [n.id, n.description])),
};
const view: BatchView = { report, labels: { en: english, fi: finnish } };

let handlers: Handlers;
const api = {
  currentReport: vi.fn(() => Promise.resolve(null)),
  openDocument: vi.fn(),
  openBatch: vi.fn<(folder: boolean, language: string) => Promise<BatchView | null>>(),
  cancelBatch: vi.fn(() => Promise.resolve()),
  batchReport: vi.fn<(filter: string) => Promise<BatchReport>>(),
  openBatchDocument: vi.fn<(number: number) => Promise<Reports>>(),
  saveReport: vi.fn<() => Promise<string | null>>(),
  saveBatch: vi.fn<() => Promise<string | null>>(),
  subscribe: vi.fn((h: Handlers) => {
    handlers = h;
    return Promise.resolve(() => undefined);
  }),
};
vi.mock("../src/api", () => api);
vi.mock("../src/styles.css", () => ({}));

const settle = (): Promise<void> => new Promise((resolve) => setTimeout(resolve));
const find = <T extends HTMLElement>(selector: string): T => {
  const node = document.querySelector<T>(selector);
  if (!node) {
    throw new Error(`no ${selector}`);
  }
  return node;
};
const text = (selector: string): string => find(selector).textContent.replace(/\s+/g, " ").trim();
const rows = (): string[] =>
  Array.from(document.querySelectorAll("#documents-title ~ .table tbody tr"), (r) => r.textContent);

function choose(selector: string, value: string): void {
  const list = find<HTMLSelectElement>(selector);
  list.value = value;
  list.dispatchEvent(new Event("change"));
}

describe("several documents", () => {
  beforeEach(async () => {
    vi.clearAllMocks();
    vi.spyOn(navigator, "languages", "get").mockReturnValue(["en"]);
    const page = new DOMParser().parseFromString(read("index.html"), "text/html");
    page.querySelector("script")?.remove();
    document.documentElement.replaceChildren(...page.documentElement.childNodes);
    vi.resetModules();
    await import("../src/main");
    await settle();
  });

  it("have a row each, also the one that failed", async () => {
    api.openBatch.mockResolvedValue(view);
    find("#open-folder").click();
    await settle();
    expect(api.openBatch).toHaveBeenCalledWith(true, "en");
    expect(text("#status")).toBe("Inspected 5 of 7 documents, completely or partly.");
    expect(rows().length).toBe(6);
    expect(rows()[0]).toContain("Comments: 1");
    expect(rows()[1]).toContain("The file is damaged.");
    // A name is text, never markup.
    expect(rows()[1]).toContain("sub/<b>broken</b>.docx");
    expect(document.querySelector("#content b")).toBeNull();
    expect(text("#content")).toContain("cancelled before every document");
    expect(text("#content")).not.toContain("Ada Lovelace");
  });

  it("show their progress and can be cancelled", async () => {
    let ready: (view: BatchView | null) => void = () => undefined;
    api.openBatch.mockReturnValue(new Promise((resolve) => (ready = resolve)));
    find("#open-several").click();
    expect(api.openBatch).toHaveBeenCalledWith(false, "en");
    handlers.batchStarted();
    expect(find("#progress").hidden).toBe(false);
    expect(text("#progress-text")).toBe("Looking for documents…");
    handlers.progress({ number: 2, total: 6, name: "a.docx" });
    expect(text("#progress-text")).toBe("Document 2 of 6: a.docx");
    expect(find<HTMLProgressElement>("#progress-bar").value).toBe(1);
    expect(find<HTMLButtonElement>("#open").disabled).toBe(true);

    // Dropping something meanwhile is refused and does not end the batch.
    handlers.failed({ en: "Wait.", fi: "Odota." });
    expect(find<HTMLButtonElement>("#open").disabled).toBe(true);

    find("#cancel").click();
    expect(api.cancelBatch).toHaveBeenCalledTimes(1);
    expect(text("#progress-text")).toBe("Stopping after this document…");
    ready(null);
    await settle();
    expect(find("#progress").hidden).toBe(true);
    expect(find<HTMLButtonElement>("#open").disabled).toBe(false);
    expect(text("#status")).toBe("Nothing was inspected.");
  });

  it("can be filtered, and the export is what is shown", async () => {
    handlers.batchStarted();
    handlers.batchFinished(view);
    api.batchReport.mockResolvedValue({ ...report, filter: "incomplete", documents: [failed] });
    choose("#filter", "incomplete");
    await settle();
    expect(api.batchReport).toHaveBeenCalledWith("incomplete");
    expect(rows().length).toBe(1);
    expect(find<HTMLSelectElement>("#filter").value).toBe("incomplete");

    api.saveBatch.mockResolvedValue("privacy-batch-report.html");
    find('[data-export="html"]').click();
    await settle();
    expect(api.saveBatch).toHaveBeenCalledWith("html", "en", "incomplete");
    expect(api.saveReport).not.toHaveBeenCalled();
    expect(text("#status")).toBe("Report saved as privacy-batch-report.html.");
  });

  it("open one by one, and the list is there again", async () => {
    handlers.batchFinished(view);
    api.openBatchDocument.mockResolvedValue({ en: demo, fi: demo });
    find('[data-number="1"]').click();
    await settle();
    expect(api.openBatchDocument).toHaveBeenCalledWith(1);
    expect(text("#report-title")).toBe("demo.docx");
    expect(text("#content")).toContain("Ada Lovelace");
    api.saveReport.mockResolvedValue(null);
    find('[data-export="json"]').click();
    expect(api.saveReport).toHaveBeenCalledWith("json", "en");

    choose("#language", "fi");
    expect(text("#back")).toBe("Takaisin luetteloon");
    find("#back").click();
    expect(rows().length).toBe(6);
    expect(document.activeElement?.getAttribute("data-number")).toBe("1");
    expect(rows()[1]).toContain("Tiedosto on vioittunut");
    expect(text("#content")).toContain("Useita asiakirjoja");
  });

  it("tell why they could not be inspected", () => {
    handlers.batchStarted();
    handlers.batchFailed({ en: "There are no documents to inspect.", fi: "Ei löytynyt." });
    expect(text("#status")).toBe("There are no documents to inspect.");
    expect(find("#progress").hidden).toBe(true);
    expect(find<HTMLButtonElement>("#open-folder").disabled).toBe(false);
  });
});
