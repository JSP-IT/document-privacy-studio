// The report in Finnish. The report itself is always in English, because its
// JSON form is a versioned format; here its texts are translated for display by
// rule id, check id or the English text. tests/language.test.ts reads the Rust
// sources and fails if a text is missing here.
//
// Labels and values can also come from the document. Which ones are the app's
// own depends on the rule (see `translateItem`), so that a name such as
// "Comments" in a document is shown as it is.

import type { CheckId, Finding, Item, Report } from "./types";
import { TEXTS } from "./texts";

export const CHECKS: Record<CheckId, string> = {
  people: "Henkilöt ja tunnisteet",
  properties: "Asiakirjan ominaisuudet",
  comments: "Kommentit",
  tracked_changes: "Jäljitetyt muutokset",
  external_references: "Viittaukset asiakirjan ulkopuolelle",
  embedded_objects: "Upotetut objektit",
  macros: "Makrot ja komentosarjat",
  hidden_content: "Piilotettu ja helposti huomaamatta jäävä sisältö",
  archive: "Tiedostopaketin rakenne",
};

export const NOT_INSPECTED: Record<string, string> = {
  body_text: "Näkyvästä tekstistä ei etsitä nimiä, sähköpostiosoitteita, numeroita eikä muita henkilötietoja.",
  image_metadata:
    "Asiakirjan kuvia ei avata, joten niiden omia metatietoja (EXIF-tietoja, sijaintia, kameran tietoja ja muokkaushistoriaa) ei tarkisteta.",
  embedded_object_contents:
    "Upotetut objektit ja liitetiedostot luetellaan, mutta niitä ei avata, suoriteta eikä tulkita. Niiden omia metatietoja ei tarkisteta.",
  macro_code: "Makroista ja komentosarjoista kerrotaan vain, että niitä on. Niiden koodia ei lueta, suoriteta eikä tutkita.",
  binary_parts:
    "Binaariset osat (tulostinasetukset, vanhanmuotoiset binaaritiedot ja fontit) enintään luetellaan. Niiden sisältöä ei tulkita.",
  encrypted_documents:
    "Salasanalla suojattua asiakirjaa ei voi tarkistaa ilman salasanaa, eikä tämä sovellus kysy sitä koskaan.",
  cached_values:
    "Välimuistiin tallennettuja arvoja (esimerkiksi linkitetyistä työkirjoista tai pivot-taulukoista kopioituja lukuja) ei tutkita.",
};

/** Title and explanation by rule id. */
export const RULES: Record<string, readonly [title: string, explanation: string]> = {
  // Office Open XML (DOCX, XLSX, PPTX)
  "ooxml.core.creator": [
    "Tekijä",
    "Asiakirjan ominaisuuksien tekijäkenttä. Office-sovellukset täyttävät sen yleensä tiedoston luojan käyttäjänimellä tai tilin nimellä, ja se säilyy, kun tiedosto kopioidaan tai sitä käytetään mallina.",
  ],
  "ooxml.core.last_modified_by": [
    "Viimeisin muokkaaja",
    "Asiakirjan viimeksi tallentaneen henkilön nimi. Se päivittyy jokaisella tallennuksella ja voi olla eri kuin tekijä.",
  ],
  "ooxml.app.company": [
    "Yritys tai organisaatio",
    "Asiakirjan laajennetuissa ominaisuuksissa oleva organisaation nimi. Se tulee yleensä sovelluksen tai käyttöjärjestelmän rekisteröintitiedoista.",
  ],
  "ooxml.app.manager": [
    "Esimies",
    "Asiakirjan laajennetuissa ominaisuuksissa oleva esimiehen nimi. Se on mukana vain, jos joku tai jokin malli on lisännyt sen.",
  ],
  "ooxml.people.list": [
    "Henkilöluettelo",
    "Luettelo henkilöistä, jota sovellus pitää kommentteja ja jäljitettyjä muutoksia varten. Näyttönimen lisäksi siinä voi olla tilin tunniste, esimerkiksi sähköpostiosoite tai hakemistotunnus.",
  ],
  "ooxml.digital_signatures": [
    "Digitaalisen allekirjoituksen osat",
    "Asiakirjassa on digitaalisen allekirjoituksen osia. Allekirjoitus sisältää yleensä allekirjoittajan varmenteen, josta henkilö tai organisaatio voidaan tunnistaa.",
  ],
  "ooxml.core.dates": [
    "Luonti-, muokkaus- ja tulostusajat",
    "Asiakirjan ominaisuuksien aikaleimat. Sovellus asettaa ne, ja niistä voi päätellä, milloin ja millä aikavyöhykkeellä asiakirjaa on käsitelty.",
  ],
  "ooxml.core.revision": [
    "Versionumero",
    "Laskuri, jota jotkin sovellukset kasvattavat jokaisella tallennuksella. Se antaa viitteen siitä, miten usein asiakirjaa on muokattu.",
  ],
  "ooxml.core.descriptive": [
    "Otsikko, aihe ja muut kuvailutiedot",
    "Kuvailutietoja, kuten otsikko, aihe, avainsanat, luokka ja tila. Ne eivät näy asiakirjan tekstissä, ja ne ovat voineet periytyä mallista tai tiedoston vanhemmasta versiosta.",
  ],
  "ooxml.app.application": [
    "Sovellus ja sen versio",
    "Sovellus, jolla asiakirja on viimeksi tallennettu, ja usein myös sen tarkka versio.",
  ],
  "ooxml.app.template": [
    "Mallin nimi",
    "Sen mallin nimi, johon asiakirja perustuu. Nimi voi viitata organisaation sisäisiin malleihin.",
  ],
  "ooxml.app.total_editing_time": [
    "Muokkausaika yhteensä",
    "Sovelluksen kirjaama aika minuutteina, jonka asiakirja on ollut avoinna muokkausta varten.",
  ],
  "ooxml.custom.properties": [
    "Mukautetut ominaisuudet",
    "Ihmisten, mallien, apuohjelmien tai asiakirjanhallintajärjestelmien lisäämiä ominaisuuksia. Niissä voi olla luottamuksellisuusmerkintöjä, organisaation tai sivuston tunnisteita, asianumeroita tai muita sisäisiä tietoja.",
  ],
  "ooxml.docx.revision_save_ids": [
    "Muokkauskertojen tunnisteet",
    "Satunnaisia tunnisteita, jotka Word kirjaa jokaisesta muokkauskerrasta. Niissä ei ole nimiä, mutta niistä voi päätellä, onko kahdella asiakirjalla yhteistä muokkaushistoriaa.",
  ],
  "ooxml.printer_settings": [
    "Tulostinasetukset",
    "Asiakirjan mukana tallennetut binaariset tulostinasetukset. Niissä on yleensä viimeksi käytetyn tulostimen nimi. Tämä sovellus ei tulkitse niitä.",
  ],
  "ooxml.comments": [
    "Kommentit",
    "Asiakirjaan liitetyt kommentit ja niiden kirjoittajat. Kommentit jäävät helposti huomaamatta, kun asiakirja jaetaan, varsinkin jos niiden näyttäminen on pois käytöstä.",
  ],
  "ooxml.docx.tracked_changes": [
    "Jäljitetyt muutokset",
    "Muutosten jäljityksellä kirjattuja lisäyksiä, poistoja, siirtoja ja muotoilumuutoksia, joita ei ole hyväksytty eikä hylätty. Poistettu teksti on yhä tiedostossa, samoin jokaisen muutoksen tekijä ja aika.",
  ],
  "ooxml.docx.track_changes_on": [
    "Muutosten jäljitys on käytössä",
    "Asiakirja on asetettu kirjaamaan muutokset. Tulevat muokkaukset tallentuvat jäljitettyinä muutoksina ja muokkaajan nimellä.",
  ],
  "ooxml.xlsx.revision_log": [
    "Jaetun työkirjan muutoshistoria",
    "Vanhan jaetun työkirjan toiminnon muutosloki. Siihen on kirjattu muutokset ja niiden tekijöiden nimet.",
  ],
  "ooxml.rels.hyperlinks": [
    "Linkit",
    "Linkkejä ulkoisiin osoitteisiin. Useimmiten ne ovat osa näkyvää sisältöä, mutta osoitteissa voi olla seurantatunnisteita, sisäisiä osoitteita tai tiedostopolkuja.",
  ],
  "ooxml.rels.external_resources": [
    "Ulkoiset resurssit",
    "Muita viittauksia asiakirjan ulkopuolelle kuin linkkejä: liitettyjä malleja, linkitettyjä kuvia ja objekteja tai muita työkirjoja. Sovellus voi ottaa yhteyden näihin paikkoihin, kun asiakirja avataan.",
  ],
  "ooxml.rels.file_paths": [
    "Paikalliset polut ja verkkopolut",
    "Viittauksia paikalliselle levylle, verkkolevylle tai file-osoitteeseen. Tällaisissa poluissa on usein käyttäjänimiä, kansiorakenteita tai palvelinten nimiä.",
  ],
  "ooxml.app.hyperlink_base": [
    "Linkkien perusosoite",
    "Osoite, jonka perusteella asiakirjan suhteelliset linkit tulkitaan.",
  ],
  "ooxml.embedded.objects": [
    "Upotetut objektit ja tiedostot",
    "Muita tiedostoja asiakirjan sisällä, esimerkiksi OLE-objekteja, esitykseen upotettuja taulukoita tai liitettyjä paketteja. Niillä voi olla omaa sisältöä ja omia metatietoja, joita tämä sovellus ei avaa.",
  ],
  "ooxml.macros.vba_project": [
    "VBA-makroprojekti",
    "Asiakirjassa on VBA-projekti. Makrokoodissa voi olla omia tekijöiden nimiä ja tiedostopolkuja. Siitä kerrotaan vain, että se on olemassa. Koodia ei lueta eikä suoriteta.",
  ],
  "ooxml.macros.macro_enabled_type": [
    "Makrot salliva tiedostomuoto",
    "Asiakirjan tiedostomuoto sallii makrot, kuten .docm, .xlsm tai .pptm.",
  ],
  "ooxml.macros.excel4_macro_sheets": [
    "Excel 4.0 -makrotaulukot",
    "Työkirjassa on Excel 4.0:n (XLM) makrotaulukoita, jotka ovat vanha makromuoto. Niistä kerrotaan vain, että ne ovat olemassa.",
  ],
  "ooxml.macros.activex_controls": [
    "ActiveX-komponentit",
    "Asiakirjassa on ActiveX-komponentteja. Ne voivat suorittaa koodia, jos ne sallitaan. Niistä kerrotaan vain, että ne ovat olemassa.",
  ],
  "ooxml.xlsx.hidden_sheets": [
    "Piilotetut taulukot",
    "Taulukoita, jotka on piilotettu tavallisesti tai niin, ettei Excel tarjoa niitä näytettäviksi. Niiden sisältö on kokonaan tiedostossa, ja ne voi palauttaa näkyviin.",
  ],
  "ooxml.pptx.hidden_slides": [
    "Piilotetut diat",
    "Dioja, jotka ohitetaan diaesityksessä mutta jotka ovat kokonaan tiedostossa.",
  ],
  "ooxml.pptx.speaker_notes": [
    "Puhujan muistiinpanot",
    "Dioja, joissa on muistiinpanoja. Ne eivät näy esityksen aikana, mutta kulkevat tiedoston mukana.",
  ],
  "ooxml.docx.hidden_text": [
    "Piilotettu teksti",
    "Piilotetuksi muotoiltua tekstiä. Teksti on tiedostossa, ja sen saa näkyviin näyttöasetusta muuttamalla.",
  ],
  "ooxml.thumbnail": [
    "Pikkukuva",
    "Ensimmäisen sivun tai dian esikatselukuva, joka on tallennettu asiakirjan viimeisen tallennuksen yhteydessä. Se ei välttämättä vastaa nykyistä sisältöä.",
  ],
  "ooxml.custom_xml_parts": [
    "Mukautetut XML-tiedot",
    "Mukautettuja XML-osia, joita mallit, asiakirjanhallintajärjestelmät ja sisältöohjausobjektit käyttävät. Niissä voi olla tietoja, jotka eivät näy asiakirjassa.",
  ],

  // OpenDocument text (ODT)
  "odf.meta.initial_creator": [
    "Alkuperäinen tekijä",
    "Asiakirjan luoneen henkilön nimi. Sovellus on ottanut sen käyttäjän asetuksista.",
  ],
  "odf.meta.creator": ["Viimeisin muokkaaja", "Asiakirjan viimeksi tallentaneen henkilön nimi."],
  "odf.meta.printed_by": ["Tulostaja", "Asiakirjan viimeksi tulostaneen henkilön nimi."],
  "odf.digital_signatures": [
    "Digitaaliset allekirjoitukset",
    "Asiakirjassa on digitaalisia allekirjoituksia. Allekirjoitus sisältää yleensä allekirjoittajan varmenteen, josta henkilö tai organisaatio voidaan tunnistaa.",
  ],
  "odf.meta.dates": [
    "Luonti-, muokkaus- ja tulostusajat",
    "Asiakirjan metatietojen aikaleimat, jotka sovellus on asettanut.",
  ],
  "odf.meta.editing_statistics": [
    "Muokkauskerrat ja muokkausaika",
    "Sovelluksen kirjaama tieto siitä, montako kertaa asiakirja on tallennettu ja kauanko sitä on muokattu.",
  ],
  "odf.meta.generator": [
    "Sovellus ja sen versio",
    "Sovellus, jolla asiakirja on viimeksi tallennettu, ja yleensä myös sen tarkka versio ja käyttöjärjestelmä.",
  ],
  "odf.meta.descriptive": [
    "Otsikko, aihe ja muut kuvailutiedot",
    "Kuvailutietoja, kuten otsikko, aihe, kuvaus, avainsanat ja kieli. Ne eivät näy asiakirjan tekstissä, ja ne ovat voineet periytyä mallista.",
  ],
  "odf.meta.user_defined": [
    "Mukautetut ominaisuudet",
    "Ihmisten, mallien tai laajennusten lisäämiä omia metatietokenttiä.",
  ],
  "odf.settings.printer_name": [
    "Tulostimen nimi",
    "Asiakirjan asetuksiin tallennettu asiakirjalle valitun tulostimen nimi.",
  ],
  "odf.annotations": ["Kommentit", "Asiakirjan kommentit (huomautukset), niiden kirjoittajat ja päiväykset."],
  "odf.tracked_changes": [
    "Jäljitetyt muutokset",
    "Kirjattuja lisäyksiä, poistoja ja muotoilumuutoksia, joita ei ole hyväksytty eikä hylätty. Poistettu teksti on yhä tiedostossa, samoin jokaisen muutoksen tekijä ja aika.",
  ],
  "odf.settings.record_changes": [
    "Muutosten jäljitys on käytössä",
    "Asiakirja on asetettu kirjaamaan muutokset. Tulevat muokkaukset tallentuvat muokkaajan nimellä.",
  ],
  "odf.links.hyperlinks": [
    "Linkit",
    "Tekstissä olevia linkkejä ulkoisiin osoitteisiin. Osoitteissa voi olla seurantatunnisteita, sisäisiä osoitteita tai tiedostopolkuja.",
  ],
  "odf.links.external_resources": [
    "Ulkoiset resurssit",
    "Linkitettyjä kuvia, objekteja, osia tai malleja, jotka ovat asiakirjan ulkopuolella. Sovellus voi ladata ne, kun asiakirja avataan.",
  ],
  "odf.links.file_paths": [
    "Paikalliset polut ja verkkopolut",
    "Viittauksia paikalliselle levylle, verkkolevylle, file-osoitteeseen tai paikkaan, joka määräytyy asiakirjan tallennuspaikan mukaan. Tällaisissa poluissa on usein käyttäjänimiä tai kansiorakenteita.",
  ],
  "odf.meta.template": [
    "Viittaus malliin",
    "Viittaus malliin, josta asiakirja on luotu. Usein se on polku tekijän tietokoneella tai verkossa.",
  ],
  "odf.embedded.objects": [
    "Upotetut objektit",
    "Asiakirjan sisällä olevia objekteja (kaavioita, kaavoja, muita asiakirjoja tai OLE-objekteja). Niillä voi olla omaa sisältöä ja omia metatietoja, joita tämä sovellus ei avaa.",
  ],
  "odf.macros.basic": [
    "Basic-makrokirjastot",
    "Asiakirjassa on Basic-makrokirjastoja. Niistä kerrotaan vain, että ne ovat olemassa. Koodia ei lueta eikä suoriteta.",
  ],
  "odf.macros.scripts": [
    "Komentosarjat",
    "Asiakirjassa on komentosarjoja (esimerkiksi JavaScript, BeanShell tai Python). Niistä kerrotaan vain, että ne ovat olemassa. Koodia ei lueta eikä suoriteta.",
  ],
  "odf.macros.event_listeners": [
    "Tapahtumiin sidotut makrot",
    "Kohtia, joissa makro tai komentosarja on sidottu tapahtumaan, kuten asiakirjan avaamiseen tai painikkeen napsautukseen.",
  ],
  "odf.hidden.text": [
    "Piilotettu teksti, kappaleet ja osat",
    "Tekstiä, kappaleita tai osia, jotka on piilotettu tai jotka näkyvät vain tietyllä ehdolla. Niiden sisältö on tiedostossa.",
  ],
  "odf.thumbnail": [
    "Pikkukuva",
    "Ensimmäisen sivun esikatselukuva, joka on tallennettu asiakirjan viimeisen tallennuksen yhteydessä. Se ei välttämättä vastaa nykyistä sisältöä.",
  ],

  // Archive structure (all formats)
  "archive.unsafe_entry_names": [
    "Vaaralliset tiedostonimet paketissa",
    "Paketin tiedostoja, joiden nimi on absoluuttinen polku tai sisältää `..`-osia, asematunnuksia, kenoviivoja tai ohjausmerkkejä. Office-sovellukset eivät tee tällaisia nimiä. Näitä tiedostoja ei luettu.",
  ],
  "archive.duplicate_entry_names": [
    "Samannimiset tiedostot paketissa",
    "Paketissa on sama tiedostonimi useammin kuin kerran. Eri ohjelmat voivat lukea niistä eri version, joten näitä tiedostoja ei luettu.",
  ],
  "archive.encrypted_entries": [
    "Salatut tiedostot paketissa",
    "ZIP-paketin tasolla salattuja tiedostoja. Office-sovellukset eivät tee tällaisia. Tiedostoja ei luettu.",
  ],
};

export const FORMATS: Record<string, string> = {
  Unknown: "Tuntematon",
  "Compound file (legacy Office or encrypted document)": "Vanhanmuotoinen Office-tiedosto tai salattu asiakirja",
  "PDF document": "PDF-tiedosto",
  "ZIP archive": "ZIP-paketti",
  "Office Open XML package": "Office-tiedosto",
  "Word document": "Word-asiakirja",
  "Word template": "Word-malli",
  "Word macro-enabled document": "Word-asiakirja, joka sallii makrot",
  "Word macro-enabled template": "Word-malli, joka sallii makrot",
  "Excel workbook": "Excel-työkirja",
  "Excel template": "Excel-malli",
  "Excel macro-enabled workbook": "Excel-työkirja, joka sallii makrot",
  "Excel macro-enabled template": "Excel-malli, joka sallii makrot",
  "Excel add-in": "Excel-apuohjelma",
  "Excel binary workbook (.xlsb)": "Excelin binaarinen työkirja (.xlsb)",
  "PowerPoint presentation": "PowerPoint-esitys",
  "PowerPoint slide show": "PowerPoint-diaesitys",
  "PowerPoint template": "PowerPoint-malli",
  "PowerPoint macro-enabled presentation": "PowerPoint-esitys, joka sallii makrot",
  "PowerPoint macro-enabled slide show": "PowerPoint-diaesitys, joka sallii makrot",
  "PowerPoint macro-enabled template": "PowerPoint-malli, joka sallii makrot",
  "Visio drawing": "Visio-piirustus",
  "Visio macro-enabled drawing": "Visio-piirustus, joka sallii makrot",
  "OpenDocument package": "OpenDocument-tiedosto",
  "OpenDocument text": "OpenDocument-teksti",
  "OpenDocument text template": "OpenDocument-tekstimalli",
  "OpenDocument spreadsheet (.ods)": "OpenDocument-laskentataulukko (.ods)",
  "OpenDocument presentation (.odp)": "OpenDocument-esitys (.odp)",
  "OpenDocument drawing (.odg)": "OpenDocument-piirros (.odg)",
  "OpenDocument master document (.odm)": "OpenDocument-perusasiakirja (.odm)",
  "OpenDocument formula (.odf)": "OpenDocument-kaava (.odf)",
};

/** Labels and values that the app gives to the details of a finding. `{x}` stands for any text, which stays as it is. */
export const ITEMS: Record<string, string> = {
  "(no name)": "(ei nimeä)",
  // Properties
  Created: "Luotu",
  Modified: "Muokattu",
  "Last printed": "Viimeksi tulostettu",
  Title: "Otsikko",
  Subject: "Aihe",
  Keywords: "Avainsanat",
  Description: "Kuvaus",
  Category: "Luokka",
  Status: "Tila",
  Identifier: "Tunniste",
  Language: "Kieli",
  Version: "Versio",
  "Editing cycles": "Muokkauskertoja",
  "Editing duration": "Muokkausaika",
  "{n} minutes": "{n} minuuttia",
  on: "käytössä",
  // People
  "name only": "pelkkä nimi",
  // Comments and changes
  "1 comment": "1 kommentti",
  "{n} comments": "{n} kommenttia",
  "1 change": "1 muutos",
  "{n} changes": "{n} muutosta",
  "1 revision": "1 versio",
  "{n} revisions": "{n} versiota",
  Insertions: "Lisäykset",
  Deletions: "Poistot",
  "Moves (each move counts twice: from and to)": "Siirrot (jokainen siirto lasketaan kahdesti: mistä ja mihin)",
  "Formatting changes": "Muotoilumuutokset",
  "Table cell changes": "Taulukon solujen muutokset",
  "Author: (no name)": "Tekijä: (ei nimeä)",
  "Author: {name}": "Tekijä: {name}",
  // References
  Hyperlink: "Linkki",
  Template: "Malli",
  "Attached template": "Liitetty malli",
  "Linked image": "Linkitetty kuva",
  "Linked object": "Linkitetty objekti",
  "Linked workbook": "Linkitetty työkirja",
  "Linked frame": "Linkitetty kehys",
  "Linked media": "Linkitetty mediatiedosto",
  "Linked section": "Linkitetty osa",
  "Linked frame or plug-in": "Linkitetty kehys tai liitännäinen",
  "Linked background image": "Linkitetty taustakuva",
  "Linked resource ({type})": "Muu linkitetty resurssi ({type})",
  "External relationship ({type})": "Muu ulkoinen viittaus ({type})",
  Subdocument: "Alidokumentti",
  "DDE link": "DDE-linkki",
  "Automatic reload": "Automaattinen uudelleenlataus",
  // Objects, macros and hidden content
  "embedded object": "upotettu objekti",
  "macro module": "makromoduuli",
  "script file": "komentosarjatiedosto",
  "Link to a macro": "Linkki makroon",
  event: "tapahtuma",
  hidden: "piilotettu",
  "very hidden": "piilotettu niin, ettei Excel tarjoa sitä näytettäväksi",
  "Hidden text fields": "Piilotetut tekstikentät",
  "Hidden paragraphs": "Piilotetut kappaleet",
  "Hidden sections": "Piilotetut osat",
  "Conditionally hidden sections": "Ehdollisesti piilotetut osat",
  // Archive
  "listed more than once": "paketissa useammin kuin kerran",
  encrypted: "salattu",
};

/** Sentences of the core and of the desktop shell. `{x}` stands for any text, and `{e}` for one of these if it is known. */
export const MESSAGES: Record<string, string> = {
  // Why a document was not inspected completely
  "{incomplete} of {all} checks did not run completely; see the notes of each check.":
    "Tarkistuksista jäi kesken {incomplete}/{all}. Syyt ovat kunkin tarkistuksen huomautuksissa.",
  "The file could not be opened: {e}": "Tiedostoa ei voitu avata: {e}",
  "The path is not a regular file.": "Valittu kohde ei ole tavallinen tiedosto.",
  "The file could not be read: {e}": "Tiedostoa ei voitu lukea: {e}",
  "The file could not be read.": "Tiedostoa ei voitu lukea.",
  "The file is {size} bytes, larger than the limit of {limit} bytes.":
    "Tiedoston koko on {size} tavua, ja suurin sallittu koko on {limit} tavua.",
  "This is an OLE compound file: either a legacy binary Office document (.doc, .xls, .ppt) or a password-protected (encrypted) Office document. Neither is supported; nothing was inspected.":
    "Tämä on joko vanhanmuotoinen Office-tiedosto (.doc, .xls, .ppt) tai salasanalla suojattu Office-asiakirja. Kumpaakaan ei tueta, joten mitään ei tarkistettu.",
  "PDF files are not supported in this version; nothing was inspected.":
    "Tämä versio ei tue PDF-tiedostoja, joten mitään ei tarkistettu.",
  "The file is not a ZIP-based document (DOCX, XLSX, PPTX or ODT); nothing was inspected.":
    "Tiedosto ei ole DOCX-, XLSX-, PPTX- eikä ODT-asiakirja, joten mitään ei tarkistettu.",
  "The file is a ZIP archive but not an Office Open XML or OpenDocument package; nothing was inspected.":
    "Tiedosto on ZIP-paketti mutta ei Office- eikä OpenDocument-asiakirja, joten mitään ei tarkistettu.",
  "Inspection stopped: {e}.": "Tarkistus keskeytyi: {e}.",
  "[Content_Types].xml could not be read: {e}.": "Osaa [Content_Types].xml ei voitu lukea: {e}.",
  "The package has no main document part; nothing was inspected.":
    "Tiedostosta puuttuu varsinainen asiakirja, joten mitään ei tarkistettu.",
  "This Office Open XML package type ({type}) is not supported; only Word, Excel and PowerPoint documents are. Nothing was inspected.":
    "Tätä Office-tiedostotyyppiä ({type}) ei tueta. Vain Word-, Excel- ja PowerPoint-tiedostoja tuetaan. Mitään ei tarkistettu.",
  "The main document part is missing.": "Tiedostosta puuttuu varsinainen asiakirja.",
  "The mimetype entry could not be read: {e}.": "Osaa mimetype ei voitu lukea: {e}.",
  "The mimetype entry is missing or too large.": "Osa mimetype puuttuu tai on liian suuri.",
  "Only OpenDocument text documents (.odt) are supported in this version; this package is `{type}`. Nothing was inspected.":
    "OpenDocument-tiedostoista tämä versio tukee vain tekstiasiakirjoja (.odt). Tämän tiedoston tyyppi on `{type}`. Mitään ei tarkistettu.",
  // Notes of a check
  "Only the first {max} of {all} parts of one kind were read.":
    "Samanlaisista osista luettiin vain ensimmäiset {max}. Niitä on kaikkiaan {all}.",
  "Not inspected: the part is encrypted (the document is password-protected).":
    "Ei tarkistettu: osa on salattu (asiakirja on suojattu salasanalla).",
  // Problems with the archive or one of its parts
  "the ZIP archive is malformed: {e}": "ZIP-paketti on virheellinen: {e}",
  "the ZIP archive lists {count} entries, more than the limit of {limit}":
    "ZIP-paketissa on {count} tiedostoa, ja suurin sallittu määrä on {limit}",
  "the part is missing": "osa puuttuu",
  "the part name is unsafe ({e})": "osan nimi on vaarallinen ({e})",
  "the archive contains the part name more than once": "paketissa on useita osia samalla nimellä",
  "the part is encrypted": "osa on salattu",
  "the part is {size} bytes uncompressed, more than the limit of {limit} bytes":
    "osan koko purettuna on {size} tavua, ja suurin sallittu koko on {limit} tavua",
  "reading the part would exceed the limit of {limit} decompressed bytes per inspection":
    "osan lukeminen ylittäisi yhden tarkistuksen rajan, joka on {limit} purettua tavua",
  "the part has a compression ratio of {ratio}:1, more than the limit of {limit}:1":
    "osan pakkaussuhde on {ratio}:1, ja suurin sallittu on {limit}:1",
  "the part could not be decompressed: {e}": "osaa ei voitu purkaa: {e}",
  "the XML declares a document type (DTD); DTDs are never processed":
    "XML-osassa on dokumenttityypin määrittely (DTD), eikä sellaisia käsitellä koskaan",
  "the XML references an undeclared entity `&{name};`": "XML-osa viittaa määrittelemättömään entiteettiin `&{name};`",
  "XML nesting is deeper than {limit} levels": "XML-osassa on yli {limit} sisäkkäistä tasoa",
  "the XML part has more than {limit} elements and text nodes": "XML-osassa on yli {limit} elementtiä ja tekstikohtaa",
  "the XML part is not UTF-8 encoded": "XML-osa ei ole UTF-8-muodossa",
  "the XML is not well-formed: {e}": "XML-osa on virheellinen: {e}",
  "unexpected end tag": "odottamaton lopputunniste",
  "unexpected end of document": "tiedosto loppuu kesken",
  // Unsafe names
  "the name is not valid UTF-8": "nimi ei ole kelvollista UTF-8-tekstiä",
  "the name is empty": "nimi on tyhjä",
  "the name is too long": "nimi on liian pitkä",
  "the name contains control characters": "nimessä on ohjausmerkkejä",
  "the name contains a backslash": "nimessä on kenoviiva",
  "the name is an absolute path": "nimi on absoluuttinen polku",
  "the name starts with a drive letter": "nimi alkaa asematunnuksella",
  "the name contains a `..` segment (path traversal)": "nimessä on `..`-osa, joka johtaa pois paketista",
  // The desktop shell
  "Drop one file at a time.": "Pudota yksi tiedosto kerrallaan.",
  "Only files can be inspected, not folders.": "Vain tiedostoja voi tarkistaa, ei kansioita.",
  "The chosen file cannot be opened: {e}": "Valittua tiedostoa ei voi avata: {e}",
  "The inspection stopped unexpectedly: {e}": "Tarkistus keskeytyi odottamatta: {e}",
  "The app state is unavailable.": "Sovelluksen tila ei ole käytettävissä.",
  "Inspect a document first.": "Tarkista ensin asiakirja.",
  "Unknown report format.": "Tuntematon raporttimuoto.",
  "The chosen location cannot be used: {e}": "Valittua paikkaa ei voi käyttää: {e}",
  "The report was not saved: that would overwrite the inspected document.":
    "Raporttia ei tallennettu, koska se olisi korvannut tarkistetun asiakirjan.",
  "The report was not saved: choose a file name ending in .json, .html or .md.":
    "Raporttia ei tallennettu. Valitse tiedostonimi, jonka loppu on .json, .html tai .md.",
  "The report could not be saved: {e}": "Raporttia ei voitu tallentaa: {e}",
};

type Translate = (text: string) => string | undefined;

/** Finds a text in a table. A `{name}` in the English text matches anything and is put into the Finnish one; `{e}` is translated. */
function translator(table: Record<string, string>): Translate {
  const patterns = Object.entries(table)
    .filter(([english]) => english.includes("{"))
    .map(([english, finnish]) => {
      const names = Array.from(english.matchAll(/\{(\w+)\}/g), (m) => m[1] ?? "");
      const source = english
        .split(/\{\w+\}/)
        .map((s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"))
        .join("([^]*)");
      return { pattern: new RegExp(`^${source}$`), names, finnish };
    });
  return function translate(text: string): string | undefined {
    if (Object.hasOwn(table, text)) {
      return table[text];
    }
    for (const { pattern, names, finnish } of patterns) {
      const match = pattern.exec(text);
      if (match) {
        const values = new Map(names.map((name, i) => [name, match[i + 1] ?? ""]));
        return finnish.replace(/\{(\w+)\}/g, (_, name: string): string => {
          const value = values.get(name) ?? "";
          return name === "e" ? (translate(value) ?? value) : value;
        });
      }
    }
    return undefined;
  };
}

const translateItemText = translator(ITEMS);
const translateSentence = translator(MESSAGES);

/** A sentence of the core or the desktop shell in Finnish. An unknown one, such as an error of the system, stays. */
export function finnishMessage(text: string): string {
  return translateSentence(text) ?? text;
}

/** A note of a check: a sentence, or the name of a part and what is wrong with it. */
function finnishNote(note: string): string {
  const whole = translateSentence(note);
  if (whole !== undefined) {
    return whole;
  }
  for (let i = note.indexOf(": "); i >= 0; i = note.indexOf(": ", i + 1)) {
    const problem = translateSentence(note.slice(i + 2));
    if (problem !== undefined) {
      return `${note.slice(0, i)}: ${problem}`;
    }
  }
  return note;
}

const own = (text: string): string => translateItemText(text) ?? text;
const name = (text: string): string => (text === "(no name)" ? own(text) : text);

/** "1.5 KiB" or "12 bytes" as the core writes them. */
function size(text: string): string {
  const { bytes, units, decimalSeparator } = TEXTS.fi;
  const match = /^(\d+)(?:\.(\d))? (bytes|KiB|MiB)$/.exec(text);
  if (!match) {
    return text;
  }
  return match[3] === "bytes"
    ? bytes(Number(match[1]))
    : `${match[1]}${decimalSeparator}${match[2]} ${match[3] === "KiB" ? units[0] : units[1]}`;
}

/** "user id ada@example.com, provider AD" */
function account(text: string): string {
  return text === "name only"
    ? own(text)
    : text.replace(/^user id /, "käyttäjätunnus ").replace(/(^|, )provider (?!.*, provider )/, "$1palvelu ");
}

function translateItem(rule: string, { label, value }: Item): Item {
  switch (rule) {
    case "ooxml.core.dates":
    case "ooxml.core.descriptive":
    case "odf.meta.dates":
    case "odf.meta.descriptive":
    case "odf.meta.editing_statistics":
    case "ooxml.rels.external_resources":
    case "ooxml.rels.file_paths":
    case "odf.links.external_resources":
    case "odf.links.file_paths":
    case "odf.hidden.text":
      return { label: own(label), value };
    case "odf.macros.event_listeners":
      return { label: label === "event" || label === "Link to a macro" ? own(label) : label, value };
    case "ooxml.custom.properties":
    case "odf.meta.user_defined":
      return { label: name(label), value };
    case "ooxml.people.list":
      return { label: name(label), value: account(value) };
    case "ooxml.docx.tracked_changes":
    case "odf.tracked_changes":
      return { label: own(label), value: own(value) };
    case "ooxml.comments":
    case "odf.annotations":
    case "ooxml.xlsx.revision_log":
    case "ooxml.xlsx.hidden_sheets":
    case "ooxml.pptx.hidden_slides":
    case "odf.embedded.objects":
    case "odf.macros.basic":
    case "odf.macros.scripts":
    case "archive.duplicate_entry_names":
    case "archive.encrypted_entries":
      return { label: name(label), value: own(value) };
    case "archive.unsafe_entry_names":
      return { label, value: finnishMessage(value) };
    case "ooxml.embedded.objects":
    case "ooxml.macros.vba_project":
    case "ooxml.thumbnail":
      return { label, value: size(value) };
    default:
      return { label, value };
  }
}

/** Findings whose value is the app's own word and not from the document. */
const OWN_VALUES = ["ooxml.app.total_editing_time", "ooxml.docx.track_changes_on", "odf.settings.record_changes"];

function translateFinding(finding: Finding): Finding {
  const [title, explanation] = RULES[finding.id] ?? [finding.title, finding.explanation];
  const translated: Finding = { ...finding, title, explanation };
  if (finding.value !== undefined && OWN_VALUES.includes(finding.id)) {
    translated.value = own(finding.value);
  }
  if (finding.items) {
    translated.items = finding.items.map((item) => translateItem(finding.id, item));
  }
  return translated;
}

/** A copy of the report with Finnish texts. Ids, counts and what comes from the document stay as they are. */
export function finnishReport(report: Report): Report {
  const translated: Report = {
    ...report,
    document: {
      ...report.document,
      format_label: FORMATS[report.document.format_label] ?? report.document.format_label,
    },
    checks: report.checks.map((check) => ({
      ...check,
      label: CHECKS[check.id],
      ...(check.notes ? { notes: check.notes.map(finnishNote) } : {}),
    })),
    findings: report.findings.map(translateFinding),
    not_inspected: report.not_inspected.map((n) => ({ ...n, description: NOT_INSPECTED[n.id] ?? n.description })),
  };
  if (report.status_detail !== undefined) {
    translated.status_detail = finnishMessage(report.status_detail);
  }
  return translated;
}
