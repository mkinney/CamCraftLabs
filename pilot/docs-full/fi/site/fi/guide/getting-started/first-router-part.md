+++
title = "Ensimmäinen yläjyrsinkappaleesi"
description = "Ohjelmoi levytavarasta tehtävä kappale Sienci AltMill 4x4 -koneelle (grblHAL) ja valmistele tuloste työosaston RichAuto DSP A11 -yläjyrsimille."
weight = 5
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä opas käy läpi levytavaran CNC-yläjyrsintätyön aihion asetuksesta tarkistettuun `.nc`-tiedostoon käyttäen CamCraftin **Sienci AltMill 4x4** -koneprofiilia ja sisäänrakennettua **grblHAL**-postprosessoria (`assets/posts/grblhal.cps`). Lisäksi mukana on työosaston ohjeita käsiohjaimella käytettäville **RichAuto DSP A11** -yläjyrsimille.

Tietovarastossa oleva rinnakkaisprojekti: `examples/first-router-part.camproj` (`140 × 100 × 12 mm` kannatinlevy keskitettynä `200 × 160 × 12 mm` levyaihioon). Voit avata sen sovelluksessa toiminnolla **Open** tai ajaa sen ilman käyttöliittymää [komentorivioppaan](@/guide/automate/cli.md) avulla:

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Läpikäynti: 2D-piirroksesta yläjyrsimen ohjelmaan

Seuraavissa kohdissa käydään rinnakkaisprojektin kappale läpi yksityiskohtaisesti. Samat vaiheet soveltuvat mihin tahansa levystä lastuttavaan kappaleeseen, joka tehdään 2D-piirroksen pohjalta:

1. **Määritä levy ja kone.** Lataa yläjyrsinkoneesi (esimerkiksi **Tormach 24R** tai **Sienci AltMill 4x4**), aseta sivulla **Stock** **Box**-aihio, joka vastaa levysi paksuutta ja mittoja, ja tuo 2D DXF -profiilisi aihion yläpinnalle.
2. **Lastua ääriviiva kiinnityskannaksilla.** Lisää **2D Contour** -työvaihe uloimpaan profiiliketjuun, valitse tasapäinen varsijyrsin (esimerkiksi `EM-0400-2FL`) ja aseta **Passes**-välilehdellä **Tab count**, **Tab width** ja **Tab height** niin, että kappale pysyy kiinni levyssä alimmalla työstökerralla. Kannakset ovat käytössä, kun `Tab count` on suurempi kuin `0`; erillistä kytkintä ei ole. Napsauta **Generate** ja tarkasta työkalurata näkymäikkunassa.
3. **Aja postprosessori ja tee ilma-ajo.** Napsauta **Post** kirjoittaaksesi G-kooditiedoston CNC-jyrsimesi ohjaimelle. Aja aina kuiva ilma-ajo uhrilevyn yläpuolella ennen materiaalin lastuamista.

## Kone, levyaihio ja kulman G54

1. **Valitse CNC-jyrsimen profiili ja postprosessori.** Avaa koneen valitsin ja valitse **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, kara `1200–24000 RPM`). Aseta postprosessoriksi **grblHAL** (`grblhal.cps`). Kohdasta [Koneet](@/guide/check-and-post/machines.md) näet, miten CamCraft mallintaa CNC-jyrsimet konetyypin `mill` alla.
2. **Määritä levyaihio (`Setup > Stock`).** Käytä `Box`-aihiota, jonka koko on `200 × 160 × 12 mm`, mallin `140 × 100 × 12 mm` ympärillä. Näin kaikille neljälle sivulle jää `30 mm` kiinnitysreunus reunapuristimia, messinkiruuveja tai kaksipuolista teippiä varten MDF-uhrilevyn päälle.
3. **Mallinna puristimet, jos ne ovat lähellä lastuamiskohtaa.** CamCraftissa ei vielä ole CNC-jyrsimille erillistä uhrilevyn, alipainetyöpöydän tai puristimien generaattoria — mallinna fyysiset puristimet kappaleen kiinnitysvälineinä (katso [Kappaleen kiinnitys](@/guide/set-up/workholding.md)) tai pidä vetäytymiskorkeus turvallisesti kiinnittimien kantojen yläpuolella.
4. **Aseta nollapisteen siirto kulmaan (`G54`).** Aseta kohdassa **Setup > Origin** `G54` levyaihion **vasempaan etuyläkulmaan** (`X = -100`, `Y = -80`, `Z = 12` dokumentin koordinaateissa). Postprosessoidussa G-koodissa (`G54`) jokainen X/Y-koordinaatti pysyy positiivisena alueella `0..200 mm × 0..160 mm`. Lastuamissyvyydet ovat negatiivisia levyn yläpintaan nähden: ääriviiva ulottuu syvyyteen `-12 mm`, ja pora ulottuu läpäisyä varten syvyyteen `-14.803 mm` (täysi halkaisija menee `1 mm` ohi, ja lisäksi tulee `1.803 mm` poran `118°` kärkeä varten, mitattuna `12 mm` paksun aihion alapinnasta alaspäin). Tämä vastaa levyn päällä olevaa Z-suunnan kulmakosketuslevyä tai nollauspalaa. Lisätietoja WCS-suuntauksesta on kohdassa [Yksiköt ja koordinaatit](@/guide/reference/units-and-coordinates.md).

## Työkalujen valinta (tasapäinen varsijyrsin ja pora)

Avaa **Setup > Tools** ja lisää kaksi luettelon terää:

- **Tasapäinen varsijyrsin (`EM-0600-4FL`):** halkaisija `6 mm`, kulman pyöristyssäde `0 mm`, kierukkauran pituus `15 mm`, varren halkaisija `8 mm`, `9500 RPM`, syöttö `1800 mm/min`. Tasapää lastuaa taskun pohjan ja ulkoprofiilin samalla työkalulla. Vertaa aina ennen profilointia käytettävää kierukkauran pituutta levyn paksuuteen: tässä `15 mm` kierukkaurat riittävät `12 mm` levyyn pelivaralla, kun taas `18 mm` levyssä leveämpi `8 mm` varsi painuisi aihion lastuamatonta seinää vasten ja aiheuttaisi ulottumaa koskevan hylkäyksen.
- **Pora (`DR-0600`):** `6 mm` kierukkapora (kierukkauran pituus `18 mm`, `7500 RPM`, syöttö `620 mm/min`) neljälle `Ø6.2 mm` kulman kiinnitysreiälle. Kierukkapora tekee läpireiät ennen kuin lastuaminen jyrsimällä heikentää kappaleen kiinnipysymistä.

Kun työstät kuivaa puuta, MDF:ää tai vaneria, aseta jokaisessa työvaiheessa **Coolant = Off**, jotta postprosessori ei kytke tulvajäähdytysnestettä päälle (`M8`). Katso [Työkalut](@/guide/set-up/tools.md) ja [Asetukset](@/guide/set-up/setups.md).

## Lastuamisjärjestys ja työvaiheet

Järjestä työvaiheet sisältä ulospäin, jotta ympäröivä levy pitää kappaleen tukevasti paikallaan aivan viimeiseen lastuun saakka (katso [Työvaiheiden järjestys](@/guide/check-and-post/order-of-operations.md) ja [2D-työvaiheet](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill-välilehti > Drill).** Napsauta **Detect holes** kohteessa `router-part` lisätäksesi neljä läpireikää, kun levy on vielä täysin ehjä. Jätä **Cycle** arvoon `Auto` (postprosessori `grblhal.cps` tuottaa lastua katkovan `G73`-yleispistoporauksen, kun yleispistoporauksen askeleeksi on asetettu `4 mm`), **Clearance** (varmuusetäisyys) arvoon `Top of stock + 15 mm`, **Retract** (vetäytyminen) arvoon `Top of stock + 5 mm` ja **Coolant = Off** (jäähdytysneste pois). Tunnistettuihin läpireikiin sisältyy `1 mm` läpäisy täydellä halkaisijalla (sekä lisäksi `1.803 mm` poran `118°` kärki) `12 mm` paksun aihion alapinnasta alaspäin: postprosessoitu porauksen pohja on `-14.803 mm` koordinaatistossa `G54` (ensimmäisellä reiällä `G73 X53 Y50 Z-14.803 R0 Q4 F115`). Tarkista tämä syvyys ennen porauksen ajamista.
2. **`2D Pocket1` (2D-välilehti > Pocket).** Valitse `50 × 30 × 4 mm` keskisyvennyksen pohjapinta ja käytä työkalua `EM-0600-4FL`. Käytä strategiaa `Waterline`, asetusta **Entry = Helix** (sisäänajo kierukkana, kierukan säde `1.2 mm`), sivuttaissiirtoa `3 mm`, lastuamissyvyyttä `2 mm`, sisäänpiston syöttöä `400 mm/min` ja asetusta **Coolant = Off** (jäähdytysneste pois).
3. **`2D Contour1` (2D-välilehti > Contour, ääriviiva — viimeisenä, kiinnityskannaksilla).** Valitse kohteen `router-part` ulommat alareunaketjut ja käytä samaa tasapäistä varsijyrsintä `EM-0600-4FL`, jolloin `Drill` -> `Pocket` -> `Contour` vaatii vain yhden manuaalisen työkalunvaihdon (`T1 M6` -> `T2 M6`):
   - Pidä **Side = Outside** ja terän sädekorjaus asetuksessa **In computer** (`G40`).
   - Aseta **Top** arvoon `Top of stock (0 mm)`, **Bottom** arvoon `Bottom of stock (0 mm)` ja **Stepdown** arvoon `4 mm` (kolme syvyystyöstökertaa: `-4`, `-8`, `-12 mm`).
   - Aseta **Passes**-välilehdellä kiinnityskannakset: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Viimeisellä täyden syvyyden työstökerralla terä ylittää ulkokehällä neljä `8 mm` kannasta, joten valmis kannatin pysyy kiinni levyssä eikä repeydy irti terää vasten.

## Simuloi, tarkista varmuusetäisyydet ja aja postprosessori `.nc`-tiedostoon

Napsauta **Simulate**, selaa läpi `Drill1` -> `2D Pocket1` -> `2D Contour1` ja tarkista **Deviate**:

- Varmista, että ylileikkauksia on `0`, ja että neljä ulkokehän kiinnityskannasta ovat edelleen kiinni levyn ulommassa hukkaosassa.
- Teräviin `90°` taskun kulmiin jää lastuamatta pienet `3 mm` sisäkulman pyöristykset (pyöreän `6 mm` varsijyrsimen jättämää ylimääräistä materiaalia, ei ylileikkaus).
- Tarkista varmuusetäisyys sekä ääriviivan (Z `-12 mm` koordinaatistossa `G54`) että poran läpäisyn osalta (Z `-14.803 mm`: täysi halkaisija menee `1 mm` ohi, ja lisäksi tulee `1.803 mm` poran kärki, mitattuna `12 mm` paksun aihion alapinnasta alaspäin). Varmista, että uhrilevy sallii tämän tunkeutumissyvyyden ja että kaikki ruuvit ja muut kiinnittimet pysyvät erillään porauksen ja ääriviivan radoista niiden koko lastuamissyvyydellä.

Napsauta **Post** (**grblHAL** valittuna) kirjoittaaksesi tiedoston `first-router-part.nc`. Kelvollinen ohjelma alkaa tiedoston `grblhal.cps` metrisellä otsakkeella, tekee noston käskyllä `G53 G0 Z0` ennen jokaista `T<n> M6`-käskyä, ajaa käskyn `G54`, `G73`-yleispistoporauksen työvaiheelle `Drill1`, kierukkamaisen sisäänajon työvaiheelle `2D Pocket1` ja kannaksilliset ulkokehän työstökerrat työvaiheelle `2D Contour1` sekä päättyy siististi käskyihin `G53 G0 Z0` / `M30` (eikä tuota `G43`-, `G49`- tai `%`-rivejä):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## CNC-jyrsimien yleiset hylkäykset

Useat turvatarkistukset suojaavat CNC-jyrsimen töitä ennen kuin `.nc`-tiedosto kirjoitetaan (katso [Postprosessointi ja varmennus](@/guide/check-and-post/posting.md) ja [Hylkäysten hakemisto](@/guide/reference/refusals.md)):

- **`G41`- / `G42`-sädekorjaus:** `grblhal.cps` hylkää Control-korjauksen (ohjaus) tai Wear-korjauksen (kulutus) ja mainitsee sen viestissä nimeltä (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Pidä **In computer** valittuna.
- **Jäykkä kierteitys (`G84`):** `grblhal.cps` hylkää `G84`-kierteitystyökierrot (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Puuttuvat varmuusetäisyyden tai vetäytymisen korkeudet / `AfterOperation::Home`:** `grblhal.cps` hylkää työvaiheen, jolle ei ole ilmoitettu varmuusetäisyyden tai vetäytymisen tasoa, ja hylkää työvaiheen jälkeisen `Home`-toiminnon.
- **Karan pyörimisnopeuden rajat:** arvoa `24000` suuremmat RPM-arvot (tai negatiiviset tai ei-äärelliset arvot) hylätään koneen `Sienci AltMill 4x4` karan nopeusalueen perusteella.
- **Mittaus grblHALilla:** `grblhal.cps` hylkää mittaustyövaiheet.
- **Työkalun varren ulottuma sekä työpöydän / kappaleen kiinnitysvälineen törmäykset:** syvät läpilastuamiset, jotka ylittävät käytettävän `flute_len`-pituuden ja joissa työkalun varsi on suurempi, tai työkaluradat, jotka törmäävät kappaleen kiinnitysvälineisiin tai Z-rajoihin, eivät läpäise varmennusta ja estävät postprosessoinnin.

## Työosaston CNC-jyrsimet, joissa on RichAuto DSP A11

CamCraftin mukana toimitetaan erillinen `richauto.cps`-postprosessori ohjaimelle **RichAuto DSP A11**. Se kirjoittaa metrisiä `.mmg`-tiedostoja. Laguna- ja Grizzly-koneprofiileja ei vielä toimiteta mukana; määritä ja tarkista konetiedosto omalle CNC-jyrsimellesi. Edellä oleva grblHAL-ohjelma ei ole RichAuto-ohjelma.

RichAuto-postprosessori käyttää oletuksena yhtä työkalua ohjelmaa kohti. Manuaalinen vaihto ohjelman sisällä edellyttää postprosessorin asetusta `ReadT`, käsiohjainta, jonka asetuksena on Read T, ja konetiedostoa, jossa ilmoitetaan manuaaliset työkalunvaihdot. Noudata näitä ohjaimen valmistelukäytäntöjä, jotka perustuvat julkisiin RichAuto DSP A11 -OEM-käyttöohjeisiin:

- **USB-muistitikun alustus (`FAT16` / `FAT32`) ja `8.3`-tiedostonimet:** Alusta USB-muistitikku muotoon **`FAT32`** (tai `FAT16`; `2–8 GB` tikut ovat yleensä luotettavimpia — vältä exFAT- ja NTFS-muotoja) ja nimeä jokainen tiedosto tiukasti **`8.3`**-muodon mukaisilla, isoin ASCII-kirjaimin kirjoitetuilla nimillä ilman välilyöntejä (esimerkiksi `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Kopioi muutamaa sataa kilotavua suuremmat ohjelmat kohteesta `U-Disk` DSP:n sisäiseen muistiin (`512 MB`) ennen kuin painat käynnistystä, jotta USB-yhteyden katkokset eivät voi pysäyttää liikettä kesken lastuamisen.
- **Tarkista `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Aseta **`AbsCntr = Off`**, jotta käytetään inkrementaalisia kaaren keskipisteitä (`I`/`J`, vastaa asetusta `G91.1`) sen sijaan, että `I`/`J` tulkittaisiin absoluuttisiksi keskipisteen koordinaateiksi, mikä vääristää pienet kaaret laajoiksi ympyröiksi.
  - Tarkista `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` ja `Ign G40` CNC-jyrsimesi kytkentöjä vasten ennen aihion lastuamista.
- **Kalibroi Z-nollauspala (`C.A.D Thickness`):** Mittaa alumiinisen tai messinkisen nollauspalan korkeus millimetreinä työntömitalla ja tallenna täsmälleen tämä lukema kohtaan **`MENU -> Machine Setup -> C.A.D Thickness`**. Aja X- ja Y-akselit käsiajolla levysi vasempaan etukulmaan (`G54` `(0, 0)`) ja paina **`XY→0`** asettaaksesi työn X/Y-alkupisteen. **`ORIGIN/OK`** palaa olemassa olevaan työn alkupisteeseen; se ei aseta alkupistettä. Katso [RichAuto A11 -OEM-käyttöohje, kohdat 2.3 ja 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Aseta nollauspala tasaisesti levyn pinnalle terän alle (kiinnitä maadoituspuristin tarvittaessa) ja paina **`ON/OFF + MENU`** Z-akselin automaattiseen nollaukseen (tai hae kosketus paperiliuskalla ja nollaa Z käsin).
- **Käytä postprosessorin oletusasetuksilla yhtä `.mmg`-tiedostoa terää kohti.** Poista toisen työkalun työvaiheet käytöstä CamCraftissa, valitse RichAuto DSP A11 -postprosessori ja postprosessoi jokaiselle terälle yksi **yhden työkalun** tiedosto: `DRILL1.MMG` työkalulle `DR-0600` ja sitten `MILL1.MMG` työkalulle `EM-0600-4FL`. Tarkista ohjelmasta ja käsiohjaimen asetuksista tarkoitettu työn alkupiste ja varmuusetäisyys ennen **tyhjän lastun ajoa** työkappaleen yläpuolella. Edellytykset manuaaliselle vaihdolle yhden ohjelman sisällä on kerrottu edellä.

## Kuvakaappausten tarkistuslista

Käyttöliittymän kaappaus ilman näyttöä (headless) on käytettävissä. Seuraavat oppaan kuvat on vielä kaapattava ja tarkistettava:

- Aihiolaatikko (`200 × 160 × 12 mm`), kannattimen malli ja vasemman etukulman `G54`-alkupiste
- `2D Pocket1`: kierukkamainen ramppi ja samankeskiset waterline-työstökerrat keskisyvennyksen sisällä
- `2D Contour1`: ulkokehän rata, jossa näkyvät neljä `8 mm` kiinnityskannasta viimeisellä työstökerralla
- `Simulate` + `Deviate`: materiaalinpoistonäkymä valmiista kannaksellisesta kannattimesta

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
