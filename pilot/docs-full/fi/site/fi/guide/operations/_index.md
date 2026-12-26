+++
title = "Työvaiheet"
description = "Työvaiheiden lajit, niiden asetusvälilehdet ja työstöratojen luonti."
sort_by = "weight"
weight = 3
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Työvaihe on yksi koneistusvaihe: työkalu, lastuttava alue ja lastuamistapa. Valintanauha näyttää ne työvaiheryhmät, jotka asennettu kone pystyy ajamaan, joten jyrsintädokumentissa ei ole sorvaustyövaiheita eikä sorvausdokumentissa 3D-jyrsintää. Jyrsinsorvi (sorvi, jossa on pyörivät työkalut) näyttää molemmat.

## Työvaiheiden lajit

| Ryhmä | Työvaiheet |
|---|---|
| 2D-jyrsintä | Tasojyrsintä, Ääriviiva, Tasku, Ura, Trokoidiura, Uran vastahellitys, Jäljitys, Adaptiivinen, Siirto, Kaiverrus, V-kaiverrus, Viiste, Ympyrä, Kierre |
| 3D-jyrsintä | 3D-tasku, 3D-silitys, Jäysteenpoisto |
| Poraus | Poraus, Väljennys, Kosketusjärjestelmämittaus |
| Moniakselikoneistus | 5-akselinen ääriviiva, 5-akselinen yhdensuuntainen, Swarf, Adv. Swarf, Kiertoakselin ääriviiva, Kiertoakselin yhdensuuntainen, Kiertoakselin siirto, Kiertoakselin virtaus, Kiertoakselin ohjattu, Moniakselikoneistuksen rouhinta, 5-akselinen virtaus, Moniakselikoneistuksen ääriviiva, Moniakselikoneistuksen jäysteenpoisto |
| Sorvaus | Tasosorvaus, Profiilin rouhinta, Profiilin silitys, Uran rouhinta, Uran silitys, Katkaisu, Kierteitys, Viiste, Kartio, Monilastu, Muoto, Väljennys |
| Plasma | Plasmaprofiili, Keskiömerkintä |
| Lankakipinätyöstö | Lankasahauksen ääriviiva |
| Uppokipinätyöstö | Uppokipinöinti, Sivukipinöinti |
| Vesileikkaus | Vesileikkausprofiili |
| Laser | Laserprofiili |

Jokaisella 3D-jyrsinnän lajilla on oma osionsa asetuksineen, oletusarvoineen ja yleisimpine hylkäyksineen sivulla [3D-jyrsinnän työvaiheet](@/guide/operations/operations-3d.md).

Joillakin lajeilla on useita strategioita. 3D-lajit kattavat tasoittaisen adaptiivisen rouhinnan sekä waterline-, yhdensuuntaisen, scallop-, säteittäisen, spiraali-, morph-, virtaus-, pencil- ja jyrkkien/loivien alueiden silityksen. Poraus kattaa keskiöporaus-, poraus-, yleispistoporaus-, syväporaus-, kierteitys- ja väljennystyökierrot, ja **Detect holes** etsii mallin reiät puolestasi. Jyrsintätyövaiheet voidaan myös indeksoida (3+2) kallistettuun tasoon koneella, joka pystyy kallistamaan.

Jokaisella 2D-jyrsinnän ja reikätyöstön lajilla on oma osionsa asetuksineen, oletusarvoineen ja yleisimpine hylkäyksineen sivulla [2D-jyrsinnän työvaiheet](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Asetusvälilehdet

Työvaiheen sivu ryhmittelee asetukset välilehdille. Laji näyttää vain ne välilehdet, joilla sillä on asetuksia. 2D-ääriviiva on poikkeus: sen sivu on yksi sarake taitettavia ryhmiä, ja yläreunassa on tilapalkki (katso [2D-ääriviiva](@/guide/operations/operations-2d.md#2d-contour)).

Välilehdet ovat:

- **Geometry:** työkalu ja lastuttava kohde. Valitse pintoja, särmiä tai silmukoita näkymästä ja aseta sitten rajaustapa, siirto, jatke sekä ylimääräiset tai avoimet rajoituskäyrät, jos lajissa on alue. Kun **Source** on asetettu arvoon Selection, painike **Align WCS (3-2-1)** näkyy vain lajeille, jotka ottavat peruselementtivalintoja (tasainen pinta, suora särmäketju ja kärkipiste tai reikä). Kiertoakselin virtaus, Kiertoakselin ohjattu, Moniakselikoneistuksen ääriviiva, Lankasahauksen ääriviiva, Uppokipinöinti ja Sivukipinöinti eivät ota tällaisia valintoja, joten niissä ei näy painiketta.
- **Heights:** varmuusetäisyyden, vetäytymisen, yläpinnan ja pohjan korkeudet sekä se, mistä kukin mitataan.
- **Passes:** sivuttaissiirto, lastuamissyvyys, jätettävä työvara ja lajin omat strategia-asetukset.
- **Lead in / Lead out:** työkalun lähestyminen, siirtyminen tasojen välillä ja poistumisliike lastusta sekä lastujen väliset yhdysliikkeet.
- **Feeds:** karan pyörimisnopeus ja syöttöarvot.
- **Machine:** vain niillä harvoilla lajeilla, jotka ohjaavat jotakin omaa koneen toimintoa.

Sivulla tehdyt muutokset odottavat, kunnes napsautat **Apply** tai {{ <icon name="act-generate" /> }} **Generate**. Molemmat voi kumota näppäimillä Ctrl+Z (macOS:ssä Cmd+Z).

Jokaisella sorvauksen lajilla on oma osionsa asetuksineen, oletusarvoineen ja yleisimpine hylkäyksineen sivulla [Sorvaustyövaiheet](@/guide/operations/operations-turning.md).

## Mitä napsautus valitsee

**Pick**-painikkeissa on lepotilassa himmeä valintasävy. Aktivoitu painike käyttää täyttä valintaväriä ja ääriviivaa. Tämä merkitsee aktiivisen valintakohteen. Vie osoitin näkymässä valitun pinnan, särmän tai kulman päälle, niin sen rivi korostuu Geometry-välilehdellä.

Jokainen sivu, joka ottaa valinnan näkymästä (työvaiheen geometria, rajoituskäyrät, asetuksen kohdistus, kappaleen kiinnitysvälineen liitosehdot, työn alkupiste), noudattaa samaa sääntöä:

- **Pinta on koko pinta.** Napsautus mihin tahansa kohtaan tasaisella pinnalla tai sileällä kaarevalla seinällä valitsee sen kokonaan, ei koskaan yhtä niistä kolmioista, joilla malli piirretään.
- **Napsautus poimii yhden pinnan, kaksoisnapsautus tangentiaaliset pinnat.** Tavallinen napsautus poimii yhden kohdistimen alla olevan pinnan. Kaksoisnapsautus lisää pinnat, jotka jatkuvat siitä ilman taitetta (pyöristyksen ja seinät, jotka se yhdistää), samaan kumoamisaskeleeseen ensimmäisen napsautuksen kanssa. Face-tilan vihje sanoo näin: "Click: one face · Double-click: tangent faces" (napsautus: yksi pinta, kaksoisnapsautus: tangentiaaliset pinnat). Laatikkovalinta poimii yhden kohteen kutakin tasomaista tai kaarevaa pintaa kohti. **Do not touch** noudattaa samaa sääntöä: napsautus suojaa yhden pinnan ja kaksoisnapsautus tangentiaalisen pintajakson.
- **Särmä on mallin todellinen särmä:** kohta, jossa kaksi pintaa kohtaa taitteessa, tai levyn avoin reuna. Pinnan sisällä tai sileän seinän ympärillä olevia kolmioiden välisiä viivoja ei voi koskaan poimia.
- **Piste on kulma**, jossa mallin särmät kohtaavat, tai avoimen särmän pää. Pinnan sisällä tai pyöreän särmän varrella oleva kärkipiste ei ole piste.
- **Vain se, minkä näet.** Napsautus poimii edessä olevan pinnan, ja särmän tai kulman vain silloin, kun se on siinä näkyvissä. Kappaleen takana olevaa ei poimita sen läpi; käännä näkymää, jotta pääset siihen käsiksi.
- **Vain se, mitä sivu pyytää.** Piirteen lähellä kulma voittaa särmän ja särmä pinnan, mutta vain niiden tyyppien kesken, jotka sivu hyväksyy: taso poimitaan pinnan avulla, joten poiminta ei koskaan tartu särmään.

Edge-tila poimii särmien välisen pinnan, kun kohdistimen alla ei ole särmää; Alt+napsautus (macOS:ssä Option+napsautus) poimii yhden särmäsegmentin koko ketjun sijaan. Sama sääntö koskee poimintoja, jotka tekoälyagentti tekee MCP:n kautta piirretunnuksella: tunnus, jota napsautuksella ei olisi voitu poimia, hylätään, ja viesti nimeää sen.

## Järjestys

Postprosessori käsittelee työvaiheet siinä järjestyksessä, jossa selain luettelee ne. Se, mikä järjestys kannattaa valita ja miksi, käsitellään sivulla [Työvaiheiden järjestys](@/guide/check-and-post/order-of-operations.md).

## Lastuamisreseptit

Lastuamisresepti säilyttää hyvin lastunneen työvaiheen asetukset, jotta voit käyttää niitä uudelleen muuhun geometriaan. Se sisältää työvaiheen tyypin, sen työkalun, jokaisen parametrin (syvyydet, lastuamissyvyyden, syöttöarvot, kannakset, tulo- ja poistumisliikkeet, rampit) ja voimassa olevan työkappaleen materiaalin. Reseptit säilytetään omassa reseptikirjastossasi, ei dokumentissa.

- **Tallennus:** napsauta työvaihetta selaimessa hiiren oikealla painikkeella ja valitse **Save as Cut Recipe**. Kirjoita **Recipe name** ja napsauta **Save**. Jos nimi on jo kirjastossa, sovellus kysyy ennen kuin se korvaa kyseisen lastuamisreseptin.
- **Käyttö:** napsauta **Operations**-riviä hiiren oikealla painikkeella ja valitse **Apply Cut Recipe…**. Poimi lastuamisresepti ja napsauta sitten **Apply to Current Pick** lisätäksesi työvaiheen sille mallille tai geometrialle, jonka poimit ennen luettelon avaamista, tai napsauta **Apply to Stock**. Uusi työvaihe on yksi kumoamisaskel, eikä sitä generoida ennen kuin generoit sen.

Resepti hylätään, ja viesti mainitsee sen nimen, kun sen työkalu ei enää ole dokumentissa tai kun sen materiaali ei ole voimassa oleva materiaali; lisäksi kaikki uuden työvaiheen tarkistukset ovat voimassa. MCP:n kautta `save_cut_recipe`, `list_cut_recipes` ja `apply_cut_recipe` tekevät saman. Avoimessa ikkunassa agentin `save_cut_recipe`, `rename_cut_recipe` tai `delete_cut_recipe` odottaa, että sallit tiedoston kirjoittamisen.

Tämä resepti ei ole sama asia kuin vesileikkaus- tai lasertyökalun lastuamisarvot (materiaalin ja paksuuden mukaan) sivulla [Koneet](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generointi

{{ <icon name="act-generate" /> }} **Generate** laskee työstöradan ja tarkistaa sen. Työvaihe voi olla yhdessä kolmesta tilasta (näkyy sen kuvakkeena selaimessa):

- {{ <icon name="badge-never" /> }} **No toolpath yet:** sitä ei ole koskaan generoitu.
- {{ <icon name="badge-stale" /> }} **Stale:** jokin, mistä se riippuu (malli, aihio, työkalu, nollapisteen siirto tai sen omat asetukset), on muuttunut sen generoinnin jälkeen. Generoi se uudelleen.
- {{ <icon name="badge-ok" /> }} **Generated:** välimuistissa oleva työstörata vastaa lähtötietojaan.

Työpöytäsovelluksessa työstörata generoidaan taustalla. Generoinnin aikana näkymäalueen yläreunan keskellä olevassa kortissa näkyvät **Generointi** ja työvaiheen nimi, "(2 of 5)" (työvaiheen järjestysnumero ja kokonaismäärä), kun useampi työvaihe odottaa vuoroaan, kuluneet sekunnit, edistymispalkki ja **Cancel generation**-painike. Kortti poistuu, kun työstörata valmistuu, kun generointi hylätään (syy jää **Issues**-korttiin) tai kun peruutat. Peruutus säilyttää vanhan työstöradan ja poistaa odottavat työvaiheet generointijonosta.

Ikkuna pysyy sillä välin käytettävänä: voit kääntää näkymää, valita ja muokata. Jos muokkaat työvaihetta, kumoat sen muutoksia tai poistat sen generoinnin aikana, sen tulos hylätään ja viesti pyytää sinua generoimaan sen uudelleen, joten vanha tulos ei koskaan korvaa uudempia asetuksia. **Regenerate all stale** käyttää samaa taustaprosessia ja edistymiskorttia. Koko erä tulee voimaan yhtenä kumottavana askeleena. **Cancel generation** pysäyttää erän korvaamatta vanhoja työstöratoja. Sillä välin käynnistämäsi yksittäinen Generate odottaa, kunnes erä päättyy.

Kun CamCraft ei pysty laskemaan turvallista rataa jollekin työvaiheen osalle {{ <icon name="badge-warning" /> }}, se ei anna sinulle osittaista tai arvattua rataa: generointi pysähtyy ja näyttää viestin, joka nimeää virheen aiheuttavan asetuksen tai geometrian. Tarkistusten vaarallisiksi merkitsemät liikkeet merkitään näkymäalueelle, ja paikan nimeävää viestiä napsauttamalla voit kohdistaa näkymän siihen.

### Epäonnistunut tila, eteneminen ja Cancel

Hylätty generointi johtaa neljänteen tilaan, **Failed**: työvaihe tallentaa syyn ja kohdan, näyttää syyn siinä, missä se näyttää työvaiheen tilan, eikä postprosessori koskaan käsittele sitä. Katso sivulta [Hylkäyksen lukeminen](@/guide/reference/refusals.md), mikä poistaa tämän tilan.

Työn ollessa käynnissä työvaiheen sivu ja edistymiskortti näyttävät, kuinka pitkällä se on. 3D-työvaihe näyttää prosenttiluvun tai "step 7" (vaiheen numero), kun vain vaiheet lasketaan. 2D-työvaihe ei näytä prosenttilukua: näkymän yläreunan kortti näyttää työvaiheen, kuluneet sekunnit ja tyhjän palkin, ja työvaiheen sivun tilarivillä lukee vain "Generating". Palkki täyttyy ja prosenttiluku näkyy vain, kun generaattori tietää kokonaismäärän. Prosenttiluku ei koskaan pienene, ja se näyttää 100 % vasta, kun työstörata valmistuu.

Näkymän päälle avautuvan kortin **Cancel generation** pysäyttää taustaprosessin sen seuraavassa tarkistuskohdassa. Peruutettu työ ei kirjoita työstörataa eikä historiamerkintää, joten työvaihe, jota ei ole koskaan generoitu, pysyy sellaisena, ja vanha työstörata säilyttää oman tilansa, ajantasaisen tai vanhentuneen. Cancel poistaa myös jonossa odottavat työt ja Regenerate All -kierroksen. 2D-generaattori pysäytetään vain sen kahdessa tarkistuskohdassa: toisen jälkeen tehty peruutus hylkää tuloksen, mutta laskenta voi päättyä taustalla. Työvaiheen avoimet ongelmat, myös epäonnistuneen työvaiheen, näkyvät myös kohdassa [Issues-kortti](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Tarkistaminen

- {{ <icon name="act-show-paths" /> }} **Paths** (piilotettuna {{ <icon name="act-hide-paths" /> }}) näyttää kaikki välimuistissa olevat työstöradat kerralla.
- {{ <icon name="act-simulate" /> }} **Simulate** toistaa ohjelman aihiota vasten. Näkymän alareunan toistokortissa on taaksepäin, toisto tai tauko ja eteenpäin, aikajana, jossa on yksi nimetty jakso kutakin työvaihetta kohti, aika, nopeus sekä **Stop**, joka poistuu simuloinnista. Siirrä toistokohtaa napsauttamalla tai vetämällä aikajanalla; napsauta työvaiheen nimeä siirtyäksesi sen alkuun. Pidä hiirtä työvaiheen aikajanaosuuden päällä, niin näet sen nimen, ajan sekä alun ja lopun. Kaikkien työvaiheiden ajat muodostavat yhteensä kokonaisajan. Aikajana ei laske mukaan työkalunvaihtoja, taukoja eikä työkappaleen kiinnityksen vaihtoja. Nämä ovat simulointiaikoja: ne käyttävät koneen nopeuksia, ja työvaiheeseen johtava pikaliike lasketaan kyseiseen työvaiheeseen. Ne poikkeavat työkaluluettelon, työvaiheen sivun, asetuslomakkeen ja MCP:n arvioista, jotka laskevat kunkin työvaiheen oman radan 100 mm/s pikaliikkeellä ja lisäävät 20 s jokaista työkalunvaihtoa kohti. Jos ikkuna on liian matala kortille, Pause ja Stop pysyvät pienessä kaistaleessa näkymän oikeassa alakulmassa. **Next op** (Page Down) ja **Previous op** (Page Up) keskeyttävät toiston työvaiheen alkuun, ja aihio on siinä tilassa, johon aiemmat työvaiheet sen jättävät. Lukemanäyttö nimeää työvaiheen ja lastuavan työkalun sekä sen T-numeron. Ohut merkki aikajanalla osoittaa jokaisen työkalunvaihdon, ja kunkin jakson työkaluvihje kertoo sen työvaiheen T-numeron. Kun ikkuna on liian matala toiston ohjainpainikkeille, pieni kaistale näkymän oikeassa alakulmassa säilyttää **Pause**-painikkeen (tai **Play**-painikkeen) ja **Stop**-painikkeen, joten voit aina pysäyttää toiston.
- {{ <icon name="tree-stock" /> }} **Deviate** vertaa koneistettua aihiota malliin ja värittää kohdat, joihin on jäänyt materiaalia tai joissa ohjelma on lastunnut kappaleen sisään. **Frame rest** ja **Frame gouge** vievät näkymän kummankin pahimpaan kohtaan.

Moniakselikoneistuksen tyypeillä, Probe-, Plasma Profile-, Waterjet Profile- ja Laser Profile -tyypeillä sekä EDM-tyypeillä (Wire Contour, Sinker Burn, Sinker Side Burn) on kullakin oma viitesivunsa, jossa kerrotaan asetukset, oletusarvot ja yleiset hylkäykset: [Moniakselikoneistuksen työvaiheet](@/guide/multi-axis/operations-multiaxis.md), [Mittaus kosketusjärjestelmällä](@/guide/operations/operations-probing.md), [Plasmaleikkaus](@/guide/operations/operations-plasma.md), [Vesileikkaus](@/guide/operations/operations-waterjet.md), [Laserleikkaus](@/guide/operations/operations-laser.md) sekä [Lanka- ja uppokipinätyöstö](@/guide/operations/operations-edm.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
