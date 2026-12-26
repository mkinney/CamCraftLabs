+++
title = "Vianetsintä"
description = "Etsi näkemäsi viesti ja selvitä, mitä se tarkoittaa ja miten asia korjataan."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Tämä sivu on järjestetty sen mukaan, mitä näet. Etsi viesti (tai sen alku; kulmasulkeissa olevat kohdat täydentyvät työvaiheesi, työkalusi tai lukujesi mukaan), lue, mitä se tarkoittaa, ja toimi sitten korjausohjeen mukaan. Hylkäysten taustalla olevat säännöt: katso [Hylkäysviestin lukeminen](@/guide/reference/refusals.md).

## Sovellus ei avaa ikkunaa

### `no GPU adapter could render to this window`

**Merkitys.** CamCraft piirtää näytönohjaimella, eikä yksikään sen kokeilemista sovittimista pystynyt esittämään kuvaa ikkunaan. Viestissä luetellaan seuraavaksi, mitä kokeiltiin ja mitä ohitettiin.

**Syyt.** Vanha tai puuttuva näytönohjaimen ajuri; etätyöpöytä tai virtuaalikone, jossa ei ole GPU:ta; ajuri, joka toimii vain yhdellä grafiikan taustajärjestelmällä.

**Korjaus.**
1. Päivitä näytönohjaimen ajuri ja käynnistä sovellus uudelleen.
2. Valitse taustajärjestelmä: käynnistä CamCraft valitsimella `--gpu-backend dx12`, `metal`, `vulkan` tai `gl`, tai aseta ympäristömuuttujan `CAMCRAFT_GPU_BACKEND` arvoksi jokin niistä. Valitsin ohittaa muuttujan.
3. Jos käytetty kortti on väärä, nimeä haluamasi kortti valitsimella `--gpu <part of its name>` (tai muuttujalla `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Merkitys.** Pyytämäsi taustajärjestelmä ei ole mikään näistä neljästä. CamCraft ei valitse hiljaisesti toista, vaan kieltäytyy ja mainitsee viestissä pyydetyn nimen.

**Korjaus.** Korjaa kirjoitusasu kohdassa `--gpu-backend` tai `CAMCRAFT_GPU_BACKEND`. Valitsin, jolta puuttuu arvo (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`), hylätään samalla tavalla: anna sille arvo.

## Työpöytä jumittuu tai käynnistyy uudelleen, kun CamCraft avautuu (Linux, kaksi GPU:ta)

**Merkitys.** Koneessasi on useampi kuin yksi näytönohjain, ja CamCraft piirsi ikkunansa erillisellä näytönohjaimella, johon ei ole kytketty näyttöä, kun taas näyttösi ovat kiinni toisessa kortissa (usein suorittimeen sisäänrakennetussa). Jotkin Wayland-työpöydät eivät pysty ottamaan kuvaa kortilta, joka ei ohjaa mitään näyttöä. Ilmiö on havaittu pöytäkoneessa, jossa oli KDE Plasma 6.8 ja Intel Arc -kortti: työpöytä kirjaa lokiin `Vulkan device lost` ja voi kaatua, mikä sulkee kaikki avoimet ikkunat. Muut samaa korttia käyttävät ohjelmat tekevät samoin, esimerkiksi `vkcube`, joten syy on työpöydässä ja näytönohjaimen ajurissa, ei CamCraftissa.

Loki (`camcraft.log`) kertoo, mitä korttia käytettiin. Jos toinen kortti oli saatavilla, lokissa on myös rivi, joka alkaa `gpu: drawing on the discrete`.

**Korjaus.** Valitse kortti, johon näyttösi on kytketty:
1. Käynnistä CamCraft valitsimella `--gpu <part of its name>`, esimerkiksi `--gpu "UHD Graphics 630"`, tai aseta muuttujaan `CAMCRAFT_GPU` sama teksti. Nimet näkyvät lokin `gpu: seen`-riveillä.
2. Tai suorita se X11:n kautta Waylandin sijaan, jolloin erillinen näytönohjain pysyy käytössä: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU-laskenta siirtyy varalle suorittimeen (CPU)

Lokissa voi näkyä `uncaptured GPU error` tai `GPU compute device lost`. Jaettu laskentalaite pysyy tällöin poissa käytöstä prosessin loppuun asti. CamCraft säilyttää ensimmäisen vian syyn, kirjaa sen lokiin kerran ja käyttää myöhemmissä aihion lastuamislaskelmissa suoritinpolkua. Se ei yritä toistuvasti luoda vikaantunutta laskentalaitetta uudelleen.

Jos haluat käynnistää niin, että laskenta on pois käytöstä, aseta `CAMCRAFT_GPU_COMPUTE=off` ennen CamCraftin käynnistämistä. Tämä ei valitse sovitinta, joka piirtää ikkunan. Laskennan siirtyminen suorittimelle ei auta toipumaan kaikista näytönohjaimen ajurin vioista: jos ikkunaa ei voida piirtää, käytä yllä olevia ikkunan vianetsintävaiheita. Suorittimelle siirtyminen ei ohita varmennusta eikä takaa koneen turvallisuutta.

## Postprosessointi

Kaikki nämä näkyvät **Post refused**-ikkunassa; tiedostoon ei kirjoitettu mitään.

### `no operations to post`

**Merkitys.** Asiakirjassa ei ole yhtään kirjoitettavaa työvaihetta.

**Korjaus.** Lisää työvaihe, generoi se ja aja postprosessori uudelleen.

### `no operations to post: every operation is suppressed`

**Merkitys.** Työvaiheita on, mutta ne kaikki on kytketty pois, joten ohjelma olisi tyhjä.

**Korjaus.** Ota takaisin käyttöön ne työvaiheet, joiden pitää olla ohjelmassa.

### `<operation>: no toolpath yet - generate it first`

**Merkitys.** Työvaihetta ei ole koskaan generoitu, joten postprosessorille ei ole mitään käsiteltävää.

**Korjaus.** Valitse työvaihe ja napsauta **Generate**, ja aja sitten postprosessori uudelleen.

### `<operation>: inputs moved since generation - regenerate before posting`

**Merkitys.** Työvaiheen työstörata on vanhentunut. Malli, aihio, työkalu, nollapisteen siirto tai työvaiheen omat asetukset muuttuivat sen generoinnin jälkeen. Työvaiheen sivulla sama tila näkyy merkintänä `Stale` syineen.

**Korjaus.** Valitse työvaihe ja napsauta **Generate**. Löydät kaikki vanhentuneet työvaiheet etsimällä merkintää `Stale` työvaiheiden sivuilta. Myös työkalukirjastotiedostosta ladattu samanniminen työkalu tekee sitä käyttävät työvaiheet vanhentuneiksi: generoi ne uudelleen.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Merkitys.** Työkalu, jolla työvaihe luotiin, on poistettu, se ei ole enää työkalu, tai sillä ei voi tehdä tämäntyyppisen työvaiheen lastuamista (viesti nimeää, mitä työvaihe tarvitsee). Uudelleengenerointi ei auttaisi, joten postprosessorin ajo estetään ja viestissä mainitaan estyksen kohde nimeltä.

**Korjaus.** Avaa työvaihe, valitse sopiva työkalu sen Geometry-välilehdellä (tai lisää työkalu uudelleen) ja napsauta **Generate** uudelleen.

### `<operation>: tool <n> is not in the library`

**Merkitys.** Työvaiheen työkalun numero ei ole asiakirjan työkalukirjastossa.

**Korjaus.** Lisää työkalu tai valitse työvaiheelle toinen, ja generoi sitten uudelleen.

### `post blocked - <operation>: <n> warning(s): ...`

**Merkitys.** Työvaiheen omat tarkistukset löysivät sen työstöradasta jotain vaarallista. Merkityt liikkeet näkyvät korostettuina näkymäikkunassa. Alla olevissa kohdissa selitetään yleiset varoitukset.

**Korjaus.** Lue varoitukset, korjaa kussakin mainittu asetus tai geometria ja generoi uudelleen.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Merkitys.** Koko ohjelman simuloinnissa havaittiin, että kappaleesta on poistettu materiaalia tietyssä määrässä ruudukon soluja; viesti kertoo suurimman syvyyden ja sen sijainnin.

**Syyt.** Liian pieni tai negatiivinen työvara; nurkkaan liian suuri työkalu; aihio tai malli sijoitettu väärin toisiinsa nähden; aiemman työvaiheen työstörata, joka lastuaa valmiiseen pintaan.

**Korjaus.**
1. Suorita **Simulate** ja **Deviate** nähdäksesi, missä kohdassa.
2. Korjaa työvaihe, joka tekee lastuamisen siinä kohdassa (tarkista sen työvara, työkalu ja syvyydet), ja generoi se uudelleen.
3. Aja postprosessori uudelleen.

### `stock sim did not judge this program: ...`

**Merkitys.** Aihion simulointi ei pystynyt tarkistamaan ohjelmaa, joten CamCraft ei voi todeta sitä turvalliseksi. Kun mikään muukaan tarkistus ei kata työvaiheita, postprosessorin ajo hylätään eikä ohjelmaa päästetä läpi arvioimattomana.

**Korjaus.** Lue kaksoispisteen jälkeen mainittu syy. Tyypillisiä syitä ovat puuttuva aihio (katso alempana kohta `no stock yet`) tai työvaihe, jolla ei ole tuoretta tulosta: määritä aihio, generoi mainitut työvaiheet uudelleen ja aja postprosessori uudelleen.

### `<operation> carries no generator-time verify verdict`

**Merkitys.** Työvaiheen työstörata generoitiin ilman generoinnin yhteydessä tehtävää turvallisuustarkistusta, joten mikään ei ole arvioinut sitä.

**Korjaus.** Generoi työvaihe uudelleen.

## Työvaiheet vanhenevat päivityksen jälkeen

Uusi ohjelmistoversio voi korjata työstöratageneraattorin vian. Kun tällainen korjaus muuttaa työstörataa, jokainen välimuistissa oleva työstörata, jonka projekti tallensi ennen korjausta, näkyy kerran vanhentuneena. Generoi nämä työvaiheet uudelleen ennen kuin ajat postprosessorin. Näin vanha virheellinen liike ei voi koskaan päätyä huomaamatta postprosessorin tulosteeseen.

## Verify-varoitukset (törmäykset)

Nämä näkyvät työvaiheen sivulla ja näkymäikkunassa ja estävät postprosessorin ajon.

### `shank/holder at move <n> collides with the uncut stock` (tai `... the part or an island`)

**Merkitys.** Työkalun varsi tai pidin ulottuu materiaaliin kyseisessä liikkeessä: työkalu on liian lyhyt syvyyteen nähden, tai pidin on liian leveä tilaan nähden.

**Korjaus.** Käytä pidempää työkalua tai suurempaa ulottumaa pitimestä (**Tools**, työkalun pidin ja pituus), hoikempaa pidintä tai pienempää lastuamissyvyyttä, ja generoi uudelleen.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Merkitys.** Pidin tulee lähemmäs valmista kappaletta tai työstämätöntä aihiota kuin sen varmuusetäisyys on.

**Korjaus.** Sama kuin edellä: suurempi ulottuma pitimestä tai pienempi pidin.

Myös ulkoisen ohjelman (ohjelman, jota CamCraft ei ole generoinut) NC-simulointi lukee työkalun sellaisena kuin se on asennettu: sen ulottuman pitimestä, sen piirretyn kaulan ja sen pitimen rungon valmista kappaletta vasten arvioituina, ei pelkkänä lieriönä. Siksi pitimen kaulus, joka osuu kappaleeseen tällaisessa ohjelmassa, raportoidaan simuloinnin runkoa koskevana havaintona, eikä se mene hiljaa läpi.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Merkitys.** Nopea liike kulkisi aihion läpi eikä sen yläpuolelta. Liike on varmuusetäisyyden tason alapuolella, tai se on varmuusetäisyyden tasossa ja itse taso on aihion sisällä. Jälkimmäisessä tapauksessa työvaiheessa on lisäksi huomautus `Clearance in stock: ...` korkeuksineen.

**Korjaus.** Nosta varmuusetäisyyden korkeus työvaiheen Heights-välilehdellä aihion yläpintaan tai sen yläpuolelle ja generoi uudelleen. Aihion tasojyrsintä matalammaksi aiemmassa työvaiheessa ei korjaa varmuusetäisyyden tasoa, joka on aihion sisällä: työvaiheen ensimmäisen liikkeen on silti ohitettava aihio sellaisena kuin se oli alussa (katso alempana ensimmäistä pikaliikettä koskeva kohta).

Postprosessoidun tai ulkoisen ohjelman NC-simulointi suorittaa aihion lastuamisen ohjelman järjestyksessä ja arvioi jokaisen pikaliikkeen sitä aihiota vasten, jonka aiemmat liikkeet jättävät, joten myös pikaliike vielä lastuamattomaan aihioon löydetään siinä. Pikaliike, johon tarkistus ei ehtinyt budjettinsa puitteissa, näkyy tekstinä "rapid move <n> was not judged (station budget spent)" (liikettä ei arvioitu). Se ei tarkoita hyväksyntää.

### `tool meets the part on rapid move <n>`

**Merkitys.** Työkalu, sen varsi tai pidin koskettaa valmista kappaletta nopeassa liikkeessä. Liike voi olla nosto tai lasku, ei vain sivuttaissiirto. Tämä ei ole sama kuin edellä oleva aihiota koskeva ilmoitus: varmuusetäisyyden taso voi olla oikein. Diagnostiikka näyttää valmiiseen kappaleeseen osuvat pikaliikkeet omana ryhmänään, erillään aihioon osuvista pikaliikkeistä, kunkin liikenumeroineen. MCP `verify` raportoi lajin `rapid_in_part`. Havainto estää postprosessorin ajon.

**Korjaus.** Valitse nimetty liike näkymäikkunassa. Siirrä sisäänajo tai siirtymäliike kauemmas valmiista kappaleesta, nosta vetäytymisen tai varmuusetäisyyden korkeutta tai käytä lyhyempää tai hoikempaa työkalukokoonpanoa. Generoi sitten uudelleen.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Merkitys.** Työkalunvaihdon jälkeen kone ei tiedä, missä kohtaa työpöydän tasossa työkalu on. Se ajaa ensin ylös tai alas varmuusetäisyyden korkeudelle ja siirtyy sitten tällä korkeudella työvaiheen aloituskohtaan. Tämä liike voi kulkea minkä tahansa aihion kohdan tai minkä tahansa kappaleen kiinnitysvälineen yli. (Haas-postprosessori ajaa sen sijaan ylös koneen turvalliselle korkeudelle, kun konetiedosto ilmoittaa sellaisen, ja laskeutuu työvaiheen aloituskohdassa. Tarkistus on sama.) Tässä varmuusetäisyyden korkeus `Z<h>` on alempana kuin aihion tai kappaleen kiinnitysvälineen yläpinta (`Z<t>`), joten liike voisi törmätä siihen. Tarkistus lukee koko aihion sellaisena kuin se oli alussa sekä asetuksen jokaisen kappaleen kiinnitysvälineen, sijaitsivatpa ne missä tahansa, koska paikkaa, josta työkalu tulee, ei tunneta. Kallistetussa (3+2) työvaiheessa korkeudet mitataan kallistetun työkalun suunnassa kallistetun tason alkupisteestä.

**Korjaus.** Nosta varmuusetäisyyden korkeus työvaiheen Heights-välilehdellä arvon `Z<t>` yläpuolelle ja generoi uudelleen. Tämä koskee myös työvaihetta taskussa, jossa aiempi työvaihe on jo suorittanut lastuamisen: sen varmuusetäisyyden korkeuden on silti ylitettävä aihion yläpinta sellaisena kuin se oli alussa sekä jokaisen kappaleen kiinnitysvälineen yläpinta.

Postprosessorin ajo ja **Verify** tekevät tämän tarkistuksen uudelleen kappaleen kiinnitysvälineitä ja aihiota vasten sellaisina kuin ne nyt ovat, ilman uudelleengenerointia. Kappaleen kiinnitysväline, jonka lisäät tai jota korotat Generate-toiminnon jälkeen, havaitaan postprosessorin ajossa, ja kappaleen kiinnitysväline, jonka siirrät pois ensimmäisen liikkeen tieltä, ei enää estä postprosessorin ajoa. Jos tämä uusi luenta ei pääse loppuun tai ei pysty arvioimaan koneen työpöytää, viimeisimmän Generate-toiminnon arviot jäävät voimaan, ja postprosessorin ilmoitusrivi kertoo sen. Työvaiheen sivu näyttää viimeisimmän Generate-toiminnon arvion, kunnes työvaihe generoidaan uudelleen.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Merkitys.** Sama tarkistus kuin edellisessä kohdassa, kallistetussa (3+2) työvaiheessa. Korkeudet mitataan kallistetun työkalun suunnassa. `<h>` on varmuusetäisyyden korkeus sellaisena kuin työvaihe sen asettaa, ja `<t>` on aihion tai kappaleen kiinnitysvälineen korkein nurkka samalla tavalla mitattuna. Korkein nurkka on sillä puolella, jota kallistus nostaa, joten se voi olla korkeammalla kuin aihion yläpinta aihion ollessa pystyssä.

**Korjaus.** Nosta varmuusetäisyyden korkeutta työvaiheen Heights-välilehdellä vähintään `<d>` mm ja generoi uudelleen.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Merkitys.** Työkalu, pidin tai pikaliike osuu asetuksen koneruuvipuristimeen, kiinnittimeen tai muuhun kappaleen kiinnitysvälineeseen. Tarkistus käyttää työkalua sellaisena kuin se on asennettu: ulottuma pitimestä, piirretty kaula ja pitimen runko. Postprosessoidun ohjelman NC-simulointi arvioi saman asennetun muodon kappaleen kiinnitysvälineitä vasten.

**Korjaus.** Siirrä kappaleen kiinnitysvälinettä tai muuta sen kokoa asetuksen Fixtures-sivulla, tai muuta työvaihetta niin, että se pysyy siitä erillään (pidempi työkalu, erilainen lähestyminen), ja generoi uudelleen.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Merkitys.** Asetuksessa on kappaleen kiinnitys, ja kappaleen kiinnitysvälineiden tarkistus suoritettiin ilman karan koteloa, koska konetiedosto ei ilmoita sille kokoa (tai konetta ei ole asennettu: rivillä lukee silloin "no machine is mounted" (konetta ei ole asennettu)). Työkalu, varsi ja pidin tarkistettiin. CamCraft ei koskaan oleta kotelon kokoa. Sekä varmennusraportti että NC-simulointi antavat tämän rivin. Se on "not judged" (ei arvioitu) -rivi, ei hyväksyntä.

**Korjaus.** Ilmoita karan rungon halkaisija ja pituus koneen karapäässä (`body_diameter` ja `body_length` tiedostossa `.mch`) tai asenna kone, joka ilmoittaa ne, ja varmenna uudelleen. Tarkista siihen asti koneella karan kotelon ja kappaleen kiinnityksen välinen varmuusetäisyys.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Merkitys.** Asetuksessa on kappaleen kiinnitys, ja konetiedosto ilmoittaa vain karan nokan (`body_nose_only: true`). Kappaleen kiinnitysvälineiden tarkistus arvioi työkalun, varren, pitimen ja nokan, mutta ei nokan yläpuolella olevaa leveämpää karapäätä. Tormach PCNC 770- ja PCNC 1100 -tiedostot antavat tämän rivin: Tormach julkaisee niiden nokan koon, mutta ei karapään koko muotoa. Se on "not judged" (ei arvioitu) -rivi, ei hyväksyntä.

**Korjaus.** Tarkista koneella karapään ja korkeiden kiinnitysvälineiden välinen varmuusetäisyys. Jos tunnet karapääsi muodon, ilmoita omassa konetiedoston kopiossasi runko, jonka sisään se mahtuu, ja poista `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Merkitys.** Envelope-varmentaja tarkisti tasapäisen varsijyrsimen tai nurkkapyöristetyn jyrsimen suorat lastuamisliikkeet työkalun ollessa pystyssä mallin solidia vasten sen varalta, leikkaavatko ne mallin sisään (kaariliikkeet ja kallistetut liikkeet hylätään varmuuden vuoksi malliin leikkaavina), mutta se ei mitannut näiden jyrsimien jäljelle jättämää työvaraa. Se mittaa sen 3D Finish Waterline -työvaiheelle sen ilmoitetulla lastuamissyvyydellä; näet tämän varoituksen silloinkin, kun mallissa on enemmän pintoja kuin tarkistus näytteistää tai kun tasojen alueella on alaspäin osoittava pinta. MCP `verify` raportoi tämän lajina `rest_unjudged`.

**Korjaus.** Koska mittaamatonta jäljelle jäävää työvaraa ei koskaan käsitellä nollana, tämä varoitus estää postprosessorin ajon. Käytä Envelope-silitystyövaiheissa pallojyrsintä tai tarkista työvaiheen tila ja työkalun laji ennen postprosessorin ajoa.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Merkitys.** 3D Finish Waterline tasapäisellä varsijyrsimellä tai nurkkapyöristetyllä jyrsimellä jättää työvaraa, johon jyrsin ei yllä: jos se asetettaisiin koskettamaan mallia siinä kohdassa, se lastuaisi viereiseen pintaan. Tavallinen syy on sisänurkka, jonka säde on pienempi kuin työkalun. Luku on suurin jäljelle jäänyt työvara, mitattuna tämän työvaiheen lastuamisliikkeistä. MCP `verify` raportoi tämän lajina `rest_unformed`.

**Korjaus.** Varoitus estää postprosessorin ajon, vaikka myöhempi työvaihe työstäisi nurkan. Käytä työkalua, jonka säde ei ole suurempi kuin nurkan säde.

## Koneen raja-arvot

### `machine <name>: <n> limit problem(s): ...`

**Merkitys.** Ohjelma vaatii enemmän kuin mihin asennettu kone ilmoittaa pystyvänsä. Jokainen ongelma nimetään. Kaksi usein vastaan tulevaa:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (tai `below`): karan pyörimisnopeus on koneen alueen ulkopuolella.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: liike menee akselin pään yli.

**Syyt.** Ohjelma on todella koneen alueen ulkopuolella, tai konetiedoston luku on väärä.

**Korjaus.**
1. Jos kyse on kierrosluvusta (rpm), muuta työvaiheen (tai työkalun) karan pyörimisnopeutta.
2. Jos kyse on liikepituudesta, siirrä nollapisteen siirtoa tai työkappaletta niin, että liike pysyy liikepituuden sisällä, tai valitse toinen kone.
3. Jos konetiedoston luku on väärä, korjaa se koneeditorissa koneen käyttöohjeen mukaan.

## Aihio, asetukset ja kappaleen kiinnitysvälineet

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Merkitys.** Työvaihe tarvitsee aihion laskentaa varten, eikä asetuksessa ole aihiota.

**Korjaus.** Siirry kohtaan Setup > Stock ja määritä aihio (katso [Asetukset](@/guide/set-up/setups.md)), ja generoi sitten uudelleen. Koneruuvipuristimen valintaikkuna sanoo saman toisin sanoin: koneruuvipuristin tarttuu aihioon, ei tuotuun malliin.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Merkitys.** Koneruuvipuristin ja aihio limittyvät, joten koneruuvipuristinta ei voi sijoittaa.

**Korjaus.** Siirrä koneruuvipuristin irti aihiosta (tai korjaa aihion koko tai sijainti Stock-sivulla) ja sijoita puristin uudelleen.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Merkitys.** Aihiopohjainen 2D-tasku-, 2D Adaptive- tai 2D-siirtotyövaihe, joka tehdään säilytettävän kappaleen materiaalin ympärillä, ei voi sijoittaa työkalua mihinkään aihion kaistaleen kohtaan, kun alueen rajausasetukset ja jätettävä työvara on otettu huomioon. Jos aihion ja kappaleen välinen kaistale on suorakulmainen, ilmoituksessa on mukana `(minimum side width <w>)`; kaarevista, koverista tai monisaarekkeisista kaistaleista tämä leveys jätetään pois. Kaikki pituudet ovat dokumentin yksiköissä.

**Korjaus.** Käytä pienempää työkalua, suurenna aihion ylimittaa kohdassa Setup > Stock, pienennä jätettävää työvaraa tai lastua sen sijaan kappaleen ulkomuoto **2D Contour** -työvaiheella.

## Työkalut

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Merkitys.** Sorvaustyökalulle ei ole määritetty teräpalan suuntaa, joten CamCraft ei voi tietää, mikä kulma on mitattu työkalun asetuksessa.

**Korjaus.** Avaa työkalu työkalueditorissa ja aseta sen teräpalan suunnaksi sorvauksessa teräpalaa vastaava numero 1–9.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Merkitys.** Piirtämääsi, tuomaasi tai kirjastosta valitsemaasi työkalunpidintä ei hyväksytty. Syy on ilmoituksen perässä. Kirjaston pitimelle se voi olla `a Ø<d> mm shank does not fit - the holder takes <sizes>` tai `there is no holder '<name>' in the holder library`; työkalun rungolle `the tool body reaches into the flutes`.

**Korjaus.** Valitse pidin, johon työkalun varsi sopii, tai korjaa profiili niin, että se alkaa varren päästä, ja ota se uudelleen käyttöön. Työkalu säilyttää pitimen lieriön, kunnes jokin profiili hyväksytään.

## Ohjelmaa ei kirjoiteta

### `cannot write <path>: <reason>`

**Merkitys.** NC-ohjelmaa ei voitu tallentaa valitsemaasi paikkaan. Mitään ei postprosessoitu.

**Syyt.** Kansiota ei ole tai se on kirjoitussuojattu, tiedosto on auki toisessa ohjelmassa tai levy on täynnä.

**Korjaus.** Sulje tiedosto muualla, valitse kansio, johon voit kirjoittaa, ja aja postprosessori uudelleen.

### `<operation>: no post resolved for its setup`

**Merkitys.** Työvaiheen asetuksella ei ole postprosessoria.

**Korjaus.** Avaa asetuksen Post-sivu ja valitse sisäänrakennettu postprosessori tai lataa `.cps`-postprosessoriskripti toiminnolla **Load post (.cps)**.

## Mallin tuonti

### `file is empty`

**Merkitys.** Valitsemassasi tiedostossa ei ole sisältöä.

**Korjaus.** Vie malli uudelleen CAD-ohjelmastasi ja tuo uusi tiedosto.

### `corrupt STL: <reason>` (myös `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Merkitys.** Tiedostoa ei voitu lukea siinä muodossa, jonka sen tiedostopääte ilmoittaa. Kaksoispisteen jälkeinen syy kertoo, missä vika ilmeni. Mitään ei tuotu.

**Syyt.** Tiedosto, joka on katkennut epäonnistuneen kopioinnin tai latauksen vuoksi; tiedosto, jonka tiedostopääte on muutettu toiseksi; vienti, joka kirjoitti jotain muuta kuin mallin.

**Korjaus.** Vie tiedosto uudelleen CAD-ohjelmasta ja tarkista, että se avautuu siinä.

### `STEP model not meshed: <reason>`

**Merkitys.** STEP-tiedosto luettiin, mutta CamCraft ei voinut muodostaa yhdestä kappaleesta hilaverkkoa, joka pysyy tuontitoleranssin sisällä. Syy nimeää kappaleen ja sen, mikä pysäytti hilaverkon muodostuksen. Mitään ei tuotu: toleranssin ulkopuolella olevaa hilaverkkoa ei koskaan käytetä työstöradalle.

**Syyt.** Useimmiten kyse on hilaverkon muodostimen rajoituksesta, ei tiedoston viasta. Esimerkiksi `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` kertoo, että hilaverkon muodostin lopetti pinnan 0 tihentämisen, kun sen kolmiot olivat vielä 0.27 mm:n päässä pinnasta, ja tuonti vaatii 0.005 mm. Muut syyt nimeävät kappaleen, joka on liian suuri toleranssiin nähden, tai hilaverkon, joka ei sulkeudu.

**Korjaus.** Jos pinta tai särmä oli `capped`, vie kyseinen pinta tai käyrä uudelleen yksinkertaisemmassa muodossa (esimerkiksi asteen 3 B-splininä) tai tuo kappaleesta STL-tiedosto. Muiden syiden kohdalla vie malli uudelleen tai tuo STL-tiedosto.

### STEP-käyrän jako hylätty

**Merkitys.** Särmä tai pyyhkäisykäyrä on epäjatkuva, tuottaa äärettömiä tai määrittämättömiä pisteitä tai ylittää rajatun laskentabudjetin. Ilmoitus nimeää särmän ja kuoren tai pyyhkäisypinnan. CamCraft keskeyttää kyseisen tuonnin eikä käytä sen jakamiseen rajattomasti aikaa.

**Korjaus.** Korjaa lähdegeometria tai vie se uudelleen. Liitetty B-splinin solmu voi olla kelvollinen; todellista hyppäystä ei voi tehdä turvalliseksi karkealla toleranssilla.

Kuori, jossa sama pinta on lueteltu useammin kuin kerran, hylätään kuorta luettaessa, ennen kuin yhdestäkään pinnasta muodostetaan hilaverkkoa. Ilmoitus nimeää pinnan, esimerkiksi "face #53 is used twice" (pintaa käytetään kahdesti). Korjaa lähdemalli; älä väljennä toleranssia päästäksesi tästä ohi.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Merkitys.** Huomautus, ei hylkäys. Pintamallissa (levy, ei suljettu solidi) on kaksi pintaa, joiden avoimet särmät kulkevat rinnakkain mutta eivät ole liittyneet toisiinsa: levyn sisällä on rako. Huomautus nimeää kunkin pintaparin kerran (kahdeksan ensimmäistä, sitten "and N more" (ja N muuta)) sekä leveimmän raon. Levy tuodaan kuten ennenkin. Hyvin suuresta levystä annetaan sen sijaan ilmoitus "the free edges of the sheet were not checked for gaps between its faces" (levyn vapaita särmiä ei tarkistettu sen pintojen välisten rakojen varalta).

**Korjaus.** Jos rako vaikuttaa työstörataan, liitä tai ompele kyseiset pinnat yhteen CAD-ohjelmassa ja tuo tiedosto uudelleen.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Merkitys.** Solidista ei voitu muodostaa suljettua hilaverkkoa, eikä CamCraft voinut nimetä pintoja, jotka jäävät avoimiksi. Se hylkää tuonnin eikä anna mallia, jossa on reikä, johon mikään ilmoitus ei viittaa.

**Korjaus.** Korjaa solidi tai vie se uudelleen CAD-ohjelmassa.

### STEP-tuonti hylätty särmistään irti olevan kärkipisteen vuoksi

**Merkitys.** Korjauksen jälkeenkin solidissa on päätepisteiden väli, joka on suurempi kuin tuontiraja. Raja on 0.001 mm, kun tiedosto ei ilmoita toleranssia; toleranssin ilmoittava tiedosto saa kyseisen toleranssin välillä 0.001–0.01 mm. Hylkäysilmoitus kertoo käytetyn rajan sekä antaa välin suuruuden ja pahimman välin kärkipisteen koordinaatit millimetreinä, esimerkiksi `vertex (40.000000, 40.000000, 60.500000) mm`, jotta löydät sen CAD-ohjelmassa.

**Korjaus.** Korjaa malli kyseisen kärkipisteen kohdalta tai vie se uudelleen.

Joidenkin tiedostojen lukeminen sujuu aiempaa vähemmin ongelmin. Solidia ei enää hylätä, kun geometriaydin päättää pinnalle muodostamansa käyrän pyöristysvirheen verran ennen pinnan reunaa (Fusionin ellipsisärmä kulman pyöristyssäteessä). Tiedosto, jonka kaarevat särmät ovat irti pinnoistaan ja joka ilmoittaa toleranssin, voidaan verkottaa vielä kerran pyydettyä karkeammalla toleranssilla, sikäli kuin sen särmien välit sen sallivat. Tällaisen mallin tarkkuus on heikentynyt, ja tarkistukset käsittelevät sitä sen mukaisesti; tiedosto, josta ei silloinkaan voida muodostaa hilaverkkoa, hylätään, ja ilmoitus nimeää pyydetyn toleranssin. STEP-tiedoston lukemisen peruuttaminen pysäyttää lukemisen nyt myös kesken monisärmäisen pinnan käyrien muodostuksen.

### Malli '<model>' oli `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Merkitys.** Malli ladattiin tarkasteltavaksi, mutta suljetusta STEP-kuoresta puuttuu seiniä hilaverkon muodostuksen jälkeen. Mallisivu ja tuonnin tila nimeävät reiän. Postprosessori hylkää jokaisen mallia käyttävän työvaiheen, koska mihinkään sitä vasten tehtyyn leikkautumistarkistukseen ei voi luottaa.

**Korjaus.** Vie malli uudelleen tai tuo ehjä STL-tiedosto. Suurempi tahkobudjetti auttaa karkeisiin pintoihin, ei näihin puuttuviin seiniin. Työkalun rungon ja kappaleen kiinnitysvälineen tuonti hylkää edelleen tällaiset kuoret eikä lataa niitä vajaina.

### `unsupported file type: <ext>`

**Merkitys.** CamCraft lukee STEP-, STL- ja OBJ-tiedostoja; tämä tiedostopääte ei ole mikään niistä.

**Korjaus.** Vie malli STEP-muodossa (paras, se säilyttää tarkat pinnat), STL-muodossa tai OBJ-muodossa.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Merkitys.** IGES-tiedostot (`.iges`, `.igs`) ja CAD-järjestelmien omat tiedostomuodot (esimerkiksi `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) hylätään nimeltä mainiten: CamCraftissa ei ole niille lukijaa. Työpöytäsovelluksessa on kohdassa **Settings > Tools and import** rivi **cadmpeg program** muuntimelle, joka muuntaa CAD-järjestelmien omia tiedostoja STEP-muotoon, mutta yhtäkään näistä muodoista ei vielä muunneta sen kautta. Selainversiossa samat tiedostot hylätään ennen tuonnin alkamista.

**Korjaus.** Vie malli uudelleen CAD-ohjelmastasi STEP-muodossa.

### `model exceeds the import limit`

**Merkitys.** Mallissa on enemmän tahkoja kuin tuonnissa sallitaan.

**Korjaus.** Vie karkeampi hilaverkko tai STEP-tiedosto (se tesseloidaan tuonnissa budjetin mukaan).

### `imported mesh contains non-finite coordinates`

**Merkitys.** Tiedostossa on koordinaatti, joka ei ole luku, joten malliin ei voi luottaa.

**Korjaus.** Korjaa malli tai vie se uudelleen CAD-ohjelmassa.

### `the STEP file states no length unit`

**Merkitys.** STEP-tiedoston yksikkömäärittelyissä ei ole pituusyksikköä. CamCraft ei lue mallia arvatussa yksikössä, koska väärä arvaus tekee kappaleesta 25.4 kertaa liian suuren tai liian pienen.

**Korjaus.** Valitse työpöytäsovelluksessa yksikkö tuonnin näyttämässä **Length unit** -kysymyksessä. Skripti tai MCP-asiakas tuo tiedoston uudelleen niin, että `units` on `"mm"` tai `"in"`. Työkalunpitimen tai kappaleen kiinnitysvälineen kohdalla vie tiedosto uudelleen niin, että sen yksikkö on ilmoitettu. CamCraft ei säilytä vastausta: tiedoston seuraava tuonti, myös linkitetyn tiedoston muutosta seuraava tuonti, kysyy uudelleen.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Merkitys.** STEP-tiedosto ilmoittaa useamman kuin yhden pituusyksikön, ja ne ovat ristiriidassa. CamCraft hylkää tiedoston eikä arvaa kappaleesi mittakaavaa.

**Korjaus.** Vie STEP-tiedosto uudelleen niin, että siinä on vain yksi pituusyksikkö. Jos tuumamittainen tiedosto tulee sisään 25.4 kertaa liian pienenä tai suurena, se on viety ilman ilmoitettua yksikköä: tarkista koko mallisivulla ja vie tiedosto uudelleen millimetreinä.

### Koneistuksen hilaverkko hylätään tai muodostetaan uudelleen

Koneistuksen hilaverkko on pinta, jota ylileikkaustarkistukset lukevat. Jos sen mitattu poikkeama mallista ylittää pyydetyn toleranssin, CamCraft yrittää kerran uudelleen puolitetulla jänteellä, säilyttää kaikki hyväksymistarkistukset ja kirjaa hienomman jänteen hilaverkon raporttiin. Splini- ja pyörähdyspintojen poikkeama mitataan kohtisuoralla projektiolla, ja yläraja kattaa näytepisteiden välisen pinnan, ei vain näytepisteitä. Hilaverkko, jonka yläraja ylittää edelleen toleranssin, hylätään, ja viesti nimeää sen. Vie malli uudelleen yksinkertaisemmilla pinnoilla tai hyväksy väljempi toleranssi vain, jos kappale sallii sen.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Merkitys.** STEP-malli tesseloitiin tavanomaista ylärajaa karkeammin, jotta fasettibudjetti ei ylittyisi, ja mallisivulla kerrotaan tästä.

**Korjaus.** Jos tarvitset tiukemmat tarkistukset, suurenna mallisivun **STEP facet budget** -arvoa ja tuo malli uudelleen. Jos jokin pinta saavutti tarkennuksen laskentakertojen ylärajan tai kaarevaa pintaa ei voitu mitata, suurempi budjetti ei auta: vie malli uudelleen tai tuo STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Merkitys.** Työvaiheen turvatarkistukset tarvitsevat tarkemman mallin kuin tuotu malli, joten postprosessorin ajo estetään eikä sitä päästetä läpi arvioimattomana. Eräs vastaava viesti päättyy `imported too coarsely to verify; re-import with a larger STEP facet budget`. Kaksi muuta muotoa nimeävät syynsä: `imported too coarsely to verify because a face hit the refinement evaluation cap` ja `imported too coarsely to verify because a curved face could not be measured`. Syy säilyy mallin mukana muokkauksissa, kumoamisessa ja projektitiedostossa.

**Korjaus.** Tee, mitä viesti kehottaa. Yleisessä tapauksessa tuo malli uudelleen suuremmalla **STEP facet budget** -arvolla ja generoi sitten uudelleen. Jos kyse on laskentakertojen ylärajasta tai mittaamatta jääneestä kaarevasta pinnasta, suurempi budjetti ei auta: vie malli uudelleen CAD-ohjelmasta tai tuo STL ja generoi sitten uudelleen.

## Sorvaus

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Merkitys.** Sorvaustyövaiheelle annettiin työkalu, joka ei ole sorvauksen teräpala. Samansanainen viesti alkaa myös työvaiheille Profile Rough, Profile Finish, Chamfering, Taper Turning ja Multi-Pass Turning.

**Korjaus.** Valitse sorvauksen teräpala työvaiheen Geometry-välilehdeltä.

### `the part's axis of revolution is not the lathe spindle: ...`

**Merkitys.** Kappale on kallellaan tai sivussa karan keskilinjalta, joten jos se sorvattaisiin postprosessoidun ohjelman mukaisesti, lastuaminen tuottaisi kartion tai epäkeskon muodon. Viesti ilmoittaa kallistuman ja siirron.

**Korjaus.** Kohdista kappaleen akseli maailmakoordinaatiston Z-akselin suuntaiseksi ja siirrä työkappaleen nollapiste karalle viestin ohjeen mukaan. Generoi sitten uudelleen.

### `a Plasma Profile operation cannot be posted through a lathe post` (myös Probe)

**Merkitys.** Sorvin postprosessori pyörittää työkappaletta työkalun pyörimisnopeudella, joten työvaihe, jota ei sorvata, kirjoitettaisiin väärin. Viesti, joka alkaa `a <kind> operation would be posted on the work spindle`, on sama hylkäys jyrsintätyövaiheelle.

**Korjaus.** Aja työvaihe sen oman koneen postprosessorin läpi, suorita lastuaminen C-akselin pyörivillä työkaluilla, jos koneessa on ne, tai poista työvaihe käytöstä.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Merkitys.** Työvaiheen työkalu ei ole poltin.

**Korjaus.** Valitse poltintyökalu; sen halkaisija on leikkausuran leveys.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Merkitys.** Plasmatyövaiheella ei ole työstörataa, joten leikkausjärjestyksen ja leikkausuran tarkistuksilla ei ollut mitään arvioitavaa.

**Korjaus.** Valitse työvaihe, napsauta **Generate** ja aja sitten postprosessori uudelleen.

### `the 3D stock sim does not run for plasma`

**Merkitys.** Ei ole virhe: raportissa sanotaan, että poltin arvioidaan plasmasäännöillä (leikkausjärjestys, leikkausuran ylitys ja vastaavat) eikä 3D-aihiosimulaatiolla.

**Korjaus.** Ei tarvita; jos plasmasäännöt hylkäävät ohjelman, postprosessori nimeää ongelman.

## Ilmoita ongelmasta tai pyydä ominaisuutta

Avaa tilapalkista **Report an issue**, joka on kohdan **Debug info** vieressä. Kirjoita lyhyt otsikko ja valitse sitten **Report a bug** tai **Request a feature**. CamCraft avaa selaimeesi valmiiksi täytetyn GitHub-ilmoituksen (issue). Otsikko, diagnostiikkatiedot ja virhe- tai parannustunniste on täytetty valmiiksi. Lisää, mitä tapahtui ja millä vaiheilla tilanne toistuu, ja lähetä sitten ilmoitus GitHubissa. Selaimen avaaminen ei lähetä sitä puolestasi.

Sama painike pyytää kuvakaappauksen koko sovellusikkunasta ja kopioi sen leikepöydälle. Liitä kuva GitHub-ilmoituksen kuvaukseen. Tilarivi vahvistaa kopioinnin tai ilmoittaa, että kuvakaappausta ei saatu. Tarkista ensin avoimet ilmoitukset, jotta et tee päällekkäistä ilmoitusta. Jos CamCraft ei pysty lukemaan ikkunan kuvaa takaisin, tilarivi kertoo sen eikä jää kopiointitilaan. Koko tekstiraportti säilytetään.

## AI Chatin yhteysasetukset

Avaa **AI Chat** kohdasta **View > Panels**. Valitse **Provider** ja **Model**. Työpöytäversiot tukevat palveluja Anthropic, OpenAI (ChatGPT-mallit), Gemini ja Ollama. Kaikki paneelin paikalliset esiasetukset käyttävät Ollamaa. Paneelissa ei ole päätepistekenttää. Muista ajoympäristöistä ja ulkoisista agenteista kerrotaan [AI-oppaassa](../../automate/ai/). Pilvipalvelujen avaimet haetaan ensin kohteista `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` tai `GEMINI_API_KEY` ja sitten käyttöjärjestelmän avainnipusta. Tallenna avain käyttöjärjestelmän avainnippuun paneelin komennolla **Set API key...**; avaimia ei tallenneta projektiin eikä käyttäjäasetuksiin.

**Offline only** (kohdassa **Settings > AI**) säilyy muistissa käyttökertojen välillä ja sallii vain tämän tietokoneen loopback-päätepisteet. Poista se käytöstä, jos haluat käyttää pilvipalvelua. Muu kuin paikallinen salaamaton HTTP-päätepiste hylätään. Tämä on vain lyhyt viittaus yhteysasetuksiin; kaikki käyttöönoton vaiheet ovat [AI-oppaassa](../../automate/ai/).

## Ei vielä käsitelty

Lanka- ja uppokipinätyöstön hylkäyksiä ei ole vielä tällä sivulla. Jos kohtaat viestin, jota ei ole täällä, [ilmoita siitä](https://github.com/NeoTech/Camcraft/issues) ja liitä mukaan viestin teksti ja, jos voit, projektitiedosto.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
