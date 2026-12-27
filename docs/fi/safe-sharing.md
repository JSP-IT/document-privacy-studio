# Siisti aineisto ennen jakamista

[In English](../safe-sharing.md)

Document Privacy Studio näyttää, mitä toimistoasiakirja paljastaa näkyvän sisältönsä lisäksi. Se ei muuta mitään.
[Local Redact Studio](https://github.com/JSP-IT/local-redact-studio) peittää alueita kuvista ja kohtia tekstistä ja tallentaa
kopion. Sovellukset ovat erillisiä, ja voit käyttää kumpaakin myös yksin. Molemmat toimivat vain omalla tietokoneellasi.

| Aineisto | Sovellus |
| --- | --- |
| Word-, Excel- ja PowerPoint-tiedostot sekä OpenDocument-tekstit | Document Privacy Studio |
| PNG- ja JPEG-kuvat, lokit ja muut tekstitiedostot | Local Redact Studio |
| PDF-tiedostot, myös skannatut, sekä äänitteet ja videot | Ei kumpikaan |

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
- Ne eivät avaa PDF-tiedostoja. Jos teet PDF-tiedoston, tee se siistitystä asiakirjasta ja katso sen ominaisuudet
  PDF-lukijassa.
- Ne eivät avaa linkkejä, upotettuja tiedostoja eivätkä makroja. Ne eivät ota yhteyttä mihinkään, eivät myöskään toisiinsa.
  Siirrät tiedostot itse.
- Ne eivät lupaa, että tulos on nimetön. Jos havaintoja ei ole, vain tunnetut paikat olivat tyhjiä.

## Raportti

- Raportissa ovat ne nimet, osoitteet ja polut, jotka sovellus löysi. Älä lähetä raporttia siistityn asiakirjan mukana.
- Jos joku tarvitsee raportin, voit peittää siitä kohtia Local Redact Studiossa, koska HTML-, Markdown- ja JSON-raportit ovat
  tekstitiedostoja. Lisää nimet siellä omiksi hakuehdoiksi, sillä ilman niitä sovellus ehdottaa peitettäväksi vain
  sähköpostiosoitteita ja muita sellaisia tietoja.
- Jos käytät [Security Audit Toolkitia](https://github.com/JSP-IT/security-audit-toolkit), voit lisätä raportin siihen
  todisteeksi.

Mitä kuvissa ja lokeissa kannattaa katsoa, on kerrottu
[Local Redact Studion ohjeessa](https://github.com/JSP-IT/local-redact-studio/blob/main/docs/fi/safe-sharing.md).
