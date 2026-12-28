+++
title = "Lanka- ja uppokipinätyöstö"
description = "Työvaiheet Wire Contour, Sinker Burn ja Sinker Side Burn: niiden tarvitsema EDM-kone ja työstöehdot, niiden asetukset ja oletusarvot sekä hylkäykset, joita todennäköisimmin kohtaat."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on [työvaiheiden](@/guide/operations/_index.md) valintanauhan EDM-tyyppien viiteopas: **Wire Contour**, ryhmän **Wire EDM** ainoa tyyppi, sekä **Sinker Burn** ja **Sinker Side Burn** (painikkeen teksti **Side Burn**), ryhmän **Sinker EDM** kaksi tyyppiä. Itse välilehdet ja se, mitä napsautus valitsee, on kuvattu kyseisellä sivulla; hylkäyksen yleinen merkitys kerrotaan kohdassa [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

Pituudet ovat millimetreinä (mm) (tuumina tuumadokumentissa); syöttöarvot ovat yksikössä mm/min. Lankatyypit ovat ensin; uppotyypit alkavat kohdasta [Sinker EDM](#sinker-edm).

Sininen näyttää työvaiheen liikkeet, oranssi katkoviiva lähestymisen ja vetäytymisen ja harmaa työkappaleen. Nämä kaaviokuvat eivät ole generoituja NC-ratoja, eikä niillä ole mittakaavaa.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Lanka-EDM: kone, lanka ja postprosessori

**Lanka-EDM-kone.** Wire Contour tarvitsee asetuksen, jonka konetiedosto ilmoittaa tyypiksi `wire_edm`. Kirjastossa on **Sodick ALC400G**; sen liikealue ja kartiokkuusraja on ilmoitettu. Sen mukana tulee myös esimerkkinä toimiva aloitussarja: kolme työstöehtoa, ohjainten korkeudet ja automaattinen langanpujotus (katso **Työstöehdot** jäljempänä). Esimerkkien avulla ensimmäinen Wire Contour voidaan luoda ja ajaa postprosessorin läpi. Ne eivät ole Sodickin arvoja: korvaa ne ennen lastuamista. Muuta konetta varten lisää tiedosto, jossa on koneen omat tiedot (avaimet ovat kohdassa [Konetyypit](@/guide/check-and-post/machines.md)). Valintanauhan ryhmä **Wire EDM** näkyy vain, kun tällainen kone on liitetty. Muilla koneilla työvaihe hylätään ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), eikä lanka-EDM-kone puolestaan hyväksy muita tyyppejä ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Ei kirjastotyökalua.** Lanka ei ole työkalukirjaston työkalu: sen halkaisija ja kipinäväli tulevat koneen EDM-**työstöehdosta**, joka on molempien ainoa lähde. Työvaihe, joka nimeää työkalun, hylätään ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Työstöehdot.** Konetiedosto luettelee työstöehtonsa kohdassa `edm.conditions`. Jokaisella on `id` ja langalla lastuamista varten lisäksi `gap` (puolta kohden) ja `wire_diameter`, jotka otetaan koneesi käyttöohjeesta. CamCraft lukee vain nämä kaksi lukua; teho ja huuhtelu jäävät ohjaukselle, joka valitsee ne työstöehdon tunnuksen perusteella.

Tiedostossa **Sodick ALC400G** on kolme esimerkkityöstöehtoa 0.25 mm:n langalle: `C110` (rouhinta, kipinäväli 0.04 mm), `C120` (jälkileikkaus, kipinäväli 0.02 mm) ja `C130` (viimeistely, kipinäväli 0.01 mm). Jokaisessa on huomautus "EXAMPLE - not a Sodick figure". Tiedostossa ilmoitetaan myös esimerkkiarvot ohjainten korkeuksille (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) sekä `edm.awt: true`, joten Sodick-postprosessori kirjoittaa T91 / T90. Esimerkkien korvaaminen:

1. Kopioi `sodick-alc400g.mch` ja anna kopiolle oma mallinimesi.
2. Kirjoita kohtaan `edm.conditions` yksi rivi jokaista ohjauksesi taulukon työstöehtoa kohden: sen C-numero kenttään `id`, sen kipinäväli puolta kohden kenttään `gap` ja sen lanka kenttään `wire_diameter`.
3. Poista esimerkkirivit, joita taulukossasi ei ole.
4. Aseta `edm.lower_guide_z` ja `edm.upper_guide_z` ohjaintesi korkeuksiin. Aseta `edm.awt` arvoon `false`, jos koneessasi ei ole automaattista langanpujotinta.
5. Liitä kopio asetukseen. Työvaihe, joka nimeää poistetun esimerkkitunnuksen, hylätään, ja viesti mainitsee tunnuksen nimeltä.

**Postprosessointi ja tarkistukset.** Sisäänrakennetut postprosessorit **Generic ISO Wire EDM** ja **Sodick Wire EDM (Mark 21)** palvelevat lankakoneita. Käyttäjän `.cps`-postprosessori voi ilmoittaa `wireEdm = true`; sen manifesti ja konetuki tarkistetaan ennen postprosessointia. Katso [Postprosessointi](@/guide/check-and-post/posting.md). Koneen EDM-koodien ja työstöehtojen on oltava peräisin todellisen ohjauksen käyttöohjeesta. Ohjelma tarkistaa langan leikkausuran, profiilin, pujotuspisteen, irrotussuunnitelman ja ilmoitetut koneen rajat. Simulate ei poista aihiota lankatyössä: lankatarkistukset arvioivat sen.

Sodick-postprosessori tukee vain pystysuoraa 2-akselista lastuamista. Se hylkää kartiokkuuden, 4-akseliset profiilit, kulmasanaa käyttävät liikkeet, joita ei tueta, sekä ohjauksen puolen G41/G42-siirrot H-rekistereillä ja mainitsee viestissä työvaiheen nimen. CamCraft varmentaa luomansa langan keskilinjan radan, ei ohjauksessa erikseen valittua siirtoa. Samaa rataa käyttäviä jälkileikkausten siirtoja ei tueta. Kun lankakoneelle on konemuokkaimessa ilmoitettu **Tank** (upotettu tai ei upotettu) ja **Flushing** (korkea tai matala), Sodick-postprosessori kirjoittaa T94 / T89 ja T84 / T85 jokaisen pujotuksen jälkeen ennen työstöehtosanaa; jos niitä ei ole ilmoitettu, niitä ei ohjelmoida, vaan ne asetetaan ohjauksessa. Altaan täytön, tyhjennyksen, huuhtelupumpun ja langansyötön sanoja ei kirjoiteta koskaan. Sodick-tulostetta ei ole vielä varmennettu todellisella ohjauksella.

<a id="wire-contour"></a>

## Wire Contour

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

Luettelossa ei ole vielä esimerkkitapausta.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Ylänäkymä langan liikkeestä aloitusreiästä matriisiprofiilin ympäri.](../../../operation-paths.svg#WireContour)

**Käyttötarkoitus:** yhden profiilin lastuaminen työkappaleen läpi pystysuoralla tai kallistetulla langalla. **Matriisissa** säilytetään aukko (lanka kulkee profiilin sisäpuolella ja irtopala putoaa pois); **pistimessä** säilytetään kappale (lanka kulkee sen ulkopuolella). Lastuaminen alkaa aloitusreiästä, siirtyy suoraan radalle, kiertää profiilin kerran vastapäivään ja palaa ulos samaa reittiä, jota se tuli.

**Valinnat:** yksi lastuttava suljettu profiili Geometry-välilehdellä. Ilman valintaa lastutaan mallin läpimenevä siluetti, jonka on silloin oltava yksi ainoa ääriviiva. Avoimessa katkaisussa käytetään yhtä avointa jaksoa, joka ulottuu aihion reunaan molemmista päistä, sekä **Left**- tai **Right**-puolta. **Run-out clearance** ilmoittaa, kuinka kauas aihion ulkopuolelle langan pujotuspiste ja ulosajo sijoittuvat.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Puoli | Matriisi - lanka kulkee profiilin sisäpuolella; tai Pistin - lanka kulkee profiilin ulkopuolella |
| Geometria | Aloitusreikä ilmoitettu | pois |
| Geometria | Aloitusreiän X / Aloitusreiän Y | 0 / 0, kun valinta tehdään ensimmäisen kerran |
| Geometria | Terävät sisäkulmat langan säteellä | oletuksena pois päältä |
| Geometria | Kartiokkuuskulma | 0 astetta (pystysuora) |
| Geometria | 4-akselinen (ylä- ja alaprofiili) | pois |
| Korkeudet | Työkappaleen yläpinta | mallin yläpinta |
| Korkeudet | Työkappaleen alapinta | mallin alapinta |
| Työstökerrat | Työstöehto | (ei valittu) |

Lähestyminen / poistumisliike -välilehteä ja syöttöarvojen välilehteä ei ole: tuloliike on suora viiva aloitusreiästä, ja ohjauksen generaattori määrää lastuamisnopeuden ehdon perusteella.

**Leikkausura.** Rata on langan keskilinja: se kulkee langan säteen + kipinävälin etäisyydellä profiilista ilmoittamallasi puolella. Puolta ei koskaan arvata geometriasta. Luodun radan huomautuksissa ilmoitetaan puoli, siirto ja sen kaksi termiä, leikkausuran leveys (kaksi kertaa siirto) sekä aloitusreikä.

**Korjaus.** Wire Contour -toiminnossa on korjaustila: tietokone, ohjaus tai kulutus. Tietokonekorjauksessa postprosessori kirjoittaa langan keskilinjan radan. Ohjauskorjauksessa sitä tukeva postprosessori (Sodick LN2W -postprosessori) kirjoittaa kappaleen muodon ja antaa ohjauksen tehdä langan siirron koodeilla G41 / G42. Lankasäännöt arvioivat jokaisessa tilassa edelleen langan keskilinjan rataa. Postprosessori, joka ei pysty kirjoittamaan ohjauksen siirtoa, hylkää sen ja nimeää sen viestissä.

**Ohjainten ulottuma.** Kappale, jonka alkupiste on kappaleen pohjassa, läpäisee postprosessorin, kun alaohjain on kohdassa Z0. Ohjainten ulottuman tarkistus ei tulkitse liukulukujen pyöristysvirhettä raoksi, eivätkä sen viestit koskaan tulosta arvoa "-0.000".

**Aloitusreikä.** Kirjoita sen X ja Y; sitä ei valita näkymästä. Matriisissa se on reikä irtopalassa profiilin sisäpuolella; pistimessä se on reikä tai aihion reuna profiilin ulkopuolella. Kummassakin tapauksessa sen on oltava profiilista kauempana kuin leikkausuran siirto.

**Korkeudet.** Yksi työstökerta työkappaleen läpi. Profiili luetaan yläpinnasta, ja rata ohjelmoidaan alatasoon; alapinnan on oltava yläpinnan alapuolella.

**Ehto.** Condition-luettelo tarjoaa ehdot, jotka asennettu kone ilmoittaa. Ehto, jota kone ei enää ilmoita, näkyy edelleen muodossa "... (not stated by the machine)", kunnes valitset toisen.

**Työstökerrat ja irrotus.** **Add skim** lisää työstökerran rouhintaleikkauksen jälkeen. Valitse kunkin viimeistelyajon ehto, käänteisen suunnan valinta ja järjestys luettelossa. Muuta järjestystä siirto- ja poistopainikkeilla. Viimeistelyajoja ei voi yhdistää kartiokkuuteen, 4-akseliseen työstöön, kiinnityskannaksiin eikä taskun polttamiseen. **Freed piece captured** ilmoittaa, että sieppari, magneetti tai koneen pidätys ottaa irronneen kappaleen kiinni. Vaihtoehtoisesti **Hold with tabs** vaatii, että lukumäärä, leveys, sijainnit profiililla ja **Tab cut-off condition** annetaan erikseen. **Burn out the pocket (no core)** poistaa sisäosan siirrettyinä renkaina; **Wall clearance** on oltava vähintään leikkausuran siirron suuruinen. Puutteellinen irrotussuunnitelma hylätään.

**Closing overlap** (suljetut profiilit) jatkaa lastuamista sauman ohi ilmoitetun pituuden verran ennen poistumisliikettä, jotta aloituskohtaan ei jää jälkeä. Viimeistelyajo tekee saman limittymisen. Se hylätään kiinnityskannasten kanssa, avoimessa jaksossa ja negatiivisella pituudella. Avoimessa jaksossa puoli **Centre** lastuaa uran jakson linjaa pitkin: leikkausura polttaa molempia puolia, eikä kumpaakaan puolta säilytetä. Viimeistelyajot toimivat myös avoimissa jaksoissa. Jokainen viimeistelyajo tulee uudelleen sisään tyhjästä tilasta jakson alkupäässä. Käänteinen viimeistelyajo avoimessa jaksossa hylätään, ja viestissä nimetään se.

**Kartiokkuus.** Positiivinen **Taper angle** leventää profiilia ylätasosta alaspäin; negatiivinen kaventaa sitä. Koneen on ilmoitettava suurin kartiokkuus. Nollasta poikkeavan kartiokkuuden asettaminen hylätään Apply-vaiheessa, jos `edm.max_taper_deg` puuttuu, kulma ylittää sen tai U/V-koneessa ei ole ohjaintasoja. U/V-koneet käyttävät ohjaimiensa geometriaa. Kulmasanaa käyttävät ohjaukset tarvitsevat sen sijaan kohdassa `edm.taper_angle` erikseen ilmoitetun positiivisen kulman suunnan ja nurkkasäännön sekä kartiokkuuskoodit. CamCraft mallintaa nurkkasäännöt `mitre` ja `cone`. Kartiosäännön lähestyminen, joka kohtaa profiilin nurkan, hylätään; siirrä aloitusreikää. Kulmasanaa käyttävä ohjaus ei voi lastuta erilaisia ylä- ja alaprofiileja.

**4-akseliset profiilit.** Valitse yksi yläprofiili ylätasolta ja yksi alaprofiili alatasolta. Valitse paritus kaarenpituuden mukaan tai **By sync points** ja aseta **Twist tolerance**. Synkronointiparit voi kirjoittaa tai kerätä toiminnolla **Pick sync points in the viewport**: napsauta yläprofiilin kärkipistettä ja sitten alaprofiilin kärkipistettä. **Apply** tallentaa parit. Viuhkassa yksi päätepiste voi pysyä paikallaan, kun toinen kulkee tietyn osuuden. Ristikkäinen parien järjestys, identtiset viivapinnan suorat ja moniselitteinen kokonainen kierros yhdessä päätepisteessä hylätään. Erillisiä avoimia jaksoja ei yhdistetä profiiliksi; valitse pinta tai yksi suljettu reunaketju.

Kun kaksi profiilia kiertyvät toisiinsa nähden, suora lanka ei voi asettua niiden väliseen pintaan: se jää siitä irti enintään kiertymätoleranssin verran. **Stand off** määrää, missä. **Only where the surface twists** (oletus) lastuaa jokaisen suoran osuuden mittaan ja pitää langan irti vain kiertymäkohdassa. **The same all round** pitää jokaisen osuuden irti yhtä paljon kuin vaativin kohta tarvitsee. Kiertymä, joka vaatii enemmän kuin toleranssi, hylätään siinä kohdassa, jossa se esiintyy.

**Verify tolerance.** Ennen postprosessointia tehtävä tarkistus lukee mallin fasetit. Lofted-mallin fasetit ulottuvat sen todellisen pinnan ohi enintään sen jännetoleranssin verran, jolla malli fasetoitiin, joten oikein tehty 4-akselinen leikkaus voi näyttää muutaman mikrometrin ylileikkaukselta. Ilmoita kyseinen toleranssi lastuamisen kohdassa **Verify tolerance**: tarkistus sallii silloin leikkausuran ulottua fasetteihin sen verran eikä enempää, ja raportti ilmoittaa syvimmän lukeman, jonka se päästi läpi. 0 (oletus) tarkistaa fasetit sellaisinaan. Ylileikkaus hylätään aina, ja ilmoituksessa on syvin lukema millä tahansa korkeudella, joten näet, selittääkö mallin toleranssi sen. Arvon on oltava pienempi kuin leikkausuran siirto ja enintään 0.25 mm.

Lastuaminen, jossa on **Taper angle**, arvioidaan tuontitoiminnon oman jännelupauksen, 0.005 mm, mukaan. Heikennetyllä tarkkuudella tuotu malli ei koskaan väljennä tätä toleranssia: karkea hilaverkko tekee tarkistuksesta tiukemman, ei väljempää. Malli, jonka tarkkuutta CamCraft ei tiedä (projekti, joka on tallennettu ennen kuin CamCraft alkoi tallentaa hilaverkon tarkkuuden), hylätään viestillä, jossa malli nimetään; tuo se uudelleen, jotta tarkistus saa tunnetun tarkkuuden.

**Sisäkulmat.** Kohdassa **Geometry** valinta **Sharp inside corners at the wire radius** on oletuksena pois päältä: kulma, ura tai kaula, johon leikkausura ei ylety, hylätään. Ota se käyttöön vain, kun langan oma kulman pyöristyssäde on hyväksyttävä. Rata säilyttää langan säteen + kipinävälin terävässä sisäkulmassa, ja sen huomautuksissa ilmoitetaan suurin lastuamatta jäävä jäämä ja sen sijainti. Esimerkiksi 0.25 mm:n lanka ja 0.02 mm:n kipinäväli jättävät 0.145 mm:n kulman pyöristyssäteen. Sallittu jäämä hyväksyy vähintään 60 asteen terävät kulmat; se ei hyväksy mielivaltaisen kapeita uria eikä teräviä alle tämän olevia kulmia. Hylkäysviesti, jossa lukee "even with sharp inside corners stated", tarkoittaa, että jäämä ylittää langan säteen + kipinävälin. Avaa kulma vähintään 60 asteeseen, pyöristä se mallissa tai valitse ohuemman langan ehto.

Huomautus nimeää myös kapeat lovet: matala lovi tai ura, joka on kapeampi kuin kaksi kertaa langan säde + kipinäväli, jää lastuamatta, ja huomautus ilmoittaa tämän leveyden. Viimeistelyajoja käytettäessä huomautus ilmoittaa, mitä viimeinen työstökerta jättää, koska mikään työstökerta ei kulje lähempänä profiilia kuin viimeinen; se päättyy tekstiin "(after the last pass, skim N)" ja korvaa rouhintakerran huomautuksen.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Asenna **AGIECUT Classic 2S (template)** ja määritä se asennetun koneen mukaiseksi. Lisää koneen **EDM**-asetuksiin rouhintaehto `AGIE_QN2` kylmätyöterästyökalujen teräkselle (materiaali 0001) ja Berco Cut 0.25 mm -langalle. Aseta esikatselun kipinäväliksi 0.005 mm. Käytä suorakulmaista aihiota, joka mahtuu 350 × 250 mm:n XY-alueelle, ja sijoita ensimmäinen, kiertämätön työkappaleen alkupiste aihion yläpintaan. Esikatselun kipinäväli määrää langan sijainnin CamCraftissa. Ohjaus käyttää omaa teknologiaansa nimellisen muodon siirtoon.

Luo pystysuora **Wire Contour** ja valitse kohdassa **Post** **Agie Wire EDM (AgieVision)**. Valitse **One program** ja uusi työhakemisto. Aseta **Separation cut length (mm)** arvoon 1.0 suljetuille lastuamisille ja arvoon 0 avoimelle katkaisulle. Työ avautuu niin, että eroosiovaiheita on nolla. Pidä sen ISO-, SBR- ja SBL-tiedostot yhdessä. Tarkista voimaan tuleva laatu ja määritä ohjauksella vastaava TECCUT-teknologia. Tarkista todellinen työkappaleen nollapiste, liikealue ja siirrot toiminnoissa FORMALCHECK ja GRAFICHECK ennen lastuamista. Tarkista suljetuissa lastuamisissa jokaisen irtoavan kappaleen erottuminen ja tuenta.

### QN2: aihion paksuus ja siirrot

Mallinnetulle pistimelle QN2 hyväksyy alla olevat mitatut aihion paksuudet. Matriisi, suora katkaisu, kahden pistimen ryhmä ja DXF-kaaripistin vaativat kukin 20 mm:n aihion. Taulukon mitat ovat millimetreinä.

| Aihion paksuus | Rouhinta | Viimeistelykerta 1 | Viimeistelykerta 2 | Viimeistelykerta 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft tarkistaa nurkat käyttämällä valitulle paksuudelle mitattua rouhinnan siirtoa. Suoran sivun marginaali sisältää langan säteen, ja se pyöristetään näillä paksuuksilla ylöspäin arvoon 0.4 mm. Terävät ulkonurkat voivat vaatia enemmän tilaa. Postprosessori hylkää paksuudet, jotka eivät ole taulukossa.

### Mallinnettu pistin, jossa on sisänurkkia

Käytä yhtä suljettua, pystysuoraa solidia, jonka tasaiset päät ovat aihion tasoissa. Valitse koko pistin ja aseta **Side** arvoon **Punch**. Vahvista **Freed piece captured**. Sijoita koko 2 mm:n pujotusreikä aihion sisälle jätemateriaaliin. Kohtisuora tuloliike vaatii vähintään 3 mm reiästä ja vähintään 3 mm suoraa pintaa sisäänajon kummallakin puolella.

Sisäänpäin suuntautuva lovi voidaan hyväksyä, jos rouhinnan siirto ulottuu jokaiseen nimellisnurkkaan 0.002 mm:n tarkkuudella. CamCraft tarkistaa myös, että jokaiselle segmentille mahtuvat sen nurkkaliitokset ja että langan pyyhkäisemä alue ei osu viereisiä pintoja kauempana oleviin pintoihin. Se hylkää liian ahtaan loven tai pistimen, jolla ei ole esteetöntä tuloliikettä ulkopinnalta.

### Kupera läpimenevä aukko

Valitse kohdassa **Geometry** yhden kuperan läpimenevän aukon koko yläreuna pystysuorassa 20 mm:n levyssä ja aseta **Side** arvoon **Die**. Vahvista **Freed piece captured**, kun työkappaleen kiinnitys pitää irtopalan paikallaan. CamCraft vertaa valittua reunaa täyskorkeaan aukkoon ja hylkää umpinaisen pohjan, vajaan reunan tai levyn ulkoreunan.

Sijoita koko 2 mm:n pujotusreikä aukon sisälle. Tuloliikkeen on saavutettava suora seinä aukon sisäpuolelta ja väistettävä muut seinät. CamCraft tarkistaa jäljelle jäävän levyn ja nurkkien saavutettavuuden 0.245 mm:n rouhinnan siirrolla. Terävä suorakulmainen nurkka ei läpäise ulottumatarkistusta. Työssä ilmoitetaan matriisin puoli (Die), joten ohjaus tekee siirron aukon sisään päin.

### Suora avoin katkaisu

Valitse kohdassa **Geometry** täyskorkeasta jäljelle jäävästä solidista yksi suora X- tai Y-akselin suuntainen särmä, joka ulottuu 20 mm:n aihion vastakkaisille sivuille. Valitse **Left** tai **Right**, jotta leikkausura tulee jätepuolelle, ja poista valinta kohdasta **Start hole stated**. Aseta **Run-out clearance** enintään arvoon 3.6 mm.

Vahvista kohdassa **Passes** **Both pieces clamped through all passes** ja **Stock centered in installed XY travel**. Postprosessori jatkaa leikkausta kummassakin päässä 4 mm materiaalin ulkopuolelle tyhjään ja sijoittaa erilliset sisäänajo- ja ulosajopisteet 3 mm jätepuolelle päin. Se tarkistaa aihion nurkat ja liikealueen rouhinnan siirrolla ja langan säteellä. Asetus tallentaa valitun puolen ja kaksi materiaalin ulkopuolella olevaa päätepistettä, ja erotusleikkauksen pituus on nolla.

### Kaksi pistintä yhdessä työssä

Käytä kahta **Wire Contour**-toimintoa samassa 20 mm:n aihiossa ja asetuksessa. Valitse kumpaankin toimintoon eri kokonainen pistin. Käytä samaa lankaa ja QN2-työstöehtoa. Ilmoita pujotusreikä ja vahvista irtoavan kappaleen kiinnipito kummallekin pistimelle. Leikkausalueiden välissä on oltava selvä rako X- tai Y-suunnassa. Kumpikin alue sisältää pistimen, sen reiän ja tuloliikkeen, kauimmaisen rouhintanurkan ja langan säteen. CamCraft hylkää koko työn, jos alueita ei voida erottaa kummankaan akselin suunnassa.

Käytä työn nimeä, jossa on enintään seitsemän isoa kirjainta tai numeroa ja joka alkaa kirjaimella. Työssä on kaksi ISO-objektia, yksi SBR ja yksi SBL. Määritä teknologia ja tarkista ohjauksessa jokaisen työn irrotusjärjestys.

### DXF-ympyrän tai stadionmuodon muotoinen pistin

Tuo DXF, sijoita se aihion yläpintaan ja valitse kohdassa **Geometry** yksi suljettu ketju pystysuoraa **Punch**-pistintä varten, jonka irtoava kappale pidetään kiinni. Käytä 20 mm:n aihiota ja QN2-työstöehtoa. Ympyrän säteen on oltava 6–15 mm, ja se vaatii vaakasuoran tai pystysuoran säteittäisen tuloliikkeen. Stadionmuoto vaatii kaksi yhtä suurta tangentiaalista puoliympyrää ja kaksi X- tai Y-akselin suuntaista suoraa sivua, joista kumpikin on vähintään 6 mm pitkä. Sijoita reikä vähintään 3 mm:n päähän profiilista ja aja stadionmuotoon sisään suoran sivun kautta niin, että sisäänajon kummallakin puolella on vähintään 3 mm suoraa seinää.

Postprosessori edellyttää, että keskipisteet, säteet ja päätepisteet ovat viiden desimaalin ISO-ruudukossa. Se tarkistaa, että rouhintaleikkaus väistää muun piirroksen ja pysyy aihion sisällä. Esikatselu käyttää kaarien ympärille piirrettyä monikulmiota. AgieVisionin ISO-objekti kirjoittaa nimelliset vastapäivään kulkevat `G03`-kaaret, joiden keskipisteet annetaan inkrementaalisilla `I`- ja `J`-arvoilla.

### CCB035-laadun pyytäminen yhdelle pistimelle

Kun teet yhden suljetun monikulmiopistimen 20 mm:n teräkseen Berco Cut 0.25 mm -langalla, lisää rouhintaehto `AGIE_BERCO_RA035` samalla 0.005 mm:n esikatseluraolla ja valitse se kohdassa **Passes**. Työ pyytää laatua **CCB035** arvoilla Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm ja nopeusvalinta käytössä. Se avautuu nollalla työstövaiheella. Tällä ehdolla hylätään muut paksuudet, matriisiaukot, avoimet katkaisut, pistinryhmät ja DXF-kaaripistimet.

Ennen kuin määrität teknologian, tarkista, että TECCUT näyttää `TYPE:VS` ja esivalitsee `estbca25nsn060b035020`. Tarkista viisi siirtoa tässä järjestyksessä: 0.234, 0.189, 0.154, 0.139 ja 0.129 mm. CamCraft käyttää ensimmäistä siirtoa rouhinnan varmuusetäisyyden tarkistuksiin. Keskeytä, jos teknologia tai siirrot poikkeavat näistä. Ra 0.35 µm on pyydetty pinnan laatu.

### Cobra Cut D 0.25 mm -langan pyytäminen yhdelle 40 mm:n pistimelle

Kun teet yhden suljetun monikulmiopistimen 40 mm:n teräkseen Cobra Cut D 0.25 mm -langalla, lisää rouhintaehto `AGIE_COBRA_RA030` (laatu **CCD030**, Ra 0.30 µm, 4 työstökertaa) tai `AGIE_COBRA_RA070` (laatu **CCD070**, Ra 0.70 µm, 3 työstökertaa) samalla 0.005 mm:n esikatseluraolla. Sekä kappale että työ asettavat Cobra-langan. Tarkista siirrot tässä järjestyksessä: 0.250, 0.170, 0.145 ja 0.135 mm CCD030-laadulle; 0.245, 0.165 ja 0.140 mm CCD070-laadulle. Näillä ehdoilla hylätään muut paksuudet, matriisiaukot, avoimet katkaisut, pistinryhmät ja DXF-kaaripistimet.

### Classic Cut 2S:n nimellisgeometrian tarkastus

Luo tarkastusasetus yhdestä suljetusta DXF-aukosta toiminnolla **Setup → Post → Agie nominal inspection**. Käytä 10 mm:n vertailuaihiota, jonka yläpinnassa on työkappaleen Z-nollapiste, ja 0.25 mm:n lankatyökalua. Määritä sellaisen 3 mm:n pujotusreiän keskipiste, joka mahtuu kokonaan aukon sisään. Valitse tallennettu toiminto ja käytä komentoa **Export Agie inspection setup**.

AgieVision-vienti sisältää nimellisgeometrian ja nolla työstövaihetta. Käytä sitä geometrian tarkastamiseen ohjauksessa. Katso CLI- ja MCP-komennot sekä ohjauksen tarkistusviestit kohdasta [tarkastusviennin menettely](@/guide/automate/mcp.md#agie-nominal-inspection).

## Wire Contour -toiminnon hylkäykset

Kun painat **Apply** tai luot toiminnon, työstöehtoa koskevat viestit:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (langan ääriviivatoiminto vaatii, että sen asetukseen on liitetty lankasahauskone; koneen EDM-ehdot ilmoittavat langan halkaisijan ja kipinävälin);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (langan ääriviivatoiminto ei nimeä EDM-ehtoa) - valitse ehto Passes-välilehdellä; "it states none - add edm.conditions to the machine file" tarkoittaa, että konetiedostossa ei ole yhtään ehtoa;
- "machine ... states no EDM condition \"...\" (it states ...)" - tunnusta ei ole konetiedostossa;
- "machine ...: EDM condition \"...\" states no gap" (tai "no wire_diameter") - lisää puuttuva luku kyseiseen ehtoon.

Kun painat **Generate**, geometriaa ja aloitusreikää koskevat viestit (jokainen alkaa "wire contour:" (langan ääriviiva)):

- "no profile to cut" (ei lastuttavaa profiilia);
- Avoin profiili, jonka puoleksi on valittu Die tai Punch: käytä tuettuun avoimeen leikkaukseen valintaa Left tai Right. Useat suljetut profiilit vaativat erilliset toiminnot ja aloitukset.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profiili leikkaa itsensä; langan rata ei voi ylittää omaa leikkausuraansa);
- Profiili, jolla ei ole pinta-alaa, tai kaula, ura tai sisänurkka, joka on ahtaampi kuin leikkausura sallii: korjaa profiili tai käytä ohuemman langan työstöehtoa.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (aloitusreikää ei ole ilmoitettu; suljettu profiili lastutaan pujotuspisteestä, eikä lankaa voi pujottaa umpinaisen materiaalin läpi) - rastita **Start hole stated** ja anna X ja Y;
- Aloitusreikä on radalla tai leikkausuran siirron sisällä: siirrä reikä kauemmas profiilista. Matriisissa (Die) lanka pujotetaan irtopalan sisälle; pistimessä (Punch) lanka pujotetaan säilytettävän kappaleen ulkopuolelle.
- "the workpiece's bottom (...) does not stand below its top (...)" (työkappaleen alapinta ei ole sen yläpinnan alapuolella).

Jos viesti nimeää paikan, voit napsauttaa viestiä, jolloin paikka rajataan näkymään. Muut viestit: katso [Vianmääritys](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Uppokipinätyöstö

Uppokipinäkone (die-sink EDM) polttaa syvennyksen syöttämällä muotoiltua elektrodia Z-suunnassa alas työkappaleeseen; elektrodin pinta kopioituu kappaleeseen kipinävälin verran suurempana. CamCraftissa on kaksi uppokipinätyöstön toimintotyyppiä: **Sinker Burn**, joka on sisäänpisto syvyyteen (ja valinnainen elektrodin kiertoliike pohjalla), ja **Sinker Side Burn**, joka on sama sisäänpisto ja sen jälkeen yksi sivuttaisliike, joka työntää yhtä seinää ulospäin.

**Uppokipinäkone.** Molemmat toimintotyypit vaativat asetuksen, jonka konetiedosto ilmoittaa koneen tyypiksi `sinker_edm`, ja tiedostossa on oltava Z-akseli ("Z axis: required for a sinker EDM machine" (Z-akseli: vaaditaan uppokipinäkoneelle)). Ohjelman mukana ei toimiteta yhtään uppokipinäkoneen konetiedostoa. Valintanauhan ryhmä **Sinker EDM** näkyy vain, kun tällainen kone on liitetty. Muilla koneilla toiminto hylätään ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first" (Sinker Burn -toiminto on uppokipinätyötä; liitä ensin uppokipinäkone)), eikä uppokipinäkone hyväksy jyrsintä-, sorvaus-, plasma- tai lankatöitä.

**Elektrodi on kirjaston työkalu.** Toisin kuin lanka, elektrodi on työkalukirjaston työkalu, jonka laji on **Sinker electrode**. Sen pinta voi olla suorakulmainen, teräväkulmainen särmiö tai Z-suunnassa pursotettu suljettu ääriviiva. MCP-komento `electrode_from_faces` johtaa elektrodin muotin syvennyksen pinnoista, mukaan lukien pyöristetyt taskut, L-muodot ja kierretyt suorakulmiot. Tunnista vaakasuora pohja ja jokainen tasomainen pystyseinä komennolla `list_features`. Anna nämä valinnat, joko `undersize` tai koneen `condition`-tunnus (ei molempia), pitimen `stub` ja `pickup`-siirto. Valinnainen `orbit`-säde pienentää myös elektrodin ääriviivaa. Kipinöinnin tarkistus lisää ehdon kipinävälin johdettuun pintaan. Työkalusivulla:

| Työkalun kenttä | Merkitys |
|---|---|
| Elektrodin X-koko | kipinöivän pinnan koko X-suunnassa |
| Elektrodin Y-koko | kipinöivän pinnan koko Y-suunnassa |
| Kierukkauran pituus | elektrodin pituus pitimen alapuolella: suurin syvyys, johon sillä voi kipinöidä ilman, että pidin uppoaa työkappaleeseen |
| Varren pituus | pickup-siirto, elektrodin yläpinnasta ylöspäin siihen pickup-pisteeseen, josta ohjaus mittaa sen |

Kappaleesta muodostetulla elektrodilla X ja Y ovat ääriviivan ulkomitat. Projekti ja työkalukirjasto säilyttävät kyseisen ääriviivan; koon muuttaminen ilman vastaavaa ääriviivaa hylätään. Työkalun esikatselu pysyy suorakulmaisena, joten se ei näytä kappaleen todellista poikkileikkausta.

Elektrodi ei pyöritä karaa, joten sen kierrosluku on 0 eikä sillä ole kulman pyöristyssädettä. Työkalu hylätään, jos sen tiedoissa sanotaan muuta:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (uppotyöstöelektrodi ei pyöritä karaa, joten sen kierrosluvun on oltava nolla);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (uppotyöstöelektrodin Y-koko ilmoitetaan sen leveytenä; halkaisija on X-koko);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (uppotyöstöelektrodin pinta on teräväkulmainen; kulman pyöristyssädettä ei mallinneta).

Uppotyöstön työvaiheeseen voi liittää vain uppotyöstöelektrodin, eikä mikään muu työvaihelaji käytä sellaista: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (työkaluissa ei ole uppotyöstöelektrodia, jolla Sinker Burn -työvaihe työstää; lisää se työkalukirjastoon) tai "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (työkalu on muuta lajia; Sinker Burn -työvaihe työstää uppotyöstöelektrodilla).

**Ehdot.** Konetiedosto luettelee ehtonsa kohdassa `edm.conditions`, kuten lankakipinätyöstössäkin. Uppotyöstön ehto ilmoittaa arvon `gap` (kipinäväli sivua kohti, suurempi kuin 0 ja enintään 0.5 mm) ja voi ilmoittaa arvon `undersize` (ehdon edellyttämä elektrodin alimitta sivua kohti, enintään 1 mm, ei pienempi kuin kipinäväli); se ei koskaan ilmoita arvoa `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Kipinöinti lukee vain kipinävälin: elektrodin kärki pysähtyy tämän verran kipinöinnin pohjan yläpuolelle.

**Orbitoinnit.** Sinker Burn voi orbitoida pohjalla. Konetiedosto ilmoittaa kohdassa `edm.orbits`, mitä kuvioita koneen ohjaus tarjoaa (kullakin `kind` - `circular`, `vector` tai `planetary` - ja ohjauksen oma `word` sille), sekä suurimman sallitun orbitointisäteen `edm.max_orbit_radius`. Kumpaakaan ei oleteta: kone, joka ei luettele orbitointeja, ei hyväksy yhtään, eikä myöskään kone, joka ei ilmoita enimmäissädettä.

**Postprosessointi.** Postprosessori "Sinker EDM (ISO)" palvelee uppotyöstökonetta, ja se on ainoa, joka tekee niin: mikä tahansa muu postprosessori pysähtyy ilmoitukseen "... does not serve ..., a sinker EDM machine". Se kirjoittaa liikesanat itse ja ottaa jokaisen EDM-koodin konetiedoston kohdasta `edm.codes` - yksikkösana (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, valinnaisesti `{f}`) ja `end`. Koodi, jota kone ei ilmoita, pysäyttää postprosessorin, ja ilmoituksessa mainitaan koodin nimi. Se kirjoittaa suoran Sinker Burn -liikkeen sekä Sinker Side Burn -työvaiheen akselin suuntaiset sivuttaissyötöt. Sivuttaissyötössä Z:n on pysyttävä vakiona ja syöttöarvon on oltava positiivinen. Koneen on tarjottava `edm.codes.side`, jossa on `{x}`, `{y}`, `{z}` ja `{f}`. Ohjelman resoluutiota pienempi sivuttaisliike hylätään. Ehto, jota koneen `edm.conditions` ei luettele, sekä orbitointi hylätään, ja ilmoituksessa nimetään hylätty kohde. Ei ole kokeiltu todellisella EDM-ohjauksella.

**Varmennus.** Ohjelman arvio poistaa aihiosta materiaalia jokaisessa liikkeessä elektrodin pinnalla, jota on kasvatettu kipinävälin verran. Kappaleesta muodostettu elektrodi käyttää todellista ääriviivaansa; suorakulmainen elektrodi käyttää suorakulmaista särmiötään. Aihionäkymä ei vielä piirrä uppotyöstöelektrodia ja ilmoittaa siitä: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (aihionäkymässä ei vielä ole uppotyöstöelektrodin atomia; ohjelman arvio arvioi kipinöinnin).

## Sinker Burn

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Sivukuva elektrodista, joka tekee piston muotin syvennykseen ja vetäytyy.](../../../operation-paths.svg#SinkerBurn)

**Käyttö:** elektrodin pinnan muotoisen muotin syvennyksen kipinöinti suoraan alas Z-suunnassa. Elektrodi ajaa pikaliikkeellä lähestymistasolle kipinöintipisteen yläpuolelle, etenee syötöllä kipinöintisyvyyteen (kärki kipinävälin verran kipinöinnin pohjan yläpuolella), orbitoi siellä haluttaessa avatakseen muotin syvennystä sivusuunnassa ja ajaa pikaliikkeellä takaisin ylös. Valitse se ei-läpimenevälle muotin syvennykselle, rivalle tai yksityiskohdalle, johon jyrsintätyökalu ei yllä; yksi työvaihe on yksi pisto yhdessä pisteessä.

**Valinnat:** kipinöintipiste kirjoitetaan X- ja Y-arvoina; se on elektrodin pinnan keskipiste. Orbitoinnilla on lisäksi valinnaiset rivit **Orbit start stated** ja **Orbit exit stated**, joihin X- ja Y-koordinaatit kirjoitetaan. Sinker Side Burn -työvaiheessa on rivit **Side move start stated** ja **Side move exit stated**. Nämä ovat kirjoitettuja pisteitä, eivät näkymästä poimittuja. Suora pisto ilman orbitointia ei hyväksy aloitus- eikä ulosajopisteitä.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Kipinöinnin X / Kipinöinnin Y | 0 / 0 |
| Geometria | EDM-ehto | (tyhjä) - kirjoita koneen ehdon tunnus |
| Korkeudet | Lähestymistaso | luonnoksen varmuustaso |
| Korkeudet | Työkappaleen yläpinta | mallin yläpinta |
| Korkeudet | Muotin syvennyksen pohjan peruspinta | mallin alapinta |
| Työstökerrat | Syvyyden lähtökohta | Työkappaleen yläpinta (syvyys alaspäin); tai Muotin syvennyksen pohja (etäisyysvara ylöspäin); tai Elektrodin kärki (alaspäin lähestymistasolta) |
| Työstökerrat | Syvyys | 5 mm |
| Työstökerrat | Kierto | Ei mitään (pelkkä pisto); tai Ympyrä, Vektori, Planetaarinen |
| Työstökerrat | Orbitointisäde | 0.1 mm, kun kuvio valitaan ensimmäisen kerran |
| Työstökerrat | Vektorit (vain Vektori) | 4, välillä 1–72 |
| Työstökerrat | Kierrokset (vain Planetaarinen) | 1, välillä 1–20 |
| Syötöt | Servosyöttö | 50 mm/min |

Lähestyminen / Poistumisliike (Lead in / Lead out) -välilehteä ei ole: elektrodi tulee sisään suoraan ylhäältä alas.

**Syvyys.** Syvyys luetaan valitsemastasi peruspinnasta: alaspäin työkappaleen yläpinnasta, ylöspäin muotin syvennyksen pohjan peruspinnasta (sen yläpuolelle jätettävä etäisyysvara; 0 kipinöi täsmälleen siihen asti) tai alaspäin lähestymistasolta. Valitsitpa minkä tahansa, kipinöinnin pohja ei saa mennä muotin syvennyksen pohjan peruspinnan eikä mallin alimman pisteen alapuolelle, ja sen on oltava työkappaleen yläpinnan alapuolella.

**Orbitointi.** Ympyräorbitointi kiertää kipinöinnin pohjalla kerran orbitointisäteen mukaisen ympyrän; vektoriorbitointi käy ulos ja takaisin annetun määrän tasavälein sijoitettuja suuntia; planetaarinen orbitointi etenee spiraalina ulospäin annetun kierrosmäärän ajan ja ajaa sitten ympyrän. Jokainen palaa keskelle ennen vetäytymistä. Kuvion on oltava koneen luettelema ja säteen sen enimmäisarvon rajoissa.

Luodun radan huomautukset ilmoittavat syvyyden ja peruspinnan, kipinöinnin pohjan ja kärjen Z-arvon, kipinävälin ja muotin syvennyksen pohjan peruspinnan sekä orbitoinnin kuvion, säteen ja liikkeiden määrän.

**Rouhinnan ja viimeistelyn mitoitus.** Kohdassa **Electrode pass** valitaan Yksi elektrodi, Rouhinta (alimittainen) tai Viimeistely (mittaan). Rouhinta ja Viimeistely ilmoittavat myös kentät **Finished cavity X/Y**. Ehdon alimitta määrää elektrodin koon. Kokotarkistukseen sisältyy kaksi kertaa kipinävälin ja XY-orbitointisäteen summa. Rouhinnan on pysyttävä valmiin muotin syvennyksen sisällä; viimeistelyn on saavutettava sen koko. Kärjen etäisyys pohjasta on alimitta miinus orbitointisäde. Viimeistelyn vektoriorbitointi tarvitsee neljällä jaollisen suuntien määrän, jotta se ulottuu kaikkiin neljään seinään. Orbitointi, joka kipinöi liikaa tai jättää viimeistelyn vajaaksi, hylätään.

**Kerrokset ja kulutus.** **Layer step** voi jakaa piston kerroksiin. **Measured wear** ja **Measured over** ilmoittavat menetetyn pituuden ja kipinöidyn syvyyden, jonka matkalla se menetettiin. Molemmat arvot vaaditaan yhdessä. Mitattu kulutus on etusijalla ehdon kulumisnopeuteen nähden; jos kumpaakaan ei ole, kipinöinti tehdään ilman korjausta. Radan huomautukset ilmoittavat kulumisnopeuden, kerrosaskeleen, syvimmän käsketyn kärjen aseman ja elektrodin jäljellä olevan pituuden. Korjaus noudattaa edelleen pohjan ja elektrodin pituuden tarkistuksia.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Sivukuva elektrodista, joka tekee piston, liikkuu kohti yhtä seinää ja palaa.](../../../operation-paths.svg#SinkerSideBurn)

**Käyttö:** kipinöidyn muotin syvennyksen yhden seinän siirtäminen hieman ulospäin piston jälkeen. Elektrodi tekee piston kuten Sinker Burn -työvaiheessa, etenee sitten syötöllä sivusuunnassa yhtä akselia pitkin ilmoittamasi määrän, palaa keskelle ja ajaa pikaliikkeellä ylös. Valitse se, kun viimeistelet tai mitoitat muotin syvennyksen yhden sivun alimittaiseksi tehdyllä elektrodilla; jos haluat tasaisen suurennuksen joka sivulle, orbitoi sen sijaan Sinker Burn.

Välilehdet Geometry, Heights ja Feeds (syötöt) sekä Passes-välilehden **Depth from** ja **Depth** ovat samat kuin Sinker Burn -työvaiheessa, samoilla oletusarvoilla. Orbitoinnin tilalla Passes-välilehdellä on:

| Välilehti | Asetus | Oletus |
|---|---|---|
| Työstökerrat | Kipinöitävä seinä | +X-seinä; tai -X-seinä, +Y-seinä, -Y-seinä |
| Työstökerrat | Seinän siirtymä | 0.1 mm |
| Työstökerrat | Elektrodin alimitta | 0.2 mm (sivua kohti) |

**Liikevara.** Elektrodi on valmista muotin syvennystä pienempi alimittansa verran kullakin sivulla; kipinäväli käyttää jo osan siitä. Seinä saa siis siirtyä enintään sen verran kuin alimitta vähennettynä ehdon kipinävälillä on. Suurempi siirto kipinöisi valmistettavaan kappaleeseen, ja se hylätään, jolloin ilmoituksessa nimetään hylätty kohde; sitä ei koskaan lyhennetä puolestasi. Esitäytetyt luvut ovat muokattava luonnos, eivät koneesi arvoja.

Luodun radan huomautukset ilmoittavat siirron ja sen seinän, kipinöinnin Z-arvon ja kärjen Z-arvon, alimitan, kipinävälin ja jäljellä olevan liikevaran.

Side Burn tarjoaa myös asetukset **Layer step**, **Measured wear** ja **Measured over**. Vain mitattu aksiaalinen kulutus otetaan huomioon; pelkkä työstöehdon kulutusnopeus ei kompensoi sivukipinöintiä. Sivuttaisliike ja paluu ajetaan viimeisimmässä kompensoidussa kärjen asemassa. Sivun kulutus ei pidennä sivuttaisliikettä.

## Uppokipinöinnin hylkäykset

Kun painetaan **Apply** tai luonnin yhteydessä, sivukipinöinnin lukuarvot (jokainen alkaa "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (sivuttaismäärä ei siirrä mitään seinää – anna positiivinen, äärellinen määrä);
- "an electrode undersize of ... per side is not a finite, non-negative number" (elektrodin alimitta sivua kohti ei ole äärellinen, ei-negatiivinen luku);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (sivuttaisliike kipinöi kappaleeseen – se ylittää elektrodin alimitan sivua kohti);
- kun työstöehto on nimetty, myös työstöehtoa ja sallittua seinän siirtymää koskevat hylkäykset, jotka on lueteltu jäljempänä kohdassa Generate.

Kun painetaan **Generate**, konetta ja työstöehtoa koskevat (sivukipinöinnin ilmoituksissa lukee "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn kipinöi uppokipinätyöstökoneella; asetuksen kone on muu);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn ei nimeä EDM-työstöehtoa – nimeä jokin koneen työstöehdoista; sen kipinäväli määrää elektrodin sijainnin) – kirjoita työstöehto Geometry-välilehdelle;
- "machine ... states no EDM section, so no condition \"...\"" (koneella ei ole EDM-osiota, joten työstöehtoa ei ole) – lisää konetiedostoon `edm`-osio, jossa on `conditions`;
- "machine ... states no EDM condition \"...\"" (koneella ei ole kyseistä EDM-työstöehtoa) – tunnusta ei ole konetiedostossa;
- "machine ...: EDM condition \"...\" states no gap" (EDM-työstöehdossa ei ole ilmoitettu kipinäväliä) – lisää kipinäväli kyseiseen työstöehtoon.

Orbitointia koskevat (vain Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (koneen kohdassa edm.orbits ei ole kyseistä orbitointia – kipinöi ilman orbitointia tai valitse kuvio, jonka kone tarjoaa);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (koneelle ei ole ilmoitettu suurinta orbitointisädettä – orbitointia ei voida tarkistaa sitä vasten);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (orbitointisäde ylittää koneen suurimman orbitointisäteen);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (tämänsäteinen orbitointi ei liikuta mitään – anna positiivinen säde).

Syvyyttä ja elektrodia koskevat (jokainen alkaa "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (annettu syvyys ei kipinöi mitään – anna positiivinen syvyys);
- "the servo feed ... must be positive" (servosyötön on oltava positiivinen);
- "the cavity floor datum (...) stands above the work top (...)" (muotin syvennyksen pohjan peruspinta on työkappaleen yläpinnan yläpuolella);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (syvyys ulottuu muotin syvennyksen pohjan peruspinnan ohi) – pienennä kipinöintisyvyyttä tai laske peruspintaa, jos muotin syvennys todella on syvempi;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (syvyys ulottuu mallin pohjan ohi);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (kipinöinnin pohja ei ulotu työkappaleeseen);
- "the approach plane Z ... must stand above the work top Z ..." (lähestymistason on oltava työkappaleen yläpinnan yläpuolella) – nosta lähestymistasoa Heights-välilehdellä;
- Kipinäväli on yhtä suuri kuin kipinöintisyvyys: kipinöi syvemmälle tai valitse pienempi kipinäväli, jotta elektrodi ulottuu työkappaleeseen.
- Kipinöintisyvyys on suurempi kuin elektrodin pituus: käytä pidempää elektrodia tai pienennä kipinöintisyvyyttä, jotta pidin pysyy työkappaleen yläpuolella.

Sivukipinöinnin sallittua seinän siirtymää koskevat (jokainen alkaa "sinker side burn:"):

- Kipinäväli on suurempi kuin elektrodin alimitta: valitse työstöehto, jonka kipinäväli mahtuu alimittaan.
- Siirtymä on suurempi kuin alimitta miinus kipinäväli: siirrä seinää vähemmän tai käytä elektrodia, jonka alimitta on suurempi.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn liikkuu yhden akselin suunnassa – siihen ei voi lisätä orbitointia; tee orbitointi Sinker Burn -työvaiheella).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
