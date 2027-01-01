//! What the desktop shell says in both languages: the file dialogs, which are
//! shown from Rust, and the messages for the webview. The texts of the page are
//! in `src/texts.ts`, those of a report in the core.

use std::fmt::Display;

use document_privacy_core::{Language, Report};
use serde::Serialize;

/// Something in every language, as `src/language.ts` names them. The webview
/// shows the chosen one, and changing the language needs no new call.
#[derive(Debug, Clone, Serialize)]
pub struct InEveryLanguage<T> {
    pub en: T,
    pub fi: T,
}

pub type Reports = InEveryLanguage<Report>;
pub type Message = InEveryLanguage<String>;

pub fn reports(report: &Report) -> Reports {
    let translated = |language: Language| language.report(report).into_owned();
    Reports {
        en: translated(Language::En),
        fi: translated(Language::Fi),
    }
}

pub fn message(en: &str, fi: &str) -> Message {
    Message {
        en: en.to_owned(),
        fi: fi.to_owned(),
    }
}

/// A message and the error of the system, which stays as it is.
pub fn failure(en: &str, fi: &str, error: impl Display) -> Message {
    message(&format!("{en}: {error}"), &format!("{fi}: {error}"))
}

pub struct DialogTexts {
    pub open_title: &'static str,
    pub open_several_title: &'static str,
    pub open_folder_title: &'static str,
    pub documents: &'static str,
    pub all_files: &'static str,
    pub save_title: &'static str,
    pub json_report: &'static str,
    pub html_report: &'static str,
    pub markdown_report: &'static str,
    pub save_summary_title: &'static str,
    pub privacy_summary: &'static str,
}

pub fn dialog_texts(language: Language) -> &'static DialogTexts {
    match language {
        Language::En => &DialogTexts {
            open_title: "Open a document to inspect",
            open_several_title: "Choose the documents to inspect",
            open_folder_title: "Choose a folder; the documents in its subfolders are inspected too",
            documents: "Office, OpenDocument and PDF files",
            all_files: "All files",
            save_title: "Save inspection report",
            json_report: "JSON report",
            html_report: "HTML report",
            markdown_report: "Markdown report",
            save_summary_title: "Save privacy summary",
            privacy_summary: "Privacy summary",
        },
        Language::Fi => &DialogTexts {
            open_title: "Avaa tarkistettava asiakirja",
            open_several_title: "Valitse tarkistettavat asiakirjat",
            open_folder_title: "Valitse kansio. Myös alikansioiden asiakirjat tarkistetaan",
            documents: "Office-, OpenDocument- ja PDF-tiedostot",
            all_files: "Kaikki tiedostot",
            save_title: "Tallenna tarkistusraportti",
            json_report: "JSON-raportti (englanniksi)",
            html_report: "HTML-raportti",
            markdown_report: "Markdown-raportti",
            save_summary_title: "Tallenna tietosuojayhteenveto",
            privacy_summary: "Tietosuojayhteenveto",
        },
    }
}
