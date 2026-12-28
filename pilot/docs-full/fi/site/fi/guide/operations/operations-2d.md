+++
title = "2D-jyrsinnän työvaiheet"
description = "Yksi osio kutakin 2D-jyrsintä- ja reikätyyppiä kohti: mihin se on tarkoitettu, sen tärkeimmät asetukset ja oletusarvot, mitä se poimii ja todennäköisimmin vastaan tulevat hylkäykset."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on [työvaiheiden](@/guide/operations/_index.md) valintanauhan ryhmien **Milling 2D** ja **Drilling** työvaihetyyppien viiteopas (Probe-tyypistä katso [Mittaus kosketusjärjestelmällä](@/guide/operations/operations-probing.md)). Itse välilehdet ja se, mitä napsautus poimii, kuvataan kyseisellä sivulla. Siitä, mitä hylkäys yleisesti tarkoittaa, katso [Hylkäysviestin lukeminen](@/guide/reference/refusals.md).

Pituudet ovat millimetreinä (tuumina tuumadokumentissa) ja syöttöarvot yksikössä mm/min (in/min). Juuri luotu työvaihe alkaa seuraavilla oletusarvoilla: syöttö 1200, pistosyöttö 300, myötäjyrsiminen käytössä, varmuuskorkeus 25 aihion yläpinnan yläpuolella, yläraja mallin yläpinnassa, alaraja mallin alapinnassa, lastuamissyvyys 5, sivuttaissiirto 3 ja, jos tyypillä on sellainen, vetäytymistaso 10 aihion yläpinnan yläpuolella. Työvaihe, jonka tyyppi on vaihdettu, säilyttää aiemmat lukuarvonsa. Pocket, 2D Adaptive ja 2D Offset mitoittavat sisäänajokierukkansa arvoon 0.4 x työkalun säde, kun ne luodaan työkalun kanssa.

Jokainen työvaihetyyppi tarkistaa työkalunsa. Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular ja Bore lastuavat tasapäisellä varsijyrsimellä tai nurkkapyöristetyllä jyrsimellä; Slot, jolla on **Floor radius** (pyöreäpohjainen ura), lastuaa pallopäisellä varsijyrsimellä; Trace ja Engrave hyväksyvät minkä tahansa jyrsimen tai kartiotyökalun; V-Carve hyväksyy vain viistejyrsimen (V-terän); Slot Undercut hyväksyy vain T-urajyrsimen, kiilaurajyrsimen, lohenpyrstöjyrsimen tai lollipop-jyrsimen. Väärä työkalu hylätään viestillä, jossa se nimetään ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), ja jos dokumentissa ei ole sopivaa työkalua, ilmoitus kehottaa lisäämään sellaisen työkalukirjastoon.

Ctrl+napsautuksella voit muodostaa piirrevalinnan useista särmistä. CamCraft hyväksyy ensimmäisen särmän, vaikka se ei yksinään voi määrittää aluetta; **Generate** tarkistaa valmiin valinnan. Aktivoitu Boundary-rivi hyväksyy pinnat ja särmät työkalupalkin poimintatilasta riippumatta. Sen avoin raja voi sisältää erillisiä ketjuja, joiden välinen alue säilyy. Risteävät, toisiaan koskettavat tai moniselitteiset ketjut hylätään; Contour kulkee edelleen yhtä avointa rajaketjua pitkin. Include- ja Exclude-rajojen on pysyttävä suljettuina. Include- tai Exclude-raja voi olla myös suljettu ketju tai sijoitetun DXF-luonnoksen kokonainen taso (layer). Avoin ketju hylätään siinä viestillä, jossa se nimetään ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Raja joko rajoittaa rataa tai se hylätään. Alueen tyhjentävässä työvaiheessa, kuten 2D Pocket, Include-raja, joka on kokonaan jo koneistetun alueen sisällä, "adds no area, so it limits nothing" (ei lisää aluetta, joten se ei rajoita mitään), ja se hylätään generoinnissa viestillä, jossa se nimetään: jos haluat pitää lastuamisen kyseisen silmukan sisällä, aseta se sen sijaan **Boundary**-rajaksi. Raja, joka näkyy työvaiheen työkaluakselin suunnasta katsottuna sivulta päin (viivana), ei rajaa siinä suunnassa mitään aluetta, ja se hylätään, kun asetat sen. Ennen tätä sääntöä tallennettu työstörata näkyy kerran tilassa **Stale** ja generoidaan uudelleen.

Kohdassa **Geometry > Boundary > Tool** asetus **Inside boundary offset** siirtää poimittua särmää tai pinnan silmukkaa ennen työkalun rajaamista alueelle: positiivinen arvo laajentaa aluetta ulospäin ja negatiivinen arvo pienentää sitä. **Outside boundary offset** siirtää vain avoimen rajakäyrän aihion puoleista rajaa; poimittu särmä pysyy paikallaan. Esimerkiksi Outside boundary offset -siirto -2 mm vetää tyhjässä tilassa kulkevia työstökertoja 2 mm sisäänpäin siirtämättä kappaleen puoleista särmää. Suljetulla alueella ei ole ulkosivua, joten asetuksella ei ole siinä vaikutusta. Risteävät tai moniselitteiset rajat hylätään silti; korjaa poiminnat siirron lisäämisen sijaan.

Sininen näyttää työvaiheen liikkeet, oranssi katkoviiva lähestymisen ja vetäytymisen ja harmaa työkappaleen. Nämä kaaviokuvat eivät ole generoituja NC-ratoja, eikä niillä ole mittakaavaa.

<a id="dxf-profiles"></a>

## DXF-profiilit

DXF-profiili kuuluu työkappaleen kiinnityksen aihioon; se ei ole solidimalli. Katso [DXF-profiilin sijoittaminen](@/guide/set-up/setups.md#place-a-dxf-profile). 2D-työvaihe voi käyttää profiilia lähteenään. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive ja 2D Offset generoivat poimituista ketjuista tai tasoista (layer).** Muut 2D-työvaihetyypit, myös Face, hylkäävät sen viestillä, jossa se nimetään, eivätkä jätä työstörataa. 2D Contour, 2D Chamfer, Trace ja Engrave generoivat myös kokonaisesta profiilista. Chamfer vaatii suljetut piirretyt ketjut: avoin piirros ei kerro, kummalla puolella materiaali on. Jos haluat viistää kappaleen avoimen särmän, poimi sen sijaan kyseinen särmä mallista; avoimen mallisärmän puoli määräytyy sen alla olevasta seinästä. Contour, Trace ja Engrave tukevat myös avoimia ketjuja omin rajoituksin. Kokonainen profiili hylätään 2D Pocket-, Adaptive- ja Offset-työvaiheiden lähteenä. Poimi sen sijaan halutut suljetut ketjut tai taso (layer). Slot ja Trochoidal slot vaativat yhden poimitun uran ääriviivan tai keskiviivan, eivät koko profiilia. Yksi työvaihe lastuaa yhden ketjun: tee yksi työvaihe tason jokaiselle uralle. Keskiviiva voi olla suora tai kaareva (viivoja ja tangentiaalisia kaaria, katso Slot jäljempänä). Suljettu ketju tulkitaan aina uran ääriviivaksi, ei koskaan keskiviivaksi. Jyrsintäryhmän ulkopuolinen Wire Contour tukee yhtä poimittua suljettua ketjua, jos sen lanka- ja aihiotarkistukset täyttyvät. Profiililla ei ole mallin ylä- eikä alapintaa: käytä aihion tai kiinteän korkeuden viittauksia. Kallistetut 3+2-työvaiheet hylätään profiileilla.

Työvaiheessa [2D Chamfer](#2d-chamfer) piirretty ketju ei anna lupaa viistää säilytettävää kappaletta. Koko valinnan kattava limittymisen tarkistus käyttää näytteistettyjä alueita sekä jäljempänä kuvattua käyrän ja hilan pelivaraa. Se ei ole alkuperäisten käyrien tarkka leikkaustesti. Myös identtiset ketjut ja sisäkkäiset ketjut, joilla on yhteistä reunaviivaa, hylätään. Nämä tarkistukset tehdään ennen generointia kaikilla kärjen siirron arvoilla ja materiaalin puolilla, myös asetuksella Auto. Erilliset, aidosti sisäkkäiset, särmältään toisiaan koskettavat ja pisteessä toisiaan koskettavat näytteistetyt alueet kelpaavat edelleen, jos ne läpäisevät jäljempänä kuvatut puolen, työkalun ja siirron välyksen tarkistukset. Analyyttisesti sisäkkäisillä käyrillä, jotka ovat lähempänä toisiaan kuin niiden näytteistysvirhe, näytteistetyt reunaviivat voivat risteytyä, jolloin ne hylätään. Myös hilan pienet laskostumisvirheet voivat muuttaa todellisen kosketuksen hylkäykseksi, jonka syynä ovat yhtenevät reunaviivat; tämä ei takaa, että jokainen todellinen kosketus tai sisäkkäinen käyrä generoituu.

## Pohjan työvara

Kun haluat säätää viimeistä lastuamistasoa, aseta työvaiheessa **Face**, **2D Contour** tai **2D Pocket** välilehdellä **Heights** arvo **Pohjan työvara**. Positiivinen arvo jättää materiaalia tason **Bottom Z** tai **Cut Z** yläpuolelle. Negatiivinen arvo lastuaa kyseisen korkeuden alapuolelle, jos kappaleen, aihion ja kappaleen kiinnitysvälineen tarkistukset sallivat sen. Nolla säilyttää tavanomaiset lastuamistasot. **Stock to leave** määrää edelleen seinän säteittäisen työvaran. CamCraft hylkää viimeisen tason, joka on työvaiheen **Top Z** -tasolla tai sen yläpuolella. Jos työvaiheen **Face** työvara ei ole nolla, ota käyttöön **Stage down to Cut Z** ja aseta **Top Z** ja **Stepdown**. **Top Z** antaa CamCraftille yksiselitteisen rajan viimeiselle lastuamiskerralle. Yhden tason **Face** -työvaiheessa, jossa ei ole **Top Z** -arvoa, jätä **Pohjan työvara** nollaksi.

Vanhemmat projektit ja lastuamisreseptit, joihin ei ole tallennettu **Pohjan työvara** -arvoa (pohjan työvaraa), latautuvat arvolla nolla. Kirjasto, jossa on yksikin nollasta poikkeava työvara, käyttää lastuamisreseptin versiota 2. Vanhempi CamCraft hylkää koko kirjaston niin kauan kuin jossakin sen reseptissä on nollasta poikkeava työvara. Kirjasto, jossa on vain nollatyövaroja, käyttää versiota 1.

## Face

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Yläkuva yhdensuuntaisista tasojyrsinnän työstökerroista aihion yläpinnan yli.](../../../operation-paths.svg#Face)

**Käyttötarkoitus:** kappaleen yläpuolisen aihion poistaminen, yleensä ensimmäisenä työvaiheena. Uusi Face-työvaihe lastuaa vaiheittain aihion yläpinnasta alas kappaleen yläpintaan. Aloituspiste ja ulosajo ovat **Automatic**. Avoimessa **Geometry**-ryhmässä **Pick start** tai **Pick exit** ja napsautus kappaleeseen tai aihioon kirjoittavat pisteen; generaattori kohdistaa sen pinnan nurkkaan. **Type X Y** lähtee automaattisesta nurkasta. Valitse tämä taskutyövaiheen sijaan, kun tyhjennettävä alue on koko aihion yläpinta eikä kappaleen sisäpuolinen alue.

**Poiminnat:** ei tarvita. Oletuksena työvaihe tasojyrsii koko aihion ääriviivan alueen; poiminnat rajaavat sen pienemmälle alueelle.

Kun poimit pinnan, näkymäikkunan korkeusselitteessä näkyy kohdan **Cut** alla rivi **Picked face**: pinnan korkeus ja sen yläpuolella oleva aihio. Rivi ei muuta mitään korkeutta. Jos poiminnasta ei saada tasoa, rivi kertoo syyn ja sen, mitä pitää poimia sen sijaan. Esimerkiksi "open body" (avoin kappale) -kappaleen hilaverkossa on reikä: korjaa hilaverkko tai poimi suljetun kappaleen pinta. Kapeassa näkymässä rivi käyttää kahta riviä tai näyttää vain korkeuden tai syyn.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Cut Z | mallin yläpinta + 0 (aihion yläpinta + 0, kun kappaletta ei ole ladattu) |
| Korkeudet | Vaiheittainen lastuaminen alas Cut Z -tasoon (Top Z, lastuamissyvyys) | käytössä: Top Z tyhjä (aihion yläpinnasta), lastuamissyvyys 0.5 mm |
| Korkeudet | Pohjan työvara | 0 |
| Työstökerrat | Sivuttaissiirto (Y-väli) | 3 |
| Työstökerrat | Reiät | Nosto yli (tai lastuaminen tyhjän yli, nosto saarekkeiden yli; lastuaminen suoraan yli ilman nostoa) |
| Työstökerrat | Työstökerran aloituskohta | Auto, ei käytössä: rivit kulkevat reunasta reunaan, joten sisä- tai ulkopuolista järjestystä ei ole |

Ota välilehdellä **Passes** käyttöön **Arc turns at row ends**, kun haluat pyöristää käännökset tasojyrsinnän rivien välillä. Asetuksella **Arc radius = half the row spacing** käännös on puoliympyrä siellä, missä se mahtuu. Jos haluat asettaa pienemmän **Arc radius** -arvon, poista kyseisen valintaruudun valinta. Siellä, missä on tilaa, CamCraft yhdistää kaksi neljänneskaarta suoralla liikkeellä tasojyrsittävän alueen ulkopuolella.

**Do not touch** on kohdassa **Geometry > Boundary > Boundaries**. Valitse **Pick protected**, poimi mallin pinnat tai reunaketjut, valitse sitten **Done** ja **Apply**. **Clearance** lisää varmuusetäisyyttä koko työkalukokoonpanon (lastu-urat, varsi ja työkalunpidin) ympärille. Tasojyrsintärivit päättyvät ennen suojattuja kohteita, kun jokaiselle tasolle jää turvallinen tila; materiaali jää niissä kohdissa tasaamatta. Kun suojattu kohde estää yhden tai useamman alemman tasojyrsintätason niin, että tasaus pysähtyisi kohdan **Cut Z** yläpuolelle, CamCraft hylkää työvaiheen nimeävällä ilmoituksella (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) eikä vain pysähdy kesken pelkän huomautuksen kanssa. Kun yhdelläkään tasolla ei ole turvallista tilaa tasojyrsinnälle, CamCraft hylkää työvaiheen ilmoituksella `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Suojatut kohteet pysyvät korostettuina, kun työvaihe on valittuna.

**Suurin sivuttaissiirto.** Face-työvaihe hylkää sivuttaissiirron, joka on leveämpi kuin mitä sen työkalu puhdistaa yhdellä rivillä: kahden rivin väliin jäisi ripa. Varsijyrsin puhdistaa halkaisijansa leveyden. Nurkkapyöristetty jyrsin puhdistaa tasaisen osansa, eli halkaisijan vähennettynä kahdella kulman pyöristyssäteellä: 10 mm nurkkapyöristetty jyrsin, jonka kulman pyöristyssäde on 1 mm, sallii enintään 8 mm. Kääntöteräinen tasojyrsin puhdistaa kärjen lastuamishalkaisijansa (DC) vähennettynä kahdella nirkon säteellä, ei lastuavan osan yläreunan leveämpää halkaisijaa: 45 asteen jyrsin, jonka DC on 50 ja nirkon säde 0.8 mm, sallii enintään 48.4 mm. Uuden Face-työvaiheen alkuarvo on 3 mm jokaiselle työkalulle, joten aseta 2 mm varsijyrsimelle pienempi sivuttaissiirto. Face-työvaihe, joka tarvitsee vain yhden rivin, ei lue sivuttaissiirtoa.

**Mihin tasainen osa ei ulotu.** Nurkkapyöristetty jyrsin tai jyrsin, jolla on asetuskulma, jättää materiaalia Cut Z -tason yläpuolelle sinne, mihin sen tasainen osa ei ulotu: seinän viereen, tasaista osaa leveämmän ja yhden rivin vaativan pinnan reunoihin sekä silloitetun reiän viereen. Työvaiheen tilaksi tulee silloin keskeneräinen, ja sen huomautus ilmoittaa koon: kaistan leveyden, nurkkaharjanteen korkeuden ja leveyden tai reikien viereisen alueen. Tasapäinen varsijyrsin ei jätä tällaista harjannetta.

**Yleiset hylkäykset:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (sivuttaissiirto jättää kaistoja, joihin työkalu ei ulotu); "staged facing needs a positive stepdown" (porrastettu tasojyrsintä vaatii positiivisen lastuamissyvyyden); "Top Z (first cut level) is below Cut Z" (ensimmäinen lastuamistaso on Cut Z -tason alapuolella); "clearance plane not above the first cut level" (varmuustaso ei ole ensimmäisen lastuamistason yläpuolella); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (tasojyrsintä ei onnistu Cut Z -tasoon asti suojattuja kohteita väistäen).

<a id="2d-contour"></a>

## 2D Contour

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Näkymä ylhäältä: seinän ympäri seurataan yhtä profiilia, joka on saatu siirtona.](../../../operation-paths.svg#Contour)

**Käyttö:** yksi seinä, sisä- tai ulkopuolinen, jota seurataan usealla tasolla: profiilit, tapit ja reiät. Valitse tämä taskun sijaan, kun vain seinä täytyy lastuta.

**Valinnat:** seinää varten pinnat tai suljetut reunaketjut; avoimen ketjun voi lisätä avoimeksi rajaksi.

**Contour-sivu.** 2D Contour -työvaiheella (ääriviiva) on yksisarakkeinen sivu, ei välilehtiä. Yläreunan tilapalkki näyttää yhden tilasanan: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** tai **Blocked**. Sen alla kuusi taitettavaa ryhmää sisältää asetukset: **Tool and cutting data** (työkalu ja lastuamistiedot), **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** ja **Accuracy and output**. Taitettu ryhmä näyttää arvoistaan yhden rivin yhteenvedon, ja ryhmässä, jossa on ongelma, näkyy varoitusmerkki. Jokainen korkeusrivi (**Clearance** eli varmuuskorkeus, **Retract** eli vetäytyminen, **Top**, **Bottom**) näyttää allaan tuloksensa Z-arvona asetuksen työkappaleen nollapisteen suhteen; jos nollapisteen siirron mukaista Z-arvoa ei voida ilmoittaa (käännetty, ylösalaisin oleva tai kappale karassa -tyyppinen WCS), rivi näyttää maailmakoordinaatiston Z-arvon ja kertoo syyn. **Generate**, **Apply** ja **Close** ovat sivun alareunassa; **Rename**, **Clear toolpath**, **Discard edits** ja **Delete operation** ovat sivun lisävalikossa.

**Finish in this operation** (Passes-ryhmä) lisää rouhinnan työstökerran jälkeen lastuttavan viimeistelysarjan. Kun se on pois päältä, työvaiheessa ei ole viimeistelytietuetta. Kun se on päällä, alkuarvot ovat **Finish allowance** (`A`) 0.25 mm (säteensuuntainen materiaali, joka on kohdan **Stock to leave** `S` päällä ja jonka silityskerrat poistavat), **Finishing passes** (`N`) 1 (1–64) ja **Spring passes** 0 (0–4).

- **Säteensuuntaiset kaistat:** rouhintakaista lastuaa kohdassa `S + A`, kukin silityskerta `i` (`1..=N`) lastuaa kohdassa `S + A * ((N - i) / N)` niin, että viimeinen silityskerta päätyy kohtaan `S`, ja jokainen joustonpoistokerta toistaa tämän viimeisen seinäradan kohdassa `S`. Lopullinen **Stock to leave** (`S`) jää seinään ja pohjaan. Esimerkiksi `S = 0` mm, `A = 0.30` mm, `N = 2` ja `1` joustonpoistokerta antavat kaistojen työvaroiksi `0.30, 0.15, 0, 0` mm: rouhintakaista jättää `0.30` mm, silityskerta 1 jättää `0.15` mm, silityskerta 2 lastuaa arvoon `0` mm (`S`), ja joustonpoistokerta toistaa tämän `0` mm seinäradan. Kun `S = 0.10` mm sekä `A`, `N` ja joustonpoistokerta ovat samat, jokainen kaista on `0.10` mm suurempi (`0.40, 0.25, 0.10, 0.10`) ja jätettävää työvaraa jää `0.10` mm; silitystyövara `A` on rouhintakaistan ja arvon `S` välinen materiaali, ei lopullinen työvara.
- **Viimeistelysyöttö:** **Override finish feed** (Tool-ryhmä) kopioi käyttöön otettaessa nykyisen arvon **Feed** kenttään **Finish feed** ja pitää sen sen jälkeen riippumattomana myöhemmistä arvon **Feed** muutoksista; valinnan poistaminen saa silitys- ja joustonpoistokerrat perimään taas arvon **Feed**. Ohitus säilyy työvaiheessa, kun sarja on pois päältä.
- **Sisään- ja ulosajot, vetäytymiset ja hylkäykset:** jokainen kaista käyttää uudelleen työvaiheen sisään- ja ulosajoasetuksia, ja säteensuuntaisten kaistojen välillä tehdään vetäytyminen varmuustasoon. Nykyiset terän sädekorjauksen (G41/G42) rajoitukset ovat voimassa, ja jos jotakin myöhempää kaistaa ei voida lastuta puhtaasti, työvaihe hylätään nimeävällä ilmoituksella.
- **Milloin käyttää erillistä työvaihetta:** käytä erillisiä rouhinta- ja viimeistelytyövaiheita, kun silitys vaatii eri työkalun tai sisäänajotavan, ja käytä taskun pinta-alan tyhjennyksessä erillistä **2D Pocket** -työvaihetta (tasku) viimeistelyyn sen sijaan, että toistaisit pinta-alan tyhjentävän radan. Apply välittää arvot saman kumottavissa olevan muokkauksen kautta kuin MCP, ja virheellinen arvo hylätään ilmoituksella, joka nimeää sen.

Sijoitetussa DXF-profiilissa jokaisella avoimella luonnosketjulla on kohdassa **Per-chain overrides** valinta **Centerline**, **Left** tai **Right**. Left ja Right asettavat työkalun keskipisteen ketjusta terän säteen ja arvon **Stock to leave** summan päähän. Ketjuun kuuluva tuontijärjestyksessä ensimmäinen peruselementti määrää ketjun suunnan. Suoraan piirustukseen kuuluvat entiteetit (ei INSERT-elementin kautta tulevat) tulevat ennen purettuja INSERT-elementtejä; lohkon omat kohteet tulevat ennen sisäkkäisiä INSERT-elementtejä. Peilaus tehdään ennen tätä valintaa. Jos peruselementtien suunnat ovat sekaisin, ketjulla ei ole yhtä piirrettyä suuntaa, joten tarkista ilmoitetut päätepisteet ja esikatselu. Left ja Right käyttävät tätä suuntaa **Reverse**-käännön jälkeen; työvaiheen myötäjyrsintäasetuksen muuttaminen muuttaa lastuamissuuntaa, ei valittua fyysistä puolta. Centerline säilyttää nykyisen ketjua pitkin kulkevan liikkeen. Nimenomainen Left- tai Right-valinta on kyseisen ketjun osalta etusijalla työvaiheen Side-asetukseen nähden. Suljetuilla luonnosketjuilla säilyvät Auto-, Inside- ja Outside-valinnat.

Geometrian uudelleenpoiminta tai lähteen vaihtaminen poistaa periytyneet Left- ja Right-valinnat ketjuilta, jotka eivät enää ole valittuina; Undo palauttaa lähteen ja sen valinnat yhdessä. Vanhoilla, ei-aktiivisilla Inside/Outside- tai Reverse-riveillä ei ole vaikutusta. Nimenomaisesti annetun Left/Right-rivin täytyy nimetä valittu avoin ketju; muutoin se hylätään ilmoituksella, joka nimeää sen, myös projektin avaamisen jälkeen. Jos valittua profiilia ei voida lukea, CamCraft säilyttää sen valinnat ja ilmoittaa lukuvirheen eikä poista niitä huomaamatta.

MCP käyttää samaa asetusta kohdassa `set_operation_geometry`: `sketch_chain`-poiminnassa voi olla `"side":"left"` tai `"side":"right"` sekä valinnainen `"reverse":true`. Avoimelle keskiviivalle jätä `side` pois tai anna `null`. Avoimelle luonnosketjulle `list_features` palauttaa arvot `drawn_start` ja `drawn_end` maailmakoordinaatteina. Valitse Left tai Right katsoen pisteestä `drawn_start` kohti pistettä `drawn_end` ja käytä sen jälkeen Reverse-kääntöä. Suljetulla ketjulla kumpikin kenttä on null. Vanhemmat kentät `start` ja `end` säilyttävät kanonisen järjestyksensä nykyisiä asiakasohjelmia ja muuttumatonta, asettamattoman keskiviivan liikettä varten; ne eivät kerro piirrossuuntaa. Avoimen ketjun Inside/Outside ja suljetun ketjun Left/Right hylätään ilmoituksella, jossa mainitaan ketjun nimi. Nämä ketjukohtaiset valinnat eivät muuta kohdan **Boundaries** materiaalipuolen säätimiä eivätkä koske 2D Chamfer -työvaihetta (viiste).

Luonnosketju, jolle on valittu puoli ja joka koskettaa itseään, kulkee takaisin omaa reittiään tai jonka siirto on taittunut, hylätään ilmoituksella, jossa mainitaan ketjun nimi. Sen pääliikkeen, sisäänpiston, sisään- ja ulosajoliikkeiden ja niiden jatkeiden täytyy lastuamissyvyydellä pysyä valituista suljetuista seinistä ja puolen saaneista avoimista seinistä vähintään terän säteen ja arvon **Stock to leave** summan päässä. Hipaisuvara on pienempi arvoista 0.01 mm ja puolet tästä siirrosta; todellinen kosketus hylätään silti. Sisään- tai ulosajoliike, joka ylittää saman seinän toisen haaran, hylätään myös töissä, joissa on vain aihio. Myös suljettujen ketjujen radat tarkistetaan puolen saaneita avoimia seiniä vasten, mukaan lukien niiden lähteen yläpinnan korkeus, kun se siirtyy lastuamiseen. Hylkäysilmoitus nimeää seinän ja lastuttavan ketjun tai kertoo, että kyseessä on ryhmä, kun useita suljettuja silmukoita lastutaan yhdellä kertaa. Avoimet keskiviivat, joille ei ole asetettu puolta, eivät ole seiniä ja säilyttävät pyydetyn liikkeensä, mutta niiden lopullisten lastuavien ratojen täytyy myös väistää samassa työvaiheessa oleva puolen saanut seinä. Käytä tahalliseen ylitykseen erillistä keskiviivatyövaihetta. Kun puolen saanutta avointa ketjua ei ole, nykyinen toiminta ei muutu. Myös asettamattomat keskiviivat säilyttävät nykyiset hylkäysilmoituksensa. Myös kannakset sekä lähteen aloitus- ja ulosajovalinnat hylätään tälle liikkeelle. Nykyiset avoimen ketjun ohjaus- ja kulutuskorjauksen tarkistukset ovat edelleen voimassa; sisään- ja ulosajoliikkeet, syvyystasot, sisäänajotavat materiaaliin ja siirtymät toimivat kuten ennenkin. Tarkista esikatselu ja luotu rata ennen postprosessointia.

Nämä lisätyt seinätarkistukset käyttävät jänneapproksimaatioita eivätkä tarkkaa etäisyyttä käyrään. CL-kaarille pyydetään 0.001 mm:n jänteen korkeutta (sagittaa); DXF-ketjujen näytteille pyydetään 0.0001-0.0005 mm työvaiheen toleranssin mukaan. Kumpikin näytteistin rajoittaa kaaren enintään 1024 segmenttiin. Kun nämä pyydetyt virherajat saavutetaan, todellinen varmuusetäisyys voi olla noin 0.0015 mm pienempi kuin näytteistetty tulos, hipaisulle sallitun vähäisen poikkeaman lisäksi. Hyvin suurella kaarella näytteistimen rajat voivat tehdä sen jänteistä epätarkempia. Tällöin tarkistus vaatii suuremman varmuusetäisyyden, joten tämä raja pätee edelleen. Pystysuora (XZ tai YZ) sisäänajokaari voidaan hylätä juuri materiaalin yläpuolella, kun etäisyys on enintään kaksi kertaa sen oma jännevirhe. Jos sellaisen avoimen ketjun, jolle on valittu puoli (Left tai Right), jänteet ovat liian epätarkkoja sen oman ajon tarkistamiseen, ketju hylätään ja ilmoitus nimeää sen. Jaa tällainen käyrä lyhyemmiksi kaariksi. Suljettua ketjua ei hylätä pelkästään tästä syystä, vaan vain silloin, kun sellaisen ketjun lastuava rata, jolle on valittu puoli, tulee sen lähelle.

Jos lähdepiirroksen tuotua geometriaa, kerroksia tai piirtojärjestystä muutetaan, työvaihe, jossa on Left/Right-ketju, vanhentuu. Tämä koskee myös ketjuja, joita et valinnut, sekä muutoksia, jotka säilyttävät kaikki ketjujen tunnukset. Generoi työvaihe uudelleen.

Kun **Do not touch** on käytössä, esikatselu näyttää edelleen nimellisen ajon. Se lukee suojatut kohteet vastatakseen ratalaskennan päätöstä; Generate tarkistaa lastuavan radan, joka jää jäljelle, kun suojatut alueet ovat leikanneet sitä. Asetuksessa, jossa on kallistettu nollapisteen siirto, esikatselu voi näyttää ajon, jonka Generate hylkää.

| Ryhmä | Asetus | Oletus |
|---|---|---|
| Geometria | Puoli | Auto (Inside, Outside); Auto voi valittujen renkaiden perusteella päätyä arvoon Inside, ja ilmoittaa siitä |
| Korkeudet | Vetäytyminen (työstökertojen välissä) | aihion yläpinta + 10 |
| Korkeudet | Lastuamissyvyys | 5 |
| Korkeudet | Pohjan työvara | 0 |
| Työstökerrat | Jätettävä materiaali | 0 |
| Työstökerrat | Kannasten määrä / leveys / korkeus | 0 / 5 / 1 |
| Lähestyminen / Poistumisliike | Lähestyminen/poistuminen | Linear, pituus 8 (None, Arc, Tangential, Perpendicular) |
| Lähestyminen / Poistumisliike | Sisäänajo | Sisäänpisto, kierukan säde 1 |
| Tarkkuus ja tuloste | Toleranssi | 0.01 |

Kannas ei saa olla lastuamissyvyyttä korkeampi. Kun kannakset ovat käytössä, lastuamissyvyyttä (Top Z miinus Bottom Z) suurempi kannaksen korkeus hylätään ja ilmoitus nimeää sen, esimerkiksi "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", joten kannaksen ylitys ei voi koskaan nousta varmuustason yläpuolelle.

**Kannasten sijainnit.** Oletuksena kannakset jaetaan tasaisesti jokaisen suljetun renkaan ympärille. Jos haluat sijoittaa jokaisen kannaksen sinne, missä työ sitä vaatii, ilmoita sen sijainti mallin X/Y-pisteenä: MCP:ssä `edit_operation` ja `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (määrän on oltava sama kuin sijaintien lukumäärä); projektitiedosto säilyttää ne kohdassa `picks.tabs`, ja tällainen tiedosto tallennetaan versiona 104, jotta vanhempi CamCraft hylkää sen eikä jaa kannaksia tasavälein. Contour-sivu näyttää toistaiseksi vain kannasten määrän. Jokainen sijainti kuuluu sitä lähimpään suljettuun renkaaseen - poimi se seinältä tai sen vierestä, enintään puolentoista työkalun halkaisijan ja jätettävän työvaran päässä terän radasta - ja yksi kannas keskitetään siihen. Jokainen rengas, johon kannasten määrä tekisi kannaksia - jokainen kannaksen yläpinnan alapuolella lastuttava rengas, koko mallin muodossa kaikkien syvyyskaistojen renkaat - tarvitsee vähintään yhden sijainnin: rengas ilman sijaintia voisi irrottaa kappaleensa, joten muoto hylätään ja hylkäyksen sijaintimerkintä osoittaa kyseisen renkaan. Vain rengas, johon yksikään kannas ei mahdu, jää kokonaiseksi kannaksen yläpinnan alapuolelle, kuten kannasten määrää käytettäessäkin. Hylkäys nimeää kannaksen sen järjestysnumerolla luettelossa. Kannas noudattaa samaa sääntöä kuin määrän perusteella tehty kannas: kannaksen yläpinnan alapuolelle jätetään lastuamatta sen leveys lisättynä työkalun halkaisijalla, leveämmin silloin, kun nurkka tai muotoon ajo vaatii sitä leveyden säilyttämiseksi, eikä kannasta koskaan siirretä. Sijainti, jossa sääntöä ei voida noudattaa, hylätään ilmoituksella, joka nimeää sen, eikä mitään lastuta: sijainti, joka ei osu millekään renkaalle, kaksi kannasta, jotka limittyvät tai kasvavat yhteen, rengastaan pidempi kannas, rengas, jota ei lastuta kannaksen yläpinnan alapuolelta, tai kannas, johon toinen lastuava rata leikkaa. Aloituspiste ilmoitettujen sijaintien ohella, kallistettu (3+2) muoto, DXF-luonnoslähde, avoimet jaksot ja **Do not touch** -kohteet hylkäävät toistaiseksi ilmoitetut sijainnit; sijaintien poimiminen näkymässä ja luettelo Contour-sivulla tulevat seuraavassa vaiheessa.

**Side Auto valitulla renkaalla** lukee kappaletta renkaan omalta korkeustasolta. Se katsoo juuri poimintojen korkeusvälin yläreunan alapuolelta ja juuri alareunan yläpuolelta ja selvittää, kummalla puolella on materiaalia. Siksi ei-läpimenevän reiän reuna lastutaan sisäpuolelta, vaikka reiän pohja täyttää ylhäältä katsottuna kappaleen ääriviivan. Jos nämä kaksi tasoa antavat eri tuloksen tai materiaalia on molemmilla puolilla, Auto hylkää valinnan ja ilmoittaa: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Aseta tällöin Side itse. Jos millään tasolla ei näy materiaalia kummallakaan puolella (levykappale), kappaleen ääriviiva ratkaisee.

Myös valittu rengas, jonka valittu puoli on jokaisella korkeustasolla kappaleen sisällä, hylätään, eikä terää ajeta pelkällä ylätasolla ilmassa lastuamatta. Esimerkiksi Outside reiän seinällä: ilmoitus nimeää renkaan, kappaleen yläpinnan ja korjaustavan: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Koko mallin Contour toimii ennallaan. Jos koko mallin Contour jättää materiaalia pystyyn kahden ääriviivan pyyhkäisyjen väliin, huomautus nimeää paikan ja korkeuden ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Työkalurata on sama; poista tämä materiaali taskutyövaiheella tai varmista, että seinä pysyy pystyssä.

Kappaleesta poimittu avoin jakso lastuaa tyhjän tilan puolellaan, siirrettynä työkalun säteen ja jätettävän työvaran verran. Aihiosta poimitulle jaksolle **Side** sen sijaan valitsee siirron suunnan: Inside siirtää aihiota kohti ja Outside siitä poispäin. Auto siirtää kappaleesta poispäin; se edellyttää, että jokaisella korkeustasolla on selvää, kummalla puolella kappale on. Moniselitteinen puoli hylätään. Tarkasta luotu rata ennen postprosessointia. CamCraft hylkää avoimen jakson, jonka tyhjän tilan puoli vaihtuu tai jonka siirto lastuaa säilytettävää kappaletta. Kappalelähteinen jakso, jonka vieressä ei ole kappaleen materiaalia, säilyttää ajon keskiviivalla, ja radan huomautukset kertovat tämän.

Ota **Passes**-välilehdellä käyttöön **Arc turns at corners** pyöristääksesi nurkat, jotka kääntyvät tyhjään tilaan päin. Kappaleeseen päin kääntyvät nurkat pysyvät terävinä, ja radan huomautukset yksilöivät ne. **Arc radius = tool radius** on automaattinen asetus. Poista sen valinta, jos haluat antaa arvon **Arc radius**.

Sisäpuolinen **Ramp**-sisäänajo laskeutuu muotoon ajoa ja rengasta pitkin sisäänajokulmassa. Jos sisäänajokulmaa ei ole asetettu, se on 3 astetta linkityskulmasta riippumatta. Jos tälle rampille on liian vähän tilaa, rata ilmoittaa korvaavasta ratkaisusta ja käyttää sisäänpistosyöttöä. Lue luodut sisäänajon huomautukset.

Ulkopuolisessa muodossa **Ramp** laskeutuu myös lähestymistä ja rengasta pitkin jokaiselle korkeustasolle. **Helix** käyttää samaa ramppia, ei kierukkarataa; radan huomautus selittää korvaamisen kerran. Oletusarvo **Plunge** on ennallaan. Jos korkeustasolla on kannaksia tai lähestyminen ja rengas ovat liian lyhyet rampin kulmalle, rata käyttää sen sijaan lähestymisessä hipaisevaa sukellusta ja ilmoittaa syyn. Tarkasta nämä huomautukset ja luotu laskeutuminen. Tämä ei lupaa ramppia jokaisen samalla syvyydellä olevan renkaan välille.

Ulkopuolisen muodon **Arc**-sisäänajo laskeutuu seinän vieressä kaarta pitkin, joka päättyy ensimmäisen lastuavan liikkeen suuntaan. Pikaliike pysähtyy korkeudelle **Plunge height** aihion yläpinnan yläpuolelle (oletuksena 2 mm), kuten muissakin sisäänajoissa. Sen jälkeen työkalu laskeutuu kaaren alkuun sisäänpistosyötöllä. Koko kaari ajetaan lastuamissyötöllä, sen jyrkkä alkuosa mukaan lukien. Jos haluat hidastaa kaarta, aseta **Entry feeds > Ramp / helix / arc feed**.

Kaarevan tai kaarimaisen lähestymisen päällä oleva ramppi pysyy lähestymisen tyhjässä tilassa, kun pudotus mahtuu siihen, ja kulkee renkaalla vain silloin, kun lähestyminen on tyhjä tai liian lyhyt. Rampin kaariosuudet kirjoitetaan kierukkakaarina työvaiheen toleranssilla, ei monina lyhyinä suorina jänteinä; rampin kulma pätee molemmissa. Tämä korvaa aiemman rampin, joka jatkui seinälle asti.

Kun käytössä on ohjaus- tai kulutuskorjaus (**In control (G41/G42)** tai **Wear (G41/G42)** kohdassa **Accuracy and output > Cutter compensation > Compensation**), Ramp- ja Helix-sisäänajot (**Entry > Type**) tai siirtymät korkeustasolta toiselle (**Linking > Level to level**) hylätään ilmoituksella, joka nimeää ne (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Koska ramppi laskeutuu lähestymistä ja rengasta pitkin ennen kuin G41/G42 kytkeytyy, ohjauksen terän säteen tai kulutuksen rekisteri ei vaikuta tähän laskeutumiseen, ja se voisi lastuta valmista seinää. Käytä **Plunge**- tai **Arc**-sisäänajoa ja -siirtymää tai vaihda **In computer** -korjaukseen; älä poista korjauksen tarkistusta radan saamiseksi.

**Ohjauksen korjaus ja kulutuskorjaus avoimella ääriviivalla.** **In control** ja **Wear** toimivat myös avoimella ääriviivalla, jonka materiaalipuoli tunnetaan: luonnosketju, jonka asetus on Left tai Right, avoin raja, jonka rajaustapa on Inside tai Outside, sekä avoin reunajakso, joka on valittu kappaleesta, jossa sen vieressä on materiaalia. Avoimella keskiviivalla ei ole seinää, josta siirto voitaisiin tehdä, joten se hylätään edelleen, ja ilmoitus nimeää sen: luonnosketju, jonka puolta ei ole asetettu, avoin raja keskiviivallaan (rajaustapa On) tai jakso, jonka vieressä ei ole kappaleen materiaalia. Valitse niille **In computer**. G41/G42 kytkeytyy sisään tullessa ja G40 peruuttaa sen poistuttaessa, joten lähestymis- ja poistumisliikkeet tarvitsevat tilaa: Perpendicular- tai Linear-liikkeen on oltava vähintään työkalun säteen pituinen, tai Arc- tai Tangential-liikkeen kanssa tarvitaan jatkeet **Before lead-in** ja **After lead-out** (**Lead in / Lead out > Extensions**), kumpikin vähintään työkalun säteen pituinen. Linear-liike jatkuu avointen päiden ohi materiaalin ulkopuolella, joten kapeaan avoimeen uraan voidaan silti ajaa sisään ja siitä ulos yhdensuuntaisia kaistoja pitkin. Kiinnityskannakset, kulmapyöristykset, **Overlap past the start**, alhaalla pysyvät siirtymät, Ramp- ja Helix-sisäänajot (ramppi ja kierukka) sekä kallistetut (3+2) asetukset hylätään edelleen, kun käytössä on ohjauksen korjaus tai kulutuskorjaus. Samoin hylätään **Do not touch**-valinnan tekemä katkaisu sekä sisäkulma tai kaari, joka on ohjauksen korjaustilassa liian ahdas työkalulle.

<div class="guide-pair">

![2D-ääriviivan työstörata ilman lähestymistä, pistoliike suoraan työkappaleen kulmaan](../../../images/guide/op-2d-lead-before.png) *Ennen: kun Lead-asetus on None, pisto tehdään suoraan ääriviivalle.*

![2D-ääriviivan työstörata, jossa kuuden millimetrin kaareva lähestyminen kaartuu tangentiaalisesti seinään](../../../images/guide/op-2d-lead-after.png) *Jälkeen: kaareva lähestyminen tulee tangentiaalisesti vapaan aihion puolelta.*

</div>

**Yleisiä hylkäyksiä:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (reikä on työkalua kapeampi – vaihda Side-asetukseksi Outside tai valitse pienempi työkalu); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (väliä kohdassa (x, y) ei voi lastuta: se on työkalun halkaisijaa kapeampi); "a Contour's open boundary must be an open chain" (ääriviivan avoimen rajan on oltava avoin ketju); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (valittu korjaus ei toimi valitulla sisäänajolla tai tasosiirtymällä).

2D Contour hyväksyy **Do not touch**-pinnat ja -reunat (Geometry-ryhmä, **Boundaries**). Koko työkalu pysyy niistä erillään lastuavissa liikkeissä, lähestymis- ja poistumisliikkeissä, siirtymissä ja pistoliikkeissä. Lastuava liike, joka ei voi pysyä erillään, hylätään, ja ilmoitus nimeää sen.

**Viimeistelyjakso.** Kun **Finish in this operation** on käytössä (Passes-ryhmä), ääriviiva lastuaa viimeistelyjakson valituille suljetuille renkaille, valituille avoimille jaksoille sekä koko mallin ja aihion lähteille. Rouhintakaista lastuaa etäisyydellä seinästä, joka on jätettävä työvara ja lisäksi **Finish allowance**. Sen jälkeen silityskerrat siirtyvät yhtä suurin askelin lähemmäs seinää, kunnes jäljellä on vain jätettävä työvara, ja jokainen jälkiajo (spring pass) lastuaa jätettävän työvaran kohdalla. Pohjaan jää jokaisessa kaistassa jätettävä työvara. Rouhintakaista lastuaa arvolla **Feed**. Silitys- ja jälkiajokaistat lastuavat arvolla **Finish feed** tai arvolla Feed, kun ohitusarvoa ei ole asetettu, ja lähestymis- ja poistumisliikkeiden syötöt noudattavat oman kaistansa syöttöä. Jokainen kaista suunnitellaan erikseen omine lähestymis- ja poistumisliikkeineen ja syvyystasoineen, ja työkalu nousee kaistojen välillä varmuustasolle. Yksi säteissuuntainen kaista lastutaan kokonaan, sen kaikki renkaat, jaksot ja syvyystasot, ennen kuin seuraava kaista alkaa. Jos jotakin kaistaa ei voida lastuta, työvaihe hylätään, ja ilmoitus nimeää kaistan ja sen etäisyyden seinästä, esimerkiksi `rough band 1 of 2 at 6.0000 mm from the wall`.

Yhdessä valintaluettelossa voi olla sekä suljettuja renkaita että avoimia jaksoja. Tällöin jokainen säteissuuntainen kaista lastuaa ensin renkaansa ja niiden jälkeen jaksonsa, ja työkalu nousee näiden välillä varmuustasolle. Kiinnityskannakset, **Do not touch**-kohteet, ohjauksen korjaus tai kulutuskorjaus, 3+2-kallistus ja DXF-luonnoslähde hylätään viimeistelyjakson yhteydessä, ja ilmoitus nimeää ne. Niitä ei lastuta yhtenä työstökertana.

**Aloituspiste avoimella jaksolla.** Aloituspiste, jonka valitset kappaleen tai aihion avoimelta jaksolta, otetaan käyttöön siinä jakson päässä, josta lastuaminen alkaa. Piste on jakson piste, ei työstöradan piste. Jos valinta osuu toiseen päähän, jakson varrelle tai sellaiseen aloituskohtaan, joka voisi kuulua kummalle tahansa kahdesta päästä, se hylätään, ja ilmoitus nimeää sen. Hylkäysilmoitus nimeää myös valittavan pään.

**Lukukelvottomat kappaleet hylätään.** Contour ei enää ilmoita lastuamista eikä viestiä "the part is solid below it", kun kappaleen syvyysleikkausta ei voida lukea. Koko mallin, kappaleen, vältettävien kohteiden ja valittujen kohteiden radat hylätään, ja ilmoitus kertoo, ettei leikkausta voida lukea (esimerkiksi avoin tai ei-monistollinen (non-manifold) kuori). Ulkoääriviivaa, joka normalisoituu tyhjäksi, ei enää tulkita vapaaksi. Korjaa malli tai tuo se uudelleen ja generoi sitten uudestaan.

**Työkalut, jotka eivät lastua keskeltä.** Työkalu, joka ei lastua keskeltä, tekee pistoliikkeen lähestymisen kohdalla tai tasolta toiselle vain siellä, missä sen koko kiekko on erillään asetukselle määritellystä aihiosta. CamCraft todentaa tämän varman päälle mitoitetulla aihion peitteellä, jota on kasvatettu aihion hilaverkon virheen verran (pyörötangossa mukana on todellinen pyöreä muoto hilaverkon jänteiden välissä). Jos aihiota ei ole määritelty tai kiekko limittyy peitteen kanssa, pistoliike hylätään, ja ilmoitus nimeää sen. Samoin hylätään aihio, jonka hilaverkon tarkkuutta ei tunneta.

**Syötön aloituskorkeus.** Lead in / Lead out -välilehden **Feed start** -ryhmää, jossa pistoliike vaihtuu pikaliikkeestä syöttöön, lukevat vain 2D Contour ja 2D Pocket. Kaikki muut työvaihetyypit hylkäävät annetun korkeuden, ja ilmoitus nimeää sen (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** hyväksytään edelleen kaikissa tyypeissä. Aiemmalla julkaisuversiolla tallennettu projekti, jossa muun tyyppiselle työvaiheelle on annettu korkeus, avautuu niin, että korkeus luetaan arvona Auto, ja latausilmoitus nimeää työvaiheen.

## 2D Pocket

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Yläkuva työstökerroista, jotka tyhjentävät taskun sisäpuolen.](../../../operation-paths.svg#Pocket)

**Käyttö:** suljetun alueen sisäpuolen tyhjentäminen pohjaan asti niin, että saarekkeet jäävät pystyyn. Model-sivun **Detect pockets / slots** etsii taskut ja luo yhden kullekin riville.

**Valinnat:** pohjapinta tai suljettu reunaketju; avointa ketjua ei hyväksytä sisällyttäväksi eikä poissulkevaksi rajaksi.

Valitse DXF-profiilista suljetut ketjut tai profiilin taso (layer). Saman profiilin toisen valitun ketjun sisällä oleva ketju on saareke. Eri profiilien ketjut eivät koskaan muodosta saarekkeita toistensa sisään. Jos yhden profiilin valittu silmukka kiertää toisen profiilin saarekkeen, myös tämä saareke tyhjennetään. Avoimet ja osittain päällekkäiset ketjut hylätään niitä valittaessa, ja ilmoitus nimeää ne. DXF-ketjuille tehty tasku ei hyväksy kallistusta. Poista kallistus. Aseta korkeudet aihion perusteella, koska DXF-profiilissa ei ole mallin korkeuksia. 2D Adaptive ja 2D Offset hyväksyvät samat valinnat.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Työstökerrat | Strategia | Auto (Zigzag, Waterline, Offset rings); Auto valitsee pyöreälle ääriviivalle Waterline-strategian, muuten Zigzag-strategian |
| Työstökerrat | Sivuttaissiirto | 3 |
| Työstökerrat | Jätettävä materiaali | 0 |
| Työstökerrat | Optimal load (% arvosta D) | noin 14.6 (käytössä Offset rings -strategiassa) |
| Työstökerrat | Työstökerran aloituskohta | Auto (Inside, Outside); käytössä Waterline- ja Offset rings -strategioissa |
| Korkeudet | Lastuamissyvyys | 5 |
| Korkeudet | Pohjan työvara | 0 |
| Lähestyminen / Poistumisliike | Sisäänajo | Helix (kierukka), säde 1 (Plunge (pisto), Ramp (ramppi), Arc) |

**Liian pieni askel postprosessoitavaksi.** Työstökertojen välin (sivuttaissiirron tai **Optimal load** -arvon antaman askeleen) on oltava vähintään 0.001 mm, joka on pienin askel, jonka postprosessoitu koordinaatti voi esittää. Pienemmällä askeleella postprosessori kirjoittaisi liikkeitä, jotka pyöristyvät samaan koodisanaan, joten se hylätään ennen kuin mitään geometriaa muodostetaan, ja ilmoitus nimeää sen ("stepover ... mm is below the 0.001 mm posting lattice" tai "optimal-load step ...").

**Ramppi ilman rampin kulmaa.** **Ramp**-sisäänajo, jolle ei ole asetettu rampin kulmaa, laskeutuu 3 asteen kulmassa ensimmäistä lastuavaa rataa pitkin, ei koskaan jyrkemmin. Jos tämä ramppi ei mahdu, sen tilalla käytetään kierukkaa, ja radan huomautus mainitsee sen. Jos kierukkakaan ei mahdu, työvaihe hylätään, ja ilmoitus nimeää sen ("entry refused: no ramp at the default ramp angle and no helix fits"); kokeile pienempää kierukan sädettä tai toista sisäänajotapaa. Sisäänajo ei koskaan tee rampin sijasta pistoliikettä umpinaiseen aihioon.

![2D-taskutyövaihe valittuna, Passes-parametripaneeli ja monitasoinen taskun työstörata näkymässä](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![2D-taskun siksak-työstörata, jossa leveä neljän ja puolen millimetrin sivuttaissiirto jättää työstökertojen välit harvoiksi](../../../images/guide/op-2d-stepover-before.png) *Ennen: leveämpi sivuttaissiirto (4.5 mm) sijoittaa työstökerrat kauemmas toisistaan.*

![2D-taskun siksak-työstörata, jossa hieno yhden pilkku kahdeksan millimetrin sivuttaissiirto täyttää pohjan tiheillä työstökerroilla](../../../images/guide/op-2d-stepover-after.png) *Jälkeen: pienempi sivuttaissiirto (1.8 mm) sijoittaa työstökerrat tiheästi koko pohjalle.*

</div>

<div class="guide-pair">

![2D-taskun waterline-työstörata, jossa suora pystysuuntainen pisto toimii sisäänajona suoraan taskun pohjaan](../../../images/guide/op-2d-entry-before.png) *Ennen: Plunge-sisäänajo tekee pistoliikkeen suoraan Z-akselin suunnassa.*

![2D-taskun waterline-työstörata, jossa kierukkamainen sisäänajo laskeutuu vähitellen kuhunkin taskun syvyyteen](../../../images/guide/op-2d-entry-after.png) *Jälkeen: Helix-sisäänajo (kierukka) kiertyy alas ohjelmoidulla säteellä.*

</div>

**Pass starts at** (Passes-välilehti) määrittää, mistä kunkin tason renkaat alkavat. Se on sama valinta kuin työvaiheessa 2D Offset:

- **Auto** lastuaa renkaat alueen keskeltä ulospäin. Kun alueella on saareke ja alueen ulkoreuna on joka puolelta aihion ulkopuolella, Auto aloittaa ulkoreunasta, kuten **Outside**. Tällöin läpi asti ulottuva lastuaminen ei irrota saarekkeen ja aihion reunan välissä olevaa aihiokaistaletta.
- **Outside** aloittaa alueen ulkoreunasta ja etenee sisäänpäin. Outside-rajauksessa ulkoreuna on aihion reuna.
- **Inside** aloittaa saarekkeen tai kappaleen seinältä ja etenee ulospäin.

Vain rengasstrategioilla (Waterline, Offset rings) on renkaiden järjestys. Kun kappaleen ympäri ajetaan rengasratoja, rengasten välinen siirtymä, joka ei voi pysyä syvyydessä, nousee **Between passes**-tasolle (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** nostaa varmuuskorkeudelle, ja **Retract plane** tai **Keep down** nostaa vetäytymistasolle, ja taso nimetään ryhmitellyssä nostohuomautuksessa. Kun valitset **Helix**, **Ramp** tai **Plunge** ja Waterline- tai Offset rings -strategiassa on valittuna **Inside** tai **Outside**, kyseinen sisäänajo säilyy ja annetaan yksi neuvoa-antava varoitus (`entry_not_recommended`), joka suosittelee vaihtoehtoa **Arc**. Siksak-rivit ja jäännöskoneistus säilyttävät oman järjestyksensä ja aiemmat siirtymänsä. Kun niille asetetaan Inside tai Outside, radan huomautuksissa sanotaan, että asetusta ei käytetä.

**Do not touch** koskee myös 2D Pocket -taskukoneistusta, jäännöskoneistus mukaan lukien. Valitse kohdassa **Geometry > Boundary > Boundaries** toiminto **Pick protected** ja poimi mallin pintoja tai reunaketjuja. Valitse **Done**, aseta **Clearance** ja valitse **Apply**. Kieltoalue suojaa työkalun lastu-urat, työkalun varren ja työkalunpitimen lastuamisissa, sisäänajoissa, alhaalla pysyvissä siirtymissä, pikaliikesiirtymissä ja viimeisessä nostossa varmuuskorkeudelle. Varmuusetäisyys lisää välimatkaa arvoon **Stock to leave**. Lastuaminen, jolle ei ole turvallista tilaa, hylätään, ja viesti nimeää sen; tarkasta suojattujen kohteiden ympärille jäävä aihio. MCP-työkalu `set_operation_do_not_touch` asettaa saman suojauksen.

Suunniteltu kulmavapautus, johon mikään työstökerta ei yletä, ei ole valmis lastuaminen. Työvaiheen huomautukset yksilöivät rajan kulman: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Jokainen väliin jäänyt kulma nimetään kerran, myös silloin, kun se toistuu usealla syvyystasolla. Materiaali jää kyseiseen kulmaan. Tarkasta rata ja muuta tarpeen mukaan työkalua, rajaa tai kulmavapautuksen valintaa; generoi rata uudelleen ja varmista se ennen postprosessointia.

**Entry positions (pre-drilled)** (Lead in / Lead out -välilehti): kytkimen osoitinvihjeessä sanotaan, että työkalu tekee piston suoraan alas tämän asetuksen aiemman poraustyövaiheen esiporaamaan reikään, kun reikä jättää työkalulle vapaan tilan kyseiselle syvyystasolle asti; muilla syvyystasoilla säilyy kytkimen yläpuolella oleva sisäänajotapa (Entry).

**Muokkauksen aikainen työkalun sovitevaroitus:** kun 2D Pocket -taskun työkalulle ei ole yhtään sijaintia täsmälleen sillä alueella, jonka Generate lastuaa (kun työkalun säde ja **Stock to leave** on vähennetty), CamCraft varoittaa jo muokkaushetkellä eikä odota, että radan luonti hylätään. Sama neuvo näkyy sovelluksessa työvaiheen **Geometry**-välilehdellä ja ylimmän tason `warning`-kenttänä MCP-kutsujen `add_operation`, `edit_operation`, `set_tool` ja `set_operation_area` vastauksissa (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Muokkaus onnistuu silti, ja sen voi edelleen kumota. Varoitusta ei anneta, kun työkalu mahtuu (esimerkiksi **Outside**-rajauksella, joka lastuaa vapaasta tilasta käsin), kun jäännöskoneistus on käytössä tai kun generaattorin aluetta ei voida muodostaa muokkaushetkellä (esimerkiksi kallistettu 3+2-koordinaatisto, kierretty WCS tai luonnoksen ääriviiva), joten karkea arvio ei koskaan aiheuta varoitusta sallitusta taskusta.

**Yleiset hylkäykset:** "pocket is narrower than the tool" (tasku on työkalua kapeampi) (kun kyseessä on aihiosta määräytyvä kaista kappaleen ympärillä, hylkäysviesti nimeää aihion kaistan, työkalun halkaisijan, seinää kohti jätettävän työvaran ja suorakulmaisessa kaistassa sivun vähimmäisleveyden sekä ehdottaa pienempää työkalua, leveämpää aihion reunavaraa tai 2D Contour -ääriviivakoneistusta); "stepover leaves bands the tool cannot reach" (sivuttaissiirto jättää kaistoja, joihin työkalu ei yletä); valinta, joka "projects to a line from above and bounds no area" (projisoituu ylhäältä katsottuna viivaksi eikä rajaa aluetta).

Pocket-taskukoneistus, 2D Adaptive ja 2D Offset voivat käyttää myös kappaleen kahta avointa reunaa kaistan seininä. Aihion ääriviiva sulkee kaistan päät. Molempien seinien on oltava vaakasuorassa samalla korkeudella ja kuljettava vierekkäin risteämättä. **Extend past** pidentää kaistan avoimia päitä seinien suuntaisesti leventämättä kaistaa. Kun pidennys on nolla, työkalun keskipiste pysähtyy säteen verran aihion reunan sisäpuolelle; vähintään säteen suuruinen pidennys ohittaa kyseisen reunan. Sekaisin valitut avoimet ja suljetut kohteet, moniselitteiset kaistat sekä työkalun rajaus On tai Outside hylätään.

U:n muotoisessa ei-läpimenevässä urassa voidaan käyttää sen pohjapintaa tai kaikkia kolmea yläreunan särmää. Kaksi sivuseinää ja suljettu pää määrittävät uran; aihion ääriviiva sulkee sen avoimen suun. **Extend past** avaa suun aihion reunan yli. Puuttuva seinä, erikorkuiset seinät tai moniselitteinen suu hylätään.

**Arc turns at corners and links** pyöristää taskukoneistusperheen kulmat. Sen valinnainen **Arc radius** on oletuksena työkalun säde, jos sitä ei ilmoiteta. Ilmoitetun säteen on oltava vähintään 0.01 mm eikä se saa olla työkalun sädettä suurempi. Radan huomautuksissa ilmoitetaan pyöristyksen vuoksi kulmiin jäävä materiaali. Adaptive-strategian Trochoidal-menetelmä hylkää tämän asetuksen, koska sen silmukat tuottavat kaariliikkeen jo valmiiksi.

**Rest machining** (välilehdellä **Passes**) antaa pienemmän työkalun lastuta sen, mitä aiemmasta rouhinnasta jäi. Ota se käyttöön, valitse **Rest stock from > Previous operations** ja sitten **Apply**. CamCraft lukee tämän asetuksen aiempien työvaiheiden jättämän aihion jokaisella lastuamissyvyydellä; se piilottaa käsin syötetyt edellisen työkalun mitat. **Rest allowance** kasvattaa jäännösaluetta niin, että se limittyy aiemmin lastutun alueen kanssa. Esimerkiksi rouhi tasku 12 mm jyrsimellä ja lisää sen jälkeen 6 mm:n Pocket-työvaihe puhdistamaan jäljelle jääneet kulmat. Luo ohjelma järjestyksessä. Jos aiemmat työvaiheet eivät poistaneet mitään näillä syvyyksillä, koko tasku lastutaan; jos mitään ei ole jäljellä, radan luonti ilmoittaa "no rest material" (ei jäännösmateriaalia).

Jäännöskoneistus tukee strategioita Waterline, Offset rings ja Zigzag; Auto käyttää Waterline-strategiaa. Vanha taskukoneistuksen Pocket Adaptive -strategia hylätään. Puuttuvat tai vanhentuneet aiemmat työstöradat hylätään, ja viesti nimeää ne: "generate the program in order" (generoi ohjelma järjestyksessä) tai "regenerate the program in order" (generoi ohjelma uudelleen järjestyksessä). Myös aiempi käytöstä poistettu (suppressed) työvaihe, jolla on tallennettu lastuaminen, aiheuttaa hylkäyksen; ota se takaisin käyttöön tai valitse **Entered tool**, joka luottaa syöttämiisi mittoihin eikä lue aiempia lastuamisia. Aiempiin työvaiheisiin perustuva jäännöskoneistus hylätään kallistetussa Pocket-taskussa; poista kallistus tai käytä vaihtoehtoa Entered tool. Esiporattua sisäänajoa ja jäännöskoneistusta ei voi yhdistää; poista toinen niistä käytöstä.

**Pohjan läpi menevä reikä ei ole saareke.** Reikä, joka avautuu taskun valitun pohjan läpi, lastutaan yli eikä sitä jätetä saarekkeeksi: läpimenevän reiän päällä oleva tasoupotus koneistetaan taskuna työkalulla, joka mahtuu tasoupotukseen, eikä uraan, jonka pohjassa on reikiä, jää ripoja sen poikki. **Detect pockets / slots** (ja MCP-työkalu `detect_pockets`) laskevat saarekkeiksi vain ne sisärenkaat, joissa materiaalia kohoaa pohjan yläpuolelle, ja luetteloivat muut nimellä `holes`.

**Avoin tasku lastutaan avoimen reunansa yli.** Valitulle pohjalle tehty 2D Pocket -taskukoneistus ylittää jokaisen avoimen reunan, jonka takana ei ole kappaleen materiaalia: työkalun keskipiste menee reunan yli puolen työkalun säteen verran, joten jyrsin ylittää reunan puolentoista säteen verran eikä jätä ohutta kalvoa reunaan eikä materiaalia kulmiin, joissa seinä kohtaa reunan. **Stock to leave** koskee vain seiniä, ei avointa reunaa. Suljettu tasku pysyy ennallaan, samoin alue, jonka olet itse piirtänyt toiminnolla **Boundaries**. Avoin lovi, joka on hieman työkalua leveämpi, lastutaan; työkalua kapeampi lovi hylätään, ja viesti nimeää sen (samoin hylätään valittu avoin pohja, jossa on terävä, alle noin 84 asteen sisäkulma). 3D Pocket soveltaa samaa sääntöä valittuihin pintoihinsa.

<a id="pre-drilled-entry"></a>

### Esiporattu sisäänajo

Kun **Entry positions (pre-drilled)** on käytössä, 2D Pocket -taskukoneistus, 2D Adaptive, 3D Pocket ja Slot-urakoneistus tekevät piston suoraan alas reikään, jonka niitä ennen samassa asetuksessa oleva Drill-työvaihe on tehnyt. Muut työvaihetyypit hylkäävät kytkimen, ja viesti nimeää sen. Reikää käytetään sisäänajoon vain, kun se on todennettu:

- porattu reikä on vähintään työkalun halkaisijan kokoinen lisättynä 0.1 mm kummallakin puolella;
- ohjelman aiempien vaiheiden jättämä aihio on avoin työkalun kiekon alla aina sille syvyystasolle asti, jolle ajetaan sisään;
- poran kärjen kartio otetaan huomioon vain siltä osin kuin se on kiekkoa leveämpi.

Todentamatonta reikää ei koskaan tulkita tyhjäksi tilaksi. Kun yhtään reikää ei ole todennettu (ei aiempaa Drill-työvaihetta, liian kapea pora, reikä, joka päättyy syvyystason yläpuolelle, työkalu, joka ei lastua keskeltä, 3+2-asento), valitsemasi sisäänajotapa (Entry) pysyy voimassa, ja radan huomautuksessa kerrotaan syy.

- **2D Pocket:** käytetään sellaista todennettua reikää, josta lastuaminen voi lähteä liikkeelle ulospäin; jokaisella syvyystasolla tehdään pisto alas sitä pitkin.
- **Slot:** uran kulkureitti jaetaan reikää lähimmässä kohdassa: loppuosa lastutaan eteenpäin, ja sitten alkuosa lastutaan takaperin uuden, reikää pitkin alas tehtävän sisäänajon jälkeen. Pyöreäpohjainen ura (**Floor radius** suurempi kuin 0) ei vielä lue reikiä, ja viesti sanoo tämän ja nimeää uran.
- **2D Adaptive:** Spiral-ratasuunnitelma kasvaa reiästä niin, että työkalun kiekko on sen reikä, ja jokaisella syvyystasolla tehdään pisto alas sitä pitkin ilman kierukkaa ja ilman ramppia. Tämä edellyttää reikää, joka on todennetusti avoin viimeiselle lastuamistasolle asti, keskipistettä, joka on vähintään 0.05 mm jyrsimen keskipisteen alueen sisäpuolella, keskeltä lastuavaa työkalua sekä asetusta **Pass starts at** Auto. Jäännöskoneistus, Trochoidal-menetelmä ja **Do not touch**-kohteet eivät vielä lue reikiä, ja kukin niistä kertoo tämän huomautuksessa.
- **3D Pocket:** tavallisessa syvyysporrastuksessa jokaisella syvyystasolla tehdään taskuun pisto alas sellaista reikää pitkin, joka on avoin kyseisen syvyystason tasoon asti, jonka keskipiste on syvyystason jyrsimen keskipisteen alueen sisällä ja josta yksi kyseisen alueen sisällä kulkeva jänne ulottuu ratasuunnitelmaan ylittämättä suunniteltua työstökertaa. **Pass starts at** -asetuksen arvot Inside ja Outside sekä HSM-ratasuunnitelman hoitamat syvyystasot säilyttävät oman sisäänajonsa.

**Käsin annettu sisäänajopiste (2D Pocket -taskutyöstö).** Reikä, jota mikään Drill ei ole tehnyt, voidaan ilmoittaa käsin MCP-työkalulla `edit_operation` ja parametrilla `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` ja `hole_exists`). Piste hyväksytään vain nimenomaisella valinnalla `hole_exists: true`, joka ilmoittaa, että reikä on todella olemassa, ja vain 2D Pocket -taskutyöstössä, jossa esiporattu sisäänajo on päällä. Ilman tätä valintaa, muussa toimintotyypissä tai käyttökelvottomalla luvulla se hylätään, ja ilmoitus nimeää sen. Ratojen luonnissa piste hylätään, ja ilmoitus kertoo lukuarvot, kun halkaisija on pienempi kuin työkalun halkaisija lisättynä 0.1 mm:llä kummallakin puolella, kun sen keskipiste on taskun lastuaman alueen ulkopuolella, kun `bottom_z` on syvimmän lastuamisen yläpuolella, kun tasku on 3+2-asennossa tai kun sen pistopylväs menee **Do not touch**-kieltoalueelle. Hyväksytty piste liitetään edeltävien Drill-toimintojen reikien joukkoon; radassa on yksi huomautus, joka nimeää pisteen ja kertoo, että se perustuu valintaasi, koska mikään toiminto ei todista sitä. Pisteen muokkaaminen vanhentaa radan.

## 2D Adaptive

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Ylänäkymä silmukoivista taskun työstöradoista, joissa säteittäinen kosketus on pieni.](../../../operation-paths.svg#Adaptive2D)

**Käyttö:** taskun rouhinta siten, että työkaluun kohdistuu vakiosuuruinen sivukuormitus, jolloin se voi ajaa syvemmällä ja nopeammin kuin kiinteä sivuttaissiirto sallii. Valitse se Pocket-taskutyöstön sijaan koville materiaaleille tai syvään rouhintaan; se on Pocket-toiminnon koneisto, jossa ratojen väli määräytyy kuormituksen mukaan.

**Valinnat:** kuten Pocket-taskutyöstössä. DXF-profiililla pätevät 2D Pocket -taskutyöstön valinnat ja hylkäykset.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Työstökerrat | Optimal load (% arvosta D) | noin 14.6 |
| Työstökerrat | Jätettävä materiaali | 0 |
| Korkeudet | Lastuamissyvyys | 5 |
| Lähestyminen / Poistumisliike | Sisäänajo | Helix (kierukka), säde 1 |

Adaptive- ja Offset rings -renkaat määrittävät työstökertojen välin kaavalla **Optimal load** x työkalun halkaisija, eivät sivuttaissiirrolla. MCP- tai komentosarjakutsu, joka antaa parametrin `stepover` 2D Adaptive -toiminnolle tai Adaptive- tai Offset rings -renkaita käyttävälle 2D tai 3D Pocket -taskutyöstölle, hylätään, ja ilmoitus nimeää sen: aseta `optimal_load` (sivuttaissiirto / työkalun halkaisija, enintään 0.5) ja jätä `stepover` pois. Aiemman kutsun tallentamaa sivuttaissiirtoa ei hylätä.

Kierukkasisäänajo pidetään niin loivana, että sitä seuraava ensimmäinen kierros pysyy ratasuunnittelijan kuormitusrajan sisällä. Jyrkempi nousu pidetään tässä rajassa, ja työstörata ilmoittaa sen ("adaptive: helix pitch held at ... mm"). Kun raja vaatii enemmän kierroksia kuin postprosessori voi tulostaa kierukalle, tasku hylätään, ja ilmoitus nimeää sen; käytä ramppi- tai pistosisäänajoa tai syvempää tasoa.

2D ja 3D Adaptive -toimintojen Trochoidal-viimeistelypuhdistuskerrat tarkistetaan kosketusrajaa vasten. Jos puhdistuskerta ylittäisi rajan, se lastuaa itsestään useana peräkkäisenä syvyysaskeleena, ja työstöradassa näkyy nimetty neuvoa-antava varoitus.

Kun **Entry positions (pre-drilled)** on päällä, Spiral-suunnitelma voi alkaa saman asetuksen aiemman Drill-toiminnon todistetusta poratusta reiästä; katso [Esiporattu sisäänajo](#pre-drilled-entry).

**Method** valitsee Spiral- tai Trochoidal-menetelmän. Trochoidal seuraa taskun keskilinjakaistoja, myös saarekkeiden ympäri kulkevia rinnakkaisia haaroja, ja puhdistaa sitten nurkat. Kun **Method = Trochoidal**, näkyviin tulevat nämä lisäsäätimet:

| Välilehti | Asetus | Oletus |
|---|---|---|
| Työstökerrat | Suurin työkalun kosketus | 90 astetta; eteenpäin suuntautuva askel tiivistyy, jotta tämä raja pitää |
| Työstökerrat | Silmukan leveys | Koko käytettävissä oleva tila; halutessa voit rajata kaistaa, jonka silmukoiden keskipisteet pyyhkäisevät |
| Työstökerrat | Paluu | Auto: 0.3 mm mikronosto, jos varmuuskorkeus sallii, muuten Retract (vetäytyminen) |
| Työstökerrat | Mikronoston korkeus | 0.3 mm, kun Microlift on valittu |
| Syötöt | Paluusyöttö | Lastuamissyöttö; halutessa voit antaa toisen syöttöarvon |

Suurimman työkalun kosketuksen on oltava yli 0 ja enintään 180 astetta. Annetun silmukan leveyden on oltava positiivinen; käytettävissä oleva kanava rajoittaa sen todellista leveyttä. Mikronosto, joka nousisi varmuuskorkeuden yläpuolelle, hylätään. Valitse Retract (vetäytyminen), kun paluun täytyy nousta korkeammalle. Nämä säätimet eivät koske Spiral-menetelmää.

**Pass starts at** (Passes-välilehti) määrittää, mistä kukin taso alkaa. Se on sama valinta kuin 2D Offset -siirtotyöstössä:

- **Auto** on suunnitelma, jonka mukaan 2D Adaptive on aina suorittanut lastuamisen.
- **Outside** alkaa alueen ulkoreunasta ja etenee sisäänpäin. Kun alue ulottuu aihion reunan yli niin, että materiaalista vapaassa tilassa on tilaa sisäänajolle, adaptiivinen suunnitelma lastuaa kaistan vapaasta tilasta sisäänpäin ja päättyy kappaleen seinään. Kun näin ei ole (esimerkiksi Outside-rajaus, joka päättyy kohtaan, jossa työkalu koskettaa aihiota, tai suljettu tasku), Offset rings -siirtorenkaat lastuavat alueen sen ulkoreunasta sisäänpäin, ja toiminnon huomautukset kertovat tämän.
- **Inside** alkaa saarekkeettoman taskun keskeltä ja laajenee ulospäin sen seinään asti (adaptiivinen suunnitelma). Alue, jossa on saarekkeita tai kappale, lastutaan Offset rings -siirtorenkailla saarekkeen tai kappaleen seinästä ulospäin, ja huomautukset kertovat tämän.

Trochoidal-menetelmällä ei ole rengasjärjestystä: se hylkää valinnat Inside ja Outside.

**Do not touch** (Geometry-välilehti, **Boundaries**): kuten 2D Offset -siirtotyöstössä, molemmilla menetelmillä. 2D Adaptive suunnittelee yhden alueen kaikille tasoille, joten sen kieltoalue kattaa jokaisen tason pohjasta varmuuskorkeuteen asti. Sellaisen suojatun kohteen vieressä, joka on lastuamisen yläpintaa matalampi, se jättää enemmän materiaalia kuin 2D Offset, joka väistää kohdetta taso kerrallaan.

**Yleiset hylkäykset:** kuten Pocket-taskutyöstössä. Kun **Method = Trochoidal**, myös **Pass starts at** -valinta, joka on muu kuin Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Ylänäkymä samankeskisistä siirtoradoista taskun sisällä.](../../../operation-paths.svg#Offset2D)

**Käyttö:** taskun rouhinta samankeskisinä renkaina taskun reunaviivasta sisäänpäin kiinteällä sivuttaissiirrolla. Valitse se Adaptive-toiminnon sijaan, kun halutaan tasavälinen siirtokuvio eikä vakiokuormitusta.

**Valinnat:** kuten Pocket-taskutyöstössä. **Asetukset:** sivuttaissiirto 3, lastuamissyvyys 5, Stock to leave 0, sisäänajo Helix (kierukka), säde 1.

DXF-profiililla 2D Offset -siirtotyöstö käyttää samoja valintoja kuin 2D Pocket -taskutyöstö.

**Tunnettu ongelma versiossa 0.26.0:** 2D Offset -siirtotyöstön valinnat **Inside** ja **Outside** voivat tuottaa rampattuja suoria lastuamisia ja nostoja tarkoitettujen tasorenkaiden sijaan. Tarkasta nämä radat ennen postprosessointia; käytä **Auto**-valintaa, jos tämä vaikuttaa työhön. Tämä julkaisuhuomautus on voimassa, kunnes korjaukset sisältävä koontiversio julkaistaan.

**Pass starts at** (Passes-välilehti) määrittää, mistä kukin taso alkaa:

- **Auto** lastuaa suljetun taskun renkaat alueen keskeltä ulospäin. Tässä järjestyksessä 2D Offset -siirtotyöstö on aina suorittanut lastuamisen. Kappaleen ympärillä **Auto** valitsee joko Inside tai Outside (katso alla).
- **Outside** alkaa alueen ulkoreunasta ja etenee sisäänpäin. Jokainen rengas on yhden sivuttaissiirron verran edellistä sisempänä. Kappaleen seinä tulee viimeisenä. Outside-rajauksessa ulkoreuna on aihion reuna: jokainen taso alkaa aihion ulkopuolelta ja päättyy kappaleen seinään. Käytä sitä estämään täysleveät urat aihiossa.
- **Inside** alkaa kappaleen tai saarekkeen seinästä ja etenee ulospäin. Jokainen rengas seuraa seiniä, ja ulkoreuna tulee viimeisenä.
- Kun kahden lohkon siirtorenkaat yhtyvät, renkaat eivät enää aiheuta yhtymäkohdassa täysleveää lastuamista.
- Jotkin lastuamiset käyttävät silti työkalun koko leveyttä. Työstörata näyttää silloin **Pass start** -varoituksen, joka nimeää tapauksen:
  - **Outside** suljetussa taskussa: ensimmäinen rengas kulkee taskun seinää pitkin.
  - **Inside** Outside-rajauksessa: ensimmäinen rengas kulkee kappaleen seinää pitkin.
  - **Inside** saarekkeen ympärillä: ensimmäinen rengas kulkee saarekkeen seinää pitkin.
  - Kohta, joka on kapeampi kuin työkalu lisättynä yhdellä sivuttaissiirrolla, tai aihio, johon aloitusreuna ei yllä.
- Reiän sisällä oleva materiaali (onton tapin reikä, rengasmaisen kappaleen sisällä oleva aihio) aloitetaan omasta reunastaan. **Inside**-valinnalla sillä ei ole reikää, josta aloittaa, joten se lastutaan keskeltä ulospäin, kuten **Auto** sen lastuaa, ja huomautus kertoo tämän.
- Jos aloituspuolelta lähtevät renkaat jättäisivät materiaalia pystyyn, tälle alueelle tehdään lastuaminen sen sijaan **Auto**-järjestyksessä, ja **Pass start** -varoitus kertoo, kuinka suuren alueen renkaat olisivat jättäneet.

Kun alue kiertää kappaleen (Outside-rajaus), Auto, Inside ja Outside lastuavat samat renkaat. Renkaat ovat kappaleen muodon siirtoja, jotka on rajattu alueelle, jonne työkalun keskipiste yltää. Kun kappaleen kahdelta puolelta tulevat renkaat yhtyvät, pienemmällä askeleella tehtävät täyterenkaat lastuavat niiden välisen kaistan. Valinta muuttaa vain aloituspuolta ja renkaiden järjestystä:

- **Inside** lastuaa ensin kappaleen seinän ja etenee ulospäin.
- **Outside** lastuaa samat renkaat päinvastaisessa järjestyksessä. Ulkoreuna on ensimmäinen ja kappaleen seinä viimeinen. Yksikään rengas ei pysähdy kappaleen seinälle.
- **Auto** valitsee Outside-vaihtoehdon, kun aihio tunnetaan ja alueen ulkoreuna on joka puolelta materiaalista vapaassa tilassa. Kaikissa muissa tapauksissa se valitsee Inside-vaihtoehdon.

Jokainen työkalun koko leveydellä tehtävä lastuaminen nimetään radalla. Lue nämä huomautukset ennen kuin ajat postprosessorin.

**Start** ja **Exit** (Entry and exit -ryhmä) määrittävät, missä kullekin tasolle ajetaan sisään ja missä siltä poistutaan (ulosajo). Napsauta **Type X Y** ja kirjoita mallin X ja Y tai napsauta **Pick start** tai **Pick exit** ja napsauta sitten näkymäikkunaa.

- Kunkin tason ensimmäinen rengas alkaa aloituspistettä lähimmästä pisteestään. Sisäänpisto, kierukka tai ramppi laskeutuu siihen. Arc-sisäänajo laskeutuu aihion ulkopuolella materiaalista vapaassa tilassa, ja sen kaari liittyy renkaaseen aloituskohdassa. **Pass starts at** valitsee, mikä rengas on ensimmäinen.
- Kunkin tason viimeinen rengas jatkuu ulosajopistettä lähimpään pisteeseensä, ja työkalu nousee siinä.
- Piste voi olla enintään 1.5 työkalun halkaisijan päässä renkaastaan. Kauempana oleva piste tai sisäänajo, joka ei mahdu siihen kohtaan, hylätään, ja ilmoitus nimeää sen. Pistettä ei siirretä.
- Kallistettu (3+2) 2D Offset ei ota näitä pisteitä vastaan.

**Approach distance** (**Lead in / Lead out**-välilehti, ryhmä **Approach**) on voimassa, kun **Pass starts at** on **Inside** tai **Outside**. Se on etäisyys aihion reunan ulkopuolella, jossa työkalu laskeutuu lastuamissyvyyteen ilmassa, ennen kuin se siirtyy ensimmäiseen lastuavaan liikkeeseen. Oletusarvo on 2 mm, ja nolla on sallittu. Rivi on piilotettu, kun valintana on Auto. Toiminnoissa 2D Pocket ja 2D Adaptive on sama rivi. Muokkaus on yksi kumoamisvaihe, ja projektitiedosto säilyttää arvon. Agentit asettavat sen nimellä `links.approach.approach_distance` käyttämällä komentoa `edit_operation` tai `add_operation`. Negatiivinen arvo hylätään, ja ilmoitus nimeää sen: "the approach distance outside the stock must be zero or a positive length in mm".

**Tasossa tehtävät rengassiirtymät ja nimetyt nostot:** kappaleen ympäri kulkevissa Waterline- ja siirtorengas-työstökerroissa (toiminnoissa 2D Offset, 2D Pocket ja 2D Adaptive -toiminnon rengasvaratavassa), kun **Pass starts at** on **Inside**, **Outside** tai **Auto**, renkaat pysyvät syvyydessä ja siirtymät tehdään lastuamistasossa. Valinnoilla **Inside** ja **Outside**, kun aihion reuna on lähellä kaarevaa kappaleen seinää, CamCraft lukee kappaleen seinän yhdeksi seinäksi (käyttäen 10 um:n rajatoleranssia, joka kattaa kaarten suoristuserot molemmilla puolilla) eikä erota siitä pieniä seinän pätkiä; näin vältetään nostot kappaleen yli pieniin pätkiin ja sisäänpisto materiaaliin niissä. CamCraft todistaa joko suoran syöttöjänteen ilman tai jo lastutun materiaalin läpi tai alueen reunaa pitkin kulkevan siirtymän, joka pysyy asetuksen **Max stay-down distance** rajoissa eikä lastua työkalun koko leveydellä. Työkalu nostetaan vain, kun yhtään tasossa tehtävää siirtymää ei voida todistaa, asetuksen **Lead in / Lead out > Linking > Between passes** mukaisesti: se nostetaan varmuuskorkeudelle, kun **Between passes** on **Clearance plane**, tai vetäytymistasoon, kun **Between passes** on **Retract plane** tai **Keep down**. Nostot ryhmitellään syyn ja tason mukaan. Kukin ryhmä lisää yhden huomautuksen, joka nimeää tason (`the tool lifted to the clearance height` tai `the tool lifted to the retract plane`), nostojen määrän, ensimmäisen noston sijainnin ja syyn (poistuminen vapaalta alueelta, osuminen kappaleen kiinnitysvälineeseen, jolla on Do not touch -suojaus, suunnitellun lastuavan radan ylittäminen, lastuamattoman aihion lastuaminen työkalun koko leveydellä, suurimman alhaalla pysymisen etäisyyden ylittyminen tai varmennetun alueen puuttuminen). Suljetut taskut, Zigzag-rivit ja Adaptive-spiraalit säilyttävät aiemmat siirtymänsä.

**Kaarisisäänajo ilmassa:** kappaleen ympäri kulkevissa rengas-työstökerroissa, kun **Pass starts at** on **Inside** tai **Outside** (tai **Auto**, kun se on ratkaistu), valinta **Entry > Type = Arc** antaa **Arc**-sisäänajon, joka tekee piston ilmassa aihion rajauslaatikon ulkopuolella, etäisyydellä, joka on työkalun säde plus **Approach distance**, ajaa syöttöliikkeellä alas lastuamissyvyyteen ja siirtyy lastuamistasossa ensimmäiselle renkaalle tangentiaalisella G17-kaarella. **Arc radius** on oletuksena työkalun halkaisija (`Auto`) ja **Arc sweep** on oletuksena 90 astetta (`Auto`, enintään 90 astetta); jos nimellissäde ei mahdu, CamCraft kokeilee enintään neljää peräkkäistä puolitusta ja lisää huomautuksen, kun se käyttää pienempää sädettä. Nimellissäde ja nämä neljä pienempää sädettä antavat enintään viisi yritystä. Kun yksikään ilmassa tehtävä sisäänajo ei mahdu valinnalla **Outside** ja **Arc**, radan luonti hylätään nimetyllä ilmoituksella (`entry refused: no air room for an Outside entry...`) eikä siirrytä kierukkaan tai ramppiin; kun materiaalin päälle tehdyn noston jälkeen ajetaan uudelleen sisään, se kokeilee ensin ilmasta tulevaa aloitusliikettä ja sitten sisäänpistoa siinä syvyydessä jo lastutulle pohjalle, ja hylkää nimetyllä ilmoituksella, jos kumpikaan ei mahdu. Ilmatila määräytyy työkalun suunnasta nähdyn aihion koko ääriviivan mukaan, joten myös mallista tehdyn aihion ohut laippa lasketaan mukaan: 2D Offset ja renkaisiinsa varatapana siirtyvä 2D Adaptive eivät koskaan mene alas sen läpi. Kun yksikään ilmasta tuleva aloitusliike ei yllä kappaleeseen laipan ohi, syvyystaso hylätään nimetyllä ilmoituksella ("no air room for an Outside entry"). Runkoa leveämpi yksipuolinen laippa hylätään valinnalla **Outside**, ja myös **Auto**-asetuksella oleva 2D Offset hylkää tällaisen laipan lähellä siirtymättä varatapana Inside-valintaan. Valinnalla **Inside** ja **Arc**, kun yksikään ilmassa tehtävä sisäänajo ei mahdu, CamCraft käyttää nimettyä Helix- tai Ramp-korviketta (neuvoa-antava varoitus `entry_stand_in`) tai hylkää nimetyllä ilmoituksella, jos kumpikaan ei mahdu.

**Korvaavan sisäänpiston varoitus:** toiminnossa 2D Pocket ja muissa tasomaisissa, syvyystasoittain etenevissä toiminnoissa, kun valittu sisäänajo (kierukka, ramppi tai kaari) ei mahdu jollakin syvyystasolla, sen korvaa aksiaalinen sisäänpisto pistosyötöllä. Työvaihe saa tällöin yhden neuvoa-antavan varoituksen (`stand_in_dive` MCP:n kautta), joka laskee syvyystasot ja nimeää ensimmäisen liikkeen; työstöradan huomautukset nimeävät, missä kukin sisäänpisto tehdään. Aiemmin vain huomautukset kertoivat tästä. Postprosessorin ajoa ei estetä, koska lastuaminen on silti varmennettu. Käytä pienempää kierukan sädettä, rampin kulmaa tai kaaren sädettä tai leveämpää aluetta, jotta valittu sisäänajo mahtuu, ja työkalua, joka pystyy pistolastuamiseen, jos pidät korvaavan liikkeen.

**Automaattinen vaihto Arc-sisäänajoon toiminnossa 2D Offset:** kun **Pass starts at** vaihdetaan arvosta **Auto** arvoon **Inside** tai **Outside** ja **Entry > Type** on edelleen oletusarvossa **Helix**, **Entry** vaihtuu automaattisesti arvoon **Arc**, kun valitset **Apply** tai **Generate** (yksi Undo-vaihe palauttaa sekä arvon **Auto** että arvon **Helix**). Sama vaihto tehdään MCP:n komennoissa `add_operation` ja `edit_operation`, kun `"entry"` jätetään pois. CamCraft säilyttää valitsemasi sisäänajon, kun `"entry"` asetetaan nimenomaisesti samassa MCP-kutsussa, kun käytetään lastuamisreseptiä, kun **Plunge** tai **Ramp** oli jo valittu, kun vaihdat takaisin arvoon **Auto** tai kun valitset **Helix**-arvon uudelleen siirryttyäsi arvoon **Inside** tai **Outside**.

**Nimenomaisesti valittu Helix-, Ramp- tai Plunge-sisäänajo:** kaikki neljä sisäänajotyyppiä (**Plunge**, **Ramp**, **Helix** ja **Arc**) pysyvät valittavissa kohdassa **Lead in / Lead out > Entry > Type**. Kun **Pass starts at** on **Inside** tai **Outside** ja pidät valinnan **Helix**, **Ramp** tai **Plunge**, CamCraft ajaa valitun sisäänajon sellaisena kuin se on valittu (umpikujassa ei siirrytä automaattisesti varatapana ramppiin), näyttää Arc-suosituksen suoraan kohdan **Type** alapuolella toiminnon **2D Offset** sivulla **Lead in / Lead out** ja antaa radan luonnin yhteydessä yhden neuvoa-antavan varoituksen, joka ei estä mitään (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Postprosessorin ajoa ei estetä tämän neuvoa-antavan varoituksen vuoksi, kun lastuaminen on varmennettu.

**Do not touch** (Geometry-välilehti, **Boundaries**): poimi pinnat tai särmäketjut, jotka suojataan jokaiselta lastuavalta liikkeeltä, sisäänpistolta, rampilta, kierukalta, alhaalla pysyvältä siirtymältä ja pikaliikesiirtymältä koko työkalukokoonpanon osalta (lastu-urat, työkalun varsi ja työkalunpidin). **Clearance** asettaa ylimääräisen 3D-etäisyyden asetuksen **Stock to leave** lisäksi. Suojatut pinnat ja särmät pysyvät korostettuina näkymässä, kun työvaihe on valittuna.

**Yhteensopivuuden rikkova tiedostomuutos:** suojauksia sisältävät työvaiheet vaativat projektimuodon version 73. Vanhempi koontiversio, joka tukee vain versiota 72 tai aiempaa, hylkää uudemman tiedoston. Se ei voi avata sitä ja ohittaa suojausta. Vanhemmat projektit latautuvat ilman suojattuja poimintoja. Säilytä vanhempi kopio, jos sinun on palattava vanhempaan koontiversioon.

**Yleiset hylkäykset:** kuten taskutyöstössä; sellaisen kohteen poimiminen, joka on jo työvaiheen työstövalinnassa tai Include boundary -rajassa; tai se, että suojatun kohteen ympärille ei jää turvallista lastuamistilaa.

## Slot

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Ylänäkymä suorista työstökerroista uran päätepisteiden välillä.](../../../operation-paths.svg#Slot)

**Käyttökohde:** annetun levyinen suora ura kahden pisteen välillä. Ura syötetään käsin tai sen lähtöarvot otetaan sopivasta poimitusta uran geometriasta; **Detect pockets / slots** voi luoda sellaisen tunnistetun uran keskiviivaa pitkin.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometria | Uran leveys | 4 |
| Geometria | Pidennys A:n yli / Pidennys B:n yli | 0 / 0 |
| Geometria | Pohjan säde | 0 (tasainen pohja) |
| Työstökerrat | Sivuttaissiirto / jätettävä työvara | 3 / 0 |
| Työstökerrat | Työstökerran aloituskohta | Auto (kiinteä) |
| Korkeudet | Lastuamissyvyys | 5 |
| Lähestyminen / Poistumisliike | Sisäänajo | Sisäänpisto, kierukan säde 1 |

Urajyrsintä lastuaa yhden yhtenäisen työstökerran jokaisella syvyydellä. Se seuraa keskiviivaa, kun lastuamisleveys on sama kuin työkalun halkaisija. Leveämpi lastuaminen yhdistää rivit ja päättyy seiniä pitkin ajettavaan kierrokseen.

**Kaareva keskiviiva DXF-profiilista.** Poimi yksi avoin ketju, joka koostuu viivoista ja tangentiaalisista kaarista. Uran päät otetaan ketjun päistä, ja syötetty leveys pysyy voimassa. Ura ja trokoidinen ura seuraavat ketjua, ja työstöalue on kanava, jonka leveys pyyhkäisee ketjua pitkin. Seuraavat hylätään, ja ilmoitus nimeää ne: terävä kulma ketjussa ("the picked centerline has a sharp corner"), kaari, joka on jyrkempi kuin puolet uran leveydestä ("the picked centerline bends at a radius of ..."), ja työkalua kapeampi ura. Kaarevalla keskiviivalla päiden pidennykset, pyöreä pohja, aloitus- tai ulosajopoiminnat, esiporattu sisäänajo ja kaarikäännökset rivien päissä eivät ole vielä käytettävissä. Mutkassa trokoidinen ura voi hylätä silmukat, jotka täyttävät koko kanavan ("the centre line turns too tightly for loops this wide"): aseta silmukan leveys hieman kanavaa pienemmäksi.

Ota **Passes**-välilehdellä käyttöön **Arc turns at row ends**, niin kulmat, joissa uran rivit yhtyvät, pyöristetään. **Arc radius = tool radius** on automaattinen asetus. Poista sen valinta, jos haluat syöttää arvon **Arc radius**. Yksirivisessä urassa ei ole pyöristettävää käännöstä. Leveämmissä urissa lue radan huomautuksista, mitä materiaalia pyöristyksestä jää.

Työvaiheissa Face, 2D Contour ja Slot kaarikäännökset ovat oletuksena pois käytöstä. Nimenomaisesti annetun säteen on oltava vähintään 0.01 mm ja enintään työkalun säde.

A- ja B-kentät ovat Geometry-välilehdellä omassa **Manual**-osiossaan; uran leveys (Slot width) ja pidennysrivit pysyvät sen ulkopuolella. Kun Geometry-välilehti on auki työvaiheessa, mitään ei ole valittuna ja Properties on näkyvissä, näkymäikkuna merkitsee A:n ja B:n risteillä ja piirtää niiden välisen viivan. Merkit seuraavat jokaista muokkausta ennen kuin valitset Apply. Ne ovat vain näyttöä varten; vahvistettu muokkaus on se parametrimuutos, jonka voi kumota.

**Leveyden ja työvaran tarkistus muokkauksen yhteydessä:** kun muutat arvoa **Slot width**, **Stock to leave** tai **Floor radius**, työkalun mahtuminen tarkistetaan, kun vahvistat muokkauksen (sovelluksessa painikkeella **Apply** ja MCP:n kautta komennolla `edit_operation`), ja asiakirja jää muuttumattomaksi, jos työkalu ei mahdu. Käytettävissä oleva tila on `width - 2 * stock_to_leave`; täysleveä lastuaminen keskilinjaa pitkin, jossa työkalun halkaisija on yhtä suuri kuin tämä tila, on sallittu, ja mikä tahansa leveämpi työkalu hylätään viestillä, jossa se mainitaan nimeltä (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, tai `no tool fits - make the stock to leave smaller`, kun `width - 2 * stock_to_leave <= 0`). Muiden kenttien, kuten syöttöarvojen tai korkeuksien, muokkaaminen olemassa olevassa kapeassa urassa onnistuu edelleen, joten vanhempia työvaiheita voi yhä muokata.

**Yleiset hylkäysviestit:** "slot is narrower than the tool" (ura on työkalua kapeampi); "slot width must be positive" (uran leveyden on oltava positiivinen); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (työkalu on liian leveä uraan: valitse pienempi työkalu).

**Floor radius** tekee pyöreäpohjaisen uran (sädeuran), joka lastutaan pallopäisellä varsijyrsimellä. Nolla tarkoittaa tasaista pohjaa. Bottom Z on pyöreän pohjan alin kohta: pallon kärki saavuttaa sen keskilinjalla, ja pallon keskipiste on yhden pallon säteen verran sen yläpuolella. Kun pohjan säde on yhtä suuri kuin pallon säde, kullakin syvyydellä tehdään yksi työstökerta keskilinjaa pitkin. Suuremmalla pohjan säteellä syntyy rivejä, joiden väli on enintään **Stepover**. Yksi rivi on aina keskilinjalla, ja kummankin puolen rivit ovat toistensa peilikuvia. Kukin rivi lastutaan siihen syvyyteen, jossa pallo koskettaa pohjaa, ja työkalu nousee rivien välillä varmuuskorkeudelle. Pienempi sivuttaissiirto jättää pohjaan matalammat harjanteet. **Stock to leave** jää seiniin ja pyöreään pohjaan pohjan normaalin suunnassa mitattuna.

Molemmissa päissä jokainen rivi kulkee täydessä syvyydessään pyöreään päätyseinään asti. Pyöreä poikkileikkaus jatkuu siis päätyseinään asti: pohjan pää ei ole pyörähdysmuoto (pallomainen). Käytä 3D-työvaihetta, jos kappale tarvitsee pallomaisen pään.

Seuraavat hylätään viestillä, jossa kohde mainitaan nimeltä: pallopäinen varsijyrsin tasaisella pohjalla (pohjan nurkat jäävät lastuamatta), tasapäinen tai nurkkasäteinen varsijyrsin pyöreällä pohjalla, pohjan säde, joka on pienempi kuin pallon säde, pohjan säde, joka on pienempi kuin puolet uran leveydestä, sekä ura, joka on liian matala pyöreälle pohjalleen.

Kun **Entry positions (pre-drilled)** on päällä, Slot-urajyrsintä tekee sisäänpiston reikään, jonka samassa asetuksessa sitä ennen oleva Drill-työvaihe osoittaa avoimeksi; muussa tapauksessa pyytämäsi sisäänajotapa jää voimaan, ja huomautus kertoo syyn. Katso [Esiporattu sisäänajo](#pre-drilled-entry).

**Extend past A** ja **Extend past B** jatkavat työstökertaa kummankin pään ohi uran pituussuunnassa. Arvojen on oltava äärellisiä eivätkä ne saa olla negatiivisia. Myös pidennykset käyvät läpi kappaleen tarkistukset. Säilytettävään materiaaliin ulottuva pidennys estää postprosessoinnin.

## Trochoidal slot

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Ylhäältä kuvattu näkymä limittäisistä silmukoista, jotka etenevät uraa pitkin.](../../../operation-paths.svg#TrochoidalSlot)

**Käyttö:** työkalua leveämpi ura, joka tyhjennetään pienillä silmukkamaisilla työstökerroilla, jotka pitävät työkalun kosketuksen pienenä. Valitse se Slot-urajyrsinnän sijaan kovassa materiaalissa tai kun täysleveä uran lastuaminen ylikuormittaisi työkalua.

**Geometria:** syötetään kuten Slot-urassa.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Uran leveys | 16 |
| Geometria | Silmukan leveys | Koko tila (leveys, josta on vähennetty työkalu) |
| Korkeudet | Lastuamissyvyys | 5 |
| Työstökerrat | Eteenpäinaskel | 1 |
| Työstökerrat | Suurin työkalun kosketus | 90 deg |
| Työstökerrat | Paluu | Microlift, korkeus 0.3 (tai Retract-vetäytyminen) |
| Työstökerrat | Tasoitussäde | 1 |
| Työstökerrat | Työstökerran aloituskohta | Auto (kiinteä) |
| Syötöt | Paluusyöttö | 2 x lastuamissyöttö |

Kullakin syvyydellä työkalu avaa sisäänajoreiän ja lastuaa limittäisiä silmukoita uraa pitkin. Microlift-paluu kulkee juuri lastutun kaaren takaisin hieman korkeammalla Z-tasolla. Lastuaminen etenee tässä järjestyksessä, joten jokainen silmukka alkaa alueelta, jonka edellinen lastuaminen on jo tyhjentänyt materiaalista.

**Pisin eteenpäinaskel.** Kahden silmukan väliin jää seinään pieni harjanne, ja väli sisäänajoreiästä ensimmäiseen silmukkaan on vielä leveämpi: leveässä kanavassa se on suurempi kuin yksi työkalun säde. Työvaihe hylkää eteenpäinaskeleen, jonka harjanteet ovat korkeampia kuin 6.7 % työkalun halkaisijasta (0.67 mm 10 mm työkalulla), ja nimeää pisimmän sopivan askeleen. Yhden työkalun säteen mittainen askel sopii kapeaan kanavaan; leveä kanava vaatii lyhyemmän askeleen, ja hyvin leveään kanavaan mikään eteenpäinaskel ei sovi: hylkäysilmoitus nimeää suuremman työkalun tai Pocket- tai Adaptive-työvaiheen. Työkalun kosketuksen 90 asteen oletusraja lyhentää pidemmän askeleen. Huomautus nimeää harjanteen, kun silitysääriviiva kannattaa.

**Yleiset hylkäysviestit:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanava on liian kapea, jotta työkalu voisi tehdä siinä silmukoita: lastua se tavallisena Slot-urana); "a loop width of ... leaves the channel" (silmukan leveys menee kanavan ulkopuolelle); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (eteenpäinaskel jättää kaistoja, joihin työkalu ei yllä; ilmoitus kertoo suurimman sallitun askeleen, tai hyvin leveässä kanavassa tarvitaan suurempi työkalu tai Pocket- tai Adaptive-työvaihe); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (mikronosto veisi paluun syötöllä varmuustason yläpuolelle: käytä Retract-vetäytymispaluuta, jos haluat nousta korkeammalle).

<a id="slot-undercut"></a>

## Slot Undercut

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Leikkausnäkymä, jossa jyrsin laskeutuu seinän ulkopuolella, ajaa syötöllä sivusuunnassa katon alle ja takaisin ulos.](../../../operation-paths.svg#SlotUndercut)

**Käyttö:** se kappaleen uran osa, joka on alempana leveämpi kuin suultaan: T-ura, kiilaura, lohenpyrstö, pyöreä vastahellitysura. Jyrsimen pää on sen kaulaa leveämpi, joten se ei voi laskeutua uraan ylhäältä. Se laskeutuu seinän ulkopuolella, ajaa syötöllä sivusuunnassa uraan syvyydessä, lastuaa siellä jokaisen työstökerran, ajaa syötöllä samaa reittiä takaisin ulos ja nousee vasta sitten.

**Työkalu:** T-ura-, kiilaura-, lohenpyrstö- tai lollipop-jyrsin. Työkalukirjastossa halkaisija on pään halkaisija, kierukkauran pituus on pään korkeus, ja varren halkaisija ja pituus ovat kaulan mitat. Lohenpyrstöjyrsimen kärkikulma on sen pohjapinnan ja kylkipinnan välinen kulma (60 asteen lohenpyrstöllä 60). Lollipop-jyrsimen kierukkauran pituus ulottuu kohtaan, jossa kaula lähtee pallosta.

**Geometria:** syötetään käsin. A ja B ovat uran keskilinjan päät. Bulge 0 tarkoittaa suoraa uraa; mikä tahansa muu arvo tekee keskilinjasta kaaren A:sta B:hen (arvo on kaaren kulman neljäsosan tangentti, positiivinen vastapäivään).

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Kaarevuus (Bulge) | 0 (suora) |
| Geometria | Vastahellityksen leveys | 20 |
| Geometria | Sisäänajomatka | 15 |
| Geometria | Kaulauran leveys | 0 (ei mitään kaulan yläpuolella) |
| Korkeudet | Bottom Z | vastahellityksen pohja (jyrsimen kärki) |
| Työstökerrat | Sivuttaissiirto | 3 |

Vastahellityksen leveys mitataan jyrsimen leveimmästä kohdasta: T-ura- tai kiilaurajyrsimen kehältä, lohenpyrstöjyrsimen kärjen nurkasta tai lollipop-jyrsimen pallon ekvaattorilta. Ensimmäinen työstökerta kulkee keskilinjalla. Jokainen sen jälkeinen työstökertojen pari leventää vastahellitystä sivuttaissiirron verran.

**Suurin sivuttaissiirto.** Slot Undercut hylkää sivuttaissiirron, joka jättää kahden työstökerran väliin kaistaleen. T-ura- tai kiilaurajyrsin puhdistaa pohjassaan olevan tasaisen osansa: pään halkaisija vähennettynä kahdella kulman pyöristyssäteellä, joten 10 mm jyrsin, jonka kulman pyöristyssäde on 1 mm, sallii enintään 8 mm. Lohenpyrstöjyrsin puhdistaa päänsä kapean pään: 20 mm, 60 asteen lohenpyrstöjyrsin, jonka pään korkeus on 5 mm, sallii enintään 14.226 mm. Lollipop-jyrsin sallii enintään pallonsa halkaisijan; pallo jättää pohjaan harjanteita, ja huomautus nimeää ne, kun ne ovat korkeita. Ura, joka on liian kapea, jotta kaistaletta voisi jäädä, sallii minkä tahansa sivuttaissiirron.

Sisäänajomatka on etäisyys A:sta uran linjaa pitkin taaksepäin siihen pisteeseen, jossa jyrsin laskeutuu ja nousee. Sijoita tämä piste aihion ulkopuolelle tai taskuun, jonka aiempi työvaihe on lastunnut.

Lastua ensin ura kaulaa varten Slot-työvaiheella ja anna sen leveys kaulauran leveydeksi. Ylhäältä avoin lohenpyrstö tai kiilaura ei tarvitse kaulauraa.

**Tarkistukset, jotka estävät postprosessorin ajon:** Z-liike, kun jyrsimen pään sisällä tai yläpuolella on materiaalia ("moves the undercut cutter in Z with material in or over its head", vastahellitysjyrsin liikkuu Z-suunnassa, kun sen pään sisällä tai yläpuolella on materiaalia); kaula tai työkalunpidin pään yläpuolella olevassa materiaalissa ("shank/ holder ... collides with the uncut stock", jyrsimen varsi tai työkalunpidin törmää lastuamattomaan aihioon), mikä seuraa puuttuvasta tai liian kapeasta kaulaurasta; pää tai kaula kappaleen sisällä.

**Yleiset hylkäysviestit:** "entry slot ... mm is too narrow for the ... mm cutter neck" (sisäänajoura on liian kapea jyrsimen kaulalle); "undercut width ... mm is narrower than the ... mm cutter head" (vastahellityksen leveys on jyrsimen päätä kapeampi); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (sivuttaissiirto jättää kaistoja, joihin työkalu ei yllä; ilmoitus kertoo suurimman sallitun arvon); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (uran vastahellitys lastutaan T-ura-, kiilaura-, lohenpyrstö- tai lollipop-jyrsimellä).

**Simulointi:** aihionäkymä poistaa materiaalia pään ja kaulan todellisen muodon mukaan, joten vastahellitys näkyy kattonsa alla. Ennen postprosessorin ajoa suoritettava ohjelman tarkistus lukee aihion ylhäältä ja jättää vastahellityksen kohdalla aihion ennalleen; vastahellityksen arvioivat sen sijaan yllä olevat tarkistukset.

## Trace

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Ylhäältä kuvattu näkymä keskilinjaradasta, joka seuraa valittua ketjua.](../../../operation-paths.svg#Trace)

**Käyttö:** työkalun keskipisteen ajaminen täsmälleen valittuja reunoja pitkin tietyllä syvyydellä: urat, piirtoviivat, lastuaminen ketjua pitkin. Työkalun siirtoa ei käytetä, joten mitä tahansa jyrsintä tai kartiotyökalua voi käyttää.

**Valinnat:** reunaketjut, avoimet tai suljetut. **Asetukset:** Top Z, Bottom Z ja lastuamissyvyys (Stepdown) 5 välilehdellä Heights, syöttöarvot välilehdellä Feeds. Passes-välilehteä ei ole. **Yleinen hylkäysviesti:** "empty trace region", kun mitään käyttökelpoista ei ole valittu.

Kun haluat merkitä aihion ilman 3D-kappaletta, sijoita aihiolle luonnos ja valitse profiili, yksittäiset ketjut tai taso (layer). Trace ja Engrave seuraavat avoimia ja suljettuja ketjuja ja säilyttävät ympyränkaaret. Työkalu nousee erillisten vetojen välillä. Todennus tarkistaa merkinnän aihiota vasten ja voi estää postprosessoinnin, jos lastuaminen ei ole turvallista.

Rajojen kohdassa **Geometry > Boundary > Boundaries** oleva **Do not touch** suojaa mallin pintoja tai reunaketjuja. Valitse **Pick protected**, lopeta poimiminen ja paina **Apply**. Trace jakaa lastuamisliikkeet suojattujen kohteiden ympäriltä ja tarkistaa sisäänajot, nostot ja pikaliikesiirtymät koko työkalukokoonpanoa vasten. **Clearance** lisää varmuusetäisyyttä; kokonaan estetty lastuaminen hylätään viestillä, jossa kohde mainitaan nimeltä. Hylkäysviesti nimeää jokaisen suojatun kohteen, johon työkalu osuu, ei vain ensimmäistä, joten voit korjata ne kaikki kerralla. Älä lisää samaa kohdetta sekä työstettäviin että suojattuihin valintoihin.

Trace käyttää kohtia **Start point** ja **Exit point**, jotka kirjoitetaan mallin X- ja Y-koordinaatteina (samat rivit kuin 2D-muototyöstössä) tai asetetaan MCP:n kautta komennolla `edit_operation`. Aloituspistettä lähin silmukka ajetaan ensimmäisenä alkaen siitä, missä piste kohtaa sen; ulosajopistettä lähin silmukka ajetaan viimeisenä, ja se päättyy siihen, missä ulosajopiste kohtaa sen. Valittu piste siirtää vain suljettujen silmukoiden aloituskohtia ja muuttaa silmukoiden järjestystä, joten lastuaminen on sama kuin ilman valintoja. Valinta hylätään, ja viestissä mainitaan sen nimi, kun se on ulottumattomissa (yli 1.5 työkalun halkaisijan päässä silmukasta), kun se on yhtä kaukana kahdesta kohdasta, kun yhteen suljettuun silmukkaan ei mahdu sekä aloitus että ulosajo, sekä kallistetussa Trace-työvaiheessa tai luonnoksesta poimitussa Trace-työvaiheessa.

## Engrave

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Ylänäkymä kaiverrusradasta, joka seuraa merkinnän keskiviivaa.](../../../operation-paths.svg#Engrave)

**Käyttö:** sama keskiviivaa pitkin kulkeva ajo kuin Trace, mutta nimetty tekstin ja merkintöjen kaivertamiseen V-terällä. Valitse Engrave, kun työ on merkintää, ja Trace, kun kyseessä on toiminnallinen ura; rata on sama.

**Valinnat ja asetukset:** kuten Trace-työvaiheessa.

**Do not touch** kohdassa **Geometry > Boundary > Boundaries** koskee myös Engrave-työvaihetta. Poimi suojattavat mallin pinnat tai reunaketjut ja aseta **Clearance** kuten Trace-työvaiheessa. Rata jättää niiden ympärille aukot ja pitää lastu-urat, työkalun varren ja pitimen irti niistä, myös sisäänajoissa, nostoissa ja pikaliikkeinä tehtävissä siirtymissä. Lastuaminen, jolle ei ole turvallista tilaa, hylätään. Vahvista poiminnat valitsemalla **Apply**.

Engrave käyttää Trace-työvaiheen kohtia **Start point** ja **Exit point**, ja siinä on sama 1.5 työkalun halkaisijan ulottuma ja samat hylkäykset: aloituspistettä lähin silmukka lastutaan ensimmäisenä alkaen siitä, missä piste kohtaa sen, ja ulosajopistettä lähin silmukka viimeisenä. Valinta yhdessä **Do not touch** -kohteiden kanssa, luonnoksen viivoista tehdyssä Engrave-työvaiheessa tai kallistetussa (3+2) Engrave-työvaiheessa hylätään, ja viestissä mainitaan sen nimi; sitä ei jätetä huomiotta. Ilman valintaa rata pysyy ennallaan.

<a id="typed-text"></a>

### Kirjoitettu teksti

Kun haluat kaivertaa kappaleen numeron tai merkinnän, kirjoita se Engrave-sivulla. Valitse **Source**-luettelosta **New text…**. Source-rivin alle avautuu lomake, jossa ovat teksti, suuraakkosten korkeus, kirjainväli, aihion X ja Y sekä kulma. **Pick on stock** täyttää X- ja Y-arvot aihion yläpinnalta valitun pisteen mukaan. **Engrave this text** sijoittaa tekstin profiiliksi aihion yläpinnalle ja asettaa sen tämän työvaiheen Source-kohteeksi yhtenä kumottavana vaiheena.

Lomake hylkää samat syötteet kuin Stock-sivu ja nimeää niistä jokaisen: tyhjä teksti, merkki, jolla ei ole merkkikuviota (myös pienet kirjaimet), rajojen ulkopuolella oleva korkeus tai väli tai puuttuva aihio. Hylätty teksti jää lomakkeelle korjattavaksi.

Kun Source-kohteena on kirjoitettu teksti, **Update text** muuttaa kyseistä profiilia yhtenä kumottavana vaiheena. Uusi paikka on profiilin siirto; uusi teksti, korkeus tai väli luo profiilin uudelleen samalla nimellä. Profiili on tavallinen aihion profiili: se näkyy kohdassa **Stock → Profiles**, ja myös toinen työvaihe voi käyttää sitä. Päivitys muuttaa sitä jokaisessa sitä käyttävässä työvaiheessa, ja ne on generoitava uudelleen. **Close text** sulkee lomakkeen; **Edit text** avaa sen uudelleen. Lomake tuntee tässä istunnossa tehdyn tekstin arvot; kun projekti on avattu uudelleen, tee uusi teksti valitsemalla **New text…**.

## V-Carve

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Ylänäkymä V-terän kärjestä, joka seuraa poimitun ääriviivan keskiviivaa.](../../../operation-paths.svg#VCarve)

**Käyttö:** kirjainten, logojen ja muiden suljettujen muotojen kaivertaminen V-terän kartiolla. Kärki seuraa kunkin poimitun ääriviivan keskiviivaa ja menee niin syvälle kuin muodon leveys kyseisessä kohdassa edellyttää, joten kartio koskettaa molempia seiniä yhtä aikaa. Valitse se Engrave-työvaiheen sijaan, kun muodolla on leveyttä eikä se ole pelkkä viiva.

Keskiviiva on **mediaaliakseli**: niiden ympyröiden keskipisteet, jotka mahtuvat ääriviivan sisään ja koskettavat sen seiniä. Niiden paikallinen säde ja V-terän kärkikulma määräävät kärjen syvyyden Top Z -tason alapuolella. Esimerkiksi 90 asteen V-terä tarvitsee suorassa 2 mm leveässä viivassa noin 1 mm:n syvyyden (rata jättää seinään pienen työvaran); kapeammassa viivassa rata nousee kohti pintaa. **Bottom Z** kohdassa **Heights** rajoittaa tätä syvyyttä. Jos Bottom Z on vain 0.5 mm Top Z -tason alapuolella, tähän viivaan jää puhdistamaton pohja, ellei **Flat clearing** kohdassa **Passes** ole käytössä. Poimi suljetut ääriviivat ja V-terä; alla olevat työkalua ja puuttuvaa korkeutta koskevat hylkäykset nimeävät, mikä on korjattava.

**Työkalu:** viistejyrsin (V-terä). Sen kärkikulma määrää kartion, ja sen lastu-uran on katettava lastuamisen suurin syvyys.

**Valinnat:** suljetut ääriviivat. V-terän lastuaminen tapahtuu niiden sisäpuolella.

Kun lähteenä on koko malli, V-terä lastuaa sen ääriviivan sisäpuolella, joka mallilla on korkeudella Top Z. Käytä tähän mallia, jossa on vain kirjaimet ja jossa kirjaimen jokainen reikä (kuten O-kirjaimessa) on auki mallin pohjaan asti. Kappale, johon kirjaimet on kaiverrettu tai jossa on ääriviivan vieressä alempana oleva tasainen pinta, hylätään: kaiverrus lastuaisi sen valmista yläpintaa. Valitse sen sijaan kaiverruksen reunat.

Kun lähteenä on aihio, V-terä lastuaa aihion ääriviivan sisäpuolella. Myös aihio, jonka sisällä on tällainen kappale, hylätään, kun kaiverrus menee niin syvälle, että se ulottuu kappaleeseen. Sama koskee kappaletta, jossa on Bottom-tason yläpuolella kalteva tai pyöreä pinta. Ilmoitus nimeää kappaleen. Jos haluat kaivertaa vain kappaleen yläpuolista aihiota, aseta Bottom kappaleen yläpuolelle.

Aihioon tehty poiminta, esimerkiksi sen yläpintaan, noudattaa samaa sääntöä, kun poimittu alue peittää tällaisen kappaleen yläpinnan, myös silloin kun poimittu kappale on aihion vieressä. Kaiverruksen reunat ja koholla olevia kirjaimia ympäröivä taustapinta kaiverretaan. Aseta Bottom kaiverruksen pohjaan tai taustapintaan: syvempi Bottom hylätään. V-terän on myös seurattava kaiverruksen seiniä. Kun seinä on loivempi kuin V-terän päästöpinta tai kun poimitussa syvennyksessä on jyrkkä pinta, V-Carve hylätään ja ilmoitus kertoo lastuamisen syvyyden. Leveämpikulmainen V-terä pystyy seuraamaan loivempaa seinää. Kun kaksi seinää kohtaa kappaleen nurkassa, joka osoittaa kaiverrukseen päin, niiden on oltava päästöpintaa jyrkempiä. Aseta Top poimitun ääriviivan vieressä olevan kappaleen korkeudelle: kun kappale on siellä korkeammalla kuin Top, V-terän päästöpinta lastuaa sitä ja V-Carve hylätään.

Mallin tai aihiossa olevan kappaleen hilaverkosta on näyttävä, kumpi puoli siitä on ulkopuoli. Kappale, jonka pintakolmiot on suunnattu molempiin suuntiin tai jossa on avoin kuori, hylätään, koska siinä oleva kaiverrus voi jäädä huomaamatta. Hilaverkon rako, joka on leveämpi kuin 0.005 mm, tekee kuoresta avoimen. Myös malli, jossa on Bottom-tason yläpuolella suljettu ontto tila, hylätään. Korjaa hilaverkko, vie malli uudelleen tai poimi kaiverruksen reunat. Sama koskee aihioon tehtyä poimintaa, joka peittää tällaisen kappaleen yläpinnan.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Top Z | mallin yläpinta (aloitussyvyys) |
| Korkeudet | Bottom Z | 2 Top Z -tason alapuolella (kärjen enimmäissyvyys) |
| Korkeudet | Lastuamissyvyys | 5 |
| Työstökerrat | Flat clearing | pois |
| Työstökerrat | Pohjan sivuttaissiirto | 0.25 (näkyy vain, kun Flat clearing on käytössä) |

Kun muoto on leveämpi kuin kartio enimmäissyvyydellä, kärki pysähtyy Bottom Z -tasolle. Flat clearing työstää silloin kyseisen pohjan tasaiseksi pohjan sivuttaissiirrolla; kun se ei ole käytössä, leveisiin kohtiin jää materiaalia, johon kartio ei ulotu.

**Suurin pohjan sivuttaissiirto.** Pohjan tyhjennys hylkää pohjan sivuttaissiirron, joka voi jättää täyden syvyyden korkuisen rivan. Raja on puolet leveydestä, jonka kartio lastuaa suurimmalla syvyydellä: 90 asteen V-terä 2 mm syvyydessä sallii enintään 1.990 mm. Terävä kärki jättää pieniä harjanteita jokaisen sivuttaissiirron kohdalle; huomautus nimeää ne, kun ne ovat korkeita.

**Yleiset hylkäykset:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve lastuaa V-terän kartiolla: se tarvitsee viistejyrsimen (V-terän)); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (kartion lastu-ura on lyhyempi kuin kaiverruksen suurin syvyys); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (pohjan sivuttaissiirto jättää kaistoja, joihin työkalu ei yllä); "V-Carve needs Top of Part Z: set the height" (aseta korkeus Top of Part Z); "this model has a flat floor ... mm under Top beside that outline" (mallissa on ääriviivan vieressä tasainen pohja Top-tason alapuolella); "this model closes a hole of that outline under Top" (malli sulkee ääriviivan reiän Top-tason alapuolella); "the model has a body with facets that are wound both ways" (mallissa on kappale, jonka pintakolmiot on suunnattu molempiin suuntiin), "with an open shell" (avoin kuori), "with an edge that more than two facets share" (reuna, joka on yhteinen useammalle kuin kahdelle pintakolmiolle), "with no volume" (ei tilavuutta) tai "that is wound inside-out" (suunnattu nurin päin) (samoin suljettu ontto tila tason Bottom of Part Z yläpuolella: aseta Bottom sen yläpuolelle); "the picked recess has a steep finished face that the V-bit cannot follow" (poimitussa syvennyksessä on jyrkkä valmis pinta, jota V-terä ei pysty seuraamaan); "this part stands over Top of Part Z beside the picked area" (kappale ulottuu poimitun alueen vieressä tason Top of Part Z yläpuolelle).

<a id="2d-chamfer"></a>

## 2D Chamfer

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Leikkausnäkymä viistetyökalun kartiosta, joka on viistepintaa vasten.](../../../operation-paths.svg#Chamfer2D)

**Käyttö:** yläreunan taittaminen viistejyrsimellä yhdellä työstökerralla: työkalun kartio on viistepintaa vasten. Valitse se jäysteenpoiston (Deburr) sijaan, kun 2D-reunoille tarvitaan määrätyn levyinen viiste.

**Valinnat:** reunat tai pinnat, joiden yläreunaan viiste tehdään. Tarvitaan kartiotyökalu (viistetyökalu), jonka kartio vastaa kulmaa.

Pystysuora 2D Chamfer suljetuissa silmukoissa, kun kärjen siirto on nolla, käyttää kohtia **Start point** ja **Exit point** sekä työvaiheen sivulla että MCP:n kautta. Jokaisen silmukan lastuaminen tehdään silti täytenä kierroksena sen omaan suuntaan, ja sisäänajo ja ulosajo tehdään valitussa saumakohdassa. Kun kaksi valintaa osuu eri silmukoihin, aloitussilmukka lastutaan ensimmäisenä ja ulosajosilmukka viimeisenä. Kaksi erillistä saumakohtaa samassa silmukassa, avoimet tai sekamuotoiset osuudet, luonnossyöte, kallistettu työkalu ja kärjen siirto hylätään, ja viestissä mainitaan nimi.

Pystysuorassa asetuksessa, jossa on aihio, sijoitettu DXF-profiili tai valitut suljetut luonnosketjut voivat ohjata työvaihetta ilman kappaleen mallia. **Auto** päättelee sisäkkäisyyden kunkin profiilin sisällä: ulommat silmukat ovat tapin reunoja ja aukot reiän reunoja. **Inside** ja **Outside** käyttävät määritettyä materiaalin puolta. Jokaisen valitun ketjun on oltava suljettu, ja sille on jäätävä ei-tyhjä alue 0.000001 mm:n hilassa. Avoin tai hilassa kokoon luhistunut ketju aiheuttaa koko valinnan hylkäämisen, ja viestissä mainitaan ketjun nimi, sen sijaan että ketju katoaisi huomaamatta toisen ketjun viereltä.

Luonnos ei anna lupaa säilytettävän kappaleen lastuamiseen. Nykyiset kartion, ulottuman, kärjen siirron, varmuusetäisyyden ja postprosessorin tarkistukset ovat voimassa. Ympyränkaaria sisältävät luonnosketjut käyttävät toleranssin rajaamaa XY-kaarisovitusta, ja postprosessori voi tuottaa niistä G2/G3-liikkeitä; suorat sivut pysyvät lineaarisina. Ennen minkään radan generointia jokainen valittu pari tarkistetaan kaikilla kärjen siirroilla ja materiaalin puolilla. Yhtenevät ketjut, keskenään ristiriitaiset näytteistetyt reunaviivat ja sisäkkäiset ketjut, joilla on yhteinen reuna, hylätään, ja viestissä mainitaan molempien nimet. Toisen puolen valitseminen ei ohita tarkistusta.

Tarkistus käyttää näytteistettyjä, hilaan pyöristettyjä ääriviivoja eikä alkuperäisten käyrien tarkkoja suhteita. Yhtenäinen reunaviiva, joka on jossakin kohdassa aidosti toisen alueen ulkopuolella ja muualla parin sallittua poikkeamaa syvemmällä sen sisällä, hylätään, vaikka Boolen operaation jälkisiivous hävittäisi sen ohuen rajautuneen alueen. Myös nykyiset ääriviivojen risteämän syvyyden ja sisäänpäin tunkeutumisen tarkistukset ovat voimassa. Virheellinen tai ylivuotava tarkistettu hilalaskenta johtaa hylkäykseen, jossa mainitaan nimi.

Parin sallittuun poikkeamaan lasketaan yhteen molempien ketjujen todelliset jännevirheet, sijoituslaskennan varmuuslisät ja 0.000016 mm hilan vaikutuksia varten. Pyydetty jännevirhe on 0.0001–0.0005 mm, mutta 1,024 (tuhatkaksikymmentäneljä) askeleen yläraja voi tehdä suuren kaaren todellisesta virheestä suuremman. Toleranssilla 0.01 kahden samankokoisen R4-ympyrän sallittu poikkeama on noin 0.001012884 mm; kahden samankokoisen R200-ympyrän noin 0.001898476 mm. Jotkin sallittua poikkeamaa pienemmät risteämiset hyväksytään edelleen; kaikkia limittymisiä ei löydetä.

Koskettamista ja aitoa sisäkkäisyyttä ei hyväksytä kaikissa tapauksissa. Erityisesti:

- R4-ympyröillä, jotka ovat päällekkäin 0.0001 mm, voi olla erilliset näytteet, ja ne voivat läpäistä postprosessorin.
- Toisen muodon sisään piirretty muoto, joka koskettaa sitä tai jonka ja sen välissä on hyvin pieni rako, voidaan hylätä, kun minkä tahansa tuetun käyrätyypin näytteistäminen suoriksi janoiksi saa ääriviivat risteämään ennen hilaan pyöristämistä. Toleranssilla 0.01 mm R4 kohdassa `(0,0)` ja R2 kohdassa `(1.19994,1.59992)` on piirretty 0.0001 mm:n raolla, mutta niiden näytteistetyt ääriviivat risteävät ja ne hylätään. Suurinta rakoa ei luvata, eikä taata, että jokainen suurempi rako toimii; suurilla käyrillä, joissa 1,024 (tuhatkaksikymmentäneljä) askeleen yläraja saavutetaan, näytteistysvirheet voivat olla suurempia.
- Hyvin pienet todelliset suorien reunojen kosketukset voivat pyöristyä hilassa yhteneviksi reunaviivoiksi, jolloin ne hylätään.
- Suorasivuinen muoto voi **sellaisena kuin se on piirretty** koskettaa toista sisäpuolelta tai olla siitä ruudukkoväliä pienemmän positiivisen raon päässä ja silti pyöristyä osittain ulkopuolelle. Jos sama yhtenäinen ääriviiva ulottuu sisäpuolelle sallittua rajaa syvemmälle, se hylätään. Piirretty pieni rako voi kadota; tarkkaa suurinta katoavaa rakoa ei ilmoiteta, eikä jokaiselle kosketukselle tai sisäkkäiselle muodolle anneta takuuta. Tämä koskee ruudukkoon pyöristämistä, erillään käyrän näytteistyksestä. Tämä pyöristysrajoitus ei aiheuta uusia hylkäyksiä pelkästään ulkopuolisille kosketuksille eikä näytteistetylle muodolle, joka pysyy pyöristyksen jälkeen sisäpuolella.

Ruudukon verrokkitapaukset, joissa on suora seinä, sisäpuolella pysyvä vino reuna, erilliset muodot tai sisäkkäiset muodot, voidaan luoda ja ajaa postprosessorin läpi. Myös kaaren ja vinon seinän verrokkitapaukset menevät postprosessorin läpi sekä oletusliitostoleranssilla että liitostoleranssilla 0.00001 mm. Verrokkitapaus, jossa ympyrä koskettaa toista sisäpuolelta akselin suunnassa, saadaan luotua, mutta olemassa oleva havainto "cross in XY at shared depth" (risteää XY-tasossa yhteisellä syvyydellä) estää sen ajon postprosessorin läpi. Ruudukkopisteiden ulkopuolella oleva sisäpuolinen vino reuna ja ympyrän sisäpuolinen kosketus näytteistämättömässä suunnassa hylätään. Nämä ovat yksittäisiä verrokkitapauksia, eivät lupaus jokaisesta piirroksesta, johon sama yleiskuvaus sopii. Tarkista hylkäysilmoituksessa nimetty kohde ja luotu liike; pelkkä luonti ei takaa, että postprosessorin läpi ajaminen sallitaan.

Kun kärjen siirto ei ole nolla, myös siirretty kulkurata, joka limittyy viereisen valitun kulkuradan kanssa, hylätään, ja ilmoitus nimeää ketjun; näytteistyksen sallittu raja ei lievennä olemassa olevaa varmuusetäisyystarkistusta. Myös olemassa olevalla siirtokaistan testillä on ruudukosta johtuva rajansa: ruudukkoväliä pienempi kaistojen limittyminen tai rako voi kadota pyöristyksessä. Kun seinät ovat kohdissa X=0 ja X=2 ja kartion pienin säde on 1.0000002 mm, ihanteellinen 0.0000004 mm:n kaistojen limittyminen on tätä ruudukkoväliä pienempi. Uusi valinnan tarkistus ei muuta tätä olemassa olevaa rajaa. Pidä **Boundary**-asetukset oletusarvoissaan: viisteen kartio on poimitulla seinällä, joten sen kulkurataa ei voi siirtää eikä leikata. Tämä olemassa oleva hylkäys koskee yhtä lailla mallista ja luonnoksesta tulevia lähteitä; valitse sen sijaan muut ketjut.

MCP:n kautta anna profiili `add_operation`-komennon lähteeksi tai valitse sen ketju- tai tasotunnukset komennoilla `list_features` ja `set_operation_geometry`. Puoli ja suunta ovat edelleen työvaiheen parametreja. Generoi ja todenna ennen postprosessorin läpi ajamista. Tallennus ja uudelleenavaus säilyttävät valitut ketjut ja radan. Uusi, vain luonnoksen viisteen leimaan kuuluva tekijä merkitsee aiempien PR-koontiversioiden tallentamat radat vanhentuneiksi, joten vanhaa limittyvää rataa ei voi ajaa postprosessorin läpi pelkästään siksi, että sen lähtötiedot eivät ole muuttuneet. Generoi se uudelleen uusien valintatarkistusten mukaisesti. Luonnoksen viiste ottaa myös kerran sormenjäljen kunkin käytetyn piirroksen tarkasta primitiivigeometriasta. Piirroksen korvaaminen samannimisellä ei enää voi jättää vanhaa rataa ajan tasalle vain siksi, että sen ketjutunnukset eivät ole muuttuneet. Saman piirroksen minkä tahansa muun osan muokkaaminen voi myös vanhentaa työvaiheen; generoi se uudelleen. Valintaan käytettävät ketjutunnukset pysyvät samoina. Mallin viisteen, jäysteenpoiston (Deburr) ja muiden työvaiheiden leimat eivät muutu.

Jos haluat viistää vain osan kappaleen solidimallin reunasilmukasta, poimi yksi tai useampi avoin ketju. Toisiinsa liittyvistä poiminnoista tulee yksi ajo. Erillisistä ketjuista tulee erilliset ajot. Terä tulee kuhunkin ajoon ja poistuu siitä vapaalta puolelta, jossa ei ole materiaalia. Kukin ajo vaatii mallin seinän viisteen syvyydellä. Kun **Top of Part Z** on poimitun reunan yläpuolella eikä reunan alta viisteen syvyydeltä löydy seinää, ajo lukee sen sijaan seinän heti poimitun reunan alapuolelta, ja kartio työskentelee reunan omalta korkeudelta. Ajo, jolla ei ole seinää kummassakaan kohdassa, hylätään: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (valitulla avoimella viisteen reunalla ei ole mallin seinää ohjelmoidulla viisteen syvyydellä). Jätä aluetta muokkaavat **Boundary**-asetukset pois päältä avoimissa ketjuissa.

Geometry-välilehden **Do not touch** suojaa mallin pintoja tai reunaketjuja 2D Chamfer -työvaiheelta. Valitse **Pick protected**, poimi kohteet ja paina **Apply**. **Clearance** lisää etäisyyttä. Muut Boundary-asetukset eivät edelleenkään ole käytössä. Kartion kulkurata on poimittu reuna, joten sitä ei siirretä eikä katkaista kohteen ympäriltä. Jokainen lastuaminen, pisto ja siirtymä tarkistetaan koko työkalua vasten: kartio, sen yläpuoliset lastu-urat, työkalun varsi ja työkalunpidin. Kartio tulkitaan kartioksi, ei sitä ympäröiväksi lieriöksi. Pystyasennon asetuksessa pikaliikesiirtymät nousevat suojatun kohteen yli. Kulkurata, joka silti tulee varmuusetäisyyttä lähemmäs, hylätään, ja ilmoitus nimeää kohteen (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), eikä mitään ajeta postprosessorin läpi. Poimi avoimia ketjuja, jos haluat viistää vain ne reunat, jotka pysyvät riittävän etäällä. Itse viistettävään reunaan kuuluvaa pintaa ei voi suojata: kartio lastuaa sitä, ja hylkäysilmoitus nimeää sen.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Viisteen leveys | 0.8 |
| Geometria | Viisteen kulma | 45° |
| Geometria | Puoli | Auto |
| Geometria | Toleranssi | 0.01 |

Pohjaa ei aseteta: se määräytyy leveyden ja kulman perusteella. Passes-välilehteä ei ole.

**Yleiset hylkäykset:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (viiste ajaa pintansa kartiolla – se vaatii viistejyrsimen); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees"; "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (kartion lastu-uran pituus on ... mm, mikä ei riitä ... mm:n syvyyteen, jolla tämä pinta on).

Kun lähteenä on malli, 2D Chamfer kirjoittaa suljetulla työstökerralla kaaret ympyräinterpolaationa (G2/G3) siellä, missä kaaren sovitus rataan pysyy toleranssin rajoissa.

## Circular

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Ylänäkymä samankeskisistä työstökerroista, jotka tyhjentävät pyöreän taskun.](../../../operation-paths.svg#Circular)

**Käyttö:** pyöreä tasku, jonka keskipiste ja säde on annettu ja jonka lastuaminen tehdään renkaina, pohja joko tasainen tai kupumainen (**Vault - dome floor**). Valitse se Pocket-työvaiheen sijaan, kun ympyrä on mitta eikä mallin pinta.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Keskipiste X / Keskipiste Y | 0 / 0 |
| Geometria | Säde | 25 |
| Geometria | Vault - kupupohja | pois |
| Työstökerrat | Sivuttaissiirto / jätettävä työvara | 3 / 0 |
| Korkeudet | Lastuamissyvyys | 5 |
| Lähestyminen / Poistumisliike | Sisäänajo | Sisäänpisto, kierukan säde 1 |

Tasapohjainen Circular lastuaa yhden tason kaikki renkaat yhdellä ajolla syvyydessä, niin että kullakin tasolla on yksi sisäänajo **Pass starts at** -järjestyksen ensimmäiselle renkaalle. Siirtymä renkaalta seuraavalle on säteittäinen syöttö lastuamistasossa, ja rengassääntö osoittaa sen vapaaksi, joten työkalu ei nouse eikä aja uudelleen sisään jokaisella renkaalla. Siirtymä, jota ei voida osoittaa vapaaksi, tehdään sen sijaan nostolla, ja radan huomautus nimeää syyn. Renkaiden säteet ja kunkin renkaan kaaret eivät muutu.

Tasapohjaiselle Circular-työvaiheelle voi antaa aloituspisteen ja ulosajopisteen (Geometry-välilehdellä tai napsauttamalla näkymässä). Kumpikin piste tulkitaan ympyrän keskeltä lähteväksi puolisuoraksi; vain sen X ja Y merkitsevät. **Pass starts at** -järjestyksen ensimmäinen rengas alkaa aloituspuolisuoralta, ja kukin seuraava rengas alkaa vastakkaiselta puolisuoralta. Viimeisellä tasolla viimeinen rengas lastuaa täyden kierroksen ja jatkaa sitten lastuamissuuntaan ulosajopuolisuoralle. Piste, joka on keskellä tai ympyrän ulkopuolella, sekä piste holvipohjaisessa tai kallistetussa Circular-työvaiheessa hylätään, ja ilmoitus nimeää sen. Kun pistettä ei ole asetettu, rata ei muutu.

Kun poistumisliike on **Perpendicular**, kunkin tason viimeinen rengas irtoaa seinästä lastuamissyötöllä suoraan kohti ympyrän keskikohtaa, ennen kuin työkalu nousee. Jos rengas on liian pieni poistumisliikkeelle, siinä ei ole tilaa poistua sivusuunnassa: silloin työkalu nousee syötöllä suoraan ylös omasta lastuamisjäljestään, ja rata ilmoittaa tästä. Kun poistumisliikettä ei ole asetettu, rata ei muutu.

Nostolla tehty siirtymä laskeutuu takaisin valitsemallasi tavalla, rampilla (Ramp) tai kierukalla (Helix). Jos se ei ole mahdollista, työkalu tekee sen sijaan piston. Jos pisto osuu pystysuuntaiseen kohtaan, jota mikään aiempi lastuaminen ei ole tyhjentänyt, rata antaa varoituksen `EntryStandIn` (jokainen tällainen pisto lasketaan), ja huomautuksessa lukee "plunged into material at the plunge feed" (pisto materiaaliin pistosyötöllä). Varoitus on vain ohjeellinen: se ei estä ajoa postprosessorin läpi. Työkalu, joka ei lastua keskeltä, ei koskaan tee tällaista pistoa; sen nostolla tehdyt siirtymät laskeutuvat takaisin kierukalla. Jos keskipiste poikkeaa mikrometriruudukosta mikrometrin murto-osan verran, sen renkaat yhdistetään tasossa kuten muissakin.

**Vault**-pohja säilyttää rengas renkaalta etenevän järjestyksen: kullakin renkaalla on omat syvyysportaansa, ja Circular nousee pystysuoraan **Heights**-välilehdellä asetetulle **Clearance**-varmuustasolle, siirtyy siellä ja ajaa sisään seuraavalle renkaalle. Esimerkiksi kun Top Z on 0 ja Clearance Z 10 mm, holvipohjan renkaiden välinen siirtymä tehdään korkeudella Z 10, vaikka renkaat lastuaisivat Z 0:n alapuolella. Tilanne "clearance plane below the first cut level" (varmuustaso ensimmäisen lastuamistason alapuolella) hylätään; nosta Clearance-arvoa ennen radan luontia.

**Yleiset hylkäykset:** "circle radius must be positive" (ympyrän säteen on oltava positiivinen); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (sivuttaissiirron on pysyttävä terän säteen sisällä – viimeinen rengas voisi jättää keskelle lastuamatonta materiaalia).

## Thread

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Näkymä työkalun kierukkamaisesta liikkeestä sisäkierteen ympäri.](../../../operation-paths.svg#Thread)

**Käyttö:** sisäkierteen jyrsintä kierukkaliikkeellä kierrejyrsimellä. Valitse se kierretappityökierron sijaan, kun kierre on suuri, materiaali on kovaa tai koneessa ei ole jäykkään kierteitykseen sopivaa karaa. Nousu saadaan työkalusta.

**Poiminnat:** reiät, jotka etsitään toiminnolla **Detect holes**. Työkalu: kierrejyrsin (kierretappityyppinen työkalu, jolle on määritetty nousu).

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Bottom Z | kunkin reiän oma pohja (ohitus valinnainen) |
| Työstökerrat | Säteittäinen syöttö työstökertaa kohti | 0.1 |
| Syötöt | Myötäjyrsiminen | päällä (oikeakätinen kierre) |

**Tasoupotuksen alapuolinen kierre** lastutaan tasoupotuksen pohjasta alaspäin, sen alla olevaan kapeampaan reikään. Kolme tapausta hylätään, ja ilmoitus nimeää reiän X Y -sijainnin: reikä, joka ei jatku katkeamattomana alas kierteen pohjaan asti ("thread milling cuts only a bore it can see" (kierteen jyrsintä lastuaa vain reikää, jonka se näkee)); kierre, joka ulottuu portaaseen, kun kapean reiän syvyys kierteen pohjan yläpuolella on alle yhden nousun; sekä porras, joka ulottuu kierteen suurimman halkaisijan sisäpuolelle, jolloin jyrsimen hampaat lastuaisivat sitä.

**Läpimenevä reikä** kierteitetään sen ulostuloon asti. Jyrsin ajaa ulostulon ohi asetuksen **Break-through** (Heights-välilehti) verran. Oletus on yksi nousu (kierteen jako eli vierekkäisten harjojen väli) tai, kun kierteessä on yli 4 alkua, neljännes kierteen etenemästä yhdellä kierroksella, koska lähestymiskaari nousee neljänneksen tästä etenemästä ennen kierteen alkua. Jos ilmoitat läpimenon, joka on lyhyempi kuin tämä lähestymiskaaren nousema matka, työvaiheessa on huomautus, joka kertoo, kuinka suuri osa reiästä jää sen ulostulossa ilman kierrettä. Jyrsin tarvitsee saman verran vapaata tilaa kappaleen alapuolelle.

**Yleiset hylkäykset:** "thread milling needs at least one hole" (kierteen jyrsintä vaatii vähintään yhden reiän); "a thread mill needs a positive pitch to time its helix against" (kierrejyrsin tarvitsee positiivisen nousun, jonka mukaan sen kierukka ajoitetaan); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (säteittäisen sisäänsyötön työstökertaa kohti on oltava nollan ja tätä nousua vastaavan ... mm kierresyvyyden välillä); "the thread at (...) reaches into the step ..." (kohdassa (...) oleva kierre ulottuu portaaseen ...); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (kohdassa (...) olevan kierteen yläpuolinen porras on kierteen ... mm ulkohalkaisijan sisäpuolella ...).

## Drill

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Sivukuva aksiaalisesta porausiskusta ja vetäytymisestä.](../../../operation-paths.svg#Drill)

**Käyttö:** poraus, keskiöporaus, kierteitys ja työkiertoavartaminen kiinteillä työkierroilla. **Detect holes** täyttää reikäluettelon mallista; uusi Drill on aluksi tyhjä, eikä se suostu generoimaan ennen kuin sillä on reikiä.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | R-taso (syöttö alkaa tästä) (MCP:ssä `top_z`) | mallin yläpinta + 2 mm |
| Korkeudet | Bottom Z | kunkin reiän oma pohja; aseta oma arvo valinnalla **Override the hole floors** |
| Työstökerrat | Työkierto | Auto: työkalu ratkaisee (kierretappi kierteittää, avarrin väljentää reiän, pora valitsee materiaalissa olevan syvyyden ja halkaisijansa suhteen mukaan); tai Spot (keskiöporaus), Drill (poraus), Peck (pistoporaus), Tap (rigid) (jäykkä kierteitys), Bore (väljennys), Back bore (takaväljennys), Tap (floating holder) (kierteitys, kelluva pidin), Ream (kalvinta), Fine bore (hienoväljennys), Deep peck (full retract) (syvä pistoporaus, täysi vetäytyminen), Tap (rigid, chip break) (jäykkä kierteitys, lastunkatko) |
| Työstökerrat | Yhden piston syvyys | Auto (työkierron mukaan) |
| Työstökerrat | Odotusaika pohjalla | 0 s |

Työkalut: pora, kierretappi tai avarrin.

MCP:ssä (`add_operation`, `edit_operation` ja `list_operation_types`) `top_z` on poraustyökiertojen R-taso: korkeus, jossa pikaliike päättyy ja syöttöliike alkaa, ei reiän suu. Uudessa Porauksessa `top_z` on oletuksena 2 mm mallin yläpinnan yläpuolella, jotta työkalu lähestyy irti pinnasta ja kierretappi saa alkuvaran. Jos asetat R-tason reiän yläpintaan, CamCraft generoi työvaiheen ja ajaa sen postprosessorin läpi silti ja lisää huomautuksen (`R plane on hole top:`), joka varoittaa, ettei lähestymisväliä tai kierretapin alkuvaraa ole.

Auto mittaa kunkin reiän syvyyden sen suulta, ei R-tasolta. R-tason ja reiän välistä ilmaa ei lasketa mukaan. Pora käyttää Drill-työkiertoa (`G81`) enintään yhden halkaisijan syvyyteen materiaalissa, lastunkatkaisevaa Peck-työkiertoa (`G73`) enintään neljän halkaisijan syvyyteen ja sitä syvemmälle täyden vetäytymisen pistoporausta (`G83`). Valitse **Deep peck (full retract)**, jos haluat koodin `G83` mille tahansa reiälle, esimerkiksi tahmaavassa materiaalissa, jossa lastut pakkautuvat.

Valitse **Tap (rigid, chip break)** (MCP:ssä `chip_break_tap`) kierretapille, jonka täytyy katkaista lastunsa syvässä reiässä tai sitkeää, pitkää lastua tekevässä materiaalissa. Kierretappi lastuaa yhden **Peck depth**-arvon verran, peruuttaa kierteessä ulospäin ja jatkaa lastuamista. Tämä on turvallista vain ohjauksella, joka pitää karan ja syötön synkronoituina kierretapin peruuttaessa. Siksi sitä ei koskaan valita automaattisesti, ja se vaatii, että yhden piston syvyys on syötetty: Auto hylätään, ja ilmoitus mainitsee sen nimeltä. Vain Fanuc-postprosessori kirjoittaa sen, koodina `Q` koodissa `G84` koodin `M29 S` jälkeen, ja vain kun sen **Rigid tap M29 before G84** -valinta on päällä. Jokainen muu postprosessori hylkää työvaiheen, mainitsee sen nimeltä eikä kirjoita tiedostoa. Ohjaus päättää, kuinka pitkälle kukin peruutus menee (lyhyen matkan tai R-tasolle; Fanuc-parametri 5200, bitti 5). Työstörata ja simulointi näyttävät jokaisen peruutuksen R-tasolle asti, mikä on näistä kahdesta pidempi.

Poraus hylkää hyppykorkeuden, pohjan, yhden piston syvyyden tai lasketun pohjan, joka ei ole äärellinen luku, ja mainitsee sen nimeltä, ennen kuin se suunnittelee pistoporauksen pistoaskeleet. Cross Drill tarkistaa lisäksi aihion säteeseen nähden jokaisen pikaliikkeen, joka siirtyy syöttöön, ja hylkää pikaliikkeen, joka ylittää karan tai vie poran reunan aihion säteen sisäpuolelle.

Poikittaisreiät ovat pyörivien työkalujen työtä: ne vaativat sorvin tai jyrsinsorvin, jossa on revolveri. Jyrsinkoneella sekä plasma-, vesisuihku-, laser-, lankasahaus- tai uppokipinätyöstökoneella **Generate** hylkää Cross Drill -työvaiheen ja mainitsee sen nimeltä ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (poikittaisreiät ovat pyörivien työkalujen työtä - asennetussa koneessa ei ole revolveria)). **Detect holes** ohittaa jyrsinkoneella säteittäisen reiän ja kertoo, missä se on ja mitä pitää tehdä: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (säteittäinen reikä ohitettiin: kone on jyrsinkone, jossa ei ole revolveria - poraa se asetuksessa, joka on sitä kohti).

Cross drill voi käyttää tarkkuudeltaan heikennettyä mallia, kun sen hilaverkon virhe jättää positiivisen tarkistustoleranssin. CamCraft kasvattaa vaadittua irtietäisyyttä, sisäänajoa, ulottumaa ja pitimen varmuusetäisyyttä virheen huomioon ottamiseksi. Se myös tiukentaa työkappaleen ja säteittäisten pikaliikkeiden tarkistuksia. Jos virhe käyttää koko toleranssin, tuo malli uudelleen suuremmalla askelbudjetilla.

**Bore**-työkierto (laajennettu väljennys: syöttö sisään, sitten pikaliike ulos) vaatii karan pysäytyksen ennen vetäytymistä. Heidenhain, TinyG ja Carvera eivät pysty siihen, joten ne hylkäävät sen sekä odotusajan kanssa että ilman: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (väljennys vaatii karan pysäytyksen ennen pikavetäytymistä - tämä postprosessori ei tue laajennettua avartamista; hylätty, ei postprosessoitu). Tavallinen poraus on edelleen käytettävissä näillä postprosessoreilla. Valitse toinen postprosessori tai toinen työkierto.

Reikien tunnistus pitää erillisissä levyissä olevat samanakseliset reiät erillään. Kaksi reikää, jotka ovat linjassa suljetun ontelon eri puolilla (seinä, joka on leveämpi kuin seinät sen kummallakin puolella, joten mikään suora työkalu ei yllä siihen kummastakaan päästä), ovat kaksi reikää, joista kumpikin on ontelon kohdalla ei-läpimenevä, eivätkä yksi porrastettu läpimenevä reikä tyhjän tilan poikki.

Työvaiheissa Drill, Bore ja Thread jokaisessa Start point- ja Exit point -ryhmässä on **Pick**-painike: reiän napsauttaminen kirjoittaa kyseisen reiän keskipisteen. Napsautus muualle kuin reikään ei kirjoita mitään, ja tilarivi ilmoittaa siitä. Kierteittävä Drill (**Tap (rigid)**, **Tap (floating holder)** tai Auto kierretapin kanssa) hylkää reiän, jota mikään ei ole porannut. CamCraft lukee raaka-aihion kierteen sisähalkaisijan ympyrän sisältä yläpinnasta kierretapin alimpaan pisteeseen asti, sekä siellä, missä raaka-aihio on tiellä, materiaalin, jonka asetuksen aiemmat työvaiheet jättävät. Yhä suljettu reikä hylätään, ja ilmoitus mainitsee sen nimeltä, sen sijainnin, tiellä olevan korkeuden ja porattavan sisähalkaisijan: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (lisää ennen kierteitystä poraustyövaihe, jonka halkaisija on vähintään sisähalkaisija ja joka on kierretappia syvempi). Jos mitään ei ole lastuttu etukäteen tai edeltävää ohjelmaa ei voida lukea, reikää ei katsota avoimeksi. Asetus, jossa ei ole aihiota, ei ole koskaan tyhjää tilaa, joten siinä vain edeltävä ohjelma voi avata reiän. Drill-työvaiheen siirtäminen kierteityksen jälkeen merkitsee kierteityksen vanhentuneeksi.

Drill, Bore ja Thread eivät enää ilmoita ylileikkausta jokaisessa liikkeessä, kun ei-läpimenevällä reiällä on ohut pohja alemman aukon päällä ja työkalu mahtuu reikään. Ohut pohja ei enää näytä alapuolista aukkoa reiän seinänä. Reiässä oleva seinä, kuten D-reiän tasainen sivu, tai ilmoitettua kapeampi mallin reikä estää edelleen postprosessoinnin.

**Yleiset hylkäykset:** "no holes to drill" (ei porattavia reikiä); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (kärki kohtaa terästä suun jälkeen ennen pyydettyä syvyyttä - sovita syvyys ja koko malliin); "tap leaves no thread core" (kierretappi ei jätä kierteelle keernaa); kierteitys reikään, jota ei ole porattu.

## Bore

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Näkymä ympyräinterpolaatiosta reiän sisällä.](../../../operation-paths.svg#Bore)

**Käyttö:** reiän tyhjennys ja silitys varsijyrsimellä, joka on reikää pienempi. **Rings**-strategia lastuaa leveät reiät samankeskisinä renkaina taso kerrallaan: kullakin tasolla työkalu pistää keskelle, säteittäiset pyyhkäisyt avaavat kunkin rengaskaistan ja viimeinen rengas silittää seinän. **Helical**-strategia lastuaa ilman pistoa tasoupotuksen tai reiän, joka on enintään kaksi kertaa työkalun halkaisijan kokoinen (katso jäljempänä). Valitse Bore Drill-työvaiheen avartamistyökierron sijaan, kun oikean kokoista avarrinta ei ole.

**Valinnat:** reiät, jotka löydetään toiminnolla **Detect holes**.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Lastuamissyvyys (Helical-strategiassa kierukan nousu) | 5 |
| Korkeudet | Bottom Z | kunkin reiän oma pohja |
| Työstökerrat | Strategia | Rings (taso kerrallaan) |
| Työstökerrat | Joustonpoistokerta (vain Helical) | pois |
| Työstökerrat | Työstökerran aloituskohta (vain Rings) | Auto |
| Työstökerrat | Jätettävä materiaali | 0 |
| Työstökerrat | Toleranssi | 0.01 |

**Pass starts at** määrää renkaiden järjestyksen kullakin tasolla. **Auto** lastuaa keskeltä ulospäin ja päättyy seinään. Reiällä ei ole sisäseinää, joten **Inside** tarkoittaa samaa järjestystä. **Outside** lastuaa ensin seinärenkaan ja etenee sitten keskelle päin. Jokainen taso alkaa silti pistolla keskelle.

**Yleiset hylkäykset:** "boring needs at least one hole" (avartaminen vaatii vähintään yhden reiän); "clearance plane below a hole entry" (varmuustaso on reiän suun alapuolella).

Ei-läpimenevässä reiässä renkaiden väli perustuu terän ulottumaan pohjan tasolla, joten nurkkasäteellinen jyrsin ei jätä pohjan sisäosaan harjannetta. Pienissä rei'issä säilytetään yksi rengas, kun sen pohjakaistat kohtaavat. Suunnitelma, joka vaatisi yli 4,096 (neljätuhatta yhdeksänkymmentäkuusi) rengasta, hylätään ennen generointia; tarkista reiän ja työkalun koot.

Bore-sivulla on **Entry**-ryhmä: pisto (oletus), **Ramp** tai **Helix**. Lähestymisen rampin ja kierukan kulmat rajoittavat jokaista laskeutumista. Ramppi- tai kierukkasisäänajo toimii vielä reiässä, joka on 0.025 mm työkalua leveämpi. Arc-sisäänajo hylätään, ja ilmoitus mainitsee sen nimeltä.

Bore-työvaiheen **Ramp**-sisäänajo kulkee siksakkia ensimmäistä säteittäistä pyyhkäisyä pitkin. Asettamaton sisäänajokulma tarkoittaa 3 astetta. Erillinen siirtymäkulma ei jyrkennä sitä. Jos pyyhkäisy on liian lyhyt, rata ilmoittaa korvaavansa sen pistolla pistosyötöllä; myös paluulaskeutuminen renkaalle mainitaan sisäänajon huomautuksissa.

### Helical-strategia

Aseta **Strategy** Passes-välilehdellä arvoon **Helical**. Jokaisen reiän kohdalla työkalu siirtyy reiän päälle varmuuskorkeudella ja laskeutuu sisäänpistokorkeudelle materiaalin yläpuolelle. Sitten se lastuaa siitä reiän pohjaan yhden yhtenäisen kierukan niin, että jyrsimen särmä kulkee valmiin seinän kohdalla. Pohjassa se ajaa yhden täyden tasaisen ympyrän, joka poistaa rampin jättämän portaan. Sitten se siirtyy irti seinästä keskelle ja vetäytyy. **Spring pass** lisää toisen ympyrän pohjaan ilman lisäsyvyyttä. Läpireiässä kierukka jatkuu pohjan ohi läpäisyvaran verran.

Heights-välilehdellä lastuamissyvyyden nimi on **Helix pitch**: se on pudotus kierukan yhtä kierrosta kohti. Feeds-välilehden **Climb milling** määrää suunnan (myötäjyrsintä kulkee vastapäivään, G3). Kierukka käyttää Lead-in-välilehden (lähestyminen) ramppisyöttöä, jos olet asettanut sen, ja muuten lastuamissyöttöä. Kun Lead-in-välilehden **Engagement**-raja on päällä, kierukan syöttö ja ensimmäisen pohjaympyrän syöttö skaalataan rajan mukaan, ja radan huomautukset kertovat siitä. Spring pass -työstökerta säilyttää lastuamissyötön. Lead-in-välilehden tasojen väliset siirtymät eivät ole käytössä, koska kierukassa ei ole tasoja.

Yksi kierukka puhdistaa pohjan vain, kun jyrsimen sisäreuna ulottuu keskelle. Tasapäisellä varsijyrsimellä suurin reikä on kaksi kertaa työkalun halkaisija (lisättynä kaksi kertaa jätettävällä työvaralla): Ø6-varsijyrsin lastuaa enintään Ø12-reikiä. **Detect holes** ohittaa leveämmän reiän ja mainitsee sen nimeltä. Käytä sille reiälle Rings-strategiaa tai suurempaa työkalua.

Jyrsimellä, joka ei ole keskeltä lastuava, on akselinsa kohdalla lastuamaton keerna (neljäsosa halkaisijasta, sama sääntö kuin sisäänpistossa). Kierukka lastuaa reiän akselin vain, kun seinäympyrä pysyy vähintään näin kaukana siitä, joten tällaisen jyrsimen pienin reikä on sen halkaisija lisättynä puolella halkaisijasta (ja kaksinkertaisella työvaralla): Ø9 Ø6-varsijyrsimellä. Keskeltä lastuavalla työkalulla tätä rajaa ei ole.

**Pass starts at** ei koske Helical-strategiaa, koska reikää kohti on yksi kierukka eikä renkailla siten ole järjestystä. Pidä se arvossa **Auto**.

Esimerkki: M6-tasoupotus, Ø11 x 7 syvä, Ø6 tasapäisellä varsijyrsimellä ja kierukan nousulla 1 mm. Työkalu aloittaa kierukan 2 mm materiaalin yläpuolelta (oletusarvoinen sisäänpistokorkeus) ja tekee yhdeksän kierrosta pohjaan. Sitten se lastuaa yhden ympyrän pohjaan.

**Helical-strategian hylkäykset:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (reikä on liian leveä yhdelle kierukalle, ja pohjaan jää keerna); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (kierukka laskeutuu liian jyrkästi: pienennä lastuamissyvyyttä eli kierukan nousua; arvo on pyöristetty alaspäin, joten voit kirjoittaa sen sellaisena kuin se näytetään). Kierukka, joka on jyrkempi kuin 15 astetta, on lähellä sisäänpistoa. Näin käy reiässä, joka on vain vähän työkalua leveämpi. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (reikä on liian pieni kierukalle jyrsimellä, joka ei ole keskeltä lastuava); "Pass starts at ... is not available with the Helical strategy" (asetus ei ole käytettävissä Helical-strategiassa).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
