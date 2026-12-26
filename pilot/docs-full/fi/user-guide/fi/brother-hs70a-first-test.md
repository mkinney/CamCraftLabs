> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Brother HS-70A -postprosessorin testaaminen

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Postprosessori `brother-hs-wire.cps` ("Brother HS Wire EDM") ja konetiedosto `brother-hs70a.mch` ("Brother HS-70A") on kirjoitettu Brotherin käyttöohjeiden perusteella, ei käytössä olevan ohjauksen perusteella (#7518). Kukaan ei ole vielä ajanut niiden tuottamaa ohjelmaa HS-70A-koneella. Tämä sivu kertoo ensimmäiselle testaajalle, miten ohjelma tarkistetaan turvallisesti vaihe vaiheelta ja mitä pitää raportoida.

Lähteet ja kunkin tiedon sivunumero ovat tiedostossa `docs/decisions/7518-brother-hs-wire-post.md`.

## Mitä postprosessori kirjoittaa

20 x 20 mm neliömeisti, postprosessoituna oletusasetuksilla, on tämä ohjelma (vertailutiedosto `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

0.165 mm siirto on esimerkkiolosuhteen arvo (0.25 mm lanka, 0.04 mm kipinäväli).

- `G92 X Y` tarkoittaa "lanka on nyt tässä pisteessä". Viet langan sinne ennen työkierron käynnistystä (käsiajo, reunan haku tai reiän keskitys, lanka pystysuorassa), kuten HS-70A:n käyttöohje kuvaa työstön aloituspisteen kohdalla.
- Ohjelma pysähtyy (`M00`), jotta voit pujottaa langan ja ladata olosuhteen, ja uudelleen, jotta voit katkaista langan ja poistaa irtopalan.
- Ei `F`-sanaa: olosuhde määrää lastuamisnopeuden.
- Ei koodeja `G41` / `G42`: langan siirto (langan säde plus kipinäväli) on jo mukana radassa. Aseta ohjauksen siirto nollaan tai älä kutsu siirtorekisteriä.
- Kaaret ovat `G2` / `G3`, ja `I J` mitataan kaaren alkupisteestä.

## Ennen ensimmäistä testiä

1. Avaa koneen muokkain (Machine editor) koneelle "Brother HS-70A". Syötä koneesi X-, Y-, U- ja V-liikealueet. Käyttöohjeet eivät ilmoita niitä, joten tiedostossa niitä ei ole.
2. Korvaa esimerkkiolosuhteet `1` ja `2`: aseta sen olosuhteen langan halkaisija ja kipinäväli, jonka aiot ladata ohjauksessa. Radan siirto on puolet langan halkaisijasta plus kipinäväli. Esimerkkiluvuilla kappaleen mitta on väärä.
3. Aja postprosessorilla 20 x 20 mm neliömeisti (Wire Contour -muototyöstö, puoli Punch, aloituspiste 10 mm neliön ulkopuolella) noin 10 mm paksuun tasaiseen hukkalevyyn.

## Vaihe 1 - tarkista ohjelma ohjauksen näytöllä (ei liikettä)

1. Lataa tiedosto ohjaukseen (katso ohje alla olevista kysymyksistä). Tietojen suojausavaimen on oltava asennossa OFF, jotta ohjelman voi ladata tai muokata.
2. Lue ohjelma PROGRAM-näytöltä. Tarkkaile hälytyksiä, kun ohjaus lukee sen. Kirjoita muistiin kunkin hälytyksen numero ja teksti.
3. Kytke konelukitus päälle ([M.LCK]) ja aja ohjelma MEM-tilassa. Akselit eivät liiku. Tarkista grafiikka- tai paikkanäytöltä, että:
   - rata on 20 x 20 neliö, ei 20 x 20 µm eikä 1000 kertaa liian suuri (desimaalipistekysymys);
   - aloituspiste on siinä, missä ohjelman kommentti sanoo sen olevan;
   - ohjelma pysähtyy jokaisen `M00`-koodin kohdalla;
   - ajo päättyy koodiin `M02` ilman hälytystä.
4. Kytke konelukitus pois päältä.

## Vaihe 2 - kuivaharjoitusajo ilman pujotettua lankaa

1. Nosta Z niin, että ylempi suutin on selvästi irti levystä.
2. Älä pujota lankaa. Pidä työstövirta ([ELEC]) ja vesi pois päältä.
3. Vie langanohjaimet aloituspisteeseen.
4. Aja ohjelma MEM-tilassa hitaalla syötöllä (kuivaharjoitusajotila tai työpöydän pienin nopeus). Paina jokaisen `M00`-koodin kohdalla uudelleen [START].
5. Seuraa, että langanohjaimet kulkevat neliön mukaisesti. Pysäytä painikkeella [HOLD], jos suutin tulee lähelle kiinnitintä.

## Vaihe 3 - neliön lastuaminen hukkakappaleeseen

1. Käytä lempeää olosuhdetta omasta olosuhdetaulukostasi (pieni teho).
2. Pujota lanka aloituspisteessä, lanka pystysuorassa.
3. Aja ohjelma. Lataa olosuhde ensimmäisen `M00`-koodin kohdalla ja paina sitten [START].
4. Katkaise lanka ja poista irtopala lastuamisen jälkeen toisen `M00`-koodin kohdalla.
5. Mittaa neliö. Ilmoita mittaamasi koko sekä käyttämäsi lanka, kipinäväli ja siirto.

## Kokeiltavat postprosessorin asetukset, jos ohjaus hylkää sanan

| Asetus | Oletus | Kokeile tätä, kun |
|---|---|---|
| Lukumuoto | Desimaalipiste (`X12.5`) | Neliö on 1000 kertaa liian pieni tai ohjaus hylkää pisteen: valitse Integer um (`X12500`) |
| Aloituspiste | `G92 X Y` | Ohjaus hylkää koodin `G92`: valitse Work offset (nollapisteen siirto) ja aseta työkappaleen nollapiste ohjauksessa |
| Kirjoita G21 / G20 | päällä | Ohjaus hylkää koodin `G21` |
| Kirjoita O-rivi | päällä | Ohjaus hylkää tiedostossa olevan `O`-rivin |
| Olosuhteen kutsu | `M00`-pysäytys ja huomautus | Varmistat, että `G210 U<n>` kutsuu tallennetun olosuhteen |
| Rivinvaihto | LF | Siirto vaatii rivinvaihdon CR LF |

## Avoimet kysymykset

Vastaa jokaiseen kysymykseen issuessa tai PR:ssä ja liitä hälytysteksti, jos sellainen on.

1. Lukeeko HS-70A desimaalipisteen (`X12.5`) vai kokonaisluvun µm-yksiköissä (`X12500`)?
2. Hyväksyykö se koodit `G21` ja `G20`?
3. Hyväksyykö se koodin `G92 X Y`? Jos ei, mikä koodi asettaa aloituspisteen?
4. Hyväksyykö se tiedostossa merkin `%` ja `O`-rivin?
5. Mikä koodi kutsuu tallennetun olosuhteen (`G210 U<n>`)? Vai asetatko olosuhteet vain näytöltä?
6. AWT:n kanssa: mikä M-koodi pujottaa langan (M522?) ja mikä M-koodi katkaisee sen?
7. Mikä koodi kytkee kartiokkuuden päälle, ja mikä sana antaa kulman? (Postprosessori ei hyväksy kartiokkuutta, ennen kuin tämä tiedetään.)
8. Käytetäänkö työosastollasi koodeja `G41` / `G42 H<n>` (ohjauksen langan siirto)?
9. Hyväksyykö ohjaus koodin `M01`? (Postprosessori kirjoittaa jokaiseen pysäytykseen koodin `M00`.)
10. Miten ohjelmat siirretään ohjaukseen (Ethernet, RS-232C, levyke, USB)? Mikä rivinvaihto, siirtonopeus (baud) ja pariteetti?
11. Mitkä ovat X-, Y-, U-, V- ja Z-liikepituudet sekä suurin kartiokulma eli kartiokkuus?
12. Onko kulman viiste-/pyöristystoiminto oletuksena päällä?

Kun testi on tehty, raportoi se issue-lomakkeella "Machine support report".

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
