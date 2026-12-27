// @vitest-environment happy-dom

// The whole page with its real script; only the calls to the Rust side are replaced.

import { readFileSync } from "node:fs";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Handlers } from "../src/api";
import type { Report } from "../src/types";

const read = (path: string): string => readFileSync(`${process.cwd()}/${path}`, "utf8");
const demo = JSON.parse(read("examples/reports/demo.docx.json")) as Report;

let handlers: Handlers;
const api = {
  currentReport: vi.fn<() => Promise<Report | null>>(),
  openDocument: vi.fn<() => Promise<Report | null>>(),
  saveReport: vi.fn<() => Promise<string | null>>(),
  subscribe: vi.fn((h: Handlers) => {
    handlers = h;
    return Promise.resolve(() => undefined);
  }),
};
vi.mock("../src/api", () => api);
vi.mock("../src/styles.css", () => ({}));

async function start(languages: string[], report: Report | null): Promise<void> {
  vi.spyOn(navigator, "languages", "get").mockReturnValue(languages);
  api.currentReport.mockResolvedValue(report);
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
    const english = text("#content");
    document.querySelector("details")?.toggleAttribute("open", true);

    choose("fi");
    expect(document.documentElement.lang).toBe("fi");
    expect(text("#status")).toBe("demo.docx on tarkistettu. Valmis: kaikki tarkistukset tehtiin, 21 havaintoa.");
    expect(text("#report-title")).toBe("demo.docx");
    expect(document.querySelectorAll(".finding").length).toBe(demo.findings.length);
    expect(text("#content")).toContain("Ada Lovelace");
    expect(text("#content")).toContain("Henkilöt ja tunnisteet");
    expect(document.querySelector("details")?.open).toBe(true);
    expect(document.querySelector<HTMLButtonElement>("[data-export]")?.disabled).toBe(false);
    for (const finding of demo.findings) {
      expect(text("#content")).not.toContain(finding.explanation);
    }

    choose("en");
    expect(text("#content")).toBe(english);
    // The document was not read again.
    expect(api.currentReport).toHaveBeenCalledTimes(1);
    expect(api.openDocument).not.toHaveBeenCalled();
  });

  it("changes the language of a message that is already shown", async () => {
    await start(["en"], null);
    handlers.failed("Drop one file at a time.");
    expect(text("#status")).toBe("Drop one file at a time.");
    choose("fi");
    expect(text("#status")).toBe("Pudota yksi tiedosto kerrallaan.");
    expect(document.querySelector("#status")?.className).toBe("status error");
  });

  it("opens the file dialogs in the chosen language", async () => {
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

  it("stores nothing", async () => {
    await start(["en"], demo);
    choose("fi");
    expect(localStorage.length + sessionStorage.length).toBe(0);
    expect(document.cookie).toBe("");
  });
});
