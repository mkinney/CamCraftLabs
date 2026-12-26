+++
title = "Mittaus kosketusjärjestelmällä"
description = "Probe-työvaihe eli mittaus kosketusjärjestelmällä: mitä se etsii, sen asetukset ja oletusarvot, mitä se kirjoittaa ohjelmaan sekä mittakärkeä koskevat suojaukset."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on **Probe**-työvaiheen viiteohje. Työvaihe on [työvaiheiden](@/guide/operations/_index.md) valintanauhan **Drilling**-ryhmässä. Itse välilehdistä ja siitä, mitä napsautus valitsee, kerrotaan mainitulla sivulla; siitä, mitä hylkäys yleisesti tarkoittaa, katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

Pituudet ovat yksikössä mm (tuumadokumentissa tuumina), syöttöarvot yksikössä mm/min (in/min).

Sininen näyttää työvaiheen liikkeet, oranssi katkoviiva lähestymisen ja vetäytymisen ja harmaa työkappaleen. Nämä kaaviokuvat eivät ole generoituja NC-ratoja, eikä niillä ole mittakaavaa.

## Probe

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Näkymä kosketusjärjestelmästä, joka lähestyy pintaa, mittaa ja vetäytyy.](../../../operation-paths.svg#Probe)

**Käyttötarkoitus:** kappaleen mittaaminen koneella karaan kiinnitettävällä kosketusjärjestelmällä ja joko nollapisteen siirron asettaminen mittaustuloksen perusteella tai kappaleen tarkistaminen mallia vasten. Se ei leikkaa mitään eikä poista materiaalia.

**Työkalu.** Kosketusjärjestelmä; kaikki muu hylätään: "a probe operation mounts a touch probe, not a ..." (mittaustyövaiheeseen kiinnitetään kosketusjärjestelmä, ei muuta). Mittakärjen kuulan halkaisija on työkalun halkaisija.

**Valinnat.** Yksi Geometry-välilehden piirre antaa työvaiheelle lähtötiedot; valinta kirjoittaa tilan, suunnat ja odotetun kosketuskohdan, ja yksi kumoaminen peruu ne:

- tasainen pinta: **Face**-kosketus pinnan ulospäin osoittavaa normaalia vastaan;
- suora reuna: **Edge**-kosketus reunan alla olevaan sivupintaan;
- kulma: **Outside corner**, yksi X-kosketus ja yksi Y-kosketus;
- pyöreä pystysuora seinä tai reunus: **Bore centre** tai **Boss centre**.

Se, mitä kosketusjärjestelmä ei pysty aidosti koskettamaan, hylätään: "the picked face is not planar - a face touch needs a flat face" (valittu pinta ei ole tasomainen; pinnan kosketus vaatii tasaisen pinnan); "the picked face looks down - the stylus only descends in Z; probe it from a side" (valittu pinta osoittaa alaspäin; mittakärki laskeutuu Z-suunnassa vain alaspäin, joten mittaa se sivulta); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (valittu pinta on vinossa X-, Y- ja Z-suuntiin nähden; kosketusjärjestelmä koskettaa akselin suunnassa); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (valittu seinä ei ole pystysuora; reiän tai tapin keskipiste etsitään pystysuorasta pyöreästä seinästä).

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Etsittävä kohde | Tasopinta (Reuna, Ulkokulma, Reiän keskipiste, Tapin keskipiste, Suorakulmainen tappi / uuma, Suorakulmainen tasku / ura) |
| Geometria | Kosketussuunta | -Z (kulma: X- ja Y-kosketussuunnat, Y-suunnalle +Y) |
| Geometria | Säde (reikä / tappi) | 10 |
| Geometria | Pituus X-suunnassa / leveys Y-suunnassa (suorakulmio) | 0 / 0 (0 ohittaa kyseisen akselin) |
| Geometria | Odotettu kosketuskohta X / Y / Z | 0, 0, 0 (valinta asettaa sen) |
| Korkeudet | Varmuusetäisyys (turvataso) | 25 aihion yläpinnan yläpuolella |
| Työstökerrat | Lähestymisen varmuusetäisyys | 5 |
| Työstökerrat | Kosketusjärjestelmän hakumatka | 1 |
| Työstökerrat | Vetäytyminen | 1 |
| Työstökerrat | Syvyys reunan alapuolella / etäisyys kulmasta sisäänpäin | 3 / 5 |
| Syötöt | Hakusyöttö / mittaussyöttö | 300 / 30 |
| Kone | Tulos | Aseta G54 (Raportoi ja pysäytä, Aseta G54–G59) |
| Kone | Toleranssi | 0.5 |

Jokainen kosketus koostuu nopeasta hausta, peräytyksestä ja hitaasta uudesta mittauskosketuksesta; keskipiste on vastakkaisten seinäkosketusten keskiarvo. **Suorakulmaista tappia** (tai uumaa) kosketetaan ulkopuolelta sisäänpäin, kaksi kosketusta X-suunnassa ja kaksi Y-suunnassa; **suorakulmaiseen taskuun** (tai uraan) mennään sen keskeltä ja kosketetaan ulospäin. Koko 0 ohittaa oman akselinsa, joten uumaa tai uraa mitataan vain yhdellä akselilla. Suorakulmio antaa myös mittavirheen jokaisella mitatulla akselilla: kahden laukeamiskohdan välinen etäisyys miinus nimellisetäisyys (mittakärjen kuula kumoutuu pois). Positiivinen arvo tarkoittaa suurempaa piirrettä. Mittavirhe vain raportoidaan; **Tolerance** koskee keskipistettä. **Probe distance** on hakuraja odotetun kosketuskohdan jälkeen, ei määränpää: kosketusjärjestelmä pysähtyy siihen, missä se koskettaa, ja antaa hälytyksen, jos mikään ei ole lauennut siihen mennessä.

**Mitä se kirjoittaa.** Postprosessori kirjoittaa jokaisen kosketuksen mittausliikkeenä (skip), peräytyksen inkrementaalisena liikkeenä siitä kohdasta, jossa mittakärki laukesi, ja kosketusten väliset liikkeet suojattuina liikkeinä, jotka pysähtyvät odottamattomaan kosketukseen. Sitten tulos: asetuksella **Set G54..G59** löydetty sijainti kirjoitetaan kyseiseen nollapisteen siirtoon; asetuksella **Report and stop** mitään ei aseteta. Kummassakin tapauksessa löydetty sijainti, joka on mallista kauempana kuin **Tolerance**, pysäyttää ohjelman ilmoitukseen, ja kosketus, joka ei löydä mitään, antaa hälytyksen.

**Arvot, jotka Tormach (PathPilot) -ohjelma raportoi.** Kaikki arvot ovat ohjelman yksikössä (tuumina G20-ohjelmassa, millimetreinä G21-ohjelmassa). Jokaisella arvolla on tilanäytössä `DEBUG`-rivi, joka nimeää yksikön; ohjelma ei pysähdy sen vuoksi.

| Parametri | Etsittävä kohde | Arvo |
|---|---|---|
| `#190`, `#191` | jokainen tila | kunkin löydetyn akselin poikkeama järjestyksessä X, Y, Z: löydetty sijainti miinus odotettu sijainti. Reikä tai tappi antaa keskipisteen virheen X-suunnassa (`#190`) ja Y-suunnassa (`#191`) |
| `#192` | Reiän keskipiste, tapin keskipiste, X- ja Y-suunnassa mitattu suorakulmio | X-halkaisijan (tai -mitan) virhe: X-kosketusten välillä mitattu halkaisija miinus kaksi kertaa **Radius**, tai suorakulmiolla mitattu pituus miinus **Length in X** |
| `#193` | Reiän keskipiste, tapin keskipiste, X- ja Y-suunnassa mitattu suorakulmio | Y-halkaisijan (tai -mitan) virhe, sama Y-kosketusten välillä |

Positiivinen halkaisijavirhe tarkoittaa reikää tai tappia, joka on nimelliskokoaan suurempi. Halkaisija on kahden vastakkaisen laukeamiskohdan välinen etäisyys plus mittakärjen kuulan halkaisija (reikä) tai miinus se (tappi). Kuulan halkaisija on kosketusjärjestelmätyökalun halkaisija. Halkaisijavirhe vain raportoidaan: siihen ei sovelleta toleranssia, eikä se koskaan muuta nollapisteen siirtoa. Suorakulmion mittavirhe on sama arvo sen kahden vastakkaisen kosketuksen välillä, ja myös sen `DEBUG`-rivillä lukee `DIA ERROR`. Vain yhdellä akselilla mitatulla suorakulmiolla (uuma tai ura) on yksi löydetty akseli: sen poikkeama on `#190` ja mittavirhe `#191`.

Fanuc-, Haas-, Sinumerik-, Mazak-, Doosan DNM- ja Tormach-postprosessorit kirjoittavat kosketusmittauksen. Heidenhain- ja Carvera-postprosessorit hylkäävät kosketusmittauksen. Postprosessoriskripti, joka ei pysty kirjoittamaan mittausliikettä, hylätään nimeltä mainiten ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"; suom. kosketusjärjestelmän työvaihe hylätään). Tormach-postprosessori raportoi reiän, tapin ja suorakulmion mittavirheet. Muut postprosessorit vain asettavat tai tarkistavat keskipisteen.

**Suojatarkistukset.**

- Jokainen mittakärjen liike arvioidaan mallia vasten: jos kuula tulee sädettään lähemmäs kappaletta missä tahansa ennen odotettua kosketuskohtaa tai sen jälkeen, mittakärkeä ajetaan materiaalin läpi. Tämä merkitään ylityöstöksi, ja postprosessorin ajo estetään. Mallinnettu kosketusjärjestelmän runko arvioidaan myös mittakärjen yläpuolelta.
- Kosketusjärjestelmän yli 2 mm:n mittausetäisyys merkitään ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)"; suom. postprosessorin ajoa ei estetä).

**Yleiset hylkäykset:** "the back-off must not exceed the approach clearance" (peräytys ei saa ylittää lähestymisen varmuusetäisyyttä); "probe feeds must be positive and the measuring feed no faster than the seek" (kosketusjärjestelmän syöttöjen on oltava positiivisia, eikä mittaussyöttö saa olla hakusyöttöä nopeampi); "an edge is probed along X or Y, not Z" (reuna mitataan X- tai Y-suunnassa, ei Z-suunnassa); "a corner takes one X touch and one Y touch" (nurkkaan tarvitaan yksi X-kosketus ja yksi Y-kosketus); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (reikään ei mahdu mittakärjen kuula ja sen peräytys); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (suorakulmainen tappi tai tasku tarvitsee koon X- tai Y-suunnassa; nolla ohittaa akselin); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (taskuun ei mahdu X-suunnassa mittakärjen kuula ja sen peräytys); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (turvataso ei ole mitattavan piirteen yläpuolella mittakärjen kuulan ja lähestymisen verran); "the probe tolerance must be positive" (kosketusjärjestelmän toleranssin on oltava positiivinen); "the work offset to set must be one of G54..G59" (asetettavan nollapisteen siirron on oltava jokin luetelluista).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
