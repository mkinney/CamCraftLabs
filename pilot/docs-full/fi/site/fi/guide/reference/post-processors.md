+++
title = "Postprosessorin API"
description = ".cps-tiedoston manifesti, koukut, tietueet, apufunktiot ja virheenkorjauksen työnkulku."
weight = 8
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

CamCraftin postprosessori on tavallinen JavaScript-tiedosto, jonka tiedostopääte on `.cps`. Moottori suorittaa sen kerran ja kutsuu sitten sen koukkuja jokaiselle syötetietueelle. Siinä ei ole tuonteja, tiedostojärjestelmän kutsuja eikä yhteyksiä ohjaukseen. Tämän viiteoppaan avulla voit tutkia postprosessoria, joka on ladattu kohdasta **Load post (.cps)**.

Tällä sivulla kuvataan CamCraftin oma muoto. Sen lähteet ovat `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` ja `crates/post/src/post/`. Koodi määrittää nykyisen toiminnan.

## Manifesti

Aseta manifestin arvot ylimmällä tasolla ennen koukkuja. Totuusarvoisten kyvykkyyslippujen on oltava `true`. Aseta lippu vasta, kun postprosessori toteuttaa ja testaa kyseisen toiminnan. Pelkkä ilmoitus ei toteuta ohjauksen tukea.

| Ominaisuus | Arvo ja tarkoitus |
|---|---|
| `description` | Postprosessorin ihmisen luettava nimi, jota käytetään myös hylkäyksissä. |
| `vendor` | Tekijän tai toimittajan teksti. Projektin uudet postprosessorit käyttävät arvoa `"Camcraft"`. |
| `legal` | Juridinen teksti tai alkuperäteksti. |
| `certificationLevel` | Kuvaileva yhteensopivuuden metatieto; se ei sertifioi koneen turvallisuutta. |
| `minimumRevision` | Kuvaileva version metatieto; se ei valitse moottorin semantiikkaa. |
| `extension` | Tulostiedoston pääte, kuten `"nc"`, sovelluksen luomille tiedostonimille. Erillinen komentorivityökalu käyttää sille erikseen annettua tulostiedoston polkua. |
| `setCodePage` | Olemassa olevien postprosessorien käyttämä yhteensopivuuden metatiedon sijoitus; se ei määritä tulosteen merkistökooderia. |
| `capabilities` | Numeerinen maski: 1 jyrsintään, 2 sorvaukseen. Sovellus päättelee sen avulla, mitä karaa postprosessori ohjaa. |
| `serves` | Konetyypin merkkijono tai taulukko: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Sisäänrakennetuilla on myös rekisteritunniste. |
| `programUnits` | Tuetut ohjelman yksiköt, yleensä `"mm inch"` tai `"mm"`. Tuumapyyntö edellyttää arvoa `inch`. |
| `endUnits` | Yksikkösanat, kuten `"G20 G21"` tai `"G700 G710"`; `"note"` tukee niiden sijaan huomautusta. Vaaditaan EndUnits-valintaa varten. |
| `coolantModes` | Lukee arvon `Coolant` ja kirjoittaa koneen valitun jäähdytysnestekoodin. Ilman sitä muut kuin tulvajäähdytystä koskevat pyynnöt hylätään. |
| `afterModes` | Toteuttaa toiminnon `AfterOperation`, mukaan lukien pyydetyt pysäytykset tai kotiasemaan ajot sekä asetuksen vaihdon pysäytykset. |
| `liveTooling` | Toteuttaa säteittäisen työstön pyörivillä työkaluilla karan C-kulmia käyttäen. |
| `partInSpindle` | Kirjoittaa jyrsinkoneella osion, jossa kappale on karassa: aihion `G43 H`, työpöydän aseman nollapisteen siirron ja `M3` tai `M4`, ei työkalunvaihtoa, ja X säteenä. |
| `axisInversion` | Toteuttaa moottorin peilatun X/Y-tietovirran, mukaan lukien kaarien ja korjausten muutokset. Vaaditaan myös WCS-peilauksiin. |
| `probeAxisInversion` | Toteuttaa varmennetun mittauksen peilatuilla koneen akseleilla. |
| `threadHands` | Lukee arvon `SpindleDirection` ja kirjoittaa karan pyörimissuunnan, jota kierteen kätisyys edellyttää. |
| `workOffsetIndex` | Vastaanottaa arvon `WorkOffset` numerona, jonka laskenta alkaa arvosta 1. Ilman sitä siirrot 1–6 saapuvat muodossa `G54`–`G59`. |
| `workOffsetMax` | Suurin tuettu siirron numero; oletus 6. Kelvollinen ilmoitus on kokonaisluku väliltä 1–1000. |
| `failOnWarning` | `true` hylkää koko ohjelman, jos moottori tai skripti ilmoittaa varoituksen. |
| `continuousThreading` | Toteuttaa lastunkatkaisun pistot yhtenä synkronoituna ketjuna. Ohjauksen käyttöohjeen on tuettava synkronointia peräkkäisten lauseiden yli. |
| `taperThreading` | Lukee arvon `TaperThread` ja kierteen arvon `Taper` (halkaisijan muutos pituusyksikköä kohti kierteen suunnassa) ja kirjoittaa kartiokierteen ohjauksen kartiosanoilla (`G32 X Z F`-työstökerrat tai käskyn `G76` sana `R` Fanuc-sorvin postprosessorissa). Ilman sitä kartiokierre hylätään, eikä sitä koskaan ajeta postprosessorilla suorana. |
| `rotariesBeforeTraverse` | `true` ilmoittaa, että skripti kääntää kiertoakselit kunkin osion asentoon turvallisella Z-korkeudella ennen ensimmäistä X/Y-siirtymäliikettä. Ensimmäisen siirtymäliikkeen tarkistus lukee silloin työkappaleen työvaiheen omassa asennossa. Ilman sitä tarkistus lukee jokaisen asennon, johon edellinen ohjelma voi jäädä. Käyttäjän oma skripti, joka ilmoittaa tämän, saa rataan huomautuksen. |
| `uprightReturn` | `true` ilmoittaa, että skripti vetäytyy turvalliselle korkeudelle ja kääntää kiertoakselit nollaan jokaisen kallistettua osiota seuraavan osion alussa ennen sen ensimmäistä X/Y-siirtymäliikettä. Ilman sitä moottori hylkää osion, joka alkaa ilman ilmoitettua kulmaa sellaisen osion jälkeen, joka jätti jonkin kiertoakselin pois nollasta, ja nimeää hylätyn osion ilmoituksessa. |
| `uprightReturnModel` | Konemallin nimi, jolle `uprightReturn` on voimassa, kun skripti kirjoittaa kiertoakselin vain yhdellä konemallilla, esimerkiksi `"FluidNC 4-axis"`. Kaikilla muilla koneilla moottori lukee skriptin sellaisena, joka ei ilmoita arvoa `uprightReturn`. Ilman sitä ilmoitus on voimassa kaikilla koneilla. |
| `traverseAtAxisTop` | `true` ilmoittaa, että skripti suorittaa jokaisessa osiossa työkaluakselin vetäytymisen sen liikealueen yläpäähän, pysähtyy, jotta käyttäjä voi tarkistaa kärjen korkeuden ja X/Y-radan, tekee ensimmäisen X/Y-siirtymäliikkeen tässä yläasennossa ja laskeutuu sitten ohjelmoituun aloituskohtaan aloituspisteen kohdalla olevaa pystylinjaa pitkin. Postprosessoriajon aikana ensimmäisen siirtymäliikkeen tarkistus lukee tällöin varmuusetäisyyden korkeuden aihion yläpintaan ja vain tällä pystylinjalla oleviin kappaleen kiinnitysvälineisiin nähden. Ilman sitä tarkistus lukee varmuusetäisyyden korkeuden jokaiseen asetuksen kappaleen kiinnitysvälineeseen nähden. Tämä ilmoitus hyväksytään vain ohjelmiston mukana toimitetulta postprosessorilta: käyttäjän oma skripti luetaan ilman sitä. Heidenhain Klartext -postprosessori asettaa sen. |
| `manualToolChange` | Luettelo niistä manuaalisen työkalunvaihdon tiloista, joille skripti kirjoittaa pysäytyksen, jotta käyttäjä voi tarkistaa jokaisen työkalunvaihdon, esimerkiksi `["manual-retract-top"]`. Tilat ovat koneen asetuksen `tooling.tool_change` tiloja: `manual` ja `manual-retract-top`. Jos koneelle on ilmoitettu manuaalinen tila, jota skripti ei luettele, moottori hylkää sen ennen kuin yhtäkään koukkua suoritetaan, ja ilmoitus nimeää tilan, postprosessorin ja koneen. Tilan luetteleva skripti voi lisäksi hylätä jokaisen koneen, jolla sen pysäytyssekvenssiä ei ole tarkistettu, koska vetäytyminen ja pysäytys riippuvat koneen parametreista. |
| `trunnionInverseKinematics` | `true` ilmoittaa, että skripti ajaa postprosessorilla simultaanisen 5-akselisen osion työpöytä–työpöytä-tyyppiselle AC-koneelle, jossa ei ole RTCP:tä (`controller.rtcp: false`). Moottori ratkaisee jokaisen lauseen koneen koordinaateiksi `X Y Z A C` (B on 0) ja antaa jokaiselle syöttölauseelle sen käänteisaikasyötön arvona `InverseTimeFeed` (min^-1, G93:a varten; null pikaliikkeessä ja ensimmäisessä paikoituslauseessa). `FeedRate` pysyy yksikössä mm/min. Moottori hylkää seuraavat ja nimeää hylätyn kohteen ilmoituksessa: kaari, kiinteä työkierto, terän sädekorjaus, mittaus-, kierteytys-, poltin- tai suihkutietue, puutteellinen keinupöydän geometria ja ratkaistu asento, joka on ilmoitetun lineaarisen liikealueen ulkopuolella. Ilman sitä skripti saa tietovirran muuttumattomana. |
| `trunnionDatum` | `true` ilmoittaa, että skripti lukee asetuksen keinupöytäkiinnityksen (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, kukin `X Y Z` millimetreinä) ja kirjoittaa osion jokaisen lauseen tästä työkappaleen nollapisteestä. Puuttuva PARAM säilyttää oletusarvonsa: konetiedoston `A.pivot`, kappaleen siirto nolla, nollapiste C-lautasen keskipisteessä. Ilman sitä moottori hylkää osion, joka ilmoittaa yhdenkin näistä kolmesta, ja nimeää hylätyn osion ilmoituksessa. Poikkeus on simultaaninen osio, jonka `trunnionInverseKinematics`-käsittelyvaihe ajaa postprosessorilla. |
| `lineEnding` | `"lf"` (oletus) tai `"crlf"`: jokaisen ohjelmarivin lopetus. Moottori lukee sen koukun `onClose` jälkeen, joten `onOpen` voi asettaa sen ilmoitetusta valinnasta. Muut arvot hylätään, ja ilmoitus nimeää hylätyn arvon. |
| `linearizeArcs` | `true` kirjoittaa jokaisen kaaritietueen suorina jänteinä koukun `onLinear` kautta ohjaukselle, jossa ei ole G2/G3-käskyjä. Jänteen nuolikorkeus on `chordTolerance` (mm, 0.01, kun sitä ei ole ilmoitettu). Moottori lukee molemmat koukun `onOpen` jälkeen; jos `chordTolerance` ei ole positiivinen luku, se hylätään ja ilmoitus nimeää sen. |
| `explains` | `"paren"` tai `"semi"`. Postprosessorin on lisättävä `explain(...)` lauseisiinsa. |
| `commentMax` | Selityskommentin enimmäispituus erottimet mukaan lukien; oletus 60. Sen on oltava kokonaisluku väliltä 8–255, kun Explain on käytössä. |
| `explainWords` | Valinnaiset murrekohtaiset merkitykset: teksti, `""` merkityksen pois jättämiseen tai `{said: "...", takes: "S"}` arvosanan sisällyttämiseen. |
| `explainTool` | `"station-offset"` sorvin työkalusanoille, kuten T0101; muussa tapauksessa käytä yhteistä työkalutulkintaa. |
| `declaredOptions` | Tyypitetyt valinnat, jotka isäntäsovellus näyttää ja jotka hyväksytään komentorivin, MCP:n ja skriptien kautta. Katso alla. |
| `wireEdm` | Toteuttaa lankasahausosiot, mukaan lukien niiden EDM-työstöehdon. |
| `floatingTapping` | Toteuttaa erikseen pyydetyn kierteytyksen kelluvalla pitimellä. Se ei muuta jäykkäkierteytystä kelluvaksi kierteytykseksi. |
| `tapChipBreak` | Kirjoittaa lastua katkaisevan kierteityksen askelsyvyyden (kierteitystyökierto, jossa `Q` on suurempi kuin nolla) työkiertoon, joka pitää karan ja syötön synkronoituina, tai hylkää sen ja mainitsee sen nimeltä. Ilman tätä lastua katkaiseva kierteitys hylätään. Vain Fanuc-postprosessori asettaa tämän: `Q` komennossa `G84` komennon `M29 S` jälkeen, kun sen valinta **Rigid tap M29 before G84** on käytössä. |
| `fineBoring` | Toteuttaa hienoavarrustyökierron mitatulla sivuttaissiirtymällä. |
| `millSpindleReverse` | Toteuttaa M04-komennon vasenkätisesti leikkaavalle jyrsintätyökalulle. |
| `leftHandTapping` | Lukee arvon `TapHand left` ja kirjoittaa vasenkätisen kierteitystyökierron (Haas-postprosessorissa G74 M04-komennon alaisena). Ilman tätä vasenkätinen kierteitys hylätään. |
| `wcsRotation` | Toteuttaa ohjauksessa tehtävän WCS-kierron. Myös koneen on ilmoitettava tukevansa koordinaatiston kiertoa. |
| `toolChangeMacros` | Valinnaiset `{before: "...", after: "..."}` NC-merkkijonot ensimmäisen työkalunvaihdon ja jokaisen eri työkalun numeron ympärille. Toistuvat työkalun numerot kutsuvat silti koukkua. |

Määrittele `workOffsetName(n)`, jos haluat näyttää käyttöliittymässä ohjaimen käyttämän nimen indeksoidulle siirrolle `n`. Se on näyttöä varten oleva apufunktio, ei liikekoukku. Asetus, jossa kappale on karassa, postprosessoi jokaisen osion sen työkalun työpöytäaseman nollapisteen siirrolla, ei asetuksen nollapisteen siirron paikalla. Käännetyn nollapisteen siirron hylkäysilmoitus mainitsee kyseisen asemasanan. NC-simulointi tekee samoin aktiiviselle asetukselle, jossa kappale on karassa: ohjelma, joka ilmoittaa asemasanan, hylätään ja syy nimetään (sana, työpöydän työkalu ja asetus, eikä kutsujan antama alkupiste poista hylkäystä), ja sana, jota mikään käytössä oleva asema ei ilmoita, hylätään ristiriitana, jonka ilmoitus mainitsee asemasanat. Postprosessori sijoittaa tällaisen osion XZ-meridiaanille ja peilaa `+X`-aseman, mitä simuloinnin koordinaatisto ei voi kääntää takaisin. Postprosessoitu G-koodi ei muutu. Käännetty nollapisteen siirto asetuksessa, jossa kappale on karassa, hylätään, ja syy ilmoitetaan: työpöytäaseman osio on kappaleen sijainti työpöydällä olevasta työkalusta nähtynä, eikä siinä ole WCS-kiertoa. Myös NC-simulointi hylkää käännetyn WCS:n, koska se kuvaa vain suorakulmaisesti kohdistetun WCS:n (alkupiste ja akselin etumerkki, ei kiertoa).

Ilmoittamaton `serves` ei salli plasma- eikä EDM-työtä. Muilla koneilla sovellus tarkistaa myös, käyttääkö postprosessori jyrsinnän vai sorvauksen murretta.

Jokaisella `declaredOptions`-merkinnällä on `type` ja sitä vastaava `default`. Tyypit ovat `boolean`, `integer`, `number`, `string` ja `enum`. Valinnaiset kentät ovat `title`, `description`, `group`, `min` ja `max`. Enum-tyyppi tarvitsee ei-tyhjän kentän `choices`: merkkijonoja tai `{id, title}`-objekteja. Esimerkiksi: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprosessori lukee ratkaistun arvon nimellä `postOptions.pauses`. Isäntäsovelluksen valintojen nimet, mukaan lukien `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` ja `BetweenSetups`, ovat varattuja.

## Koukkujen järjestys ja argumentit

Alustus lataa skriptin, tarkistaa valinnat ja tuetut koordinaattimuunnokset ja julkaisee sitten nimet `machine`, `program`, `programTools` ja `postOptions`. Se kutsuu funktiota `onOpen()` kerran. Sen jälkeen tietueet suoritetaan virran järjestyksessä. Taulukko kuvaa tapahtumia eikä vaadi kutsumaan jokaista riviä. `onClose()` suoritetaan kerran viimeisen tietueen jälkeen.

| Tapahtuma | Koukut ja argumentit |
|---|---|
| Ohjelman alku | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. `SpindleSpeed`-parametri kutsuu sen jälkeen funktiota `onSpindleSpeed()` ilman argumentteja. |
| `TOOL` | `onToolChange(number, name)`, mahdollisten työkalunvaihtomakrojen sisällä. |
| Osion rajat | `onSection()` ja `onSectionEnd()`. Osion nimi ei ole argumentti. |
| Liike | Ensin `onCommand(name)`: `Rapid`, `Linear` tai `Circular`; sitten `onRapid()`, `onLinear()` tai `onCircular()`. Sisäänpisto käyttää funktiota `onPlunge()`, jos se on määritelty, muuten funktiota `onLinear()`. |
| Työkierto | `onCommand("Drilling")`, sitten `onCycle()`, `onCyclePoint()`, `onDwell(seconds)`, kun odotusaika on positiivinen, ja `onCycleEnd()`. |
| Varoitus | `onComment(text)`. Se lasketaan silti varoitukseksi, vaikka koukku ei tulostaisi mitään. |
| Korjaus | `onRadiusCompensation(side)`, jossa side on `left`, `right` tai `off`. |
| Kierretyökierron rajat | `onThreadCycle()` ja `onThreadCycleEnd()`. Erikseen kirjoitetut liikkeen työstökerrat seuraavat silti; natiivia työkiertoa käyttävän postprosessorin on suodatettava nämä työstökerrat itse. |
| Kappaleen käsittely | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Mittauspyyntö | `onProbe()`. Tämä on erillään mittausliikkeestä. |
| Mittausliike ja -tulos | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plasman otsikkotietue ja poltin | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Merkintä | `onMark()`: yksi merkki kohtaan, johon viimeisin liiketietue päättyi, sellaisen `PLASMA`-otsikon alla, joka ilmoittaa arvon `MARK<ms>`. `properties.MarkDwell` on aika sekunteina. `properties.MarkHead` on `torch` tai `marker`; arvolle `marker` objekti `machine.markingHead` antaa arvot `dx`, `dy` (mm), `on` ja `off`, tai se on `null`, kun konetiedosto ei ilmoita merkintäpäätä. Moottori hylkää komennon `MARK`, kun skriptissä ei ole funktiota `onMark`, kun mikään otsikko ei ilmoita odotusaikaa tai kun poltin palaa. |
| Plasman THC-lukitus | `onThcOff()` aloittaa korkeudensäädön lukituksen ennen sen ensimmäistä liikettä. `onThcOn()` lopettaa lukituksen sen viimeisen liikkeen jälkeen. Kumpikaan koukku ei ota argumentteja. |
| Plasmapolttimen odotusaika | `onTorchDwell(seconds)`: sytytetty poltin seisoo paikallaan ajan `seconds` (0.001–60) kohdassa, johon viimeisin liiketietue päättyi – kulmasäännön mukainen odotusaika terävässä kulmassa. Moottori hylkää komennon `DWELL`, kun skriptissä ei ole funktiota `onTorchDwell` tai kun mikään poltin ei pala. |
| Plasman nimetty signaali | `onSignalOn()` aloittaa signaalin ennen sen ensimmäistä liikettä. `onSignalOff()` lopettaa sen viimeisen liikkeen jälkeen. Kumpikaan koukku ei ota argumentteja; nimi on kentässä `properties.Signal`. |
| Vesileikkauksen suihku | `onJetOn()` ja `onJetOff()`: suihku avautuu ennen seuraavaa liiketietuetta ja sulkeutuu edellisen jälkeen osion `WATERJET`-otsikon alla. |
| Ohjelman loppu | `onClose()` |

Vain literaali `false` funktiosta `onCommand` suodattaa pois kyseisen liikkeen tai työkierron. Moottori laskee suodatetut tietueet ja näyttää ne jäljityksessä. Suodatettu liike ei siirrä moottorin sijaintia: seuraava tietue alkaa viimeisestä pisteestä, jonka ohjelma kirjoitti. Suodatettu työkierto aloittaa silti seuraavan ketjun reiän kohdalta (X, Y, R). Ohjelma, jossa on suodatettu tietue, on puutteellinen. Sovellus hylkää sen eikä kirjoita tiedostoa; hylkäysilmoitus antaa lukumäärän ja postprosessorin jokaisen `message()`-viestin. Myös `post`-työkalu hylkää sen, ellet anna valintaa `--allow-swallowed`. Elinkaarikoukut, mukaan lukien mittaus- ja poltintapahtumat, ohittavat funktion `onCommand`. Useimmat koukut voivat puuttua, mutta moottori hylkää puuttuvat korjauksen, suojatun mittauksen tai polttimen ohjauksen koukut, kun tällaisia tietueita esiintyy. THC-lukitukset ja nimetyt signaalit vaativat parinsa molemmat koukut sekä sytytetyn polttimen. Muun tukemattoman toiminnan on kutsuttava funktiota `message()` ja ilmoitettava selkeä syy.

## Syötetietueet

`.cnc`-virta alkaa merkinnällä `; HSMW-CNC v1`. Ilman tätä otsikkoa jäsennin hyväksyy vanhan `.cl`-muodon. Geometria käyttää kokonaislukuina ilmaistuja mikrometrejä; syöttöarvot ovat yksikössä mm/min kerrottuna 1000:lla; kiertoakselin sanat ovat asteen tuhannesosina. Koukut saavat millimetrejä, mm/min-arvoja, asteita ja sekunteja. Jäsennin järjestää vanhat työkiertomerkit ohjelman järjestykseen ennen kuin se antaa tietueille indeksit jäljitystä varten.

| Tietue | Sisältö |
|---|---|
| `PARAM name value` | Nimetty arvo; merkkijonot voivat sisältää välilyöntejä. Kirjoittaja käyttää reaaliarvoissa kuutta desimaalia. |
| `WARN text` | Varmennusvaroitus, joka lasketaan ja välitetään funktiolle `onComment`. |
| `TOOL number name` | Kirjaston työkalun numero (numerointi alkaa 1:stä) ja työkalun nimi. |
| `SECTION label` / `ENDSECTION` | Työvaiheen rajat. |
| `Rapid X i Y i Z i` | Pikaliikkeen absoluuttinen päätepiste. |
| `Feed X i Y i Z i F i` | Syöttöliikkeen absoluuttinen päätepiste ja syöttöarvo. |
| `Plunge X i Y i Z i F i` | Sisäänpiston absoluuttinen päätepiste ja syöttöarvo. |
| `Arc CW` tai `Arc CCW`, jonka jälkeen XYZ/F ja kaksi keskipistesanaa | `I J` valitsee XY:n, `I K` valitsee XZ:n, `J K` valitsee YZ:n. Keskipisteet ovat absoluuttisia ominaisuuden nimestä `IJKIncrement` huolimatta. |
| Liikkeen loppuliite `A i B i C i` | Käsketyt työkalun kulmat. Ne määrittävät kärjen sijainnin; ne eivät tarkoita kääntökeskiön korjausta. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Kiinteä työkierto. R on vetäytymiskorkeus, ENTRY sisäänajokorkeus, Q askelsyvyys, P odotusaika millisekunteina, AT ketjun ankkuripiste. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Kytke korjaus päälle tai peruuta se seuraavalla liikkeellä. Ilman WEAR-sanaa sitä seuraava rata on kappaleen ääriviiva; WEAR-sanan (kulutus) kanssa se on jyrsimen keskipisteen rata. |
| `THREAD …` / `THREAD END` | Natiivin kierteitystyökierron kuvaus erikseen kirjoitettujen työstökertojen ympärillä. Pakolliset sanat on lueteltu alla. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Kappaleen käsittely; siirtoasemien numerointi alkaa 1:stä. |
| `PROBE i` | Mittaustoleranssin pyyntö. |
| `GUARD x y z F feed` | Kosketukseen pysähtyvä, suojattu kosketusjärjestelmän paikoitus. |
| `TOUCH x y z EXPECT x y z F feed M index` | Kosketusjärjestelmän kohde, odotettu laukeamispiste, syöttöarvo ja mittausindeksi. Käytä merkkiä `-`, jos mittausta ei tehdä. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementaalinen peräytys kosketusjärjestelmän laukeamisesta, odotettu päätepiste ja syöttöarvo. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Kosketusjärjestelmän mittaustulos: aseta siirto n (0–5) tai vain vahvista. Toista AXIS-ryhmät mitatuille akseleille. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Osion leikkausura, korkeudet, viive, korjaus ja syöttötila. Ilmoittamatta jätetyt korkeudet ja viive kuuluvat ohjaimen automatiikalle. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, valinnaisesti `PARENTid SMALLfactor` | Aloita muoto; SMALL on syöttökerroin kerrottuna 1000:lla. |
| `TORCH OFF Cid` | Lopeta sama muoto. Pikaliikettä ei sallita polttimen palaessa. |
| `MARK` | Yksi merkki (pistepuikon isku) edellisen liiketietueen lopussa. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Plasmapolttimen korkeuslukitus ja nimetyt signaalit. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Vesileikkausosion otsikko ennen sen `SECTION`-tietuetta. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Avaa tai sulje suihku yhtä muotoa varten. |
| `START X i Y i Z i` / `END` | Vanhat sijaintimerkit, jotka käsitellään ilman koukkua. |

Työkiertotyypit ovat `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` ja `FINEBORE`. Jäsennin hyväksyy myös yhteen tai erikseen kirjoitetut avainkirjaimelliset sanat, kuten `X1000`, `X 1000`, `X:1000` tai `X=1000`. Kierretietueet vaativat sanat `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; valinnaiset liput ovat `ALT 1`, `REP 1`, `DIP 1` ja `AIR 1` (työkierron pikaliikesyöttö tapahtuu vapaassa tilassa, irti materiaalista). LEAD on nousu desimaalilukuna millimetreinä; ANGLE on asteina. Muut geometriasanat ovat mikrometrejä. HAND on `right` tai `left`.

## Koukkujen käytettävissä olevat ominaisuudet

`properties` (myös `W`) sisältää kertyneet parametrit ja nykyisen tietueen arvot. Testaa valinnaiset arvot ennen käyttöä. Puuttuvat kiertoakselin sanat jäävät kokonaan pois, eivätkä ne ole nollia. Vähennä `OriginX/Y/Z` absoluuttisista sijainneista, kun tulostat nollapisteen siirron suhteen. Älä vähennä alkupistettä inkrementeistä. Moottori soveltaa ilmoitetut WCS- ja koneen akselien muunnokset ennen koukkuja.

| Ominaisuudet | Merkitys |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Tietuetta edeltävä piste ja tietueen päätepiste, yksikkönä mm. Työkierron XYZ on keskipisteen XY ja pohjan Z. |
| `A`, `B`, `C` | Valinnaiset käsketyt kulmat asteina. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Absoluuttinen keskipisteobjekti `{I,J}`, `{I,K}` tai `{J,K}`; taso `XY`, `XZ`, `YZ`; suunta `CW` tai `CCW`. |
| `FeedRate` | Syöttöarvo yksikössä mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Työkalun tunnistetiedot ja geometria. Kulman pyöristyssäde on mukana vain, kun se on positiivinen. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | Kierrosnopeus (RPM); valinnaiset `reverse`-karapyynnöt; valinnainen `radial`-työ pyörivillä työkaluilla. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Siirron indeksi tai vanha G-sana sekä asetuksen alkupiste yksikössä mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Aihion rajat ja sorvauksen pyyhkäisysäde yksikössä mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Suunnaltaan käännettyjen X/Y-akselien kirjaimet; WCS:n kiertokulma Z-akselin ympäri asteina; kiertotila `bake` tai `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Lastuamisnestepyyntö, osion lopun toimenpide ja seuraavan asetuksen nimi asetuksen vaihtoa varten. Ilmoittamaton lastuamisneste tarkoittaa tulvajäähdytystä; ilmoittamaton toimenpide tarkoittaa jatkamista. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Osion korkeudet mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Tunnistetiedot ja selitteet; sorvaustyökalun suuntakoodi 1–9 määrittää myös kärjen ohjauspisteen niissä sorvausosioissa, joita se koskee. |
| `command` | Liike- tai elinkaaritapahtuman nimi. |
| `Advance`; `From`, `To`; `Tolerance` | Latauksen etenemä mm, siirtoasemat, mittaustoleranssi mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Puoli, säde mm sekä `control` tai `wear`. |
| `CycleType`, `TappingMode` | Työkierron tarkoitus; FLOATINGTAP muuttuu muotoon `TAP` määreellä `floating`, kun taas TAP käyttää määrettä `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Työkierron vetäytymis- ja sisäänajokorkeudet, pistoaskel mm, odotusaika sekunteina, syöttö; vanhan muotoisen työkierron syöttö voi olla null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Laajennetun ketjun syöttö ja alin Z; hienoavartamisen sivuttaissiirtymä. Nämä voivat olla null, kun niitä ei ole saatavilla. |
| `LinearMovementIncludeOpts` | `{L:[1]}` sisäänpistoille. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Kierteitystyökierron päätepiste ja mitat. Kulmat ovat asteina, pituudet mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Kierteitystyökierron totuusarvot. Edeltävä PARAM voi myös nimetä arvon ChipBreakDips. |
| `SetWorkOffset` | Kosketusjärjestelmän tuloksen kohde: **0-pohjainen**, 0–5 vastaa G54–G59; -1 ei aseta mitään. Tämä eroaa arvosta WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Kosketusjärjestelmän kosketuksen nimellinen laukaisupiste mm, mittaussyöttö mm/min ja mittauksen indeksi (-1, jos mittausta ei ole). Kosketusjärjestelmän suojaliike (guard) käyttää myös arvoa Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Kosketusjärjestelmän perääntymisliikkeen inkrementaalinen irtautumismatka mm. Sen EXPECT-piste päivittää postprosessorin ohjelmistomoottorin seuraaman sijainnin. |
| `Axes` | Kosketusjärjestelmän tulostaulukko, jonka alkiot ovat muotoa `{Axis, Expected, Measures}`: akselin kirjain, odotettu koordinaatti mm ja mittausten indeksit. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Leikkausura mm; `control`/`computer`; valinnaiset korkeudet mm ja viive sekunteina; `auto`/`stated`; käänteinen suunta. Tyhjennetään kohdassa ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Polttimen ääriviivan tunnus, `outer`/`inner`/`open`, valinnainen emoääriviiva ja syöttökerroin. |
| `EdmCondition`, `WireSide` | Langan työstöehdon tunnus ja selite `die`/`punch`. Langan liikkeet kuvaavat langan keskikohdan radan. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Uppokipinöinnin työstöehto, poiminta (pickup) mm, orbitointiliikkeen laji ja säde. Nykyinen uppokipinöinnin postprosessori hylkää orbitointiliikkeen. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Kartiokkuus asteina, yläohjaimen siirrot mm tai 4-akselisen parituksen kuvaus. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Kulmasanalla annettu kartiokkuus: `angle`, `mitre`/`cone`, ohjelmoitu taso Z, etumerkillinen kulma. Nämä korvaavat U/V-arvot soveltuvissa tapauksissa. |

## Globaalit muuttujat ja alustuskoodin apufunktiot

`currentPosition` on `{X,Y,Z}`-sijainti ennen nykyistä liiketietuetta. `program` sisältää kohteen `{number, numbered, comment}`; `programNumber` on sama numero. Oletusnumero on 1; oletuskommentti on tyhjä. `programTools` on otsakkeita varten oleva taulukko, jonka alkiot ovat muotoa `{number, name, diameter, kind}`. `postOptions` sisältää isäntäsovelluksen valinnat ja ilmoitettujen valintojen ratkaistut arvot. Käytä ohjelman yksikölle arvoa `postOptions.Units` (oletuksena `mm`). Jos tuloste on tuumina, jaa pituudet ja syötöt luvulla 25.4 ja kirjoita yksikkötila ennen liikettä. `machine.units` kuvaa konetiedoston omat yksiköt.

`machine` antaa nimen/mallin sekä tiedot `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` ja `safeRetractZ`. Koneen tyyppi ja EDM-tiedot sisältyvät mukaan soveltuvissa tapauksissa. Tuntematon vetäytymiskorkeus on null. Älä koskaan oleta, että koneen Z0 on turvallinen. RTCP-tuloste edellyttää koneen geometrista tukea.

| Apufunktio | Toiminta |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Lisää keskeneräiseen riviin. writeWord ohittaa arvot null ja undefined sekä tyhjät merkkijonot. |
| `writeln(s)` | Lisää keskeneräiseen riviin ja kirjoittaa sen ulos, jos se ei ole tyhjä. |
| `writeBlock(...parts)` | Kirjoittaa keskeneräisen rivin ulos, yhdistää ei-tyhjät osat välilyönneillä ja tulostaa lauseen. |
| `writeAddress(letter, value, dp)` | Lisää kirjaimen ja muotoillun luvun; ohittaa arvot null/undefined. Se ei lisää välilyöntiä. |
| `writeComment(s)` | Tulostaa sulkeet; korvaa tekstin sisällä olevat sulkeet ja ohjausmerkit välilyönneillä. |
| `writeBlankLine()`; `linesWritten()` | Tulostaa tyhjän rivin; kirjoittaa keskeneräisen rivin ulos ja palauttaa tulosteen rivimäärän. |
| `getProperty(k)`; `setProperty(k,v)` | Lukee tai muuttaa nykyistä ominaisuusobjektia. |
| `message(s)` | Lisää varoituksen. Se ei tulosta NC-tekstiä ja estää sovellusta kirjoittamasta tiedostoa. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Kiinteä määrä desimaaleja, lopun nollat poistettuina; oletuksena 3 desimaalia. Virheellisistä luvuista tulee `"0"`; tarkista ne ensin. Nämä eivät muunna yksiköitä. |
| `formatFeed(v)` | Pyöristää positiivisen äärellisen syötön kokonaisluvuksi; virheellisistä tai ei-positiivisista arvoista tulee `"0"`. |
| `setLanguageVersion(v)` | Hyväksytään ja ohitetaan. |
| `explain(...words)` | Selittävä kommentti tai tyhjä teksti, kun Explain on pois päältä. Hyväksyy myös yhden taulukon. Postprosessorin täytyy lisätä se tulosteeseen. |
| `rotaryRate(letter)` | Koneen kiertoakselin syöttöraja, tai sen puuttuessa pikaliikeraja, yksikössä astetta/min; 0, kun sitä ei ole ilmoitettu. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Rajoittaa syöttöä lineaarisen pituuden mm ja `[degrees, degrees/min]`-parien perusteella. Tila on `composite` tai `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Palauttaa postprosessoidulle geometrialle arvon `{feed,capped}` tai `{refuse:text}`. prev sisältää edelliset kulmat; step ja origin kuvaavat tulosteen pyöristystä. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Lukee pyöristetyn syötön takaisin yksikössä mm/min; tuottaa varovaisesti pyöristetyn, rajoitetun F-sanan tai tyhjän tekstin, jos arvo alittaa pienimmän käyttökelpoisen arvon. |

Moottori omistaa tulostepuskurin `OUT`, keskeneräisen rivin `LINE` ja varoitustaulukon `MESSAGES`. Käytä apufunktioita sen sijaan, että muuttaisit näitä puskureita suoraan. Oletusarvoinen `onComment` toistaa tekstin. Kappaleisiin liittyvät oletuskoukut kirjoittavat kommentteja; oletusarvoinen `onProbe` kirjoittaa toleranssin kommenttina. Nämä oletukset eivät toteuta syöttölaitetta, asemasiirtoa eivätkä mittauskäytäntöä.

Älä ole riippuvainen ajasta tai satunnaisuudesta. Samanlaisen syötteen täytyy tuottaa samanlainen tuloste. Koukuilla on rajalliset silmukka-, rekursio-, pino- ja tulostebudjetit. Rajan ylittyminen on virhe, ei lupa julkaista vajaata ohjelmaa.

## Hylkäykset: syy ja korjaus

Sovellus tarkistaa dokumentin ennen postprosessorin ajamista. Se hylkää tulosteen myös, jos postprosessorin ohjelmistomoottori antaa yhdenkin varoituksen. Hylkäyksen sattuessa se jättää olemassa olevan tulostiedoston ennalleen. Erillisen ohjelmistotyökalun varoituskäyttäytyminen on erilainen, ja se kuvataan jäljempänä. Viesteissä voi olla ennen tässä taulukossa olevaa tekstiä työvaiheen, asetuksen, koneen tai postprosessorin nimi. Lue nämä nimet löytääksesi säädön, jota ongelma koskee.

| Viestin teksti tai tunnistavat sanat | Syy ja korjaus |
|---|---|
| `no operations to post` / `every operation is suppressed` | Luo työvaihe tai sisällytä sellainen ohjelmaan. |
| `fix the tool before posting` | Puuttuva tai sopimaton työkalu. Valitse kelvollinen työkalu ennen generointia. |
| `no toolpath yet - generate it first` | Generoi mainittu työvaihe. |
| `inputs moved since generation - regenerate before posting` | Jokin lähtötieto on muuttunut. Generoi työvaihe uudelleen ja varmenna se. |
| `post blocked -`, jonka perässä on varmennuksessa löytyneitä ongelmia | Korjaa mainittu ylileikkaus-, törmäys-, raja-arvo-, kappaleen kiinnitys-, katselmointi- tai asetusongelma. Katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md). |
| Koneen tyyppi ja postprosessori eivät vastaa toisiaan; `serves` | Valitse todelliselle konetyypille tarkoitettu postprosessori. Mukautetun postprosessorin täytyy ilmoittaa toteuttamansa konetyypit. |
| Ohjelman yksikkö / `programUnits` | Valitse tuettu ohjelman yksikkö tai kyseiselle yksikölle testattu postprosessori. |
| `EndUnits` / `endUnits` | Poista pyydetty yksikön vaihto ohjelman lopussa tai käytä postprosessoria, joka toteuttaa sen. |
| `Explain G-code is on` | Poista Explain käytöstä tai toteuta tuettu kommenttimuoto. Korjaa virheellinen commentMax tai selitystaulukko. |
| `does not declare coolantModes` | Käytä Flood-tilaa tai postprosessoria, joka lukee pyydetyn lastuamisnesteen. Myös koneen puuttuva lastuamisnestekoodi täytyy korjata. |
| `does not declare afterModes` | Käytä Continue-toimintoa, valitse sopiva Between setups -tila tai käytä postprosessoria, joka kirjoittaa vaaditun pysäytyksen/kotiinajon. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` tai `millSpindleReverse` | Postprosessori ei pysty ilmaisemaan pyydettyä karan/kierteen toimintaa. Valitse testattu postprosessori, joka tukee sitä; älä pelkästään lisää lippua. |
| `floatingTapping is not declared` / hienoavartamisen siirtymä tai valmius | Käytä postprosessoria, joka toteuttaa kyseisen työkierron. Hienoavartamisessa varmista generoitu sivuttaissiirtymä. Fanuc-postprosessori kirjoittaa koodin `G76` sanan `Q` kanssa vain, kun konetiedostossa ilmoitetaan `spindle.orientation: true` ja `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` tai `-Y`, sen mukaan kuin ohjauksen parametri No. 5101 sen asettaa) ja työvaiheen siirtymä on kyseisen suunnan mukainen. |
| `does not declare tapChipBreak` | Käytä Fanuc-postprosessoria, jonka **Rigid tap M29 before G84** -valinta on päällä, tai valitse tavallinen kierteitystyökierto. Älä pelkästään lisää lippua: ohjauksen täytyy pitää kara ja syöttö synkronoituina, kun kierretappi peruuttaa ulos. |
| `work offset … is not a work offset number` | Aseta nollapistesiirroksi kokonaisluku väliltä 1–1000 postprosessorin rajan mukaisesti. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Valitse nollapistesiirto, jota ohjaus/postprosessori tukee, tai käytä postprosessoria, joka tukee sitä. |
| `axisInversion` / `probeAxisInversion` / käänteisen akselin hylkäys | Käytä todelliselle akselikokoonpanolle testattua postprosessoria. Korjaa koneen akselimäärittely, jota ei tueta. |
| `WcsRotation Control` / `wcsRotation` | Käytä Bake into XY -toimintoa tai tuettua ohjausta ja postprosessoria. Ohjauksen suorittamaa kiertoa ei voi yhdistää käänteisiin akseleihin. |
| `on a rotated work offset is not supported` | Käytä kiertämätöntä asetusta mainittuun toimintoon: kosketusmittaus, EDM, kierteitys, pyörivät työkalut, kiertoakseli tai muussa kuin XY-tasossa oleva kaari. |
| `does not define onRadiusCompensation` | Käytä tietokoneen laskemaa korjausta tai toteuta ohjauksen korjauskoukut ja turvalliset sisään- ja ulosajoliikkeet. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` tai `onProbeResult` | Käytä postprosessoria, jossa on vaadittu suojattu kosketusmittauskäytäntö. Tavallinen syöttöliike ei ole turvallinen korvike. |
| `wireEdm` / `does not serve a sinker EDM` | Valitse oikea EDM-postprosessori ja anna sen tarvitsemat koneen työstöehto-/kooditiedot. |
| Poltinta, otsaketta tai ääriviivaa koskeva varoitus | Korjaa syötevirta: yksi otsake, toisiaan vastaavat ON/OFF-tunnukset, ei pikaliikettä polttimen ollessa sytytettynä eikä sytytettyä poltinta osion tai ohjelman lopussa. Toteuta molemmat poltinkoukut. |
| `post blocked - … warning(s)` | Tarkasta jokainen varoitus, mukaan lukien syötevirran WARN-tietueet ja skriptin message-kutsut. Korjaa syy ja aja postprosessori uudelleen. |
| `post engine:` / skriptivirhe / jäsennysvirhe | Korjaa mainittu lähdekoodirivi, syötetietue, valinta tai konetieto. |
| `post output line limit exceeded` / silmukka- tai rekursioraja | Poista hallitsematon laajeneminen tai rekursio. Älä käytä vajaata tulostetta. |

Postprosessorit voivat tehdä hylkäyksen myös ohjauskohtaisten rajojen perusteella: karan pyörimisnopeus, turvallinen vetäytyminen, varmuusetäisyys, kiinteän työkierron syöttö, kierteitystuki tai EDM-työstöehto. Korjaa kone tai työvaihe mainitun tiedon perusteella. Säilytä hylkäys, kun ohjauksen käyttäytyminen on edelleen vahvistamatta.

## Postprosessorin ajaminen yksinään

Käännä lähdekoodin työkopiosta vain erillinen ohjelmistotyökalu:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Asennetuissa versioissa komentoa `post` voi kutsua suoraan (Windowsissa `post.exe`). Lisää `--machine path/to/machine.mch` antaaksesi konetiedot. Lisää ilmoitetuille valinnoille `--option key=value`, jonka voi toistaa; työkalu tarkistaa avaimen, tyypin ja arvoalueen. `--units` hyväksyy vain arvon `mm` tai `inch`. `--program <n>` asettaa O-sanan ohjelmanumeron (1–99999) ja `--comment <text>` ohjelman kommentin O-sanan riville. Esimerkiksi `--option airTest=true` tuottaa Haasin ilma-ajotestiohjelman. Kolme sijaintiin perustuvaa tiedostopolkua ovat aina skripti, syötevirta ja tulosteohjelma, tässä järjestyksessä.

Lue `example.nc`, varoitusluettelo ja `trace.txt`. Jäljityslohko nimeää syötetietueen ja sen tuottamat rivit. Suodatetun tietueen kohdalla lukee `(no output)`; otsake- ja lopetuslohkoilla ei ole tietueindeksiä. JavaScript-diagnostiikka viittaa tiedostoon `user.cps` lähdekoodin sijainneilla, joiden numerointi alkaa luvusta 1.

**Tämä työkalu ei aja asiakirjan tarkistusporttia.** Se kirjoittaa tulosteen ja ilmoittaa onnistumisesta, vaikka moottori raportoisi varoituksia. Yksi poikkeus on: kun `onCommand` suodatti tietueen, työkalu ei kirjoita ohjelmaa ja ilmoittaa epäonnistumisesta. `--allow-swallowed` kirjoittaa vajaan ohjelman; nielty liike jää silti viimeksi kirjoitettuun pisteeseen, ja nielty työkierto alkaa silti reiän kohdalta. Varoitukset menevät stderr-virtaan tai, jos `--log` on annettu, sen kohteeseen, myös tässä epäonnistumisessa, ja myös jäljitys kirjoitetaan. Loki kirjoitetaan vain, kun varoituksia on, joten vanha loki voi olla vanhentunut; käytä jokaisella ajokerralla uusia tiedostopolkuja. Jäsennys-, skripti-, valitsin- ja tiedostovirheet palauttavat epäonnistumisen. Työkalu kirjoittaa ohjelman, lokin ja jäljityksen väliaikaistiedostoon kohteen viereen ja nimeää sen sitten uudelleen kohteen päälle. Jos kirjoitus epäonnistuu, virheilmoitus nimeää tiedoston, ja kyseisessä polussa jo ollut ohjelma säilyy ennallaan: sen nimelle ei jää puoliksi kirjoitettua ohjelmaa. Älä lähetä tätä virheenkorjaustulostetta koneelle tarkistettuna ohjelmana.

## Pieni täydellinen esimerkki

Tämä postprosessori tuottaa tekstimuotoisen jäljityksen, ei ajettavaa G-koodia. Se hylkää tarkoituksella muut liiketyypit, jotta tukematon tietue pysyy näkyvissä. Tallenna se nimellä `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Tallenna tämä nimellä `example.cnc` ja aja yllä oleva komento:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Tuloste on täsmälleen nämä neljä riviä, joista jokainen päättyy rivinvaihtoon:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
