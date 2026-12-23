+++
title = "Plasmaleikkaus"
description = "Plasma Profile -työvaihe: leikkausura, lastuamissuunta, lähestymis- ja poistumisliikkeet, pienet reiät, sen tarvitsemat plasmatyöpöytä ja postprosessori sekä hylkäykset, joihin todennäköisimmin törmäät."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on viiteaineisto toiminnoille **Plasma Profile** ja **Center Punch**, jotka ovat [työvaiheiden](@/guide/operations/_index.md) valintanauhan ryhmässä **Plasma**. Itse välilehdistä ja siitä, mitä napsautus poimii, kerrotaan kyseisellä sivulla; siitä, mitä hylkäys yleisesti tarkoittaa, katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

Pituudet ovat yksikössä mm (tuumadokumentissa tuumina), syöttöarvot yksikössä mm/min (in/min).

Sininen näyttää työvaiheen liikkeet, oranssi katkoviiva lähestymisen ja vetäytymisen ja harmaa työkappaleen. Nämä kaaviokuvat eivät ole generoituja NC-ratoja, eikä niillä ole mittakaavaa.

## Kone, työkalu ja postprosessori

**Plasmatyöpöytä.** Plasma Profile tarvitsee asetuksen, jonka kone on plasmatyöpöytä, kuten sisäänrakennettu **Tormach 1300PL**; jyrsinkone, sorvi tai sorvaus-jyrsintäkone (pyörivät työkalut) hylätään ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first", eli Plasma Profile -työvaihe on plasmaleikkausta, joten ensin on asennettava plasmatyöpöytä). Plasmatyöpöytä puolestaan ei hyväksy muunlaisia työvaiheita ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Poltin.** Työkalu on plasmapoltin, ja sen halkaisija on leikkausuran leveys. Kaikki muu hylätään ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); polttimelle ei määritetä kierroslukua ("a plasma torch turns no spindle - its rpm must be 0 ...", eli plasmapoltin ei pyöritä karaa).

**Plasmapostprosessori.** Postprosessori **Tormach PathPilot Plasma** palvelee plasmatyöpöytiä ja vain niitä. Konetarkistus arvioi X/Y-liikealueen ja syötön työpöydän perusteella ja hylkää karakomennon, kallistetun tai käännetyn liikkeen tai suuremman työkalumäärän kuin työpöydälle mahtuu. Z on polttimen nostin: ohjaus asettaa pistokorkeuden ja lastuamiskorkeuden, joten lastuamissyvyyttä ja Z-liikealuetta ei arvioida, eikä aihion 3D-simulointia suoriteta polttimelle. Läpilastuaminen arvioidaan sen sijaan plasman säännöillä postprosessorin tarkistusvaiheessa (alla).

## Plasma Profile

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Ylhäältä kuvattu polttimen liike pistokohdasta lähestymisliikettä ja levyn ulkoprofiilia pitkin.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile käyttää aloituspistettä ja ulosajopistettä. Pisto tehdään aloituspisteeseen päättyvän lähestymisliikkeen alussa. Poistumisliike ja polttimen sammutus ovat ulosajopisteessä. Jos valinta ei täytä jotakin plasman sääntöä, se hylätään, ja ilmoitus nimeää sen.

<a id="stored-torch-recipes"></a>

### Tallennetut poltinreseptit

Plasmapolttimeen voidaan tallentaa lastuamisarvoreseptejä materiaalin ja tarkan levynpaksuuden mukaan. Jokaisessa reseptissä ilmoitetaan sen lastuamissyöttö ja leikkausura. Resepti voi lisäksi sisältää lastuamis-, pisto- ja siirtokorkeudet, pistoviiveen, sulalammikon ylityshypyn prosenttiosuuden ja odotusajan, virran voimakkuuden, valokaaren jännitteen, pistokyvyn ja reunalta aloituksen valinnan. Tyhjät valinnaiset arvot tarkoittavat ohjaimen omaa taulukkoa; lastuamistaulukon arvoja ei anneta eikä päätellä.

Reseptit tuodaan projektin, työkalukirjaston tai MCP-työkalumäärittelyn kautta. Työkalueditori säilyttää ne, mutta siinä ei vielä ole reseptieditoria. **Tallennetut reseptit eivät vielä aseta työvaiheen parametreja, työstöratoja eivätkä postprosessoitua tulostetta.** Aseta työvaihe tai ohjaimen taulukko edelleen erikseen.

Virheellinen resepti hylätään, ja ilmoituksessa mainitaan työkalun nimi. Paksuuden, leikkausuran ja syötön on oltava positiivisia. Päällekkäiset materiaalin ja paksuuden merkinnät hylätään. Ilmoitettua pistokykyä paksumpi levy edellyttää reunalta aloitusta. Pelkkä materiaali ei koskaan valitse paksuusreseptiä, eikä lähintä paksuutta käytetä.

### Työvaiheen asetukset

**Käyttö:** kappaleiden lastuaminen irti tasolevystä: yksi läpilastuaminen ääriviivaa kohti, leikkausuran siirto hukkapuolelle, kaarevat lähestymis- ja poistumisliikkeet, reiät ennen kappaleen irrottavaa ulkoreunaa sekä pienille rei'ille hitaampi lastuaminen, jonka pisto tehdään keskeltä.

**Valinnat:** lastuttavat suljetut ääriviivat ja avoimet ketjut Geometry-välilehdellä. Ilman valintoja lastutaan mallin läpimenevä siluetti. Suljettu ääriviiva lastutaan niin, että leikkausura on jätepuolella; avoin ketju lastutaan keskiviivaansa pitkin ilman leikkausuran puolta ja ilman lähestymis- ja poistumisliikkeitä.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Leikkausuran leveys | Poltin: polttimen halkaisija |
| Geometria | Korjaus | Tietokoneessa (siirretty rata, siirto laskettu valmiiksi); tai ohjauksessa (G41/G42) |
| Geometria | Suunta | Ulkoreuna CW, reiät CCW; tai käänteinen: ulkoreuna CCW, reiät CW |
| Korkeudet | Varmuusetäisyys (poltin sammutettu) | 25 aihion yläpinnan yläpuolella |
| Korkeudet | Levyn yläpinta / Levyn alapinta | mallin yläpinta / mallin alapinta |
| Korkeudet | Pistokorkeus / Lastuamiskorkeus | Ohjain (tyhjä) |
| Työstökerrat | Pienen reiän raja | 32 |
| Työstökerrat | Pienen reiän syöttö | 65 % |
| Työstökerrat | Ylilastuaminen | 0 |
| Työstökerrat | Pidä kiinnityskannaksilla | pois |
| Lähestyminen / Poistumisliike | Lähestymisen pituus / Poistumisliikkeen pituus | 5 / 3 |
| Syötöt | Lastuamissyöttö / Pistoviive | AutoFS (tyhjä: ohjaimen materiaalitaulukko) |

**Leikkausura.** Rata on polttimen keskilinja: jokainen liike, jossa poltin palaa, kulkee puolen leikkausuran päässä kappaleesta hukkapuolella. **In control** kirjoittaa postprosessorin tulosteeseen kappaleen ulkoreunan koodeilla G41/G42 ja antaa ohjauksen tehdä siirron; se vaatii suorat lähestymis- ja poistumisliikkeet, joiden pituus on vähintään leikkausuran säteen verran.

**Suunta.** Oletuksena ulkoääriviivat kierretään myötäpäivään ja reiät vastapäivään, jolloin valokaaren suorakulmainen reuna osuu kappaleeseen ja viisto reuna jätepalaan. **Reversed** vaihtaa molemmat, ja rata ilmoittaa siitä.

**Lähestymis- ja poistumisliikkeet.** Kaaret jätepuolella. Liike, jolle ei ole tilaa kappaleen vieressä, lyhennetään, ja rata nimeää sen ("lead-in shortened to ... mm - the stated ... mm found no room beside the part", eli lähestymisliikettä lyhennettiin, koska ilmoitetulle pituudelle ei ollut tilaa kappaleen vieressä). Tila tarkistetaan koko liikkeen pituudelta, jänne kerrallaan, joten liikkeen kahden pisteen väliin jäävää ohutta viereistä kappaletta ei koskaan ylitetä: liike lyhennetään, tai jos mikään pituus ei mahdu, se hylätään ja ilmoitus nimeää sen. Sama tarkistus koskee vesisuihku- ja laserleikkauksen lähestymis- ja poistumisliikkeitä, pienen reiän lähestymisliikettä ja pistoviivaa.

**Pienet reiät.** Reikä, jonka halkaisija on alle asetuksen **Small hole below** tai alle 1.5x levyn paksuus, aloitetaan läheltä sen keskipistettä, sille ei tehdä poistumisliikettä (sen sijaan **Overburn** jatkuu aloituskohdan ohi) ja se lastutaan asetuksen **Small hole feed** mukaisella osuudella lastuamissyötöstä.

**Kiinnityskannakset.** **Hold with tabs** jättää leikkaamattomia välejä, joiden leveys on **Tab width**. Ne pitävät kappaleen kiinni levyssä, jotta se ei pääse kallistumaan ylös polttimeen. **Automatic tabs** sijoittaa tietyn määrän kannaksia tai kannaksen tietyin välein tasaisesti jokaisen ulkoääriviivan ympärille, erilleen terävistä kulmista. Kun väli on annettu, yksikään leikkaus kahden kannaksen välillä ei ole väliä pidempi: jos kannas täytyy siirtää pois kulmasta, CamCraft lisää vielä yhden kannaksen. Kannaksen sijainti koskee sen X, Y -kohtaa lähintä ääriviivaa. Ääriviivakohtainen ohitus antaa pistettään lähimmälle ääriviivalle omat automaattiset kannakset tai ei yhtään. Kannaksellinen ääriviiva leikataan jaksoina: poltin sammuu jokaisen kannaksen kohdalla ja sytytetään uudelleen sen jälkeen, ja lähestymis- ja poistumisliikkeet ovat suoria. Kannas pienessä reiässä tai ääriviivassa, jolla on aloitus- tai ulosajopiste, hylätään, ja ilmoitus nimeää sen. Jokainen jakso saa ääriviivansa lähestymis- ja poistumisliikkeiden pituudet, myös näiden liikkeiden ohituksen arvot; lähestymis- tai poistumisliikkeen tyyli, joka kulkisi kannaksen yli, asetetaan kohtisuoraan leikkausta vastaan. Reunalta aloitettaessa jokainen jakso alkaa erikseen levyn reunan ulkopuolelta, ja jakso, jonne mikään suora rata levyn reunalta ei ulotu, hylätään, ja ilmoitus nimeää sen.

**Yhden automaattisen kannaksen poistaminen käytöstä.** Passes-välilehden kannasriveillä näkyy **Suppress an automatic tab**, kun jollakin ääriviivalla on automaattisia kannaksia. Anna sille piste: se automaattinen kannas, jonka välin keskikohta on lähimpänä tätä pistettä, enintään kannaksen leveyden ja leikkausuran säteen summan päässä, jätetään pois, ja muut kannakset pysyvät paikoillaan. **Remove suppressed tab** poistaa pisteen jälleen. Piste, joka ei osoita mitään automaattista kannasta, kaksi pistettä, jotka osoittavat saman kannaksen, piste, joka ei ole äärellinen, sekä poisto työvaiheessa, jossa ei ole automaattisia kannaksia, hylätään, ja ilmoitus nimeää ne. MCP:n `edit_operation` asettaa luettelon komennolla `{"tabs": {"suppress": [[x, y]]}}` ja tyhjentää sen tyhjällä luettelolla.

**Automaattisten kannasten siirtäminen.** **Automatic tabs start offset** (Passes-välilehti, näkyy, kun jollakin ääriviivalla on automaattisia kannaksia) siirtää jokaisen ääriviivan ensimmäistä automaattista kannasta tämän matkan verran lastuamista pitkin vastapäivään ääriviivan pisimmän sivun keskikohdasta. Muut kannakset seuraavat samalla jaolla, eikä niiden määrä muutu. Siirto jatkuu ääriviivan ympäri, ja jokainen kannas siirtyy edelleen pois terävästä kulmasta tai manuaalisesta kannaksesta kuten ennenkin. 0 (oletus) sijoittaa kannakset sinne, missä ne ovat aina olleet. Arvo, joka ei ole luku, negatiivinen arvo, arvo yli 100000 mm sekä siirto ilman automaattisia kannaksia hylätään, ja ilmoitus nimeää ne. MCP:n `edit_operation` asettaa sen komennolla `{"tabs": {"start_offset": 10}}`.

**Kulmasilmukat ja ylileikkaus.** Jokaiseen ulkokulmaan, jossa lastuamisrata kääntyy vähintään annetun kulman verran, voidaan tehdä hukkamateriaaliin silmukka kolmiona tai kaarena: lastuaminen jatkuu suoraan kulman ohi, kääntyy hukkamateriaalissa ja palaa seuraavalle reunalle, jolloin poltin ei hidasta eikä kappaleeseen synny kulmassa odotusaikaa. **Overcut** jatkaa jokaisen suljetun ääriviivan leikkaamista sen aloituskohdan ohi; poistumisliike lähtee ylileikkauksen lopusta. Molemmat asetetaan MCP:n kautta (`corner_loops` ja sen `min_angle`, `size` ja `shape` sekä `overcut` millimetreinä (mm)); Passes-välilehti ei näytä niitä. Jokainen silmukka tarkistetaan kappaletta ja sen naapureita vasten, kun niitä on laajennettu leikkausuran säteen verran. Silmukkaa, jolle ei ole tilaa, lyhennetään (yhteensä neljä yritystä, annettu koko ensin), ja radan huomautukset kertovat siitä; jos mikään yritys ei mahdu, työvaihe hylätään ja ilmoituksessa se mainitaan nimeltä. Radan huomautus ilmoittaa tehtyjen silmukoiden suurimman ulottuman: vertaa sitä levyn reunaan ja kiinnittimiin. Molemmat hylätään, kun käytössä on **In control** -korjaus (ohjauksen korjaus). Ääriviivaan, jossa on kiinnityskannaksia, ei tehdä silmukkaa eikä ylileikkausta, eikä pieneen reikään tehdä silmukkaa (pienessä reiässä säilyy **Overburn**). Plasman ulosajopisteen on oltava ylileikkauksen lopussa tai sen jälkeen.

**Ratasäännöt ja toimintopisteet.** Passes-välilehden ja muotoon ajon / poistumisliikkeen (Lead in / Lead out) välilehden rivit näyttävät säännöt, jotka muuttavat syöttöä lastuamisen aikana, ja niillä sääntöjä muokataan. Jokainen sääntö on kytkinrivi; sen rivit näkyvät vain, kun sääntö on päällä, ja syöttökerroin näytetään prosentteina lastuamisen syöttöarvosta.

- **Lock THC on small holes** lukitsee polttimen korkeuden ohjauksen pienissä rei'issä.
- **Corner rule:** kulma, joka on pienempi kuin **Corner under angle**, leikataan **Corner feed** -syöttöarvolla, alkaen **Corner before** -matkan verran ennen kulmaa ja päättyen **Corner after** -matkan verran kulman jälkeen; lisäksi voi valita **Corner THC lock** -lukituksen. **Corner dwell** (oletuksena pois päältä) pysäyttää palavan polttimen jokaiseen tällaiseen kulmaan **Corner dwell time** -odotusajaksi, 0.001–60 s. Tormach PathPilot -plasmapostprosessori kirjoittaa siihen `G4 P<seconds>`; postprosessori, joka ei pysty kirjoittamaan odotusaikaa, hylkää sen ja mainitsee sen ilmoituksessa nimeltä. Kulman odotusaikaa ei voi yhdistää kulmasilmukoihin.
- **Cut end rule:** lastuamisen viimeinen **Cut end distance** -matka ajetaan **Cut end feed** -syöttöarvolla; lisäksi voi valita lukituksen.
- **Lead-in rule** (muotoon ajon / poistumisliikkeen välilehti, Lead in / Lead out): muotoon ajo ajetaan syöttöarvolla **Lead-in feed**; lisäksi voi valita lukituksen.
- **Action points:** **Add action point** antaa pisteen (X, Y), pituuden, syöttökertoimen, THC-lukituksen ja valinnaisen signaalin nimen (A-Z, 0-9, `_`). Piste vaikuttaa pituutensa verran siihen lastuamisen osuuteen, joka on lähimpänä pisteen sijaintia. Enintään 256 pistettä säilytetään; **Remove action point** poistaa yhden.

Säännöt vaativat tietokoneen laskeman leikkausuran siirron, eivät G41/G42-korjausta. Apply tallentaa ne yhtenä kumottavana muokkauksena.

**Korkeudet ja syötöt.** Yksi läpimenevä lastuaminen levyn yläpinnan tasolta; syvyysaskelia ei ole. Tyhjäksi jätetyt korkeudet, syöttö ja piston viive jäävät ohjaimen (AutoFS) päätettäviksi; annetun arvon on oltava positiivinen ("a stated feed must be positive - leave it blank for the controller's").

**Plasman säännöt.** Radan luonti hylkää jokaisen palavalla polttimella tehtävän liikkeen, jonka leikkausura ulottuisi kappaleeseen, sekä jokaisen reunan, jota leikkausura ei voi koskaan saavuttaa. Postprosessorin portilla lastuamisjärjestys ja lastuamisten risteäminen aiheuttavat hylkäyksen; leikkausuran risteäminen ja kappaleen kallistuminen aiheuttavat varoituksen, ja ne nimetään rivillä:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (ääriviiva: liike veisi leikkausuran kappaleeseen – hylätty);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (ääriviiva: poltin ei koskaan tule leikkausuran etäisyydelle kappaleen reunasta; siirto ylittää leikkausuraa kapeamman uran, loven tai kiilauran, eikä sitä leikata; levennä sitä leikkausuraa leveämmäksi tai käytä kapeampaa leikkausuraa);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (lastuamisjärjestys: ääriviiva leikataan sen ympäröivän ääriviivan jälkeen; reikä ulkomuodon jälkeen (tai saareke reikänsä jälkeen) leikkaa jo irronnutta kappaletta);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (lastuamisten risteäminen: ääriviivan lastuaminen ylittää toisen ääriviivan lastuamisen; leikkausura kulkee jo leikatun kappaleen läpi);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (leikkausuran risteäminen: ääriviiva tulee leikkausuran etäisyydelle toisen ääriviivan lastuamisesta; polttimen korkeuden ohjaus voi painaa polttimen avoimeen leikkausuraan).

Nämä kaksi varoitusta eivät pysäytä postprosessoria. Verify luetteloi kummankin havaintona, jonka laji on `plasma_kerf_crossing` tai `plasma_tip_up` ja jossa on `blocks_post: false`. Sama teksti on työvaiheen varoituksissa. Lue ne ennen postprosessointia: puhdas tarkistustulos ei tarkoita, ettei plasmavaroituksia ole.

**Yleiset hylkäykset:** "plasma profile: no contour to cut" (ei leikattavaa ääriviivaa); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (valittu ääriviiva risteää itsensä kanssa; lastuamisrata ei voi ylittää omaa leikkausuraansa); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (valitulla ääriviivalla ei ole pinta-alaa; ei ole mitään, minkä ympäri leikata); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (ohjauksen korjaus vaatii suoran muotoon ajon, joka on vähintään leikkausuran säteen mittainen; ohjaus muodostaa siirron sen matkalla); "the clearance plane (...) must stand above the cut plane (...)" (varmuusetäisyyden tason on oltava lastuamistason yläpuolella); "plasma profile: the plate's bottom (...) stands above its top (...)" (levyn alapinta on sen yläpinnan yläpuolella).

## Center Punch

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Ylänäkymä päästä kunkin pienen ympyrän keskellä; jokaisessa keskipisteessä on yksi merkki, eikä suuressa ympyrässä ole merkkiä.](../../../operation-paths.svg#CenterPunch)

Center Punch merkitsee jokaisen sellaisen reiän keskipisteen, joka on liian pieni puhtaaseen pistoon. Pora poraa merkin kohdalle myöhemmin. Työvaihe ei leikkaa mitään.

- **Geometry.** Valitse ympyrät tai käytä mallia: jokainen mallin ääriviivan suljettu ympyrä on ehdokas. **Minimum diameter** ja **Maximum diameter** muodostavat vaihteluvälin. Ympyrä, jonka halkaisija on tällä välillä, saa yhden merkin keskipisteeseensä. Muut ympyrät ja muut ääriviivat eivät saa merkkiä. Jos yksikään ympyrä ei ole välillä, työvaihe hylätään ja ilmoituksessa se mainitaan nimeltä.
- **Dwell.** Kunkin merkin odotusaika, 0.001 s – 60 s.
- **Mark with.** **Torch** sytyttää polttimen odotusajaksi: postprosessori kirjoittaa `M200`, `M209 P<dwell>`, `G15`, `G16` ja `M205` ilman lastuamisliikettä. **Marking head** käyttää koneen toista työpäätä, merkintäpäätä. Konetiedosto määrittelee tämän merkintäpään (katso [Koneet](../../check-and-post/machines/)). Postprosessori ajaa polttimen kohtaan, joka on merkin sijainti vähennettynä merkintäpään siirrolla, ja kirjoittaa merkintäpään käynnistyskoodin, `G4 P<dwell>` ja merkintäpään sammutuskoodin. Poltin ei syty.

Sijoita Center Punch ennen oman asetuksensa lastuamisia. Postprosessori kirjoittaa ohjelman puun järjestyksessä. Center Punch, joka on Plasma Profile -työvaiheen jälkeen, hylätään postprosessorin portilla ja mainitaan ilmoituksessa nimeltä: lastuaminen on irrottanut kappaleen, joten myöhempi merkintä ei ole turvallinen.

Konetarkistus arvioi, minne poltin menee kunkin merkin kohdalla, kun pään siirto on otettu huomioon. Merkki, joka vie polttimen X- tai Y-liikealueen ulkopuolelle, hylätään ja mainitaan ilmoituksessa nimeltä. Myös merkintäpää, jota konetiedosto ei määrittele, hylätään ja mainitaan nimeltä.

Vesileikkaus- ja laserasetuksissa tätä työvaihetta ei vielä ole.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
