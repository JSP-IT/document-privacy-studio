# Clean material before sharing

[Suomeksi](fi/safe-sharing.md)

Document Privacy Studio shows what an office document or a PDF reveals besides its visible content. It changes nothing.
[Local Redact Studio](https://github.com/JSP-IT/local-redact-studio) covers places in images, text and PDF files, and saves a
copy. They are separate applications, and you can use either one alone. Both work on your computer only.

| Material | Application |
| --- | --- |
| Word, Excel, PowerPoint and OpenDocument text files | Document Privacy Studio |
| PDF files | Document Privacy Studio to inspect them, Local Redact Studio (0.4.0 and newer) to cover places in them |
| PNG and JPEG images, logs and other plain text | Local Redact Studio |
| Text in scanned pages, audio and video | Neither |

## In this order

1. **Redact images and logs first,** before you put them in the document. Document Privacy Studio does not look inside images.
   A box drawn over a picture in an office application hides nothing: the picture is still in the file. A picture that was
   cropped there can still have its cropped parts.
2. **Finish the document.** Accept or reject the tracked changes and delete the comments.
3. **Inspect the document** and go through the findings.
4. **Remove what should not be there** in the office application, for example with its own document inspector.
5. **Inspect the saved file again.** The report has the SHA-256 of the file, so you can tell which version it describes.
6. **Read the document yourself,** and share exactly that file.

## What neither application does

- They do not find names, customer numbers or other personal data in the visible text of a document.
- They do not read text in images, or metadata of images that are inside a document.
- They do not change a PDF file itself. Make the PDF again from the cleaned document and inspect the new file, or cover places in it
  with Local Redact Studio. Every page of its copy is a picture, so nothing is left under the covered places.
- They do not notice text under a black box that was drawn in another program. The text can usually still be copied from the file:
  try to select and copy it in your PDF reader.
- They do not open links, embedded files or macros, and they do not connect to anything or to each other. You move the files.
- They do not promise that the result is anonymous. An empty list of findings means only that the known places were empty.

## The report

- A report contains the names, addresses and paths that it found. Do not send it along with the cleaned document.
- If somebody needs the report, you can redact it in Local Redact Studio, because the HTML, Markdown and JSON reports are plain
  text. Add the names as patterns there, because only email addresses and the like are proposed without them.
- The report of several documents has the names of the files but not the values that were found. A file name can tell about a
  person too.
- If somebody only needs to know that the document was inspected, give them the privacy summary.

## The privacy summary

The privacy summary has the kinds and numbers of findings: for example that there were two comments, but not who wrote them
or what they say. It has no name, value, path or hash, and not even the file name of the document. It does not prove that the
document is free of personal data.

You can take it to [Security Audit Toolkit](https://github.com/JSP-IT/security-audit-toolkit) as supporting evidence. You need
a version after 0.2.1.

1. Inspect the document that you are going to share, and choose **Privacy summary** in the toolbar. In the command-line tool it
   is `--format summary`.
2. Keep the suggested file name, `privacy-summary.json`, or choose another one that does not tell about the document. Security
   Audit Toolkit sees the name of the file.
3. Look at the file if you want to be sure: it is short, and plain text.
4. Import the file on the **Imports** page of Security Audit Toolkit.
5. Write there yourself which document it is about, if that can be told. The summary does not say it.

The summary of several documents is another kind of file, and Security Audit Toolkit does not import it. Open the documents one
at a time from the list and save the summary of each.

Nothing is sent by itself: the applications do not connect to each other, and you move the file.

What to look for in images, PDF pages and logs is in the
[guide of Local Redact Studio](https://github.com/JSP-IT/local-redact-studio/blob/main/docs/safe-sharing.md).
