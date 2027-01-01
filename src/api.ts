// The only bridge to the Rust side: three app commands and four events.
// The webview gets no file system, shell, HTTP or dialog permissions; file
// dialogs are shown by the Rust side.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { InEveryLanguage, Language } from "./language";
import type { ExportFormat, Report } from "./types";

/** A report in every language, so that changing the language needs no new inspection. */
export type Reports = InEveryLanguage<Report>;
export type Message = InEveryLanguage<string>;

/** Shows the open dialog in the language and inspects the chosen file. `null` when cancelled. */
export function openDocument(language: Language): Promise<Reports | null> {
  return invoke<Reports | null>("open_document", { language });
}

/** The report of the last inspection (for example a file given on the command line). */
export function currentReport(): Promise<Reports | null> {
  return invoke<Reports | null>("current_report");
}

/**
 * Shows the save dialog and writes the report of the last inspection, both in the language. JSON is always in English,
 * and the privacy summary has no texts.
 * Resolves to the saved file name, or `null` when cancelled.
 */
export function saveReport(format: ExportFormat, language: Language): Promise<string | null> {
  return invoke<string | null>("save_report", { format, language });
}

export interface Handlers {
  started: (fileName: string) => void;
  finished: (reports: Reports) => void;
  failed: (message: Message) => void;
  dragging: (active: boolean) => void;
}

/** Subscribes to inspections started by dropping a file on the window. */
export async function subscribe(handlers: Handlers): Promise<UnlistenFn> {
  const unlisten = await Promise.all([
    listen<string>("inspection-started", (e) => handlers.started(e.payload)),
    listen<Reports>("inspection-finished", (e) => handlers.finished(e.payload)),
    listen<Message>("inspection-failed", (e) => handlers.failed(e.payload)),
    listen<boolean>("drag-state", (e) => handlers.dragging(e.payload)),
  ]);
  return () => unlisten.forEach((u) => u());
}
