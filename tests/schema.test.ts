import { readFileSync, readdirSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, it } from "vitest";
import type { Report } from "../src/types";

const root = new URL("../", import.meta.url);
const schema = JSON.parse(readFileSync(new URL("schemas/inspection-report-v1.schema.json", root), "utf8")) as object;
const reports = readdirSync(new URL("examples/reports/", root)).filter((f) => f.endsWith(".json"));

describe("inspection report schema", () => {
  const ajv = new Ajv2020({ allErrors: true, strict: true });
  const validate = ajv.compile(schema);

  it("has example reports to check", () => {
    expect(reports.length).toBeGreaterThanOrEqual(4);
  });

  it.each(reports)("%s matches the schema", (file) => {
    const report: unknown = JSON.parse(readFileSync(new URL(`examples/reports/${file}`, root), "utf8"));
    const ok = validate(report);
    expect(validate.errors ?? []).toEqual([]);
    expect(ok).toBe(true);
  });

  it("rejects a report with an unknown status", () => {
    const report = JSON.parse(readFileSync(new URL(`examples/reports/${reports[0]}`, root), "utf8")) as Record<
      string,
      unknown
    >;
    expect(validate({ ...report, status: "safe" })).toBe(false);
  });
});

describe("privacy summary schema", () => {
  const ajv = new Ajv2020({ allErrors: true, strict: true });
  const read = (path: string): Record<string, unknown> =>
    JSON.parse(readFileSync(new URL(path, root), "utf8")) as Record<string, unknown>;
  const validate = ajv.compile(read("schemas/privacy-summary-v1.schema.json"));
  const folder = "examples/reports/summary/";
  const summaries = readdirSync(new URL(folder, root));

  it("has an example for every example report", () => {
    expect(summaries.sort()).toEqual([...reports].sort());
  });

  it.each(summaries)("%s matches the schema", (file) => {
    validate(read(folder + file));
    expect(validate.errors ?? []).toEqual([]);
  });

  it("knows the rules, checks and ids of the report", () => {
    const report = read("examples/reports/demo.docx.json") as unknown as Report;
    const summary = read(`${folder}demo.docx.json`);
    const rules = Array.from(
      readFileSync(new URL("crates/core/src/rules.rs", root), "utf8").matchAll(/^ {4}\w+ = \("([^"]+)"/gm),
      (m) => ({ rule: m[1], check: "people", count: 1 }),
    );
    expect(rules.length).toBeGreaterThan(50);
    expect(validate({ ...summary, findings: rules })).toBe(true);
    expect(summary["checks"]).toEqual(report.checks.map((c) => ({ check: c.id, status: c.status })));
    expect(summary["notInspected"]).toEqual(report.not_inspected.map((n) => n.id));
  });

  it.each([
    { file_name: "demo.docx" },
    { status_detail: "text" },
    { document: { format: "docx", sha256: "0".repeat(64) } },
    { checks: [{ check: "people", status: "inspected", notes: ["text"] }] },
    { findings: [{ rule: "ooxml.comments", check: "comments", count: 1, value: "text" }] },
    { findings: [{ rule: "ooxml.comments", check: "comments", count: 0 }] },
    { findings: [{ rule: "Ada Lovelace", check: "people", count: 1 }] },
    { version: 2 },
  ])("rejects %j", (change) => {
    expect(validate({ ...read(`${folder}demo.docx.json`), ...change })).toBe(false);
  });

  it("rejects a full report", () => {
    expect(validate(read("examples/reports/demo.docx.json"))).toBe(false);
  });
});

describe("batch schemas", () => {
  const ajv = new Ajv2020({ allErrors: true, strict: true });
  const read = (path: string): Record<string, unknown> =>
    JSON.parse(readFileSync(new URL(path, root), "utf8")) as Record<string, unknown>;
  ajv.addSchema(read("schemas/privacy-summary-v1.schema.json"));

  it.each(["report", "summary"])("the example batch %s matches its schema", (kind) => {
    const validate = ajv.compile(read(`schemas/batch-${kind}-v1.schema.json`));
    const example = read(`examples/reports/batch/batch-${kind}.json`);
    validate(example);
    expect(validate.errors ?? []).toEqual([]);
    const [first] = example["documents"] as object[];
    expect(validate({ ...example, documents: [{ ...first, value: "text" }] })).toBe(false);
  });

  it("has the same summary of a document as the document alone", () => {
    const { documents } = read("examples/reports/batch/batch-summary.json");
    const names = ["demo.docx", "demo.odt", "demo.pdf", "demo.pptx", "demo.xlsx"];
    expect(documents).toEqual(names.map((name) => read(`examples/reports/summary/${name}.json`)));
  });
});
