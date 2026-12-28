+++
title = "Kappaleen kiinnitys ja kiinnitysvälineet"
description = "Koneruuvipuristimet, levyt, lisävarusteet, istukat ja tuodut kappaleen kiinnitysvälineet sekä se, miten tarkistukset käsittelevät niitä."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Kappaleen kiinnitysväline on terästä, johon kone ei saa osua. CamCraft pitää sen mukana törmäystarkistuksissa: postprosessointia edeltävä tarkistus lukee kiinnitysvälineet reaaliaikaisesti, joten työkalu tai pidin, joka osuisi koneruuvipuristimen kiinnitysleukaan tai kiinnittimeen, hylätään ennen kuin mitään postprosessoidaan, ja viestissä mainitaan sen nimi. Kun kappaleen kiinnitys mallinnetaan, verify-tarkistukseen voi alkaa luottaa. Kappaleen kiinnitysvälinettä ei koskaan koneisteta; työvaihe, jonka lähde on kiinnitysväline, hylätään.

Kaikki alla kuvattu lisätään selaimessa asetuksen solmuun {{ <icon name="tree-fixture" /> }} **Fixtures** (jokaisella asetuksella on omansa), ja jokainen sijoitus tai muokkaus on yksi kumottava vaihe. Jokaisella toiminnolla on myös MCP-työkalu, joka mainitaan kunkin lajin kohdalla.

## Sisäänrakennetut koneruuvipuristimet

**Add built-in vise…** avaa valintaikkunan, jossa on kokoluettelo (leuan leveys) ja **5-axis self-centering** -luettelo. Vakiomallisessa koneruuvipuristimessa on kiinteä kiinnitysleuka ja liikkuva kiinnitysleuka; itsekeskittävä koneruuvipuristin sulkee molemmat leuat kohti keskikohtaansa, joten aihio asettuu keskelle. **Place** sijoittaa puristimen koneelle asetuksen aihioon sovitettuna: ennen sijoittamista valintaikkuna näyttää, mihin koneruuvipuristin tulee ja kuinka paljon leuat avautuvat, tai ilmoittaa, että asetuksessa ei vielä ole aihiota (se tarjoaa painiketta **Open the Stock page**). Kun **Fit to the stock** on valittuna, **Turn about Z (yaw)** hyväksyy neljänneskierrokset (`0`, `90`, `180` tai `270` astetta), jotta leuat puristavat Y- tai X-suunnassa; jos aihio on nykyisessä kääntöasennossa liian leveä ja 90 asteen kääntö mahdollistaisi sovittamisen, hylkäysviestissä mainitaan kyseinen kääntö.

Koneruuvipuristimen rivillä **Jaw opening** ja **Set opening** muuttavat avautumaa, ja **Open to stock** sulkee liikkuvan kiinnitysleuan aihiota vasten. MCP: `add_builtin_vise` (valinnaisella parametrilla `turn_deg`, kun `fit_to_stock` on tosi), `set_vise`.

## Lisävarusteet

**Add accessory…** lisää suuntaispaloja, 1-2-3-palan, porraspalan, kiinnitysraudan tai pehmeän kiinnitysleuan. Kukin luodaan muutamasta mitasta, joita voit muokata myöhemmin. MCP: `add_accessory`, `set_accessory`.

Pehmeän kiinnitysleuan pohjaksi voi valita yhden yhdeksästä valmiista vakiokokojen esiasetuksesta: 4 in -leuat koossa 4 x 2 x 1 ja 4 x 1.5 x 1, 5 in -leuka koossa 5.2 x 2 x 1, 6 in -leuat koossa 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 ja 6 x 2.5 x 1 sekä 8 in -leuat koossa 8 x 3 x 1 ja 8 x 3 x 1.5 (pituus x korkeus x paksuus tuumina). Luettelo on tarkoitettu avuksi, se ei ole valmistajan tuoteluettelo. Leukaan tallennetaan myös sen pulttien keskiöväli, ruuvi (pelkkää tekstiä, enintään 40 merkkiä) ja materiaali, `aluminum` tai `steel`. Pulttien keskiövälin on oltava positiivinen ja pienempi kuin leuan leveys. Mikään ei vielä lue materiaalitietoa. MCP:ssä `add_accessory` ottaa parametrin `preset`; `add_accessory` ja `set_accessory` ottavat parametrit `bolt_centres`, `screw` ja `material`. Vanhemmat projektit latautuvat muuttumattomina.

![Sisäänrakennettu kuuden tuuman koneruuvipuristin pitää aihiota suuntaispalojen päällä, ja tasojyrsinnän ja ääriviivan työstöradat väistävät kiinnitysleuat](../../../images/guide/workholding-vise-toolpath.png)

Samasta valintaikkunasta lisätään sorvin istukka: 3-leukaistukka, 4-leukaistukka tai kiinnitysholkki-istukka. Kun **Fit to the stock** on valittuna, istukka sulkeutuu asetuksen pyöreän aihion ympärille niin, että istukan otsapinta on aihion alapinnan kohdalla; ruutu on valmiiksi valittuna, kun aihio on pyöreä. Kiinnitysleuoilla varustetussa istukassa on kaksi lisävalintaa:

- **Grip**: **Outside** (kiinnitysleuat sulkeutuvat kappaleen ympärille) tai **Inside (in a bore)** (leuat avautuvat kappaleen reikään; kiinnityshalkaisija on kyseinen reikä, ja leuat ulottuvat siitä sisäänpäin). Sisäpuolinen kiinnitys sijoitetaan sijainnin perusteella, koska aihio ei ilmoita reikäänsä.
- **Step height** ja **Step depth**: porrasleuat. Kappale lepää portaan päällä, joten sovitetun istukan otsapinta on portaan korkeuden verran aihion alapuolella. Jätä molempien arvoksi 0, jos leuoissa ei ole porrasta.

## Kiinnityslevyt ja modulaariset koneruuvipuristimet

**Add fixture plate…** lisää reikäruudukolla varustetun (työkalu)levyn: koko, reikäjako, ensimmäisen reiän siirto ja kierre. Ruudukon paikat nimetään kuten laskentataulukon solut. Levyn rivillä on toiminto **Add mod vise pair…**: kiinteä leukapala ja säädettävä leukapala, jotka pultataan valittuihin ruudukon reikiin painikkeella **Place pair**. **Edit jaw block…** sisältää toiminnot **Set figures** ja **Re-fit to stock**. Tuodusta levystä voidaan tunnistaa sen reikäruudukko. Sisäänrakennetut levyt piirretään umpinaisina (reiät täytettyinä), mikä on tarkistusten kannalta turvallinen puoli. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Tuodut kappaleen kiinnitysvälineet ja kirjasto

**Import fixture…** lukee hilaverkko- tai STEP-tiedoston kappaleen kiinnitysvälineeksi. Valmistajan mallin käsittelyvaiheet (yksiköiden tarkistus, suuntaus, sijoitus) on kuvattu [valmistajien kiinnitysvälineitä käsittelevällä sivulla](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** tallentaa kiinnitysvälineen kirjastoon (se kysyy ennen kuin korvaa samannimisen kohteen), ja **Insert from library…** sijoittaa tallennetun välineen toiseen asetukseen tai dokumenttiin. MCP: `add_fixture`.

Kirjastoikkunat näyttävät kirjastotiedoston ylhäällä ja pitävät painikkeensa kiinteässä alapalkissa. Toiminnossa **Save fixture to library** on valintaruutu jokaiselle asetuksen kappaleen kiinnitysvälineelle, **Placed by**-valinta (**Model origin** tai **Bottom centre**) ja valinnainen **Note**. **Insert from library** luetteloi tallennetut kappaleen kiinnitysvälineet fasettimäärineen ja huomautuksineen ja ottaa vastaan sijoituspisteen (X, Y, Z ja kolme kiertoa), johon kappaleen kiinnitysväline sijoitetaan asetuksessa. Kysymykset **Replace in the library** ja **Delete from the library** avautuvat ikkunan päälle: poisto muokkaa kirjastotiedostoa, eikä sitä voi kumota. Enter ei vastaa kumpaankaan kysymykseen; napsauta **Replace** tai **Delete**. Cancel tai Escape pitää ikkunan auki ja hylkää vain kysymyksen.

Sijoita kappaleen kiinnitysväline sen rivillä toiminnolla **Place…** (X, Y, Z ja kiertokulma pystyakselin ympäri) tai toiminnolla **Locate part…**, joka sovittaa kappaleen pinnan tai kärkipisteen kappaleen kiinnitysvälineen pintaan tai kärkipisteeseen (yhdestä kolmeen vastinparia, esimerkiksi pohja, kiinnitysleuka ja vaste). Sijoitus, joka vie kappaleen tai aihion kappaleen kiinnitysvälineen sisään, antaa varoituksen, joka nimeää molemmat sekä pisteen päällekkäisen alueen läheltä. Se on varoitus eikä hylkäys, koska koneruuvipuristin piirretään usein suljettuna nimelliskappaleen päälle.

## Kappaleen kiinnitys sorvauksessa

Istukka on sisäänrakennettu lisävaruste (yllä) tai tuotu tai kirjastosta lisätty kappaleen kiinnitysväline. Jätä **Fixed (does not turn with the part)** pois päältä istukalle, joka pyörii kappaleen mukana. Valitse se kärkipylkälle tai työpöydälle, joka pysyy paikallaan, kun kiertoakseli pyörittää kappaletta, ja joka tarkistetaan koneen koordinaatistossa.

Sorvin tai jyrsinsorvin (pyörivät työkalut) asetuksessa on lisäksi Setups-sivulla **Workholding max rpm** (**Apply rpm** / **Clear rpm**), joka on istukan tai kiinnitysholkin suurin sallittu nimelliskierrosnopeus. Sitä noudatetaan näin:

- Vakiolastuamisnopeus (G96) rajoitetaan pienimpään seuraavista enimmäisarvoista: koneen, työkalun ja kappaleen kiinnityksen.
- Postprosessori hylkää rajan ylittävän vakiokierrosnopeuden (G97) työvaiheen eikä koskaan rajoita sitä hiljaisesti: lastuaminen suunniteltiin tuolle kierrosnopeudelle, joten korjaus on sinun tehtäväsi.
- Kappaleen pyörittäminen C-akselilla (pyörivät työkalut) arvioidaan vertaamalla koneen C-akselin nopeutta rajaan.

MCP: `set_workholding_max_rpm`.

Myös sorvin työkalunpitimen runko arvioidaan asetuksen kappaleen kiinnitystä vasten: istukan kiinnitysleukoja, jotka pyörivät kappaleen mukana, ja paikallaan pysyviä teräsosia, kuten kärkipylkkää tai kiinteää tukilaakeria, vasten. Kun kappaletta X:n ympäri kääntävä 4. akseli indeksoi, postprosessori tarkistaa, että pyörivä kappale mahtuu ohittamaan pinnan, johon kiertoakseli on pultattu, sekä kiertoakselin varrella olevat kiinteät kappaleen kiinnitysvälineet. Osuma saa postprosessorin hylkäämään ajon, ja ilmoitus mainitsee osuman kohteen nimeltä. Paikallaan pysyvä teräsosa, jota pyörähdystarkistus ei pysty lukemaan, nimetään arvioimatta jääneeksi.

## Router-jyrsin ja plasma

CamCraftissa ei ole alipainetyöpöydän eikä säleikköpöydän mallia. Router-jyrsimellä työstettävälle tasaiselle levylle [Levytyö](@/guide/check-and-post/machines.md) määrittää levyn, Z-nollan sijainnin (levyn yläpinta tai uhrilevy), sen, kuinka syvälle läpilastuaminen saa ulottua uhrilevyyn, sekä kiinnittimien varmuuskorkeuden. Kappaleen kiinnitysvälineet ovat vältettävää terästä, joten ruuvin tai kiinnittimen voi mallintaa tuotuna tai lisävarusteena olevana kappaleen kiinnitysvälineenä, eikä mikään pidä levyä paikallaan puolestasi.

## Kun aihio muuttuu

Kiinnitysväline sovitetaan aihioon yhden kerran. Se ei liiku, kun muutat myöhemmin aihion kokoa tai paikkaa. Jos koneruuvipuristin, aluspalat, levy, tukipala tai istukka on silloin irti aihiosta tai sen sisällä, Issues-kortti kertoo, mikä ja kuinka paljon, ja postprosessorin tuloste estetään. Paina **Seat on the stock** tai, jos mikään ei kannattele kappaletta ja kiinnitysleuat pitävät sitä, **Part hangs here**. Kun aihio on siirtynyt kokonaan pois ainoasta koneruuvipuristimesta tai ainoalta tukipalalta, rivi ilmoittaa etäisyyden: sovita kiinnitysväline aihioon uudelleen tai siirrä se sinne. Istukka, joka ei pysty sulkeutumaan uuteen aihioon, kuten suorakulmaiseen kappaleeseen, estää myös postprosessorin tulosteen: käytä sopivaa istukkaa tai aihiota, tai näytä todelliset leuat tuodulla kiinnitysvälineellä. Tuodun tai piirretyn kiinnitysvälineen tukipintaa ei tarkisteta tässä: tarkista se itse.

## Toistensa päällä seisovat kappaleen kiinnitysvälineet

Koneella tukipala tai koneruuvipuristin seisoo sen päällä, mikä on sen alla. Kun mallissa on rako kappaleen alla olevan kiinnitysvälineen ja sen alapuolisen kiinnitysvälineen välillä, alempi on koneella korkeammalla kuin mallissa, ja lastuaminen voisi osua siihen. Postprosessorin tuloste estetään silloin: "is modelled 2.000 mm over fixture ... and stands on nothing" (mallinnettu toisen kiinnitysvälineen yläpuolelle, eikä sen alla ole mitään). **Issues** näyttää saman rivin. Korjaa korkeudet toiminnolla **Place…**. Jos rako on myös koneella, paina **Gap is right**. Vastaus koskee vain tätä etäisyyttä: toinen rako kysytään uudelleen. Kun hilaverkossa on liian monta pintakolmiota luettavaksi, ilmoitus nimeää jokaisen kiinnitysvälineen, jota ei arvioitu: vertaa niiden korkeuksia koneeseen ennen kuin vahvistat. Alin kiinnitysväline seisoo työpöydällä eikä tarvitse vastausta. Tappi, pultti tai mutteri, joka vain roikkuu levyssä, ei kannattele mitään: ilmoitus kertoo silloin, että kiinnitysväline "rests only on" (lepää vain sen päällä), "which is not shown to stand" (eikä sen ole osoitettu seisovan minkään päällä). Vain tasainen, vaakasuora kosketus lasketaan. Pyörötanko, V-lohko tai kiila "touches ... on a line or a slope only" (koskettaa vain viivaa tai vinopintaa pitkin) tai näyttää etäisyyden, myös silloin kun sen korkeus on oikea: vertaa sitä koneeseen ja paina **Gap is right**. Kiinnitintä, jonka alla on ilmaa, ei arvioida. MCP: `confirm_fixture_gap`.

## Toiset asetukset

**New setup**, kun **Carry stock and WCS over** on valittuna, kopioi aihion ja nollapisteen siirron; sijoita kopio uudelleen kuvaamaan uudelleenkiinnitystä. Asetus, jonka aihion lähteenä on se, mitä aiemmasta asetuksesta jäi, tarkistaa kappaleen kiinnitysvälineensä tätä siirrettyä aihiota vasten. Koneruuvipuristimen kiinnitysleuka tai kiinnitin, joka on aiemman asetuksen jäljelle jättämän materiaalin sisällä, hylätään: asetuksen kappaleen kiinnitysväline "stands inside the stock carried from" (on aiemmasta asetuksesta siirretyn aihion sisällä), joten siirrä kappaleen kiinnitysvälinettä tai tarkista kiinnitys uudelleen.

Myös **Fit to the stock**, **Open to stock** sekä aluspalojen, istukan ja mod vise -puristimen sovitukset käyttävät tätä siirrettyä aihiota. Kun ensimmäinen asetus tasojyrsi yläpinnan ja toinen kääntää kappaleen ympäri, koneruuvipuristin seisoo tasojyrsityn puolen alla ja leuat sulkeutuvat siihen, mikä niiden välissä on. Jos aiemman asetuksen työvaihe on vanhentunut, sovitus hylätään ja mainitaan nimeltä: generoi työvaihe ensin tai aseta koneruuvipuristin paikan mukaan.

Tällaisen asetuksen sisäänrakennetun koneruuvipuristimen on oltava tämän aihion kohdalla. Kappaleen on levättävä puristimen pohjalla tai pohjalla seisovilla aluspaloilla, ja molempien leukojen on kosketettava sitä. Jos näin ei ole, Issues-kortti kertoo, mikä on vialla ja kuinka paljon, Fixture-tarkistus ei mene läpi ja postprosessorin tuloste estetään. Vastauksia on kaksi:

- **Seat on the stock** siirtää koneruuvipuristimen aluspaloineen ja sulkee leuat yhtenä kumoamisaskeleena. Mikään ei liiku ennen kuin painat sitä.
- **Part hangs here** ilmoittaa, että mikään ei kannattele kappaletta ja että leuat pitävät sitä tällä korkeudella, esimerkiksi koska otit aluspalat pois. Se kattaa vain korkeuden. Kun aihio, leuat, aluspalat tai koneruuvipuristin muuttuvat, CamCraft kysyy uudelleen.

Kappaleen, joka lepää levyllä, tukipalalla tai aluspaloilla ilman koneruuvipuristinta, on kosketettava jotakin niistä. Levyllä oleva kiinnitin tai vaste ei muuta tätä. Myös pehmeän kiinnitysleuan upotuksen pohja lasketaan. CamCraft ei vielä tarkista, minkä päällä kiinnitysvälineet seisovat: kun koneruuvipuristin tai tukipala on levyn yläpuolella niin, että väliin jää rako, postprosessori kehottaa tarkistamaan nämä korkeudet.

Kun aiempi asetus lastusi kappaleen irti kehyksestään, vain kappaleen sisältävä osa on kiinni. Kehys on yhä asetuksen aihiossa: anna asetukselle oma aihio, jos haluat kiinnittää sinne, missä kehys oli. Tuodun koneruuvipuristimen tukipintaa ei tarkisteta, ja postprosessori sanoo sen. Vertaa mallia koneeseen ja paina **I checked the seat**: rivi poistuu, kunnes aihio, kappale tai kiinnitysväline muuttuu. Sama vastaus koskee pyörötankoa, joka makaa ja jota on lastuttu aiemmassa asetuksessa, koska sen pyöreät sivut tunnetaan vain noin puolen millimetrin tarkkuudella. Jos poikkeama on tätä suurempi, postprosessorin tuloste estetään ja ilmoitus kertoo etäisyyden. MCP: `seat_fixture`.

Työvaiheen op 2 pehmeät kiinnitysleuat ovat lisävaruste toisessa asetuksessa. Katso [Asetukset](@/guide/set-up/setups.md).

## Yleiset hylkäykset

| Teit näin | Näet tämän | Korjaus |
|---|---|---|
| Työkalu tai työkalunpidin osuu kappaleen kiinnitysvälineeseen | tarkistusportin ongelmarivi `<operation>: <hit>`, joka nimeää liikkeen ja teräsosan, johon osuttiin | siirrä kappaleen kiinnitysvälinettä tai muuta työstörataa tai työkalua |
| Kappaleen kiinnitysvälinettä ei voida arvioida (avoin hilaverkko) | kappaleen kiinnitysväline arvioidaan sen rajauslaatikon perusteella, jolloin mahdollinen virhe on osuman suuntaan | korjaa hilaverkko tai hyväksy rajauslaatikko |
| Sijoitit kappaleen kiinnitysvälineen kappaleen tai aihion sisään | varoitus: kappale "would sit inside the fixture" (olisi kappaleen kiinnitysvälineen sisällä) tai aihio "would sink into the fixture" (uppoaisi kappaleen kiinnitysvälineeseen) | sijoita se uudelleen tai tee vastinparitus uudelleen |
| Postprosessoitu, kun kiinnitysväline on piirretty kappaleen tai lastuamattoman aihion sisään | kiinnitysväline "is drawn inside" (on piirretty sisään) kappaleeseen tai aihioon, ja piste | aseta kappaleen kiinnitysväline sinne, missä se on koneella, tai korjaa sen koko, malli tai aihio |
| Myöhemmän asetuksen kappaleen kiinnitysväline piirretty aihioon, jota aiempi asetus on voinut lastuta | "not checked for steel inside the work" (työkappaleen sisällä olevaa terästä ei ole tarkistettu), kiinnitysväline ja aihio mainittuina | varmista, että kappaleen kiinnitysväline on kohdassa, josta aihio on lastuttu pois |
| Istukan kiinnitysleuka on asetukseen siirretyn aihion sisällä | kappaleen kiinnitysväline "stands inside the stock carried from" (on siirretyn aihion sisällä) aiemmasta asetuksesta | siirrä kappaleen kiinnitysvälinettä |
| Kappaleen kiinnitysväline on mallinnettu raon päälle | kappaleen kiinnitysväline "is modelled N mm over fixture ... and stands on nothing" (mallinnettu toisen kiinnitysvälineen yläpuolelle, eikä sen alla ole mitään) | korjaa korkeudet tai paina Issues-kohdassa **Gap is right** |
| Koneruuvipuristin sovitettu ennen kuin aiempi asetus tasojyrsi sen tukipinnan puolen | "the stock that 'NAME' leaves starts N mm over its floor" (nimetyn asetuksen jättämä aihio alkaa koneruuvipuristimen pohjan yläpuolelta) | **Seat on the stock** sen rivillä Issues-kohdassa |
| Aihiota muutettu koneruuvipuristimen sovittamisen jälkeen | "the stock starts N mm over the parallels" (aihio alkaa aluspalojen yläpuolelta) tai "a jaw stands N mm off the stock" (kiinnitysleuka on irti aihiosta) | **Seat on the stock** sen rivillä Issues-kohdassa |
| Sovitus asetuksessa, jonka aiemmat työvaiheet ovat vanhentuneita | aiemman asetuksen jättämä aihio "is not known" (ei ole tiedossa) | generoi tuo työvaihe ja sovita sitten uudelleen |
| G97 yli istukan sallitun kierrosnopeuden | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (pyörittää kappaletta yli asetuksen kappaleen kiinnityksen enimmäiskierrosnopeuden) | pienennä työkalun kierrosnopeutta tai ilmoita istukan todellinen sallittu kierrosnopeus |
| Kappaleen pyöritys C-akselilla yli sallitun kierrosnopeuden, tai C-akselin nopeutta ei ole ilmoitettu | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (pyörittää kappaletta C-akselilla yli asetuksen kappaleen kiinnityksen enimmäisarvon) tai "the machine states no C rate" (koneelle ei ole ilmoitettu C-akselin nopeutta) | ilmoita istukan todellinen sallittu kierrosnopeus tai koneen C-akselin nopeus |
| Muokkasit tuodun kappaleen kiinnitysvälineen avausta | "is not a built-in vise (an imported fixture has a fixed shape)" (ei ole sisäänrakennettu koneruuvipuristin; tuodulla kappaleen kiinnitysvälineellä on kiinteä muoto) | mallinna avaus, jota aiot käyttää, tai käytä sisäänrakennettua koneruuvipuristinta |
| Raja, joka on alle 1 rpm tai ylittää ylärajan | "a workholding maximum must be at least 1 rpm" (kappaleen kiinnityksen enimmäisarvon on oltava vähintään yksi kierros minuutissa) | kirjoita todellinen sallittu kierrosnopeus |

## Jätetty pois

Pehmeiden kiinnitysleukojen lastuamisella ja kärkipylkän kärjillä ei ole CamCraftissa omaa mallia. Koneruuvipuristimen syvyyttä lyhyempi työkalun ulkonema näkyy vain siten, että työkalunpidin tai työkalu osuu kiinnitysleukaan, ei erillisenä omana ilmoituksenaan.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
