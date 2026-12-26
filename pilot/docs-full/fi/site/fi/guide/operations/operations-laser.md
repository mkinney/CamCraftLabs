+++
title = "Laserleikkaus"
description = "Laser Profile -työvaihe: leikkausura, leikkaussuunta, lähestymis- ja poistumisliikkeet, kiinnityskannakset, teho, tarvittava laserleikkuri ja hylkäykset, joihin todennäköisimmin törmäät."
weight = 8
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on **Laserprofiili** -työvaiheen hakuteos. Se on [työvaiheiden](@/guide/operations/_index.md) valintanauhan **Laser**-ryhmän ainoa tyyppi. Itse välilehdet ja se, mitä napsautus poimii, kerrotaan kyseisellä sivulla; siitä, mitä hylkäys yleisesti tarkoittaa, katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

Pituudet ovat millimetreinä (mm; tuumina tuumadokumentissa), syötöt yksikössä mm/min (in/min), ajat sekunteina ja teho prosentteina laserlähteen enimmäistehosta.

Sininen näyttää työvaiheen liikkeet ja harmaa työkappaleen. Kaaviokuva ei ole luotu NC-rata, eikä sillä ole mittakaavaa.

## Kone, työkalu ja postprosessori

**Laserleikkuri.** Laser Profile tarvitsee asetuksen, jonka kone on laserleikkuri (koneen tyyppi `laser`, katso [Koneet](@/guide/check-and-post/machines.md)).

**Laserpää.** Työkalu on **Laser head**, ja sen halkaisija on leikkausuran leveys. Aloitusluettelossa on `LZ-KERF-020` (leikkausura 0.2 mm). Muu työkalutyyppi hylätään ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Grbl 1.1 Laser -postprosessori.** Mukana toimitettava konemalli `Grbl laser cutter (template)` (koneen tila **Laser cutting**) nimeää postprosessorin `Grbl 1.1 Laser`, ja se on ainoa postprosessori, jonka laserleikkuri saa. Jokaista leikkausta varten se kirjoittaa pikaliikkeen pistokohtaan, piston vakioteholla (`M3` sekä pistoajan mittainen `G4`-odotusaika; odotusaikaa ei ole, kun pistoaika on 0), sitten leikkauksen dynaamisella teholla (`M4`) ja ennen seuraavaa pikaliikettä `M5`. S-sana on teho: täysi teho on S1000, ellet muuta postprosessorin valintaa `maxPower`. Ohjelman otsake kehottaa asettamaan ohjaukseen ennen ajoa `$32=1` (lasertila) sekä asetuksen `$30` kyseiseen arvoon.

Postprosessori hylkää seuraavat ja nimeää hylkäyksen syyn ilmoituksessa: osio, jossa ei ole lasertehoa (jyrsintä-, plasma- tai vesileikkausrata), kone, joka ei ole laserleikkuri, karan pyörimisnopeus, jäähdytysneste, **In control** -korjaus (G41/G42), leikkaus, joka muuttaa Z-arvoa, valmis työkierto ja ilmoitetun liikealueen ulkopuolelle menevä leikkaus. Laserleikkurille valittu muu postprosessori hylätään, ja ilmoitus nimeää sen. Aihion simulointi ei arvioi laserin tekemää materiaalinpoistoa.

## Laserprofiili

{{ <icon name="op-laser-profile" /> }} ![Ylhäältä kuvattuna säde leikkaa ensin reiän sen sisäpuolelle tehdystä pistosta ja sitten levyn ääriviivan hukkamateriaaliin tehdystä pistosta.](../../../operation-paths.svg#LaserProfile)

**Käyttö:** kappaleiden leikkaaminen irti tasaisesta levystä lasersäteellä: yksi läpileikkaus ääriviivaa kohti, leikkausuran siirto hukkapuolelle, hukkamateriaalista alkavat lähestymisliikkeet ja reikien leikkaaminen ennen ääriviivaa, joka irrottaa kappaleen. Leikkaus noudattaa samoja sääntöjä kuin [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Poiminnat:** leikattavat suljetut ääriviivat ja avoimet osuudet Geometry-välilehdellä. Ilman poimintoja se leikkaa mallin läpimenevän siluetin. Lähteeksi käy myös kokonainen sijoitettu DXF-profiili: luonnoksen jokainen ketju luetaan sen sijoituksen mukaan, leikkausura on hukkapuolella (ääriviivan ulkopuolella, reiän sisäpuolella), ja reiät leikataan ensin. Virheellinen rengas hylätään, ja ilmoitus nimeää sen. DXF-profiilista poimitut ketjut hylätään edelleen, ja ilmoitus nimeää ne.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Leikkausuran leveys | Laser head: laserpään halkaisija |
| Geometria | Korjaus | Tietokoneessa (siirretty rata, siirto laskettu valmiiksi); tai ohjauksessa (G41/G42) |
| Geometria | Suunta | Ulkoreuna CW, reiät CCW; tai käänteinen: ulkoreuna CCW, reiät CW |
| Geometria | Avoimen osuuden puoli | Keskiviivalla |
| Geometria | Lähetä kaaret viivoina | pois (viivojen toleranssi 0.01, kun päällä) |
| Korkeudet | Varmuusetäisyys (säde pois) / Levyn yläpinta / Levyn alapinta | asetuksesta |
| Työstökerrat | Pidä kiinnityskannaksilla | pois |
| Lähestyminen / Poistumisliike | Lähestymis- ja poistumisliikkeen muoto | Kaari |
| Lähestyminen / Poistumisliike | Lähestymisen pituus / Poistumisliikkeen pituus | 2 / 1 |
| Syötöt | Leikkaussyöttö | 600 |
| Syötöt | Teho | 50 % |
| Syötöt | Pistoaika | 0.5 |

**Leikkausura.** Rata on säteen keskilinja: jokainen leikkausliike kulkee puolen leikkausuran päässä kappaleesta hukkapuolella. Levyn yläpinnan tasolla tehdään yksi läpileikkaus; syvyysaskelia ei ole.

**Kiinnityskannakset.** **Hold with tabs** jättää leikkaamattomia välejä, joiden leveys on **Tab width** ja jotka pitävät kappaleen kiinni levyssä. **Automatic tabs** sijoittaa joko annetun määrän kannaksia tai kannaksen aina annetun jakovälin välein tasaisesti jokaisen ulomman ääriviivan ympärille, etäälle terävistä kulmista. Jakoväliä käytettäessä mikään leikkaus kahden kannaksen välillä ei ole jakoväliä pidempi: jos kannasta on siirrettävä pois kulmasta, CamCraft lisää yhden kannaksen. Kannaksen sijainti kohdistuu siihen ääriviivaan, joka on lähimpänä sen X, Y -kohtaa. Ääriviivakohtainen ohitus antaa pistettään lähimmälle ääriviivalle omat automaattiset kannakset tai ei kannaksia lainkaan. **Suppress an automatic tab** (Passes-välilehti) jättää pois sen automaattisen kannaksen, joka on lähimpänä antamaasi pistettä, enintään kannaksen leveyden ja leikkausuran säteen summan päässä; muut kannakset pysyvät paikoillaan. Piste, joka ei osoita mitään automaattista kannasta, tai kaksi pistettä, jotka osoittavat saman kannaksen, hylätään, ja ilmoitus nimeää ne. MCP:n `edit_operation` asettaa luettelon arvolla `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (Passes-välilehti) siirtää jokaisen ääriviivan ensimmäistä automaattista kannasta tämän matkan leikkaussuuntaan sen pisimmän särmän keskikohdasta; muut seuraavat mukana, lukumäärä säilyy, ja siirto jatkuu ääriviivan ympäri. 0 (oletus) sijoittaa kannakset sinne, missä ne ovat aina olleet. MCP:n `edit_operation` asettaa sen arvolla `{"tabs": {"start_offset": 10}}`.

**Kulmasilmukat ja ylileikkaus.** Kuten [Plasma Profile](@/guide/operations/operations-plasma.md) -työvaiheessa, ulkokulma, jossa leikkaus kääntyy vähintään annetun kulman verran, voi saada hukkamateriaaliin kolmio- tai kaarisilmukan, ja **ylileikkaus** jatkaa jokaisen suljetun ääriviivan leikkaamista sen aloituskohdan ohi. Ne asetetaan MCP:n kautta (`corner_loops` ja `overcut`), ne hylätään, kun käytössä on **In control** -korjaus, ja ne tarkistetaan kappaletta ja sen naapureita vasten leikkausura huomioon ottaen. Silmukka, jolle ei ole tilaa, lyhennetään tai hylätään, jolloin ilmoitus nimeää sen.

**Teho.** Teho ilmoitetaan prosentteina lähteen enimmäistehosta: enemmän kuin 0 ja enintään 100. Sivu nimeää tämän alueen ulkopuolella olevan tehon, ja komento hylkää sen.

**Syötöt.** Ilmoita teho ja syöttö materiaalille ja levyn paksuudelle lähteen leikkausarvojen perusteella. Oletusarvot ovat vain lähtökohta.

**Yleiset hylkäykset:** "laser profile: no contour to cut" (laserprofiili: ei lastuttavaa ääriviivaa); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (laserprofiili: teho on sallitun alueen ulkopuolella); "laser profile: the kerf width must be a positive number (it is ...)" (laserprofiili: leikkausuran leveyden on oltava positiivinen luku); "laser profile: the sheet's bottom (...) stands above its top (...)" (laserprofiili: levyn alapinta on sen yläpintaa ylempänä).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
