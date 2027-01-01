# Privacy inspection of several documents

- **Documents chosen:** 5
- **Complete: every check ran:** 5
- **Tool:** Document Privacy Studio 0.3.0

> This report has the names of the files and the kinds and numbers of findings, but not the values that were found. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed. Review the documents themselves before sharing them.

## Documents

| | File | Format | Status | Findings |
| ---: | --- | --- | --- | --- |
| 1 | demo.docx | DOCX | Complete: every check ran | People and identities: 5; Document properties: 8; Comments: 1; Tracked changes: 2; External references: 3; Hidden and easily overlooked content: 2 |
| 2 | demo.odt | ODT | Complete: every check ran | People and identities: 3; Document properties: 6; Comments: 1; Tracked changes: 2; External references: 4; Hidden and easily overlooked content: 2 |
| 3 | demo.pdf | PDF | Complete: every check ran | People and identities: 2; Document properties: 6; Comments: 1; Tracked changes: 1; External references: 1; Embedded objects: 1; Hidden and easily overlooked content: 4 |
| 4 | demo.pptx | PPTX | Complete: every check ran | People and identities: 4; Document properties: 5; Comments: 1; External references: 2; Embedded objects: 1; Hidden and easily overlooked content: 2 |
| 5 | demo.xlsx | XLSX | Complete: every check ran | People and identities: 3; Document properties: 4; Comments: 1; External references: 2; Hidden and easily overlooked content: 1 |

## Findings in all these documents

| Rule | Documents | Items |
| --- | ---: | ---: |
| Last modified by (`odf.meta.creator`) | 1 | 1 |
| Initial creator (`odf.meta.initial_creator`) | 1 | 1 |
| Printed by (`odf.meta.printed_by`) | 1 | 1 |
| Company or organisation (`ooxml.app.company`) | 3 | 3 |
| Manager (`ooxml.app.manager`) | 1 | 1 |
| Author (`ooxml.core.creator`) | 3 | 3 |
| Last modified by (`ooxml.core.last_modified_by`) | 3 | 3 |
| People list (`ooxml.people.list`) | 2 | 4 |
| Author (`pdf.info.author`) | 1 | 1 |
| Author in the XMP metadata (`pdf.xmp.creator`) | 1 | 1 |
| Creation, modification and print dates (`odf.meta.dates`) | 1 | 3 |
| Title, subject and other descriptive metadata (`odf.meta.descriptive`) | 1 | 3 |
| Editing cycles and duration (`odf.meta.editing_statistics`) | 1 | 2 |
| Application and version (`odf.meta.generator`) | 1 | 1 |
| Custom properties (`odf.meta.user_defined`) | 1 | 1 |
| Printer name (`odf.settings.printer_name`) | 1 | 1 |
| Application and version (`ooxml.app.application`) | 3 | 3 |
| Template name (`ooxml.app.template`) | 1 | 1 |
| Total editing time (`ooxml.app.total_editing_time`) | 2 | 2 |
| Creation, modification and print dates (`ooxml.core.dates`) | 3 | 7 |
| Title, subject and other descriptive properties (`ooxml.core.descriptive`) | 3 | 9 |
| Revision number (`ooxml.core.revision`) | 3 | 3 |
| Custom properties (`ooxml.custom.properties`) | 1 | 2 |
| Revision save identifiers (`ooxml.docx.revision_save_ids`) | 1 | 3 |
| Application and version (`pdf.info.application`) | 1 | 2 |
| Custom properties (`pdf.info.custom`) | 1 | 1 |
| Creation and modification dates (`pdf.info.dates`) | 1 | 2 |
| Title, subject and keywords (`pdf.info.descriptive`) | 1 | 3 |
| Editing history in the XMP metadata (`pdf.xmp.history`) | 1 | 2 |
| XMP metadata (`pdf.xmp.properties`) | 1 | 3 |
| Comments (`odf.annotations`) | 1 | 2 |
| Comments (`ooxml.comments`) | 3 | 7 |
| Comments and markings (`pdf.annotations`) | 1 | 1 |
| Change recording is switched on (`odf.settings.record_changes`) | 1 | 1 |
| Tracked changes (`odf.tracked_changes`) | 1 | 2 |
| Change tracking is switched on (`ooxml.docx.track_changes_on`) | 1 | 1 |
| Tracked changes (`ooxml.docx.tracked_changes`) | 1 | 3 |
| Earlier versions in the file (`pdf.earlier_versions`) | 1 | 1 |
| External resources (`odf.links.external_resources`) | 1 | 1 |
| Local or network file paths (`odf.links.file_paths`) | 1 | 2 |
| Hyperlinks (`odf.links.hyperlinks`) | 1 | 1 |
| Template reference (`odf.meta.template`) | 1 | 1 |
| External resources (`ooxml.rels.external_resources`) | 3 | 3 |
| Local or network file paths (`ooxml.rels.file_paths`) | 3 | 3 |
| Hyperlinks (`ooxml.rels.hyperlinks`) | 1 | 1 |
| Hyperlinks (`pdf.links.hyperlinks`) | 1 | 1 |
| Embedded objects and files (`ooxml.embedded.objects`) | 1 | 1 |
| Attached files (`pdf.attachments`) | 1 | 1 |
| Hidden text, paragraphs and sections (`odf.hidden.text`) | 1 | 1 |
| Thumbnail image (`odf.thumbnail`) | 1 | 1 |
| Hidden text (`ooxml.docx.hidden_text`) | 1 | 1 |
| Hidden slides (`ooxml.pptx.hidden_slides`) | 1 | 1 |
| Speaker notes (`ooxml.pptx.speaker_notes`) | 1 | 1 |
| Thumbnail image (`ooxml.thumbnail`) | 1 | 1 |
| Hidden worksheets (`ooxml.xlsx.hidden_sheets`) | 1 | 2 |
| Filled form fields (`pdf.form_fields`) | 1 | 1 |
| Hidden layers (`pdf.hidden_layers`) | 1 | 1 |
| Invisible text (`pdf.invisible_text`) | 1 | 1 |
| Pages without text (`pdf.pages_without_text`) | 1 | 1 |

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
