import "./styles.css";
import {
  batchReport,
  cancelBatch,
  currentReport,
  openBatch,
  openBatchDocument,
  openDocument,
  saveBatch,
  saveReport,
  subscribe,
  type BatchView,
  type Message,
  type Reports,
} from "./api";
import { renderBatch } from "./batch";
import { LANGUAGES, firstLanguage, isLanguage, type Language } from "./language";
import { announcement } from "./model";
import { TEXTS, type StaticTexts, type Texts } from "./texts";
import type { BatchFilter, ExportFormat } from "./types";
import { el, renderReport } from "./view";

function byId<T extends HTMLElement>(id: string): T {
  const node = document.getElementById(id);
  if (!node) {
    throw new Error(`missing #${id}`);
  }
  return node as T;
}

const openButton = byId<HTMLButtonElement>("open");
const openButtons = [openButton, byId<HTMLButtonElement>("open-several"), byId<HTMLButtonElement>("open-folder")];
const exportButtons = Array.from(document.querySelectorAll<HTMLButtonElement>("[data-export]"));
const content = byId<HTMLElement>("content");
const empty = byId<HTMLElement>("empty");
const status = byId<HTMLElement>("status");
const summaryNote = byId<HTMLElement>("summary-note");
const progressRow = byId<HTMLElement>("progress");
const progressBar = byId<HTMLProgressElement>("progress-bar");
const progressText = byId<HTMLElement>("progress-text");
const cancelButton = byId<HTMLButtonElement>("cancel");
const languageList = byId<HTMLSelectElement>("language");

type Say = (t: Texts, language: Language) => string;

let busy = false;
// Follows the system at every start; another choice lasts until the app is closed.
let language = firstLanguage(navigator.languages);
/** The open report of one document, or nothing while the list of a batch is shown. */
let shown: Reports | undefined;
/** The last batch, as its filter shows it, and the document that was opened from it. */
let batch: BatchView | undefined;
let openedFromBatch: number | undefined;
let progressLine: Say = () => "";
let statusText: Say = () => "";

function setStatus(text: Say, kind: "info" | "error" = "info"): void {
  statusText = text;
  status.textContent = text(TEXTS[language], language);
  status.className = `status ${kind}`;
}

function setBusy(value: boolean, text: Say = () => ""): void {
  busy = value;
  for (const b of openButtons) {
    b.disabled = value;
  }
  document.body.classList.toggle("busy", value);
  if (value) {
    setStatus(text);
  }
}

/** Shows the open report or the list of the batch. */
function render(): void {
  if (shown) {
    content.replaceChildren(renderReport(shown[language], language));
    if (openedFromBatch !== undefined) {
      const back = el("button", { type: "button", id: "back" }, TEXTS[language].backToList);
      back.addEventListener("click", showList);
      content.prepend(back);
    }
  } else if (batch) {
    content.replaceChildren(
      renderBatch(batch.report, batch.labels, language, {
        filter: (filter) => void applyFilter(filter),
        open: (number) => void openFromBatch(number),
      }),
    );
  } else {
    return;
  }
  empty.hidden = true;
  summaryNote.hidden = false;
  for (const b of exportButtons) {
    b.disabled = false;
  }
}

function show(reports: Reports, number?: number): void {
  shown = reports;
  openedFromBatch = number;
  if (number === undefined) {
    batch = undefined;
  }
  render();
  setStatus((t, chosen) => announcement(reports[chosen], t));
  document.getElementById("report-title")?.focus();
}

function showBatch(view: BatchView | null): void {
  if (!view) {
    setStatus((t) => t.nothingInspected);
    return;
  }
  shown = undefined;
  batch = view;
  render();
  const { complete, partial, selected } = view.report.totals;
  setStatus((t) => t.batchAnnouncement(complete + partial, selected));
  document.getElementById("report-title")?.focus();
}

/** Goes back from a document to the list, to the row of the document. */
function showList(): void {
  const number = openedFromBatch;
  shown = undefined;
  openedFromBatch = undefined;
  render();
  setStatus(() => "");
  content.querySelector<HTMLElement>(`[data-number="${number}"]`)?.focus();
}

async function applyFilter(filter: BatchFilter): Promise<void> {
  try {
    const report = await batchReport(filter);
    if (batch) {
      batch = { ...batch, report };
      render();
      document.getElementById("filter")?.focus();
    }
  } catch (e) {
    showError(e);
  }
}

async function openFromBatch(number: number): Promise<void> {
  if (busy) {
    return;
  }
  const name = batch?.report.documents.find((d) => d.number === number)?.fileName ?? "";
  setBusy(true, (t) => t.inspecting(name));
  try {
    show(await openBatchDocument(number), number);
  } catch (e) {
    showError(e);
  } finally {
    setBusy(false);
  }
}

function setProgress(text: Say, number?: number, total?: number): void {
  progressLine = text;
  progressText.textContent = text(TEXTS[language], language);
  if (number === undefined || total === undefined) {
    progressBar.removeAttribute("value");
  } else {
    progressBar.max = total;
    progressBar.value = number - 1;
  }
}

function startBatch(): void {
  setBusy(true, (t) => t.inspectingSeveral);
  setProgress((t) => t.lookingForDocuments);
  progressRow.hidden = false;
}

function endBatch(): void {
  progressRow.hidden = true;
  cancelButton.disabled = false;
  setBusy(false);
}

async function openSeveral(folder: boolean): Promise<void> {
  if (busy) {
    return;
  }
  setBusy(true, (t) => t.waiting);
  try {
    showBatch(await openBatch(folder, language));
  } catch (e) {
    showError(e);
  } finally {
    endBatch();
  }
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
  const detailsOpen = content.querySelector("details")?.open ?? false;
  render();
  content.querySelector("details")?.toggleAttribute("open", detailsOpen);
  progressText.textContent = progressLine(t, language);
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
    const saved = await (batch && !shown
      ? saveBatch(format, language, batch.report.filter ?? "all")
      : saveReport(format, language));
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
byId("open-several").addEventListener("click", () => void openSeveral(false));
byId("open-folder").addEventListener("click", () => void openSeveral(true));
cancelButton.addEventListener("click", () => {
  cancelButton.disabled = true;
  setProgress((t) => t.cancelling);
  void cancelBatch().catch(showError);
});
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
    // A drop is refused while a batch is running, and that batch goes on.
    if (progressRow.hidden) {
      setBusy(false);
    }
    showError(message);
  },
  dragging: (active) => document.body.classList.toggle("dragging", active),
  batchStarted: startBatch,
  progress: ({ number, total, name }) => {
    if (!cancelButton.disabled) {
      setProgress((t) => t.progress(number, total, name), number, total);
    }
  },
  batchFinished: (view) => {
    endBatch();
    showBatch(view);
  },
  batchFailed: (message) => {
    endBatch();
    showError(message);
  },
});

void currentReport()
  .then((reports) => {
    if (reports) {
      show(reports);
    }
  })
  .catch(showError);
