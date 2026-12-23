+++
title = "Sorvaustyövaiheet"
description = "Yksi osio kutakin sorvaustyyppiä kohden: mihin se on tarkoitettu, sen tärkeimmät asetukset ja oletusarvot, sen käyttämä työkalu ja hylkäykset, joihin todennäköisimmin törmäät."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu on [työvaiheiden](@/guide/operations/_index.md) valintanauhan **Turning**-ryhmän tyyppien hakuteos: Tasosorvaus, Profiilin rouhinta, Profiilin viimeistely, Uran rouhinta, Uran viimeistely, Katkaisu, Kierteitys, Viiste, Kartio, Monilastu, Muoto ja Väljennys. Valintanauha näyttää ne sorvin tai sorvaus-jyrsintäkoneen (pyörivät työkalut) dokumentissa. Itse välilehdet on kuvattu kyseisellä sivulla; siitä, mitä hylkäys yleisesti tarkoittaa, kerrotaan sivulla [Hylkäyksen lukeminen](@/guide/reference/refusals.md).

> **Jyrsinsorvauksen kaksi merkitystä.**
>
> - **Sorvaus-jyrsintä (pyörivät työkalut)**: sorvi tai monitoiminen sorvauskeskus, joka myös jyrsii revolverinsa pyörivillä työkaluilla, yleensä C-akselin ja joskus Y-akselin kanssa. Tämä on konetyyppi, jota CamCraft kutsuu nimellä **Mill-turn**: sisäänrakennettu `millturn.mch` (Multitasking 5-axis) ja valintanauhan **Mill-turning**-välilehti.
> - **Sorvaus jyrsinkoneessa**: jyrsinkone, jota käytetään sorvina. Kappale pyörii jyrsinkoneen karassa, sorvaustyökalut ovat työpöydällä, ja jokaisella työkalulla on oma nollapisteen siirtonsa. Tämä asetustila on käytettävissä MCP:n kautta tutkimuksen #2580 pohjalta. Se sallii sorvauksen ja keskilinjalla tehtävän Drill-porauksen, mutta hylkää jyrsinnän ja poikittaisreikien porauksen. Täydellinen käyttöliittymän ja postprosessoinnin työnkulku ei ole vielä käytettävissä.
>
> Tässä oppaassa ”jyrsinsorvaus” tarkoittaa aina pyörivien työkalujen konetyyppiä.

Pituudet ovat millimetreinä (tuumadokumentissa tuumina), syötöt yksikössä mm/min (in/min). Alla olevat oletusarvot ovat ne, joilla juuri luotu työvaihe aloittaa: syöttö 1200, pistosyöttö 300, varmuusetäisyys 25 aihion yläpinnan yläpuolella, kappaleen yläpinnan Z (Top of Part Z) mallin yläpinnassa, alakorkeus (kappaleen alapinnan Z, Bottom of Part Z, tai katkaisutason Z, Parting Plane Z) mallin alapinnassa ja toleranssi 0.05. Tasosorvaus on poikkeus: se alkaa aihion yläpinnasta ja tasaa alaspäin mallin yläpintaan asti. Työvaihe, jonka tyyppi on vaihdettu, säilyttää luvut, jotka sillä jo oli.

Sininen näyttää työvaiheen liikkeet, oranssi katkoviiva lähestymisen ja vetäytymisen ja harmaa työkappaleen. Nämä kaaviokuvat eivät ole generoituja NC-ratoja, eikä niillä ole mittakaavaa.

## Kaikille sorvaustyypeille yhteiset asiat

**Aloitus- ja ulosajopisteet.** Sorvaustyyppi käyttää lähtökohtana mallia, joka on pyöräytetty akselinsa ympäri: sen raja on pyörähdysprofiilin oma ääriviiva kahden korkeuden väliltä luettuna, eivätkä rajoitusasetukset (Boundary) ole voimassa. Jokainen tyyppi kierteitystä lukuun ottamatta ottaa Geometry-välilehdellä asetukset **Start point** ja **Exit point**, kumpikin piste sorvin (Z, X) -tasossa (MCP: `picks`, jossa jokainen poiminta ilmoittaa oman `z`-arvonsa, ja säde luetaan sorvausakselin suhteen). Ensimmäinen lastu alkaa aloituspisteestä, ja viimeinen lastu poistuu ulosajopisteeseen. Kun pistettä ei ole annettu, rata on sama kuin ennenkin. Kierteitys noudattaa omaa aloitussääntöään. Piste, jota ei voida käyttää, hylätään nimeltä mainiten, ja ilmoituksessa kerrotaan työvaihe ja piste:

- Tasosorvaus, Profiilin rouhinta, Profiilin viimeistely, Viiste, Kartio ja Monilastu (nirkkoteräpalaa käyttävät tyypit): pisteen on oltava tyhjässä tilassa, pikaliike sinne ja sieltä pois ei saa kulkea tangon poikki, ja syötön pisteen ja lastun välillä on pidettävä nirkko irti kappaleesta. Mahdoton piste hylätään nimeltä mainiten.
- Uran rouhinta ja Uran viimeistely: terää koskeva sääntö testaa terän leveyden, ei yhtä ympyrää. Kaikki seuraavat hylätään: piste, joka on tangon säteen sisäpuolella tai ennen tangon vapaata päätä puolen teränleveyden verran; pikaliike, joka kulkee tangon poikki; syöttöliike, jonka kaista koskettaa kappaletta jätettävällä työvaralla kasvatettuna (jolloin terän sivu menisi uran seinän läpi); syöttöliike, joka ei tule terän pituussuunnassa; sekä piste radalla, jonka terä kulkee ja jossa on kaari.
- Katkaisu säilyttää leikkausuran keskikohdan, terän molemmat kyljet ja valitun kappaleen; lopullinen leikkausuran tarkistus tehdään koko radalle. Muotosorvaus säilyttää harjaprofiilin ja säteittäisen lastun jokaisessa pohjakohdassa, ja Z-suunnan muutos kuljetaan tyhjässä tilassa valitulla säteellä. Avartaminen ottaa säteittäisessä lähestymisessä tai poistumisessa säteen keskitetyn nirkon ja seinän väliltä sekä keskitetyn nirkon säteellä Z-arvon aksiaalisen reitin varrelta. Avartaminen tarkistaa työkalun nirkon, pään ja varren kappaletta, raaka-aihiota ja jo tehtyjä lastuja vasten ja hylkää vinon reitin, jota se ei pysty todistamaan turvalliseksi. Koko teräpalan tarkistus kattaa kiinteät kappaleen kiinnitysvälineet ja pyörivät leuat, ja postprosessointi toistaa sen kiinnitysvälineen nykyistä sijoitusta vasten. Poiminta voidaan hylätä paikallisen olakkeen vieressä, koska ulkopuolisten tyyppien varmuusetäisyysvaippa on varovainen.

**Työkalu.** Kukin tyyppi tarkistaa työkalunsa tyypin: Tasosorvaus, Profiilin rouhinta, Profiilin silitys, Viiste, Kartio ja Monilastusorvaus käyttävät sorvausteräpalaa; Uran rouhinta, Uran silitys ja Katkaisu uran pistosorvaamisen terää; Kierteitys kierreteräpalaa; Muotosorvaus muototulkkia; Väljennys avarrinta. Väärä työkalu hylätään viestillä, jossa se mainitaan nimeltä ("'<tool>' is a <kind>; a <operation> operation cuts with a ...") (työvaiheen lastuaminen vaatii toisenlaisen työkalun). Teräpalan nirkon säde, terän leveys, kierreteräpalan leveys ja muotokulma sekä muototulkin kaistan leveys ja kruunun säde asetetaan työkaluun, ei työvaiheeseen.

**Karan akseli.** Sorvin ohjelmassa jokainen halkaisija ohjelmoidaan maailman Z-akselin ympäri nollapisteen siirron kautta. Kappale, jonka akseli on kallellaan maailman Z-akseliin nähden tai sivussa alkupisteestä enemmän kuin postprosessori pystyy kirjoittamaan, hylätään sekä ennen ratojen luontia että uudelleen postprosessorissa: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (kappaleen pyörähdysakseli ei ole sorvin kara: se on kallellaan maailman Z-akselista; kohdista kappaleen akseli maailman Z-akseliin ja siirrä työkappaleen nollapiste sille).

**Lastuamisnopeus ja kierrosyöttö.** Sorvausteräpalalle, uran pistosorvaamisen terälle, muototulkille tai avartimelle voidaan antaa sorvaustiedot työkalun sivulla: **Surface speed** (m/min, tuumadokumentissa ft/min), **Feed per rev** (mm/rev) ja oma **Max rpm**. Kun se on annettu, postprosessori kirjoittaa vakiolastuamisnopeuden (G96) jokaiselle sorvaustyypille paitsi kierteitykselle; ilman sitä kirjoitetaan työkalun kierrosnopeus (G97). Kierteitys ajetaan aina vakiokierrosnopeudella: synkronoitu työstökerta vaatii sen. Feeds-välilehden ehdotus lukee aihion pyörähdyshalkaisijan; kun ehdotus otetaan käyttöön, se asettaa mm/min-syöttöarvot, jotka postprosessori kirjoittaa taulukon kierrosyöttönä.

**Kierrosnopeuden yläraja.** Asetukselle voidaan ilmoittaa sen istukan tai kiinnitysholkin suurin sallittu kierrosnopeus (kappaleen kiinnityksen rivi Setups-sivulla). Vakiolastuamisnopeus rajoitetaan alimpaan seuraavista: koneen raja, työkalun raja ja tämä raja. Rajan ylittävä vakiokierrosnopeuden osuus hylätään postprosessorissa, eikä sitä koskaan rajoiteta huomaamattomasti: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Pidin.** Sorviin kiinnitetyn työkalun runko tarkistetaan jokaisessa liikkeessä aihiota vastaan sellaisena kuin aihio on sillä hetkellä; vain lastuava alue saa koskettaa materiaalia.

**Ei työkaralla.** Sorvin postprosessori pyörittää työkappaletta sorvaustyypeissä sekä karan akselilla tehtävässä Drill-työvaiheessa. Sorvin postprosessorille lähetetty jyrsintätyyppi hylätään ("a <kind> operation would be posted on the work spindle
- ..."), paitsi jos sen radalle on annettu C-kulma: silloin kyseessä on pyörivien työkalujen työstö, jossa työkalu pyörii ja työkappaletta pidetään C-akselilla.

## Tasosorvaus

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Sivukuva säteittäisistä työstökerroista, jotka tasosorvaavat pyörivän tangon päätä.](../../../operation-paths.svg#Facing)

**Käyttö:** tangon pään tasosorvaus kohtisuoraan akseliin nähden, edeten portaittain kappaleen yläpinnasta tasosorvaustasolle. Valitse se pään puhdistamiseen ennen profilointia; profiilityyppi sorvaa tankoa pitkin, ei sen pään poikki.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Tasosorvaustaso Z | 25 aihion yläpinnan yläpuolella / aihion yläpinta / mallin yläpinta |
| Korkeudet | Lastuamissyvyys (aksiaalinen syöttö porrasta kohti) | 0.5 |
| Työstökerrat | Toleranssi | 0.05 |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

Lastuamissyvyyden on pysyttävä alle kaksi kertaa teräpalan nirkon säteen suuruisena, muuten portaiden väliin jää harjanne.

**Yleiset hylkäykset:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (lastuamissyvyys ylittää nirkon ulottuman - pienennä lastuamissyvyyttä); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (tasosorvaus on kaari, ei viiva - tällainen nirkon säde on matemaattinen piste, eikä piste voi tasosorvata); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (ei tasosorvattavaa - tasosorvaustaso on sekä kappaleen että sen aihion yläpinnan tasalla tai yläpuolella); "the facing ladder would run ... stations - the stepdown is far too fine ..." (tasosorvauksen porrastukseen tulisi liikaa asemia - lastuamissyvyys on aivan liian pieni).

## Profiilin rouhinta

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Sivukuva peräkkäisistä rouhinnan työstökerroista sorvatun profiilin ulkopuolella.](../../../operation-paths.svg#ProfileRough)

**Käyttö:** ulkoprofiilin rouhinta säteittäisin portain siten, että silityslastulle jää ohut kerros. Valitse se ennen Profiilin silitystä; valitse Monilastusorvaus, kun haluat rouhinnan ja silityksen samassa työvaiheessa.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Korkeudet | Lastuamissyvyys (säteittäinen kerros porrasta kohti) | 0.5 |
| Korkeudet | Jätettävä materiaali | 0.25 |
| Työstökerrat | Toleranssi | 0.05 |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

Työkalu tekee sisäänpiston ikkunan toisessa päässä ja liukuu ulos toisesta päästä.

Profiilin rouhinta hyväksyy pyörähdyskappaleen, jossa on kartio ja suorakulmaiset olakkeet. Luonti, joka hylkäsi tällaisen mallin, koska sen normaaleilla ei ollut yhteistä pyörähdysakselia, sovittaa nyt fasettinormaalien yhteisen pisteen uudelleen tavanomaisen etäisyystoleranssin rajoissa ja käyttää uutta sovitusta vain, kun jokainen alkuperäinen kosketus pysyy kyseisen toleranssin sisällä. Suuntautumis- ja hylkäystarkistusten rajat pysyvät ennallaan, ja kappale, jossa on suuri akselin ulkopuolinen kohouma, hylätään edelleen viestillä, jossa se mainitaan nimeltä.

**Yleiset hylkäykset:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (lastuamissyvyys ylittää nirkon ulottuman: tämänsäteinen pallo puhdistaa vain tietyn paksuisen kerroksen - pienennä lastuamissyvyyttä); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (tällainen jätettävä työvara on poistettavaa ainetta - itse profiili kuuluu silityslastulle); "nothing to turn - the height window holds no length of the bar" (ei sorvattavaa - korkeusikkunaan ei osu yhtään tangon pituutta); "the roughing ladder holds no rung" (rouhinnan porrastuksessa ei ole yhtään porrasta); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (rouhinnan porrastukseen tulisi liikaa säteittäisiä portaita - lastuamissyvyys on aivan liian pieni).

## Profiilin silitys

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Sivukuva yhdestä silityksen työstökerrasta sorvattua profiilia pitkin.](../../../operation-paths.svg#ProfileFinish)

**Käyttö:** yksi teräpalan nirkon ajo valmista profiilia pitkin. Valitse se Profiilin rouhinnan jälkeen (tai kun aihio on jo lähellä valmista muotoa).

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Työstökerrat | Toleranssi | 0.05 |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

Lastuamissyvyyttä ei ole: kuviona on yksi ajo.

**Yleiset hylkäykset:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (profilointi on kaari, ei viiva - tällainen nirkon säde on matemaattinen piste, eikä piste voi kulkea profiilia pitkin); "nothing to turn - the height window holds no length of the bar" (ei sorvattavaa - korkeusikkunaan ei osu yhtään tangon pituutta); "the turned profile has nothing to ride" (sorvatussa profiilissa ei ole mitään, mitä pitkin ajaa).

## Uran rouhinta

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Sivukuva terän peräkkäisistä pistoista uran poikki.](../../../operation-paths.svg#GrooveRough)

**Käyttö:** uran tekeminen uran pistosorvaamisen terällä pisto kerrallaan siten, että seiniin ja pohjaan jää ohut kerros. Valitse se Profiilin rouhinnan sijaan, kun profiilissa on vastahellitys (ura, johon nirkolla lastuava teräpala ei ylety); viimeistele Uran silityksellä.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Korkeudet | Lastuamissyvyys | 0.5 |
| Korkeudet | Jätettävä materiaali | 0.25 |
| Työstökerrat | Toleranssi | 0.05 |
| Syötöt | Sisäänpiston syöttö | 300 |

Terän leveys on leikkausuran leveys: ura lastutaan pistojen keskikohtien mukaan ikkunan poikki.

**Yleiset hylkäykset:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (ikkuna on terää kapeampi: ura ei mahdu pyydettyyn kohtaan); "a blade of width ... cuts no band ..." (tämän levyinen terä ei lastua mitään kaistaa); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (tällainen jätettävä työvara on poistettavaa ainetta - pohja on pohja; negatiivista työvaraa ei ole); "grooving needs a positive stepdown" (uran pistosorvaaminen vaatii positiivisen lastuamissyvyyden); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (keskikohtien läpikäyntiin tulisi liikaa työstökertoja - terä on aivan liian kapea ikkunaan).

## Uran silitys

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Sivukuva terän pistoista valmiiseen uran pohjaan.](../../../operation-paths.svg#GrooveFinish)

**Käyttö:** yksi pisto kutakin keskikohtaa kohti uran pohjaan asti, ilman työvaraa. Valitse se Uran rouhinnan jälkeen.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Työstökerrat | Toleranssi | 0.05 |
| Syötöt | Sisäänpiston syöttö | 300 |

**Yleiset hylkäykset:** Uran rouhinnan ikkunaa ja terää koskevat hylkäykset sekä "nothing to groove - the height window holds no length of the bar" (ei tehtävää uraa - korkeusikkunaan ei osu yhtään tangon pituutta).

## Katkaisu

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Sivukuva yhdestä säteittäisestä katkaisuradasta kohti karan akselia.](../../../operation-paths.svg#Part)

**Käyttö:** valmiin kappaleen katkaisu irti tangosta uran pistosorvaamisen terällä katkaisutasossa. Porrastus etenee alaspäin tangon koko korkeuden läpi, ja viimeinen porras vie kärjen akselille. Valitse se viimeiseksi.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Katkaisutaso Z | 25 aihion yläpinnan yläpuolella / mallin alapinta |
| Korkeudet | Lastuamissyvyys (säteittäinen syöttö porrasta kohti) | 0.5 |
| Työstökerrat | Toleranssi | 0.05 |
| Työstökerrat | Kappale on | Katkaistu pala |
| Työstökerrat | Takapään työvara | 0 |
| Syötöt | Sisäänpiston syöttö | 300 |
| Tangonsyöttölaite | Lataa tanko ennen lastuamista / Tangon eteneminen | pois / Syöttölaitteen vaste |
| Tangonsyöttölaite | Poista kappale lastuamisen jälkeen / Siirto apukaralle | pois / pois |
| Tangonsyöttölaite | Kosketusjärjestelmän raja-arvo | Pois |

**The part is** valitsee, kumpi pala on valmis kappale. **Cut-off piece** säilyttää vapaasta päästä katkaistun palan. **Chuck piece** säilyttää istukkaan jäävän palan ja lastuaa tyngän irti vapaasta päästä. Koko leikkausura pysyy katkaisutason hukkapalan puolella.

**Back stock** siirtää koko leikkausuran poispäin katkaisutasosta. Kappaleen päätypintaan jää tämän verran materiaalia myöhempää tasosorvauksen työstökertaa varten. Arvo nolla asettaa terän kyljen katkaisutasolle.

Tangonsyöttölaite-välilehti ei muotoile mitään työstörataa: se määrää, mitä signaaleja postprosessorin tuottama ohjelma antaa lastuamisen yhteydessä. **Transfer to sub-spindle** hylätään ohjelman tarkistusportissa koneella, jolle ei ole ilmoitettu toista karaa. **Probe budget** lisää postprosessoituun ohjelmaan valmiin kappaleen mittauksen, ja postprosessori pidättää ohjelman, kun materiaalia on mallin yläpuolella enemmän kuin tämä raja-arvo.

**Yleiset hylkäykset:** "nothing to part - the parting plane stands off the end of the bar" (ei katkaistavaa - katkaisutaso on tangon pään ulkopuolella); "nothing to part - the parting plane stands in the air past the bar's top" (ei katkaistavaa - katkaisutaso on ilmassa tangon yläpään yläpuolella); "parting needs a positive stepdown" (katkaisu vaatii positiivisen lastuamissyvyyden).

## Kierteitys

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Näkymä synkronoiduista ruuvimaisista kierteityksen työstökerroista pyörivällä tangolla.](../../../operation-paths.svg#Threading)

**Käyttö:** mallinnetun kierteen (pyörähdyspinnaksi muodostettu V-profiili) yksiteräinen kierteitys kierreteräpalalla, työstökerroilla, joiden syvyys kasvaa. Jokainen työstökerta kulkee kohti istukkaa.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Työstökerrat | Toleranssi | 0.05 |
| Työstökerrat | Nousu | 2 |
| Työstökerrat | Syvyys | 1.08 |
| Työstökerrat | Syvyyssyöttö | 0.4 |
| Työstökerrat | Kätisyys | Oikeakätinen |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

V-muodon kulma tulee työkalusta (sen muotokulmasta), ei työvaiheesta. Oikeakätisessä kierteessä postprosessori käyttää koodia M03 ja vasenkätisessä koodia M04, jolloin teräpala asennetaan vastakkaista pyörimissuuntaa varten. Kierteitykselle postprosessori kirjoittaa vakiokierrosnopeuden (G97).

**Repeat each depth**, joka on Passes-välilehdellä oletuksena pois päältä, toistaa jokaisen rouhintakerran samalla syvyydellä, samalla kierteen kyljellä ja samassa kierukan vaiheessa. Se ei toista silityskertoja eikä pohjan jälkiajokertoja. G32/G33-tuloste sisältää nämä toistetut työstökerrat; Fanucin ja Tormach PathPilotin G76-työkierrot hylkäävät tämän asetuksen, koska niiden työkierrot lastuavat jokaisen rouhintasyvyyden vain kerran.

Kun postprosessorin Fanuc **G76** -asetus on käytössä, silityksen työvara ja jälkiajokertojen määrä kuvaavat varmennettuja työstökertoja. Metrinen oletuskierre kirjoittaa nyt `R0.4` eikä `R0`, jotta vältetään ylimääräinen täyden syvyyden työstökerta. G32 on edelleen oletustuloste. G76 hylkää vuorottelevan asettosyötön, yhden työstökerran kierteen ja kaksinkertaistetun kylkikulman, joka on jokin muu kuin 0, 29, 30, 55, 60 tai 80 astetta. Se hylkää myös pyöristetyistä osoitearvoista muodostuvan lastunjaon, joka ei voi vastata varmennettua työstökertojen määrää. Nämä ovat ohjelmistotarkistuksia; Fanucin G76-kylkisyötön toiminta vaatii vielä koeajon ohjauksella. Lue ohjelma ja varmista ohjauksen työkierto ennen koneistusta.

Kierrelaskennan ydin hylkää nousun, syvyyden tai asettosyötön, joka ei ole äärellinen ja positiivinen, sekä syötön tai sisäänpistosyötön, joka ei ole äärellinen, ja nimeää hylätyn arvon. Se ei kirjoita niille liikkeitä.

**Yleisimmät hylkäykset:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (ei kierteitettävää – ikkunassa ei ole tangon pinnasta alaspäin laaksoa: kierteitys lastuaa MALLINNETUN kierteen); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (teräpala ei sovi nousuun – V on leveämpi kuin ura, joka sillä pyydettiin lastuamaan); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (kierre ulottuu tällä tangon harjan säteellä akselin ohi); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (kierteessä ei ole sen oman toleranssin puitteissa laaksoa, jonka voisi erottaa harjasta – syvennä kierrettä tai tiukenna toleranssia); "the bar's axis stands ... degrees off the spindle ..." (tangon akseli on vinossa karaan nähden); "the thread would run more than ... turns ..." (kierteeseen tulisi liian monta kierrosta); "threading needs a positive pitch" (kierteitys vaatii positiivisen nousun) (tai syvyyden tai asettosyötön).

## Viiste

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Sivukuva sorvauksen työstökerrasta mallinnetun viisteen yli.](../../../operation-paths.svg#Chamfering)

**Käyttötarkoitus:** mallissa jo olevan viisteen ajaminen annetussa kulmassa sorvausteräpalalla. Valitse se Profile Finish -toiminnon sijaan, kun haluat lastuta yhden mallinnetun kartion erikseen kapean ikkunan sisällä.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Työstökerrat | Toleranssi | 0.05 |
| Työstökerrat | Kulma lieriöstä | 45° |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

**Yleisimmät hylkäykset:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (malli ei ole tässä ikkunassa annetun kulman mukainen viiste – sen pinta poikkeaa määritetystä kartiosta; mallinna pinta tai rajaa ikkuna siihen); "a chamfer of ... degrees is a face - facing is its own kind" (tällä kulmalla viiste on tasopinta – tasosorvaus on oma lajinsa); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (tällä kulmalla viiste on lieriö – tämä laji käsittelee vain kartioita).

## Kartio

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Sivukuva sorvauksen työstökerrasta mallinnettua kartiota pitkin.](../../../operation-paths.svg#TaperTurning)

**Käyttötarkoitus:** kahden annetun halkaisijan välisen mallinnetun kartion ajaminen sorvausteräpalalla.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Työstökerrat | Toleranssi | 0.05 |
| Työstökerrat | Alahalkaisija / Ylähalkaisija | 20 / 16 |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

Halkaisijat ovat lupaus, joka mallin on pidettävä toleranssin rajoissa.

**Yleisimmät hylkäykset:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (malli ei ole määritetty kartio – sen pinta poikkeaa kartion linjasta; rouhi tanko lähelle sitä tai profiloi kartio malliin); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (halkaisija ei ole kelvollinen mitta – kartion päät ovat akselilla tai ...); "a taper that stands on the axis at both ends is a line, not a part ..." (kartio, jonka molemmat päät ovat akselilla, on viiva eikä kappale).

## Monivaiheinen ajo

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Sivukuva rouhinta- ja silityskerroista sorvattua profiilia pitkin.](../../../operation-paths.svg#MultiPassTurning)

**Käyttötarkoitus:** ulkoprofiilin rouhinta ja silitys yhdessä työvaiheessa: ensin Profile Rough -porrastus ja sitten silitysajot, jotka jakavat jätetyn työvaran keskenään. Valitse se Profile Rough- ja Profile Finish -parin sijaan, kun yksi työkalu tekee molemmat.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Työstökerrat | Toleranssi | 0.05 |
| Työstökerrat | Lastuamissyvyys | 0.5 |
| Työstökerrat | Jätettävä materiaali | 0.25 |
| Työstökerrat | Silityskerrat | 3 |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

**Yleisimmät hylkäykset:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (monivaiheinen sorvaus ilman silitysajoa jättää työvaran koneistamatta – profiili kuuluu silitykselle); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (näin monta silitysajoa on kiillotussarja eikä sorvausohjelma – laji rajoittaa porrastusten määrää); sekä Profile Rough -toiminnon hylkäykset, jotka koskevat lastuamissyvyyttä ja jätettävää työvaraa.

## Muoto

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Sivukuva muototyökalusta, joka tekee sisäänpiston kaarevaan uraan.](../../../operation-paths.svg#FormTurning)

**Käyttötarkoitus:** mallinnetun muodon (kaarevapohjaisen pyörähdysuran) pistäminen muototerällä, jonka hiottu kaari vastaa sitä. Valitse se Groove Rough -toiminnon sijaan, kun pohja on kaari, joka on hiottu muototerään.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Työstökerrat | Toleranssi | 0.05 |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

Asetettavaa syvyyttä ei ole: malli määrää sen, ja kaari tulee työkalusta.

**Yleisimmät hylkäykset:** "nothing to form - no surface stands ... down from the bar in this window ..." (ei muotoiltavaa – tässä ikkunassa ei ole pintaa tangosta alaspäin); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (tällä säteellä kaari ei ole kaari lainkaan – tasainen pohja tehdään leveällä terällä); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (näin leveä kaistale on hiottu oman kaarensa ulottuman yli – hio kapeammaksi tai tee kaaresta loivempi); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (ikkunassa on enemmän muotopintoja kuin tämä laskentaydin ohjelmoi yhteen työvaiheeseen; jaa ikkuna); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (laaksoon sopiva kaari on akselilla tai menee sen läpi – se on reikä, ja reiät kuuluvat avartamiseen).

## Väljennys

<!-- catalog:examples:start -->
**Esimerkkitapaukset**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Sivukuva avartimesta, joka seuraa olemassa olevan reiän seinää.](../../../operation-paths.svg#BoringTurning)

**Käyttötarkoitus:** kappaleessa jo olevan reiän sisäseinän sorvaaminen avartimella, joka kulkee seinää pitkin nirkollaan. Valitse se mallissa olevalle sisähalkaisijalle; jos malli on akselilla umpinainen, toiminto hylätään, koska avartaminen ei poraa.

| Välilehti | Asetus | Oletus |
|---|---|---|
| Korkeudet | Varmuusetäisyys Z / Kappaleen yläpinta Z / Kappaleen alapinta Z | 25 aihion yläpinnan yläpuolella / mallin yläpinta / mallin alapinta |
| Työstökerrat | Toleranssi | 0.05 |
| Syötöt | Syöttö / pistosyöttö | 1200 / 300 |

Reiän mitta määräytyy avartimen nirkon säteestä, joka asetetaan työkalulle.

**Yleisimmät hylkäykset:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (ei avarrettavaa reikää – ikkunassa ei ole avointa reikää: akselilla on umpimetallia, eikä poraaminen kuulu tähän työvaiheeseen); "the window's bottom stands within the nose's reach of the hole's floor ..." (ikkunan alareuna on nirkon ulottuman sisällä reiän pohjasta); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (ikkunan yläreuna on nirkon ulottuman sisällä katosta – laske ylä-Z enintään annettuun arvoon); "nothing to bore - the window holds no wall off the axis" (ei avarrettavaa reikää – ikkunassa ei ole seinää akselin ulkopuolella).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
