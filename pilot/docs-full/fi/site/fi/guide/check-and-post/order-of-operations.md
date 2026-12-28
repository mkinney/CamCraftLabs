+++
title = "Työvaiheiden järjestys"
description = "Miten työn työvaiheet järjestetään ja miten CamCraft auttaa sinua tarkistamaan järjestyksen."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Ohjelman järjestys on koneistuksellinen päätös, ja se on yksi CAMin tärkeimmistä taidoista. Samat työvaiheet eri järjestyksessä voivat lastuta nopeammin, pitää paremmin, jättää siistimmän pinnanlaadun tai rikkoa työkalun. CamCraftin postprosessori käsittelee työvaiheet siinä järjestyksessä, jossa selain näyttää ne, joten valitsemasi järjestys on se järjestys, jossa kone ajaa ne.

## Periaatteet ja niiden perustelut

- **Tasaa pinta ensin.** Pinnan tasaaminen tekee yhden tasaisen peruspinnan ja tunnetun Z-arvon. Jokainen sitä seuraava syvyys mitataan lastuamastasi pinnasta eikä karkeasta sahauspinnasta.
- **Rouhinta ennen viimeistelyä.** Rouhinta poistaa suurimman osan materiaalista ja jättää tasaisen työvaran. Viimeistelyn työstökerta lastuaa sen jälkeen kevyellä, tasaisella kuormalla, mikä pitää taipuman ja työkalun kulutuksen tasaisina ja pinnan yhtenäisenä.
- **Raskaat lastuamiset silloin, kun kappale on jäykkä.** Poista suurin osa materiaalista, kun aihio on vielä umpinainen kappale. Ohuet seinät, korkeat rivat ja pienet tapit tehdään viimeiseksi, koska yksinään seisoessaan ne taipuvat, värisevät ja voivat liikkua lastuamisen aikana.
- **Ensin suuret työkalut, sitten pienet siihen, mitä suurilta jäi.** Suuri jyrsin poistaa materiaalia nopeasti mutta ei mahdu ahtaisiin nurkkiin. Pienempi työstää sen jälkeen vain sen, mitä on jäljellä, joten se lastuaa vain vähän aikaa ja sen kulutus on pienempää.
- **Reiät vaiheittain.** Tee ensin merkintä- tai keskiöporaus, jotta pora aloittaa oikeasta kohdasta, poraa sitten ja tee sen jälkeen kalvinta, väljennys, kierteitys kierretapilla tai kierrejyrsintä. Se, porataanko ennen vai jälkeen samassa kohdassa olevan taskun, riippuu lastunpoistosta ja läpimenosta: ensin poraaminen antaa taskujyrsimelle aloitusreiän, ja jälkeenpäin poraaminen merkitsee, että pora kohtaa tasaisen pohjan eikä katkonaista pohjaa.
- **Viisteet ja purseenpoisto viimeiseksi.** Viistä särmä vasta, kun sen muodostavat pinnat on viimeistelty, tai muuten seuraava työstökerta jättää uuden purseen tai poistaa viisteen.
- **Työkalunvaihdot vai piirteittäin ryhmittely.** Kun yhden työkalun kaikki työvaiheet tehdään yhdessä, työkalunvaihtoja tarvitaan vähemmän. Kun yhden piirteen kaikki työvaiheet tehdään yhdessä, uudelleenpaikoituksia voidaan säästää ja piirteen rouhinta ja silitys pysyvät ajallisesti lähellä toisiaan. Kumpikaan ei aina voita: suosi harvempia vaihtoja, ellei kappale liiku tai jäähdy sellaisten työstökertojen välillä, joiden täytyy vastata toisiaan.
- **Ryhmittele asetuksen mukaan.** Tee ensimmäisessä asetuksessa kaikki, mitä toinen asetus tarvitsee kappaleen pitämiseen ja paikoittamiseen: puhdas peruspinta, suorakulmaiseksi työstetty särmä, paikoittava reikä. Katso [Asetukset](@/guide/set-up/setups.md).
- **Sorvaus.** Tasaa pää, rouhi ulkopinta, viimeistele ulkopinta, tee urat, tee kierre ja katkaise sitten kappale. Tee sisäpuoliset työt (poraus ja avartaminen) ennen kuin syvät urat tai pitkä ulkonema heikentävät kappaletta.
- **Moniakselikoneistus.** Ryhmittele työstökerrat, joilla on sama kallistus- tai indeksointikulma, ja järjestä indeksoinnit niin, että kiertoakseli liikkuu mahdollisimman vähän.

Nämä ovat tapoja, eivät lakeja. Ohut, pitkä kappale voi olla parempi viimeistellä ohjelman keskivaiheilla, jotta se pysyy jäykkänä, eikä pehmeä materiaali välttämättä tarvitse erillistä viimeistelyä lainkaan. Valitse edessäsi olevan kappaleen mukaan.

## Miten CamCraft tukee järjestystä

### Järjestyksen muuttaminen

Siirrä työvaihe vetämällä sitä selaimessa, tai kutsu MCP-työkalua `reorder_operation` siirtääksesi työvaiheen saman asetuksen toisen työvaiheen edelle tai jälkeen. Molemmat suorittavat saman kumottavissa olevan komennon, joten yksi kumoaminen peruuttaa siirron. Työvaiheen siirtäminen toiseen asetukseen hylätään: työvaihe kuuluu yhteen asetukseen, joten luo se sen sijaan siellä.

Järjestys tallennetaan projektin mukana, ja se on ainoa ohjelman järjestys. Postprosessointi lukee sen, samoin simulointi ja jäännösmateriaali, joten se, mitä näet selaimessa, postprosessoidaan ja simuloidaan. Katso [Postprosessointi](@/guide/check-and-post/posting.md).

### Myöhemmät työvaiheet näkevät aiemmat

Itse työvaihetyypit kuvataan kohdassa [Työvaiheet](@/guide/operations/_index.md).

CamCraft lastuaa aihiota eteenpäin ohjelman järjestyksessä, joten työvaihe näkee aiempien työvaiheiden jättämän materiaalin:

- Työvaiheessa **3D Pocket** on **Rest roughing**-valinta: lopuksi ajettava porrassarja, joka lastuaa puolella askeleella sen, mitä tasokohtaiset työstökerrat jättivät jäljelle.
- **Drill**-työvaiheen ulottuman ja pitimen tarkistukset lukevat pinnan, jonka asetuksen aiemmat työvaiheet jättävät. Taskun jälkeen tehtävää porausta arvioidaan taskun pohjaa vasten eikä aihion alkuperäistä yläpintaa vasten.
- Uusi asetus voi ottaa aihionsa siitä, mitä sitä edeltävä asetus jättää jälkeensä, joten kyseisen asetuksen varmennus, jäännöskoneistus ja kappaleen kiinnitysvälineen tarkistukset näkevät koneistetun kappaleen. Katso [Aihion siirtäminen seuraavaan asetukseen](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Tämän vuoksi työvaiheen siirtäminen voi muuttaa sitä, mitä toinen työvaihe tekee. Kun olet muuttanut järjestystä, generoi sen jälkeen tulevat työvaiheet uudelleen ja tarkista tulos.

### Järjestyksestä riippuvat hylkäykset

CamCraft mieluummin hylkää kuin lastuaa virheellisen ohjelman (katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md)). Jotkin hylkäykset johtuvat järjestyksestä, koska niissä työkalua arvioidaan sitä materiaalia vasten, joka on paikallaan siinä kohdassa:

- Pora, jonka lastu-ura ei ulotu reiän pohjaan, hylätään esimerkiksi tällaisella viestillä: "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (työkalun lastu-ura ulottuu vain tiettyyn syvyyteen, ja sen jälkeen poranvarsi syöttää lastuamattomaan aihioon, mikä on törmäys). Koska tarkistus lukee aiempien työvaiheiden jättämän aihion, porauksen siirtäminen pintaa madaltaneen taskun jälkeen voi poistaa hylkäyksen, ja sen siirtäminen ennen taskua voi tuoda hylkäyksen takaisin.
- Työkalun vartta tai pidintä, joka on tyhjässä tilassa, koska asetuksen aiempi työvaihe on poistanut materiaalin siitä, ei todeta virheelliseksi. CamCraft tarkistaa jokaisen työkalun vartta tai pidintä koskevan virhetuomion uudelleen sitä vasten, mitä aiemmat työvaiheet jättivät jäljelle, kuten se tekee pikaliikkeille ja sisäänpistoille. Virhetuomio pysyy voimassa pikaliikkeessä, kallistetussa liikkeessä ja työkierron ensimmäisessä liikkeessä sekä aina, kun aiempaa materiaalia ei voida lukea. Vielä jäljellä olevan materiaalin päällä oleva pidin hylätään edelleen.
- Kierretappi arvioidaan sen kierteen sydänhalkaisijan kohdalta. Kierretappi, jonka nousu on liian karkea jättääkseen kierteelle sydäntä, hylätään viestillä, joka mainitsee sen nimeltä ("tap leaves no thread core", eli kierretappi ei jätä kierteelle sydäntä).

Myös järjestys arvioidaan. Kierretappia tai kierrejyrsintä arvioidaan sitä aihiota vasten, jonka sitä edeltävä ohjelma jättää: reikä, jota yksikään asetuksen aiempi työvaihe ei ole avannut riittävän syväksi, hylätään viestillä, joka mainitsee reiän ("the hole at (x, y) is not drilled yet", eli reikää ei ole vielä porattu). Järjestä ensin merkintäporaus, sitten poraus ja sen jälkeen kierrejyrsintä tai kierteitys kierretapilla, ja varmista tulos simuloinnilla.

Läpimenevä reikä voi avautua vapaaseen tilaan kappaleen alapuolella. Kun pora on mennyt korvakkeen läpi väliin, kuten haarukan kahden korvakkeen väliseen rakoon tai ulkoneman alla olevaan tyhjään tilaan, kierretappi tai kierrejyrsin saa jatkaa alas tähän väliin. Tarkistus lukee materiaalin, jonka aiemmat työvaiheet todella jättivät reiän päälle, eikä vain yläpintaa. Aihio, jota mikään pora ei ole avannut, hylätään edelleen.

### Simulointi tarkistuksena

Käy **Simulate**-toiminnolla ohjelma läpi vaihe vaiheelta sen järjestyksessä ennen postprosessointia, ja katso **Deviate**-toiminnolla, mihin materiaalia jää tai missä ohjelma lastusi kappaleeseen. Väärä järjestys näkyy usein ensimmäiseksi siinä: työkalu kulkee ilmassa lastuamatta, viimeistelyn työstökerta kohtaa paksun olakkeen tai pora menee lastuamattomaan aihioon.

## Käytännön esimerkki

Pieni levy, 80 x 50 x 20 mm, jossa on tasku, neljä läpimenevää reikää ja viistetty ulkosärmä. Ensimmäinen luonnos siinä järjestyksessä, jossa työvaiheet tehtiin:

| # | Työvaihe | Työkalu |
|---|---|---|
| 1 | Ulkosärmän viiste | 90 asteen viistejyrsin |
| 2 | Tasku (viimeistely, täysi syvyys) | 6 mm varsijyrsin |
| 3 | Neljän reiän poraus | 8 mm pora |
| 4 | Yläpinnan tasojyrsintä | 50 mm tasojyrsin |
| 5 | Tasku (rouhinta) | 12 mm varsijyrsin |

Kun järjestys on muutettu selaimessa (tai komennolla `reorder_operation`):

| # | Työvaihe | Työkalu |
|---|---|---|
| 1 | Yläpinnan tasojyrsintä | 50 mm tasojyrsin |
| 2 | Tasku (rouhinta) | 12 mm varsijyrsin |
| 3 | Tasku (viimeistely) | 6 mm varsijyrsin |
| 4 | Neljän reiän poraus | 8 mm pora |
| 5 | Ulkosärmän viiste | 90 asteen viistejyrsin |

Miksi toinen järjestys on parempi:

- Tasojyrsintä siirtyy alkuun, joten jokainen myöhempi syvyys mitataan lastutusta yläpinnasta.
- Tasku jaetaan ensin rouhintaan ja sitten viimeistelyyn. Suuri jyrsin poistaa suurimman osan materiaalista ja pieni vain siistii ja viimeistelee, sen sijaan että pieni jyrsin tekisi kaiken.
- Reiät tehdään taskun jälkeen, joten taskun rouhittu seinä ei häiritse poraa ja poran ulottuma tarkistetaan sitä pintaa vasten, joka on nyt jäljellä.
- Viiste tehdään viimeisenä, kun yläpinta ja taskun reunat, jotka se taittaa, on viimeistelty, joten mikään myöhempi työstökerta ei jätä siihen jäysettä.
- Suuret työkalut ajetaan ensin ja herkkä silitys viimeisenä.

Pääset ensimmäisestä luettelosta toiseen siirtämällä "Face top" (yläpinnan tasojyrsintä) ja taskun rouhinnan alkuun, sitten taskun viimeistelyn ja porauksen ja lopuksi "Chamfer outer edge" (ulkoreunan viiste) loppuun. Simuloi sen jälkeen ja tarkista tulos ennen postprosessointia.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
