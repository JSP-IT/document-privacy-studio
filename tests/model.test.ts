import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { announcement, checkSummary, findingHeadline, formatBytes, groupFindings, shortHash } from "../src/model";
import { TEXTS } from "../src/texts";
import type { Report } from "../src/types";

const en = TEXTS.en;
const fi = TEXTS.fi;

function example(name: string): Report {
  return JSON.parse(readFileSync(new URL(`../examples/reports/${name}.json`, import.meta.url), "utf8")) as Report;
}

describe("formatBytes", () => {
  it("uses binary units", () => {
    expect(formatBytes(0, en)).toBe("0 bytes");
    expect(formatBytes(1023, en)).toBe("1023 bytes");
    expect(formatBytes(1536, en)).toBe("1.5 KiB");
    expect(formatBytes(5 * 1024 * 1024, en)).toBe("5.0 MiB");
  });

  it("writes numbers and units as Finnish", () => {
    expect(formatBytes(1, fi)).toBe("1 tavu");
    expect(formatBytes(1023, fi)).toBe("1023 tavua");
    expect(formatBytes(1536, fi)).toBe("1,5 kt");
  });
});

describe("checkSummary", () => {
  it("distinguishes nothing found from not inspected", () => {
    expect(checkSummary({ id: "comments", label: "Comments", status: "inspected", findings: 0 }, en)).toBe("Nothing found");
    expect(checkSummary({ id: "comments", label: "Comments", status: "inspected", findings: 1 }, en)).toBe("1 finding");
    expect(checkSummary({ id: "comments", label: "Comments", status: "partial", findings: 2 }, en)).toBe(
      "2 findings (partly inspected)",
    );
    expect(checkSummary({ id: "comments", label: "Comments", status: "not_inspected", findings: 0 }, en)).toBe(
      "Not inspected",
    );
  });

  it("uses the Finnish singular and plural", () => {
    expect(checkSummary({ id: "comments", label: "Comments", status: "inspected", findings: 0 }, fi)).toBe("Ei havaintoja");
    expect(checkSummary({ id: "comments", label: "Comments", status: "inspected", findings: 1 }, fi)).toBe("1 havainto");
    expect(checkSummary({ id: "comments", label: "Comments", status: "partial", findings: 2 }, fi)).toBe(
      "2 havaintoa (osittain tarkistettu)",
    );
  });
});

describe("example reports", () => {
  it("groups findings by check in report order", () => {
    const report = example("demo.docx");
    const groups = groupFindings(report);
    const order = report.checks.map((c) => c.id);
    const indexes = groups.map((g) => order.indexOf(g.check.id));
    expect(indexes).toEqual([...indexes].sort((a, b) => a - b));
    expect(groups.reduce((n, g) => n + g.findings.length, 0)).toBe(report.findings.length);
  });

  it("shows values or counts as headlines", () => {
    const report = example("demo.docx");
    const creator = report.findings.find((f) => f.id === "ooxml.core.creator");
    expect(creator && findingHeadline(creator, en)).toBe("Ada Lovelace");
    const comments = report.findings.find((f) => f.id === "ooxml.comments");
    expect(comments && findingHeadline(comments, en)).toBe("2 instances");
  });

  it("announces the result", () => {
    expect(announcement(example("demo.odt"), en)).toMatch(/^Inspected demo\.odt: Complete: every check ran, \d+ findings\.$/);
    expect(announcement(example("demo.odt"), fi)).toMatch(/^demo\.odt on tarkistettu\. Valmis: .*, \d+ havaintoa\.$/);
  });
});

describe("shortHash", () => {
  it("shortens a SHA-256", () => {
    expect(shortHash("a".repeat(64), en)).toBe(`${"a".repeat(12)}…${"a".repeat(6)}`);
    expect(shortHash(undefined, en)).toBe("not available");
  });
});
