// @vitest-environment happy-dom

// The whole page with its real script; only the calls to the Rust side are replaced.

import { readFileSync } from "node:fs";
import { beforeEach, describe, expect, it, vi } from "vitest";
import fi from "../crates/core/texts/fi.json";
import type { Handlers, Reports } from "../src/api";
import type { Report } from "../src/types";

const read = (path: string): string => readFileSync(`${process.cwd()}/${path}`, "utf8");
const english = JSON.parse(read("examples/reports/demo.docx.json")) as Report;
/** What the Rust side sends; crates/core tests the translation itself. */
const demo: Reports = {
  en: english,
  fi: {
    ...english,
    checks: english.checks.map((c) => ({ ...c, label: fi.checks[c.id] })),
    findings: english.findings.map((f) => ({ ...f, ...fi.rules[f.id as keyof typeof fi.rules] })),
  },
};

let handlers: Handlers;
const api = {
  currentReport: vi.fn<() => Promise<Reports | null>>(),
  openDocument: vi.fn<() => Promise<Reports | null>>(),
  saveReport: vi.fn<() => Promise<string | null>>(),
  subscribe: vi.fn((h: Handlers) => {
    handlers = h;
    return Promise.resolve(() => undefined);
  }),
};
vi.mock("../src/api", () => api);
vi.mock("../src/styles.css", () => ({}));

async function start(languages: string[], reports: Reports | null): Promise<void> {
  vi.spyOn(navigator, "languages", "get").mockReturnValue(languages);
  api.currentReport.mockResolvedValue(reports);
  const page = new DOMParser().parseFromString(read("index.html"), "text/html");
  page.querySelector("script")?.remove(); // imported below instead
  document.documentElement.replaceChildren(...page.documentElement.childNodes);
  vi.resetModules();
  await import("../src/main");
  await new Promise((resolve) => setTimeout(resolve));
}

function text(selector: string): string {
  return document.querySelector(selector)?.textContent.replace(/\s+/g, " ").trim() ?? "";
}

function choose(language: string): void {
  const list = document.querySelector<HTMLSelectElement>("#language");
  if (list) {
    list.value = language;
    list.dispatchEvent(new Event("change"));
  }
}

describe("the page", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("starts in the language of the system", async () => {
    await start(["fi-FI", "en"], null);
    expect(document.documentElement.lang).toBe("fi");
    expect(text("#open")).toBe("Avaa asiakirja…");
    expect(text("#empty")).toContain("tai valitse Avaa asiakirja… (Ctrl+O).");
    expect(document.querySelector<HTMLSelectElement>("#language")?.value).toBe("fi");

    await start(["de-DE"], null);
    expect(document.documentElement.lang).toBe("en");
    expect(text("#open")).toBe("Open document…");
  });

  it("leaves no text empty", async () => {
    await start(["en"], null);
    const nodes = Array.from(document.querySelectorAll("[data-text]"));
    expect(nodes.length).toBeGreaterThan(5);
    expect(nodes.filter((n) => !n.textContent)).toEqual([]);
  });

  it("changes the language and keeps the open report", async () => {
    await start(["en"], demo);
    expect(text("#status")).toBe("Inspected demo.docx: Complete: every check ran, 21 findings.");
    const before = text("#content");
    document.querySelector("details")?.toggleAttribute("open", true);

    choose("fi");
    expect(document.documentElement.lang).toBe("fi");
    expect(text("#status")).toBe("demo.docx on tarkistettu. Valmis: kaikki tarkistukset tehtiin, 21 havaintoa.");
    expect(text("#report-title")).toBe("demo.docx");
    expect(document.querySelectorAll(".finding").length).toBe(english.findings.length);
    expect(text("#content")).toContain("Ada Lovelace");
    expect(text("#content")).toContain("Henkilöt ja tunnisteet");
    expect(document.querySelector("details")?.open).toBe(true);
    expect(document.querySelector<HTMLButtonElement>("[data-export]")?.disabled).toBe(false);
    for (const finding of english.findings) {
      expect(text("#content")).not.toContain(finding.explanation);
    }

    choose("en");
    expect(text("#content")).toBe(before);
    // The document was not read again.
    expect(api.currentReport).toHaveBeenCalledTimes(1);
    expect(api.openDocument).not.toHaveBeenCalled();
  });

  it("changes the language of a message that is already shown", async () => {
    await start(["en"], null);
    handlers.failed({ en: "Drop one file at a time.", fi: "Pudota yksi tiedosto kerrallaan." });
    expect(text("#status")).toBe("Drop one file at a time.");
    choose("fi");
    expect(text("#status")).toBe("Pudota yksi tiedosto kerrallaan.");
    expect(document.querySelector("#status")?.className).toBe("status error");
  });

  it("shows an error of the system as it is", async () => {
    await start(["fi"], null);
    api.openDocument.mockRejectedValueOnce("not allowed");
    document.querySelector<HTMLButtonElement>("#open")?.click();
    await new Promise((resolve) => setTimeout(resolve));
    expect(text("#status")).toBe("not allowed");
    api.openDocument.mockRejectedValueOnce(null);
    document.querySelector<HTMLButtonElement>("#open")?.click();
    await new Promise((resolve) => setTimeout(resolve));
    expect(text("#status")).toBe("Odottamaton virhe.");
  });

  it("says in Finnish that the JSON report is in English", async () => {
    await start(["fi"], demo);
    expect(text('[data-export="json"]')).toBe("JSON (englanniksi)");
    expect(text('[data-export="html"]')).toBe("HTML");
    choose("en");
    expect(text('[data-export="json"]')).toBe("JSON");
  });

  it("opens the file dialogs and saves the report in the chosen language", async () => {
    await start(["en"], demo);
    api.openDocument.mockResolvedValue(null);
    api.saveReport.mockResolvedValue("demo.html");
    choose("fi");
    document.querySelector<HTMLButtonElement>("#open")?.click();
    document.querySelector<HTMLButtonElement>('[data-export="html"]')?.click();
    await new Promise((resolve) => setTimeout(resolve));
    expect(api.openDocument).toHaveBeenCalledWith("fi");
    expect(api.saveReport).toHaveBeenCalledWith("html", "fi");
  });

  it("saves the privacy summary and says what it does not have", async () => {
    await start(["en"], null);
    const button = document.querySelector<HTMLButtonElement>('[data-export="summary"]');
    const note = document.querySelector<HTMLElement>("#summary-note");
    expect(button?.disabled).toBe(true);
    expect(note?.hidden).toBe(true);

    await start(["en"], demo);
    const enabled = document.querySelector<HTMLButtonElement>('[data-export="summary"]');
    expect(enabled?.disabled).toBe(false);
    expect(enabled?.getAttribute("aria-describedby")).toBe("summary-note");
    expect(document.querySelector<HTMLElement>("#summary-note")?.hidden).toBe(false);
    expect(text("#summary-note")).toContain("no names, values or file name. It does not prove");

    api.saveReport.mockResolvedValue("privacy-summary.json");
    enabled?.click();
    await new Promise((resolve) => setTimeout(resolve));
    expect(api.saveReport).toHaveBeenCalledWith("summary", "en");
    expect(text("#status")).toBe("Privacy summary saved as privacy-summary.json.");

    choose("fi");
    expect(text('[data-export="summary"]')).toBe("Tietosuojayhteenveto");
    expect(text("#summary-note")).toContain("Se ei todista, ettei asiakirjassa ole henkilötietoja.");
    expect(text("#status")).toBe("Tietosuojayhteenveto on tallennettu nimellä privacy-summary.json.");
  });

  it("stores nothing", async () => {
    await start(["en"], demo);
    choose("fi");
    expect(localStorage.length + sessionStorage.length).toBe(0);
    expect(document.cookie).toBe("");
  });
});
