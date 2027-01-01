// The user interface's own texts. Both languages have the type `Texts`, so the
// type check fails if one of them lacks a text. The Rust side sends reports and
// messages in both languages. The Finnish words that the page shares with the
// saved reports are in one place, crates/core/texts/fi.json.

import { units, words } from "../crates/core/texts/fi.json";
import type { Language } from "./language";
import type { CheckStatus, ReportStatus } from "./types";

/** Texts that index.html shows through `data-text`. */
export interface StaticTexts {
  tagline: string;
  open: string;
  openSeveral: string;
  openFolder: string;
  cancel: string;
  exportReport: string;
  /** The button for the report that is always in English. */
  json: string;
  /** The button for the export without values from the document. */
  summary: string;
  /** What that export does not have, and what it does not prove. */
  summaryNote: string;
  emptyTitle: string;
  dropBefore: string;
  dropAfter: string;
  severalHint: string;
  promise: string;
}

export interface Texts extends StaticTexts {
  language: string;
  waiting: string;
  inspecting: (fileName: string) => string;
  saved: (fileName: string) => string;
  savedSummary: (fileName: string) => string;
  unexpectedError: string;
  disclaimer: string;
  reportStatus: Record<ReportStatus, string>;
  checkStatus: Record<CheckStatus, string>;
  findings: (count: number) => string;
  partly: (found: string) => string;
  instances: (count: number) => string;
  bytes: (count: number) => string;
  units: readonly string[];
  decimalSeparator: string;
  notAvailable: string;
  announcement: (fileName: string, status: string, findings: number) => string;
  format: string;
  size: string;
  status: string;
  checks: string;
  moreEntries: string;
  foundIn: (parts: string) => string;
  nothingFound: string;
  notInspected: string;
  batchTitle: string;
  batchDisclaimer: string;
  inspectingSeveral: string;
  lookingForDocuments: string;
  progress: (number: number, total: number, fileName: string) => string;
  cancelling: string;
  nothingInspected: string;
  cancelled: string;
  batchAnnouncement: (inspected: number, selected: number) => string;
  documents: string;
  selected: string;
  notStarted: string;
  otherFiles: string;
  show: string;
  showAll: string;
  showIncomplete: string;
  showCheck: (check: string) => string;
  filterNote: string;
  nothingToShow: string;
  file: string;
  findingsColumn: string;
  byRule: string;
  items: string;
  rule: string;
  backToList: string;
  openReport: (fileName: string) => string;
}

const en: Texts = {
  tagline: "Local, read-only inspection of document metadata",
  open: "Open document…",
  openSeveral: "Several…",
  openFolder: "Folder…",
  cancel: "Cancel",
  exportReport: "Export report:",
  json: "JSON",
  summary: "Privacy summary",
  summaryNote:
    "The privacy summary has only the kinds and numbers of findings: no names, values or file name. It does not prove that the document is free of personal data.",
  emptyTitle: "Inspect a document before you share it",
  dropBefore: "Drop a DOCX, XLSX, PPTX, ODT or PDF file on this window, or choose",
  dropAfter: "(Ctrl+O).",
  severalHint:
    "You can also choose or drop several files or a folder. Every document gets its own row in the result.",
  promise:
    "The file is opened read-only and never changed. Nothing leaves this computer: the app makes no network requests, and macros, scripts and embedded objects are never run or opened.",
  language: "Language",
  waiting: "Waiting for a file…",
  inspecting: (fileName) => `Inspecting ${fileName}…`,
  saved: (fileName) => `Report saved as ${fileName}.`,
  savedSummary: (fileName) => `Privacy summary saved as ${fileName}.`,
  unexpectedError: "Unexpected error.",
  disclaimer:
    "This inspection lists metadata and structures the app recognises. It is not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed. Review the document itself before sharing it.",
  reportStatus: {
    complete: "Complete: every check ran",
    partial: "Partial: some checks did not run completely",
    unsupported: "Unsupported: nothing was inspected",
    failed: "Failed: the file could not be inspected",
  },
  checkStatus: {
    inspected: "Inspected",
    partial: "Partly inspected",
    not_inspected: "Not inspected",
  },
  findings: (count) => (count === 0 ? "Nothing found" : `${count} ${count === 1 ? "finding" : "findings"}`),
  partly: (found) => `${found} (partly inspected)`,
  instances: (count) => (count === 1 ? "1 instance" : `${count} instances`),
  bytes: (count) => `${count} bytes`,
  units: ["KiB", "MiB", "GiB"],
  decimalSeparator: ".",
  notAvailable: "not available",
  announcement: (fileName, status, findings) =>
    `Inspected ${fileName}: ${status}, ${findings === 0 ? "no findings" : `${findings} ${findings === 1 ? "finding" : "findings"}`}.`,
  format: "Format",
  size: "Size",
  status: "Status",
  checks: "Checks",
  moreEntries: "More entries are not listed.",
  foundIn: (parts) => `Found in ${parts}`,
  nothingFound: "None of the checks found anything. See the list of what is not inspected below.",
  notInspected: "Not inspected by this version",
  batchTitle: "Several documents",
  batchDisclaimer:
    "The list and its exports have the names of the files and the kinds and numbers of findings, but not the values that were found. They are not a guarantee that a document is anonymous or free of personal data: visible text, images and embedded files are not analysed.",
  inspectingSeveral: "Inspecting documents…",
  lookingForDocuments: "Looking for documents…",
  progress: (number, total, fileName) => `Document ${number} of ${total}: ${fileName}`,
  cancelling: "Stopping after this document…",
  nothingInspected: "Nothing was inspected.",
  cancelled: "The inspection was cancelled before every document was inspected.",
  batchAnnouncement: (inspected, selected) =>
    `Inspected ${inspected} of ${selected} ${selected === 1 ? "document" : "documents"}, completely or partly.`,
  documents: "Documents",
  selected: "Documents chosen",
  notStarted: "Not started",
  otherFiles: "Other files in the folders, not inspected",
  show: "Show",
  showAll: "All documents",
  showIncomplete: "Not inspected completely",
  showCheck: (check) => `Findings: ${check}`,
  filterNote: "Documents in which this check did not run completely are in the list too, because they may have findings.",
  nothingToShow: "No documents.",
  file: "File",
  findingsColumn: "Findings",
  byRule: "Findings in all these documents",
  items: "Items",
  rule: "Finding",
  backToList: "Back to the list",
  openReport: (fileName) => `Open the report of ${fileName}`,
};

const fi: Texts = {
  tagline: "Näyttää metatiedot, ei muuta asiakirjaa",
  open: "Avaa asiakirja…",
  openSeveral: "Useita…",
  openFolder: "Kansio…",
  cancel: "Keskeytä",
  exportReport: "Tallenna raportti:",
  json: "JSON (englanniksi)",
  summary: "Tietosuojayhteenveto",
  summaryNote:
    "Tietosuojayhteenvedossa on vain havaintojen lajit ja määrät, ei nimiä, arvoja eikä tiedoston nimeä. Se ei todista, ettei asiakirjassa ole henkilötietoja.",
  emptyTitle: "Tarkista asiakirja, ennen kuin jaat sen",
  dropBefore: "Pudota DOCX-, XLSX-, PPTX-, ODT- tai PDF-tiedosto tähän ikkunaan tai valitse",
  dropAfter: "(Ctrl+O).",
  severalHint:
    "Voit myös valita tai pudottaa useita tiedostoja tai kansion. Jokainen asiakirja saa tuloksessa oman rivinsä.",
  promise:
    "Tiedosto vain luetaan, eikä sitä muuteta koskaan. Mitään ei lähde tältä tietokoneelta: sovellus ei käytä verkkoa. Makroja, komentosarjoja ja upotettuja objekteja ei avata eikä suoriteta koskaan.",
  language: "Kieli",
  waiting: "Valitse tiedosto…",
  inspecting: (fileName) => `Tarkistetaan tiedostoa ${fileName}…`,
  saved: (fileName) => `Raportti on tallennettu nimellä ${fileName}.`,
  savedSummary: (fileName) => `Tietosuojayhteenveto on tallennettu nimellä ${fileName}.`,
  unexpectedError: "Odottamaton virhe.",
  disclaimer:
    "Tarkistus luettelee ne metatiedot ja rakenteet, jotka sovellus tunnistaa. Se ei takaa, että asiakirja on nimetön tai ettei siinä ole henkilötietoja: näkyvää tekstiä, kuvia ja upotettuja tiedostoja ei tutkita. Käy itse asiakirja läpi, ennen kuin jaat sen.",
  reportStatus: words.report_status,
  checkStatus: words.check_status,
  findings: (count) => (count === 0 ? "Ei havaintoja" : `${count} ${count === 1 ? "havainto" : "havaintoa"}`),
  partly: (found) => `${found} (osittain tarkistettu)`,
  instances: (count) => (count === 1 ? "1 kohta" : `${count} kohtaa`),
  bytes: (count) => `${count} ${count === 1 ? words.byte : words.bytes}`,
  units,
  decimalSeparator: ",",
  notAvailable: "ei saatavilla",
  announcement: (fileName, status, findings) =>
    `${fileName} on tarkistettu. ${status}, ${findings === 0 ? "ei havaintoja" : `${findings} ${findings === 1 ? "havainto" : "havaintoa"}`}.`,
  format: words.format,
  size: words.size,
  status: words.status,
  checks: words.checks,
  moreEntries: words.more_entries,
  foundIn: (parts) => words.found_in + parts,
  nothingFound: "Tarkistuksissa ei löytynyt mitään. Alla on luettelo siitä, mitä ei tarkisteta.",
  notInspected: words.not_inspected,
  batchTitle: "Useita asiakirjoja",
  batchDisclaimer:
    "Luettelossa ja siitä tallennetuissa raporteissa ovat tiedostojen nimet sekä havaintojen lajit ja määrät, mutta ei löydettyjä arvoja. Ne eivät takaa, että asiakirja on nimetön tai ettei siinä ole henkilötietoja: näkyvää tekstiä, kuvia ja upotettuja tiedostoja ei tutkita.",
  inspectingSeveral: "Tarkistetaan asiakirjoja…",
  lookingForDocuments: "Etsitään asiakirjoja…",
  progress: (number, total, fileName) => `Asiakirja ${number}/${total}: ${fileName}`,
  cancelling: "Keskeytetään tämän asiakirjan jälkeen…",
  nothingInspected: "Mitään ei tarkistettu.",
  cancelled: words.batch.cancelled,
  batchAnnouncement: (inspected, selected) => `Kokonaan tai osittain tarkistettu ${inspected}/${selected} asiakirjaa.`,
  documents: words.batch.documents,
  selected: words.batch.selected,
  notStarted: words.batch.not_started,
  otherFiles: words.batch.other_files,
  show: "Näytä",
  showAll: "Kaikki asiakirjat",
  showIncomplete: "Ei tarkistettu kokonaan",
  showCheck: (check) => `Havainnot: ${check}`,
  filterNote: "Luettelossa ovat myös asiakirjat, joissa tämä tarkistus jäi kesken, koska niissä voi olla havaintoja.",
  nothingToShow: words.batch.nothing_to_show,
  file: words.batch.file,
  findingsColumn: words.findings,
  byRule: words.batch.by_rule,
  items: words.batch.items,
  rule: "Havainto",
  backToList: "Takaisin luetteloon",
  openReport: (fileName) => `Avaa raportti: ${fileName}`,
};

export const TEXTS: Record<Language, Texts> = { en, fi };
