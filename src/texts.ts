// The user interface's own texts. Both languages have the type `Texts`, so the
// type check fails if one of them lacks a text. What the report says is
// translated in finnish-report.ts.

import type { Language } from "./language";
import type { CheckStatus, ReportStatus } from "./types";

/** Texts that index.html shows through `data-text`. */
export interface StaticTexts {
  tagline: string;
  open: string;
  exportReport: string;
  emptyTitle: string;
  dropBefore: string;
  dropAfter: string;
  promise: string;
}

export interface Texts extends StaticTexts {
  language: string;
  waiting: string;
  inspecting: (fileName: string) => string;
  saved: (fileName: string) => string;
  unexpectedError: string;
  disclaimer: string;
  reportStatus: Record<ReportStatus, string>;
  checkStatus: Record<CheckStatus, string>;
  findings: (count: number) => string;
  partly: (found: string) => string;
  instances: (count: number) => string;
  bytes: (count: number) => string;
  units: readonly [string, string, string];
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
}

const en: Texts = {
  tagline: "Local, read-only inspection of document metadata",
  open: "Open document…",
  exportReport: "Export report:",
  emptyTitle: "Inspect a document before you share it",
  dropBefore: "Drop a DOCX, XLSX, PPTX or ODT file on this window, or choose",
  dropAfter: "(Ctrl+O).",
  promise:
    "The file is opened read-only and never changed. Nothing leaves this computer: the app makes no network requests, and macros, scripts and embedded objects are never run or opened.",
  language: "Language",
  waiting: "Waiting for a file…",
  inspecting: (fileName) => `Inspecting ${fileName}…`,
  saved: (fileName) => `Report saved as ${fileName}.`,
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
};

const fi: Texts = {
  tagline: "Näyttää metatiedot, ei muuta asiakirjaa",
  open: "Avaa asiakirja…",
  exportReport: "Tallenna raportti (englanniksi):",
  emptyTitle: "Tarkista asiakirja, ennen kuin jaat sen",
  dropBefore: "Pudota DOCX-, XLSX-, PPTX- tai ODT-tiedosto tähän ikkunaan tai valitse",
  dropAfter: "(Ctrl+O).",
  promise:
    "Tiedosto vain luetaan, eikä sitä muuteta koskaan. Mitään ei lähde tältä tietokoneelta: sovellus ei käytä verkkoa. Makroja, komentosarjoja ja upotettuja objekteja ei avata eikä suoriteta koskaan.",
  language: "Kieli",
  waiting: "Valitse tiedosto…",
  inspecting: (fileName) => `Tarkistetaan tiedostoa ${fileName}…`,
  saved: (fileName) => `Raportti on tallennettu nimellä ${fileName}.`,
  unexpectedError: "Odottamaton virhe.",
  disclaimer:
    "Tarkistus luettelee ne metatiedot ja rakenteet, jotka sovellus tunnistaa. Se ei takaa, että asiakirja on nimetön tai ettei siinä ole henkilötietoja: näkyvää tekstiä, kuvia ja upotettuja tiedostoja ei tutkita. Käy itse asiakirja läpi, ennen kuin jaat sen.",
  reportStatus: {
    complete: "Valmis: kaikki tarkistukset tehtiin",
    partial: "Osittainen: osa tarkistuksista jäi kesken",
    unsupported: "Ei tuettu: mitään ei tarkistettu",
    failed: "Epäonnistui: tiedostoa ei voitu tarkistaa",
  },
  checkStatus: {
    inspected: "Tarkistettu",
    partial: "Osittain tarkistettu",
    not_inspected: "Ei tarkistettu",
  },
  findings: (count) => (count === 0 ? "Ei havaintoja" : `${count} ${count === 1 ? "havainto" : "havaintoa"}`),
  partly: (found) => `${found} (osittain tarkistettu)`,
  instances: (count) => (count === 1 ? "1 kohta" : `${count} kohtaa`),
  bytes: (count) => (count === 1 ? "1 tavu" : `${count} tavua`),
  units: ["kt", "Mt", "Gt"],
  decimalSeparator: ",",
  notAvailable: "ei saatavilla",
  announcement: (fileName, status, findings) =>
    `${fileName} on tarkistettu. ${status}, ${findings === 0 ? "ei havaintoja" : `${findings} ${findings === 1 ? "havainto" : "havaintoa"}`}.`,
  format: "Tiedostomuoto",
  size: "Koko",
  status: "Tila",
  checks: "Tarkistukset",
  moreEntries: "Luettelo on lyhennetty, eikä kaikkia kohtia näytetä.",
  foundIn: (parts) => `Löytöpaikka: ${parts}`,
  nothingFound: "Tarkistuksissa ei löytynyt mitään. Alla on luettelo siitä, mitä ei tarkisteta.",
  notInspected: "Mitä tämä versio ei tarkista",
};

export const TEXTS: Record<Language, Texts> = { en, fi };
