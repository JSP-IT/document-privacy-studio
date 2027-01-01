// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Desktop shell around `document-privacy-core`.
//!
//! The webview only presents reports. It can call three commands and listen to
//! events; file dialogs are shown from Rust, so the webview never chooses a path
//! to read or write. Documents are opened read-only by the core; reports are
//! written only to a path the user picked in a save dialog, never over the
//! inspected document. The webview gets every report and message in all
//! languages and shows one of them. It names the language of a file dialog and of
//! a saved report, but never sends back what a report says.

mod language;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use document_privacy_core::{Language, Limits, Report, inspect_path, render};
use language::{Message, Reports, dialog_texts, failure, message, reports};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// The last inspection: the report in English and the path it came from (the path stays on
/// the Rust side and is never sent to the webview).
#[derive(Default)]
struct AppState {
    current: Mutex<Option<(PathBuf, Report)>>,
}

const DOCUMENT_EXTENSIONS: &[&str] = &[
    "docx", "docm", "dotx", "dotm", "xlsx", "xlsm", "xltx", "xltm", "xlam", "pptx", "pptm", "potx",
    "potm", "ppsx", "ppsm", "odt", "ott",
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
        .map_err(|e| {
            failure(
                "The inspection stopped unexpectedly",
                "Tarkistus keskeytyi odottamatta",
                e,
            )
        })?;
    store(&state, path, &report);
    Ok(Some(reports(&report)))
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
        .map_err(|_| {
            message(
                "The app state is unavailable.",
                "Sovelluksen tila ei ole käytettävissä.",
            )
        })?
        .clone()
        .ok_or_else(|| message("Inspect a document first.", "Tarkista ensin asiakirja."))?;
    let texts = dialog_texts(language);
    let summary = format == "summary";
    let (ext, label, text) = match format.as_str() {
        "summary" => ("json", texts.privacy_summary, render::to_summary(&report)),
        "json" => ("json", texts.json_report, render::to_json(&report)),
        "html" => (
            "html",
            texts.html_report,
            render::to_html(&report, language),
        ),
        "markdown" => (
            "md",
            texts.markdown_report,
            render::to_markdown(&report, language),
        ),
        _ => {
            return Err(message(
                "Unknown report format.",
                "Tuntematon raporttimuoto.",
            ));
        }
    };
    // A summary does not say which document it is about, and neither does its name.
    let (title, file_name) = if summary {
        (texts.save_summary_title, "privacy-summary.json".to_owned())
    } else {
        let stem = doc_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "document".into());
        (texts.save_title, format!("{stem}.privacy-report.{ext}"))
    };
    let mut dialog = app
        .dialog()
        .file()
        .set_title(title)
        .set_file_name(file_name)
        .add_filter(label, &[ext]);
    if let Some(dir) = doc_path.parent() {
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
    if same_file(&target, &doc_path) {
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

/// Inspects a dropped file on a worker thread and reports through events.
fn inspect_dropped(app: &AppHandle, paths: &[PathBuf]) {
    let [path] = paths else {
        let _ = app.emit(
            "inspection-failed",
            message(
                "Drop one file at a time.",
                "Pudota yksi tiedosto kerrallaan.",
            ),
        );
        return;
    };
    if !path.is_file() {
        let _ = app.emit(
            "inspection-failed",
            message(
                "Only files can be inspected, not folders.",
                "Vain tiedostoja voi tarkistaa, ei kansioita.",
            ),
        );
        return;
    }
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
            save_report
        ])
        .run(tauri::generate_context!())
        .expect("error while running Document Privacy Studio");
}
