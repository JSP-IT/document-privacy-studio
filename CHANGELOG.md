# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Reports have their own `schema_version`; see
[docs/finding-schema.md](docs/finding-schema.md).

## [Unreleased]

### Changed

- The guide "Clean material before sharing" tells that Local Redact Studio 0.4.0 and newer covers places in PDF files.

## [0.3.0] - 2027-01-01

### Added

- Privacy summary: a JSON file with the kinds and numbers of findings, and nothing from the document. It has no file name,
  hash, path, name, value, note or time. The app saves it with **Privacy summary** next to the report formats, and the
  command-line tool with `--format summary`. The format is version 1 of `document-privacy-summary`
  (`schemas/privacy-summary-v1.schema.json`), and Security Audit Toolkit can import it from version 0.3.0. The summary
  does not prove that a document is free of personal data. The reports have not changed.
- Several documents at once. The command-line tool takes several files and folders, and the app has **Several…** and **Folder…**,
  and several files or a folder can be dropped on it. Folders are inspected with their subfolders. Every document has its own
  row, and one that is damaged, not supported or cannot be read does not stop the others. The progress is shown, and the batch
  can be cancelled; what was inspected before that is kept in the app.
- The result of a batch can be limited to one check (`--only`) and saved as HTML, Markdown or JSON, in English and Finnish. It
  has the names of the files and the kinds and numbers of findings, but not the values that were found. The privacy summary of a
  batch does not have even the names. The formats are `schemas/batch-report-v1.schema.json` and
  `schemas/batch-summary-v1.schema.json`. The privacy summary of one document has not changed, and it is still the one that
  Security Audit Toolkit imports.
- PDF files can be inspected, in the app, on the command line and in a batch. The report shows the author and the other document
  information, XMP metadata and editing history, comments and markings, links and file paths, attached files, filled form fields,
  signatures, hidden layers, invisible text, and whether there can be earlier versions in the file. JavaScript and automatic
  actions are only counted. Nothing is run or opened, and the PDF is never changed.
- The report of a PDF tells what was not inspected: pages without text (for example scanned papers), XFA forms, objects that could
  not be read and limits that were reached. Encrypted PDF files are not inspected. PDF files have limits of their own for size,
  objects, pages, uncompressed bytes and time. There is no text recognition, and text under a black box is not noticed.
- The report, the privacy summary and the batch formats have the new format `pdf` and the rules `pdf.*`. Nothing else in them has
  changed.

## [0.2.0] - 2026-12-27

### Added

- Finnish user interface for the desktop app. The app starts in the language of the system, and the language can be changed in
  the toolbar without closing the open report. The choice is not stored.
- HTML and Markdown reports in Finnish. The app saves them in the language that is chosen, and the command-line tool has the
  option `--language en|fi`. Without the option its output is in English, as before. The JSON report has not changed: it is a
  versioned format and always in English.
- Guide "Clean material before sharing" in English and Finnish: when to use this application and when Local Redact Studio, in
  which order, and what neither of them does.

### Changed

- The project moved to [JSP-IT](https://github.com/JSP-IT/document-privacy-studio), and the copyright holder and publisher is
  JSP-IT Solutions. The licence is still MIT, and the old addresses lead to the new ones.
- The identifier of the desktop app is `fi.jspit.documentprivacystudio`. Remove version 0.1.0 before you install a newer one.
- The `$schema` address in the reports stays as it was: it is the name of format version 1, and changing it would make
  earlier reports invalid.

## [0.1.0] - 2026-12-19

First release.

### Added

- Read-only inspection engine (`crates/core`, no UI dependency) for DOCX, XLSX and PPTX (including
  template and macro-enabled variants) and ODT. Parts are selected by content type, not file name.
- Checks: author and editor names, company and manager, people lists with account ids, digital
  signature parts; dates, descriptive and custom properties, application, template, editing time,
  revision save ids, printer settings; comments per author (Word, legacy and threaded Excel, legacy
  and modern PowerPoint, ODF annotations); tracked changes per author and change tracking switched
  on; hyperlinks, external resources and local or network paths; embedded objects; VBA projects,
  XLM macro sheets, ActiveX controls, ODF Basic libraries, scripts and event-bound macros (presence
  only); hidden sheets, slides, text and sections, speaker notes, thumbnails, custom XML data;
  unsafe, duplicate and encrypted ZIP entries.
- Versioned finding schema 1.0 (`schemas/inspection-report-v1.schema.json`) with severity-neutral
  explanations, a per-check status that separates "nothing found" from "not inspected", and an
  explicit list of what is never inspected.
- JSON, Markdown and self-contained HTML reports.
- Security limits: no DTDs (no entity expansion, no external entities), XML depth and event
  limits, ZIP entry count, per-part, total and compression-ratio limits, unsafe entry names never
  read, nothing extracted to disk, no network access.
- Tauri 2 desktop app with a responsive TypeScript UI: open dialog, drag and drop, findings grouped
  by check, report export. The webview has no file system, dialog, shell or HTTP permissions.
- `document-privacy-inspect` command-line tool.
- Synthetic demo documents (`examples/documents/`) generated in code, with committed example
  reports, and CI on Linux, Windows and macOS.
- Prebuilt, unsigned release builds made by CI from the locked dependencies: the
  `document-privacy-inspect` CLI for Windows x86-64, Linux x86-64 and macOS arm64
  (`document-privacy-studio-cli-0.1.0-windows-x64.zip`, `-linux-x64.tar.gz`, `-macos-arm64.tar.gz`,
  packaged reproducibly by `scripts/package-release.sh`) and desktop app bundles (Windows NSIS
  installer and MSI, macOS `.dmg`, Linux `.AppImage` and `.deb`), with a `SHA256SUMS` file. The
  archives and bundles include `LICENSE` and `THIRD-PARTY-LICENSES.html`, generated by
  `scripts/third-party-notices.sh` (cargo-about) from the crates and npm packages they contain.
- Dependabot updates for Cargo, npm and GitHub Actions.

[Unreleased]: https://github.com/JSP-IT/document-privacy-studio/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/JSP-IT/document-privacy-studio/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/JSP-IT/document-privacy-studio/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/JSP-IT/document-privacy-studio/releases/tag/v0.1.0
