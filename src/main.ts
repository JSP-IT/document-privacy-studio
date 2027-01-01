import "./styles.css";
import { currentReport, openDocument, saveReport, subscribe, type Message, type Reports } from "./api";
import { LANGUAGES, firstLanguage, isLanguage, type Language } from "./language";
import { announcement } from "./model";
import { TEXTS, type StaticTexts, type Texts } from "./texts";
import type { ExportFormat } from "./types";
import { el, renderReport } from "./view";

function byId<T extends HTMLElement>(id: string): T {
  const node = document.getElementById(id);
  if (!node) {
    throw new Error(`missing #${id}`);
  }
  return node as T;
}

const openButton = byId<HTMLButtonElement>("open");
const exportButtons = Array.from(document.querySelectorAll<HTMLButtonElement>("[data-export]"));
const content = byId<HTMLElement>("content");
const empty = byId<HTMLElement>("empty");
const status = byId<HTMLElement>("status");
const summaryNote = byId<HTMLElement>("summary-note");
const languageList = byId<HTMLSelectElement>("language");

type Say = (t: Texts, language: Language) => string;

let busy = false;
// Follows the system at every start; another choice lasts until the app is closed.
let language = firstLanguage(navigator.languages);
let shown: Reports | undefined;
let statusText: Say = () => "";

function setStatus(text: Say, kind: "info" | "error" = "info"): void {
  statusText = text;
  status.textContent = text(TEXTS[language], language);
  status.className = `status ${kind}`;
}

function setBusy(value: boolean, text: Say = () => ""): void {
  busy = value;
  openButton.disabled = value;
  document.body.classList.toggle("busy", value);
  if (value) {
    setStatus(text);
  }
}

function show(reports: Reports): void {
  shown = reports;
  empty.hidden = true;
  summaryNote.hidden = false;
  content.replaceChildren(renderReport(reports[language], language));
  for (const b of exportButtons) {
    b.disabled = false;
  }
  setStatus((t, chosen) => announcement(reports[chosen], t));
  document.getElementById("report-title")?.focus();
}

/** Shows every text in the chosen language. The open report and the place in it stay. */
function applyLanguage(): void {
  const t = TEXTS[language];
  document.documentElement.lang = language;
  languageList.value = language;
  languageList.setAttribute("aria-label", t.language);
  languageList.title = t.language;
  for (const node of document.querySelectorAll<HTMLElement>("[data-text]")) {
    node.textContent = t[node.dataset["text"] as keyof StaticTexts];
  }
  if (shown) {
    const detailsOpen = content.querySelector("details")?.open ?? false;
    content.replaceChildren(renderReport(shown[language], language));
    content.querySelector("details")?.toggleAttribute("open", detailsOpen);
  }
  status.textContent = statusText(t, language);
}

/** The messages of the Rust side are in every language, unlike those of the webview and Tauri. */
function isMessage(e: unknown): e is Message {
  return typeof e === "object" && e !== null && Object.keys(LANGUAGES).every((l) => Object.hasOwn(e, l));
}

function showError(e: unknown): void {
  const text = typeof e === "string" ? e : e instanceof Error ? e.message : undefined;
  setStatus((t, chosen) => (isMessage(e) ? e[chosen] : (text ?? t.unexpectedError)), "error");
}

async function open(): Promise<void> {
  if (busy) {
    return;
  }
  setBusy(true, (t) => t.waiting);
  try {
    const reports = await openDocument(language);
    if (reports) {
      show(reports);
    } else {
      setStatus(() => "");
    }
  } catch (e) {
    showError(e);
  } finally {
    setBusy(false);
  }
}

async function exportAs(format: ExportFormat): Promise<void> {
  try {
    const saved = await saveReport(format, language);
    if (saved) {
      setStatus((t) => (format === "summary" ? t.savedSummary(saved) : t.saved(saved)));
    }
  } catch (e) {
    showError(e);
  }
}

for (const [value, name] of Object.entries(LANGUAGES)) {
  languageList.append(el("option", { value }, name));
}
applyLanguage();
languageList.addEventListener("change", () => {
  if (isLanguage(languageList.value)) {
    language = languageList.value;
    applyLanguage();
  }
});
openButton.addEventListener("click", () => void open());
for (const button of exportButtons) {
  const format = button.dataset["export"] as ExportFormat;
  button.addEventListener("click", () => void exportAs(format));
}
document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") {
    e.preventDefault();
    void open();
  }
});

void subscribe({
  started: (name) => setBusy(true, (t) => t.inspecting(name)),
  finished: (reports) => {
    setBusy(false);
    show(reports);
  },
  failed: (message) => {
    setBusy(false);
    showError(message);
  },
  dragging: (active) => document.body.classList.toggle("dragging", active),
});

void currentReport()
  .then((reports) => {
    if (reports) {
      show(reports);
    }
  })
  .catch(showError);
