import { readFileSync, readdirSync } from "node:fs";
import { describe, expect, it } from "vitest";
import finnish from "../crates/core/texts/fi.json";
import { firstLanguage } from "../src/language";
import { TEXTS } from "../src/texts";
import type { Report } from "../src/types";

const root = new URL("../", import.meta.url);

function source(path: string): string {
  return readFileSync(new URL(path, root), "utf8");
}

function example(name: string): Report {
  return JSON.parse(source(`examples/reports/${name}.json`)) as Report;
}

const examples = readdirSync(new URL("examples/reports/", root))
  .filter((f) => f.endsWith(".json"))
  .map((f) => example(f.replace(/\.json$/, "")));

describe("the first language", () => {
  it.each([
    [["fi-FI", "en-US"], "fi"],
    [["fi"], "fi"],
    [["FI_fi"], "fi"],
    [["en-GB", "fi-FI"], "en"],
    // The first one the app has, not the first one of the system.
    [["sv-FI", "fi-FI", "en"], "fi"],
    [["sv-SE"], "en"],
    [["fil-PH"], "en"],
    [["constructor"], "en"],
    [[], "en"],
  ])("follows the system: %j", (preferred, language) => {
    expect(firstLanguage(preferred)).toBe(language);
  });
});

describe("the texts of the user interface", () => {
  // Texts made of numbers or names are called with an example.
  function strings(value: unknown, path = ""): [string, string][] {
    if (typeof value === "string") {
      return [[path, value]];
    }
    if (typeof value === "function") {
      return [[path, String((value as (...args: unknown[]) => unknown)(2, "x", 2))]];
    }
    return Object.entries(value as object).flatMap(([key, v]) => strings(v, `${path}.${key}`));
  }

  it("exist in both languages", () => {
    const english = strings(TEXTS.en);
    const finnish = new Map(strings(TEXTS.fi));
    expect([...finnish.keys()]).toEqual(english.map(([path]) => path));
    for (const [path, text] of english) {
      expect(finnish.get(path)?.trim(), path).toBeTruthy();
      if (path !== ".dropAfter") {
        expect(finnish.get(path), path).not.toBe(text);
      }
    }
  });
});

// What is done with these texts is tested in crates/core.
describe("the texts of the Finnish report", () => {
  it("have the title and the explanation of every rule", () => {
    const rules = source("crates/core/src/rules.rs").matchAll(
      /^ {4}\w+ = \("([^"]+)", \w+, "([^"]+)",\s*"([^"]+)"\);/gm,
    );
    const ids = Array.from(rules, (m) => m[1]);
    expect(ids.length).toBeGreaterThan(50);
    expect(Object.keys(finnish.rules).sort()).toEqual(ids.sort());
    for (const [id, { title, explanation }] of Object.entries(finnish.rules)) {
      expect(title && explanation, id).toBeTruthy();
      // As in rules.rs: neutral, without a rating or an instruction.
      expect(explanation.toLowerCase(), id).not.toMatch(/kriitti|vakav|riski|sinun pitäisi|täytyy|poista se/);
    }
  });

  it("have every check, every uninspected thing and every format", () => {
    // The report of a PDF has the most of them.
    const uninspected = examples.map((report) => report.not_inspected.map((n) => n.id));
    expect(uninspected).toContainEqual(Object.keys(finnish.not_inspected));
    for (const report of examples) {
      expect(Object.keys(finnish.checks)).toEqual(report.checks.map((c) => c.id));
      expect(Object.keys(finnish.formats)).toContain(report.document.format_label);
    }
  });

  // Reads the string literals of the Rust sources, so that a new text cannot be forgotten.
  it("have every other text of the core", () => {
    const normal = (text: string): string => text.replace(/\{[^}]*\}/g, "{}");
    const known = new Set([finnish.formats, finnish.items, finnish.messages].flatMap((table) => Object.keys(table)).map(normal));
    const files = ["archive", "inspect", "odf", "ooxml", "pdf", "pdf_file", "xml"].map((name) => `crates/core/src/${name}.rs`);
    // Put together from numbers and names, and translated by the code; or never shown.
    const handled = new Set(
      ["{n} {}", "{app} {v}", "{bytes} bytes", "{:.1} KiB", "{:.1} MiB", "just pushed"].map(normal),
    );
    // Names that the PDF format has.
    for (const name of ["Catalog", "Form", "Launch", "Metadata", "Page", "Sig", "Widget"]) {
      handled.add(name);
    }
    const missing: string[] = [];
    const used = new Set<string>();
    for (const file of files) {
      const code = (source(file).split("#[cfg(test)]")[0] ?? "").replace(/^\s*\/\/.*$/gm, "");
      for (const [, literal = ""] of code.matchAll(/"((?:[^"\\]|\\.)*)"/g)) {
        const text = normal(literal);
        used.add(text);
        const isLabel = new RegExp(`(item\\(|Some\\(|=> |value: |entry\\()"${literal.replace(/[^\w ]/g, "\\$&")}"`).test(code);
        const isProse = /[a-zA-Z},)] [a-zA-Z{(]/.test(text) || (isLabel && /^[A-Z][a-z]+$/.test(text));
        if (isProse && !known.has(text) && !handled.has(text)) {
          missing.push(`${file}: ${literal}`);
        }
      }
    }
    expect(missing).toEqual([]);
    // Nothing is left over from texts that no longer exist. These are put together in the code.
    const composed = /^(1|\{\}) (comment|change|revision)s?$|^Author: \(no name\)$|^(user id|provider) \{\}, /;
    expect([...known].filter((text) => !used.has(text) && !composed.test(text))).toEqual([]);
  });

  it("keep the placeholders", () => {
    const names = (text: string): string[] => Array.from(text.matchAll(/\{\w+\}/g), (m) => m[0]).sort();
    for (const [english, text] of Object.entries({ ...finnish.items, ...finnish.messages })) {
      expect(names(text), english).toEqual(names(english));
    }
  });
});
