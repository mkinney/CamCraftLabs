+++
title = "Moniakselikoneistuksen työvaiheet"
description = "Oma osio jokaiselle moniakselikoneistuksen työvaihetyypille: mihin se on tarkoitettu, sen tärkeimmät asetukset ja oletusarvot, mitä siinä valitaan, ulottuma- ja törmäystarkistukset sekä hylkäykset, joihin todennäköisimmin törmäät."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on [työvaiheiden](@/guide/operations/_index.md) valintanauhan **Multi-axis**-ryhmän työvaihetyyppien viiteosa: 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough ja Multi-Axis Deburr. Itse välilehdet ja se, mitä napsautus valitsee, kuvataan mainitulla sivulla; siitä, mitä hylkäys yleisesti tarkoittaa, kerrotaan kohdassa [Hylkäysilmoituksen lukeminen](@/guide/reference/refusals.md).

Pituudet ovat millimetreinä (mm; tuumadokumentissa tuumina), syötöt yksikössä mm/min (in/min) ja kulmat asteina. Juuri luotu työvaihe saa seuraavat oletusarvot: syöttö 1200, sisäänpistosyöttö 300, myötäjyrsiminen käytössä, varmuuskorkeus 25 aihion yläpinnan yläpuolella, yläraja mallin yläpinnassa, alaraja mallin alapinnassa, lastuamissyvyys 5, sivuttaissiirto 3 ja toleranssi 0.05. Työvaihe, jonka tyyppi on vaihdettu, säilyttää aiemmat lukuarvonsa; kun tyyppi vaihdetaan indeksoidusta (3+2) työvaiheesta, sen kallistus poistuu.

Sininen näyttää työvaiheen liikkeet, oranssi katkoviiva lähestymisen ja vetäytymisen ja harmaa työkappaleen. Nämä kaaviokuvat eivät ole generoituja NC-ratoja, eikä niillä ole mittakaavaa.

## Kaikille moniakselikoneistuksen työvaihetyypeille yhteiset asiat

**Työkalu.** Alla kuvatut silitys- ja rouhintatyypit käyttävät pallojyrsintä. Rotary Parallel, Rotary Flow ja Rotary Guided hyväksyvät myös tasapäisen varsijyrsimen tai nurkkapyöristetyn jyrsimen, mutta ohjelmaa, jossa käytetään jotakin näistä, ei voi vielä ajaa postprosessorin läpi (katso [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) ja [Rotary Guided](#rotary-guided)). Multi-Axis Deburr käyttää sen sijaan viistejyrsintä. Vääränlainen työkalu hylätään, ja ilmoituksessa mainitaan sen nimi.

**Asento: ennakkokulma, sivukallistus ja suurin kallistus.** Jokaisella työvaihetyypillä on Passes-välilehdellä samat kolme kulmaa. Oletusarvot ovat 0 / 0 / 90, paitsi Multi-Axis Deburr -työvaiheessa, jonka suurin kallistus on aluksi 30 astetta:

| Asetus | Mitä se tekee |
|---|---|
| Työkalun ennakkokulma | etumerkillinen, syötön suunnassa: positiivinen ennakkokulma kallistaa työkalua eteenpäin syötön suuntaan, pois pinnan normaalista (kiertoakselityypeissä pois säteen suunnasta). Negatiivinen ennakkokulma kallistaa sitä taaksepäin, jolloin se laahaa lastuamiskohdan perässä: koneistajat kutsuvat tätä laahaukseksi (lag) |
| Sivukallistuskulma | poikittain syöttöön nähden: positiivinen arvo kallistaa karan päätä syötön suunnasta oikealle karasta katsottuna; negatiivinen arvo kallistaa sitä vasemmalle |
| Suurin kallistus | kartio, jonka verran kara saa avautua normaalista; kun pinta vaatii enemmän, kallistus taittuu kartion reunalle |

Projektitiedosto ja MCP säilyttävät sivukallistukselle tallennetun nimen `lag_deg`, joten vanhemmat projektit ja komentosarjat säilyttävät arvonsa. Multi-Axis Deburr poikkeaa muista: sen ennakkokulma ja **Tool lag angle** kallistavat molemmat kulkusuunnassa, ja työkalu kulkee kallistettuna ennakon ja laahauksen erotuksen verran, eli ennakko miinus laahaus ([Multi-Axis Deburr](#multi-axis-deburr)).

Pallon keskipiste ei siirry, kun työkalu kallistuu: asento määrää, mihin suuntaan kara osoittaa, ei sitä, mihin kohtaan työkalu lastuaa. Pallotyökalua käyttävät työvaihetyypit tarkistavat lastuamisliikkeensä mallia vasten pyyhkäistynä pallona työvaihetyypin toleranssin rajoissa. Multi-Axis Deburr tarkistaa sen sijaan kartionsa, työkalun varren ja pitimensä.

**Perussuunnitelman huomautukset.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf ja Multi-Axis Rough suunnittelevat ensin lastuamispisteet ja asettavat sitten työkalun asentoon niissä. Asennoitu rata säilyttää kyseisen suunnitelman huomautukset ensimmäisinä ja järjestyksessä, joten esimerkiksi hylättyä näytepistettä tai lastuamatta jäänyttä jyrkkää kylkeä koskeva huomautus näkyy tilarivillä ja työvaiheessa eikä katoa, kun työkalun asento asetetaan.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour ja Multi-Axis Rough; oletuksena pois käytöstä). Kun asennoidun työkalun varsi koskettaisi kappaletta, kara kallistuu lähimpään vapaaseen kulmaan suurimman kallistuksen kartion sisällä; sijainnit eivät koskaan muutu. Jos mikään kartion kulma ei ole vapaa, generointi pysähtyy: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (työkalun varsi koskettaa kappaletta asennoidun radan liikkeessä, eikä mikään asento suurimman kallistuksen kartion sisällä vältä sitä: levennä kartiota, lyhennä työkalua tai poista varren väistö käytöstä). Kun kytkin on pois päältä, koskettava työkalun varsi havaitaan silti tarkistuksessa postprosessorin portilla.

**Asennon käännöt tehdään irti materiaalista.** Yli 30 asteen asennonmuutos liikkeiden välillä varmuustason alapuolella hylätään ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (asennon kääntö hylätty: näin suuri kääntö tehdään irti materiaalista, ei koskaan lastuamisen aikana)); sen sijaan siirtymäliikkeet tekevät vetäytymisen, asennon käännön ja sisäänpiston.

**Koneen on yllettävä asentoon.** Kallistettu liike vaatii koneen, jossa on kallistavat kiertoakselit. Konetarkistus hylkää jokaisen liikkeen, jota käyttöön otettu kone ei pysty toteuttamaan, ja nimeää syyn ilmoituksessa: "move ... tilts the tool; <machine> states no tilting rotary" (liike kallistaa työkalua, mutta koneelle ei ole ilmoitettu kallistavaa kiertoakselia), "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Kone, jonka ainoa kiertoakseli pyörii X-akselin ympäri (4. akselin työpöytä), arvioidaan tämän yhden akselin kautta: "<machine>'s only rotary, A about X, cannot reach that pose". Sisäänrakennettu **Tilt-head 5-axis** -kone pystyy näihin asentoihin; tavallinen VMC ei pysty, joten aja moniakselikoneistuksen työt postprosessorilla koneelle, jonka kiertoakselit on ilmoitettu.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Näkymä waterline-työstökerroista, joissa työkaluakseli on kallistettu.](../../../operation-paths.svg#Contour5D)

**Käyttö:** jyrkkien seinien silitys vakiokorkeusrenkailla (waterline) työkalu seinästä poispäin kallistettuna. Valitse se 3D Finish -työvaiheen waterline-toiminnon sijaan, kun pidin tai työkalun varsi hankaisi syvää seinää työkalun ollessa pystyasennossa.

**Valinnat:** ei mitään; se kiertää renkain koko mallin.

Se kulkee vain mallin ulkopuolta pitkin. Kun sen Z-alue kohtaa ylhäältä avoimen sisäseinän (läpimenevä aukko, reikä tai tasku), seinä jäisi lastuamatta, joten se hylkää korkeustason, ja ilmoitus mainitsee sen nimeltä sekä kertoo aukon Z- ja X Y -arvot: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Siirrä Z-alue (Top Z ja Bottom Z) pois aukon kohdalta tai koneista sisäseinä 2D Contour- tai 2D Pocket -työvaiheella. Aukkoa, johon työkalu ei pääse ylhäältä (vain alhaalta avoin tasku), ei hylätä.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Clearance Z / Top Z / Bottom Z | Yläraja on ensimmäisen renkaan taso, alaraja viimeisen korkeustason taso |
| Korkeudet | Hyppy varmuuskorkeuden alapuolella (vetäytyminen Z) | pois |
| Työstökerrat | Ennakkokulma / sivukallistus / suurin kallistus | 0 / 0 / 90 |
| Työstökerrat | Vältä työkalun varren törmäykset | pois |
| Työstökerrat | Harjanteen korkeus | 0.05: korkeustasot laskevat 2 x sqrt(työkalun säde x harjanteen korkeus) kerrallaan |
| Syötöt | Syöttö / sisäänpistosyöttö / myötäjyrsiminen | 1200 / 300 / käytössä |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Näkymä yhdensuuntaisista pinnan työstökerroista, joissa työkaluakseli on kallistettu.](../../../operation-paths.svg#Parallel5D)

**Käyttö:** avointen, loivien tai kohtalaisen kaltevien alueiden rasterisilitys kallistetulla työkalulla. Valitse se 3D Finish -työvaiheen parallel-toiminnon sijaan, kun ennakkokulma estää palloa lastuamasta kuolleella keskipisteellään lähes tasaisella alueella.

**Valinnat:** ei mitään; se kattaa koko mallin.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Työstökerrat | Sivuttaissiirto | Auto: harjanteen korkeudesta ja työkalusta harjannekaavan mukaan, kerrottuna rinteen kaltevuuden kosinilla |
| Työstökerrat | Ennakkokulma / sivukallistus / suurin kallistus | 0 / 0 / 90 |
| Työstökerrat | Vältä työkalun varren törmäykset | pois |
| Työstökerrat | Harjanteen korkeus | 0.05 |
| Syötöt | Syöttö / sisäänpistosyöttö / myötäjyrsiminen | 1200 / 300 / käytössä |

Annettu sivuttaissiirto on väli tasaisella alueella; rinteessä se noudattaa maaston kosinia.

5-Axis Parallel ottaa aloituspisteen ja ulosajopisteen. Lastuaminen alkaa aloituspistettä lähimmästä rasterin kulmasta. Viimeinen työstökerta päättyy ulosajopistettä lähimpään kulmaan. Jos valinnan lähellä ei ole yhtään kulmaa, valinta hylätään ja ilmoitus nimeää sen.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Näkymä kaarevan pinnan työstökerroista, jotka seuraavat pinnan suuntaa.](../../../operation-paths.svg#Flow5D)

**Käyttö:** 5-Axis Parallelin viivat, mutta suoran rasterin sijaan ne seuraavat pinnan omaa, vähiten kaartuvaa suuntaa. Valitse se pehmeästi yhteen sulautuville, laajasti kaartuville alueille, joilla suorat viivat kulkevat virtaussuunnan poikki; tasaiset alueet lastutaan suorina työstökertoina. Asetukset ja oletusarvot ovat samat kuin 5-Axis Parallelissa; suunta luetaan mallista, sitä ei aseteta.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Näkymä kallistetusta työkalusta, joka seuraa valittua avaruusketjua.](../../../operation-paths.svg#MultiAxisContour)

**Käyttö:** pallopään kuljettaminen kallistetulla työkalulla valittuja mallin reunoja pitkin, missä tahansa ne ovatkin: viiste tai jäljitys 3D-reunaa pitkin. Valitse se 2D Trace -työvaiheen sijaan, kun reuna ei ole yhdessä tasossa.

**Valinnat:** yksi tai useampi reunaketju Geometry-välilehdellä. Uusi työvaihe ei lastua mitään, ennen kuin ketjuja on valittu: "multi-axis contour needs at least one picked edge chain of two distinct points" (moniakselikoneistuksen ääriviiva tarvitsee vähintään yhden valitun reunaketjun, jossa on kaksi eri pistettä).

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Clearance Z / Top Z / Bottom Z | koneistusikkuna; sen ulkopuolella oleva ketju hylätään, sitä ei koskaan leikata lyhyemmäksi |
| Työstökerrat | Ennakkokulma / sivukallistus / suurin kallistus | 0 / 0 / 90 |
| Työstökerrat | Vältä työkalun varren törmäykset | pois |
| Työstökerrat | Toleranssi | 0.05 (vain tarkistuksen budjetti; se ei tuota mitään) |
| Syötöt | Syöttö / sisäänpistosyöttö / myötäjyrsiminen | 1200 / 300 / käytössä |

**Yleiset hylkäykset:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (moniakselikoneistuksen ääriviiva tarvitsee työkaluksi pallojyrsimen); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (valittu ketju on ikkunan ulkopuolella: laajenna kappaleen Z-alueen Top- tai Bottom-rajaa tai valitse uudelleen); "multi-axis contour found no model to ride" (moniakselikoneistuksen ääriviiva ei löytänyt mallia, jota seurata).

## Swarf

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Näkymä työstökerroista viivoitinpintaista sivupintaa pitkin kallistetulla työkalulla.](../../../operation-paths.svg#Swarf)

**Käyttö:** viivoitinpintaisten sivupintojen (yhteen suuntaan suorien pintojen, kuten hellitetyn seinän) silitys työstökerroilla viivoitinsuoran suuntaisesti. Valitse se viivoitinpintaisille seinille; kaksoiskaarevat alueet kuuluvat 5-Axis Parallelille.

**Valinnat:** ei mitään; viivoitinsuora luetaan mallista.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Clearance Z / Top Z / Bottom Z | Top on ensimmäisen viivan taso, Bottom viimeisen |
| Työstökerrat | Sivuttaissiirto | Auto: harjannelain mukaan, viivoitinsuoran poikkisuunnassa |
| Työstökerrat | Ennakkokulma / sivukallistus / suurin kallistus | 0 / 0 / 90 |
| Työstökerrat | Harjanteen korkeus | 0.05 |
| Syötöt | Syöttö / sisäänpistosyöttö / myötäjyrsiminen | 1200 / 300 / käytössä |

![Vaarallinen CamCraftin viisiakselinen swarf-esimerkki, jossa punaiset törmäysradat kulkevat lieriömäistä siipeä pitkin](../../../images/guide/op-multiaxis-swarf.png)

**Vaarallinen esimerkki — älä aja sitä postprosessorin läpi äläkä koneista.** Tiedostossa `examples/guide-multiaxis.camproj` työvaiheella `Swarf1` on **1197 työkalun varren osumavaroitusta** (työkalun varsi tai pidin osuu materiaaliin), **19 pyyhkäisyosumavaroitusta** (työkalukokoonpano osuu materiaaliin asennon muutoksen aikana), **9 varoitusta pikaliikkeestä aihioon** (pikaliikkeet menevät jäljellä olevaan materiaaliin) ja **6 varoitusta pikaliikkeestä kappaleeseen** (työkalu osuu kappaleeseen pikaliikkeen aikana). Punaiset radat näyttävät tämän vaarallisen tilan; tämä ei ole varmennettu swarf-ohje. Postprosessori hylkää projektin ja nimeää nämä törmäykset. Hylkäys on oikea. Ennen kuin käytät tätä asetusta, rouhi tiellä oleva aihiomateriaali pois ja valitse työkalukokoonpano, jonka ulottuma riittää ohittamaan kappaleen. Korjaa ennakkokulma tai sivukallistus, tai jaa työstökerrat ja suuntaa ne uudelleen kohdissa, joissa kokoonpano ei pysty ohittamaan sivupintaa. Aseta varmuuskorkeus ja vetäytymiskorkeus niin, että pikaliikkeet ja asennon muutokset tapahtuvat irti jäljellä olevasta aihiosta, kappaleesta ja kappaleen kiinnitysvälineistä. Generoi työstörata uudelleen ja varmista ennen postprosessointia tai koneistusta, että korjatussa työvaiheessa ei ole työkalun varren osuma-, aihioon suuntautuvan pikaliikkeen, pyyhkäisyosuma- eikä ylileikkausvaroituksia. Asentoja sisältävä ohjelma, jonka aihiosimulointi ilmoittaa tilaksi "not judged", ei ole läpäissyt turvallisuustarkistusta; katso [Tarkistukset](@/guide/multi-axis/checks.md).

**Yleiset hylkäykset:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (seurattavaa viivoitinsuoraa ei löytynyt: pinta kaartuu lähes yhtä paljon joka suuntaan); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (viivoitinsuora on Z-suuntainen eli seinät ovat pystysuoria: sivupinnat kuuluvat vakiokorkeusrenkaille); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (viivoitinsuora kääntyy alueen yli: jaa viivoitinpinnat tai tee silitys toisella työvaiheella); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (hilaverkko on liian karkea: tihennä sitä tai tee silitys toisella työvaiheella).

Jokainen ulosajon nousu, jossa työkalu on makaavassa asennossa, todennetaan tarkalla pyyhkäistyn työkalun etäisyydellä. Vetäytymisen pikaliike, joka ei voi nousta suoraan ylös, poistuu ensin kosketusnormaalin suuntaan.

## Advanced Swarf

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Näkymä peräkkäisistä karkeista ja hienoista työstökerroista viivoitinpintaista sivupintaa pitkin.](../../../operation-paths.svg#AdvancedSwarf)

**Käyttö:** Swarf ajettuna karkeasta hienoon. Kukin rouhintakerta nelinkertaistaa sallitun Cusp height -arvon ja kaksinkertaistaa välin; viimeinen työstökerta lastuaa annettuun Cusp height -arvoon. Valitse se Swarfin sijaan, kun yksi työstökerta ottaisi liikaa kerralla.

Asetukset kuten Swarfissa sekä lisäksi **Pass count** Passes-välilehdellä: 2 uudessa työvaiheessa, sallittu väli 1–4 (paneeli rajaa arvon tälle välille). Hylkäykset kuten Swarfissa.

## Rotary Contour

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Näkymä rengasmaisista työstökerroista sovitetun kiertoakselin ympärillä.](../../../operation-paths.svg#RotaryContour)

**Käyttö:** sorvatun työkappaleen silitys renkaina sen akselin ympäri, työkalun asento säteen suunnasta mitattuna. Akseli määräytyy työvaiheen **Rotation axis** -asetuksen mukaan, muuten asennetun koneen mukaan, muuten malliin tehdyn sovitteen mukaan. Valitse se akselillaan pystyssä seisovalle kappaleelle; vaakasuorassa makaava tanko kuuluu Rotary Parallelille. Rotary Contourin ja Rotary Parallelin työkalurivin kuvakkeet näyttävät tämän eron: pystysuora kappaleen Z-akseli ja vaakasuora kappaleen X-akseli.

**Valinnat:** ei mitään.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Clearance Z / Top Z / Bottom Z | kuvataan asemiksi sovitetulle akselille: Top siihen, mistä ajo alkaa, Bottom siihen, mihin se päättyy |
| Korkeudet | Varmuussäde | pois; kun se on päällä, varmuussäde määrää pikaliikkeet ja siirtymät, ja Clearance Z -kohdassa säilyy huomautus. Pidä Clearance Z työkappaleen yläpuolella: sen alapuolella oleva arvo voi muuttaa ohjelmaa. Top Z ja Bottom Z säilyvät: ne ovat asemia akselilla |
| Työstökerrat | Ennakkokulma / sivukallistus / suurin kallistus | 0 / 0 / 90, säteen suunnasta mitattuna |
| Työstökerrat | Harjanteen korkeus | 0.05: asemien välit määräytyvät harjannelain mukaan |
| Lähestyminen / Poistumisliike | Lead in/out / Lead arc radius (sisään-/ulosajo / kaaren säde) | Ei mitään: säteittäinen pisto sisään ja säteittäinen nosto ulos (Tangential antaa lähtöarvoksi 2 mm säteen) |
| Syötöt | Syöttö / sisäänpistosyöttö / myötäjyrsiminen | 1200 / 300 / käytössä |

**Lead in / Lead out.** Kun **Lead in/out** on asetettu arvoon **Tangential**, jokainen työstökerta (Rotary Contourissa jokainen rengas), johon tullaan säteittäisellä pistolla, ajaa kappaleelle **Lead arc radius**-arvon säteistä puoliympyrää pitkin, joka sivuaa työstökertaa sen alussa. Jokainen työstökerta, josta poistutaan säteittäisellä nostolla, ajaa ulos peilattua puoliympyrää pitkin. Ympyrä on työstökerran ja säteen suunnan määräämässä tasossa, joten pisto pysähtyy kahden säteen päähän kappaleesta. Työkalu pitää saman asennon koko lähestymis- tai poistumisliikkeen ajan, joten kiertoakseli ei käänny. Jokainen lähestymis- ja poistumisliike tarkistetaan kappaletta vasten samalla pallon varmuusetäisyyden tarkistuksella kuin työstökerrat, ja sen on pysyttävä vetäytymissäteen alapuolella. Kun Rotary Parallelissa on **Stock to leave**-arvo, tarkistus lukee pallon, varren ja pitimen sen verran suurennettuina, joten myös lähestymis- tai poistumisliike säilyttää työvaran. Kun Rotary Parallelissa on **Do not touch**-kohteita, jokaisen lähestymis- ja poistumisliikkeen on lisäksi säilytettävä varmuusetäisyys niihin. Jos työkalu ei ole keskeltä lastuava, aihioon pistävää lähestymis- tai poistumisliikettä ei kirjoiteta. Tarkistuksessa hylätty lähestymis- tai poistumisliike jätetään pois: kyseinen työstökerta säilyttää pistonsa tai nostonsa, ja huomautus nimeää työstökerran ja syyn. Huomautukset ilmoittavat myös kirjoitettujen liikkeiden määrän. Siirtymä, joka ei ole säteittäinen, ei saa lähestymis- eikä poistumisliikettä, esimerkiksi pystyssä olevan kappaleen aksiaaliset siirtymät ilman säteittäisiä korkeuksia. Säde, joka ei ole lukua 0 suurempi, hylätään ja mainitaan nimeltä. Rotary Parallelissa Tangential-liike hylätään nimeltä mainiten myös tasapäisellä varsijyrsimellä tai nurkkapyöristetyllä työkalulla ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none" (työstökerran lähestymis- tai poistumisliikettä ei ole vielä todennettu näille työkaluille; aseta se arvoon none)) sekä yhdessä **Stepdown**-arvon kanssa ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (kaari on todennettu kappaletta vasten, ei lastuamissyvyyden tasojen jättämää aihiota vasten)): poista liike käytöstä rouhintatasoilla tai jätä lastuamissyvyys tyhjäksi. **None** on ohjelma ilman lähestymis- ja poistumisliikkeitä, muuttumattomana.

**Resolved rotation axis.** Välilehdellä **Passes** työvaiheet Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow ja Rotary Guided näyttävät kohdan **Resolved rotation axis** ja sen lähteen (**Stated by operation**, **Stated by machine** tai **Fitted from model**), kohdan **Axis point (setup frame)** ja kohdan **Axis direction**. Rivit lukevat nykyisen luonnoksen ja käyttävät samaa akselin ratkaisijaa kuin radan luonti. Niissä lukee **Unavailable**, kun ratkaisija ei pysty antamaan suoraa.

**Yleiset hylkäykset:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (mallin normaaleilla ei ole yhteistä kiertoakselia: sorvattu työkappale kuuluu kiertoakselityöhön); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (jokainen akseli sopii malliin yhtä hyvin: se kaartuu samalla tavalla joka suuntaan); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (työkappaleen akseli on vaakatasossa työpöydällä: makaava tanko viimeistellään sen suuntaisilla työstökerroilla).

**Kappale, joka ei ole pyörähdyskappale.** Kun kiertoakselin linja on annettu (työvaiheen oma akseli tai koneen akseli), Rotary Contour viimeistelee soikean, lohkomaisen tai tasopintoja sisältävän kappaleen renkailla. Jokaisessa aksiaalisessa asemassa pallo kiertää kappaleen kerran, pudotettuna sen pinnalle säteen suunnassa, ja pyyhkäistyn pallon tarkistus todentaa jokaisen liikkeen. Rengas katkeaa kohtaan, jossa säteen suuntainen pallo ei pysty viimeistelemään: pallon ekvaattorin kohdalla olevaan pintaan, palloa ohuempaan kohtaan tai siihen, missä ilmoitettu työkalun varsi tai pidin on 0.5 mm:n sisällä kappaleesta. Huomautus nimeää jokaisen katkeamistyypin sekä sen aksiaaliset asemat ja niihin jäävän materiaalin. Tarkistus ei ilmoita puuttuvasta työstökerrasta, joten viimeistele tämä jäännösmateriaali toisella työvaiheella. Tällaisella kappaleella ennakkokulma, sivukallistus, säteittäinen vyöhyke, valitut pinnat ja Do not touch -kohteet hylätään, ja ilmoitus nimeää ne. Jokainen suljettu rengas kääntää A-akselia yhden kokonaisen kierroksen samaan suuntaan, joten A kiertyy yhä pidemmälle rengas renkaalta, ja seuraava työvaihe kiertää sen takaisin. Tämä kasvattaa työkiertoaikaa: kun A-akselin nopeus on 360 astetta minuutissa, jokainen rengas kestää vähintään yhden minuutin. Ohjelman huomautus ilmoittaa kierrokset.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Kiertoakselityyppien korkeuslieriöt

Korkeus, joka on säde kiertoakselin ympärillä, näkyy 3D-näkymässä läpinäkyvänä lieriönä tämän akselin ympärillä. Sillä on korkeutensa väri (Clearance, Retract, Top, Bottom), ympyrä kummassakin päässä, viivat pituussuunnassa, vaalea täyttö ja nimilappu. Se alkaa vähän ennen aihiota ja päättyy vähän sen jälkeen. Ilman aihiota se ulottuu koko mallin pituudelle.

- Työvaiheissa Rotary Contour, Rotary Parallel ja Rotary Offset lieriö on siinä, missä **työkalun kärki** kulkee. Korkeus, jolla ei ole sädettä, on Z-arvo, ja se näkyy tasaisena tasona. Kun **Clearance radius** on päällä, pikaliikkeet käyttävät tätä sädettä eivätkä sivulla sen yläpuolella olevaa Clearance Z -arvoa.
- Kun Rotary Parallelissa käytetään asetusta **Stock to leave**, pikaliikkeet ja siirtymät kulkevat työvaran verran lieriötä ulompana. Esimerkiksi kun jätettävä vara on 0.5 mm, 16.2 mm:n Clearance-lieriön pikaliikkeet ovat 16.7 mm:ssä.
- Työvaiheissa Rotary Flow ja Rotary Guided lieriö on siinä, missä **pallon keskipiste** kulkee. Nimilapussa ja korkeuksien selitteessä lukee "(ball center)" (pallon keskipiste).
- Työvaiheissa Rotary Contour ja Rotary Parallel siirtymät hyppäävät kahdesta säteestä pienemmän tasolla. Jos asetat niissä Retract-arvon Clearance-arvon yläpuolelle, sen lieriö näkyy Clearance-säteellä.
- Lieriö seuraa arvoa, kun muokkaat sitä. Korkeuksien selite näyttää arvon "R"-merkinnän kanssa.
- Napsautus menee lieriön läpi kappaleeseen. Lieriö ei muuta mitään työstörataa.
- Jos näkymässä ei näy lieriötä, akselia tai sädettä ei voida lukea. Esimerkiksi "Stock OD" vaatii aihion.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Näkymä työstökerroista tankoa pitkin kiertoakselin peräkkäisissä asennoissa.](../../../operation-paths.svg#RotaryParallel)

**Käyttö:** sorvatun tangon silitys työstökerroilla sen sovitettua akselia pitkin, välit jaettuina kehän ympäri. Valitse se työpöydällä makaavalle tangolle.

Asetukset kuten Rotary Contour -työvaiheessa (mukaan lukien Heights-välilehden **Clearance radius** -huomautus) sekä **Stepover** (Auto: harjannelain mukaan, kierroksen ympäri; annettu arvo on työstökertojen väli kierroksen ympäri). Sen korkeudet luetaan säteinä tangon akselin ympäri. 3D-näkymä esittää asetetun säteen läpinäkyvänä sylinterinä (katso [Korkeussylinterit](#height-cylinders-of-the-rotary-kinds)).

**Työkalu.** Pallojyrsin, tasapäinen varsijyrsin tai nurkkapyöristetty jyrsin (bull-nose). Kaksi jälkimmäistä seuraavat pallojyrsimen työstökertoja, ja jokaista pistettä siirretään ulospäin, kunnes todellinen jyrsin lepää kappaleen pinnalla.

> Ohjelmaa, jossa on tasapäinen varsijyrsin tai nurkkapyöristetty työkalu, **ei voi vielä ajaa postprosessorin läpi**. Tarkistus löytää todellisen jyrsimen aiheuttaman ylileikkauksen, mutta se ei mittaa materiaalia, jonka jyrsin jättää, joten postprosessoriajo hylätään. Käytä pallojyrsintä kappaleeseen, jonka haluat lastuta.

Näillä kahdella työkalulla työvaihe hylkää seuraavat ja nimeää hylätyn kohdan viestissä:

- kappale, joka ei ole pyöreä;
- jätettävä materiaali;
- **Do not touch** -kohteet;
- ennakko- tai jättökulma;
- valitut pinnat;
- säteittäinen ylä- tai alakorkeus;
- aihio, joka jatkuu mallin jommankumman pään yli;
- työkalu, joka ei lastua keskeltään, silloin kun se tarvitsisi rampilla tehtävän sisäänajon.

**Stock to leave** Passes-välilehdellä (mm, oletusarvo 0) jättää kappaleeseen säteittäisen työvaran, kuten Rotary Flow -työvaiheessa (katso sieltä [Jätettävä materiaali](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Lastuamissyvyys Rotary Parallel -työvaiheessa

**Stepdown (radial)** Passes-välilehdellä (mm, oletuksena tyhjä) rouhii tangon tasoina samoilla työstökerroilla, jotka silittävät sen, kuten Rotary Flow -työvaiheessa (katso [Lastuamissyvyys Rotary Flow -työvaiheessa](#stepdown-on-rotary-flow): tasot, ohitettu tyhjä tila, linkityssylinterit ja **Max passes**). Erot:

- Työstökerrat suunnitellaan kerran, työvaiheen **Stock to leave** -arvolla. Jokainen taso pitää nuo työstökerrat oman, pyörimisakselin ympärillä olevan sylinterinsä ulkopuolella, joten jokainen taso on silitysrasteri, joka on nostettu niissä kohdissa, joissa kappale on sylinterin sisäpuolella.
- Tyhjän tilan ohitus lukee aihion asetuksen aihiota ympäröivänä sylinterinä, ei kohta kohdalta. Siksi porrastetun tangon päällä ajetaan syöttönopeudella enemmän tyhjää kuin Rotary Flow -työvaiheessa, ei koskaan vähemmän. Ennakko- tai jättökulmaa käytettäessä ylemmän tason jo lastuamat liikkeet ajetaan uudelleen syöttönopeudella.
- Jokainen taso tekee sisäänajon säteen suunnassa jokaiseen jaksoon, jonka se lastuaa. Siksi lastuamissyvyys vaatii keskeltä lastuavan pallojyrsimen: työkalu, jonka täytyy tehdä sisäänajo rampilla, hylätään, ja viesti nimeää sen.
- Tasoportaikko lukee yläpäänsä asetuksen aihiosta ja alapäänsä kappaleesta. Heights-välilehdellä annettu säteittäinen **Top** tai **Bottom** hylätään, ja viesti nimeää sen; Z-alue (Part Z -välin Top ja Bottom) rajaa edelleen työstökertoja tangon suunnassa. Valitut pinnat pitävät jokaisen tason lastuamisen valintojen päällä.
- **Do not touch** -kohteet väistetään vain silloin, kun koko syvyys ajetaan yhtenä tasona ilman lastuamissyvyyttä. Lastuamissyvyys, jonka kanssa on yksikin kohde, hylätään, ja viesti nimeää sen: tyhjennä kohteet tai jätä lastuamissyvyys tyhjäksi. Myöskään kappale, joka ei ole pyörähdyskappale (käärityt työstökerrat), ei hyväksy lastuamissyvyyttä.
- Jokainen taso tarkistetaan kappaletta vasten suunnitellulla pallojyrsimellä. Sellaisen seinän vieressä, jonka pinta osoittaa säteeseen nähden sivulle (kiilauran sivu), taso, jonka pitäisi peruuttaa ulos seinään, hylätään ja nimetään viestissä, eikä sitä koskaan lastuta.
- Tyhjänä ohjelma on sama kuin ennen, eikä projektitiedostoon kirjoiteta näitä avaimia. MCP:n kautta aseta `stepdown` ja `max_passes` kohtaan `params` kutsussa `add_operation` tai `edit_operation`. Lastuamissyvyys, joka ei ole suurempi kuin 0, Max passes -arvo alle 1 tai Max passes ilman lastuamissyvyyttä hylätään, kun otat sen käyttöön tai avaat tiedoston.

**Yleiset hylkäykset:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (työkappale seisoo akselillaan; pystyssä olevan tangon suuntaiset työstökerrat ovat sen renkaita: käytä Rotary Contour -työvaihetta); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (korkeus luetaan säteenä tangon akselin ympäri, eikä se ylitä työkappaleen sädettä: suurenna sitä); "Rotary Parallel: a stepdown needs the setup's stock ..." (lastuamissyvyys tarvitsee asetuksen aihion); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (lastuamissyvyys lukee yläpään aihion säteestä ja alapään kappaleesta); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (sisäänajo tehdään säteen suunnassa, joten tarvitaan keskeltä lastuava pallojyrsin); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (tasoja tarvitaan enemmän kuin max passes sallii: suurenna max passes -arvoa tai lastuamissyvyyttä); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (lastuamissyvyyttä ei tarkisteta Do not touch -kohteita vasten: tyhjennä ne tai jätä lastuamissyvyys tyhjäksi); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (lastuamissyvyys lastuaa akselinsa ympäri pyörivän kappaleen säteittäisiä tasoja, eikä tämä kappale ole pyörähdyskappale); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes rajoittaa lastuamissyvyyden tasoja: aseta stepdown tai tyhjennä max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (työstökerran lähestymis- tai poistumisliikettä ei ole vielä todennettu tasapäiselle varsijyrsimelle tai nurkkapyöristetylle työkalulle: aseta se arvoon none) (sama ilmoitus tulee myös tekstillä "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (tangentiaalisen liikkeen kaari on todennettu kappaletta vasten, ei lastuamissyvyyden tasojen jättämää aihiota vasten: poista liike käytöstä tai jätä lastuamissyvyys tyhjäksi).

**Do not touch** sivulla **Geometry > Boundary** suojaa mallin pintoja tai reunaketjuja, kuten 3D Finish -työvaiheessa (katso [Rotary Guided](#rotary-guided), miten työstökerrat pysähtyvät niihin).

## Rotary Offset

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Näkymä rouhinnan työstökerroista, jotka kiertyvät sorvatun työkappaleen ympäri.](../../../operation-paths.svg#RotaryOffset)

**Käyttö:** sorvatun tangon rouhinta käärimällä: jokainen taso kuorii pinnasta säteittäisen lastuamissyvyyden verran materiaalia, ja työstökerrat jaetaan tangon ympärille. Valitse se rouhintaan ennen Rotary Contour- tai Rotary Parallel -työvaihetta.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Clearance Z / Top Z / Bottom Z | asemat sovitetulla akselilla; tasoportaikko rouhii vain niiden välissä |
| Korkeudet | Varmuussäde | pois; kun se on päällä, Clearance Z -rivi on piilotettu: Rotary Offset ei lue Clearance Z -arvoa, ja sen arvo palaa, kun säde on pois päältä. Top Z säilyy: se on asema akselilla |
| Korkeudet | Lastuamissyvyys (säteittäinen) | 5 |
| Työstökerrat | Sivuttaissiirto | 3, levitettynä kaarenpituutena tangon ympäri |
| Työstökerrat | Jätettävä materiaali | 0 |
| Työstökerrat | Strategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Työstökerrat | Ennakkokulma / sivukallistus / suurin kallistus | 0 / 0 / 90 |
| Työstökerrat | Toleranssi | 0.05 (verifioinnin toleranssivara) |
| Lähestyminen / Poistumisliike | Sisäänajo | Pisto, alas säteen suunnassa (myös ramppi, kierukka, kaari) |
| Lähestyminen / Poistumisliike | Tason loppu | Suora nosto (myös kaari) |

**Sisäänajo ja tason loppu.** Kun **Entry** on asetettu arvoon **Plunge**, jokainen taso alkaa sukelluksella säteen suunnassa alas aihioon. **Ramp** ja **Helix** laskeutuvat jokaiselle tasolle lastuamisen suuntaisesti tai reiän ympäri. Ramppikulma ja kierukkakulma ovat todellisia kulmia työkalun kärjessä kunkin tason säteellä, eivät auki levitetyllä pinnalla, joten mikään sisäänajon osa ei ole jyrkempi kuin asettamasi kulma (pallon keskipiste, joka on kauempana, kulkee loivemmin). Nousulla määritetty kierukka säilyttää tuon laskun kierrosta kohden. Ramppi, jolla ei ole omaa kulmaa, kulkee siksakkia tasolta toiselle käytettävässä ramppikulmassa. Kun **Entry** on asetettu arvoon **Plunge**, mitään ei kuvata uudelleen: Keep down -tasolinkki, joka tekee rampin rengasta pitkin, säilyttää tasolta toiselle käytettävän ramppikulmansa sellaisena kuin se mitataan auki levitetyllä pinnalla. Kun **Level end** on asetettu arvoon **Arc**, jokainen taso päättyy suoran noston sijaan neljänneskaareen, joka nousee viimeisen lastuamisliikkeensä suuntaisesti. Sen säde on kaaren säde tai työkalun halkaisija, jos kaaren sädettä ei ole asetettu.

Jokaisen sisäänajon ja poistumisliikkeen täytyy mahtua tason jo puhdistamalle alueelle, varmuussäteen alapuolelle ja irti kappaleesta asennoidussa ohjelmassa. Jos jokin ei mahdu, kyseinen taso käyttää edelleen pistoa tai suoraa nostoa. Tilarivi nimeää tason sen säteen mukaan ja kertoo syyn, esimerkiksi "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Jos sisäänajo tai poistumisliike tulee asennoidussa ohjelmassa liian lähelle kappaletta (pallo tai sen yläpuolella oleva työkalu asentonsa suunnassa, kallistettuna ennakko- tai sivukallistuskulman mukaan: sen urat, varsi ja pidin omilla halkaisijoillaan, tai työkalun piirretty kaula ja mallinnettu pitimen runko, jos sillä on ne), jokainen taso käyttää pistoa ja suoraa nostoa, ja tilarivi kertoo syyn. Tuo ohjelma tarkistetaan samalla tavalla; jos sekin epäonnistuu, työvaihe hylätään ja molemmat syyt ilmoitetaan. **Level end: Arc** on käytettävissä vain Rotary Offset -työvaiheessa. MCP:n kautta se on työvaiheen parametri `links.approach.level_exit_arc` (`true` kaarta varten). Projektitiedostoon kirjoitetaan tämä avain vain, kun kaari on päällä.

Kun **Strategy** on asetettu arvoon **Zigzag**, jokainen taso viimeistelee seinänsä sulkevalla renkaalla. Tämä poistaa harjanteet rivien päiden väliltä tasopinnoilta ja muilta riveihin nähden kohtisuorilta seiniltä. Koko kierroksen kiertävä rengas ohittaa sauman kaksinkertaiset reunat, joten se ei lastua samaa saumalinjaa kahdesti. Rajaviiva, joka ei kierry sauman yli, sulkeutuu normaalisti. Tarkasta luotu rata; tämä ei muuta alla kuvattuja Adaptive-strategian saumahylkäyksiä.

Käärintä avaa kappaleen yhtä saumaa pitkin. Jos mikään saumakulma ei ohita kappaleen piirteitä, esimerkiksi STEP-tiedostosta tuodussa porrastetussa rummussa, jonka vaippaan on kääritty tasku, käärintä vie saumansa suoraan ulkopinnan tai päätykannen sileän vyöhykkeen poikki, leveimmän tällaisen vyöhykkeen keskeltä, etäällä kaikista piirteistä. Kappale hylätään vain silloin, kun jokin piirre kiertää koko kehän, niin että jokainen kulma osuu siihen.

**Yleiset hylkäykset:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (kiertoakselin kietaisu tarvitsee suljetun solidin, mutta hilaverkko on avoin: reunat rajaavat vain yhtä fasettia, eli pinnassa on reikä); "at every angle the seam could take (a feature all the way round), ..." (jokaisessa kulmassa, johon sauma voisi tulla, on koko ympäryksen kiertävä piirre); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (piirre, joka ei ole sorvattu, kuten tasopinta, kiilaura tai poikittaisreikä, ylittää kiertoakselin kietaisun sauman); "the wrapped work has no radial extent to rough" (kiedotussa kappaleessa ei ole säteittäistä rouhittavaa); "the height window leaves no station of the work to rough" (korkeusrajaus ei jätä kappaleeseen yhtään rouhittavaa kohtaa).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Näkymä virtaustyöstökerroista, jotka sulautuvat kahden valitun kierukkamaisen reunan välillä sorvatussa roottorissa.](../../../operation-paths.svg#RotaryFlow)

**Käyttötarkoitus:** sorvatun kappaleen kierukkamaisen kaistan, kuten ruuviroottorin kyljen tai spiraaliuran, silitys jatkuvalla 4-akselisella kiertoakselilla. Työstökerrat sulautuvat yhdestä valitusta ohjausreunasta seuraavaan, joten jokainen työstökerta seuraa kierukkaa. Valitse se, kun renkaat (Rotary Contour) tai suorat työstökerrat (Rotary Parallel) ylittävät kaistan huonossa kulmassa.

**Valinnat:** yksi tai useampi reunaketju Geometry-välilehdellä: kaistan reunat. Top Z- tai Bottom Z -arvoa ei ole: valitut ketjut rajaavat kaistan. Valitut ketjut luetaan yhtenä järjestettynä joukkona:

- Kaksi ketjua työstää yhden kaistan väliinsä.
- Kolme tai useampi ketju työstää yhden kaistan jokaista vierekkäistä paria kohti. Yhteinen rajaketju lastutaan kerran, ei kahdesti.
- Yksittäinen kierukkamainen ketju työstää täyden kierroksen: sen toinen reuna on saman ketjun seuraava kierros.
- Ketju, joka kulkee pariaan vastaan, käydään läpi takaperin, ja huomautuksissa kerrotaan siitä. Valintaa ei tarvitse kääntää.

Rotary Flow hylkää ohjausjoukon, jossa mitkä tahansa kaksi ohjausketjua kohtaavat tai risteävät, eivät vain vierekkäiset. Hylkäysilmoitus nimeää nämä kaksi ohjainta ja risteyskohdan.

**Pyörimisakseli.** Akseli on ilmoitettu, ei pelkästään sovitettu: työvaiheen oma akseli, muuten työkappaleen nollapisteen kautta kulkeva koneen kiertoakseli. Jos kumpaakaan ei ole, akseli sovitetaan malliin samoin kuin Rotary Contour -työvaiheessa.

Ilmoitettu akseli ei vaadi pyörähdysmuotoa. Jiirissä katkaistu lieriö (toinen pää suora, toinen leikattu kulmaan), ruuviroottori, soikea tai lohkollinen kappale ja D-tasattu kappale käyttävät ilmoitettua suoraa, olipa se työvaiheen oma akseli tai koneen kiertoakselin suora. Arviointi lukee itse ilmoitetun suoran eikä koskaan uutta sovitetta. Kun kappaleen luotettu sovite on samalla suoralla, ilmoitettu suora hyväksytään. Kun luotettu sovite on eri suoralla, työvaihe hylätään viestillä, joka nimeää kappaleen oman sovitetun akselin ja pyytää kohdistamaan kappaleen, eikä ilmoitettua suoraa koskaan ohiteta ilmoittamatta. Kappale, jolla ei ole luotettua pyörähdysmuotoa (vapaamuoto), käyttää ensimmäistä ilmoitettua suoraa. Kappaleessa, joka on pyörähdyskappale ja jossa on muutama päätypiirre, kuten vino päätytaso, tarkistus sietää poikkeavien pintojen vähemmistön. Pallo ylettyy lohkollisen kappaleen laaksoihin, ja pyyhkäistyn pallon tarkistus todentaa edelleen jokaisen tulostetun liikkeen jokaista fasettia vasten. Muut kiertoakselityypit hylkäävät edelleen kappaleen, joka ei ole pyörähdysmuotoinen.

**Pidä lastuaminen poissa työkalun kärjestä.** Pallojyrsimen kärjen lastuamisnopeus on lähes nolla, joten se hankaa eikä lastua. Tämä Passes-välilehden rivi siirtää lastuamisen pois työkalun keskiviivalta jommallakummalla kahdesta menetelmästä, jotka tekevät saman työn. Valitse menetelmä pudotusvalikosta; vain sen menetelmän rivit näkyvät alapuolella, ja yksi rivi kertoo, mitä se tekee koneella:

- **Off** (oletus): työkalu on akselin päällä ja lastuaa keskiviivallaan.
- **Tilt the tool** (kallista työkalua): rivit **Tool lead angle**, **Side tilt angle** ja **Max tilt**. Työkalu kallistuu säteen suunnasta näiden kulmien verran; **Max tilt** on kartio, jonka kallistus saa enintään avata, eikä se rajoita mitään muuta. Koneessa, jossa on kaksi kiertoakselia, molemmat liikkuvat pitääkseen kallistuksen. Koneessa, jossa on yksi kiertoakseli (4-akselinen työpöytä), ennakkokulma kääntää työkalua tämän kiertoakselin ympäri ja kallistaa sen siihen suuntaan, johon kukin työstökerta kiertyy akselin ympäri; työstökerta, joka kulkee akselin suuntaisesti tai kiertyy molempiin suuntiin (S-käyrän muotoinen ohjain), hylätään generoinnissa nimeltä mainiten, samoin sivukallistus, joka kallistaa työkalua kiertoakselin suuntaan. Jyrsinsorvissa, jonka ainoa kiertoakseli on karan C, ohjelmaan kirjoitettu C-arvo pitää pyörivän työkalun sen säteittäisellä asemalla, joten mikä tahansa kallistus hylätään generoinnissa nimeltä mainiten. Työkalu ottaa työstökerran kallistetun asennon ilmassa kappaleen yläpuolella ja tekee piston tässä asennossa siitä alas kappaleeseen.
- **Shift the tool** (siirrä työkalua): **Lateral shift** -rivi. Työkalu pysyy pystyssä säteen suunnassa, ja pallo on tämän verran akselin vieressä, joten se lastuaa kyljellään eikä kärjellään: positiivinen arvo on etupuoli (koneen -Y, kun A-akseli kiertyy +X:n ympäri), negatiivinen arvo takapuoli. Korkeudet pysyvät säteittäisenä osuutena. Sivusiirtymä vaatii ilmoitetun akselin (työvaiheen oman tai koneen kiertoakselin); sovitetun akselin kanssa se hylätään, koska sovitetulla akselilla ei ole etu- eikä takapuolta. Jos siirtymä on niin suuri, ettei pallo ylety kappaleeseen, se hylätään ilmoituksella, joka nimeää sen.

Menetelmän vaihtaminen pudotusvalikosta ei muuta yhtään arvoa: vanha menetelmä pysyy ohjelmassa, kunnes asetat uuden menetelmän arvon, ja sitten vanha jätetään syrjään. **Off** asettaa molemmat menetelmät arvoon 0; niin kauan kuin sivu pysyy samassa työvaiheessa, menetelmän valitseminen uudelleen palauttaa sen arvot. Projekti, joka ilmoittaa sekä kallistuksen että siirtymän (tallennettu ennen kuin ne sulkivat toisensa pois tai asetettu MCP:n kautta), näyttää valinnan korjausta vaativana molempien menetelmien rivit avoinna, ja generointi hylkää sen: "Rotary Flow: lead/side tilt and shift both set; pick one" (sekä ennakko-/sivukallistus että siirtymä on asetettu; valitse toinen). Aseta toinen niistä arvoon 0 tai valitse säilytettävä menetelmä.

**Työkalu.** Pallojyrsin, tasapäinen varsijyrsin tai nurkkapyöristetty jyrsin. Kaksi viimeksi mainittua seuraavat pallon virtaustyöstökertoja: jokaista pistettä siirretään ulospäin työkaluakselin suunnassa, kunnes todellinen terä lepää kappaleen päällä. Tasaisella pinnalla työkalu on kohtisuorassa tasopintaa vastaan, kuten pallon asento, ja ylittää sen yhdellä liikkeellä.

> Ohjelmaa, jossa on tasapäinen varsijyrsin tai nurkkapyöristetty työkalu, **ei voi vielä ajaa postprosessorin läpi**. Tarkistus löytää todellisen jyrsimen aiheuttaman ylileikkauksen, mutta se ei mittaa materiaalia, jonka jyrsin jättää, joten postprosessoriajo hylätään. Käytä pallojyrsintä kappaleeseen, jonka haluat lastuta.

Näillä kahdella työkalulla työvaihe hylkää seuraavat ja nimeää hylätyn kohdan viestissä:

- jätettävä materiaali;
- lastuamissyvyys;
- työstökerran lähestymis- tai poistumisliike: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (liikettä ei ole vielä todennettu tasapäiselle tai nurkkapyöristetylle työkalulle: aseta se arvoon none);
- ennakko- tai jättökulma;
- sivusiirtymä;
- siirtymätyylit **Spiral** ja **Spiral lap** (käytä tyyliä **Lift**).

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuussäde | 25 aihion yläpinnan yläpuolella, luetaan pallon keskipisteen säteenä akselin ympäri; se näkyy [lieriönä](#height-cylinders-of-the-rotary-kinds) |
| Korkeudet | Vetäytymissäde | pois: siirtymät varmuussäteellä |
| Työstökerrat | Pyörimisakseli | koneen mukaan |
| Työstökerrat | Pidä lastuaminen poissa työkalun kärjestä | Off: pallo on akselin päällä |
| Työstökerrat | Jätettävä materiaali | 0: pallo kulkee kappaleen pintaa pitkin |
| Työstökerrat | Lastuamissyvyys (säteittäinen) | Yksi työstökerta: koko syvyys yhdessä tasossa (katso [Lastuamissyvyys Rotary Flow -työvaiheessa](#stepdown-on-rotary-flow)) |
| Työstökerrat | Työstökertojen enimmäismäärä | Ei ylärajaa; näkyy, kun lastuamissyvyys on asetettu |
| Työstökerrat | Sivuttaissiirto | Auto: harjannelain mukaan; ilmoitettu arvo on väli kaistan uloimmalla säteellä |
| Työstökerrat | Siirtymätapa | Lift |
| Työstökerrat | Lead / side tilt / max tilt (Tilt) (ennakkokulma / sivukallistus / enimmäiskallistus) | 0 / 0 / 90 |
| Työstökerrat | Lateral shift (Shift) (sivusiirtymä) | 0 |
| Työstökerrat | Harjanteen korkeus | 0.05: sallittu harjanne työstökertojen välillä |
| Lähestyminen / Poistumisliike | Tangentiaalinen lähestyminen ja poistuminen | pois: säteittäinen sisäänpisto kullekin työstökerralle ja säteittäinen nosto siltä pois; päällä: säde millimetreinä (2, kun kytketään päälle) |
| Syötöt | Syöttö / sisäänpistosyöttö / myötäjyrsiminen | 1200 / 300 / käytössä |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Jätettävä työvara kiertoakselin pallotyyppisissä työvaiheissa

Passes-välilehden **Stock to leave** (mm, oletuksena 0) jättää kappaleeseen materiaalia myöhempää työstökertaa varten. Se toimii samoin Rotary Flow-, Rotary Guided- ja Rotary Parallel -työvaiheissa. Pallon keskipiste on tämän verran kauempana kappaleesta pinnan normaalin suunnassa: työvaihe suunnittelee kappaleelle pallon, jonka säde on `r + stock to leave`. Jyrkän pään pysäytykset, ohuen pään pysäytykset ja pyyhkäistyn pallon suojaukset lasketaan tälle suuremmalle pallolle, joten jokainen liike säilyttää työvaran. NC-ohjelma ilmoittaa edelleen todellisen pallon kärjen.

- Käytä sitä rouhintaan tai esisilitykseen suurella pallolla ja tee sitten silitys samalla työvaihetyypillä ja pienemmällä pallolla arvolla 0.
- Verify arvioi ohjelman työvaran verran kasvatettua kappaletta vasten. Työvaraa ei ilmoiteta jäännösmateriaalina. Työvaran sisään tuleva pallo on ylileikkaus. Työstökertojen välinen harjanne mitataan todelliselle pallolle kasvatetulla pinnalla, joten harjanne on sama, jonka todellinen pallo jättää.
- Sivuttaissiirron raja on todellisen pallon raja. Sivuttaissiirto, joka on liian suuri todelliselle pallolle arvolla 0, hylätään myös työvaran kanssa.
- 0 antaa saman ohjelman kuin ennen, eikä projektitiedostoon kirjoiteta tätä avainta.
- Negatiivinen arvo hylätään, kun otat sen käyttöön tai avaat tiedoston. Arvo, joka on niin suuri, ettei kasvatetulla pallolla ole äärellistä kokoa, hylätään luontivaiheessa.
- Notes-huomautukset ilmoittavat työvaran.
- Varmuussäde ja vetäytymissäde ovat pallon keskipisteen säteitä, joten ne eivät muutu. Rotary Parallel -työvaiheessa ne ovat kärjen säteitä: pikaliikkeet ja siirtymät ovat silloin työvaran verran kauempana ulospäin.
- Rotary Parallel -työvaiheessa ilmoitettu säteittäinen kaista rajaa lastuamisen: työstökerrat pysyvät työvaran kanssa ilmoitettujen Top R- ja Bottom R -arvojen välissä. Jos työstökerta ei voi pysyä kaistalla, työvaihe hylätään ja liike nimetään. Rotary Guided -työvaiheessa kaista on ilmoitettu pallon keskipisteen säteinä, joten työvara ei muuta sitä.
- Seuraava työvaihe arvioidaan ilmoitettua aihiota vasten, ei sitä aihiota vasten, jonka työvaran jättänyt työstökerta jätti jälkeensä. Tämä on turvallista, mutta seuraava työvaihe voi ilmoittaa siirtymäliikkeen tai pitimen osuvan aihioon, joka on jo poistettu.

<a id="stepdown-on-rotary-flow"></a>

### Lastuamissyvyys Rotary Flow -työvaiheessa

Passes-välilehden **Stepdown (radial)** (mm, oletuksena tyhjä) rouhii kaistan tasoittain samalla virtauskuviolla, jolla se silitetään. Jokainen taso on silityskuvio, joka pidetään pyörimisakselin ympärillä olevan lieriön ulkopuolella:

- Ensimmäisen tason lieriö on yhden lastuamissyvyyden verran asetuksen aihion ulkosäteen sisäpuolella. Jokainen sitä seuraava taso on yhden lastuamissyvyyden verran syvemmällä sisäänpäin. Viimeinen taso on itse silityskuvio työvaiheen omalla **Stock to leave** -arvolla (tai kappaleen pinnalla, kun arvo on 0).
- Kun kappale on tason sylinterin sisällä, kyseinen taso kulkee sylinteriä pitkin. Kun kappale ulottuu sylinterin ulkopuolelle, taso kulkee kappaletta pitkin. Niinpä missään kohdassa mikään taso ei lastua säteen suunnassa mitattuna enempää kuin yhden lastuamissyvyyden verran yläpuolellaan olevaa tasoa alemmas. Tämä pätee sekä urassa, joka on liian kapea ylemmille tasoille, että avoimella halkaisijalla.
- Jokainen taso tarkistetaan jätettävällä työvaralla kasvatettua kappaletta vasten, samalla säännöllä kuin Stock to leave. Verify poistaa aihiota liike liikkeeltä, joten kunkin tason työkalun varsi ja työkalunpidin tarkistetaan sitä aihiota vasten, jonka edeltävät tasot jättivät.
- **Tyhjä tila ohitetaan.** Liikettä, jossa koko työkalu pysyy aihion ulkopuolella, ei ajeta syötöllä. Myöskään liikettä, jonka ylempi taso on jo lastunnut, ei ajeta uudelleen syötöllä. Siirtymätyylillä **Lift** työstökerta lastutaan jaksoina, jotka todella lastuavat. Kahden jakson välissä työkalu tekee vetäytymisen siirtymäsylinterille, indeksoi ja tekee sisäänpiston, kuten kahden työstökerran välissä. Taso, joka ei lastua mitään, jätetään pois.
  - Aihio luetaan akselin ympäriltä kohta kohdalta: porrastettu tanko tai tanko, johon aiempi rouhinta on jättänyt uran tai tasopinnan, luetaan sellaisenaan eikä sitä ympäröivänä sylinterinä. Aihion hilaverkon jokainen fasetti lasketaan uloimman kulmansa mukaan, koska pyöreän tangon hilaverkko on jänteistä muodostuva monikulmio ja todellinen tanko ulottuu kulmiin asti. Siksi laatikko- tai kuusiokulma-aihion tasopinnat lasketaan koko leveydeltään kulmiensa mukaan.
  - Testi lukee koko työkalun liikkeen matkalta: pallon, lastu-urat, työkalun varren ja työkalunpitimen (sellaisina kuin työkalukirjasto ne ilmoittaa; ei mitään pitimen yläpuolelta). Ennakkokulman tai sivukallistuksen kanssa työkalu kallistuu pois säteen suunnasta, ja liike matalan portaan yli voi silti viedä lastu-urat tai työkalun varren viereiseen korkeaan portaaseen. Tällainen liike lastutaan.
  - Ilman ennakkokulmaa ja sivukallistusta liike on ylemmän tason oma liike, kun sen molemmat pallon keskipisteet ovat kyseisen tason sylinterin ulkopuolella. Ennakkokulman tai sivukallistuksen kanssa työkalun asento riippuu kulkusuunnasta, joten liike lasketaan ylemmän tason omaksi vain, kun jokin ylempi taso on tehnyt täsmälleen saman liikkeen: samat kärkipisteet ja samat työkalun asennot.
  - Aihion hilaverkon on oltava suljettu. Jos se ei ole, lastuamissyvyys lukee aihion sijaan sitä ympäröivän sylinterin, ja Notes-kohta kertoo tästä.
  - Myös se, mitä saman työkappaleen kiinnityksen aiemmat jyrsintätyövaiheet poistivat, on tyhjää tilaa: indeksoitu (3+2) rouhinta, kiertoakselirouhinta tai 3-akselinen rouhinta yksiosaisella varsijyrsimellä, nurkkasäteellisellä jyrsimellä tai pallojyrsimellä. Notes-kohta kertoo, montako työvaihetta luettiin. Vain se lasketaan, minkä nämä työkalut varmasti lastuavat, muutama millimetrin sadasosa ratojensa sisäpuolella. Epäselvässä tapauksessa liike lastutaan.
  - Työkalu luetaan sen lukuarvojen perusteella (halkaisija, kulman pyöristyssäde, kierukkauran pituus), ei piirretyn teränmuodon perusteella.
  - Reikätyökiertoja, sorvausta, kääntöteräjyrsimiä, vaimennettuja työvaiheita, kuviokansion jäseniä eikä ratoja, joissa korjaus tehdään ohjauksessa, ei lueta. Myöskään työvaihetta, jota ei ole vielä luotu, ei lueta. Kuviokansiossa oleva lastuamissyvyys ei lue yhtään aiempaa työvaihetta.
  - Mitään ei lueta, kun ohjelma sallii ohjauksen tasoittaa tai pyöristää rataa: **Smoothing** on päällä aktiivisen työkappaleen kiinnityksen tai lastuamissyvyyden oman kiinnityksen postprosessorin asetuksissa (aiemman työvaiheen tyypistä riippumatta); Fanuc, jossa on AI-muodonohjaus (AI contour control); LinuxCNC, jossa on G64 P -radanohjaus (sen oletus); Tormach PathPilot, Mach3, Mach4 ja TinyG, joiden ohjelman ylätunnisteeseen kirjoitetaan aina G64; postprosessorin komentosarjatiedosto, postprosessori, jota ei mainita tässä, tai toimitetun postprosessorin muokattu kopio. Jotta lastuamissyvyys lukisi aiemmat lastuamiset, käytä LinuxCNC:tä G61-radanohjauksella tai postprosessoria, joka ei kirjoita pyöristyskäskyä.
  - Postprosessori tai sen asetukset, jotka valitaan vasta postprosessoria ajettaessa (komentosarjan `cam.post` tai komentorivin `--cps` ja `--post-option`), tarkistetaan silloin. Jos ne pyöristävät rataa ja lastuamissyvyys on lukenut aiempia lastuamisia, postprosessorin ajo hylätään ja viestissä mainitaan lastuamissyvyys. Valitse kyseinen postprosessori ja nämä valinnat asetukselle ja generoi lastuamissyvyys uudelleen: silloin se ajaa myös tämän tyhjän tilan syöttönopeudella.
  - Mitään, mikä on lastuttu ennen työkappaleen nollapisteen asettavaa kosketusjärjestelmän mittausta, ei lueta: mittaus siirtää koordinaatistoa. Vaimennettua kosketusjärjestelmän mittausta ei postprosessoida, eikä se siirrä mitään.
  - Työkalun pituuskorjausten ja kulutuskorjausten sekä ohjauksen omien asetustensa mukaan tekemän tasoituksen oletetaan olevan käyttäjän asettamia, kuten kaikissa muissakin työvaiheissa. Jos ohjaus tasoittaa oletuksena (esimerkiksi Haas, jossa G187 on oletuksena päällä, tai Fanuc, jonka AI-muodonohjaus (AI contour control) asetetaan parametrilla), kytke tasoitus pois tai älä käytä lastuamissyvyyttä aiempien työvaiheiden jälkeen.
  - Tyhjää tilaa, joka on syvemmällä kuin pallon lastu-urat ulottuvat, ei ohiteta.
  - Kun aiempi työvaihe muuttuu, siirtyy ohjelmassa tai vaimennetaan, tai kun postprosessori, sen asetukset tai **Smoothing** muuttuvat, lastuamissyvyys vanhenee: generoi se uudelleen.
  - Jos aiemmat työvaiheet eivät jättäneet mitään lastuttavaa, lastuamissyvyys suunnitellaan kuin ne eivät olisi lastunneet mitään, ja Notes-kohta kertoo tästä.
- Siirtymäsylinteriä ja varmuussylinteriä nostetaan tarvittaessa, jotta pallo väistää aihion. Notes-kohta kertoo, milloin niitä on nostettu.
- **Max passes** rajoittaa tasojen määrää. Aihio, joka vaatii useampia tasoja, hylätään, eikä sitä koskaan lastuta harvemmilla tasoilla. Sen voi asettaa vain yhdessä lastuamissyvyyden kanssa: kun lastuamissyvyys palautetaan yhteen työstökertaan, asetus tyhjenee.
- Notes-kohta ilmoittaa lastuamissyvyyden, tasot ja niiden sylinterit, kullakin tasolla ohitetut liikkeet sekä mahdolliset pois jätetyt tasot.
- Tyhjä arvo antaa saman ohjelman kuin ennenkin, eikä projektitiedostoon kirjoiteta näitä avaimia. MCP:n kautta aseta `stepdown` ja `max_passes` kutsun `add_operation` tai `edit_operation` kohdassa `params`.
- **Spiraalisiirtymätyylillä** jokainen taso on koko spiraali, joka pidetään tason sylinterin ulkopuolella, eikä työkalu nouse tason sisällä. Viimeinen taso on itse silitysspiraali. Kahden tason välissä työkalu poistuu varmuussylinterille, indeksoi ja tekee sisäänpiston sisäänpistosyötöllä.
  - Tyhjä tila ohitetaan vain ennen tason ensimmäistä lastuamista ja sen viimeisen lastuamisen jälkeen. Niiden välissä työkalu pysyy alhaalla lastuamissyötöllä, myös siellä, missä ylempi taso on jo silittänyt alueen. Notes-kohta ilmoittaa, kuinka monta liikettä ja kuinka monta millimetriä kullakin tasolla ajetaan syötöllä, vaikka aihiota ei ole jäljellä.
  - **Lift** ohittaa tämän tyhjän tilan, mutta se tekee vetäytymisen ja sisäänpiston jokaisessa välissä. Pyöreässä tangossa pyöreän aihion sisällä ohitettavaa on vähän tai ei lainkaan, ja spiraali antaa lyhyemmän ohjelman. Kun pyöreässä aihiossa on soikio tai tasopinta, syvät tasot lastuavat vain osan jokaisesta kierroksesta, ja spiraali kulkee syötöllä muun osan ympäri.
  - Jokainen taso pyörittää kiertoakselia samaan suuntaan, joten akselin kulma kasvaa jatkuvasti tasolta toiselle.
  - Kun spiraali sukeltaa säteen suunnassa seinää pitkin alas, esimerkiksi rengasuraan, jokainen taso sukeltaa samassa kohdassa syvemmälle kuin sen yläpuolinen taso, ja syvemmällä oleva pallo pyyhkäisee leveämmän kulman. Siellä pallon sivu voi kohdata enemmän kuin yhden lastuamissyvyyden verran aihiota ohuena siivuna seinän vierellä, ja sen keskiosa hieman enemmän. Kun 3 mm ura lastuttiin 2.5 mm pallolla 1 mm lastuamissyvyydellä, mittasimme tyylillä **Spiral** enintään 1.06 mm keskiosassa ja 2.56 mm sivulla sekä tyylillä **Spiral lap** 1.13 mm ja 2.68 mm. Jokainen sukeltava taso antaa varoituksen: työvaiheessa näkyy **Review**, sen sivu ja Issues-luettelo mainitsevat tason, eikä postprosessorin ajoa estetä. Varoitus lukee vain työstöradan, ei sukelluksen vieressä olevaa aihiota, joten se on varovainen: se voi mainita tason, jonka sivulla kuorma pysyy yhden lastuamissyvyyden sisällä. Käytä tyyliä **Lift**, kun tällä kuormituksella on merkitystä: sen työstökerrat eivät sukella.
- Lastuamissyvyys tarvitsee työkappaleen kiinnityksen aihion. Lastuamissyvyys, joka ei ole suurempi kuin 0, Max passes -arvo, joka on alle 1, tai Max passes -arvo ilman lastuamissyvyyttä hylätään, kun otat sen käyttöön tai avaat tiedoston.

**Lastuamissyvyyden rajoitukset.**

- Tasot lastuavat vain kaistan. Aihio sellaisen kaistan vieressä, joka ei kierrä koko kappaletta, jää täyteen korkeuteen. Syvän tason työkalun varsi tai työkalunpidin voi osua tähän seinään. Verify ilmoittaa silloin työkalun varren tai työkalunpitimen osumasta ja estää postprosessorin ajon. Käytä kaistaa, joka kattaa aihion, tai pidempää lastu-uraa, tai rouhi loput ensin.
- Lastuamissyvyys rajoittaa kunkin tason säteissuuntaisen syvyyden. Seinällä, joka on kalteva työstökerran poikkisuunnassa, pallo lastuaa myös sivusuunnassa, kuten millä tahansa silitystyöstökerralla. Lastuamiskuormaa ei tarkisteta.
- Ennakkokulma tai sivukallistus, jota silitystyöstökerta ei pysty todentamaan, hylätään jokaisella tasolla, ja viestissä se mainitaan nimeltä.

**Link style.** **Lift**, joka on oletus, tekee jokaisella työstökerralla vetäytymisen siirtymäsylinterille ja siirtyy sivulle. **Spiral** pitää työkalun lastuamassa. Täydellä kaistalla, jossa molemmat reunat ovat suljettuja silmukoita, jotka kohtaavat sivuttaissiirron sisällä, kaista on yksi jatkuva spiraali: se aloittaa ensimmäiseltä reunalta, kiertää vain yhteen suuntaan, etenee yhden sivuttaissiirron kierrosta kohti ja poistuu toiselta reunalta. Saumaa, siirtymäliikettä tai kiertoa pitkää reittiä ympäri ei ole, joten saumaan ei jää lastuamatonta suikaletta. Avoimella reunaparilla **Spiral** siirtyy rampilla kaistan pinnan poikki yhden sivuttaissiirron jokaisella kierroksella; jos pinnan perusteella ylitystä ei voida osoittaa turvalliseksi, sen tilalla on **Lift**-hyppy. **Spiral lap** säilyttää tämän kierros ja ramppi -kuvion myös täydellä kaistalla. Kun kaista kääntyy C-akselilla, jonka liikealue on rajallinen, molemmat spiraalityylit hylätään ja ilmoitus mainitsee ne nimeltä: niissä ei ole vetäytymissiirtymää, jonka kohdalla C-akselin voisi kiertää takaisin. Käytä silloin **Lift**-tyyliä tai konetta, jonka C-akseli pyörii rajattomasti.

**Tangential lead.** Lead in / Lead out -välilehdellä on sama lähestymis- ja poistumisliike kuin Rotary Guided -toiminnossa. Kun se on käytössä, työkalu ei enää tee sisäänpistoa suoraan alas kunkin työstökerran alkuun eikä nouse suoraan ylös sen lopusta, jolloin jäljet jäisivät valmiille kaistalle. Se tulee sisään annetun säteen mukaista puoliympyrää pitkin, joka kohtaa työstökerran sen suuntaisena, ja poistuu peilatun puoliympyrän kautta. Ympyrä on työstökerran ja akselilta lähtevän säteen määräämässä tasossa, ja työkalu säilyttää asentonsa koko liikkeen ajan: kiertoakseli ei käänny lähestymisen tai poistumisliikkeen aikana. Jos käytössä on ennakko- tai jättökulma tai sivuttaissiirtymä, lähestymis- ja poistumisliike säilyttää myös sen asennon. Lähestymis- ja poistumisliikettä käytetään aina, kun työkalu nousee irti: ensimmäiselle työstökerralle tultaessa, työstökertojen välillä **Lift**-siirtymällä, kaistojen välillä ja viimeiseltä työstökerralta poistuttaessa. Lastuamassa pysyvä **Spiral**-siirtymä ei saa lähestymis- eikä poistumisliikettä: spiraali saa yhden lähestymisen alkuunsa ja yhden poistumisliikkeen loppuunsa. Jos **Spiral**-siirtymän tilalle tulee **Lift**-hyppy, kyseinen hyppy saa lähestymis- ja poistumisliikkeen. Jokainen lähestymis- ja poistumisliike tarkistetaan ennen kuin se kirjoitetaan, kuten Rotary Guided -toiminnossa: sen on pysyttävä vetäytymissäteen (tai varmuussäteen) alapuolella, eikä mikään työkalun osa - pallo, lastu-ura, varsi ja työkalunpidin, kukin omalla halkaisijallaan ja omalla tasaisella päällään - saa koskettaa kappaletta missään kohdassa sisäänpistoa tai nostoa, puoliympyrää tai kallistetun työkalun kääntymistä ilmassa. Lähestymis- ja poistumisliikkeet tarkistetaan mallia vasten, ei aihiota vasten. Tarkistuksen läpäisemätön liike jätetään pois: kyseinen työstökerta säilyttää sisäänpistonsa tai nostonsa, ja huomautukset nimeävät työstökerran (kaistan 1 työstökerta 3) ja syyn. Viimeinen huomautus kertoo kirjoitettujen lähestymis- ja poistumisliikkeiden määrän. Säde, joka ei ole suurempi kuin 0, hylätään, ja ilmoitus mainitsee sen nimeltä. Lähestymis- ja poistumisliikettä ei voi vielä yhdistää asetukseen **Stepdown** tai asetukseen **Stock to leave**, kun sen arvo on suurempi kuin 0: kumpikin hylätään ja mainitaan ilmoituksessa nimeltä ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), koska lastuamissyvyystason lähestymis- ja poistumisliikettä ei vielä tarkisteta ylemmän tason jättämää materiaalia vasten, eikä työvaran kanssa tehtävää liikettä ole vielä osoitettu turvalliseksi alusta loppuun koko työvaiheen läpi. Ota lähestymis- ja poistumisliike pois käytöstä näillä työstökerroilla.

**Yleiset hylkäysilmoitukset:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band"; "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface"; "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it"; "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (tasapäinen tai nurkkapyöristetty työkalu Y:n ympäri pyörivällä kappaleella, kun työkalun kääntö kiertäisi akselin `B` 180 asteen yli); "Rotary Flow: a stepdown needs the setup's stock ..."; "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty".

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Näkymä työstökerroista, jotka kulkevat sorvatun tangon pituussuunnassa ja taipuvat kukin niitä ohjaavan valitun ohjausreunan mukaisesti.](../../../operation-paths.svg#RotaryGuided)

**Käyttökohde:** kierretyn tai uritetun kappaleen silitys jatkuvalla 4-akselisella kiertoakselilla, kuten kierukkaporan aihion, kierretyn tangon tai nousultaan muuttuvan ruuvin, työstökerroilla, jotka kulkevat kappaleen pituussuunnassa. Jokainen työstökerta seuraa valittujen ohjainten kierrettä, joten työkalu lastuaa lastu-urien suuntaisesti eikä niiden poikki. Valitse se, kun Rotary Parallel -toiminnon suorat työstökerrat ylittävät kierteen huonossa kulmassa tai kun kierteen kätisyys vaihtuu kappaleen matkalla.

**Valinnat:** yksi tai useampi reunaketju Geometry-välilehdellä: ohjaimet. Ohjain on reuna, joka kulkee kappaleen pituussuunnassa, akselin suunnassa vain yhteen suuntaan, siihen suuntaan, johon työstökerrat etenevät: lastu-uran reuna, taite tai sauma tankoa pitkin. Älä valitse päätysilmukkaa tai kappaleen ympäri kiertävää reunusta. Rotary Flow käyttää niitä kaistansa sivuina, mutta ohjain ei voi olla sellainen: se kääntyy takaisin akselin suunnassa, ja Rotary Guided hylkää sen ja mainitsee sen nimeltä. Geometry-välilehden Selection-ryhmän ensimmäinen rivi kertoo tämän, ja sen osoitinvihje antaa koko säännön.

Ketjut, joilla on yhteinen pää, yhdistyvät yhdeksi ohjaimeksi, ja Geometry-välilehti nimeää ne **Guide 1**, **Guide 2** ja niin edelleen: Ctrl+napsautus (macOS-järjestelmässä Cmd+napsautus) lisää sauman seuraavan osan. Pintaa tai pistettä ei hyväksytä. STEP-mallin tangentiaalisen sauman (jossa pyöristys kohtaa seinän) voi valita vain, kun mallissa on B-rep-pintataulukko. Jos sauma ei korostu, tuo malli uudelleen.

**Ohjaimet ohjaavat, ne eivät rajaa.** Toisin kuin Rotary Flow -toiminnossa, ohjaimet eivät merkitse alueen reunoja. Työstökerrat kattavat koko kappaleen koko ympärysmitalta ja päästä päähän akselin suunnassa. Kahden ohjaimen välissä kunkin työstökerran kierre muuttuu liukuvasti ohjaimesta seuraavaan. Jos haluat koneistaa vain osan pituudesta, määritä **Axial window**.

- Jokainen työstökerta kulkee akselin suunnassa samaan suuntaan ja lastuaa samalla tavalla myötäjyrsintänä (tai vastajyrsintänä). Työstökertojen välillä työkalu tekee vetäytymisen vetäytymissäteelle (tai varmuussäteelle) ja palaa aloituspuolelle.
- Missä kierteen kätisyys vaihtuu, työstökerrat seuraavat sitä ja A-akseli vaihtaa siinä suuntaa; huomautukset kertovat, missä kohdassa akselin suunnassa.
- Akselin suunnassa takaisin kääntyvä ohjain (esimerkiksi päätysilmukka) hylätään, ja ilmoitus mainitsee sen nimeltä: työstökerta ei voi seurata sitä päästä päähän. Myös ohjain, joka on akselin suunnassa lyhyempi kuin yksi pallon halkaisija (akseliin nähden kohtisuoran päädyn reunus ei ulotu lainkaan akselin suunnassa), hylätään. Molemmat hylkäysilmoitukset kertovat, mitä on valittava sen sijaan.

**Rotation axis.** Kuten Rotary Flow -toiminnossa: työvaiheen oma määritetty akseli, muutoin koneen kiertoakseli nollapisteen siirron kautta, muutoin malliin sovitettu akseli. **Lateral shift** vaatii määritetyn akselin.

**Pidä lastuaminen poissa työkalun kärjestä.** Sama rivi kuin [Rotary Flow](#rotary-flow) -työvaiheessa, mutta **Tilt the tool** on pois käytöstä: tässä tyypissä ei vielä ole työkalun kallistusta, ja projektin ilmoittama ennakko- tai sivukallistus hylätään generoinnissa (valinnassa lukee silloin Tilt, ja sen rivit ovat auki, jotta ne voidaan asettaa arvoon 0). **Shift the tool** avaa rivin **Lateral shift**.

**Do not touch.** Valitse Geometry-välilehden kohdasta **Boundary** toiminto **Pick protected**, valitse pinnat tai reunaketjut, joista työkalun on pysyttävä erossa (viimeistelty pinta, peruspinta, kiinnitetty pää), valitse **Done**, aseta **Clearance** ja paina **Apply**. Työstökerta, joka toisi pallon, lastu-urat tai varren varmuusetäisyyttä lähemmäs suojattua kohdetta, pysähtyy ennen sitä, tekee vetäytymisen vetäytymissäteelle ja alkaa uudelleen kohteen jälkeen. Huomautukset nimeävät jokaisen suojatun kohteen ja kertovat, kuinka monta jaksoa pysähtyi sen kohdalle. Myös kohteen yli kulkeva siirtymä tarkistetaan: jos vetäytymissäde on niin pieni, että nosto, siirto poikki tai sisäänpisto tulee varmuusetäisyyttä lähemmäs, työvaihe hylätään ilmoituksella "raise the retract"; suurenna arvoa **Retract** (ja **Clearance**) tai pienennä varmuusetäisyyttä. Sen jälkeen jokainen liike tarkistetaan suojattuja kohteita vasten koko työkalulla, työkalunpidin mukaan lukien; yhä liian lähelle tuleva liike hylätään, ilmoitus mainitsee sen nimeltä, eikä sitä voi ajaa postprosessorin läpi. Pyörimisakseli ja ohjaimet lukevat edelleen koko mallin. Kun käytössä on **Stock to leave**, työkalu pysyy suojatusta kohteesta varmuusetäisyyden ja jätettävän materiaalin verran erossa, kuten muissakin toimintotyypeissä. Rotary Parallel toimii samalla tavalla.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuussäde | 25 aihion yläpinnan yläpuolella, luetaan pallon keskipisteen säteenä akselin ympäri; se näkyy [lieriönä](#height-cylinders-of-the-rotary-kinds) |
| Korkeudet | Vetäytymissäde | pois: siirtymät varmuussäteellä |
| Työstökerrat | Pyörimisakseli | koneen mukaan |
| Työstökerrat | Pidä lastuaminen poissa työkalun kärjestä | Off; Shift the tool avaa rivin **Lateral shift** (0). Tilt the tool -valintaa ei voi valita: tässä tyypissä ei vielä ole työkalun kallistusta |
| Työstökerrat | Jätettävä materiaali | 0: pallo kulkee kappaleen pintaa pitkin (kuten [Rotary Flow -toiminnossa](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Työstökerrat | Lastuamissyvyys (säteittäinen) | Yksi työstökerta: koko syvyys yhdellä tasolla (katso [Rotary Guided -toiminnon lastuamissyvyys](#stepdown-on-rotary-guided)) |
| Työstökerrat | Työstökertojen enimmäismäärä | Ei ylärajaa; näkyy, kun lastuamissyvyys on asetettu |
| Työstökerrat | Sivuttaissiirto | Auto: harjannelain mukaan; annettu arvo on suurin etäisyys vierekkäisten työstökertojen pallon keskipisteiden välillä jokaisessa kohdassa akselin suunnassa (työstökerrat on sijoitettu epätasaisin välein) |
| Työstökerrat | Harjanteen korkeus | 0.05: sallittu harjanne työstökertojen välillä |
| Työstökerrat | Aksiaalinen ikkuna | pois: koko kappale akselin suunnassa; alku- ja loppuarvo yksikössä mm akselin suunnassa nollapisteen siirron koordinaatiston alkupisteestä |
| Lähestyminen / Poistumisliike | Tangentiaalinen lähestyminen ja poistuminen | pois: säteittäinen sisäänpisto kullekin työstökerralle ja säteittäinen nosto siltä pois; päällä: säde millimetreinä (2, kun kytketään päälle) |
| Syötöt | Syöttö / sisäänpistosyöttö / myötäjyrsiminen | 1200 / 300 / käytössä |

**Työkalu.** Pallojyrsin, tasapäinen varsijyrsin tai nurkkapyöristetty jyrsin. Tasapäinen varsijyrsin ja nurkkapyöristetty jyrsin seuraavat pallon työstökertoja niin, että jokaista pistettä siirretään ulospäin säteen suunnassa, kunnes todellinen terä (sen tasainen otsapinta, reuna tai nurkka) lepää kappaleen päällä. Jokainen liike kahden tällaisen pisteen välillä tarkistetaan todellisella terällä ja jaetaan tarvittaessa lyhyempiin osiin. Kun työstökerta ylittää tasaisen kohdan kiertoakselin pysyessä paikallaan, samalla suoralla olevat osat yhdistetään uudelleen, joten työstökerta pysyy yhtenä pitkänä liikkeenä. Nurkkapyöristetty työkalu, jonka kierukkauran pituus on pienempi kuin sen kulman pyöristyssäde, hylätään ja mainitaan nimeltä: tarkistus ei pysty lukemaan tällaisen työkalun nurkkaa kääntyvällä työstökerralla.

> Ohjelmaa, jossa on tasapäinen varsijyrsin tai nurkkapyöristetty työkalu, **ei voi vielä ajaa postprosessorin läpi**. Tarkistus löytää todellisen jyrsimen aiheuttaman ylileikkauksen, mutta se ei mittaa materiaalia, jonka jyrsin jättää, joten postprosessoriajo hylätään. Käytä pallojyrsintä kappaleeseen, jonka haluat lastuta.

Tasapäisellä varsijyrsimellä tai nurkkapyöristetyllä työkalulla työvaihe hylkää seuraavat ja mainitsee hylätyn kohdan nimeltä:

- sivusiirtymä;
- jätettävä materiaali;
- lastuamissyvyys tai työstökertojen enimmäismäärä;
- tangentiaalinen sisään-/ulosajoliike;
- **Do not touch** -kohteet;
- aihio, joka jatkuu mallin jommankumman pään ohi, ellei aksiaalinen ikkuna pääty vähintään työkalun halkaisijan ja toleranssin summan verran ennen kyseistä päätä;
- ennakko- tai sivukallistuskulma (hylätään kaikilla työkaluilla tässä toimintotyypissä).

Työkalu on akselilta lähtevän säteen suunnassa. Ennakko- ja sivukallistus eivät ole vielä käytettävissä tässä toimintotyypissä; projekti, jossa ne on määritetty, hylätään ja ne mainitaan nimeltä, ja Passes-välilehti näyttää tällöin nämä kaksi kulmaa, jotta voit asettaa ne arvoon 0.

**Tangentiaalinen sisään-/ulosajoliike.** Kun sisään-/ulosajoliike on käytössä, työkalu ei enää pistä suoraan alas jokaisen työstökerran alkuun eikä nouse suoraan ylös sen lopusta, missä nämä jäljet jäisivät viimeisteltyyn pintaan. Se tulee sisään annetun säteen mukaista puoliympyrää pitkin, joka kohtaa työstökerran sen suuntaisesti liikkuen, ja poistuu peilikuvana olevaa puoliympyrää pitkin. Ympyrä on työstökerran ja akselilta lähtevän säteen määrittämässä tasossa, joten se nousee irti kappaleesta samoin kuin pisto, ja työkalu säilyttää asentonsa koko sen ajan: kiertoakseli ei käänny sisään-/ulosajoliikkeen aikana. Sisään-/ulosajoliikettä käytetään aina, kun työkalu nousee irti: ensimmäiselle työstökerralle tultaessa, työstökertojen välillä, kohdassa, jossa ilmaväli katkaisee työstökerran, ja viimeiseltä työstökerralta poistuttaessa. Jokainen sisään-/ulosajoliike tarkistetaan ennen sen kirjoittamista: sen on pysyttävä vetäytymissäteen (tai varmuussäteen) alapuolella, eikä mikään työkalun osa - pallo, lastu-ura, työkalun varsi ja työkalunpidin, kukin omalla halkaisijallaan ja omalla tasaisella päällään, kasvatettuna joka suuntaan mahdollisella jätettävällä työvaralla (myös tasainen pää) - saa koskea kappaleeseen missään kohdassa piston tai noston, puoliympyrän tai kallistetun työkalun ilmassa tapahtuvan kääntymisen aikana. Sisään-/ulosajoliikkeet tarkistetaan mallia vasten, ei aihiota vasten: sisään-/ulosajoliike väliin, jossa on vielä materiaalia, ajetaan syöttöarvolla sen läpi, kuten pistokin ajettaisiin. Tarkistuksessa hylätty sisään-/ulosajoliike jätetään pois: kyseinen työstökerta säilyttää pistonsa tai nostonsa, ja huomautuksissa nimetään työstökerta ja syy. Viimeinen huomautus kertoo kirjoitettujen sisään-/ulosajoliikkeiden määrän. Säde, joka ei ole suurempi kuin 0, hylätään ja mainitaan nimeltä.

<a id="stepdown-on-rotary-guided"></a>

### Lastuamissyvyys kiertoakselin Rotary Guided -toiminnossa

Passes-välilehden asetus **Stepdown (radial)** (mm, oletuksena tyhjä) rouhii kappaleen kerroksittain samoilla ohjatuilla työstökerroilla, jotka viimeistelevät sen. Kerrokset noudattavat samaa sääntöä kuin [lastuamissyvyys kiertoakselin Rotary Flow -toiminnossa](#stepdown-on-rotary-flow):

- Ensimmäinen kerros pitää työstökerrat sellaisen lieriön ulkopuolella, joka on yhden lastuamissyvyyden verran asetuksen aihion ulkosäteen sisäpuolella; jokainen seuraava kerros pitää ne yhden lastuamissyvyyden verran syvemmällä. Viimeinen kerros on itse silitystyöstökerta, toiminnon omalla **Stock to leave** -arvolla (tai kappaleen pinnalla, kun arvo on 0). Näin mikään kerros ei lastua säteen suunnassa mitattuna enempää kuin yhden lastuamissyvyyden verran yläpuolisen kerroksen alapuolelta.
- **Tyhjät kohdat ohitetaan.** Työstökerran osuutta, joka on aihion ulkopuolella tai jonka yläpuolinen kerros on jo lastunnut, ei ajeta syöttöarvolla. Jokainen työstökerta lastutaan niillä väleillä, joilla on lastuttavaa materiaalia. Kahden välin välissä työkalun vetäytyminen tapahtuu säteen suunnassa siirtymälieriölle, minkä jälkeen se indeksoi ja tekee piston seuraavaa sädettä pitkin, kuten kahden työstökerran välillä. Kerros, joka ei lastua mitään, jätetään pois, ja huomautuksissa kerrotaan siitä. Tämä versio tulkitsee aihioksi asetuksen aihiota ympäröivän lieriön, ei aihiota, josta aiemmat toiminnot ovat jo poistaneet materiaalia.
- Jokainen kerros tarkistetaan kappaletta vasten, jota on kasvatettu jätettävällä työvaralla, ja koko ohjelma tarkistetaan vielä uudelleen todellisella pallojyrsimellä kappaletta vasten. Verify poistaa materiaalia liike kerrallaan, joten kunkin kerroksen työkalun varsi ja työkalunpidin tarkistetaan sitä aihiota vasten, jonka edeltävät kerrokset ovat jättäneet.
- **Do not touch** toimii jokaisessa kerroksessa samoin kuin silitystyöstökerralla: jokainen kerros pysähtyy ennen suojattua kohdetta ja jatkuu sen jälkeen, ja jokainen siirtymä ja jokainen kerrosten välinen liitos tarkistetaan kohteita vasten. Kerros, jolle suojatut kohteet eivät jätä mitään lastuttavaa, jätetään pois, ja huomautuksissa kerrotaan siitä.
- Siirtymäsylinteriä ja varmuussylinteriä nostetaan tarvittaessa, jotta pallo väistää aihion. Notes-kohta kertoo, milloin niitä on nostettu.
- **Max passes** rajoittaa tasojen määrää. Aihio, joka vaatii useampia tasoja, hylätään, eikä sitä koskaan lastuta harvemmilla tasoilla. Sen voi asettaa vain yhdessä lastuamissyvyyden kanssa: kun lastuamissyvyys palautetaan yhteen työstökertaan, asetus tyhjenee.
- Notes-kentässä ilmoitetaan lastuamissyvyys, kerrokset ja niiden lieriöt sekä mahdolliset pois jätetyt kerrokset.
- Tyhjä arvo antaa saman ohjelman kuin ennenkin, eikä projektitiedostoon kirjoiteta näitä avaimia. MCP:n kautta aseta `stepdown` ja `max_passes` kutsun `add_operation` tai `edit_operation` kohdassa `params`.
- Lastuamissyvyys edellyttää asetuksen aihiota ja keskeltä lastuavaa pallojyrsintä: jokaiselle välille tullaan säteen suuntaisella pistolla materiaaliin, jonka yläpuolinen kerros on jättänyt. **Lateral shift** toimii lastuamissyvyyden kanssa; ennakko- ja sivukallistus hylätään edelleen tässä toimintotyypissä, käytettiinpa lastuamissyvyyttä tai ei.
- Lastuamissyvyys, kun **Tangential lead** on käytössä, hylätään ja mainitaan nimeltä. Sisään-/ulosajoliike tarkistetaan kappaletta vasten, ei yläpuolisten kerrosten jättämää aihiota vasten, ja sen kaari ulottuu välin alkukohdan ohi: kappaleen pään takana siellä on materiaalia, jota mikään kerros ei ole lastunnut. Poista sisään-/ulosajoliike käytöstä rouhintakerroksilta; silitystyöstökerta ilman lastuamissyvyyttä voi säilyttää sen. Lastuamissyvyys, joka ei ole suurempi kuin 0, Max passes -arvo, joka on alle 1, tai Max passes -arvo ilman lastuamissyvyyttä hylätään, kun otat sen käyttöön tai avaat tiedoston.

**Yleiset hylkäykset:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided koneistaa valitut reunaketjut: valitse ne Geometry-osiossa); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (tarvitaan pallojyrsin, tasapäinen varsijyrsin tai nurkkapyöristetty työkalu); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (nurkkapyöristetyn työkalun kierukkauran pituus on pienempi kuin kulman pyöristyssäde: käytä työkalua, jonka lastu-ura kattaa koko nurkan); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (jätettävää työvaraa ei ole vielä todennettu tasapäiselle tai nurkkapyöristetylle työkalulle); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (ohjausketju kääntyy takaisin akselin suunnassa; valitse reuna, joka kulkee kappaletta pitkin työstökerran suunnassa); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (ohjausketju on akselin suunnassa lyhyempi kuin pallon halkaisija; valitse pidempi ohjain); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (ohjausketjut ovat ristiriidassa aksiaalisessa kohdassa; valitse yhtä lastu-uraa seuraavat ohjaimet tai eri kohdissa olevat ohjaimet); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (pallo ylittäisi pyörimisakselin; käytä pienempää palloa); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (sivusiirtymä edellyttää määritettyä pyörimisakselia); "Rotary Guided: a stepdown needs the setup's stock ..." (lastuamissyvyys edellyttää asetuksen aihiota); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (jokaiselle välille tullaan säteen suuntaisella pistolla; tämä pallojyrsin ei lastua keskeltä); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (poista tangentiaalinen sisään-/ulosajoliike käytöstä tai jätä lastuamissyvyys tyhjäksi); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (tasoja tarvitaan enemmän kuin enimmäismäärä sallii; suurenna enimmäismäärää tai lastuamissyvyyttä); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes rajoittaa lastuamissyvyyden kerroksia; aseta lastuamissyvyys tai tyhjennä max_passes). Koneessa, jonka kiertoakselin liikealue on rajallinen, liikealueen yli kääntyvä työstökerta hylätään, ja postprosessorin ajo estetään niin, että kohde mainitaan nimeltä.

## Multi-Axis Rough

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Näkymä rouhintakerroksista, joissa työkalujen akselit kallistuvat seinien lähellä.](../../../operation-paths.svg#MultiAxisRough)

**Käyttötarkoitus:** 3D Pocket -taskutoiminnon kerroksittainen rouhinta, liike liikkeeltä samana, niin että kara asetetaan kallistettuun asentoon siellä, missä seinä tai nurkka sitä vaatii, ja pidetään pystyssä siellä, missä pohja ei sitä edellytä. Valitse se 3D Pocket -toiminnon sijaan, kun työkalun varsi tai työkalunpidin osuisi syvään seinään pystyasennossa.

**Valinnat:** ei mitään; se rouhii koko mallin ympäriltä. Kuten koko mallin [3D Pocket -taskutoiminto](@/guide/operations/operations-3d.md#3d-pocket), se tyhjentää aihion ääriviivaan asti, myös kaukana siluetista olevan materiaalin, ja jatkuu avoimien lovien suiden yli jättämättä työkalun säteen mukaista harjannetta. Muut kappaleet pysyvät suojattuina samoilla tarkistuksilla.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Lastuamissyvyys | 5 |
| Työstökerrat | Sivuttaissiirto / jätettävä työvara | 3 / 0 |
| Työstökerrat | Strategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Työstökerrat | Ennakkokulma / sivukallistus / suurin kallistus | 0 / 0 / 90 |
| Työstökerrat | Vältä työkalun varren törmäykset | pois |
| Työstökerrat | Toleranssi | 0.05 (verifioinnin toleranssivara) |
| Lähestyminen / Poistumisliike | Sisäänajo | Sisäänpisto |

Sen hylkäykset ovat samat kuin 3D Pocket -taskutoiminnossa, ja lisäksi tulevat edellä kuvatut asentotarkistukset.

<a id="multi-axis-deburr"></a>

## Multi-Axis Deburr

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Leikkauskuva reunan rikkomiseen kallistetusta viistetyökalusta, jonka yksi kylki on viisteen tasossa.](../../../operation-paths.svg#MultiAxisDeburr)

**Käyttötarkoitus:** [Deburr-jäysteenpoiston](@/guide/operations/operations-3d.md#deburr) mukainen reunan rikkominen niin, että työkaluakseli on kallistettu kunkin reunaviisteen mukaan. Kartion yksi kylki on viisteen tasossa, joten myös reunat, joihin pystysuora kartio ei ulotu, saavat samanlaisen reunaviisteen.

**Valinnat:** ei mitään; kuten jäysteenpoisto, se etsii mallin paljaat särmät samoilla särmäsuodattimilla ja samalla viisteen koolla. Aihion täytyy olla itse lähdemalli. Asetuksessa voi olla muita kappaleita. Jokainen liike tarkistetaan niitä vasten omalla kallistuksellaan ja myös kallistuksen muuttuessa. Työkalu ei väistä toista kappaletta: rata, joka menee sellaisen sisään, tehdään silti, mutta tarkistus merkitsee sen ja postprosessori hylkää sen. Sama tarkistus ajetaan uudelleen postprosessorissa, joten myös myöhemmin lisäämäsi tai siirtämäsi kappale löydetään.

Työkalua kohti kääntyvä suljettu särmäsilmukka, kuten ikkuna-aukon suu tai taskun reuna, lastutaan koko matkalta ympäri yhtenäisenä. Jokaisessa kulmassa työkalu kääntyy siinä, missä kahden särmän kärkiviivat kohtaavat (jiiri), eikä kärkipisteessä, joten kulma ja kummankin suoran särmän molemmat päät saavat viisteen.

**Työkalu:** viistejyrsin. Muu työkalutyyppi hylätään ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (moniakselikoneistuksen jäysteenpoisto asettaa kartion kyljen viisteelle, joten se tarvitsee viistejyrsimen).

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Viisteen leveys | 0.5 |
| Geometria | Pienin särmäkulma | 40 |
| Geometria | Ulottumattomissa olevat särmät | Ohita huomautuksella (tai Hylkää) |
| Työstökerrat | Akselitila | 5-akselinen kallistus (tai 4-akselinen kiertoakseli, A X-akselin ympäri) |
| Työstökerrat | Ennakkokulma / jättökulma / suurin kallistus | 0 / 0 / 30 |
| Työstökerrat | Työkalun varren ja työkalunpitimen suojaus | Aina päällä |

Kallistuksen yläraja, ennakkokulma ja jättökulma on kukin rajoitettu välille 0–85 astetta, ja 0 on sallittu. Välin ulkopuolinen arvo hylätään, ja viesti ilmoittaa kentän nimen, arvovälin ja arvon, esimerkiksi "max_tilt_deg must be from 0 to 85 degrees (got 86)". Kallistuma eli ennakkokulman ja jättökulman erotus, joka ylittää kallistuksen ylärajan, hylätään, ja viestissä ovat nämä kolme arvoa. MCP:n `list_operation_types` ilmoittaa kolmen kentän arvovälin.

**Ulottuma.** Tässä suurin kallistus mitataan särmän luonnollisesta asennosta, ja ennakkokulman ja jättökulman erotuksen täytyy pysyä sen sisällä. Särmä, jolle ei ole suurimman kallistuksen sisällä esteetöntä asentoa, on ulottumattomissa: **Skip with note** jättää sen pois ja viistää muut, **Refuse** pysäyttää työvaiheen. Kartio, työkalun varsi ja työkalunpidin tarkistetaan kappaletta vasten jokaisessa asennossa. Kun paljaita särmiä on, mutta mikään asento ei ulotu yhteenkään niistä, työvaihe hylätään viestillä "no pose reaches the picked edges" (tai viesti koskee ohjelmoidun ikkunan sisällä olevia paljaita särmiä). Viesti ilmoittaa suurimman kallistuksen, sen ulkopuolelle jäävien segmenttien määrän sekä työkalun varren, työkalunpitimen tai kartion estämien segmenttien määrän, kunkin ensimmäisen kohdan kanssa. Suurenna arvoa **Max tilt**, käytä asetusta Axis5, käytä työkalua, joka ulottuu pidemmälle pitimestään, tai viistä kyseiset särmät toisessa asetuksessa.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
