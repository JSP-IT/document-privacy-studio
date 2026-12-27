//! The texts of the file dialogs, which are shown from Rust. All other texts
//! of the user interface are in the webview (`src/texts.ts`).

use serde::Deserialize;

/// The languages of the user interface, as `src/language.ts` names them.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Fi,
}

pub struct DialogTexts {
    pub open_title: &'static str,
    pub documents: &'static str,
    pub all_files: &'static str,
    pub save_title: &'static str,
    pub json_report: &'static str,
    pub html_report: &'static str,
    pub markdown_report: &'static str,
}

impl Language {
    pub fn dialog_texts(self) -> &'static DialogTexts {
        match self {
            Language::En => &DialogTexts {
                open_title: "Open a document to inspect",
                documents: "Office and OpenDocument files",
                all_files: "All files",
                save_title: "Save inspection report",
                json_report: "JSON report",
                html_report: "HTML report",
                markdown_report: "Markdown report",
            },
            Language::Fi => &DialogTexts {
                open_title: "Avaa tarkistettava asiakirja",
                documents: "Office- ja OpenDocument-tiedostot",
                all_files: "Kaikki tiedostot",
                save_title: "Tallenna tarkistusraportti (englanniksi)",
                json_report: "JSON-raportti",
                html_report: "HTML-raportti",
                markdown_report: "Markdown-raportti",
            },
        }
    }
}
