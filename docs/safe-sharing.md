# Clean material before sharing

[Suomeksi](fi/safe-sharing.md)

Document Privacy Studio shows what an office document reveals besides its visible content. It changes nothing.
[Local Redact Studio](https://github.com/JSP-IT/local-redact-studio) covers areas of images and places in text, and saves a
copy. They are separate applications, and you can use either one alone. Both work on your computer only.

| Material | Application |
| --- | --- |
| Word, Excel, PowerPoint and OpenDocument text files | Document Privacy Studio |
| PNG and JPEG images, logs and other plain text | Local Redact Studio |
| PDF files, scanned ones too, audio and video | Neither |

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
- They do not open PDF files. If you make a PDF, make it from the cleaned document and check its properties in your PDF reader.
- They do not open links, embedded files or macros, and they do not connect to anything or to each other. You move the files.
- They do not promise that the result is anonymous. An empty list of findings means only that the known places were empty.

## The report

- A report contains the names, addresses and paths that it found. Do not send it along with the cleaned document.
- If somebody needs the report, you can redact it in Local Redact Studio, because the HTML, Markdown and JSON reports are plain
  text. Add the names as patterns there, because only email addresses and the like are proposed without them.
- If you use [Security Audit Toolkit](https://github.com/JSP-IT/security-audit-toolkit), you can add a report to it as evidence.

What to look for in images and logs is in the
[guide of Local Redact Studio](https://github.com/JSP-IT/local-redact-studio/blob/main/docs/safe-sharing.md).
