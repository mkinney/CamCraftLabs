> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Valmistajan kappaleen kiinnitysvälineen tai koneruuvipuristimen STEP-mallin käyttäminen

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Kiinnityslevyjen, pohjalevyjen ja modulaaristen koneruuvipuristimien valmistajat julkaisevat laitteistaan STEP-malleja. Tällä sivulla näytetään, miten tällainen malli tuodaan CamCraftiin kappaleen kiinnitysvälineeksi, käännetään oikeaan asentoon, sijoitetaan koneelle ja tallennetaan kiinnitysvälinekirjastoon. Alla olevat nimet ovat samat kuin sovelluksessa.

## 1. Avaa malli: yksiköt ja mittakaava

1. Valitse **File > Model** (Ctrl+O) ja poimi `.step`-tiedosto (tai `.stp`-tiedosto).
2. STEP-tiedosto, joka ilmoittaa yksiköksi tuumat, luetaan tuumina ja näytetään millimetreinä. Vertaa yhtä mallin tunnettua mittaa valmistajan piirrokseen (esimerkiksi levyn kokonaispituutta). Jos se poikkeaa 25.4-kertaisesti, tiedoston yksikkö ei ole se, mitä piirroksessa sanotaan; pyydä valmistajalta metrinen tai korjattu malli ennen kuin jatkat.
3. Asetuksen **Post**-sivulla on **Program units** -valinta, **Millimeters** tai **Inches**. Se muuttaa sen, miten luvut näytetään ja syötetään, sekä postprosessoidun ohjelman yksikön. Itse malli tallennetaan aina millimetreinä.
4. STEP-kokoonpano, joka esiintymiensä kautta siirtää, kääntää tai toistaa kappaletta, hylätään, ja viestissä mainitaan solidin nimi. CamCraft ei vielä käytä kokoonpanon sijoitteluja (#6707). Ennen muutosta #6707 tällainen kappale tuli sisään väärään paikkaan tai vain yhtenä kopiona. Pyydä valmistajalta malli yhtenä kappaleena tai vie se CAD-ohjelmasta yhtenä kappaleena ilman kokoonpanorakennetta.

## 2. Suuntaa malli niin, että se on työpöydällä oikein päin

Mallin on oltava koneen työpöydällä kiinnityspinta alaspäin.

1. Valitse tuotu malli selaimen puurakenteesta avataksesi sen **Model**-sivun. Painikkeet **Turn X+ / X- / Y+ / Y- / Z+ / Z-** kääntävät mallia neljänneskierroksen maailman akselien ympäri, ja muutos tulee voimaan heti.
2. Muita kulmia varten kirjoita **Tilt about X (roll)**, **Tilt about Y (pitch)** ja **Turn about Z (yaw)** asteina (ja **X**, **Y**, **Z** mallin siirtämiseksi) ja paina sitten **Apply**. Jokainen muutos on yksi kumoamisvaihe. (Sivun **Setup > Origin** kääntötoiminto ja **Align WCS (3-2-1)**-säädin siirtävät asetuksen työkoordinaatistoa, eivät mallia. Älä käytä niitä kappaleen kiinnitysvälineen nostamiseen pystyyn.)
3. Katso mallia ylhäältä ennen kuin jatkat: kappaleen on oltava samassa asennossa, jossa se on koneella.

## 3. Merkitse malli kappaleen kiinnitysvälineeksi

1. Avaa selaimen puurakenteessa mallin valikko ja valitse **Use as fixture**, jolloin mallista tulee kappaleen kiinnitysväline (tai kumoa tämä valitsemalla **Stop using as fixture**).
2. Kappaleen kiinnitysvälineen törmäykset työstöratojen kanssa tarkistetaan. Sitä ei koneisteta: CamCraft hylkää työvaiheen, jonka lähde on kappaleen kiinnitysväline.
3. Jos haluat lisätä kappaleen kiinnitysvälineen suoraan tiedostosta, avaa asetuksen **Fixtures**-solmu ja valitse **Import fixture…**.

## 4. Sijoita se koneelle

1. Avaa **Setup > Setups**, etsi kappaleen kiinnitysväline **Fixtures**-osiosta ja valitse sen riviltä **Locate part…**.
2. Poimi yhdestä kolmeen vastinparia: ensin kappaleen pinta tai kärkipiste, sitten kiinnitysvälineen (kappaleen kiinnitysväline) pinta tai kärkipiste, jota vasten se asettuu. Tyypillisiä vastinpareja ovat pohja, kiinteä kiinnitysleuka ja vaste (kolme pistettä, 3-2-1).
3. Aseta tarvittaessa siirto millimetreinä tai kääntö asteina ja valitse sitten **Apply locate**. CamCraft hylkää sijoituksen, joka vie kappaleen kappaleen kiinnitysvälineen sisään, ja kertoo syyn.
4. Saman sijoituksen voi aloittaa mallisivulla kappaleen riviltä **Locate in fixture**, jolla kappale sijoitetaan kappaleen kiinnitysvälineeseen.

## 5. Tallenna se kirjastoon ja käytä uudelleen

1. Valitse asetuksen **Fixtures**-solmussa **Save fixture to library…**, jolloin kappaleen kiinnitysväline tallennetaan kirjastoon. CamCraft kysyy ennen kuin se korvaa samannimisen kirjastokohteen.
2. Avaa toisessa asetuksessa tai asiakirjassa **Fixtures**-solmu, valitse **Insert from library…** ja poimi sitten haluamasi kirjastokohde.

## 6. Huomioitavat rajoitukset

- **Kiinnitysleukojen väli on kiinteä.** Valmistajan koneruuvipuristimen mallissa on vain yksi kiinnitysleukojen avausväli. Mallinna se sillä avausvälillä, jota aiot käyttää, tai käytä sisäänrakennettuja parametrisia koneruuvipuristimia (toimitettu PR:ssä #802, #788).
- **Kiinnityslevyn reikäruudukko.** Sisäänrakennetut kiinnityslevyt sijoittavat kappaleen kiinnitysvälineet reikäruudukkoon yhdellä vaiheella (toimitettu PR:ssä #823, #819). Käytä toimintoa **Locate part…**, kun sijoitat kappaleen kiinnitysvälineen, joka ei ole levyn ruudukossa.
- **Tarkista varmuusetäisyydet.** Malli on vain niin tarkka kuin valmistajan tiedosto. Tarkista varmuusetäisyys todellisesta laitteistosta ennen ensimmäistä lastuamista.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=fi&commit=485ba2026fa8702e87091060be95f53cab10e857) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=fi&commit=485ba2026fa8702e87091060be95f53cab10e857).
