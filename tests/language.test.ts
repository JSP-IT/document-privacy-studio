import { readFileSync, readdirSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  CHECKS,
  FORMATS,
  ITEMS,
  MESSAGES,
  NOT_INSPECTED,
  RULES,
  finnishMessage,
  finnishReport,
} from "../src/finnish-report";
import { firstLanguage } from "../src/language";
import { TEXTS } from "../src/texts";
import type { Finding, Item, Report } from "../src/types";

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

/** A report with one finding. */
function reportWith(id: string, items: Item[], value?: string): Report {
  const report = example("demo.docx");
  const finding: Finding = { id, check: "people", title: "T", explanation: "E", items, locations: ["a.xml"] };
  return { ...report, findings: [value === undefined ? finding : { ...finding, value }] };
}

function finnishItem(id: string, label: string, value: string): Item | undefined {
  return finnishReport(reportWith(id, [{ label, value }])).findings[0]?.items?.[0];
}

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

describe("the Finnish report", () => {
  it("has the title and the explanation of every rule", () => {
    const rules = source("crates/core/src/rules.rs").matchAll(
      /^ {4}\w+ = \("([^"]+)", \w+, "([^"]+)",\s*"([^"]+)"\);/gm,
    );
    const ids = Array.from(rules, (m) => m[1]);
    expect(ids.length).toBeGreaterThan(50);
    expect(Object.keys(RULES).sort()).toEqual(ids.sort());
    for (const [id, [title, explanation]] of Object.entries(RULES)) {
      expect(title && explanation, id).toBeTruthy();
      // As in rules.rs: neutral, without a rating or an instruction.
      expect(explanation.toLowerCase(), id).not.toMatch(/kriitti|vakav|riski|sinun pitäisi|täytyy|poista se/);
    }
  });

  it("has every check, every uninspected thing and every format", () => {
    for (const report of examples) {
      expect(Object.keys(CHECKS)).toEqual(report.checks.map((c) => c.id));
      expect(Object.keys(NOT_INSPECTED)).toEqual(report.not_inspected.map((n) => n.id));
      expect(Object.keys(FORMATS)).toContain(report.document.format_label);
    }
  });

  // Reads the string literals of the Rust sources, so that a new text cannot be forgotten.
  it("has every other text of the core and of the desktop shell", () => {
    const normal = (text: string): string => text.replace(/\{[^}]*\}/g, "{}");
    const known = new Set([FORMATS, ITEMS, MESSAGES].flatMap((table) => Object.keys(table)).map(normal));
    const files = ["archive", "inspect", "odf", "ooxml", "xml"].map((name) => `crates/core/src/${name}.rs`);
    // Put together from numbers and names, and translated by the code; or never shown.
    const handled = new Set(
      ["{n} {}", "{app} {v}", "user id {}", "provider {}", "{bytes} bytes", "{:.1} KiB", "{:.1} MiB"]
        .concat("just pushed", "error while running Document Privacy Studio")
        .map(normal),
    );
    const missing: string[] = [];
    const used = new Set<string>();
    for (const file of [...files, "src-tauri/src/main.rs"]) {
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
    // Nothing is left over from texts that no longer exist. Counts such as "2 comments" are put together in the code.
    const counts = /^(1|\{\}) (comment|change|revision)s?$|^Author: \(no name\)$/;
    expect([...known].filter((text) => !used.has(text) && !counts.test(text))).toEqual([]);
  });

  it("keeps the placeholders", () => {
    const names = (text: string): string[] => Array.from(text.matchAll(/\{\w+\}/g), (m) => m[0]).sort();
    for (const [english, finnish] of Object.entries({ ...ITEMS, ...MESSAGES })) {
      expect(names(finnish), english).toEqual(names(english));
    }
  });

  it("leaves the original, the ids and the values of the document as they are", () => {
    for (const report of examples) {
      const before = JSON.stringify(report);
      const finnish = finnishReport(report);
      expect(JSON.stringify(report)).toBe(before);
      expect(finnish.findings.map((f) => [f.id, f.count, f.locations])).toEqual(
        report.findings.map((f) => [f.id, f.count, f.locations]),
      );
      expect(finnish.findings.find((f) => f.id.endsWith("creator"))?.value).toBe(
        report.findings.find((f) => f.id.endsWith("creator"))?.value,
      );
      for (const [i, finding] of finnish.findings.entries()) {
        expect(finding.title, finding.id).not.toBe(report.findings[i]?.title);
      }
    }
  });

  it("translates details by rule, and never what comes from the document", () => {
    expect(finnishItem("ooxml.core.dates", "Created", "2026-01-02")).toEqual({ label: "Luotu", value: "2026-01-02" });
    expect(finnishItem("ooxml.core.descriptive", "Title", "Comments")).toEqual({ label: "Otsikko", value: "Comments" });
    expect(finnishItem("ooxml.custom.properties", "Title", "hidden")).toEqual({ label: "Title", value: "hidden" });
    expect(finnishItem("ooxml.comments", "hidden", "1 comment")).toEqual({ label: "hidden", value: "1 kommentti" });
    expect(finnishItem("ooxml.comments", "(no name)", "3 comments")).toEqual({
      label: "(ei nimeä)",
      value: "3 kommenttia",
    });
    expect(finnishItem("ooxml.docx.tracked_changes", "Author: hidden", "2 changes")).toEqual({
      label: "Tekijä: hidden",
      value: "2 muutosta",
    });
    expect(finnishItem("odf.tracked_changes", "Author: (no name)", "1 change")?.label).toBe("Tekijä: (ei nimeä)");
    expect(finnishItem("ooxml.rels.external_resources", "External relationship (x)", "hidden")).toEqual({
      label: "Muu ulkoinen viittaus (x)",
      value: "hidden",
    });
    expect(finnishItem("ooxml.people.list", "Ada", "user id ada@example.com, provider AD")?.value).toBe(
      "käyttäjätunnus ada@example.com, palvelu AD",
    );
    expect(finnishItem("ooxml.people.list", "Ada", "provider None")?.value).toBe("palvelu None");
    expect(finnishItem("ooxml.embedded.objects", "a.bin", "1.5 KiB")?.value).toBe("1,5 kt");
    expect(finnishItem("ooxml.embedded.objects", "a.bin", "12 bytes")?.value).toBe("12 tavua");
    expect(finnishItem("odf.macros.event_listeners", "hidden", "x")?.label).toBe("hidden");
    expect(finnishReport(reportWith("ooxml.app.total_editing_time", [], "42 minutes")).findings[0]?.value).toBe(
      "42 minuuttia",
    );
    expect(finnishReport(reportWith("ooxml.app.template", [], "hidden")).findings[0]?.value).toBe("hidden");
  });

  it("translates messages and what is inside them", () => {
    expect(
      finnishMessage("Inspection stopped: the ZIP archive lists 9000 entries, more than the limit of 4096."),
    ).toBe("Tarkistus keskeytyi: ZIP-paketissa on 9000 tiedostoa, ja suurin sallittu määrä on 4096.");
    // What the system says stays as it is.
    expect(finnishMessage("The file could not be opened: Permission denied (os error 13)")).toBe(
      "Tiedostoa ei voitu avata: Permission denied (os error 13)",
    );
    expect(finnishMessage("Something new.")).toBe("Something new.");
  });

  it("translates the notes of a check", () => {
    const report = example("demo.docx");
    const [first] = report.checks;
    const notes = [
      "word/a: b.xml: the XML is not well-formed: unexpected end tag",
      "settings.xml: Not inspected: the part is encrypted (the document is password-protected).",
      "Only the first 200 of 300 parts of one kind were read.",
      "something else: entirely",
    ];
    const checks = first ? [{ ...first, notes }] : [];
    expect(finnishReport({ ...report, checks }).checks[0]?.notes).toEqual([
      "word/a: b.xml: XML-osa on virheellinen: odottamaton lopputunniste",
      "settings.xml: Ei tarkistettu: osa on salattu (asiakirja on suojattu salasanalla).",
      "Samanlaisista osista luettiin vain ensimmäiset 200. Niitä on kaikkiaan 300.",
      "something else: entirely",
    ]);
  });
});
