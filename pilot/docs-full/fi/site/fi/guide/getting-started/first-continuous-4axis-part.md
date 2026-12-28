+++
title = "Ensimmäinen jatkuva 4-akselinen ohjelmasi"
description = "Valmistele Rotary Parallel -ohjelma Tormach 770MX:lle ja microARC 4:lle, luo se postprosessorilla ja aja se ilmassa, kun A-akseli kääntyy syöttöliikkeiden aikana."
weight = 7
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä opas vie yhden pienen työn alusta loppuun **Tormach 770MX** -koneella, jossa on **microARC 4** -kiertopöytä (kiertoakseli): Rotary Parallel -työstökerta pyöreää tankoa pitkin. Työ on *jatkuvaa* 4-akselista työstöä: A-akseli kääntyy työvaiheen aikana, ja joissakin syöttöliikkeissä se kääntyy yhtä aikaa X:n, Y:n ja Z:n kanssa. *Indeksoidusta* työstöstä, jossa A pysähtyy ennen jokaista lastuamista, kerrotaan kohdassa [Ensimmäinen 4-akselinen kappaleesi](@/guide/getting-started/first-4axis-part.md).

**Aja tämä ohjelma ilmassa ennen kuin lastuat sillä tankoa.** Opas käy läpi ajon PathPilot-simulaattorissa ja ilma-ajon ilman tankoa istukassa, ja vasta sitten lastuamisen. Nämä kaksi ajoa osoittavat sen, mikä jatkuvan ohjelman on osoitettava ensin: että ohjaus lukee A-sanat, `G93`-syötöt ja paluun tilaan `G94` niin kuin postprosessori ne kirjoitti.

Tanko jatkuu mallin ohi istukan leukoihin. Siksi Rotary Parallel jättää mallin istukan puoleisen päätypinnan työstämättä: työstökerta alas sitä pintaa pitkin lastuaisi tangon poikki. Katso [Istukan puoleinen päätypinta](#the-chuck-side-end-face).

Postprosessorin `tormach.cps` jatkuva tulostus kirjoitettiin neljän PathPilot-simulaattorissa tehdyn testiliikkeen perusteella. Yhtään kokonaista ohjelmaa ei ole vielä ajettu simulaattorissa eikä koneella.

Tarvitset konetiedoston `tormach-770mx-microarc4.mch` ja postprosessorin `tormach.cps`. Molemmat toimitetaan CamCraftin mukana koneena `Tormach 770MX + microARC 4` ja postprosessorina `Tormach PathPilot`.

Oheistiedostot tietovarastossa:

- `examples/first-continuous-4axis-part.camproj`: valmis projekti.
- `examples/models/first-continuous-4axis-part.obj`: malli.
- `examples/first-continuous-4axis-part.nc`: ohjelma, jonka projektista tuottaa postprosessori. Jokainen tämän sivun G-koodiote on kopioitu tästä tiedostosta.

Avaa projekti sovelluksessa toiminnolla **Open** tai aja se postprosessorin läpi [komentoriviltä](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Läpikäynnissä istukka on työpöydän vasemmalla puolella. Jos kiertoakseli on oikealla puolella, katso [Kiertoakseli työpöydän oikealla puolella](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Työ ja tangon kiinnitys

Aihio on 3/4 in pyörötanko microARC 4 -istukassa, ja sitä on 2 in leukojen ulkopuolella. Malli on tavallinen lieriö, halkaisija 0.680 in ja pituus 1.25 in, tangon vapaassa päässä. Yksi työvaihe, Rotary Parallel -työstökerta 1/8 in pallojyrsimellä (varsijyrsin), viimeistelee mallin.

![Sivu- ja päätykuvanto tangosta istukassa: G54 X0 vapaassa päätypinnassa, Y0 ja Z0 A:n keskilinjalla sekä malli katkoviivaääriviivana.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Tangon akseli on X-akseli, koska microARC 4 kääntyy X:n ympäri. Nollapisteen siirto G54 on tangon vapaassa päässä, A:n keskilinjalla.

## Kone, postprosessori ja yksikkö

1. **Kiinnitä kone.** Napsauta selaimessa **Machine**-riviä. Valitse **Library**-luettelosta `Tormach 770MX + microARC 4`.
2. **Valitse postprosessori.** Napsauta selaimessa **Post**-riviä ja valitse luettelosta `Tormach PathPilot`.
3. **Aseta yksikkö.** Valitse samalla sivulla **Program units** -rivillä **Inches**. Tämä ohjelma alkaa komennolla `G20`.

Konetiedosto ilmoittaa neljä asiaa A-akselista. Vertaa jokaista omaan koneeseesi ennen kuin luotat ohjelmaan:

| Konetiedostossa | Arvo | Mikä käyttää sitä |
|---|---|---|
| A-kiertoakseli X:n ympäri | `axis` 1, 0, 0 | Työvaiheen sovitetun akselin on oltava tällä suoralla. Postprosessoitu kirjain on A. |
| A:n liikealue | Ei ilmoitettu | Mukana toimitettu tiedosto sallii jatkuvasti kasvavat A-lukemat. Se ei anna A:n asemarajaa konetarkistukselle eikä postprosessorille. |
| `nose_to_axis` | 10.6 (tuumaa) | [Indeksoinnin pyörähdystarkistus](@/guide/multi-axis/checks.md). Arvo on luettelon mukainen etäisyys karan nokasta A:n keskilinjaan Z:n ylärajalla. |
| A `max_normal_speed` | 360 (astetta minuutissa) | Postprosessori rajoittaa A:n jokaisen kääntöliikkeen tähän nopeuteen. Konetiedosto, jossa ei ole A:n nopeutta, hylätään. |

A:n nopeus 360 astetta minuutissa on nopeus, jolla PathPilot-simulaattori ajoi testiliikkeet. Se ei ole Tormachin ilmoittama arvo. A:n liikealuetta ei ole ilmoitettu mukana toimitetussa tiedostossa eikä tässä esimerkkiprojektissa. Tämä ei varmista PathPilotin asetuksia eikä koneen kaapeleita ja kappaleen kiinnitysvälineitä. Jos koneessasi on muut arvot, muokkaa konetiedoston kopiota: katso [Konetyypit](@/guide/check-and-post/machines.md).

## Malli, aihio ja työkappaleen nollapiste

1. **Tuo malli.** Valitse **File** > **Import model…** ja valitse `examples/models/first-continuous-4axis-part.obj`. OBJ-tiedostossa ei ole yksikköä, ja CamCraft lukee sen luvut millimetreinä. Mallin akseli on X-akseli. Mallin vapaa pää on kohdassa X 0, ja akseli kulkee pisteen Y 0, Z 0 kautta.
2. **Määritä aihio.** Avaa **Setup**-ryhmän valikko (napsauta sen nimeä painikkeiden alla) ja valitse {{ <icon name="tree-stock" /> }} **Stock**. Valitse **Box** ja **Fixed size**. Kirjoita **Length (X)** 2, **Width (Y)** 0.75 ja **Height (Z)** 0.75 sekä sitten kohdassa **Position and rotation** **X center** -1, **Y center** 0 ja **Z bottom** -0.375. Kukin arvo tulee voimaan, kun poistut sen kentästä. Laatikko on se tangon 2 in pitkä osa, joka on leukojen ulkopuolella. Cylinder-aihio on aina Z-akselin suuntainen, joten se ei voi olla X-akselin suuntainen tanko.
3. **Tarkista työkappaleen nollapiste.** Napsauta {{ <icon name="tree-wcs" /> }} **Origin**. Pidä **X origin**, **Y origin** ja **Z origin** (alkupisteen koordinaatit) arvossa 0.

CamCraftille ei kerrota, missä kiertoakseli on. Kiertoakselityövaihe laskee mallista sovitteen pyörähdysakselille, ja tämän akselin on oltava koneen A-akselin linjalla. Postprosessori kääntää sitten jokaisen pisteen työkappaleen nollapisteen ympäri. Siksi G54 Y0:n ja Z0:n on oltava sillä linjalla, jonka ympäri pyöröpöytä kääntyy. Koneella:

- Aseta G54 X0 tangon vapaaseen päätypintaan.
- Etsi A-akselin keskilinja Y-suunnassa: mittaa kellolla istukkaan kiinnitetyn pyörötangon kaksi sivua ja ota niiden keskikohta. Aseta G54 Y0 siihen.
- Etsi A-akselin keskilinja Z-suunnassa: kosketa tangon yläpintaa ja vähennä tangon säde, 0.375 in. Aseta G54 Z0 siihen. Z0 on tangon keskikohta, ei sen yläpinta.
- Tarkista tulos: käännä A-akselia 180 astetta ja mittaa tanko kellolla uudelleen. Jos lukemat poikkeavat toisistaan, tanko ei pyöri istukassa suorassa, ja puolet erotuksesta on keskilinjasi virhe.
- Aseta A arvoon 0 haluamaasi kohtaan. Tässä työssä ei ole piirrettä, joka vaatisi tietyn kulman, mutta ohjelman ensimmäinen A-liike on absoluuttinen.

## Työkalu

Käytä 1/8 in pallojyrsintyyppistä varsijyrsintä. Sen pyöristetty kärki seuraa työstökerran säteittäisiä kosketuspisteitä. Rotary Parallel laskee radat myös tasapäiselle varsijyrsimelle tai nurkkapyöristetylle työkalulle, mutta postprosessori ei voi vielä tuottaa tällaista ohjelmaa: työkalun jättämää materiaalia ei mitata. Jos haluat lastuta kappaleen, käytä pallojyrsintä.

Napsauta {{ <icon name="tools" /> }} **Tools**, sitten **New...** ja **New tool…**. Aseta **Type** arvoon **Ball nose** ja kirjoita nämä arvot:

| Kenttä | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Syöttö (in/min) | 8 |

Valitse **Add tool**. Tämän projektin pyörimisnopeus ja syöttöarvot ovat esimerkin lukuja. Ne eivät ole suositus koneellesi, työkalullesi tai materiaalillesi.

Lastu-ura on pidempi kuin tangon säde, 0.375 in, koska työkalu laskeutuu vapaata päätypintaa pitkin A-akselin keskilinjalle. Katso [Tarkista se](#check-it).

## Työvaihe

Lisää {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** valintanauhan **Multi-axis**-ryhmästä. Aseta sen **Tool**-asetukseksi `BN 1/8`, pallojyrsintyyppinen varsijyrsin, ja **Source**-asetukseksi malli `first-continuous-4axis-part`. Napsauta **Rename**, kirjoita `Journal` ja valitse **Apply name**. Aseta sitten nämä arvot:

| Välilehti | Asetus | Arvo |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (kytke **Auto** pois) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | päällä |

Napsauta {{ <icon name="act-generate" /> }} **Generate**.

Seuraavat kohdat selittävät luvut:

- **Varmuuskorkeus on tässä säde.** Rotary Parallel tulkitsee arvon **Clearance Z** etäisyydeksi tangon akselista. 0.875 in on 1/2 in tangon ulkopinnan ulkopuolella. Työkalu siirtyy tälle säteelle ennen kuin A kääntyy kahden työstökerran välillä.
- **Ylä- ja alaraja pitävät mukana koko tangon.** **Bottom Z** on alin piste, jossa työkalu koskettaa tankoa sen ollessa paikallaan vaakasuorassa. Arvolla -0.375 työstökerrat kiertävät koko tangon ympäri. Akselin yläpuolella oleva Bottom Z rajaa lastuamisen tangon yläkaarelle.
- **Toleranssi ja sivuttaissiirto ovat karkeita.** Ne pitävät ohjelman lyhyenä (2871 riviä) ensimmäistä ajoa varten. Ne eivät tuota hyvää pintaa.

Seuraavat kohdat erottavat muut jatkuvat työvaiheet:

- **Rotary Contour** lastuaa renkaita akselinsa suuntaisesti pystyssä seisovan tangon ympäri. Se ei hyväksy X-akselin suuntaisesti makaavaa tankoa vaan ohjaa käyttämään Rotary Parallel -työvaihetta.
- **Rotary Offset** rouhii renkaina tangon ympäri. Jokainen lastuava taso vaatii kaksi A-akselin kierrosta. Mukana toimitettu konetiedosto sallii nyt jatkuvat A-lukemat, joten aiempi -360..360-liikealueesta johtuva hylkäys ei enää päde. Tässä oppaassa silitykseen käytetään Rotary Parallel -työvaihetta. Yhtään Rotary Offset -ajoa koneella ei ole tässä todennettu.
- Mikään työvaihe ei kiedo piirrosta (tekstiä tai urakuviota) lieriön ympärille. Katso [Jatkuva 4-akselinen työstö](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Tarkista se

Napsauta {{ <icon name="act-show-paths" /> }} **Paths** ja katso työstörataa. Alla oleva kuva näyttää postprosessorin tuottaman ohjelman jokaisen liikkeen: X on tangon suunnassa ja A-kulma sivulla ylöspäin.

![Ohjelman jokainen liike auki levitettynä: syötöllä ajettavat työstökerrat, jotka kulkevat tankoa pitkin yhdessä A-kulmassa, kääntävät A-akselia vapaan päätypinnan yli ja palaavat toisessa kulmassa, sekä pikaliikkeet istukan puoleisessa päässä.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Syöttöliikkeet muodostavat työstökerrat tankoa pitkin. Yksi työstökerta kulkee tankoa pitkin yhdessä A-kulmassa. Vapaassa päässä se jatkaa mallin pään ohi, kääntää A-akselia päätypinnan yli ja palaa toisessa kulmassa. Istukan puoleisessa päässä työkalu pysähtyy kohtaan X-1.25, siirtyy ulos varmuussäteelle, kääntää siellä A-akselia pikaliikkeillä pienin askelin ja palaa takaisin sisään.

**Vapaa päätypinta.** Vapaassa päässä työstökerrat jatkuvat 1/16 in (työkalun säteen verran) mallin ohi, ja siellä työkalu laskeutuu päätypintaa pitkin A-akselin keskilinjalle: ohjelmassa on syöttöliikkeitä kohdassa X0.0625, joissa Z on alle 0. Tässä työkalu liikkuu tyhjässä, koska aihio päättyy kohtaan X0.

<a id="the-chuck-side-end-face"></a>

### Istukan puoleinen päätypinta

Istukan päässä aihio jatkuu 3/4 in mallin ohi leukojen sisään. Tätä päätypintaa alas kulkeva työstökerta tekisi 1/8 in leveän uran tangon ulkopinnasta sen keskelle, ja kappale irtoaisi tangosta. Rotary Parallel lukee aihion ja jättää kyseisen päätypinnan työstämättä. Ohjelmassa ei ole syöttöliikettä kohdan X-1.25 ohi, ja kohdassa X-1.25 työkalu pysyy mallin säteellä. Työvaihe ilmoittaa tämän huomautuksessa millimetreinä:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Sääntö on seuraava. Kun aihio jatkuu mallin pään ohi enemmän kuin yhden työkalun halkaisijan verran, pallon keskipiste ei mene mallin kyseisen pään ohi. Puolet pallosta menee sen ohi, ja siellä se ei lastua mallin pintaa syvemmälle. Kun aihio päättyy samaan kohtaan kuin malli tai jatkuu enintään yhden työkalun halkaisijan verran, päätypinta lastutaan keskilinjalle asti kuten vapaassa päässä.

Työvaiheessa on toinen huomautus. Sen mukaan työstökerrat kiertävät koko tangon ympäri, joten koneen on käännettävä kappaletta täysi A-akselin kierros:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft tuntee vain määrittämäsi aihion. Tee aihiosta yhtä pitkä kuin leukojen ulkopuolella oleva tanko. Jos aihio päättyy samaan kohtaan kuin malli, CamCraft tulkitsee kohdan tyhjäksi ja ohjelma lastuaa tangon poikki.

Kun ajat postprosessorin, CamCraft tekee myös nämä tarkistukset:

- **Konetarkistus.** Jos konetiedosto ilmoittaa A-akselin liikealueen, jokaisen A-kulman on oltava tällä liikealueella. Mukana toimitettu tiedosto ja tämä esimerkki eivät ilmoita A-akselin liikealuetta, joten tämä tarkistus ei anna A-akselille asentorajaa.
- **Säteittäinen tarkistus.** Kun työvaihe luodaan, terä tarkistetaan mallia vasten sen varalta, että se lastuaisi malliin (ylileikkaus).

Aihion näyttö voi näyttää materiaalin poistumisen kappaleen kääntyessä. Aihion arviointi ei arvioi kiertoakseliohjelmaa. Kuva, joka on saatu toiminnolla {{ <icon name="act-simulate" /> }} **Simulate**, ei ole ylileikkaustarkistus. **Deviate** ja postprosessorin tulos ilmoittavat, että aihiota ei arvioitu. Postprosessorin tulos alkaa näin:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Tämä on ilmoitus siitä, että aihiota ei arvioitu. Se ei ole hyväksyntä. Postprosessori tuottaa ohjelman silti. Katso [Tarkistukset](@/guide/multi-axis/checks.md).

## Aja ohjelma postprosessorilla

Napsauta {{ <icon name="act-post" /> }} **Post** ja tallenna `first-continuous-4axis-part.nc`. Ohjelma alkaa kuten indeksoitu ohjelma: Z siirtyy liikealueen yläpäähän, ja A siirtyy ensimmäiseen kulmaansa omalla rivillään.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Ensimmäisen A-liikkeen jälkeen Z on etäisyys A-akselin keskilinjasta. Ensimmäinen työstökerta on kohdassa Z0.3399, joka on mallin säde. Liike, joka ei käännä A-akselia, on tavallinen `G94`-liike: sen F-sana on tuumaa minuutissa.

### Liike, joka kääntää A-akselia yhdessä X-, Y- ja Z-akselien kanssa: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprosessori kirjoittaa koodin `G93` ensimmäiseen syöttöliikkeeseen, joka kääntää A-akselia yhdessä X-, Y- tai Z-akselin kanssa. `G93` on käänteisaikasyöttö: F-sana ei ole nopeus. Se on 1 jaettuna liikkeen ajalla minuutteina, ja jokaisella `G93`-rivillä on oma F-sanansa.

- `F7.347` tarkoittaa 1/7.347 minuuttia eli noin 8.2 sekuntia liikkeelle, jonka pituus on 1.089 in. Se vastaa työvaiheen syöttöarvoa 8 in/min.
- Lyhyellä liikkeellä on suuri F-sana. `F812.641` on 0.07 sekunnin liike. Suuri F-sana `G93`-tilassa ei tarkoita suurta nopeutta.

Postprosessori käyttää `G93`-tilaa sen vuoksi, mitä PathPilot-simulaattori teki toisessa tilassa. Tilassa `G94` liike `G1 X4 A180 F20` kesti 12 sekuntia: ohjaus sovelsi F-arvoa vain X-, Y-, Z-matkaan, ja A kulki mukana samassa ajassa (Hub-lukema 2). Liike, jossa X-, Y-, Z-matka on pieni ja A:n kääntö suuri, ajaisi silloin A:ta niin nopeasti kuin lyhyt matka sallii. Tilassa `G93` postprosessori ilmoittaa jokaisen liikkeen ajan. Simulaattori hyväksyi `G93`-koodin ja ajoi liikkeen `G93 G1 X4 A180 F5` 12 sekunnissa, mikä on 1/5 minuuttia (Hub-lukema 3).

### A-akselin nopeusraja ja liike, joka kääntää vain A:ta

Postprosessori antaa jokaiselle liikkeelle pidemmän kahdesta ajasta: ajan, jonka työkalu tarvitsee kulkeakseen ratansa työvaiheen syöttöarvolla, ja ajan, jonka A tarvitsee kääntyäkseen konetiedoston A-nopeudella. Radan pituuden yläraja sisältää pyöristettyjen XYZ- ja A-sanojen välisen kaarevan liikeradan kappaleeseen nähden. Pyöristys tekee liikkeestä hitaamman, ei nopeampaa.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Nämä liikkeet ovat vapaan pään otsapinnalla, jossa rata on lyhyt ja A:n kääntö suuri. A-nopeus määrää ajan: kulmasta A186.086 kulmaan A183.75 on 2.336 astetta, ja 2.336 x 154.109 on 360 astetta minuutissa.
- `G94` on omalla rivillään ennen liikettä, joka ei ole `G93`-syöttöliike.
- `G1 A182.334 F360` kääntää vain A:ta. Se pysyy `G94`-tilassa, ja sen F-sana on astetta minuutissa: simulaattorissa `G1 A180 F360` kesti 30 sekuntia (Hub-lukema 4).
- `G93` on seuraavassa liikkeessä, joka kääntää A:ta yhdessä X-, Y- tai Z-akselin kanssa.

### A:n laskenta jatkuu

Sama ote kulkee 180 asteen ohi: A182.334, A180, A178.582. Postprosessori ei kirjoita A-177.666 ennen 180 astetta olevalle kulmalle. Simulaattorissa liike `G1 A10 F360` käänsi kulmasta A350 A:ta takaisin 340 astetta ja pysähtyi kohtaan 10 (Hub-lukema 1): PathPilot lukee A:n pelkkänä astelukuna. Se ei aloita alusta 360 asteen kohdalla eikä valitse lyhintä reittiä. Siksi jokainen A-sana on edellistä kulmaa lähinnä oleva kulma, ja laskenta jatkuu 180:n ja 360:n yli.

![Ohjelman jokaisen rivin A-sana: se pysyy välillä -85.741 ja 265.687 astetta; kaavion asteikko ei ole koneen raja, ja G93-tilan rivit on merkitty alapuolelle.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Tässä ohjelmassa A pysyy välillä -85.741 ja 265.687 astetta. Ohjelma, joka kääntyy mukautetussa konetiedostossa olevan rajan yli, hylätään. Mukana toimitetussa tiedostossa ei ole tällaista A-rajaa. Postprosessori ei kirjoita työvaiheen sisään kiertymän takaisinpurkua.

### Työvaiheen loppu

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` palaa voimaan ennen viimeistä pikaliikettä, joten mikään työvaihe ei pääty `G93`-tilaan. Ohjelma päättyy niin, että Z on liikealueen yläpäässä ja A viimeisessä kulmassaan, 265.686. Pidemmän ohjelman seuraava työvaihe nostaa Z:n ja ilmoittaa oman ensimmäisen A-kulmansa väliltä -180 ja 180.

<a id="what-the-post-refuses"></a>

## Mitä postprosessori hylkää

`tormach.cps` hylkää seuraavat tapaukset, nimeää ne eikä kirjoita tiedostoa:

| Tapaus | Hylkäysilmoitus sisältää |
|---|---|
| A muuttuu yhden työvaiheen sisällä, mutta konetiedosto ei ilmoita A:n nopeutta | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A kääntyy yli mukautetussa konetiedostossa ilmoitetun A-liikealueen | `A counts on through 360 (PathPilot does not roll A over)` |
| Kaari, kiinteä työkierto tai kosketusjärjestelmän liike, joka kääntäisi A:ta | `the post writes a turning A on straight G0 / G1 moves only` |
| Liike, joka kääntää A:ta alkupisteestä, jota postprosessori ei tunne | `its path and time cannot be judged` |
| Liike, joka kääntää A:ta ja jota ei voi jakaa niin hienoksi, että se pysyisi radallaan | `still bows` |
| Kallistus, jota X:n ympäri kääntyvä A ei pysty tekemään (B- tai C-kallistuma) | `the A axis about X cannot reach it` |

Toiseksi viimeinen rivi koskee kahden pisteen välistä rataa. Kone liikuttaa X-, Y- ja Z-akseleita suoraviivaisesti samalla kun A kääntyy, joten työkalu ei kulje suoraan kappaleen poikki. Postprosessori jakaa jokaisen tällaisen liikkeen lyhyemmiksi liikkeiksi, kunnes virhe on alle 0.0002 in. Tästä syystä ohjelmassa on paljon lyhyitä `G93`-rivejä.

Hylkäys ei ole virhe projektissasi. Se kertoo, että postprosessori ei voi kirjoittaa tähän tapaukseen turvallista ohjelmaa. Katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

## Varmista ohjelma PathPilot-simulaattorissa

Aja ohjelma PathPilot-simulaattorissa ennen koneella ajamista. Tormachin PathPilot HUB sisältää 770MX-simulaattorin.

1. Käynnistä 770MX-simulaattori. Ota 4. akseli käyttöön PathPilotin asetuksissa. Neljä testiliikettä ajettiin PathPilot-versiolla v2.14.4 ja 4. akselin tyypillä `4" 4th Axis`. Tormachin microARC 4 -dokumentit antavat konetta koskevat vaiheet.
2. Syötä T1 työkalutaulukkoon pituuden kanssa.
3. Aseta G54 niin, että ohjelmalla on tilaa: Z0 on A-akselin keskilinja, ja työkalu menee kohdasta Z0.875 alas hieman Z0:n alapuolelle.
4. Lataa `first-continuous-4axis-part.nc` ja aja se.

Tarkista seuraavat kohdat. Kun haluat raportoida tuloksen, avaa uusi issue, jossa ilmoitat CamCraft- ja PathPilot-versiot, käytetyn ohjelman ja havaintosi:

- Ohjelma latautuu ilman virhettä `G93`- tai `G94`-rivillä ja ajaa kohtaan `M30` saakka.
- Rivillä 2686 A-asema on 180. Sitä edeltävillä riveillä A on 183.75 ja 182.334. Seuraavilla riveillä se laskee arvoihin 178.582 ja 176.25. Se ei kulje 0:n kautta.
- A-asema pysyy välillä -85.741 ja 265.687.
- Rivi 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, kestää noin 8 sekuntia.
- Ohjelman jälkeen ohjaus on `G94`-tilassa.

## Koneella: lause kerrallaan, sitten ajo ilmassa ilman lastuamista

Simulaattori ei näytä istukkaasi, työkalusi pituutta eikä suuntaa, johon työpöytäsi kääntyy. Aseta nollapisteen siirto tangon ollessa istukassa, kuten edellä on kuvattu. Ota sitten tanko pois ja tee seuraavat vaiheet järjestyksessä.

1. **Tarkista A:n suunta.** Laita istukkaan tanko tai osoitin vain tätä vaihetta varten. Aja MDI-tilassa `G0 A90` kulmasta A0 niin, että työkalu on reilusti irti. Sinua kohti olleen sivun (etusivun) täytyy tulla ylös. Jos takasivu nousee ylös, pysäytä: suunta on tälle postprosessorille päinvastainen. Älä aja ohjelmaa.
2. **Tyhjennä istukka.** Ohjelma menee kohtaan X-1.25, ja leuat ovat kohdassa X-2. Varmista, että kiinnitysholkin mutteri ei osu istukan runkoon eikä leukoihin kyseisessä X-kohdassa, kun työkalu on tangon säteen kohdalla.
3. **Tunne G30-asemasi.** Työkalunvaihto siirtyy tallennettuun G30-asemaan, ja A voi kääntyä siellä. Pidä tallennettu G30:n Z liikealueen yläpäässä.
4. **Aja alku lause kerrallaan.** Säädä syötön ja pikaliikkeen korjaussäätimet pienelle. Etene riveittäin ensimmäiselle `G93`-riville (rivi 255). Tarkkaile, että `G53 G0 Z0` nostaa Z:n ennen koodia `G0 A44.604` ja että jokainen kahden työstökerran välinen pikaliike on korkeudella Z0.875.
5. **Aja koko ohjelma ilmassa.** Pidä istukka tyhjänä ja korjaussäätimet pienellä, käsi syötön pysäytyksen (feed hold) päällä. Tarkkaile, että A-asema ohittaa arvon 180 lähellä riviä 2686 ilman hyppäystä.
6. **Lastua vasta onnistuneen ilma-ajon jälkeen.** Jos jokin edellä oleva vaihe ei sujunut kuvatulla tavalla, pysäytä: älä laita tankoa istukkaan tätä ohjelmaa varten.

Jos jokainen vaihe sujuu kuvatulla tavalla, koneesi lukee jatkuvan A:n sekä koodit `G93` ja `G94` niin kuin postprosessori ne kirjoittaa. Kirjaa PathPilot-versio ja tulos uuteen issueen yhdessä CamCraft-version ja käytetyn ohjelman kanssa.

## Ennen kuin lastuat tankoa

Ohjelma jättää istukan puoleisen otsapinnan koneistamatta, joten se ei lastua tankoa poikki. Yhtään kokonaista jatkuvaa ohjelmaa ei ole vielä lastuttu koneella. Seuraavat asiat jäävät sinun vastuullesi:

- Projektin aihion täytyy olla istukassa oleva tanko: halkaisija 3/4 in, 2 in ulkona leuoista, vapaa pää kohdassa G54 X0. Jos tanko on pidempi tai paksumpi, muuta aihio ja generoi radat uudelleen.
- Työstökerta poistaa tangon säteeltä 0.035 in yhdellä lastuamisella. Työstökerta, joka alkaa kohdasta X-1.25, alkaa sisäänpistolla tangon pintakerrokseen.
- Nopeus ja syöttöarvot ovat esimerkin lukuja. Ne eivät ole suositus.
- Aja ensimmäinen lastuaminen pienillä korjaussäätimien arvoilla, käsi syötön pysäytyksen (feed hold) päällä.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
