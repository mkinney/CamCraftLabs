+++
title = "Asetukset"
description = "Aihio, nollapisteen siirrot, koneet, postprosessorit ja kappaleen kiinnitysvälineet asetuskohtaisesti."
weight = 1
aliases = ["guide/setups/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Asetus sisältää yhden kiinnityksen aihion, nollapisteen siirron, koneen, postprosessorin, kappaleen kiinnitysvälineet ja työkalut. **Create first setup** (Setup > Setups) tekee dokumentin aihiosta ja nollapisteen siirrosta erillisen asetuksen. **New setup** lisää uuden. Tyhjä asetus, joka ei peri konetta, käyttää Machines Libraryn **Set as default** -konetta. Epäonnistuneet ja vaimennetut työvaiheet lasketaan mukaan. **Issues** selittää ohitetut tai hylätyt oletukset niin kauan kuin asetus on avoimessa projektissa eikä sillä ole konetta.

## Asetus selaimessa

Jokainen asetus näkyy selaimessa. Avaa asetuksen **Settings**-sivu napsauttamalla asetuksen omaa riviä {{ <icon name="tree-setup" /> }}: sivulla näkyy, onko se aktiivinen asetus, mistä sen aihio tulee, miten kappale on kohdistettu ja minkä WCS-tunnuksen postprosessori kirjoittaa. Sen alapuolella ovat asetuksen rivit:

- {{ <icon name="tree-wcs" /> }} **WCS:** asetuksen nollapisteen siirto.
- {{ <icon name="tree-stock" /> }} **Stock:** asetuksen aihio.
- {{ <icon name="tree-op-group" /> }} **Operations:** asetuksen työvaiheet.
- {{ <icon name="tree-machine" /> }} **Machine:** asetuksen kone. Se voi seurata dokumentin konetta tai sisältää oman koneensa. **Load machine (.mch)** lataa konetiedoston. Verkkoselaimessa lataamasi kone- tai postprosessoritiedosto säilyy istunnon ajan, ja se on merkitty luetteloissa tekstillä **(this session)**. Jos ladattavan tiedoston koneen nimi on jo käytössä ja tiedoston teksti on erilainen, lataus hylätään ja alkuperäinen pysyy käytettävissä. Yli 32 MiB:n kokoinen yksittäinen kone- tai postprosessoritiedosto hylätään ennen kuin verkkoselain lukee sen. Koneessa, joka kääntää työkappaletta kiertoakselilla, tällä sivulla näkyy myös asetuksen WCS-alkupiste kiertoakselin kääntökeskiöstä mitattuna, ja postprosessori tarvitsee sen: katso [Indeksointikääntö](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** postprosessori, jolla asetus kirjoittaa: sisäänrakennettu postprosessori tai **Load post (.cps)** omaa komentosarjaasi varten.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** koneruuvipuristimet, kiinnittimet ja muut kappaleen kiinnitykseen käytettävät välineet, tuotuina tai kiinnitysvälinekirjastosta sijoitettuina. Katso [Kappaleen kiinnitys ja kiinnitysvälineet](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** tämän asetuksen työvaiheiden käyttämät työkalut vaihtojärjestyksessä.

![CamCraftin asetuksen yleisnäkymä, jossa näkyvät selainpuu, kappale, aihion ääriviiva, nollapisteen siirto ja luodut 2D-työstöradat](../../../images/guide/setup-overview.png)

## Selaimen ryhmät

Mallit voidaan järjestää selaimessa pysyviin **malliryhmiin**. Ryhmällä on pysyvä avain (`ModelGroup1`, `ModelGroup2`, ...), joka ei koskaan muutu, ja näyttönimi, jonka voit vaihtaa. Malli kuuluu enintään yhteen ryhmään, eikä ryhmä sisällä geometriaa: se ei ole koskaan työvaiheen lähde, eikä se muuta aihiota, simulointia tai postprosessoitua tulostetta.

Napsauta mallia hiiren kakkospainikkeella ja valitse kohdasta **Group** joko **Add to group…** (se tarjoaa vaihtoehdon **New model group…** ja olemassa olevat ryhmät), **Move to group…** tai **Remove from group**. Napsauta ryhmäriviä hiiren kakkospainikkeella, niin saat käyttöösi toiminnot **Rename**, **Add models…**, **Hide group** tai **Show group** sekä **Delete group (keep models)**. Ryhmärivi avaa Model Group -sivun; se valitsee ryhmän eikä sen jäseniä. Rivin laajennuspainike näyttää tai piilottaa jäsenet. **Hide group** piilottaa jäsenet näkymässä kunkin mallin oman silmäkuvakkeen lisäksi, joten itse piilottamasi malli pysyy piilotettuna, kun ryhmä näytetään uudelleen. Ryhmän poistaminen säilyttää sen mallit, ja mallin poiston kumoaminen palauttaa mallin paikalleen ryhmäänsä.

Ryhmät tallennetaan projektitiedostoon, eikä tiedosto, jossa ei ole ryhmiä, muutu. MCP-työkalut `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` ja `remove_model_from_group` tekevät saman kuin selain, kukin yhtenä kumottavana vaiheena. Ryhmien muunnokset, kopiot, toistokuviot ja sisäkkäiset ryhmät eivät kuulu tähän julkaisuun.

<a id="place-a-dxf-profile"></a>

## DXF-profiilin sijoittaminen

DXF-piirros on yhden asetuksen aihiolla oleva profiili, ei solidimalli. Luo ensin aihio. Avaa **Stock**-sivulla **DXF profiles** ja valitse **Add DXF profile…**. Työpöytäsovelluksessa voit myös pudottaa yhden `.dxf`-tiedoston ikkunaan, jolloin se tuodaan aktiivisen asetuksen aihiolle. Pudotus ilman aihiota hylätään: "make a stock first (Setup > Stock)" (luo ensin aihio). Verkkoselaimessa pudottaminen hylätään; käytä tähän työnkulkuun työpöytäsovellusta.

Automaatiokomennot `import_dxf` (MCP) ja `cam.importDxf(path, { setup, units, join_tol, name })` (komentosarja) sijoittavat sen aihion yläpinnalle aihion alkupisteeseen. Särmiö- ja lieriöaihiolla alkupiste on XY-keskipiste. Siirretty tai kooltaan muutettu aihio kuljettaa profiilinsa mukanaan.

Jokaisella profiilirivillä on kentät **Profile X**, **Profile Y** ja **Profile angle (deg)**. Ota sijoitus käyttöön valitsemalla **Place profile**, muuta näkyvyyttä valitsemalla **Hide profile** tai **Show profile** tai poista profiili valitsemalla **Delete profile**. Esimerkiksi X 10 mm, Y 5 mm ja kulma 90 sijoittavat piirroksen aihion pinnalla 10 mm poikittaissuunnassa ja 5 mm pitkittäissuunnassa, neljänneskierroksen verran käännettynä. Vastaava automaatiokomento on `move_dxf_profile`. Profiili pysyy kyseisellä pinnalla; sillä ei ole erillistä Z-liikettä. Tuonti, sijoittaminen ja poistaminen voidaan kumota; piilottaminen on näkymän tila.

Piirros, jossa ei ole yksiköitä, jää odottamaan kohtaan **DXF units**, jossa näkyvät sen leveys ja korkeus kummallakin tulkinnalla. Valitse **Millimeters** tai **Inches** sen mukaan, missä yksiköissä piirros on tarkoitettu. **Cancel** ei sijoita mitään; CamCraft ei koskaan arvaa yksiköitä. Automaatio hylkää tuonnin, kunnes yksiköt on ilmoitettu. Tarkista ohitetut DXF-kohteet tuonnin yhteenvedosta.

Kaksi piirroksen virhettä ei enää vie koko ääriviivaa. Murtoviivan toistuva kärkipiste (nollapituinen segmentti) ohitetaan ja lasketaan tuonnin yhteenvedossa nimellä "zero-length polyline segment" (nollapituinen murtoviivan segmentti), kun aiemmin koko piirros hylättiin sen vuoksi. Viiva tai kaari, jonka päät ovat liitostoleranssin sisällä, hylätään yksinään ja nimetään viestissä. Sen naapurit liitetään toisiinsa vain, jos niiden omat päät ovat toleranssin sisällä, joten muu osa suljetusta ääriviivasta säilyttää silmukkansa ja sitä leveämpi rako jää auki.

**Muokkaa profiilin ketjuja.** Jokaisella DXF- tai SVG-profiilin rivillä Stock-sivulla on kaksi toimintoa, jotka ovat samat kumottavat komennot kuin MCP-työkaluissa. Merkitse ketjut, kirjoita kohdetason nimi ja valitse **Move chains to layer**: uusi tason nimi luo tason. **Split into parts** muuttaa profiilin niin, että jokaisesta kappaleesta tulee oma profiilinsa. Hylkäys ("DXF profile chains not moved: ..." tai "DXF profile not split: ...") näkyy sivulla eikä muuta mitään: näin käy esimerkiksi, jos tason nimi on tyhjä, yhtään ketjua ei ole merkitty tai profiilissa on vain yksi kappale.

DXF-tuonti purkaa lohkot. Jokainen INSERT sijoittaa lohkonsa viivat, kaaret, ympyrät, splinit ja ellipsit. Sijoitus voi siirtää, kääntää, skaalata ja peilata lohkon sekä toistaa sen riveinä ja sarakkeina. Sisäkkäiset lohkot luetaan 8 tasoon asti. Muodot, joiden skaalauskerroin on eri akseleilla eri suuri, sekä splinit ja ellipsit kussakin sijoitetussa koossa muunnetaan tangentiaalisiksi kaariksi 1 µm:n tarkkuudella. Itsensä sisältävä lohko, puuttuva lohko ja liian suuri kopioiden määrä hylätään, ja viesti nimeää kohteen. Vioittunut tiedosto, joka kätkee MPOLYGON-tietueen tai 3D-pinnan tietueen osioon, jossa ei ole geometriaa, hylätään. Sitä ei lueta ilman kyseistä tietuetta.

**Tuetut työvaiheet:** muototyövaihe 2D Contour, viistetyövaihe 2D Chamfer sekä Trace ja Engrave voivat muodostaa radan koko profiilista tai valituista ketjuista tai tasoista. Chamfer-viiste vaatii suljetut ketjut. Taskutyövaihe 2D Pocket, 2D Adaptive ja siirtotyövaihe 2D Offset vaativat poimitut suljetut ketjut tai tasot, eivätkä ne hyväksy lähteekseen koko profiilia. Uratyövaiheet Slot ja Trochoidal slot vaativat yhden poimitun ketjun; muototyövaihe Wire Contour vaatii yhden poimitun suljetun ketjun. Kukin työvaihetyyppi säilyttää omat työkalun, aihion ja geometrian tarkistuksensa. Muut tyypit hylkäävät profiilista muodostamisen ja nimeävät viestissä kohteen. Muut jyrsinnän rajoitukset on kuvattu kohdassa [DXF-profiilit](@/guide/operations/operations-2d.md#dxf-profiles). 3D-työvaihe tarvitsee solidimallin. Mallin ylä- ja alapinnan korkeuksilla ei ole arvoa profiilille; käytä aihioon perustuvia tai kiinteitä viitekorkeuksia.

**Yhteensopivuuden rikkova tiedostomuutos:** profiilit vaativat projektin tiedostomuodon version 71 tai uudemman. Ohjelmaversio, joka lukee vain version 70 tai sitä vanhempia, hylkää uudemman tiedoston sen sijaan, että avaisi asetuksen ilman sen profiileja. Säilytä vanhempi kopio, jos sinun täytyy palata vanhempaan ohjelmaversioon.

## Kirjoitettu teksti ääriviivamuotoina

Ääriviivateksti tekee suljettuja kirjainmuotoja **TrueType**-fontista. Se eroaa kaiverrustekstissä käytettävistä yksiviivaisista vedoista. Kirjaimen sisäsilmukka, kuten O-kirjaimen reikä, pysyy reikänä. Muodot tallennetaan projektiin profiilina asetuksen aihion yläpinnalle; fonttia ei tarvita, kun profiili avataan uudelleen.

Työpöytäsovelluksessa ei vielä ole ääriviivafonttien valintaikkunaa eikä fontin valitsinta. Luo ensin aihio ja kutsu sitten komentoa `insert_outline_text` sovellukseen yhdistetyllä [MCP-agentilla](@/guide/automate/mcp.md). Esimerkiksi alla olevat MCP-työkalun argumentit sijoittavat perusviivan vasemman pään aihion yläpinnalle 10 mm X-suunnassa ja 5 mm Y-suunnassa sen alkupisteestä mitattuna. Korvaa fontin polku tiedostolla, joka on CamCraftia suorittavalla tietokoneella:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` on fontin versaalikorkeus millimetreinä, 0.5–1000. `angle` kääntää perusviivaa asteina vastapäivään ylhäältä katsottuna. `letter_spacing` lisää kirjainten väliin raon millimetreinä. Käytä `.ttf`-tiedostoa tai `.otf`-tiedostoa, jossa on TrueType-ääriviivat. CFF-ääriviivat, fonttikokoelmat, puuttuvat merkit, risteävät tai toisiaan koskettavat ääriviivat ja tyhjä teksti hylätään, ja viesti nimeää kohteen. Asetuksessa täytyy olla aihio.

Tulos näkyy Stock-sivulla muiden **DXF profiles** -kohteiden kanssa. Siirrä sitä edellä kuvatulla tavalla käyttämällä kohtia **Profile X**, **Profile Y**, **Profile angle (deg)** ja **Place profile**. Lisäys on yksi kumottava vaihe. Projektin tallentaminen säilyttää suljetut muodot. Edellä mainitut tuetut profiilityövaiheet ja niiden rajoitukset koskevat myös ääriviivatekstiä, mukaan lukien viistetyövaiheen 2D Chamfer näytteistettyjen alueiden limittymissääntö. Esimerkiksi muototyövaihe 2D Contour voi seurata kirjaimen ääriviivaa, tai viistetyövaihe 2D Chamfer voi viistää sen suljetun reunan; kumpikaan työvaihe ei käsittele ääriviivaa umpinaisena kappaleena eikä anna lupaa lastuta säilytettävää kappaletta. Taskutyövaihe 2D Pocket, Adaptive tai siirtotyövaihe Offset tyhjentää kirjainten poimitut suljetut ketjut. Kirjaimen sisäsilmukka (esimerkiksi "O"-kirjaimessa) on saareke vain, jos sekin on poimittu.

## Kirjoitettu teksti kaiverrusta varten

Kirjoita teksti Engrave-työvaiheen sivulla: katso [Engrave: Kirjoitettu teksti](../../operations/operations-2d/#typed-text). Sivulla **Stock** profiilien ryhmässä **Add text…** avaa saman lomakkeen. **Insert text** tekee kumottavan profiilin; valitse se Engrave-työvaiheen kohtaan **Source**. Ohjauselementti on poissa käytöstä, kun asetuksessa ei ole aihiota, ja hylätty teksti jää lomakkeelle korjattavaksesi. Toisen projektin avaaminen tai aloittaminen tyhjentää tekstiluonnoksen.

## Linkitetyt mallit

Kun malli tuodaan työpöytäsovelluksessa tiedostosta, linkki kyseiseen lähdetiedostoon tallentuu. Kun tiedosto muuttuu, CamCraft tuo sen uudelleen tavallisella tuontikomennolla. Näin mallin identiteetti säilyy ja siitä riippuvat työstöradat muuttuvat vanhentuneiksi. Generoi työ uudelleen ja verifioi se lähteen muutoksen jälkeen. Oletuksena mitään ei generoida eikä ajeta postprosessorin läpi automaattisesti. Tuonti on yksi kumottava vaihe. Kumoaminen säilyttää vanhan mallin, kunnes tiedosto muuttuu uudelleen. Jos tiedosto puuttuu tai sitä ei voi lukea, malli säilytetään ja ongelmasta ilmoitetaan tilarivillä.

Jos haluat työstöratojen seuraavan muutoksia ilman napsautusta, ota käyttöön **Regenerate toolpaths when a linked model changes** kohdan **Settings** sivulla **Tools and import**. Se on oletuksena pois käytöstä. Kun se on käytössä, CamCraft odottaa, kunnes tiedosto ei ole muuttunut noin sekuntiin, tuo sen uudelleen ja generoi sitten uudelleen ne työvaiheet, jotka muutos teki Stale-tilaisiksi, samoin kuin **Regenerate all stale** tekee. Työvaihe, joka oli Stale-tilassa jo ennen muutosta, jätetään sinun hoidettavaksesi. Työvaihe, jota ei voi generoida uudelleen, säilyttää vanhan työstöratansa, pysyy Stale-tilassa ja nimetään tilarivillä. Mitään ei ajeta postprosessorin läpi eikä tallenneta. Uudelleengenerointi on oma kumottava vaiheensa tuonnin jälkeen. Jos tiedosto muuttuu uudelleengeneroinnin aikana, CamCraft antaa sen valmistua ja tuo sitten tiedoston ja generoi uudelleen.

SolidCraftin `.sc`-tiedostosta tuotu malli säilyttää poimintansa tällaisessa uudelleentuonnissa, kun se on mahdollista. Pinnan tai pinta-alueen poiminta seuraa pintaa, jolla on sama SolidCraft-nimi, ja reunaketjun poiminta seuraa ketjua, joka kulkee kummallakin puolella samoin nimettyjen pintojen välissä. Poiminta seuraa mukana vain, kun nimet eivät jätä epäselvyyttä. Poiminta, joka ei voi seurata, pysyy ennallaan, uudelleentuonnin raportti nimeää sen (reunan esimerkiksi muodossa `edge 'F2:bottom | F2:side:a'`), työvaihe näkyy tarkistusta vaativana, ja generointi hylkää edelleen kadonneen poiminnan ja nimeää sen viestissä.

**Save As** toiseen kansioon pitää jokaisen suhteellisen linkin osoittamassa samaan tiedostoon. Ennen tallennusta CamCraft kirjoittaa jokaisen suhteellisen linkin uudelleen suhteessa uuteen kansioon (kun `parts/x.stl` tallennetaan kansiosta `old/` kansioon `new/`, siitä tulee `../old/parts/x.stl`). Tämä on yksi kumottava vaihe, joka lisätään historiaan vain, jos tallennus onnistuu. Epäonnistunut tallennus palauttaa linkit. Absoluuttiset linkit pysyvät ennallaan. Linkit eivät muutu myöskään, kun tallennetaan samaan kansioon tai kun koskaan tallentamaton projekti tallennetaan ensimmäisen kerran. Linkistä, jota ei voi kirjoittaa suhteellisena (tiedosto toisella asemalla tai kansio, jota ei voi lukea), tulee absoluuttinen polku. Ikkuna, skriptikomento `cam.save` ja MCP:n `save_project` tekevät kaikki näin, ja tilarivi kertoo, montako linkkiä kirjoitettiin uudelleen.

Lopeta päivitykset napsauttamalla mallia selaimessa hiiren kakkospainikkeella ja valitsemalla **Unlink from**, jota seuraa tiedostonimi. Kumoaminen palauttaa linkin. MCP:n `set_model_link` voi linkittää toiseen polkuun tai poistaa linkin. Siirretty lähdetiedosto tarvitsee uuden linkin; ikkunassa ei vielä ole Link to file -ohjauselementtiä. Katso [tiedoston avaaminen komentoriviltä](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Työkappaleen nollapiste

Jokaisella asetuksella on yksi {{ <icon name="tree-wcs" /> }} työkappaleen koordinaatisto. G54–G59 on vain tunnus, jonka postprosessori kirjoittaa sille. Työkappaleen nollapisteestä mitatut korkeudet lukevat asetuksen nollapisteen siirron.

WCS-sivulla **Pick markers in viewport** hyväksyy laatikon merkkipisteet, kappaleen kulmat ja pyöreiden reunojen keskipisteet. Laatikon merkkipiste on etusijalla, kun pisteet ovat päällekkäin. Kappaleen kulman napsautus sijoittaa alkupisteen siihen; pyöreästä reunasta saadaan sen keskipiste.

Jyrsintäasetuksessa WCS-sivu poistaa käytöstä kohdat **Tilt about X (roll)** ja **Tilt about Y (pitch)** sekä painikkeet **Turn X+**, **Turn X-**, **Turn Y+** ja **Turn Y-**, koska jyrsintä lastuaa koneen Z-akselin suunnassa ja generointi hylkää työkappaleen nollapisteen, joka on kallistettu pois Z-akselin suunnasta. Vihje ohjaa Setup-sivun kohtaan **Part alignment**, joka kääntää sen sijaan kappaletta. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** ja **Level** pysyvät käytössä. Kirjoitettu arvo tulee voimaan, kun poistut sen kentästä, yhtenä kumoamisaskeleena. Sorvissa kallistuskentät ja kaikki kuusi kääntöpainiketta pysyvät käytössä. Jos olemassa oleva jyrsinnän työkappaleen nollapiste on jo kallistettu, sivu varoittaa, että generointi hylkää sen: napsauta **Level** ja käännä sitten kappaletta Part alignment -toiminnolla.

Asetuksen kohdistussäätimillä voi kohdistaa kappaleen pintojen, akselien, kolmen pisteen tai lieriöseinän avulla. Lieriötä varten valitse **Pick wall**, valitse sen kaareva seinä, valitse kohdeakseli sekä halutessasi kulma tai kääntö ja valitse sitten **Apply cylinder**. **Place origin** voi käyttää aihiolaatikkoa, mallin rajauslaatikkoa tai poimittua kärkipistettä ja säilyttää samalla WCS:n kierron. Nämä muutokset voi kumota. MCP tarjoaa samat lieriö- ja alkupistekomennot.

Kun nollapisteen siirron akseli on käännetty, WCS-sivu näyttää postprosessorin hylkäysilmoituksen tälle käännölle, jos postprosessori hylkää sen. Sivu ilmoittaa ohjelman olevan peilattu vain, kun postprosessori sallii käännön. Kun yhtään akselia ei ole käännetty, sivulla ei näy kääntöä koskevaa huomautusta.

Face, Contour, Pocket ja 2D Adaptive voivat luoda ratoja poimituista piirteistä kohdistetussa jyrsintäasetuksessa. **3D Pocket**, **3D Adaptive** ja **3D Finish** toimivat siinä myös, mukaan lukien aluesäätimet ja poimitut rajakäyrät asetuksen koordinaatistossa. 2D-tyyppien ylimääräiset aluesäätimet, poimintoihin yhdistetty kallistus ja varmistamattomat työvaihetyypit hylätään edelleen viestillä, joka nimeää hylätyn kohteen. Pidä jokainen poiminta siinä asetuksessa, johon se on tarkoitettu; kohdistuksen muuttaminen tekee muutoksen koskemista radoista vanhentuneita.

<a id="carrying-stock-to-the-next-setup"></a>

## Aihion siirtäminen seuraavaan asetukseen

**New setup**, kun **Carry stock and WCS over** on valittuna, aloittaa uuden asetuksen aktiivisen asetuksen aihion ja nollapisteen siirron sijoituksen kopiosta; sijoita kopio uudelleen niin, että se kuvaa, miten kappale kiinnitetään uudelleen.

Kopio tehdään vain kerran. Jos ensimmäisen asetuksen aihiota suurennetaan myöhemmin ja uusi asetus käyttää yhä omaa, muokkaamatonta kopiotaan, postprosessorin ajo estetään: viesti nimeää molemmat asetukset ja kertoo, kuinka paljon suurempi aihio ulottuu kopion ulkopuolelle. Määritä uuden asetuksen aihio uudelleen tai anna sen ottaa aihioksi se, mitä edellinen asetus jättää jälkeensä. Kopion kopiota verrataan ensimmäiseen aihioon, josta se on peräisin. Itse määrittämääsi aihiota ei verrata.

Minkä tahansa ensimmäisen jälkeisen asetuksen Settings-sivulla aihion lähteeksi voi sen sijaan valita sen, mitä edellinen asetus jättää jälkeensä. Tällöin kyseisen asetuksen varmennus, jäännöskoneistus ja kappaleen kiinnitysvälineiden tarkistukset näkevät aiemman asetuksen jättämän materiaalin eivätkä raaka-aihiota. CamCraft hylkää tämän valinnan ja nimeää sen, kun se ei voi varmentaa siirtoa, esimerkiksi eri koneilla olevien asetusten välillä.

Asetus, jossa kappale on käännetty kyljelleen, voi siirtää aiemman aihion minkä tahansa X-, Y- tai Z-akselin ympäri tehdyn käännön yli, ei vain neljänneskierroksen (90 astetta) yli: myös kehdon 30 asteen kallistus ja vinokääntö siirtyvät. Edelleen hylätään, ja mainitaan nimeltä, siirto eri koneiden asetusten välillä, kääntö, joka peilaa kappaleen, siirto koneella, joka ei ole jyrsinkone, sekä kallistettu kääntö aihiolla, joka on tallennettu simuloinnin korkeuskenttänä (field engine). Kyljelleen tehtävässä siirrossa pylvässimulointi säilyttää varovaisen verhon: se voi jättää ylimääräistä materiaalia, mutta ei koskaan poista materiaalia pelkästään siksi, että asetus käännettiin. Lue siirtoa koskeva huomautus tarkistusraportista.

Kun lastuamishistoria on liian suuri luettavaksi tarkasti (pylväiden määrä kerrottuna lastuamisliikkeiden määrällä ylittää kymmenen miljoonaa), kuten koko mallin rouhinnan jälkeen, kyljelleen käännettyyn asetukseen aihio siirretään pylväsverhona eikä siirtoa hylätä. Verhopinta ei ole koskaan todellista aihiota pienempi, ja käännetyllä pinnalla se on enintään yhden solun suurempi, ja käännön jälkeiset lastuamisliikkeet kohdistuvat pylväisiin. Seuraavaa asetusta ei enää arvioida raa'an suorakulmaisen aihion perusteella, joten sen pitimen ja työkalun varren tarkistukset eivät merkitse lastuamatonta aihiota kappaleeksi. Jos tarkka luku estyy jostakin muusta syystä, kuten ei-äärellisen geometrian takia, se hylätään edelleen ja syy nimetään.

Laatikkoaihio, joka säilyttää lastuamishistoriansa, säilyttää kyljelleen tehtävän käännön yli, olipa se neljänneskierros tai ei, myös koneistetut seinät ja syvennykset, ei vain pylväiden korkeuksia. Siirto säilyttää työkalun pyyhkäisygeometrian ja lukee erilliset materiaalivälit uusien pylväiden suunnassa, ja myöhemmät lastuamisliikkeet, aihion rajaukset ja lisäkäännöt säilyttävät ne. Kappaleen kiinnitysvälineiden tarkistukset käyttävät näitä välejä, joten kiinnitysväline voi koskettaa viimeisteltyä seinää tai olla syvennyksessä ilman virheellistä törmäystä. Myöhempi kappaleen läpi menevä lastuamisliike havaitaan edelleen.

Tarkistuksen tulos säilyttää ennen kääntöä syntyneen ylileikkauksen, vaikka verhopinta peittäisi sen uudessa näkymässä. Se ottaa huomioon päättyvän asetuksen määritellyt viisteet, jäysteenpoistot ja merkinnät ennen kuin se säilyttää ylileikkaukset, myös silloin, kun seuraava asetus alkaa uudesta suorakulmaisesta aihiosta. Määriteltyä viimeistelyä syvemmälle ulottuva lastuamisliike on edelleen ylileikkaus; myöhempi asetus ei voi poistaa sitä.

## Vain raaka-aihio

Mallista tehty aihio voi olla valukappale tai esiaihio, joka on jo tullessaan kappaleen pinnan alapuolella. Valitse Stock-sivulla **The source model is raw stock only (not judged as the part)**, kun lähdemalli on tämä aihio ja valmis kappale on oma mallinsa. Tällöin postprosessorin ylileikkaustarkistus ei arvioi lähdemallia kappaleena. Lähdemallia koneistava työvaihe arvioi sitä jälleen kappaleena. CamCraft ilmoittaa nimen mainiten, kun merkintä ei enää vastaa malliaan.

Kun merkintä on päällä, aihio, joka on jo tulokorkeuksillaan kappaleen alapuolella, estää edelleen postprosessorin ajon ylileikkauksena. Jos haluat hyväksyä tämän aihion istunnon ajaksi, kuittaa perityt vajaukset: tällöin postprosessori vertaa saamaansa aihiota ohjelman jälkeensä jättämään aihioon samassa simulointiruudukossa ja ilmoittaa huomautuksena tulokorkeudelleen jäävien solujen määrän, suurimman syvyyden ja sen sijainnin. Uusi tai syvempi vajaus estää edelleen postprosessorin ajon. Kuittaus on käytettävissä MCP:n kautta: `set_raw_stock_only`, jolle annetaan valinta `report_inherited_deficits`. Se on voimassa vain istunnon ajan; projektin avaaminen poistaa sen ja säilyttää merkinnän.

Kuittauksen soveltamisala on kapea. Se raportoi muuttumattomat vajaukset vain yhdelle pystyasentoiselle asetukselle pylväsaihiomoottorissa. Se ei vapauta niitä näissä tapauksissa:

- aihion läpikäynti kattaa useamman kuin yhden asetuksen;
- suunniteltu työvaihe käyttää vastahellitysterää;
- ohjelmassa on poltin: poltin poistaa materiaalia, jota pylväsaihio ei koskaan näe;
- kosketusjärjestelmää käytetään toisessa asetuksessa.

Lankaohjelma ei koskaan lue huomautusta. Aihiosimulointi hylkää lankalastuamisen kaikissa tapauksissa ja nimeää lankasäännöt, koska lankasäännöt varmentavat sen.

Ohjelma, jossa on vain kosketusjärjestelmän mittauksia tai polttimia, ei lastua mitään, joten sen työvaiheet eivät arvioi aihiota. Aihion läpikäynti arvioi tämän ohjelman, ja postprosessori hylkää sen ja nimeää sen, kun läpikäynti ei voi siirtää sen aihiota asetusten välillä.

Tämän soveltamisalan ulkopuolella täysi ylileikkaustarkistus pysyy voimassa.

## Ohjattu asetus: uusi asetus

Napsauta **Setups**-sivulla (**Setup > Setups**) **Guided setup…**, niin **Ohjattu asetus: uusi asetus** -ikkuna avautuu. Se käy läpi neljä vaihetta (tai kaksi, kun **Set stock and WCS now** on pois päältä) sekä luo ja aktivoi uuden asetuksen yhtenä kumottavana vaiheena:

1. **Machine**: valitse tälle asetukselle **Machine** ja **Post processor** muuttamatta dokumentin konetta tai mitään muuta asetusta. **Post processor** -luettelossa ovat valittua konetta palvelevat postprosessorit, ja se alkaa konetiedoston omalla postprosessorilla (kun se on sisäänrakennettu postprosessori, joka palvelee konetta ja poikkeaa dokumentin postprosessorista). Poista valinta **Set stock and WCS now** (oletuksena päällä), jos haluat ohittaa Stock- ja Work origin -sivut: asetus käyttää tällöin oletusarvoja, eikä aiemmin syötettyä suorakulmaista aihiota tai alkupistettä käytetä.
2. **Stock**: valitse **Replace stock with a block** (ensimmäinen asetus) tai **Define a block** (myöhempi asetus), jos haluat sijoittaa akselien suuntaisen suorakulmaisen aihion arvoilla **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** ja **Bottom Z**.
3. **Work origin**: valitse **Place the origin at XYZ**, niin voit asettaa alkupisteen arvot **Origin X**, **Origin Y** ja **Origin Z** ja säilyttää nykyisen suunnan (käytä tavallista editoria näkymästä tehtäviin poimintoihin tai suunnan muutoksiin).
4. **Review**: tarkistaa asetuksen yhteenvedon ennen kuin valitset **Finish**. Kun luot ensimmäistä asetusta ja mukana on työvaiheita, joita ei ole liitetty mihinkään asetukseen, jatka valitsemalla **I understand these changes affect unassigned operations**.

Ohjatun toiminnon ikkunassa sisältöalueen korkeus ja tila-alue pysyvät kiinteinä, joten **Back**, **Next**, **Finish** ja **Cancel** pysyvät samalla rivillä. Jos et voi jatkaa, syy näytetään tavallisena vihjeenä eikä virheenä, ja **Next** ja **Finish** ovat ensisijaiset painikkeet. MCP-työkalun ohjattu toiminto jättää postprosessorin asettamatta.

<a id="machines"></a>

## Koneet

Asetus-ryhmän työtilapainike ottaa käyttöön sisäänrakennetun koneen jyrsintää, sorvausta, jyrsinsorvausta, plasmaleikkausta, lankasahausta, uppokipinätyöstöä tai laserleikkausta varten, ja valintanauha näyttää vain ne työvaiheet, jotka kone pystyy suorittamaan. Jyrsinsorvaus tarkoittaa sorvia, jossa on pyörivät työkalut, ei sorvausta jyrsinkoneessa: katso [Jyrsinsorvaus](@/guide/check-and-post/machines.md#mill-turn). CamCraftin mukana tulee myös konetiedostoja useille Tormach-jyrsinkoneille. **Machines**-ikkunassa, joka avautuu Browserissa asetuksen Machine-solmusta, valitaan ja muokataan kone. Sen **Library**-sivulla selataan, validoidaan ja muokataan `.mch`-konetiedostoja. Katso [Konetyypit](@/guide/check-and-post/machines.md), mitä kukin tyyppi sallii.

**Machines**-ikkunassa on kaksi sivua: **This setup** ja **Library**. Ikkuna avautuu sivulle **This setup**. Library-sivulla on hakukenttä ja lähdepainikkeet **All**, **Shipped**, **My machines**, **In project** ja **Favourites**. Niiden alla olevassa taulukossa on yksi ryhmä kullekin konetyypille: Mill, Lathe, Mill-turn, Plasma, Waterjet, Laser, Wire EDM ja Sinker EDM. **My machines** luettelee itse lisäämäsi konetiedostot. Itse lisäämäsi konetiedosto (uusi, kopio, tuonti) saa tähden, ja voit poistaa tähden. **Favourites** luettelee tähdellä merkityt koneet; sivu avautuu siihen, kun jollakin koneella on tähti, muuten kohtaan **All**. Asetuksen käyttämä kone pysyy luettelossa jokaisen painikkeen kohdalla. Haku tai lähdepainike avaa jokaisen ryhmän, jossa on osuma. Tietokortti näyttää valitun koneen ominaisuudet. Alatunnisteen **New...** luettelee konetyypit ja aloittaa uuden, valitun tyypin konetiedoston. Alatunniste pysyy näkyvissä, kun vierität taulukkoa tai korttia.

Yksi napsautus valitsee koneen tarkasteltavaksi eikä muuta asetusta. Sivun yläosan **Use for** -luettelo nimeää aktiivisen asetuksen, ja alatunnisteen painikkeessa lukee **Use for <setup>** kyseisellä nimellä. Kun napsautat painiketta tai kaksoisnapsautat taulukossa kelvollista riviä, jonka konetta ei ole kiinnitetty asetukseen, valittu kone määritetään aktiiviselle asetukselle yhtenä kumottavana vaiheena (Ctrl+Z tai Cmd+Z palauttaa edellisen koneen). Ikkunassa voi näkyä asetus, joka ei ole aktiivinen. Silloin Library-sivulla lukee `<setup> is not the active setup`, ja painike ja kaksoisnapsautus kirjoittavat silti aktiivisen asetuksen koneen. Jos valittu kone on jo kiinnitetty, painike ei ole käytössä, ja `Cannot assign:` kertoo sen. Kone, joka ei läpäise kelpoisuustarkistusta, näyttää tekstin `Cannot assign - fails validation`; sen hylkäyssyyt ovat Issues-rivejä.

Koneluettelossa, työkalukirjastoikkunan pidinluettelossa, lastuamisrivien materiaaliluetteloissa sekä työkaluoppaan lähdetyökalu- ja lähdepidinluetteloissa on tekstikenttä avatun luettelon yläosassa. Kirjoittaminen suodattaa luettelon kohtia (kirjainkoolla ei ole väliä, haku osuu mihin tahansa nimen osaan); nuolinäppäimet siirtävät valintaa, Enter valitsee ja Escape sulkee luettelon ja säilyttää vanhan arvon.

Konetiedosto ilmoittaa tietoja, kuten akselien liikealueen, karan pyörimisnopeusalueen ja jäykän kierteityksen tuen. CamCraft tarkistaa ohjelman kiinnitetyn koneen ilmoittamia tietoja vasten ennen postprosessointia. Konetiedosto ei takaa, että todellista konetta on turvallista ajaa: tarkista sen luvut koneesi käyttöohjeesta.

## Asetukset eri koneilla

Asetukset voivat olla eri koneilla tai postprosessoreilla. Kukin tällainen ryhmä generoidaan omalla koneellaan, ja Post kirjoittaa yhden NC-tiedoston konetta ja postprosessoria kohti; kukin tiedosto tarkistetaan omaa konettaan vasten.

<a id="setup-sheets"></a>

## Asetuslomakkeet

Setups-sivu luettelee kunkin asetuksen työkalut vaihtojärjestyksessä sekä lastuamisen ja pikaliikkeiden pituudet ja arvioidun ajan. **Export setup sheets…** kirjoittaa yhden tekstisivun asetusta kohti. Postprosessointi ei kirjoita niitä.

Jokainen generoitu työvaihe näyttää myös oman arvioidun aikansa: Browser-rivillään ("est 2:06"), Properties-sivunsa tilapalkissa ja omalla rivillään työkalunsa alla Tool list -luettelossa, jossa lastuamisaika ja pikaliikeaika näkyvät erikseen (lastuamisaika sisältää työkiertojen odotusajat). Vanhentunut, epäonnistunut, estetty tai koskaan generoimaton työvaihe ei näytä aikaa ("stale" (vanhentunut) tai "-"), ei koskaan 0. Kukin Tool list -luettelon työkalurivi on sen työvaiheiden summa, johon lisätään 20 s jokaista työkalun latausta kohti; lisäys näkyy omana "tool change" (työkalunvaihto) -rivinään. Kun työvaihe on vanhentunut, sen vanha rata lasketaan edelleen työkaluriviin, joten työvaiherivien summa ei vastaa työkaluriviä, ennen kuin generoit työvaiheen uudelleen. MCP:n kautta `get_job` antaa kullekin ajantasaiselle työvaiheelle arvot `est_s`, `est_cut_s` ja `est_rapid_s` sekunteina.

Kun työvaiheessa **Entry positions (pre-drilled)** on käytössä, lomake kehottaa työvaiheen rivin alla koneenkäyttäjää poraamaan sisäänajoreiät ensin. Kun ajantasainen työstörata laskeutuu porattuihin reikiin, lomake luettelee jokaisen sisäänajon: sen sijainnin, sisäänpiston alimman Z:n kyseisessä kohdassa, poran halkaisijan sekä Drill-työvaiheen nimen ja työkalun. Jos rata ei laskeudu yhteenkään porattuun reikään (esimerkiksi pora on liian kapea), lomake kertoo sen ja että työvaiheen sisäänajo pysyy voimassa. Jos työstörata ei ole ajantasainen, lomake kertoo, että sisäänajokohtia ei tiedetä: generoi työvaihe. Sijainnit ovat kohtia, joissa työvaiheen suora syöttöliike alaspäin kohtaa saman asetuksen aiemman Drill-työvaiheen vastaavan liikkeen 0.001 mm:n tarkkuudella. Työvaihe, jossa tämä kytkin ei ole käytössä, ei tulosta mitään.

Siitä, mitä yksikköä ja nollapistettä kukin luku käyttää, katso [Yksiköt ja koordinaatit](@/guide/reference/units-and-coordinates.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
