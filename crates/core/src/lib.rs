//! Read-only inspection of privacy-relevant metadata in office documents and PDF files.
//!
//! Supported: DOCX, XLSX and PPTX (including template and macro-enabled
//! variants), ODT and PDF. The inspector never writes to the input, never extracts
//! files to disk, never executes or parses macros, scripts or embedded objects,
//! and does no network access. See `SECURITY.md` for the limits it enforces.
//!
//! ```no_run
//! use document_privacy_core::{inspect_path, render, Language, Limits};
//!
//! let report = inspect_path(std::path::Path::new("example.docx"), &Limits::default());
//! println!("{}", render::to_markdown(&report, Language::En));
//! ```

pub mod archive;
pub mod batch;
pub mod batch_report;
mod inspect;
mod language;
pub mod limits;
mod odf;
mod ooxml;
mod pdf;
mod pdf_file;
pub mod render;
pub mod report;
pub mod rules;
pub mod summary;
pub mod text;
pub mod xml;

pub use batch::Batch;
pub use inspect::{inspect_bytes, inspect_path};
pub use language::{Labels, Language};
pub use limits::Limits;
pub use report::Report;
pub use summary::Summary;
