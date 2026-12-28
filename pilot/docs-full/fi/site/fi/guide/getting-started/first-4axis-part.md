+++
title = "Ensimmäinen 4-akselinen kappaleesi"
description = "Lastua pyöreään tankoon neljä tasopintaa ja poikittaisura Tormach 770MX -koneella ja microARC 4:llä, yksi indeksoitu pinta kerrallaan (3+1)."
weight = 6
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tässä ohjeessa tehdään yksi pieni kappale alusta loppuun **Tormach 770MX** -koneella, jossa on **microARC 4** -kiertoakselityöpöytä: pyöreä tanko, jossa on tasopinta neljällä sivulla ja poikittaisura yhdellä niistä. Työ on *indeksoitua*, jota kutsutaan myös nimellä 3+1: A-akseli kääntää tangon tiettyyn kulmaan ja pysähtyy, ja sen jälkeen ajetaan tavallinen 3-akselinen lastuaminen. A-akseli ei koskaan käänny lastuamisen aikana.

Tarvitset konetiedoston `tormach-770mx-microarc4.mch` ja postprosessorin `tormach.cps`. Molemmat toimitetaan CamCraftin mukana koneena `Tormach 770MX + microARC 4` ja postprosessorina `Tormach PathPilot`.

Oheistiedostot tietovarastossa:

- `examples/first-4axis-part.camproj`: valmis projekti.
- `examples/models/first-4axis-part.obj`: valmiin kappaleen malli.
- `examples/first-4axis-part.nc`: ohjelma, jonka projekti tuottaa postprosessorilla. Jokainen tämän sivun G-koodiote on kopioitu tästä tiedostosta.

Avaa projekti sovelluksessa toiminnolla **Open** tai aja se postprosessorin läpi [komentoriviltä](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Jatkuva 4-akselinen työstö, jossa A kääntyy lastuamisen aikana, on eri työ, eikä sitä käydä tässä läpi. Postprosessori `tormach.cps` tuottaa sen ohjelman. Neljä käsin kirjoitettua liiketestiä PathPilot-simulaattorissa vahvistaa ohjauksen toiminnan. Postprosessorin tuottama jatkuva ohjelma vaatii vielä simulaattoriajon ja tarkistuksen laitteistolla. Katso [Ensimmäinen jatkuva 4-akselinen ohjelmasi](@/guide/getting-started/first-continuous-4axis-part.md), [Jatkuva 4-akselinen työstö](@/guide/multi-axis/continuous-4-axis.md) ja jäljempänä [Mitä postprosessori hylkää](#what-the-post-refuses).

Läpikäynnissä istukka on työpöydän vasemmalla puolella. Jos kiertoakseli on oikealla puolella, katso [Kiertoakseli työpöydän oikealla puolella](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Kappale ja sen kiinnitys

Aihio on 3/4 in pyörötanko 6061-alumiinia, pituudeltaan vähintään 2.5 in. Kiinnitä se microARC 4 -istukkaan niin, että 1.5 in jää leukojen ulkopuolelle. Jokainen lastuaminen on matala, joten ensimmäisen ajon riski on pieni.

| Työvaihe | Indeksointi | Työkalu | Lastuaminen |
|---|---|---|---|
| Tasopinta A-90 | `G0 A-90` | T1, 1/4 in tasapäinen varsijyrsin | Tasopinta 0.020 in tangon ulkopinnan alapuolella |
| Tasopinta A0 | `G0 A0` | T1 | Tasopinta 0.015 in ulkopinnan alapuolella yläpinnalla |
| Tasopinta A90 | `G0 A90` | T1 | Tasopinta 0.018 in ulkopinnan alapuolella, A-90:tä vastapäätä |
| Tasopinta A180 | `G0 A180` | T1 | Tasopinta 0.021 in ulkopinnan alapuolella, A0:aa vastapäätä |
| Poikittaisura A0 | `G0 A0` | T2, 1/8 in tasapäinen varsijyrsin | 1/8 in leveä ura ylemmän tasopinnan poikki, 1/2 in vapaasta päästä, 0.030 in tangon ulkopinnan alapuolella |

Poikittaisura merkitsee pinnan, joka oli ylöspäin asennossa A0.

Jokaisella tasopinnalla on pyöreät päät, koska 1/4 in työkalu tekee sen yhdellä työstökerralla tankoa pitkin. Tasopinnan keskilinjalla kumpikin pää ulottuu 0.125 in työkalun keskipisteen kulkeman välin ulkopuolelle. Malli `first-4axis-part.obj` sisältää nämä pyöreät päät.

CamCraft ei tee omaa asetusta jokaiselle kulmalle. Yksi asetus sisältää kaikki viisi työvaihetta, ja jokaisella työvaiheella on oma indeksointinsa. Tämän sivun taustalla olevat säännöt ovat kohdassa [Indeksoitu työstö](@/guide/multi-axis/indexed.md).

## Kone, postprosessori ja yksikkö

1. **Ota kone käyttöön.** Napsauta selaimessa **Machine**-riviä. Valitse **Library**-luettelosta `Tormach 770MX + microARC 4`. Kone otetaan käyttöön heti. Konetiedosto määrittelee A-nimisen kiertoakselin X-akselin ympäri ilman liikerajaa (PathPilot käsittelee A-akselia jatkuvana, ilman ohjelmallista rajaa). Se määrittelee myös arvon `nose_to_axis` 10.6 (tuumina, karan nokasta A-keskilinjaan Z-akselin yläasennossa). [Indeksoinnin pyörähdystarkistus](@/guide/multi-axis/checks.md) käyttää tätä lukua.
2. **Valitse postprosessori.** Napsauta selaimessa **Post**-riviä ja valitse luettelosta `Tormach PathPilot`.
3. **Aseta yksikkö.** Valitse samalla sivulla **Program units** -rivillä **Inches**. Asiakirjan yksikkö on myös postprosessoidun ohjelman yksikkö, joten tämä ohjelma alkaa koodilla `G20`.

## Malli, aihio ja työkappaleen nollapiste

1. **Tuo malli.** Valitse **File** > **Import model…** ja valitse `examples/models/first-4axis-part.obj`. OBJ-tiedostossa ei ole yksikköä, ja CamCraft lukee sen luvut millimetreinä. Stock-sivu näyttää mallin koon: 1.5 x 0.75 x 0.75 in. Tangon akseli on X-akseli. Vapaa pää on kohdassa X 0, ja akseli kulkee pisteen Y 0, Z 0 kautta.
2. **Sovita aihio.** Avaa **Setup**-ryhmän valikko (napsauta sen nimeä painikkeiden alla) ja valitse {{ <icon name="tree-stock" /> }} **Stock**. Valitse **Box** ja **Around the model** ja aseta **Add sides**, **Add top** ja **Add bottom** arvoon 0. Kukin arvo tulee voimaan, kun poistut sen kentästä. Aihio on nyt laatikko, johon pyörötanko mahtuu: **Length (X)** 1.5, **Width (Y)** 0.75 ja **Height (Z)** 0.75, ja (kohdassa **Position and rotation**) **X center** on -0.75, **Y center** 0 ja **Z bottom** -0.375. Cylinder-aihio on aina Z-akselin suuntainen, joten se ei voi olla X-akselin suuntainen tanko. Laatikko koskettaa tankoa niillä neljällä pinnalla, joita työssä lastutaan.
3. **Tarkista työkappaleen nollapiste.** Napsauta {{ <icon name="tree-wcs" /> }} **Origin**. Pidä **X origin**, **Y origin** ja **Z origin** arvossa 0. Työkappaleen nollapiste G54 on tällöin tangon vapaassa päässä, A-keskilinjalla.

Työkappaleen nollapisteen on oltava A-keskilinjalla. `tormach.cps` kirjoittaa jokaisen indeksoidun lastuamisen käännetyn kappaleen koordinaatistossa, ja se on oikein vain, kun G54 Y0 ja Z0 ovat sillä suoralla, jonka ympäri kappale kääntyy. Koneella:

- Aseta G54 X0 tangon vapaaseen päätypintaan.
- Aseta G54 Y0 keskilinjalle: mittaa mittakellolla tangon kaksi sivua ja ota niiden keskikohta.
- Aseta G54 Z0 keskilinjalle: kosketa tangon yläpintaa ja vähennä säde, 0.375 in. Z0 on tangon keskikohta, ei sen yläpinta.
- Merkitse tangon päälle viiva asennossa A0. Poikittaisuran täytyy katkaista tuo viiva.

## Työkalut

Napsauta {{ <icon name="tools" /> }} **Tools**, sitten **New...** ja **New tool…**. Muokkaimessa on aluksi valittuna varsijyrsin. Tee kaksi työkalua:

| Kenttä | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Syöttö (in/min) | 15 | 8 |

T1 on 1/4 in tasapäinen varsijyrsin. Sen tasainen pää tekee jokaisen matalan tasopinnan yhdellä työstökerralla. T2 on 1/8 in tasapäinen varsijyrsin. Sen halkaisija vastaa poikittaisuran leveyttä. Säilytä tallennettuina niminä yllä olevan taulukon nimet `EM 1/4` ja `EM 1/8`.

Valitse kummankin kohdalla **Add tool**. Postprosessori kirjoittaa työkalut numeroilla T1 ja T2 luettelon järjestyksessä. Jos koneesi työkalutaulukossa käytetään muita numeroita, aseta **Tool number** kullekin työkalulle (0 ottaa seuraavan käyttämättömän numeron). Katso [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md).

## Viisi työvaihetta

Jokainen työvaihe on {{ <icon name="op-slot" /> }} **Slot** valintanauhan **2D**-ryhmästä: yksi suora työstökerta kahden syötetyn pisteen välillä. Tee seuraavat toimet jokaiselle alla olevien taulukoiden riville:

1. Lisää **Slot**. Aseta sen **Tool** ja pidä **Source** asetuksessa Stock.
2. Napsauta **Rename**, kirjoita nimi ja valitse **Apply name**.
3. Kirjoita **Geometry**-välilehden **Manual**-osioon kaksi päätepistettä (**A X**, **A Y**, **B X**, **B Y**) sekä **Slot width**.
4. Aseta **Heights**-välilehdellä kolme korkeutta ja **Stepdown**. Aseta jokaiselle korkeudelle **From** arvoon **Top of stock** ja kirjoita **Offset**.
5. Valitse **Heights**-välilehdellä **Tilted plane (3+2)** indeksoitua pintaa varten ja kirjoita **Tool axis A** ja **Tool axis B**. Pidä **Plane origin X**, **Plane origin Y** ja **Plane origin Z** arvossa 0: tason alkupiste on tällöin A-keskilinjalla. Tasopinta A0 ja poikittaisura eivät tarvitse kallistusta.
6. Kirjoita **Feeds**-välilehdellä **Feed** ja **Plunge feed**.
7. Napsauta {{ <icon name="act-generate" /> }} **Generate**.

Kunkin työvaiheen indeksointi:

| Työvaihe | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Tasopinta A-90 | EM 1/4 | päällä | -90 | 0 |
| Tasopinta A0 | EM 1/4 | pois | | |
| Tasopinta A90 | EM 1/4 | päällä | 90 | 0 |
| Tasopinta A180 | EM 1/4 | päällä | 0 | 180 |
| Poikittaisura A0 | EM 1/8 | pois | | |

Kunkin työvaiheen lastuaminen (tuumina):

| Työvaihe | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Tasopinta A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Tasopinta A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Tasopinta A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Tasopinta A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Poikittaisura A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Pidä muut asetukset oletusarvoissaan. Uudessa työvaiheessa **Coolant** on asetuksessa Flood, joten ohjelmaan kirjoitetaan `M8`.

Kolme seikkaa selittää nämä luvut:

- **Aihion yläpinta on sama jokaisella pinnalla.** Kallistettu työvaihe mittaa korkeutensa työkaluakselia pitkin tason alkupisteestä. Tason alkupiste on A-keskilinjalla ja aihiolaatikko on keskitetty siihen, joten aihion yläpinta on kaikilla neljällä pinnalla 0.375 in keskilinjasta. Jokaisella tasopinnalla käytetään eri pohjan siirtoa.
- **Uran päätepisteet kirjoitetaan kallistetussa tasossa.** Asennoissa A-90, A90 ja A 0 B 180 tason X on koneen X, tangon suuntaisesti. Käytä kyseisen pinnan X-väliä ja aseta Y nollaksi molemmissa päissä.
- **Yläpintaa vastapäätä oleva pinta on A 0, B 180.** Sivu hyväksyy kenttään **Tool axis A** vain arvot -90:stä 90:een; alueen `-90..90` ulkopuolinen kulma hylätään ilmoituksella, joka mainitsee sen nimeltä ja ohjaa asentoon A 0, B 180. Kirjoita tälle pinnalle A 0 ja B 180. Konetarkistus ja postprosessori lukevat tämän asennon A180:nä.

Kallistettu työvaihe hyväksyy syötetyn geometrian tai kokonaisen mallin. Se hylkää poimitun pinnan tai reunan: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (kallistettu taso ei vielä voi indeksoida poimittua valintaa; poimi sen sijaan kokonainen malli). Siksi tässä kappaleessa käytetään syötettyjä uria.

<a id="check-it"></a>

## Tarkista se

Napsauta {{ <icon name="act-show-paths" /> }} **Paths** ja katso jokaista työstörataa: yksi työstökerta kullakin neljästä pinnasta ja yksi työstökerta yläpinnan poikki.

Kun ajat postprosessorin, CamCraft tekee indeksoidulle ohjelmalle nämä tarkistukset:

- **Konetarkistus.** Jokaisen A-kulman on oltava konetiedostossa määritellyllä liikealueella.
- **Indeksoinnin pyörähdys.** Ennen jokaista indeksointia ohjelma nostaa Z-akselin liikealueen yläpäähän. Tarkistus varmistaa, että työkalun kärki pysyy 5 mm:n varalla vapaana siitä säteestä, jonka aihio ja kappale pyyhkäisevät, kun A kääntyy. Se käyttää konetiedoston arvoa `nose_to_axis`. Se ei tunne istukkaasi eikä sen leukoja. Sen täytyy myös tietää, missä G54 on A-keskilinjaan nähden. Napsauta asetuksen **Machine**-riviä ja valitse **This setup states its WCS origin from the rotary pivot**. X, Y ja Z ovat aluksi 0: tässä työssä G54 Y0 Z0 on A-keskilinjalla, joten säilytä ne. Ilman tätä postprosessorin ajo hylätään (`rotary pivot not stated`).
- **Varsi ja työkalunpidin.** Työkalun varsi ja pidin tarkistetaan aihiota ja kappaletta vasten kallistettujen liikkeiden ajalta.

Aihionäyttö voi näyttää, miten kallistettu työkalu poistaa materiaalia. Aihioarvio ei arvioi kallistettua ohjelmaa. Kuva, joka saadaan toiminnosta {{ <icon name="act-simulate" /> }} **Simulate**, ei ole ylileikkaustarkistus. **Deviate** ja postprosessorin tulos ilmoittavat, että aihiota ei arvioitu. Postprosessorin tuloksessa lukee:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Tämä on ilmoitus siitä, että aihiota ei arvioitu. Se ei ole hyväksyntä. Postprosessori tuottaa ohjelman silti. Tämän kappaleen varmennus on PathPilot-simulaattori ja ajo ilmassa, alla. Katso [Tarkistukset](@/guide/multi-axis/checks.md).

## Aja ohjelma postprosessorilla

Napsauta {{ <icon name="act-post" /> }} **Post** ja tallenna `first-4axis-part.nc`. Tilarivi ilmoittaa viisi työvaihetta ja toistaa "did not judge" (ei arvioitu) -varoituksen. Jos haluat kommentin jokaiseen lauseeseen, valitse ensin Post-sivulla **Explain G-code (add a comment to each block)**.

Ohjelma alkaa tuumayksiköillä, vaihtaa työkaluun T1 ja tekee ensimmäisen indeksoinnin:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Lue se tässä järjestyksessä:

- **Indeksointi.** `G53 G0 Z0` nostaa Z-akselin liikealueen yläpäähän. Sitten `G0 A-90` kääntää pyöröpöytää, yksin omalla rivillään. Yhdessäkään lastuavassa liikkeessä ei ole A-sanaa.
- **Kaksi huomautusta** ennen ensimmäistä indeksointia kertovat käyttäjälle, missä G54:n täytyy olla ja että ohjelmaan ei kirjoiteta lukituskoodia. microARC 4:ssä ei ole lukitusta.
- **Lastuaminen.** Indeksoinnin jälkeen Z on etäisyys keskilinjasta. Asennossa A-90 työkalun keskipiste liikkuu kohdasta X-0.9 kohtaan X-0.4 korkeudella Z0.355. Tangon pinta korkeudella Z0.375 on aihion yläpinta.
- Kara pysyy päällä. Neljä tasopintaa käyttävät työkalua T1 nopeudella 6000 rpm. Niiden välissä ohjelma ei kirjoita komentoa `M5`, ei uutta komentoa `S6000 M3` eikä komentoa `M9`. Vain indeksointi nostaa Z:n liikealueen ylärajalle.

Jokainen indeksointi tuo oman pintansa työkalua kohti. Vertaa kunkin tasopinnan kahden `G1`-rivin X-päätepisteitä ja Z-korkeutta. Y pysyy nollassa, koska jokainen työstökerta kulkee pintansa keskellä. Asennon A 0, B 180 postprosessori kirjoittaa muodossa A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Poikittaisuraa varten vaihdetaan työkalu T2. Työkalunvaihto alkaa komennolla `G30`, ja `G30` ilman akselisanoja siirtää jokaisen akselin, myös A:n, tallennettuun G30-asemaan. Siksi työvaihe ilmoittaa indeksointinsa uudelleen työkalunvaihdon jälkeen:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Ura syvenee 0.010 in askelin korkeuteen Z0.345, ja ohjelma päättyy Z liikealueen ylärajalla. Se ei kirjoita lopussa komentoa `G30` eikä A-liikettä. Viimeinen työvaihe on asennossa A0, joten kiertopöytä jää asentoon A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Varmista ohjelma PathPilot-simulaattorissa

CamCraftin aihiosimulointi ei arvioi tätä ohjelmaa, joten aja se PathPilot-simulaattorissa ennen koneella ajamista. Tormachin PathPilot HUB -palvelussa on 770MX-simulaattori.

1. Käynnistä 770MX-simulaattori. Valitse PathPilotin asetuksissa microARC 4 4. akseliksi. Tormachin microARC 4 -dokumenteissa on ohjeet vaiheittain.
2. Syötä T1 ja T2 työkalutaulukkoon ja anna kummallekin pituus.
3. Aseta G54 niin, että ohjelmalla on tilaa: Z0 on tangon keskikohta, ja lastuaminen tapahtuu suunnilleen korkeudella Z0.36.
4. Lataa `first-4axis-part.nc` ja aja se.

Tarkista nämä kohdat:

- Ohjelma latautuu ilman virhettä ja ajaa komentoon `M30` asti.
- Indeksointirivejä on viisi, tässä järjestyksessä: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` on rivi ennen jokaista indeksointia, ja Z on liikealueen ylärajalla, kun A kääntyy.
- A kääntyy vain omalla rivillään. A:n asema ei muutu `G1`-liikkeen aikana.
- Jokaisessa A-kulmassa tasopinta noudattaa kyseisen pinnan X-väliä ja Z-korkeutta.

## Koneella

Simulaattori ei näytä istukkaasi, työkalujesi pituuksia eikä suuntaa, johon kiertopöytäsi kääntyy. Tee nämä vaiheet järjestyksessä:

1. **Tarkista A:n suunta.** Aja MDI-tilassa `G0 A90` asennosta A0 niin, että työkalu on reilusti irti. Tangon sen puolen, joka oli sinuun päin (etupuoli), täytyy kääntyä ylös. Jos takapuoli nousee ylös, pysäytä: suunta on tällä postprosessorilla käänteinen. Älä aja ohjelmaa.
2. **Tarkista kiinnitysholkin mutteri suhteessa istukkaan.** A90-tasopinta ulottuu pisimmälle istukkaa kohti. Sen työkalun keskipiste saavuttaa kohdan X-1 korkeudella Z0.357. Tarkista mutterin varmuusetäisyys tässä asemassa niin, että tankoa on 1.5 in leukojen ulkopuolella.
3. **Tarkista pyörähdystila Z:n ylärajalla.** Aja Z käsiajolla ylös (`G53 G0 Z0`) ja varmista, että työkalun kärki ja mutteri eivät osu tankoon, istukkaan eivätkä leukoihin A:n yhden täyden kierroksen aikana. Indeksoinnin pyörähdystarkistus tuntee vain aihion ja kappaleen.
4. **Tunne G30-asemasi.** Jokainen työkalunvaihto siirtyy tallennettuun G30-asemaan, ja A voi kääntyä siellä. Pidä tallennettu G30 Z liikealueen ylärajalla ja varmista, että työkalu ei osu kappaleeseen tallennetussa A-asemassa.
5. **Aja ensin ilmassa.** Siirrä G54 Z:aa 1 in ylös ja aja ohjelma pienellä syötön ja pikaliikkeen prosenttisäädöllä, lause kerrallaan (single block). Seuraa jokaista `G0 A`-riviä.
6. **Lastua.** Palauta sitten G54 Z ja lastua kappale. Pidä käsi syötön pysäytyksen (feed hold) painikkeella. Mittaa kohdassa X-0.68 in A-90- ja A90-tasopintojen välinen mitta, 0.712 in. Mittaa kohdassa X-0.35 in A0- ja A180-tasopintojen välinen mitta, 0.714 in.

<a id="what-the-post-refuses"></a>

## Mitä postprosessori hylkää

Postprosessori `tormach.cps` indeksoi A:ta työvaiheiden välillä. Se käsittelee myös työvaiheen, joka kääntää A:ta lastuamisen aikana (jatkuva 4-akselinen, esimerkiksi Rotary Parallel): A:n lukema jatkaa kasvuaan yli 360:n, ja A:ta kääntävät liikkeet ajetaan tilassa `G93`. Se hylkää seuraavat tapaukset nimeämällä ne eikä kirjoita tiedostoa:

| Tapaus | Hylkäysilmoitus sisältää |
|---|---|
| A muuttuu yhden työvaiheen sisällä, mutta konetiedosto ei ilmoita A:n nopeutta | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A pyörii jatkuvasti samaan suuntaan yli A:n liikealueen (A:n lukema jatkaa kasvuaan, PathPilot ei aloita sitä alusta) | `A counts on through 360` |
| Kallistus, jota X:n ympäri kääntyvä A ei pysty tekemään (B- tai C-kallistuma) | `the A axis about X cannot reach it` |
| A-kulma, joka on konetiedoston liikealueen ulkopuolella | `is beyond the A axis travel` |
| Kaari indeksoidussa työvaiheessa | `arc on an indexed A` ... `the indexed frame posts lines only` |

Jatkuva 4-akselinen tulostus microARC 4:lle on tuettu. Neljä käsin kirjoitettua liiketestiä PathPilot-simulaattorissa vahvistaa ohjauksen toiminnan. Postprosessoitu jatkuva ohjelma vaatii vielä simulaattoriajon ja tarkistuksen laitteistolla. Aja jatkuva ohjelma hitaasti ilmassa ennen kuin lastuat sillä.

Indeksoidun työstön muut nykyiset rajoitukset:

- Drill ei hyväksy kallistusta, joten sivupinnassa oleva reikä ei ole poraustyökierto. Katso [Indeksoitu työstö](@/guide/multi-axis/indexed.md).
- Aihiosimulointi ei arvioi kallistettua ohjelmaa (ks. yllä).

## Lisättävät kuvat

Käyttöliittymän kuvakaappaus ilman näyttöä (headless) on käytettävissä. Nämä oppaan kuvat on vielä kaapattava ja tarkistettava:

- Tanko, aihion laatikko ja nollapisteen siirto A:n keskilinjalla.
- Heights-välilehti, jossa **Tilted plane (3+2)** on valittuna Flat A90:lle.
- Viisi työstörataa, kun **Paths** on päällä.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
