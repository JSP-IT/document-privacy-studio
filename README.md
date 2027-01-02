# Document Privacy Studio

[![CI](https://github.com/JSP-IT/document-privacy-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/JSP-IT/document-privacy-studio/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/JSP-IT/document-privacy-studio)](https://github.com/JSP-IT/document-privacy-studio/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-2024%20edition-b7410e)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![TypeScript](https://img.shields.io/badge/TypeScript-6-3178c6)

A local-first desktop app that shows what a Word, Excel, PowerPoint, OpenDocument text or PDF file
reveals besides its visible content (author names, comments, tracked changes, links to local
paths, hidden sheets and more) before you share it.

- **Read-only.** The document is never changed: no cleaning, no re-saving. Tests check that bytes
  and modification time stay the same.
- **Local.** No network access, no telemetry, no account. Nothing leaves your computer.
- **Safe with hostile files.** Macros, scripts and embedded objects are never run or opened; ZIP
  bombs, path traversal and XML entity attacks are stopped by design ([SECURITY.md](SECURITY.md)).
- **Honest about coverage.** Every report says which checks ran completely, which did not, and
  what this version never looks at. Findings are explained neutrally, without severity scores.
- **A summary you can hand over.** The [privacy summary](docs/finding-schema.md#privacy-summary) has the
  kinds and numbers of findings, and no name, value or file name from the document.
- **One document or a whole folder.** Several documents are inspected one after another, each with its own
  row in the result. A damaged or unsupported one does not stop the others.
- **In English and Finnish.** The desktop app starts in the language of your system, and the HTML and
  Markdown reports can be saved in both languages.

Built with Rust and [Tauri 2](https://tauri.app/); the inspection engine is a separate Rust crate
with a command-line front end. MIT licensed.

> **Status:** early version. Prebuilt, unsigned builds for Windows, macOS and Linux are attached
> to each [release](https://github.com/JSP-IT/document-privacy-studio/releases); see
> [Install](#install).

![The report for demo.docx: file summary, the coverage disclaimer and one tile per check, showing which checks found something and which found nothing](docs/screenshots/overview.png)

<details>
<summary>More screenshots</summary>

![Findings for demo.docx: comments and tracked changes per author, each with a neutral explanation, the rule id and the part it was found in](docs/screenshots/findings.png)

![Findings for demo.pdf: the metadata and the editing history of the PDF file and a comment with its author](docs/screenshots/pdf.png)

![Five documents of a folder in one list, each with its status and the number of findings of each kind](docs/screenshots/folder.png)

![The same app in a narrow window: the toolbar and the summary stack vertically](docs/screenshots/narrow-window.png)

</details>

The pictures are from version 0.3.0 on Linux, inspecting the synthetic demo documents in
[`examples/documents/`](examples/documents). The same pictures in Finnish are in
[`docs/screenshots/fi/`](docs/screenshots/fi), and `scripts/screenshots.sh` takes them all again.

## What it detects

| Check | DOCX | XLSX | PPTX | ODT |
| --- | --- | --- | --- | --- |
| Author, last modified by | yes | yes | yes | yes (initial creator, last editor, printed by) |
| Company, manager | yes | yes | yes | – |
| People lists with account ids (e-mail, directory id) | `people.xml` | persons, shared-workbook users | comment authors | – |
| Dates (created, modified, printed), revision, editing time | yes | yes | yes | yes (incl. editing cycles) |
| Title, subject, keywords and other descriptive properties | yes | yes | yes | yes |
| Application and version, template name | yes | yes | yes | yes |
| Custom properties (incl. sensitivity label properties) | yes | yes | yes | yes |
| Printer name or printer settings | settings part present | settings part present | settings part present | printer name |
| Comments and their authors | yes | legacy and threaded | legacy and modern | yes |
| Tracked changes and their authors; tracking switched on | yes (body, headers, footers, notes) | shared-workbook revision log | – | yes |
| Hyperlinks | yes | yes | yes | yes |
| Linked templates, images, objects, workbooks; local and network paths | yes | yes | yes | yes |
| Embedded objects and files (name and size only) | yes | yes | yes | yes |
| Macros: VBA, XLM sheets, ActiveX, Basic, scripts, event bindings (presence only) | yes | yes | yes | yes |
| Hidden content: hidden text / sheets / slides / sections, speaker notes | hidden text | hidden and very hidden sheets | hidden slides, notes | hidden paragraphs and sections |
| Thumbnail image, custom XML data, digital signature parts | yes | yes | yes | thumbnail, signatures |
| Unsafe, duplicate or encrypted ZIP entries | yes | yes | yes | yes |

Template and macro-enabled variants (`.dotx`, `.docm`, `.xltx`, `.xlsm`, `.potx`, `.pptm`, `.ott`,
...) are supported. The full list of rules, with ids, is in
[docs/finding-schema.md](docs/finding-schema.md).

### PDF

| Check | What is found |
| --- | --- |
| People | Author in the document information and in the XMP metadata, names beside digital signatures |
| Properties | Dates, title, subject, keywords, applications, custom properties, XMP metadata and editing history; the number of metadata streams of pictures and other parts |
| Comments | Comments, highlights, stamps, drawings and other markings with their authors |
| Earlier versions | How many times the file has been added to without writing it again, so that old content can still be in it |
| References | Links, links to other files, actions that open a file, addresses where a form is sent, local and network paths |
| Embedded files | Names and sizes of attached files; video, sound and 3D |
| Scripts | JavaScript and actions that start by themselves (number only) |
| Hidden content | Filled form fields, hidden markings and layers, invisible text, pages without text (for example scanned papers), data of applications, page previews |

A PDF is only inspected. Nothing is removed or covered in it, and there is no text recognition (OCR).
[Local Redact Studio](https://github.com/JSP-IT/local-redact-studio) 0.4.0 and newer can cover places in a PDF.

## What it does not detect

- **Personal data in the visible text** (names, e-mail addresses, numbers): the text is not
  searched.
- **Image metadata** (EXIF, GPS location, camera, editing history) of pictures inside the document.
- **Contents of embedded objects and attachments**, including their own metadata: they are listed
  but never opened.
- **Macro code**: macros are detected by presence only and never read.
- **Binary parts** such as printer settings are listed, not decoded.
- **Cached values** copied from linked workbooks, pivot caches and similar.
- **Unsupported formats**: legacy binary Office files (`.doc`, `.xls`, `.ppt`), password-protected
  Office files, encrypted PDF files, `.xlsb`, OpenDocument spreadsheets, presentations and drawings
  and flat XML ODF. These are reported as *unsupported* and nothing is inspected. Encrypted parts of an
  ODT are reported as *not inspected*.
- **In a PDF:** text in pictures and on scanned pages, text that is under a box or has the colour of its
  background, and what is in earlier versions, XFA forms, layers and signatures. A black box that is drawn
  over a text does not remove the text, and this tool does not notice it.

## Privacy limitations

A report with no findings does **not** mean a document is anonymous or free of personal data. This
tool recognises specific, documented metadata and structures; applications keep adding new ones,
and the visible content can identify people as well. Use the report as a checklist, review the
document itself, and use your office application's own "inspect document" or "remove personal
information" feature, or export to a simpler format, when you need to remove something.

Exported reports contain the metadata they describe (names, paths, property values), but never the
folder the document was in. Treat a report like the document it came from. The privacy summary has none
of it: only which checks ran, and which rules found something and how many times. It does not prove
that the document is free of personal data either.

The report of several documents has the names of the files, and of the subfolders they are in, but no values
that were found. A file name can tell something too. The privacy summary of several documents does not have
the names.

## Images, logs and covering a PDF

For these there is a separate application,
[Local Redact Studio](https://github.com/JSP-IT/local-redact-studio): it covers areas of PNG and JPEG images and places in plain
text and, from version 0.4.0, in PDF files, and saves a copy. Redact pictures before you put them in a document, because this app does not look inside images, and
inspect the document after that. The guide [Clean material before sharing](docs/safe-sharing.md)
([suomeksi](docs/fi/safe-sharing.md)) has the whole order and tells what neither application does.

## How it compares

- **Office suites' built-in inspectors** (for example Microsoft Office's Document Inspector or
  LibreOffice's "remove personal information on saving") can also remove metadata, but run inside
  the office application, cover their own formats and do not produce an exportable,
  machine-readable report.
- **Office-File-Explorer** (C#, Windows) is a general Open XML package explorer and editor for
  DOCX/XLSX/PPTX; it is not focused on privacy findings and is not actively developed.
- **Office OOXML File Parser** (Windows) is a read-only parser for viewing OOXML internals.

Document Privacy Studio is narrower: privacy-relevant findings only, read-only, the same report for
OOXML and ODT, cross-platform, with explicit "not inspected" states and a versioned JSON schema for
automation.

## Install

Each [release](https://github.com/JSP-IT/document-privacy-studio/releases) has the desktop app
and the command-line tool for Windows x86-64, macOS on Apple silicon and Linux x86-64, built by
this repository's CI from the release commit, with a `SHA256SUMS` file:

| Platform | Desktop app | Command-line tool |
| --- | --- | --- |
| Windows x86-64 | `document-privacy-studio-VERSION-windows-x64-setup.exe` or `.msi` | `document-privacy-studio-cli-VERSION-windows-x64.zip` |
| macOS Apple silicon | `document-privacy-studio-VERSION-macos-arm64.dmg` | `document-privacy-studio-cli-VERSION-macos-arm64.tar.gz` |
| Linux x86-64 (glibc) | `document-privacy-studio-VERSION-linux-x64.AppImage` or `.deb` | `document-privacy-studio-cli-VERSION-linux-x64.tar.gz` |

Check the download against `SHA256SUMS` (`sha256sum --check --ignore-missing SHA256SUMS` on
Linux, `shasum -a 256 --check --ignore-missing SHA256SUMS` on macOS, `Get-FileHash` in PowerShell).
The builds are **not code-signed**: Windows SmartScreen may warn on first start (**More info**,
then **Run anyway**), and on macOS you need to remove the quarantine attribute
(`xattr -dr com.apple.quarantine "/Applications/Document Privacy Studio.app"`) or allow the app
under **System Settings → Privacy & Security**. The release notes of each version have the details.

## Build from source

To build from source you need
[Rust](https://rustup.rs/) 1.92 or newer, [Node.js](https://nodejs.org/) 22.12 or newer, and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system (on Windows the
WebView2 runtime, included in Windows 11; on Linux WebKitGTK 4.1).

```console
git clone https://github.com/JSP-IT/document-privacy-studio.git
cd document-privacy-studio
npm ci
npx tauri build --no-bundle      # app binary in target/release/
npx tauri build                  # optional: installers/bundles in target/release/bundle/ (unsigned)
```

Builds are not code-signed; your operating system may warn when you start them.

The command-line tool needs only Rust:

```console
cargo build --release -p document-privacy-cli    # target/release/document-privacy-inspect
```

## Usage

### Desktop app

Start the app and drop a file on the window, or choose **Open document…** (Ctrl+O). You can also
pass a file on the command line (`document-privacy-studio path/to/file.docx`), which makes "Open
with" work. The report shows:

- the file name, format, size, SHA-256 and overall status (*complete*, *partial*, *unsupported* or
  *failed*);
- one tile per check, saying whether it found something, found nothing, or could not run
  completely;
- the findings grouped by check, each with its value or count, details, a neutral explanation, the
  rule id and the parts it was found in;
- the list of what this version never inspects.

**Export report** saves the report as HTML, Markdown or JSON to a location you choose. The app
refuses to save over the inspected document.

**Privacy summary**, next to the report formats, saves a small JSON file without any name, value or
file name from the document. You can give it to
[Security Audit Toolkit](https://github.com/JSP-IT/security-audit-toolkit) as evidence; see
[Clean material before sharing](docs/safe-sharing.md#the-privacy-summary).

#### Several documents

Choose **Several…** or **Folder…**, or drop several files or a folder on the window. A folder is inspected with
its subfolders; links in it are not followed, and files that are not documents are only counted. You see the
progress, and **Cancel** stops after the document that is being inspected and shows what is ready.

The result has one row for each document: whether it was inspected completely, partly or not at all and why, and
how many findings each check has. Choose a file name to open its whole report; the document is then inspected
again. **Show** limits the list to one check, or to documents that were not inspected completely. What you save
with the export buttons is what the list shows. The privacy summary is always about all the documents.

#### Language

The app is in English and in Finnish. It starts in the first of these that your system prefers, or
in English. You can change the language in the toolbar at any time: the open report stays. The
choice lasts until you close the app, because nothing is stored.

The app saves HTML and Markdown reports in the language that is chosen. The JSON report is a
[versioned format](docs/finding-schema.md) for other programs, and it is always in English.

### Command line

```console
document-privacy-inspect examples/documents/demo.docx                  # Markdown to stdout
document-privacy-inspect --format json examples/documents/demo.xlsx
document-privacy-inspect --format html --output report.html demo.pptx  # never overwrites without --force
document-privacy-inspect --language fi examples/documents/demo.odt     # a report in Finnish
document-privacy-inspect --format summary --output privacy-summary.json demo.docx  # no names or values
document-privacy-inspect contracts/                                    # every document of a folder
document-privacy-inspect --only comments --format html --output report.html *.docx
```

`--language` is for Markdown and HTML reports. Without it, and always in JSON, the report is in
English. The messages of the tool itself are in English.

Several documents, or a folder, make one batch report with a row for each document. `--batch` makes it even of
one document, for scripts. `--only` shows the documents with findings in one check, and those in which that
check did not run completely. The progress goes to standard error (`--quiet` hides it). Ctrl+C stops the batch,
and then no report is written.

Exit status: `0` inspected (complete or partial), `2` usage or output error, `3` unsupported
format, `4` the file could not be inspected, `5` some documents of a batch were not inspected.

### Demo documents

[`examples/documents/`](examples/documents) contains four synthetic documents with known metadata
(`demo.docx`, `demo.xlsx`, `demo.pptx`, `demo.odt`, `demo.pdf`), and
[`examples/reports/`](examples/reports) their reports in all three formats, with the Finnish ones in
[`examples/reports/fi/`](examples/reports/fi) and the privacy summaries in
[`examples/reports/summary/`](examples/reports/summary). [`examples/reports/batch/`](examples/reports/batch) has
the report and the summary of all of them together. They are generated in
code by [`crates/fixtures`](crates/fixtures/src/lib.rs); the people are historical figures used as
obviously fictional sample data, and organisations and hosts use `example` names. The files are
minimal packages built for the inspector, stored without compression; office applications may ask to repair some of them.

## Report format

The JSON report follows [`schemas/inspection-report-v1.schema.json`](schemas/inspection-report-v1.schema.json),
documented in [docs/finding-schema.md](docs/finding-schema.md). A shortened example:

```json
{
  "schema_version": "1.0",
  "document": { "file_name": "demo.docx", "format": "docx", "format_label": "Word document" },
  "status": "complete",
  "checks": [{ "id": "people", "label": "People and identities", "status": "inspected", "findings": 5 }],
  "findings": [
    {
      "id": "ooxml.core.creator",
      "check": "people",
      "title": "Author",
      "explanation": "The author field in the document properties. ...",
      "value": "Ada Lovelace",
      "locations": ["docProps/core.xml"]
    }
  ]
}
```

## Architecture

| Path | Contents |
| --- | --- |
| [`crates/core`](crates/core) | Inspection engine: bounded ZIP access (`archive.rs`), DTD-free bounded XML (`xml.rs`), format inspectors (`ooxml.rs`, `odf.rs`, `pdf.rs`), bounded reading of PDF objects (`pdf_file.rs`), rule catalogue (`rules.rs`), report model (`report.rs`), privacy summary (`summary.rs`), several documents (`batch.rs`, `batch_report.rs`), renderers (`render.rs`) and the Finnish report (`language.rs`, `texts/fi.json`). No UI dependency, no networking. |
| [`crates/cli`](crates/cli) | `document-privacy-inspect`. |
| [`crates/fixtures`](crates/fixtures) | Synthetic documents for tests and demos. |
| [`src-tauri`](src-tauri) | Tauri shell: the app's commands, Rust-side file dialogs, drag and drop, CSP and capabilities. |
| [`src`](src) | TypeScript UI (no framework), with its texts in `texts.ts`. |

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md). The dependency and licence review is in
[docs/license-review.md](docs/license-review.md).

## Roadmap

- Optional sanitised copies (written to a new file, never over the original) for explicitly
  supported metadata fields, after round-trip compatibility tests with the main office suites.
- OpenDocument spreadsheets and presentations.
- Image metadata (EXIF/XMP) of embedded pictures.
- Signed release builds.

## Licence

[MIT](LICENSE). Third-party licences are reviewed in [docs/license-review.md](docs/license-review.md).
