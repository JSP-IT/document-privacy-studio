// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Desktop shell around `document-privacy-core`.
//!
//! The webview only presents reports. It can call the commands below and listen to
//! events; file dialogs are shown from Rust, so the webview never chooses a path
//! to read or write, and it names a document of a batch by its number. Documents
//! are opened read-only by the core; reports are written only to a path the user
//! picked in a save dialog, never over an inspected document. The webview gets
//! every report and message in all languages and shows one of them. It names the
//! language of a file dialog and of a saved report, but never sends back what a
//! report says.

mod language;

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use document_privacy_core::batch::{
    Filter, MAX_DOCUMENTS, SelectError, Selection, inspect_batch, select,
};
use document_privacy_core::batch_report::BatchReport;
use document_privacy_core::{Batch, Language, Limits, Report, inspect_path, render};
use language::{
    DialogTexts, InEveryLanguage, Message, Reports, dialog_texts, failure, message, reports,
};
use serde::Serialize;
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// The last inspection: the report in English and the path it came from (the path stays on
/// the Rust side and is never sent to the webview).
#[derive(Default)]
struct AppState {
    current: Mutex<Option<(PathBuf, Report)>>,
    /// The last batch and where its documents are.
    batch: Mutex<Option<(Selection, Batch)>>,
    running: AtomicBool,
    cancel: AtomicBool,
}

/// A batch for the webview: the report has ids, and the labels their names.
#[derive(Clone, Serialize)]
struct BatchView {
    report: BatchReport,
    labels: InEveryLanguage<document_privacy_core::Labels>,
}

const DOCUMENT_EXTENSIONS: &[&str] = &[
    "docx", "docm", "dotx", "dotm", "xlsx", "xlsm", "xltx", "xltm", "xlam", "pptx", "pptm", "potx",
    "potm", "ppsx", "ppsm", "odt", "ott", "pdf",
];

fn inspect(path: &Path) -> Report {
    inspect_path(path, &Limits::default())
}

fn store(state: &AppState, path: PathBuf, report: &Report) {
    if let Ok(mut current) = state.current.lock() {
        *current = Some((path, report.clone()));
    }
}

#[tauri::command]
async fn open_document(
    app: AppHandle,
    state: State<'_, AppState>,
    language: Language,
) -> Result<Option<Reports>, Message> {
    let texts = dialog_texts(language);
    let picked = app
        .dialog()
        .file()
        .set_title(texts.open_title)
        .add_filter(texts.documents, DOCUMENT_EXTENSIONS)
        .add_filter(texts.all_files, &["*"])
        .blocking_pick_file();
    let Some(picked) = picked else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| {
        failure(
            "The chosen file cannot be opened",
            "Valittua tiedostoa ei voi avata",
            e,
        )
    })?;
    let inspected = path.clone();
    let report = tauri::async_runtime::spawn_blocking(move || inspect(&inspected))
        .await
        .map_err(stopped)?;
    store(&state, path, &report);
    Ok(Some(reports(&report)))
}

fn stopped(error: impl std::fmt::Display) -> Message {
    failure(
        "The inspection stopped unexpectedly",
        "Tarkistus keskeytyi odottamatta",
        error,
    )
}

fn state_unavailable() -> Message {
    message(
        "The app state is unavailable.",
        "Sovelluksen tila ei ole käytettävissä.",
    )
}

fn already_running() -> Message {
    message(
        "Wait until the inspection is ready, or cancel it.",
        "Odota, että tarkistus on valmis, tai keskeytä se.",
    )
}

/// Asks for several files or a folder and inspects the documents. `None` when
/// cancelled before anything was inspected.
#[tauri::command]
async fn open_batch(
    app: AppHandle,
    folder: bool,
    language: Language,
) -> Result<Option<BatchView>, Message> {
    let texts = dialog_texts(language);
    let dialog = app.dialog().file();
    let picked = if folder {
        dialog
            .set_title(texts.open_folder_title)
            .blocking_pick_folder()
            .map(|f| vec![f])
    } else {
        dialog
            .set_title(texts.open_several_title)
            .add_filter(texts.documents, DOCUMENT_EXTENSIONS)
            .add_filter(texts.all_files, &["*"])
            .blocking_pick_files()
    };
    let paths = picked
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.into_path())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| {
            failure(
                "The chosen files cannot be opened",
                "Valittuja tiedostoja ei voi avata",
                e,
            )
        })?;
    if paths.is_empty() {
        return Ok(None);
    }
    let _ = app.emit("batch-started", ());
    tauri::async_runtime::spawn_blocking(move || run_batch(&app, &paths))
        .await
        .map_err(stopped)?
}

/// Inspects the documents on the thread that calls this, and tells the progress.
fn run_batch(app: &AppHandle, paths: &[PathBuf]) -> Result<Option<BatchView>, Message> {
    /// Marks the batch as ended also if it stops because of a fault.
    struct Running<'a>(&'a AtomicBool);
    impl Drop for Running<'_> {
        fn drop(&mut self) {
            self.0.store(false, Ordering::SeqCst);
        }
    }
    let state = app.state::<AppState>();
    if state.running.swap(true, Ordering::SeqCst) {
        return Err(already_running());
    }
    let _running = Running(&state.running);
    state.cancel.store(false, Ordering::SeqCst);
    let keep_going = || !state.cancel.load(Ordering::SeqCst);

    let limits = Limits::default();
    let selection = match select(paths, &limits, keep_going) {
        Ok(s) => s,
        Err(SelectError::Cancelled) => return Ok(None),
        Err(SelectError::TooMany) => {
            return Err(message(
                &format!("There are more than {MAX_DOCUMENTS} documents. Choose a smaller folder."),
                &format!(
                    "Asiakirjoja on yli {MAX_DOCUMENTS}. Valitse kansio, jossa niitä on vähemmän."
                ),
            ));
        }
    };
    if selection.entries.is_empty() {
        return Err(message(
            "There are no documents to inspect.",
            "Tarkistettavia asiakirjoja ei löytynyt.",
        ));
    }
    let batch = inspect_batch(&selection, &limits, |progress| {
        if !keep_going() {
            return ControlFlow::Break(());
        }
        let _ = app.emit("batch-progress", progress);
        ControlFlow::Continue(())
    });
    if batch.documents.is_empty() {
        return Ok(None);
    }
    let view = BatchView {
        report: batch.report(Filter::All),
        labels: InEveryLanguage {
            en: Language::En.labels(),
            fi: Language::Fi.labels(),
        },
    };
    *state.batch.lock().map_err(|_| state_unavailable())? = Some((selection, batch));
    Ok(Some(view))
}

/// Stops the batch before its next document. What has been inspected is shown.
#[tauri::command]
fn cancel_batch(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

fn last_batch(state: &AppState) -> Result<(Selection, Batch), Message> {
    state
        .batch
        .lock()
        .map_err(|_| state_unavailable())?
        .clone()
        .ok_or_else(|| {
            message(
                "Inspect some documents first.",
                "Tarkista ensin asiakirjoja.",
            )
        })
}

/// The last batch with the documents that the filter shows.
#[tauri::command]
fn batch_report(state: State<'_, AppState>, filter: &str) -> Result<BatchReport, Message> {
    let (_, batch) = last_batch(&state)?;
    Ok(batch.report(filter_of(filter)?))
}

fn filter_of(id: &str) -> Result<Filter, Message> {
    id.parse()
        .map_err(|()| message("Unknown filter.", "Tuntematon rajaus."))
}

/// The whole report of one document of the last batch. It is inspected again,
/// because a batch does not keep what it found.
#[tauri::command]
async fn open_batch_document(
    state: State<'_, AppState>,
    number: usize,
) -> Result<Reports, Message> {
    let (selection, _) = last_batch(&state)?;
    let path = number
        .checked_sub(1)
        .and_then(|i| selection.entries.get(i))
        .map(|e| e.path.clone())
        .ok_or_else(|| {
            message(
                "The document is not in the list.",
                "Asiakirja ei ole luettelossa.",
            )
        })?;
    let inspected = path.clone();
    let report = tauri::async_runtime::spawn_blocking(move || inspect(&inspected))
        .await
        .map_err(stopped)?;
    store(&state, path, &report);
    Ok(reports(&report))
}

/// Saves the report of the last batch, with the documents that the filter shows,
/// or its summary.
#[tauri::command]
async fn save_batch(
    app: AppHandle,
    state: State<'_, AppState>,
    format: String,
    language: Language,
    filter: String,
) -> Result<Option<String>, Message> {
    let (selection, batch) = last_batch(&state)?;
    let filter = filter_of(&filter)?;
    let texts = dialog_texts(language);
    let kind = kind_of(&format, texts)?;
    let text = match format.as_str() {
        "summary" => batch.to_summary(),
        "json" => batch.to_json(filter),
        "html" => batch.to_html(filter, language),
        _ => batch.to_markdown(filter, language),
    };
    let file_name = if format == "summary" {
        "privacy-batch-summary.json".to_owned()
    } else {
        format!("privacy-batch-report.{}", kind.extension)
    };
    let inspected: Vec<PathBuf> = selection.entries.into_iter().map(|e| e.path).collect();
    save(&app, &kind, &file_name, &text, &inspected)
}

#[tauri::command]
fn current_report(state: State<'_, AppState>) -> Option<Reports> {
    state
        .current
        .lock()
        .ok()
        .and_then(|c| c.as_ref().map(|(_, r)| reports(r)))
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// A kind of file that can be saved.
struct Kind {
    extension: &'static str,
    label: &'static str,
    title: &'static str,
}

fn kind_of(format: &str, texts: &DialogTexts) -> Result<Kind, Message> {
    let (extension, label, title) = match format {
        "summary" => ("json", texts.privacy_summary, texts.save_summary_title),
        "json" => ("json", texts.json_report, texts.save_title),
        "html" => ("html", texts.html_report, texts.save_title),
        "markdown" => ("md", texts.markdown_report, texts.save_title),
        _ => {
            return Err(message(
                "Unknown report format.",
                "Tuntematon raporttimuoto.",
            ));
        }
    };
    Ok(Kind {
        extension,
        label,
        title,
    })
}

#[tauri::command]
async fn save_report(
    app: AppHandle,
    state: State<'_, AppState>,
    format: String,
    language: Language,
) -> Result<Option<String>, Message> {
    let (doc_path, report) = state
        .current
        .lock()
        .map_err(|_| state_unavailable())?
        .clone()
        .ok_or_else(|| message("Inspect a document first.", "Tarkista ensin asiakirja."))?;
    let kind = kind_of(&format, dialog_texts(language))?;
    let text = match format.as_str() {
        "summary" => render::to_summary(&report),
        "json" => render::to_json(&report),
        "html" => render::to_html(&report, language),
        _ => render::to_markdown(&report, language),
    };
    // A summary does not say which document it is about, and neither does its name.
    let file_name = if format == "summary" {
        "privacy-summary.json".to_owned()
    } else {
        let stem = doc_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "document".into());
        format!("{stem}.privacy-report.{}", kind.extension)
    };
    save(&app, &kind, &file_name, &text, &[doc_path])
}

/// Asks for a place and writes the text there, but never over an inspected
/// document. Returns the name of the file, or `None` when cancelled.
fn save(
    app: &AppHandle,
    kind: &Kind,
    file_name: &str,
    text: &str,
    inspected: &[PathBuf],
) -> Result<Option<String>, Message> {
    let mut dialog = app
        .dialog()
        .file()
        .set_title(kind.title)
        .set_file_name(file_name)
        .add_filter(kind.label, &[kind.extension]);
    if let Some(dir) = inspected.first().and_then(|p| p.parent()) {
        dialog = dialog.set_directory(dir);
    }
    let Some(target) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let target = target.into_path().map_err(|e| {
        failure(
            "The chosen location cannot be used",
            "Valittua paikkaa ei voi käyttää",
            e,
        )
    })?;
    if inspected.iter().any(|path| same_file(&target, path)) {
        return Err(message(
            "The report was not saved: that would overwrite the inspected document.",
            "Raporttia ei tallennettu, koska se olisi korvannut tarkistetun asiakirjan.",
        ));
    }
    let has_document_extension = target
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| DOCUMENT_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()));
    if has_document_extension {
        return Err(message(
            "The report was not saved: choose a file name ending in .json, .html or .md.",
            "Raporttia ei tallennettu. Valitse tiedostonimi, jonka loppu on .json, .html tai .md.",
        ));
    }
    std::fs::write(&target, text).map_err(|e| {
        failure(
            "The report could not be saved",
            "Raporttia ei voitu tallentaa",
            e,
        )
    })?;
    Ok(Some(
        target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    ))
}

/// Inspects what was dropped on a worker thread and reports through events: one
/// file alone, several files or a folder as a batch.
fn inspect_dropped(app: &AppHandle, paths: &[PathBuf]) {
    if app.state::<AppState>().running.load(Ordering::SeqCst) {
        let _ = app.emit("inspection-failed", already_running());
        return;
    }
    let path = match paths {
        [path] if path.is_file() => path,
        _ => {
            let (app, paths) = (app.clone(), paths.to_vec());
            let _ = app.emit("batch-started", ());
            tauri::async_runtime::spawn_blocking(move || match run_batch(&app, &paths) {
                Ok(view) => app.emit("batch-finished", view),
                Err(e) => app.emit("batch-failed", e),
            });
            return;
        }
    };
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let _ = app.emit("inspection-started", name);
    let app = app.clone();
    let path = path.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let report = inspect(&path);
        store(&app.state::<AppState>(), path, &report);
        let _ = app.emit("inspection-finished", reports(&report));
    });
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .setup(|app| {
            // A document given on the command line ("Open with") is inspected at start.
            if let Some(arg) = std::env::args_os().nth(1) {
                let path = PathBuf::from(arg);
                if path.is_file() {
                    let report = inspect(&path);
                    store(&app.state::<AppState>(), path, &report);
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(drag) = event {
                let app = window.app_handle();
                match drag {
                    DragDropEvent::Enter { .. } => {
                        let _ = app.emit("drag-state", true);
                    }
                    DragDropEvent::Leave => {
                        let _ = app.emit("drag-state", false);
                    }
                    DragDropEvent::Drop { paths, .. } => {
                        let _ = app.emit("drag-state", false);
                        inspect_dropped(app, paths);
                    }
                    _ => {}
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            open_document,
            current_report,
            save_report,
            open_batch,
            cancel_batch,
            batch_report,
            open_batch_document,
            save_batch
        ])
        .run(tauri::generate_context!())
        .expect("error while running Document Privacy Studio");
}
