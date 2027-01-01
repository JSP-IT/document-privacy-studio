// The only bridge to the Rust side: the app's commands and events.
// The webview gets no file system, shell, HTTP or dialog permissions; file
// dialogs are shown by the Rust side.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { InEveryLanguage, Language } from "./language";
import type { BatchFilter, BatchReport, ExportFormat, Labels, Report } from "./types";

/** A report in every language, so that changing the language needs no new inspection. */
export type Reports = InEveryLanguage<Report>;
export type Message = InEveryLanguage<string>;

/** The report of a batch has ids, so the language changes with the labels alone. */
export interface BatchView {
  report: BatchReport;
  labels: InEveryLanguage<Labels>;
}

export interface Progress {
  number: number;
  total: number;
  name: string;
}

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

/** Shows a dialog for several files or a folder and inspects the documents. `null` when cancelled. */
export function openBatch(folder: boolean, language: Language): Promise<BatchView | null> {
  return invoke<BatchView | null>("open_batch", { folder, language });
}

/** Stops the batch before its next document. */
export function cancelBatch(): Promise<void> {
  return invoke("cancel_batch");
}

/** The last batch with the documents that the filter shows. */
export function batchReport(filter: BatchFilter): Promise<BatchReport> {
  return invoke<BatchReport>("batch_report", { filter });
}

/** Inspects one document of the last batch again, for its whole report. */
export function openBatchDocument(number: number): Promise<Reports> {
  return invoke<Reports>("open_batch_document", { number });
}

/** Like `saveReport`, for the last batch. The summary is always about every document. */
export function saveBatch(format: ExportFormat, language: Language, filter: BatchFilter): Promise<string | null> {
  return invoke<string | null>("save_batch", { format, language, filter });
}

export interface Handlers {
  started: (fileName: string) => void;
  finished: (reports: Reports) => void;
  failed: (message: Message) => void;
  dragging: (active: boolean) => void;
  batchStarted: () => void;
  progress: (progress: Progress) => void;
  batchFinished: (view: BatchView | null) => void;
  batchFailed: (message: Message) => void;
}

/**
 * Subscribes to inspections started by dropping files on the window, and to the start and
 * progress of every batch.
 */
export async function subscribe(handlers: Handlers): Promise<UnlistenFn> {
  const unlisten = await Promise.all([
    listen<string>("inspection-started", (e) => handlers.started(e.payload)),
    listen<Reports>("inspection-finished", (e) => handlers.finished(e.payload)),
    listen<Message>("inspection-failed", (e) => handlers.failed(e.payload)),
    listen<boolean>("drag-state", (e) => handlers.dragging(e.payload)),
    listen("batch-started", () => handlers.batchStarted()),
    listen<Progress>("batch-progress", (e) => handlers.progress(e.payload)),
    listen<BatchView | null>("batch-finished", (e) => handlers.batchFinished(e.payload)),
    listen<Message>("batch-failed", (e) => handlers.batchFailed(e.payload)),
  ]);
  return () => unlisten.forEach((u) => u());
}
