# Finding schema

Every inspection produces one report. The app shows it, and exports it as JSON, HTML or Markdown;
the command-line tool prints it. Both can also make a [privacy summary](#privacy-summary) of it, which
has nothing from the document. The JSON form of the report is the reference and is described by
[`schemas/inspection-report-v1.schema.json`](../schemas/inspection-report-v1.schema.json)
(JSON Schema draft 2020-12). Example reports for the demo documents are in
[`examples/reports/`](../examples/reports).

## Versioning

`schema_version` is `MAJOR.MINOR`, currently **1.0**.

- A minor version only adds optional properties, new enum values, new checks or new rule ids.
  Consumers should ignore what they do not know.
- Anything else (removing or renaming a property, changing a meaning) is a new major version with a
  new schema file. Rule ids are stable within a major version.

## Report

| Property | Type | Meaning |
| --- | --- | --- |
| `$schema` | string | The schema id above. |
| `schema_version` | string | `"1.0"`. |
| `tool` | object | `name` (`document-privacy-studio`) and `version`. |
| `document` | object | `file_name` (the name only, never the directory), `size_bytes`, `sha256` (of the bytes inspected), `format` and `format_label`. |
| `status` | enum | See [Status](#status). |
| `status_detail` | string, optional | Why the status is not `complete`, in plain language. |
| `checks` | array | One entry per check, always all of them, in a fixed order. |
| `findings` | array | What was found, grouped by check in check order. |
| `not_inspected` | array | Things this version never inspects, whatever the document contains (`id`, `description`). |

The report contains no timestamp of the inspection, so the same file always gives the same report.

### Status

| `status` | Meaning |
| --- | --- |
| `complete` | Every check ran on every part it needs. |
| `partial` | At least one check did not run completely; its `status` and `notes` say why (for example a malformed part, a DTD, a size limit or encrypted content). |
| `unsupported` | The file is not a supported format (legacy `.doc`, encrypted Office and PDF files, ODS, XLSB, plain ZIP, ...). Nothing was inspected and every check is `not_inspected`. |
| `failed` | The file could not be read: missing, malformed, truncated or over a limit of the whole file. |

`format` is `docx`, `xlsx`, `pptx`, `odt`, `pdf`, `unsupported` (recognised but not supported) or
`unknown`. Template and macro-enabled variants (`.dotx`, `.docm`, `.xlsm`, `.pptm`, `.ott`, ...)
use the base format and say which variant in `format_label`.

## Checks

A check is `inspected` when it ran on every part it needs, `partial` when some of those parts could
not be read, and `not_inspected` when it did not run at all. Together with `findings` (the number of
findings for the check) this separates "looked and found nothing" from "did not look".

| `id` | Label | What it covers |
| --- | --- | --- |
| `people` | People and identities | Author and editor names, company, manager, people lists with account ids, signatures. |
| `properties` | Document properties | Dates, descriptive properties, application, template, editing time, custom properties, printer, revision ids. |
| `comments` | Comments | Comments and their authors, in a PDF also other markings. |
| `tracked_changes` | Tracked changes | Unaccepted changes and their authors; change tracking switched on; earlier versions in a PDF. |
| `external_references` | External references | Hyperlinks, linked templates, images, objects and workbooks, local and network paths. |
| `embedded_objects` | Embedded objects | Files and objects stored inside the document (never opened). |
| `macros` | Macros and scripts | VBA projects, XLM macro sheets, ActiveX controls, ODF Basic and scripts, event bindings, JavaScript and automatic actions of a PDF (never read or run). |
| `hidden_content` | Hidden and easily overlooked content | Hidden sheets, slides, text and sections, speaker notes, thumbnails, custom XML data; in a PDF form fields, hidden layers and markings, invisible text and pages without text. |
| `archive` | Archive structure | Unsafe, duplicate or encrypted ZIP entries. In a PDF, whether its tables of objects are in order. |

## Finding

| Property | Type | Meaning |
| --- | --- | --- |
| `id` | string | Stable rule id (see below). |
| `check` | enum | The check the finding belongs to. |
| `title` | string | Short, neutral title. |
| `explanation` | string | What the item is, where it usually comes from and why it can matter when sharing. Never a severity rating or an instruction. |
| `value` | string, optional | The value found, for findings about one value. |
| `count` | integer, optional | How many instances were found, for findings that count things. Counts are always complete. |
| `items` | array, optional | Details as `label`/`value` pairs, at most 50. |
| `items_truncated` | `true`, optional | Present when `items` was cut short. |
| `locations` | array | The archive parts, or the objects of a PDF, that the finding was read from. |

There is deliberately **no severity**: whether an author name or a comment matters depends on who
the document is shared with. The app presents findings neutrally and leaves the judgement to the
reader.

Values come from the document and are untrusted. Before they reach any output, whitespace is
collapsed, control, bidirectional-formatting and invisible characters are shown as `[U+XXXX]`, and
values longer than 300 characters are shortened with `…`. HTML and Markdown output additionally
escape them.

## Rules

### Office Open XML (DOCX, XLSX, PPTX)

| Rule id | Check | Title |
| --- | --- | --- |
| `ooxml.core.creator` | people | Author |
| `ooxml.core.last_modified_by` | people | Last modified by |
| `ooxml.app.company` | people | Company or organisation |
| `ooxml.app.manager` | people | Manager |
| `ooxml.people.list` | people | People list (`people.xml`, `persons`, comment authors, shared-workbook user names), with account ids when present |
| `ooxml.digital_signatures` | people | Digital signature parts |
| `ooxml.core.dates` | properties | Creation, modification and print dates |
| `ooxml.core.revision` | properties | Revision number |
| `ooxml.core.descriptive` | properties | Title, subject, keywords, description, category, status, identifier, language, version |
| `ooxml.app.application` | properties | Application and version |
| `ooxml.app.template` | properties | Template name |
| `ooxml.app.total_editing_time` | properties | Total editing time |
| `ooxml.custom.properties` | properties | Custom properties (including sensitivity label properties) |
| `ooxml.docx.revision_save_ids` | properties | Revision save identifiers (`w:rsid`) |
| `ooxml.printer_settings` | properties | Printer settings parts (presence only) |
| `ooxml.comments` | comments | Comments (Word, legacy and threaded Excel, legacy and modern PowerPoint) per author |
| `ooxml.docx.tracked_changes` | tracked_changes | Insertions, deletions, moves, formatting and table changes per author, in the body, headers, footers, footnotes and endnotes |
| `ooxml.docx.track_changes_on` | tracked_changes | Change tracking is switched on |
| `ooxml.xlsx.revision_log` | tracked_changes | Shared workbook revision history |
| `ooxml.rels.hyperlinks` | external_references | Hyperlinks (external relationships) |
| `ooxml.rels.external_resources` | external_references | Other external relationships: attached templates, linked images, objects, workbooks, frames |
| `ooxml.rels.file_paths` | external_references | External targets that are local, UNC or `file:` paths |
| `ooxml.app.hyperlink_base` | external_references | Hyperlink base |
| `ooxml.embedded.objects` | embedded_objects | Parts under `embeddings/`, OLE objects and packages (name and size only) |
| `ooxml.macros.vba_project` | macros | VBA project parts (presence only) |
| `ooxml.macros.macro_enabled_type` | macros | Macro-enabled content type |
| `ooxml.macros.excel4_macro_sheets` | macros | Excel 4.0 (XLM) macro sheets |
| `ooxml.macros.activex_controls` | macros | ActiveX control parts |
| `ooxml.xlsx.hidden_sheets` | hidden_content | Hidden and very hidden worksheets |
| `ooxml.pptx.hidden_slides` | hidden_content | Hidden slides |
| `ooxml.pptx.speaker_notes` | hidden_content | Slides whose notes contain text |
| `ooxml.docx.hidden_text` | hidden_content | Runs formatted as hidden (`w:vanish`) |
| `ooxml.thumbnail` | hidden_content | Thumbnail image |
| `ooxml.custom_xml_parts` | hidden_content | Custom XML data parts |

### OpenDocument text (ODT)

| Rule id | Check | Title |
| --- | --- | --- |
| `odf.meta.initial_creator` | people | Initial creator |
| `odf.meta.creator` | people | Last modified by |
| `odf.meta.printed_by` | people | Printed by |
| `odf.digital_signatures` | people | Digital signatures |
| `odf.meta.dates` | properties | Creation, modification and print dates |
| `odf.meta.editing_statistics` | properties | Editing cycles and duration |
| `odf.meta.generator` | properties | Application and version |
| `odf.meta.descriptive` | properties | Title, subject, description, keywords, language |
| `odf.meta.user_defined` | properties | Custom properties |
| `odf.settings.printer_name` | properties | Printer name |
| `odf.annotations` | comments | Comments (annotations) per author |
| `odf.tracked_changes` | tracked_changes | Insertions, deletions and formatting changes per author |
| `odf.settings.record_changes` | tracked_changes | Change recording is switched on |
| `odf.links.hyperlinks` | external_references | Hyperlinks |
| `odf.links.external_resources` | external_references | Linked images, objects, sections and frames outside the package |
| `odf.links.file_paths` | external_references | Local, network, `file:` or document-relative paths (including the template) |
| `odf.meta.template` | external_references | Template reference |
| `odf.embedded.objects` | embedded_objects | Embedded objects (`Object N/`) |
| `odf.macros.basic` | macros | Basic macro libraries (presence only) |
| `odf.macros.scripts` | macros | Script files (presence only) |
| `odf.macros.event_listeners` | macros | Event-bound macros and links to macros |
| `odf.hidden.text` | hidden_content | Hidden text fields, hidden paragraphs, hidden and conditional sections |
| `odf.thumbnail` | hidden_content | Thumbnail image |

### PDF

| Rule id | Check | Title |
| --- | --- | --- |
| `pdf.info.author` | people | Author (`/Author`) |
| `pdf.xmp.creator` | people | Author in the XMP metadata (`dc:creator`) |
| `pdf.signatures` | people | Digital signatures and time stamps: the name, reason, place, contact and time beside them |
| `pdf.info.dates` | properties | Creation and modification dates |
| `pdf.info.descriptive` | properties | Title, subject and keywords |
| `pdf.info.application` | properties | Application and version (`/Creator`, `/Producer`) |
| `pdf.info.custom` | properties | Custom properties |
| `pdf.xmp.properties` | properties | Other values of the XMP metadata of the document |
| `pdf.xmp.history` | properties | Editing history in the XMP metadata (`xmpMM:History`) |
| `pdf.xmp.other` | properties | Metadata streams of pages, pictures or other parts (number only) |
| `pdf.annotations` | comments | Comments, highlights, stamps, drawings and other markings per author |
| `pdf.earlier_versions` | tracked_changes | How many times the file has been added to (number only) |
| `pdf.links.hyperlinks` | external_references | Hyperlinks (`/URI` actions) |
| `pdf.links.external_resources` | external_references | Links to other files, actions that open a file, addresses where a form is sent, external data |
| `pdf.links.file_paths` | external_references | The above that are local, UNC or `file:` paths |
| `pdf.attachments` | embedded_objects | Attached files (name and size only) |
| `pdf.embedded_media` | embedded_objects | Video, sound, 3D and other media (number only) |
| `pdf.javascript` | macros | JavaScript (number only) |
| `pdf.automatic_actions` | macros | Actions that start by themselves (number only) |
| `pdf.form_fields` | hidden_content | Filled form fields with their values; the value of a password field is not shown |
| `pdf.hidden_annotations` | hidden_content | Markings and fields that are set not to be shown |
| `pdf.hidden_layers` | hidden_content | Layers that are not shown at first |
| `pdf.invisible_text` | hidden_content | Pages with text that is set not to be drawn, such as the result of text recognition |
| `pdf.pages_without_text` | hidden_content | Pages without text: scanned papers, other pictures or empty |
| `pdf.application_data` | hidden_content | Private data of applications (`/PieceInfo`; the names of the applications) |
| `pdf.thumbnails` | hidden_content | Preview images of pages |

The place of a finding is the number of the object in the file, such as `12 0 obj`, or `Info` or `XMP`.
All objects of the newest version of the file are read, also those that no page uses.

What was not inspected is told like this:

| In the PDF | In the report |
| --- | --- |
| Pages that are pictures (scanned papers) | `pdf.pages_without_text` with the numbers of the pages, or `pdf.invisible_text` if there is the result of text recognition. |
| Encryption | `unsupported`: nothing is inspected, also when the file opens without a password but something in it is restricted. |
| Attached files, media, JavaScript | Counted or named, and never opened, read or run. |
| XFA forms, pages that cannot be read, pages over the limit | `hidden_content` is `partial`, with a note. |
| Objects that cannot be read, or a limit of size or time | Every check is `partial`, with a note, because nobody knows what was in them. |
| Damaged tables | The objects are searched for in the whole file; `archive` is `partial`, and so is `tracked_changes` if the earlier versions cannot be counted. |
| Text under a box or in the colour of its background, pictures, the contents of earlier versions | Never looked for. Every PDF report says so in `not_inspected`. |

### Archive structure (all except PDF)

| Rule id | Check | Title |
| --- | --- | --- |
| `archive.unsafe_entry_names` | archive | Absolute, `..`, drive-letter, backslash or control-character names (never read) |
| `archive.duplicate_entry_names` | archive | Names that occur more than once, compared case-insensitively (never read) |
| `archive.encrypted_entries` | archive | ZIP-level encrypted entries (never read) |

A test (`crates/core/tests/examples.rs`) fails if a rule in
[`crates/core/src/rules.rs`](../crates/core/src/rules.rs) is missing from this page.

## Privacy summary

The privacy summary is another export, for handing over the result of an inspection without handing over
what the document says. It is a format of its own, described by
[`schemas/privacy-summary-v1.schema.json`](../schemas/privacy-summary-v1.schema.json), with examples in
[`examples/reports/summary/`](../examples/reports/summary):

```json
{
  "format": "document-privacy-summary",
  "version": 1,
  "tool": { "name": "Document Privacy Studio", "version": "0.3.0" },
  "document": { "format": "docx" },
  "status": "complete",
  "checks": [{ "check": "comments", "status": "inspected" }],
  "findings": [{ "rule": "ooxml.comments", "check": "comments", "count": 2 }],
  "notInspected": ["body_text"]
}
```

| Property | Type | Meaning |
| --- | --- | --- |
| `format` | string | `"document-privacy-summary"`. |
| `version` | integer | `1`. |
| `tool` | object | `name` (`Document Privacy Studio`) and `version` of the application. |
| `document` | object | Only `format`, with the same ids as in the report. |
| `status` | enum | The same ids as in the report; see [Status](#status). |
| `checks` | array | One entry per check, always all of them: `check` (the `id` in the report) and `status`. |
| `findings` | array | One entry per rule that found something: `rule` (the `id` in the report), `check` and `count`. |
| `notInspected` | array | The ids of `not_inspected` in the report. |

`count` is always at least 1. It is the `count` of the finding, the number of its `items` if it only lists
details (for example dates), and 1 for a finding about one value. If a document has several findings of one
rule, they are added together.

The summary **never** has the file name, size, hash, paths, part names, locations, labels (the name of a
person can be a label), values, notes, `status_detail` or any other text from the document. There is no
timestamp either, for the same reason as in the report: the same file always gives the same summary.
It does not identify the document, so the reader has to be told which document it is about.

It is built from a list of what it may have (`crates/core/src/summary.rs`), not by taking values out of the
report, so a property that is added to the report later does not end up in it. Tests inspect documents that
have a mark in every place a rule reads, and fail if a mark gets into the summary.

New rule ids, new formats and new ids in `notInspected` can come without a new version, and readers should accept the ones
they do not know. Any other change is a new version with a new schema file.

A summary without findings does not prove that a document is free of personal data.

## Several documents

Inspecting several files or a folder gives a batch. It has two JSON formats, and examples of both are in
[`examples/reports/batch/`](../examples/reports/batch).

### Batch report

[`schemas/batch-report-v1.schema.json`](../schemas/batch-report-v1.schema.json). It names the files and has the
kinds and numbers of findings. It never has a value that was found, a part name or the detail of an error,
because those can come from the document. The HTML and Markdown forms have the same content.

| Property | Type | Meaning |
| --- | --- | --- |
| `format`, `version` | | `"document-privacy-batch-report"`, `1`. |
| `tool` | object | As in the privacy summary. |
| `cancelled` | boolean | True if the batch was stopped before every document was inspected. |
| `totals` | object | `selected`, `complete`, `partial`, `unsupported`, `failed`, `notStarted` and `otherFiles` (files in the folders that are not documents, and links). Always about all documents. |
| `filter` | string, optional | The id of a check, or `incomplete`, if the report does not show every document. |
| `documents` | array | `number` (the place among the chosen documents), `fileName`, `format`, `status`, `reason` if nothing was inspected, `checks` and `findings` as in the privacy summary. |
| `findings` | array | What a rule found in all the shown documents: `rule`, `check`, `documents` and `count`. |
| `notInspected` | array | As in the privacy summary. |

`fileName` is the name of a file that was chosen, or the path inside a chosen folder, such as
`offers/a.docx`. It never tells where the chosen file or folder is.

With a check as the filter, a document is shown if the check found something in it **or did not run
completely**, because it may then have findings. Only that check is in its `checks` and `findings`.

| `reason` | Meaning |
| --- | --- |
| `unreadable` | The file or folder could not be opened or read. |
| `too_large` | The file is larger than the limit. |
| `legacy_or_encrypted` | A legacy binary Office file, or an encrypted or password-protected document. |
| `unsupported_type` | The type of the file is not supported. |
| `damaged` | The file is damaged, or over a limit of the inspection. |
| `stopped` | The inspection of this file stopped because of a fault in the application. |

The report of the document alone has the exact reason in `status_detail`.

### Batch summary

[`schemas/batch-summary-v1.schema.json`](../schemas/batch-summary-v1.schema.json). It has no file names either:
`format` (`"document-privacy-batch-summary"`), `version` (`1`), `tool`, `cancelled`, `totals`, and `documents`,
where each item is exactly the [privacy summary](#privacy-summary) that the document gets alone. They are in the
order of the numbers of the batch report.

This is another format than `document-privacy-summary`, which has not changed. Security Audit Toolkit imports
the summary of one document, not the batch summary.
