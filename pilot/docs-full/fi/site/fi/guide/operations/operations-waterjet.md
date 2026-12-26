+++
title = "Vesileikkaus"
description = "Waterjet Profile -työvaihe: leikkausura, leikkaussuunta, aloitus- ja lopetusliikkeet, kiinnityskannakset, sen tarvitsema vesileikkauskone ja postprosessori sekä todennäköisimmin vastaan tulevat hylkäykset."
weight = 7
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on **Vesileikkausprofiili** -toiminnon viiteohje. Se on [työvaiheiden](@/guide/operations/_index.md) valintanauhan **Waterjet**-ryhmän ainoa laji. Itse välilehdet ja se, mitä napsautus valitsee, kuvataan tuolla sivulla; hylkäyksen yleinen merkitys selitetään sivulla [Hylkäysviestin tulkinta](@/guide/reference/refusals.md).

Pituudet ovat millimetreinä (mm) (tuumadokumentissa tuumina), syötöt yksikössä mm/min (in/min) ja ajat sekunteina.

Sininen näyttää työvaiheen liikkeet, oranssi katkoviiva lähestymisen ja vetäytymisen ja harmaa työkappaleen. Nämä kaaviokuvat eivät ole generoituja NC-ratoja, eikä niillä ole mittakaavaa.

## Kone, työkalu ja postprosessori

**Vesileikkauskone.** Waterjet Profile vaatii asetuksen, jonka kone on vesileikkauskone (katso [Koneet](@/guide/check-and-post/machines.md)).

**Suutin.** Työkalu on **Waterjet nozzle**, ja sen halkaisija on leikkausuran leveys. Muu työkalulaji hylätään ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width").

**Vesileikkauksen postprosessori.** Yleinen ISO-abrasiivivesileikkauksen postprosessori (`waterjet-iso.cps`) palvelee vain vesileikkauskoneita. Se avaa ja sulkee suihkun jokaisen ääriviivan kohdalla, ja se voi lähettää kaaret suorina viivoina ohjaukselle, jossa ei ole G2/G3-toimintoja. Kun postprosessori, josta puuttuvat suihkun koukkufunktiot, kohtaa vesileikkausosion, postprosessorin varoitukset nimeävät sen ("... does not define onJetOn / onJetOff - use a waterjet post").

## Vesileikkausprofiili

{{ <icon name="op-waterjet-profile" /> }} ![Ylhäältä kuvattu suihkun liike hukkamateriaalissa olevasta pistokohdasta kaarevaa aloitusliikettä pitkin ja levyn ulkoprofiilin ympäri.](../../../operation-paths.svg#WaterjetProfile)

**Käyttötarkoitus:** kappaleiden leikkaaminen irti tasolevystä: yksi läpileikkaus ääriviivaa kohti, leikkausuran siirto hukkapuolelle, hukkamateriaalista alkavat aloitusliikkeet ja reiät leikattuina ennen ulkoääriviivaa, joka irrottaa kappaleen.

**Valinnat:** leikattavat suljetut ääriviivat ja avoimet ketjut Geometry-välilehdellä. Ilman valintoja se leikkaa mallin läpimenevän siluetin.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Leikkausuran leveys | Suutin: suuttimen halkaisija |
| Geometria | Korjaus | Tietokoneessa (siirretty rata, siirto laskettu valmiiksi); tai ohjauksessa (G41/G42) |
| Geometria | Suunta | Ulkoreuna CW, reiät CCW; tai käänteinen: ulkoreuna CCW, reiät CW |
| Geometria | Avoimen osuuden puoli | Keskiviivalla |
| Geometria | Lähetä kaaret viivoina | pois (viivojen toleranssi 0.01, kun päällä) |
| Korkeudet | Varmuusetäisyys (suihku pois) / Levyn yläpinta / Levyn alapinta | asetuksesta |
| Työstökerrat | Pidä kiinnityskannaksilla | pois |
| Lähestyminen / Poistumisliike | Lähestymis- ja poistumisliikkeen muoto | Kaari |
| Lähestyminen / Poistumisliike | Lähestymisen pituus / Poistumisliikkeen pituus | 3 / 2 |
| Syötöt | Leikkaussyöttö | 100 |
| Syötöt | Pistoaika / Abrasiivin viive | 1 / 0 |

**Leikkausura.** Rata on suihkun keskikohta: jokainen leikkaava liike kulkee puolen leikkausuran päässä kappaleesta hukkapuolella. Yksi läpileikkaus tehdään levyn yläpinnan tasolla; syvyysportaita ei ole.

**Kiinnityskannakset.** **Hold with tabs** jättää leikkaamattomia välejä, joiden leveys on **Tab width** ja jotka pitävät kappaleen kiinni levyssä. **Automatic tabs** sijoittaa joko annetun määrän kannaksia tai kannaksen aina annetun jakovälin välein tasaisesti jokaisen ulomman ääriviivan ympärille, etäälle terävistä kulmista. Jakoväliä käytettäessä mikään leikkaus kahden kannaksen välillä ei ole jakoväliä pidempi: jos kannasta on siirrettävä pois kulmasta, CamCraft lisää yhden kannaksen. Kannaksen sijainti kohdistuu siihen ääriviivaan, joka on lähimpänä sen X, Y -kohtaa. Ääriviivakohtainen ohitus antaa pistettään lähimmälle ääriviivalle omat automaattiset kannakset tai ei kannaksia lainkaan. **Suppress an automatic tab** (Passes-välilehti) jättää pois sen automaattisen kannaksen, joka on lähimpänä antamaasi pistettä, enintään kannaksen leveyden ja leikkausuran säteen summan päässä; muut kannakset pysyvät paikoillaan. Piste, joka ei osoita mitään automaattista kannasta, tai kaksi pistettä, jotka osoittavat saman kannaksen, hylätään, ja ilmoitus nimeää ne. MCP:n `edit_operation` asettaa luettelon arvolla `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (Passes-välilehti) siirtää jokaisen ääriviivan ensimmäistä automaattista kannasta tämän matkan leikkaussuuntaan sen pisimmän särmän keskikohdasta; muut seuraavat mukana, lukumäärä säilyy, ja siirto jatkuu ääriviivan ympäri. 0 (oletus) sijoittaa kannakset sinne, missä ne ovat aina olleet. MCP:n `edit_operation` asettaa sen arvolla `{"tabs": {"start_offset": 10}}`.

**Kulmasilmukat ja ylileikkaus.** Kuten [Plasma Profile](@/guide/operations/operations-plasma.md) -työvaiheessa, ulkokulma, jossa leikkaus kääntyy vähintään annetun kulman verran, voi saada hukkamateriaaliin kolmio- tai kaarisilmukan, ja **ylileikkaus** jatkaa jokaisen suljetun ääriviivan leikkaamista sen aloituskohdan ohi. Ne asetetaan MCP:n kautta (`corner_loops` ja `overcut`), ne hylätään, kun käytössä on **In control** -korjaus, ja ne tarkistetaan kappaletta ja sen naapureita vasten leikkausura huomioon ottaen. Silmukka, jolle ei ole tilaa, lyhennetään tai hylätään, jolloin ilmoitus nimeää sen.

**Aloitus- ja lopetusliikkeet.** Pisto tehdään hukkamateriaaliin. Liikettä, jolle ei ole tilaa kappaleen vieressä, lyhennetään, ja ahtaaseen reikään pisto tehdään sen keskelle.

**Syötöt.** Anna materiaalin ja levyn paksuuden mukaiset lastuamisarvot suuttimen reseptistä. Oletussyöttö ja oletuspistoaika ovat vain turvallinen lähtökohta.

**Yleisimmät hylkäykset:** "waterjet profile: no contour to cut" (ei leikattavaa ääriviivaa); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (levyn alapinta on sen yläpinnan yläpuolella); "the kerf width must be a positive number (it is ...)" (leikkausuran leveyden on oltava positiivinen luku); "the cut feed must be a positive number (it is ...)" (leikkaussyötön on oltava positiivinen luku).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
