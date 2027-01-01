# Privacy inspection: demo.pdf

- **Format:** PDF document
- **Size:** 4520 bytes
- **SHA-256:** `1d1f847cf5672ef1d07eea8ce62d2d7a5d627ffd09a7e80c6e4bda97bd9aa059`
- **Status:** Complete: every check ran
- **Tool:** document-privacy-studio 0.2.0 (report schema 1.0)

> This report lists metadata and structures that Document Privacy Studio recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed, and formats change. Review the document itself before sharing it.

## Checks

| Check | Status | Findings |
| --- | --- | --- |
| People and identities | Inspected | 2 |
| Document properties | Inspected | 6 |
| Comments | Inspected | 1 |
| Tracked changes | Inspected | 1 |
| External references | Inspected | 1 |
| Embedded objects | Inspected | 1 |
| Macros and scripts | Inspected | 0 |
| Hidden and easily overlooked content | Inspected | 4 |
| Archive structure | Inspected | 0 |

## People and identities

### Author

**Value:** Ada Lovelace

The author field in the document information. It is usually filled from the user name or from the document that the PDF was made of.

Rule `pdf.info.author` · found in `Info`

### Author in the XMP metadata

**Value:** Ada Lovelace

The author in the XMP metadata, a second place for the same kind of information. It can differ from the author field.

Rule `pdf.xmp.creator` · found in `XMP`

## Document properties

### Creation and modification dates

- Created: D:20260401090000Z
- Modified: D:20260403081500Z

Timestamps in the document information, usually with the time zone.

Rule `pdf.info.dates` · found in `Info`

### Title, subject and keywords

- Title: Report (demo)
- Subject: Synthetic demo document
- Keywords: demo, synthetic

Descriptive fields of the document information. The title is often the file name or the title of the document that the PDF was made of.

Rule `pdf.info.descriptive` · found in `Info`

### Application and version

- Application: ExampleWriter 1.0
- PDF producer: ExamplePDF 2.3

The application that the document was written with and the one that made the PDF, often with exact versions and the operating system.

Rule `pdf.info.application` · found in `Info`

### Custom properties

- Company: Example Engines Ltd

Fields of the document information that are not part of the PDF format. Applications, templates and document management systems add them, and they can include company names, file paths or internal identifiers.

Rule `pdf.info.custom` · found in `Info`

### XMP metadata

- CreatorTool: ExampleWriter 1.0
- title: Report (demo)
- DocumentID: uuid:00000000-0000-4000-8000-000000000042

Other values of the XMP metadata of the document: dates, applications, titles and identifiers that can connect two versions of the same document.

Rule `pdf.xmp.properties` · found in `XMP`

### Editing history in the XMP metadata

**Count:** 2

- 2026-04-01T09:00:00Z: created, ExampleWriter 1.0
- 2026-04-02T10:30:00Z: converted

A list of the times when the document was saved or converted, with the applications, as the applications have recorded it.

Rule `pdf.xmp.history` · found in `XMP`

## Comments

### Comments and markings

**Count:** 1

- Charles Babbage: 1 comment

Notes, highlights, stamps, drawings and other markings that people add on top of the pages, with their authors. Their texts are stored in the file also when the markings are not shown.

Rule `pdf.annotations` · found in `12 0 obj`

## Tracked changes

### Earlier versions in the file

**Count:** 1

The file has been added to after it was first made, without writing it again. What was changed or taken away can then still be in the file. Signing and filling in a form also do this. The number is how many times the file tells that it has been added to. The earlier versions are not read.

Rule `pdf.earlier_versions`

## External references

### Hyperlinks

**Count:** 1

- Hyperlink: https://example.org/report

Links to external addresses. Their targets can include tracking parameters, internal addresses or file paths. They are not opened.

Rule `pdf.links.hyperlinks` · found in `13 0 obj`

## Embedded objects

### Attached files

**Count:** 1

- budget.csv: 18 bytes

Other files stored inside the PDF. They can carry their own content and metadata, which this tool does not open.

Rule `pdf.attachments` · found in `14 0 obj`

## Hidden and easily overlooked content

### Hidden layers

**Count:** 1

- Draft notes: hidden

Layers that are not shown when the document is opened. Their content is stored in the file, and many PDF readers can show them.

Rule `pdf.hidden_layers`

### Pages without text

**Count:** 1

- Pages: 2

Pages on which no text was found. They can be scanned papers or other pictures, or empty. What a picture shows was not inspected.

Rule `pdf.pages_without_text`

### Invisible text

**Count:** 1

- Pages: 3

Pages with text that is set not to be drawn. Text recognition puts such text under a scanned picture, so what is hidden in the picture can still be in the text.

Rule `pdf.invisible_text`

### Filled form fields

**Count:** 1

- reviewer: Mary Somerville

Fields of a form that have a value. The values are stored separately from the pages, and can stay in the file also when they are not seen.

Rule `pdf.form_fields` · found in `16 0 obj`

## Not inspected by this version

- The visible text is not searched for names, e-mail addresses, numbers or other personal data.
- Images inside the document are not opened, so their own metadata (EXIF, GPS location, camera details, editing history) is not inspected.
- Embedded objects and attached files are listed but never opened, executed or parsed; their own metadata is not inspected.
- Macro projects and scripts are detected by presence only; their code is never read, run or analysed.
- Binary parts (printer settings, legacy binary data, fonts) are listed at most; their contents are not decoded.
- Password-protected documents cannot be inspected without the password, which this tool never asks for.
- Cached values (for example spreadsheet values copied from linked workbooks or pivot caches) are not examined.
- Pages that are pictures, such as scanned papers, are not read: there is no text recognition (OCR).
- Text that is under a box or a picture, or that has the colour of its background, is not looked for. It can usually still be copied from the PDF.
- Earlier versions of a PDF, layers, bookmarks, alternative texts of pictures, signatures and XFA forms are at most counted or named. What is in them is not read, and signatures are not validated.
