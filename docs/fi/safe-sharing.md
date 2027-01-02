# Siisti aineisto ennen jakamista

[In English](../safe-sharing.md)

Document Privacy Studio näyttää, mitä toimistoasiakirja tai PDF-tiedosto paljastaa näkyvän sisältönsä lisäksi. Se ei muuta mitään.
[Local Redact Studio](https://github.com/JSP-IT/local-redact-studio) peittää kohtia kuvista, tekstistä ja PDF-tiedostoista ja
tallentaa kopion. Sovellukset ovat erillisiä, ja voit käyttää kumpaakin myös yksin. Molemmat toimivat vain omalla tietokoneellasi.

| Aineisto | Sovellus |
| --- | --- |
| Word-, Excel- ja PowerPoint-tiedostot sekä OpenDocument-tekstit | Document Privacy Studio |
| PDF-tiedostot | Tarkistus Document Privacy Studiolla, kohtien peittäminen Local Redact Studiolla (versiosta 0.4.0) |
| PNG- ja JPEG-kuvat, lokit ja muut tekstitiedostot | Local Redact Studio |
| Skannattujen sivujen teksti, äänitteet ja videot | Ei kumpikaan |

## Tässä järjestyksessä

1. **Peitä ensin kuvat ja lokit,** ennen kuin lisäät ne asiakirjaan. Document Privacy Studio ei tutki kuvien sisältöä.
   Toimisto-ohjelmassa kuvan päälle piirretty laatikko ei peitä mitään, koska kuva on yhä tiedostossa. Myös siellä rajatusta
   kuvasta voivat olla tallessa pois rajatut osat.
2. **Viimeistele asiakirja.** Hyväksy tai hylkää jäljitetyt muutokset ja poista kommentit.
3. **Tarkista asiakirja** ja käy havainnot läpi.
4. **Poista ylimääräinen** toimisto-ohjelmassa, esimerkiksi sen omalla asiakirjan tarkistuksella.
5. **Tarkista tallennettu tiedosto uudelleen.** Raportissa on tiedoston SHA-256-tarkiste, josta näet, mitä versiota raportti
   koskee.
6. **Lue asiakirja itse läpi,** ja jaa juuri se tiedosto.

## Mitä kumpikaan sovellus ei tee

- Ne eivät löydä nimiä, asiakasnumeroita eivätkä muita henkilötietoja asiakirjan näkyvästä tekstistä.
- Ne eivät lue kuvissa olevaa tekstiä eivätkä asiakirjan sisällä olevien kuvien metatietoja.
- Ne eivät muuta itse PDF-tiedostoa. Tee PDF uudelleen siistitystä asiakirjasta ja tarkista uusi tiedosto, tai peitä siitä kohtia
  Local Redact Studiolla. Sen kopiossa jokainen sivu on kuva, joten peitettyjen kohtien alle ei jää mitään.
- Ne eivät huomaa tekstiä, joka on toisella ohjelmalla piirretyn mustan laatikon alla. Tekstin voi yleensä yhä kopioida
  tiedostosta. Kokeile valita ja kopioida se PDF-lukijassa.
- Ne eivät avaa linkkejä, upotettuja tiedostoja eivätkä makroja. Ne eivät ota yhteyttä mihinkään, eivät myöskään toisiinsa.
  Siirrät tiedostot itse.
- Ne eivät lupaa, että tulos on nimetön. Jos havaintoja ei ole, vain tunnetut paikat olivat tyhjiä.

## Raportti

- Raportissa ovat ne nimet, osoitteet ja polut, jotka sovellus löysi. Älä lähetä raporttia siistityn asiakirjan mukana.
- Jos joku tarvitsee raportin, voit peittää siitä kohtia Local Redact Studiossa, koska HTML-, Markdown- ja JSON-raportit ovat
  tekstitiedostoja. Lisää nimet siellä omiksi hakuehdoiksi, sillä ilman niitä sovellus ehdottaa peitettäväksi vain
  sähköpostiosoitteita ja muita sellaisia tietoja.
- Usean asiakirjan raportissa ovat tiedostojen nimet mutta eivät löydetyt arvot. Myös tiedoston nimi voi kertoa jotain
  henkilöstä.
- Jos jonkun tarvitsee vain tietää, että asiakirja on tarkistettu, anna hänelle tietosuojayhteenveto.

## Tietosuojayhteenveto

Tietosuojayhteenvedossa on havaintojen lajit ja määrät: esimerkiksi se, että kommentteja oli kaksi, mutta ei sitä, kuka ne
kirjoitti tai mitä niissä lukee. Siinä ei ole nimiä, arvoja, polkuja eikä tarkistetta, ei edes asiakirjan tiedostonimeä. Se ei
todista, ettei asiakirjassa ole henkilötietoja.

Voit viedä sen [Security Audit Toolkitiin](https://github.com/JSP-IT/security-audit-toolkit) tukevaksi näytöksi. Siihen
tarvitaan uudempi versio kuin 0.2.1.

1. Tarkista se asiakirja, jonka aiot jakaa, ja valitse työkaluriviltä **Tietosuojayhteenveto**. Komentorivillä se on
   `--format summary`.
2. Käytä ehdotettua tiedostonimeä `privacy-summary.json` tai valitse muu nimi, joka ei kerro asiakirjasta mitään. Security
   Audit Toolkit näkee tiedoston nimen.
3. Katso tiedosto halutessasi läpi. Se on lyhyt tekstitiedosto.
4. Tuo tiedosto Security Audit Toolkitin sivulla **Tuonnit**.
5. Kirjoita sinne itse, mitä asiakirjaa yhteenveto koskee, jos sen voi kertoa. Yhteenveto ei kerro sitä.

Usean asiakirjan yhteenveto on erilainen tiedosto, eikä Security Audit Toolkit tuo sitä. Avaa asiakirjat luettelosta yksi
kerrallaan ja tallenna kunkin yhteenveto.

Mitään ei lähetetä itsestään: sovellukset eivät ota yhteyttä toisiinsa, vaan siirrät tiedoston itse.

Mitä kuvissa, PDF-sivuilla ja lokeissa kannattaa katsoa, on kerrottu
[Local Redact Studion ohjeessa](https://github.com/JSP-IT/local-redact-studio/blob/main/docs/fi/safe-sharing.md).
