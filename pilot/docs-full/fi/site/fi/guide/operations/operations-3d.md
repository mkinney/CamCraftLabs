+++
title = "3D-jyrsintätyövaiheet"
description = "Oma osio jokaiselle 3D-jyrsinnän tyypille: mihin se on tarkoitettu, sen tärkeimmät asetukset ja oletusarvot, mitä se poimii ja mitkä hylkäykset todennäköisimmin kohtaat."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on [työvaiheiden](@/guide/operations/_index.md) valintanauhan **Milling 3D**-ryhmän tyyppien viiteohje: 3D Pocket (tasku), 3D Finish (viimeistely) ja Deburr (jäysteenpoisto). Itse välilehdet ja se, mitä napsautus poimii, kuvataan kyseisellä sivulla; siitä, mitä hylkäys yleisesti tarkoittaa, katso [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

Pituudet ovat millimetreinä (mm; tuumadokumentissa tuumina), syötöt yksikössä mm/min (in/min). Alla olevat oletusarvot ovat ne, joilla juuri luotu työvaihe aloittaa: syöttö 1200, sisäänpistosyöttö 300, myötäjyrsiminen päällä, varmuuskorkeus 25 aihion yläpinnan yläpuolella, yläraja mallin yläpinnassa, alaraja mallin alapinnassa, lastuamissyvyys 5 ja sivuttaissiirto 3. Työvaihe, jonka tyyppi on vaihdettu, säilyttää sillä jo olleet luvut. Uusi 3D Pocket -taskutyövaihe, joka luodaan työkalun kanssa, mitoittaa sisäänajokierukkansa säteeksi 0.4 x työkalun säde, pyöristettynä 0.01 mm:n tarkkuuteen ja rajoitettuna enintään työkalun säteeseen. Ilman työkalua kierukan alkusäde on 1.

Nämä kolme tyyppiä toimivat itse mallin perusteella: niiden työalue on mallin ylhäältä katsottu varjo, ja tasot, pinnat ja reunat saadaan mallin faseteista. Deburr-jäysteenpoisto voi kaventaa reunajoukkoaan poimituilla ketjuilla alla kuvatulla tavalla. 3D Pocket -taskutyövaihe ja 3D Finish käyttävät Geometry-välilehden raja-asetuksia (Boundary: rajaustapa, siirto, lisärajat) pienemmän alueen työstämiseen; **3D Pocket** tukee myös **Do not touch**-toiminnolla suojattuja pintoja ja reunoja (lastu-urat, työkalun varsi ja työkalunpidin pidetään niistä irti jokaisessa lastuamisliikkeessä, sisäänajossa, kuorinostossa, jäännöstyöstökerrassa ja pikaliikesiirtymässä määritetyn varmuusetäisyyden (**Clearance**) ja **Stock to leave**-arvon summan verran; ne korostetaan näkymässä, kun ne on valittu). Deburr-työvaiheessa ei ole rajattavaa aluetta.

**Yhteensopivuuden rikkova tiedostomuutos:** Do not touch -suojaus käyttää projektitiedoston muotoversiota 73. Koontiversiot, jotka lukevat vain version 72 tai sitä vanhempia, hylkäävät uudemman tiedoston sen sijaan, että pudottaisivat suojauksen pois. Vanhemmat projektit latautuvat tyhjällä suojauksella. Säilytä vanhempi kopio, jos tarvitset vanhempaa koontiversiota.

Kappaleen mukaan kohdistetussa jyrsintäasetuksessa **3D Pocket**, **3D Adaptive** ja **3D Finish** lukevat mallin, korkeudet ja alueen säätimet kyseisen asetuksen koordinaatistossa. Poimitut lähdepinnat ja rajasäätimet (Boundary) ovat siinä tuettuja. Tämä ei ota käyttöön työtason kallistusta eikä muita varmentamattomia tyyppejä; ne hylätään edelleen viestillä, joka mainitsee kohteen nimeltä. Katso [Asetukset](@/guide/set-up/setups.md).

Jokainen tyyppi tarkistaa työkalunsa: 3D Pocket -taskutyövaihe lastuaa tasapäisellä varsijyrsimellä, pallojyrsimellä tai nurkkasäteisellä jyrsimellä, 3D Finish pallojyrsimellä (tai, vain sen Waterline-kuviossa, tasapäisellä varsijyrsimellä tai nurkkasäteisellä jyrsimellä) ja Deburr-jäysteenpoisto viistejyrsimellä. Väärä työkalu hylätään viestillä, joka mainitsee sen nimeltä ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), ja jos dokumentissa ei ole sopivaa työkalua, sinua kehotetaan lisäämään sellainen työkalukirjastoon.

Sininen näyttää työvaiheen liikkeet, oranssi katkoviiva lähestymisen ja vetäytymisen ja harmaa työkappaleen. Nämä kaaviokuvat eivät ole generoituja NC-ratoja, eikä niillä ole mittakaavaa.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Näkymä rouhinnan työstökerroista peräkkäisillä tasoilla 3D-mallin ympärillä.](../../../operation-paths.svg#Pocket3D)

**Käyttötarkoitus:** 3D-kappaleen rouhinta taso kerrallaan, Top Z:sta alas Bottom Z:aan. Jokaisella tasolla työkalu puhdistaa alueen sen yläpuolelle nousevan materiaalin ympäriltä, joten tasot seuraavat mallin muotoa eivätkä yhtä tasaista pohjaa. Valitse se 2D Pocket -taskutyövaiheen sijaan, kun kappale on 3D-muoto, ja jätä työvara 3D Finish -työvaiheen poistettavaksi.

**Valinnat:** mitään ei tarvitse valita; se rouhii koko mallin ympäriltä. Ohjelmassa sitä ennen olevat työvaiheet otetaan huomioon: se lastuaa vain siellä, missä niiden jäljiltä on vielä materiaalia jäljellä.

Koko mallin rouhintarata puhdistaa aihion ääriviivaan asti, myös kaukana mallin siluetin ulkopuolella olevan aihion. Sivulta avoimessa lovessa se jatkuu avoimen reunan ohi, jotta siihen ei jää työkalun säteestä johtuvaa harjannetta. Muut kappaleet pysyvät suojattuina; rata, joka lastuaa sellaista, antaa varoituksen, eikä sitä voi ajaa postprosessorin läpi. Poimitut ja rajalla (Boundary) hallitut alueet säilyttävät ilmoitetut rajansa. **3D Adaptive** käyttää tätä samaa rouhintarataa adaptiivisella strategiallaan.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Lastuamissyvyys | 5 |
| Korkeudet | Hyppy varmuuskorkeuden alapuolella (vetäytyminen Z) | pois: jokainen siirtymä nousee varmuuskorkeudelle Clearance Z |
| Työstökerrat | Sivuttaissiirto | 3 |
| Työstökerrat | Jätettävä materiaali | 0 |
| Työstökerrat | Strategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Työstökerrat | Työstökerran aloituskohta | Auto (Inside, Outside: näitä lukevat Waterline, Offset rings -siirtorenkaat ja Adaptiven varatasot) |
| Työstökerrat | Optimal load (% arvosta D) | noin 14.6 (käytössä Adaptive- ja Offset rings -siirtorengasstrategioissa) |
| Työstökerrat | Menetelmä (vain Adaptive) | Spiral (Trochoidal) |
| Työstökerrat | Siirtokuoret | pois |
| Työstökerrat | Jäännösrouhinta | pois |
| Työstökerrat | Syötön optimointi | pois |
| Lähestyminen / Poistumisliike | Sisäänajo | Helix (kierukka), säde työkalun mukaan (1 ilman työkalua); myös Plunge (sisäänpisto), Ramp (ramppi) ja Arc ovat käytettävissä |
| Lähestyminen / Poistumisliike | Työstökertojen välillä / Tasojen välillä | Keep down / Clearance plane (pysy alhaalla / varmuustaso) |

Adaptive suunnittelee jokaisen tason vakiokuormalle; taso, jonka sen suunnittelija hylkää, lastutaan Offset rings -siirtorenkailla, ja rata kertoo siitä. Tällainen taso aloittaa renkaansa sieltä, mistä **Pass starts at** määrää (Inside tai Outside); Auto-arvolla se säilyttää Offset rings -järjestyksen, ja radan huomautus nimeää puolen. Adaptive-strategiassa **Method** valitsee vaihtoehdon Spiral tai Trochoidal. Trochoidal puhdistaa jokaisen tason silmukoilla, jotka pysyvät kyseisen tason alueen sisällä. Silmukat menevät sisään oman reikäkierukkansa kautta ja siirtyvät vetäytymistason kautta, joten sisäänajon (Entry) ja siirtymien asetuksia ei lueta trokoidisella tasolla. Taso, jota silmukat eivät pysty lastuamaan, lastutaan Spiral-suunnitelmalla, ja rata nimeää sen Z-arvon. Siirtokuoret (Offset shells) ja jäännösrouhinta (Rest roughing) säilyttävät Offset rings -renkaat. **Offset shells** antaa renkaiden seurata mallin pintaa tasojen välissä, joten jyrkkä seinä lastutaan Waterline-tyyliin eikä portaittain. **Rest roughing** lisää lopuksi puolen askeleen välein tehtävän tasosarjan sille, mitä tasoilta jää pystyyn. **Feed optimization** hidastaa raskaampia lastuamisia ohjelmoitua syöttöä hitaammiksi (ei koskaan sitä nopeammiksi).

**Suurin sivuttaissiirto.** Sivuttaissiirto, joka on leveämpi kuin mitä työkalun kärki puhdistaa, jättää harjanteita Zigzag- ja Auto-rivien väliin tai tapin Waterline-renkaiden keskelle. Raja riippuu siis kärjestä, ja renkaissa sivuttaissiirto on puolet rivien arvosta:

| Työkalu | Zigzag ja Auto | Waterline |
|---|---|---|
| Teräväkulmainen varsijyrsin | halkaisija | puolet halkaisijasta |
| Nurkkasäteinen jyrsin | tasainen osa (halkaisija vähennettynä kahdella kulman pyöristyssäteellä) tai 0.6 halkaisijasta, näistä suurempi | puolet tästä |
| Pallojyrsin | 0.6 halkaisijasta | 0.3 halkaisijasta |
| Kääntöteräjyrsin, jonka asetuskulma on alle 90 astetta | kärjen tasainen osa: 48.4 mm 45 asteen tasojyrsimellä, vaikka sen ilmoitettu halkaisija on 60 mm | puolet kärjen tasaisesta osasta: 24.2 mm |

Pallojyrsin tai nurkkapyöristetty jyrsin, jonka kulman pyöristyssäde on suuri, jättää rajallaan harjanteita, joiden korkeus on enintään kymmenesosa sen halkaisijasta.

Leveämpi sivuttaissiirto hylätään ilmoituksella, jossa se nimetään ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (sivuttaissiirto jättää kaistoja, joihin työkalu ei yllä; ilmoitus kertoo strategian suurimman sallitun arvon)). Työvaiheissa Rotary Offset ja Multi-Axis Rough on samat rajat.

Kun **3D Adaptive** siirtyy varamenetelmänä Offset rings -siirtorenkaisiin, se antaa varoituksen **Adaptive fell back to Offset rings**, joka laskee yhden jokaista varamenetelmään siirtynyttä kerrosta (ja aluetta) kohti. Työvaihesivun tila luettelee varoituksen alla jokaisen varamenetelmää koskevan huomautuksen: huomautukset nimeävät kunkin alueen ja kertovat, miksi adaptiivinen suunnittelija ei pystynyt lastuamaan sitä. Esimerkiksi siirtokuori säilyttää Offset rings -siirtorenkaat, koska adaptiivisen suunnitelman nostetut paluuliikkeet todistetaan tasossa. Varamenetelmän varoitus on ohjeellinen: **postprosessorin ajoa ei estetä**, koska renkaat tarkistetaan silti. Törmäys- tai ylileikkausvaroitus estää edelleen postprosessorin ajon. Jos haluat muuttaa suunnitelmaa, tutki nimetty alue, säädä sen strategiaa tai parametreja ja generoi sitten uudelleen.

**Siirtymät jäännösaihion vieressä.** Kun aiempi työvaihe on jättänyt aihiota seinään (esimerkiksi jätettävän työvaran tai nurkkaan liian leveän työkalun vuoksi), kyseisen seinän vieressä alas menevä siirtymä ei kulje sen läpi pikaliikkeellä. Se laskeutuu pikaliikkeellä juuri jäännösaihion yläpuolelle ja jatkaa sisäänpistosyötöllä samaa linjaa pitkin. Pallojyrsimellä tai pyöristysnurkkaisella työkalulla myös työkalun nurkka otetaan huomioon: pikaliike, jonka pyöristetty nurkka pyyhkäisisi seinän vieressä olevan jäännösaihion läpi, ajetaan syötöllä samalla tavalla. Ratahuomautukset kertovat tästä, ja Verify hylkää tällaisen aihion läpi kulkevan, ohjelmaan yhä jääneen pikaliikkeen ja nimeää sen ilmoituksessa.

**Yleiset hylkäykset:** "nothing to cut: the model fills the pocket at every level" (ei lastuttavaa: malli täyttää taskun jokaisessa kerroksessa); "nothing left to cut - the operations ahead in the program already machined this area" (ei enää lastuttavaa: ohjelmassa aiemmin olevat työvaiheet ovat jo koneistaneet tämän alueen); "helix radius must be positive and at most the tool radius" (kierukan säteen on oltava positiivinen ja enintään työkalun säteen suuruinen); "optimal load must be in (0, 50] % of the tool diameter" (optimaalisen kuormituksen on oltava sallitulla prosenttivälillä työkalun halkaisijasta); "retract plane sits inside the material" (vetäytymistaso on materiaalin sisällä).

Kun tilaa jää jäljelle, mutta työkalu ei mahdu siihen, hylkäysilmoituksessa mainitaan työkalun halkaisija ja jätettävä työvara. Käytä pienempää työkalua tai pienennä työvaraa vain, jos työ sallii sen. Tämä eroaa tilanteesta, jossa malli täyttää jokaisen kerroksen eikä poistettavaa kohdetta ole.

Ennen kuin CamCraft generoi pystysuoran 3D Pocket -taskutyövaiheen, se tarkistaa, ulottuisiko leveämpi työkalun varsi tai pidin materiaaliin syvyydellä **Bottom of Part Z**. Myös kosketus hylätään. Ilmoitus nimeää työkalun ja sen varren tai pitimen vyöhykkeen: nosta Bottom of Part Z -arvoa (kappaleen alareuna) tai käytä työkalua, jolla on pidempi ulottuma. Tämä varovainen syvyystarkistus ei ota huomioon sivusuunnan tilaa eikä aiemmin poistettua materiaalia, joten syvä työ voidaan hylätä silloinkin, kun sivulla näyttää olevan varmuusetäisyyttä.

3D Pocket -taskutyövaiheelle voi antaa aloituspisteen ja ulosajopisteen. Jokainen kerros laskeutuu ensimmäisellä renkaallaan aloituspistettä lähimmässä pisteessä. Siksak-rivit alkavat lähemmästä päästään. Työvaihe päättyy viimeisellä renkaallaan ulosajopistettä lähimpään pisteeseen. Mahdoton valinta hylätään ilmoituksella, jossa se nimetään. Adaptive ja Rest roughing -jäännösrouhinta hylkäävät nämä valinnat ja nimeävät ne ilmoituksessa.

Pyöreä kerros käyttää Adaptive-strategiassa lyhyttä spiraalia. Ääriviivan siirron pyöristyskohina ei enää tuota kolme kertaa liian pitkää suunnitelmaa.

Jäännöstyövaihe (3D Pocket -taskutyövaihe, moniakselikoneistuksen rouhinta Multi-Axis Rough, jäännös-2D Pocket tai 2D Adaptive) simuloi ohjelmassa sitä edeltävät työvaiheet taustatehtävässään. Käyttöliittymä (GUI) ja MCP-kutsut pysyvät reagoivina, kun työvaihetta valmistellaan.

Kun ajokerta alkaa uudelleen kerroksen sisällä Retract Z- tai Clearance Z -tason yli tehdyn hypyn jälkeen (vetäytymiskorkeus tai varmuuskorkeus, esimerkiksi saarekkeen toisella puolella), CamCraft tarkistaa, onko aiempi suora lastuava liike samalla tai suuremmalla syvyydellä jo kulkenut uudelleenaloituspisteen yli niin, että työkalun koko kiekko on todistetusti vapaa (kaaret eivät todista koko kiekkoa vapaaksi). Jos koko kiekkoa ei ole todistettu vapaaksi eikä **Entry** ole **Plunge**, CamCraft kokeilee seuraavia laskeutumistapoja tässä järjestyksessä ylittämättä aiempaa liikettä ja tekemättä pistoa umpiaineeseen: työvaiheen oma **Entry** (**Helix** (kierukka), **Ramp** (ramppi) tai **Arc**) yläpuolella olevalta lastuamistasolta; siksak-ramppi ajokertaa pitkin (huomautus `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); tai suora pisto (huomautus `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Kun **Entry** on **Plunge** keskeltä lastuavalla työkalulla tai kun koko kiekko on todistettu vapaaksi, uudelleenaloitus tekee piston ilman huomautusta.

Jos työkalulta on kytketty pois **Centre cutting**, työstökerran uudelleenaloitus tason sisällä tarkistaa myös, ovatko aiemmat lastuavat liikkeet samalla tai suuremmalla syvyydellä puhdistaneet työkalun keskiosan alueen (puolen työkalun säteen tai neljänneksen työkalun halkaisijan etäisyydellä uudelleenaloitusakselista). Kun keskiosa on yhä umpiaineessa, CamCraft kokeilee **Helix**-kierukkaa tai siksak-ramppia ensimmäistä lastuavaa rataa pitkin ja hylkää työvaiheen nimeten sen ilmoituksessa, jos kumpikaan ei mahdu (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Kun aiemmat lastuavat liikkeet ovat puhdistaneet keskiosan alueen, CamCraft kokeilee silti ensin puhdasta **Helix**-kierukkaa tai **Ramp**-ramppia; jos kumpikaan ei mahdu, se ei hylkää työvaihetta vaan tekee piston puhdistetun keskiosan alueen kohdalle ja antaa huomautuksen `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Valitut pinnat rajaavat tyhjennystä.** 3D Pocket -taskutyövaihe, jossa on pintavalinta, tyhjentää vain valittujen pintojen peittoalueen, joka määritetään samalla tavalla kuin 3D Finish sen määrittää ja rajataan koneistusalueeseen. Valinta, jolla tyhjennystä ei voi rajata, hylätään ilmoituksella, jossa se nimetään, eikä sitä tulkita koko malliksi: ei yhtään pintaa, seinä, joka näkyy työkaluakselin suunnassa reunasta päin, valintoja useasta mallista tai peittoalue koneistusalueen ulkopuolella. 3D Pocket, jossa ei ole valintoja tai joka kohdistuu koko entiteettiin, tyhjentää koko mallin. Kappaleen reunaan avautuva tasku lastutaan avoimen reunansa yli, kuten 2D Pocket -työvaiheessa; työkalua kapeampi lovi hylätään ilmoituksella, jossa se nimetään.

**Työkalu, joka ei lastua keskeltä (tasojyrsin).** CamCraft tekee sisäänajon jokaiseen kerrokseen tässä järjestyksessä: ilmasta, irti kappaleesta, ja sitten syöttö sisään sivulta; muuten ramppi; ei koskaan pistoa metalliin. Koko mallin 3D Pocket -taskutyövaihe tekee jokaisella tällaisella työkalulla sisäänajon jokaiseen kerrokseen pistolla ilmassa aihion ulkopuolella Adaptive-suunnitelmissa sekä Offset rings -siirtorenkaissa ja Waterline-strategiassa, kun aloitus on **Outside**. **Stock to leave** leventää tätä ilmakaistaa, joten kerrokseen tehdään sisäänajo ilmasta myös silloin, kun aihiota jätetään. Kerroksen sisällä ajokerran uudelleenaloitus noston jälkeen laskeutuu ensin aiemman suoran lastuavan liikkeen lähimmässä päässä, joka on enintään yhden työkalun halkaisijan etäisyydellä ja jossa kiekon alue on jo puhdistettu, ja syöttää sisään siitä; jos tällaista päätä ei voida todistaa, edellä kuvattu sisäänajon sääntö on voimassa. Liitos- tai uudelleenaloitussiirtymä ei koskaan ylitä kerroksen syvyydellä jo tehtyä syöttöliikettä. Työkalu voi tehdä piston myös siellä, missä ohjelmassa aiemmin olevat työvaiheet (tai työvaiheen oma jäännösosuus karkealla ajokerrallaan) ovat puhdistaneet kaiken sen kiekon alta, joten rouhinnan jälkeen silittävä tasojyrsin sukeltaa suoraan sinne, missä rouhinta on poistanut aihion, sen sijaan että se tekisi rampin ylhäältä.

Offset rings -siirtorenkaiden ja Waterline-strategian kerroksissa, joiden aloitus on **Outside**, renkaaseen, johon aihion vieressä oleva ilma ulottuu, tehdään sisäänajo sivulta: työkalu laskeutuu ilmassa aihion vieressä ja ajaa sisään suoraan aihion lähimmältä reunalta rampin tai kierukan sijaan. Tätä sisäänajoliikettä käytetään vain, kun se on todistetusti vapaa koko aihion ääriviivaan nähden eikä ylitä kerroksen omaa lastuavaa rataa; muuten rengas säilyttää edellä kuvatun sisäänajon. Näiden kerrosten renkaat kirjoitetaan postprosessorissa sovitettuina kaarina, ei monina lyhyinä viivoina.

Kun **Entry positions (pre-drilled)** on käytössä, tavallisen porrastuksen jokainen kerros tekee piston suoraan alas todistettuun reikään, jonka aiempi Drill-poraus on tehnyt samassa työkappaleen kiinnityksessä; katso [Esiporattu sisäänajo](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraftin 3D-taskun rouhinta: waterline-kerrokset poistavat aihiota kaarevan kupolipinnan yläpuolelta](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Näkymä samansuuntaisista silitysajoista, jotka seuraavat kaarevaa pintaa.](../../../operation-paths.svg#Finish3D)

**Käyttötarkoitus:** 3D-pintojen silitys pallojyrsimellä ilmoitettuun toleranssiin. Yksi työvaihetyyppi sisältää kaikki silityskuviot; valitse kuvio pinnan muodon mukaan. Käytä sitä, kun 3D Pocket -taskutyövaihe on rouhinut kappaleen.

**Valinnat:** niitä ei tarvita; rata kattaa koko mallin. Boundary-asetuksilla koko mallin rata leikataan alueeseen, ja se poistuu alueelta ja palaa sinne varmuustason kautta.

**Do not touch** kohdassa **Geometry > Boundary > Boundaries** suojaa 3D Finish -työvaiheessa myös mallin pintoja tai reunaketjuja. Valitse **Pick protected**, poimi kohteet, valitse **Done**, aseta **Clearance** ja paina sitten **Apply**. CamCraft rajoittaa silitysaluetta niin, että koko työkalukokoonpano (lastu-urat, varsi ja työkalunpidin) pysyy irti suojatuista kohteista koko korkeudella lastuamissyvyyksiltä varmuustasoon asti. Varmuusetäisyys lisätään positiiviseen **Stock to leave** -arvoon. Lopputarkistus kattaa lastuavat liikkeet, sisäänajot, nostot ja pikaliikesiirtymät; vaarallinen rata hylätään, eikä sitä voi ajaa postprosessorin läpi. Suojatut kohteet pysyvät korostettuina, kun työvaihe on valittuna.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Top Z / Bottom Z | mallin yläosa / mallin alaosa: ensimmäisen renkaan taso ja viimeisen kerroksen taso |
| Korkeudet | Hyppy varmuuskorkeuden alapuolella (vetäytyminen Z) | pois |
| Työstökerrat | Kuvio | Parallel |
| Työstökerrat | Harjanteen korkeus | 0.05 |
| Työstökerrat | Jännetoleranssi | Auto: neljännes harjanteen korkeudesta |
| Työstökerrat | Sivuttaissiirto | Auto: harjanteen korkeudesta ja työkalusta harjannekaavan mukaan |
| Työstökerrat | Pienin askel | Auto |
| Työstökerrat | Ramppi ratalinjojen välillä / Renkaiden sisäänajot rampilla | pois / pois |
| Työstökerrat | Ramppikulma (ramppia käytettäessä) | 45° |
| Työstökerrat | Jyrkkien alueiden sivuttaissiirto (vain Steep and shallow) | Auto |
| Työstökerrat | Vertailupallo (vain Pencil) | Ei mitään: jokainen kovera nurkka |
| Syötöt | Reuna-ajo ensin (vain Parallel) | pois |
| Syötöt | Reuna-ajon syöttö (kun reuna-ajo on käytössä) | Auto: työvaiheen syöttö |

**Boundary pass first** lastuaa ennen Parallel-rasterin linjoja yhden työstökerran rasterin reunaa pitkin **Boundary feed** -syöttöarvolla. Jokainen linja alkaa tällöin materiaalista, jonka tämä työstökerta on jo lastunnut, joten linja ottaa vain sivuttaissiirtonsa verran. Työstökerta seuraa rasterin linjoja ympäröivää suorakulmiota. Sillä on nämä rajoitukset:

- Se toimii vain Parallel-kuvion kanssa. Kaikki muut kuviot hylätään, kun valintaruutu on päällä.
- Se vaatii pallopäisen työkalun. Tasapäinen varsijyrsin tai toroidijyrsin hylätään, kun valintaruutu on päällä.
- Suorakulmion on oltava linjojen lastuaman alueen reuna. Pyöreä tai L-muotoinen alue, tai suunta, joka on käännetty poikkeamaan alueen sivujen suunnasta, hylätään: työstökerta jättäisi osan reunasta lastuamatta. Viesti nimeää pisteen, jota työstökerta ei saavuta.
- Aloitus- ja ulosajopisteet hylätään, kun valintaruutu on päällä.
- Boundary-asetukset, poimitut pinnat ja **Do not touch**-kohteet rajaavat tätä työstökertaa kuten muitakin liikkeitä. Työstökerta ei seuraa niiden muodostamaa reunaa. Jos ne leikkaavat rasteria ja vaikuttavat näin lastuamiseen, työvaihe hylätään, kun valintaruutu on päällä: löysää niitä tai ota valintaruutu pois päältä.

Ota valintaruutu pois päältä, jos haluat generoida työvaiheen ilman tätä työstökertaa.

**Chord tolerance** -asetus (jännetoleranssi) rajoittaa virhettä, kun sovitetut suorat ja kaaret seuraavat mallia. Se on erillinen asetuksesta **Cusp height**, joka säätää työstökertojen välistä etäisyyttä. Rivi on piilotettu kuvioissa Pencil, Corner ja Geodesic, jotka eivät käytä tätä asetusta.

Kuvioissa, jotka lisäävät seinien renkaat loivien työstökertojen jälkeen, asetuksen **Passes > Steep flanks** oletusarvo on **Waterlines**. Valitse **Leave uncut** (`waterlines: false`), jos haluat ohittaa renkaat yli 45° jyrkillä rinteillä. Työvaihe varoittaa, että jyrkät rinteet jäävät lastuamatta. Tarkista jäljellä oleva materiaali ennen seuraavaa työvaihetta. Luonti hylkää työvaiheen, jos loivaa lastuamista ei ole lainkaan. Waterline, Blend ja Morph vaativat renkaat.

**Fill openings** on oletuksena **Off**: rata seuraa mallia reikineen kaikkineen. Kun annat sille leveyden, suljetut reiät ja taskut, joihin tuon levyinen kiekko ei mahdu, peitetään niiden reunaan asetettavalla kannella, joten työstökerrat kulkevat niiden yli ja niiden seinät jäävät lastuamatta. Kansi seuraa ympäröivää pintaa aukon yli, joten työstökerrat pysyvät sen kohdalla tasaisina. Jos reuna on liian korkea tai liian leveä tai siinä on liian vähän pisteitä tällaiseen sovitteeseen, aukkoon jää tasainen kansi, ja radan huomautus kertoo, monessako aukossa näin kävi. Ylileikkaustarkistus käyttää edelleen todellista mallia. Geodesic, Pencil ja Corner eivät voi täyttää aukkoja, ja ne hylätään viestillä, joka nimeää ne; tyhjennä **Fill openings** tai valitse toinen kuvio.

Kun **Ramp ring entries** on päällä, renkaan ramppi, jota ei voida tehdä, saa työvaiheen hylätyksi; sitä ei korvata suoralla sisäänpistolla, koska mikään ei osoita, että sisäänpisto väistää jäljellä olevan materiaalin. Hylkäysviesti nimeää hylätyn rampin korkeuden ("ramp entry at z ... refused" (ramppisisäänajo hylätty kyseisellä Z-korkeudella)). Käytä todistetusti vapaata lähestymistä tai toista silitysstrategiaa.

**Gap link** (`gap_link`) määrää, miten 3D Finish ylittää pinta-ajojen välisen raon. Oletusarvo **Jump** säilyttää vetäytymishypyn. **Straight** yrittää syöttöliikettä ajojen kärkikorkeuksilla ja tarkistaa pyyhkäistyn pallon mallia vasten. Jos tämä suora lastuaisi mallia, CamCraft säilyttää Jump-siirtymän. Straight ei siis takaa jatkuvaa syöttöä jokaisen raon yli. Tämä valinta koskee rasteriajoja; geodeettiset renkaat säilyttävät hyppynsä. Vanhemmissa projekteissa säilyy Jump.

Kun **Hop below clearance (Retract Z)** on päällä, kahden samalla tasolla olevan renkaan välinen siirtymä kulkee vetäytymiskorkeudella. CamCraft tarkistaa tämän siirtymän mallia vasten pyyhkäistyllä pallolla. Jos siirtymä koskettaisi mallia, se kulkeekin varmuuskorkeudella. Vain tämän siirtymän korkeus muuttuu. Siirtymä, joka väistää mallin, säilyttää vetäytymiskorkeuden. Laskeutuminen seuraavalle renkaalle tarkistetaan siltä korkeudelta, jota siirtymä käyttää.

Pallojyrsimellä ei ole lastuamissyvyyttä: tasojen väli on 2 x sqrt(työkalun säde x Cusp height), joten pallon alle jäävä harjanne on suunnilleen Cusp height -arvon suuruinen (hieman suurempi, kun Cusp height on karkea).

**Tasapäinen varsijyrsin tai toroidijyrsin (vain Waterline).** Valitse Waterline-kuvio ja anna **Stepdown**. Jokainen taso ylhäältä (Top) alas (Bottom) lastutaan kokonaisina silmukoina kappaleen ympäri suorilla liikkeillä, jotka suunnitellaan työkalun oman muodon mukaan, joten tasojen välisille loiville alueille jää porrasjälkiä. Työkalu ei tee pikaliikkeitä alempana kuin 1 mm mallin ja aihion yläpinnan yläpuolella, ja siitä se liikkuu alas ja ylös syöttöliikkeellä. Tasot suunnitellaan tuodulle hilaverkolle ja tarkistetaan sitä vasten, samoin kuin pallojyrsimen tasot: oletusarvoinen STEP-hilaverkko voi olla jopa 0.005 mm todellisen pinnan sisäpuolella, joten hilaverkosta vapaa rata voi ulottua enintään saman verran CAD-mallin sisään. Verify tarkistaa nämä lastuamiset ylileikkausten varalta todellisella työkalulla ja mittaa niiden jättämän materiaalin. Tasojen väliset porrasjäljet näkyvät harjannehuomautuksena eivätkä estä postprosessointia, joten puhdas Waterline menee postprosessorin läpi. Työkalua ahtaampaan nurkkaan jäävä materiaali nimetään ("... mm left near move <n> where the flat or bull-nose cannot form the model"), ja se estää postprosessorin ajon: käytä työkalua, jonka säde sopii nurkkaan. Kaikki muut kuviot hylkäävät nämä työkalut viestillä, joka nimeää ne. Myös aukkojen täyttö, ramppisisäänajot, suorat rakosiirtymät, annettu jännetoleranssi, alueohjaukset, poimitut pinnat, 'Do not touch' -kohteet sekä aloitus- tai ulosajopoiminnat hylätään näillä työkaluilla viestillä, joka nimeää ne.

![CamCraftin yhdensuuntaiset 3D-silitystyöstökerrat kulkevat tasaisesti pallomaisen kuvun yli pallojyrsimellä](../../../images/guide/op-3d-finish-parallel.png)

Kuviot Pattern-luettelon järjestyksessä:

- **Waterline:** vaakatasoiset renkaat vain seinillä.
- **Parallel**, **Parallel - multi**, **Scallop:** ensin linjat tasaisten alueiden yli (yhden akselin suuntaisesti, molempien akselien suuntaisesti tai lävistäjien suuntaisesti), sitten renkaat hoitavat seinät. **Ramp** on Parallel, jossa viistot sisäänajot ovat aina päällä.
- **Radial**, **Spiral**, **Morphed spiral:** keskipisteen kautta kulkevat jänteet, yksi sisäänpäin kiertyvä käyrä, tai tämä käyrä jaoteltuna sen alla olevan kaltevuuden mukaan.
- **Contour**, **Project:** mallin ääriviivan samankeskiset silmukat tai ääriviiva nostettuna pinnalle.
- **Steep and shallow:** renkaat pysyvät poissa loivilta alueilta, ja seinillä on oma välinsä (Steep stepover, jyrkkien alueiden sivuttaissiirto).
- **Blend:** linjat kattavat tasaiset alueet ja renkaat jokaisen ajon yli 30 asteen kaltevuuksilla, joten 45 asteeseen ulottuva vyöhyke lastutaan molemmilla ja rajan porrastus höylätään pois.
- **Flat:** vain pohjat.
- **Pencil**, **Corner:** kulkee jokaista koveraa nurkkaa pitkin ja puhdistaa sen, mitä paksumpi vertailupallo (Pencil) tai työvaiheen oma pallo (Corner) sinne jättää.
- **Geodesic:** renkaat, jotka etenevät mallin avoimesta reunasta ulospäin pintaa pitkin. Suljetulla solidilla ei ole avointa reunaa, ja se hylätään.
- **Morph:** waterline-renkaat sekä ohjainkäyrä jokaisen tasoparin puolivälissä.
- **Flow:** linjat pinnan oman syysuunnan mukaisesti; alueilla, joilla syysuuntaa ei ole, niistä tulee suora rasteri.

**Yleiset hylkäysviestit:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (silitys vaatii pallojyrsimen, ja nimetty työkalu on muuta tyyppiä); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (työkalu on tasapäinen varsijyrsin: silityksen Parallel-kuvio lastuaa pallojyrsimellä - valitse Waterline-kuvio ja anna sen lastuamissyvyys tai käytä pallojyrsintä); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (Waterline-silitys tasapäisellä varsijyrsimellä etenee alaspäin annetun määrän kerrallaan - aseta lastuamissyvyys); "3D finish tolerance ... mm reaches the scallop ceiling" (silityksen toleranssi saavuttaa harjanteen ylärajan); "no surface reaches within one ball radius of the requested depths" (mikään pinta ei ulotu pallon säteen päähän pyydetyistä syvyyksistä); "... needs ... levels (cap ...): refine the spacing or the tolerance" (tarvittavien tasojen määrä ylittää ylärajan: tarkenna jakoa tai toleranssia); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (rasterin linjamäärä tällä sivuttaissiirrolla ylittää ylärajan: suurenna sivuttaissiirtoa tai toleranssia); "geodesic needs an open boundary to march from - this model is a closed shell" (geodesic tarvitsee mallin avoimen reunan, josta edetä - tämä malli on suljettu kuori); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (tasaisten alueiden silitys ei löytänyt ohjelmoiduilta syvyyksiltä yhtään pohjaa, joka olisi tasainen yhden toleranssin rajoissa); "pencil reference diameter ... does not exceed the op's ball" (Pencil-vertailuhalkaisija ei ole suurempi kuin työvaiheen pallo).

3D Finish käyttää aloituspistettä ja ulosajopistettä. Niillä valitaan Parallel-rasterin nurkka, josta lastuaminen alkaa ja johon sen viimeinen työstökerta päättyy. Poiminta, jota rasteri ei voi noudattaa, hylätään viestillä, joka nimeää sen. Seinään päättyvän silitystyöstökerran lopussa voi olla vetäytyminen: tarkistus ei enää tulkitse tätä vetäytymistä kappaleen sisällä tehtäväksi pikaliikkeeksi.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Näkymä työstöradasta, joka seuraa 3D-mallin paljaita reunoja.](../../../operation-paths.svg#Deburr)

**Käyttötarkoitus:** mallin paljaiden reunojen taittaminen viistejyrsimellä: avoimen mallin reuna tai kupera taite, jossa kaksi pintaa kohtaa. Kartio asettuu taitetta vasten. Valitse se 2D Chamfer -työvaiheen sijaan, kun haluat kevyen reunan taiton mallin omille reunoille millä tahansa korkeudella; valitse 2D Chamfer, kun haluat poimituille reunoille viisteen, jonka leveys ja kulma on annettu.

**Poiminnat:** reunaketjut valitsevat vain näiden ketjujen paljaat reunat. Kun poimittuna on koko malli tai poiminnoissa ei ole yhtään reunaketjua, Deburr etsii reunat automaattisesti. Pintapoiminnat nimeävät mallin; ne eivät rajoita ajoa kyseiseen pintaan. Raja-asetukset hylätään: rajattavaa aluetta ei ole. Mitoitus ja työstökertojen määrä ovat Geometry-välilehdellä; erillistä Passes-välilehteä tai Lead in / Lead out (lähestyminen / poistumisliike) -välilehteä ei ole.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Geometria | Break mode | Constant width (tai Constant depth) |
| Geometria | Viisteen leveys | 0.5; näkyy Constant width -tilassa |
| Geometria | Murtosyvyys | 0.25; näytetään Constant depth -tilassa |
| Geometria | Murtoprofiili | Viiste (Round hylätään nykyisen viistejyrsimen kanssa) |
| Geometria | Työstökertojen määrä | 1 (1 – 100) |
| Geometria | Pienin särmäkulma | 40 astetta uudessa työvaiheessa |
| Geometria | Ohita pyöreät reiät | pois päältä; valinnainen reiän vähimmäis- ja enimmäishalkaisija |
| Geometria | Ulottumattomissa olevat särmät | Ohita huomautuksella (tai Hylkää) |
| Korkeudet | Window Top Z / Window Bottom Z | mallin yläpinta / mallin alapinta |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

Välilehdellä **Geometry** asetus **Constant width** pitää viisteen **jänteen leveyden** vakiona särmän yli mitattuna. **Constant depth** pitää vakiona kohtisuoran syvyyden alkuperäisestä särmästä viisteen pintaan. Kumpikaan ei ole suora työkalun kärjen Z-siirto: CamCraft etsii kartion kosketuskohdat kumpaankin viereiseen pintaan. Avoin reuna käyttää kohtisuoraa virtuaalista toista pintaa. Pinta, jolla ei ole kelvollista kartion kosketuskohtaa, hylätään, eikä sille määritetä likimääräistä lastuamista.

Esimerkiksi 0.5 mm:n jänteen kohtisuora murtosyvyys 90 asteen särmässä on 0.25 mm. Aseta **Number of passes** arvoon 2, niin tähän murtoon edetään kahdessa yhtä suuressa portaassa matalasta täyteen kokoon. Jokaisen työstökerran jälkeen tehdään vetäytyminen varmuuskorkeudelle ennen uutta sisäänmenoa. **Constant width** ohittaa kiilat, jotka ovat terävämpiä kuin 30 astetta; **Constant depth** ohittaa kiilat, jotka ovat loivempia kuin 150 astetta. Radan huomautukset ilmoittavat nämä ohitetut särmät.

**Window Top Z / Window Bottom Z** -tasot rajoittavat työkalun kärkeä, eivät itse särmää. Ikkunan ulkopuolelle jatkuva särmä katkaistaan särmän omaa linjaa pitkin. Jokaisen työstökerran on mahduttava: "a pass leaves the tip window" tarkoittaa, että ikkunaa on levennettävä tai työstökertoja vähennettävä. **Round** ei edelleenkään ole käytettävissä teräväkartioisella viistejyrsimellä: "a Round break profile needs a ball-tipped cutter"; valitse **Chamfer**.

**Yhteensopivuuden rikkova tiedostomuutos:** projektimuodon versio 76 tallentaa uuden murron mitoituksen. Kun version 75 tai sitä vanhempi jäysteenpoisto ladataan, sen vanha leveys kerrotaan luvulla sqrt(2), jolloin vanha särmästä mitattu etäisyys muunnetaan jänteen leveydeksi 90 asteen särmässä, ja valituksi tulee yksi Constant width -tilan Chamfer-työstökerta eli viiste. Esimerkiksi vanha 0.5 mm:n leveys muuttuu noin arvoon 0.7071 mm. Vanhemmat ohjelmaversiot eivät voi lukea uudempaa projektimuotoa; säilytä tarvittaessa vanhempi kopio ja generoi jäysteenpoisto uudelleen, jotta voit tarkistaa sen todelliset pintakosketukset ennen postprosessointia.

Välilehdellä Geometry asetus **Exclude the picked edges** lisää valitut särmäketjut poissuljettujen luetteloon. Poissuljetut särmät jäävät teräviksi, myös silloin kun ne on valittu myös lastuttaviksi. Jos poissuljettu ketju puuttuu, se hylätään, ja viesti mainitsee sen nimeltä.

Särmän vähimmäiskulma poistaa loivat kuperat taitteet automaattisesta särmäjoukosta. Reikäsuodatin jättää käsittelemättä tunnistetut pyöreiden reikien reunat, joiden halkaisija on ilmoitetulla alueella. Nämä kaksi suodatinta eivät poista erikseen valittua särmää. Jokaisesta ohitetusta ryhmästä tulee ratahuomautus. Vanhemmat tiedostot, joissa ei ole vähimmäiskulmaa, säilyttävät arvon nolla astetta, joten niiden automaattinen särmäjoukko pysyy ennallaan. Tallennettu särmäketjujen valinta lastuaa nyt vain kyseiset särmät, ja sen rata on generoitava uudelleen kerran.

**Unreachable edges** määrää, mitä tehdään särmille, jotka ovat jyrkempiä kuin mihin kartio ulottuu. **Skip with note** jättää ne käsittelemättä ja ilmoittaa ohitettujen määrän. **Refuse** pysäyttää radan luonnin, ilmoittaa määrän eikä jätä mitään rataa. Korkeusikkunan ulkopuolisia särmiä ei lasketa. Lue huomautukset ennen postprosessointia.

**Yleiset hylkäykset:** "Deburr rides its cone over the edge - it needs a chamfer mill" (jäysteenpoisto kuljettaa kartiota särmän yli ja tarvitsee viistejyrsimen); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (murto ulottuu tietylle korkeudelle kartion kylkeä; työkalun lastu-uran pituus ilmoitetaan); "deburr found no exposed edge inside the programmed window" (jäysteenpoisto ei löytänyt esillä olevaa särmää ohjelmoidun ikkunan sisältä); "deburr clearance plane below the window top - the plunge would start inside the cut" (jäysteenpoiston varmuustaso on ikkunan yläreunan alapuolella, joten pisto alkaisi lastuamisalueen sisältä).

Deburr ottaa aloituspisteen ja ulosajopisteen. Aloituspistettä lähin ketju lastutaan ensin, alkaen sen lähimmästä päästä. Ulosajopistettä lähin ketju lastutaan viimeisenä. Mahdoton valinta hylätään, ja viesti mainitsee sen nimeltä. Tämä koskee myös tilannetta, jossa aloituspiste ja ulosajopiste ovat samalla ketjulla, vaikka muita ketjuja on vielä jäljellä.

## Heikennetyn tarkkuuden mallissa

STEP-malli, joka on tuotu karkeampana kuin tuontitoiminto lupaa, merkitään heikennetyn tarkkuuden malliksi. 3D Pocket ja 3D Finish tarkistetaan silti sitä vasten, ja niiden toleransseja kiristetään sen verran, kuinka paljon karkeampi malli on: tiukemmiksi, ei koskaan väljemmiksi. Kun ylimäärä kuluttaa jonkin toleranssin kokonaan (3D Finish -työvaiheessa sen oman Cusp height -arvon), postprosessori hylkää työvaiheen: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Deburr-työvaiheen tarkistukset eivät vielä lue ylimäärää, joten se hylätään kaikissa heikennetyn tarkkuuden malleissa: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
