+++
title = "Näppäimistö ja hiiri"
description = "Kaikki pikanäppäimet ja osoitineleet Windowsissa, Linuxissa ja macOS:ssä."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tällä sivulla luetellaan näppäimet ja osoitineleet, joille CamCraftissa on nykyään toiminto. Jokainen rivi on tarkistettu koodista. Näppäimissä käytetään alustan komentonäppäintä: Ctrl Windowsissa ja Linuxissa, Cmd macOS:ssä. Kun rivillä lukee **Control**, näppäin on fyysinen Control-näppäin kaikilla alustoilla, ei Cmd. Kaikki, mikä ei ole taulukossa, on kohdassa [Vielä ilman näppäin- tai hiiritoimintoa](#not-bound-yet).

## Tiedosto ja muokkaus

| Toiminto | Windows/Linux | macOS |
|---|---|---|
| Uusi asiakirja | Ctrl+N | Cmd+N |
| Avaa malli | Ctrl+I | Cmd+I |
| Avaa projekti | Ctrl+O | Cmd+O |
| Tallenna | Ctrl+S | Cmd+S |
| Tallenna nimellä | Ctrl+Shift+S | Cmd+Shift+S |
| Aja ohjelma postprosessorilla | Ctrl+P | Cmd+P |
| Lopeta | Ctrl+Q | Cmd+Q (sovellusvalikon Quit tekee saman) |
| Kumoaminen | Ctrl+Z | Cmd+Z |
| Tee uudelleen | Ctrl+Y tai Ctrl+Shift+Y | Cmd+Y tai Cmd+Shift+Y |
| Kopioi valittu työvaihe | Ctrl+C | Cmd+C |
| Liitä kopioitu työvaihe | Ctrl+V | Cmd+V |
| Poista valittu kohde | Delete | Fn+Delete (eteenpäin poistava näppäin; ei tarkistettu laitteistolla) |
| Hyväksy kirjoitettu arvo (parametrikentät ja STEP-budjettikentät) | Enter | Enter (Return) |

Uuden luonti, avaaminen, tallentaminen, postprosessorin ajo, lopettaminen, kopiointi, liittäminen ja poistaminen eivät tee mitään, kun näppäimistön kohdistus on tekstikentässä, joten kirjoitettu kirjain ei koskaan avaa valintaikkunaa. Kumoaminen ja uudelleen tekeminen toimivat kaikkialla.

Näppäimet, jotka muuttavat ikkunan takana olevaa asiakirjaa (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P ja I), eivät myöskään tee mitään, kun kirjasto-, muokkain-, asetus- tai kehoteikkuna on auki, esimerkiksi työkalukirjasto, ja tilarivi kertoo, mikä ikkuna pitää näppäintä hallussaan; File-näppäimet (New, Open, Save, Post, Quit) toimivat edelleen.

## Ikkunat ja kehotteet

Escape sulkee ikkunapinon päällimmäisen ikkunan: **Tips**, **Keyboard shortcuts**, **Panel setups**, **Set API key** -syöttöikkunan ja vastaavat ikkunat. Yksi painallus sulkee yhden ikkunan, ei koskaan sen alla olevaa, ja Escape odottaa niin kauan kuin kehote on auki. **Set API key** -syöttöikkunan sulkeminen ei tallenna mitään.

Enter ei koskaan vastaa kehotteeseen, joka pyytää päätöstä. Napsauta kehotteessa **Unsaved changes** painiketta **Save**, **Don't Save** tai **Cancel**; korvauskehotteessa napsauta painiketta **Save As**, **Overwrite** tai **Cancel**. Escape ja sulkemispainike vastaavat painiketta **Cancel**.

## Työvaiheet

| Toiminto | Windows/Linux | macOS |
|---|---|---|
| Generoi valittu työvaihe | Ctrl+G | Cmd+G |
| Simuloi | Ctrl+M | Cmd+M |
| Hae komentoja (tekstikentän ulkopuolella) | S | S |

## Näkymä

| Toiminto | Windows/Linux | macOS |
|---|---|---|
| Sovita koko näkymän sisältö ruutuun | F | F |
| Vaihda perspektiivin ja ortografisen projektion välillä | P | P |
| Käännä näkymää 15 astetta | Nuolinäppäimet: Left, Right, Up tai Down | Sama |
| Käännä näkymää 90 astetta | Shift ja nuolinäppäin | Sama |
| Lähennä tai loitonna kertoimella 1.25 näkymän keskipisteen suhteen | PageUp tai PageDown | Sama |
| Piirteiden mittaus: ota käyttöön tai sulje (tekstikentän ulkopuolella) | I | I |
| Suurenna käyttöliittymän mittakaavaa | Ctrl+Plus tai Ctrl+Equals | Cmd+Plus tai Cmd+Equals |
| Pienennä käyttöliittymän mittakaavaa | Ctrl+Minus | Cmd+Minus |
| Palauta käyttöliittymän mittakaava | Ctrl+0 | Cmd+0 |

## Hiiri näkymäalueella

| Toiminto | Windows/Linux | macOS |
|---|---|---|
| Kierto | Vedä vasemmalla painikkeella (kun siirtymä ylittää 4 px) tai vedä keskipainikkeella | Sama. Keskipainikkeella vetäminen vaatii keskipainikkeen |
| Panorointi | Vedä oikealla painikkeella | Sama |
| Zoomaus | Hiiren rulla riveinä tai sivuina, kohdistinta kohti (katso rullan asetukset alempaa) | Sama |
| Poiminta (valitse malli tai näissä tiloissa pinta, särmä tai kärkipiste) | Napsauta vasemmalla painikkeella vetämättä | Napsauta vasemmalla painikkeella vetämättä |
| Kohdista vakionäkymään näkymäkompassista | Napsauta vasemmalla painikkeella akselin kärkeä (napsauta uudelleen saadaksesi vastakkaisen puolen) | Sama |
| Sovita kaikki ruutuun näkymäkompassista | Napsauta vasemmalla painikkeella **Home** | Sama |
| Kierrä näkymäkompassista | Vedä kompassin päällä | Sama |

Rullan asetukset ovat kohdassa **Settings > Navigation**, hiiren painikemäärittelyn alla:

- **Reverse zoom direction**: oletuksena pois päältä. Se kääntää rullalla, nipistyksellä ja vetämällä tehtävän zoomauksen suunnan. **SolidWorks** ottaa sen käyttöön, kun valitset kyseisen määrittelyn.
- **Zoom to the cursor**: oletuksena päällä. Pois päältä zoomaus tapahtuu näkymän keskipisteen suhteen.
- **Mouse wheel zoom speed**: oletuksena 1.00x, välillä 0.25x–4.00x. Se skaalaa jokaisen rullan pykälän.
- **Smooth wheel zoom**: oletuksena päällä. Pois päältä jokainen pykälä toteutetaan yhdessä ruudunpäivityksessä.

Nuolinäppäimet sekä PageUp- ja PageDown-näppäimet toimivat vain, kun osoitin on näkymän päällä, näppäimistön kohdistus ei ole missään kentässä tai ohjausobjektissa eikä mikään valikko tai ponnahdusikkuna ole auki. Käynnissä oleva simulointi pitää nuolinäppäimet itsellään. Avoin simulointi pitää PageUp- ja PageDown-näppäimet itsellään.

Kierto- ja Panorointi-rivit kuvaavat CamCraftin omaa hiiren painikemäärittelyä, joka on oletus. Jos haluat muuttaa keski- ja oikean painikkeen toimintaa, avaa **Settings > Navigation** ja valitse **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD tai HFSS. Luettelo on sama kuin SolidCraftissa, joten molemmat ohjelmat voivat käyttää samaa määrittelyä. Luettelon alla oleva rivi kertoo, mitä hiiri tekee, ja näkymän vihjerivi noudattaa määrittelyä. Vasemmalla painikkeella vetäminen kiertää näkymää jokaisessa määrittelyssä, ellei määrittely anna kyseiselle vedolle toista toimintoa, kun Shift tai Alt on painettuna. Valinta tallennetaan käyttäjäkohtaisesti, ei projektiin.

Orbit-, Pan- ja Zoom-painikkeet lukitsevat työkalun **fyysiselle hiirelle**. Työkalu ottaa haltuunsa hiirellä vetämisen millä tahansa hiiren painikkeella. Suora kosketus ja tarkkuuskosketuslevyn eleet eivät käytä tätä lukittua hiirityökalua.

Tavallinen napsautus tyhjään kohtaan mallitilassa tyhjentää valinnan. Napsautus oikealla painikkeella näkymäalueella ei avaa valikkoa; se aloittaa hiiren painikemäärittelyn oikean painikkeen vedon (oletuksena panorointi), joten napsautus oikealla painikkeella ilman liikettä ei tee mitään.

## Kosketusnäyttö ja kosketuslevy

Kosketusnäytöllä napautus poimii ja yhden sormen veto kiertää näkymää, kuten vasen painike. Kaksi sormea panoroi näkymää, ja nipistys zoomaa eleen keskipisteen suhteen. Kosketusele pitää näkymän hallussaan, kunnes viimeinenkin sormi nostetaan, joten yhden sormen nostaminen ei koskaan käynnistä vahingossa kiertoa tai poimintaa.

Windowsin tarkkuuskosketuslevyllä kahden sormen liike panoroi näkymää, ja nipistys zoomaa osoitinta kohti. Hiiren rulla zoomaa edelleen, kuten ennenkin.

Kun ele on käynnissä, näkymän vihjerivi näyttää hiiriohjauksen sijaan kosketus- tai kosketuslevyohjauksen ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom" (Kosketus: napautus poimii · yhdellä sormella kierto · kahdella sormella panorointi · nipistys zoomaa)). Nämä liikkeet muuttavat vain näkymää: ne eivät ole kumottavia vaiheita.

Lukittu hiirityökalu ei muuta näitä kosketusnäytön ja kosketuslevyn toimintoja. Hiiren rulla, jonka syöte tulee rivi- tai sivuvierityksenä, säilyttää hiiren Zoom-toiminnon. Suora kosketus hallitsee syötettä niin kauan kuin sormet ovat näytöllä, joten keinotekoisesti tuotettu vieritys ei voi lisätä toista panorointia tai zoomausta.

## Siirtäminen ja kiertäminen näkymäalueen palkissa

Kun Move- tai Rotate-kahvat ovat aktiivisina, pidä **Shift** painettuna kahvaa vetäessäsi, niin liike kohdistuu palkin **Snap**-askeleen mukaan. Siirron oletusaskel on aluksi 1 mm ja kierron 90 astetta. Muuta Snap-arvoa työn mukaan. Siirtoetäisyydet ovat asiakirjassa näytettävissä yksiköissä, ja kulmat ovat asteina.

Kun haluat kirjoittaa arvon, valitse näkymäalueen palkista X, Y tai Z, syötä etumerkillinen etäisyys tai kulma ja paina sitten **Enter** tai valitse **Set**. Jos molemmat kahvasarjat ovat näkyvissä, valitse ensin **Move value** tai **Rotate value**. Arvo on suhteellinen siirto tai kierto, ei absoluuttinen koordinaatti. Kelvollinen syöte käyttää samaa kumottavaa komentoa kuin kahvan vetäminen. Virheellinen tai ei-äärellinen syöte hylätään, eikä kappale liiku.

## Poiminnan muunninnäppäimet

Näkymäalueella tehdyt poiminnat lisätään avoimen työvaiheen geometriaan Face-, Edge- ja Vertex-tiloissa. Tavallinen napsautus korvaa poiminnat.

| Toiminto | Windows/Linux | macOS |
|---|---|---|
| Korvaa poiminnat tällä | Napsautus | Napsautus |
| Lisää pinta, kärkipiste tai reuna poimintoihin | Ctrl+napsautus tai Shift+napsautus | Cmd+napsautus tai Shift+napsautus |
| Lisää yksi reuna tai poista se, jos se on jo poimittu (Edge-tila) | Ctrl+napsautus tai Shift+napsautus | Cmd+napsautus tai Shift+napsautus |
| Poimi koko se pinnan reunasilmukka, johon reuna kuuluu (Edge-tila) | Kaksoisnapsauta reunaa | Kaksoisnapsauta reunaa |
| Poimi yksi hilaverkon segmentti koko ketjun sijaan (Edge-tila, rajakäyrät) | Alt+napsautus | Option+napsautus |
| Poista reuna poiminnoista | Ctrl+napsautus tai Shift+napsautus poimittuun reunaan | Cmd+napsautus tai Shift+napsautus poimittuun reunaan |

Nämä ovat SolidCraftin valintaeleet.

Rajakäyrässä Ctrl tai Shift (macOS:ssä Cmd tai Shift) vaihtaa poiminnan päälle tai pois, reunan kaksoisnapsautus sulkee poiminnat niiden pinnan reunasilmukan ympäri, ja Alt ottaa yhden segmentin. Näppäimet ovat samat kuin edellä. Pinnan kaksoisnapsautus ottaa tangentiaaliset pinnat. Jo poimitun pinnan tai kärkipisteen napsauttaminen Ctrl-, Cmd- tai Shift-näppäin painettuna poistaa sen poiminnoista, samoin kuin reunan kohdalla.

macOS:ssä poiminnan muunninnäppäin on Cmd (alustan komentonäppäin), joten Control jää vapaaksi toissijaisen napsautuksen merkitykseen.

## Pintojen tai reunojen valinta laatikolla

Avaa työvaihe ja valitse Face- tai Edge-valintatila. Pidä Ctrl tai Shift (macOS:ssä Cmd tai Shift) painettuna ja vedä vasemmalla painikkeella, kun haluat lisätä piirteitä työvaiheen geometriaan. SolidCraftin kanssa yhteisissä hiiren näppäinmäärityksissä (kaikki paitsi CamCraftin oma ja OpenSCAD) myös tavallinen vasemman painikkeen veto tyhjästä kohdasta piirtää laatikon, eikä vasen painike liikuta kameraa, kuten ei SolidCraftissakaan. CamCraftin omassa määrityksessä tavallinen vasemman painikkeen veto kiertää näkymää. Tämä ele ei ole käytettävissä, kun jokin muu geometrian poimintatoiminto on aktiivinen: kun aloitus- tai ulosajopisteen (Start/Exit) poiminta tai jokin muu poiminta on käynnissä, veto ei piirrä laatikkoa eikä koskaan korvaa työvaiheen työstögeometriaa.

Vedä oikealle, kun haluat valita kokonaan laatikon sisällä olevat piirteet. Vedä vasemmalle, kun haluat valita laatikon sisällä olevat tai sitä koskettavat piirteet. Piilotetut piirteet jätetään pois, ellei **Pick through** ole päällä. Valinta lisää yhden kumoamisaskeleen.

## Hiiren oikean painikkeen valikot

| Toiminto | Windows/Linux | macOS |
|---|---|---|
| Työvaihe selaimessa: sen valikko (komennot ja tyypinvaihtoluettelo) | Napsauta riviä hiiren oikealla painikkeella | Control-napsautus tai napsautus kahdella sormella |
| Malli selaimessa: ota käyttöön kappaleen kiinnitysvälineenä tai lopeta sen käyttö sellaisena | Napsauta riviä hiiren oikealla painikkeella | Sama |
| Asetuksen Operations-rivi: Paste | Napsauta riviä hiiren oikealla painikkeella | Sama |
| Valintanauhan työvaihepainike: kiinnitä tai irrota se | Napsauta painiketta hiiren oikealla painikkeella | Sama |
| Virheilmoitusrivi sivulla tai valintaikkunassa: Copy message | Napsauta riviä hiiren oikealla painikkeella | Sama |

## Ruudunlukijat ja kenttien järjestys

Jokaisella työvaihesivujen syöttökentällä on ruudunlukijoita varten saavutettava nimi: kentän rivin otsikko. Työvaihesivun kentät noudattavat Tab- ja Enter-näppäinten kenttäjärjestystä. Tämä koskee myös lankasahauksen kannasten lukumäärää ja kartiokulmaa, uppokipinätyöstön kiertoliikkeen vektoreita ja kierroksia, EDM-työstöehtoa, jäysteenpoiston työstökertojen määrää ja optimaalista kuormitusta.

Kapeassa Properties-paneelissa, esimerkiksi koossa 1280 x 720, STEP-mallin fasettibudjetin **Set**-painike ja asetuksen työkaluluettelon **Edit**-painike pysyvät ulottuvilla.

<a id="not-bound-yet"></a>

## Ei vielä määritettyjä

Näille ei ole sovelluksessa tällä hetkellä näppäimistö- tai hiirimääritystä:

- Panorointi Ctrl-näppäimellä ja nuolinäppäimillä.
- Pikanäppäin Paths- ja Deviate-toiminnoille tai Setup-ryhmän komennoille (Setup, Stock, Origin, Tools).
- Valitse kaikki (Cmd+A tai Ctrl+A) tekstikentän ulkopuolella.
- Hiiren oletusmäärityksessä: panorointi vetämällä Ctrl-, Shift- tai Alt-näppäin painettuna tai pelkällä keskipainikkeella. Muissa määrityksissä nämä ovat.
- Escape tai Enter koneen muokkaimessa ja työkalun muodon muokkaimessa. Kummassakin on kirjoittamasi luonnos, joten mikään näppäin ei ota sitä käyttöön eikä hylkää sitä: käytä painiketta **Apply**, painiketta **Revert to mounted** tai sulkemispainiketta.
- Keskipainikkeen napsautus ilman vetoa (se ei tee mitään).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
