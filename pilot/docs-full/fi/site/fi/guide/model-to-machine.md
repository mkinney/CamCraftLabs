+++
title = "Mallista koneeseen"
description = "Miten kappale etenee 3D-mallista liikkuvaan koneeseen: CAD, CAM, postprosessori, ohjaus ja kone, sekä mihin konetiedosto (.mch) ja postprosessori (.cps) sijoittuvat."
weight = 0
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Tämä sivu vastaa kysymyksiin, joita uudet käyttäjät esittävät ensimmäisinä. Mikä on postprosessori? Miten se eroaa konetiedostosta? Mikä postprosessori sopii ohjaukselleni? Minkä tiedoston tuon CAD-ohjelmastani? Mihin 3D-tulostus sijoittuu? Jokaisessa osiossa on linkki sivulle, jolla asia kerrotaan tarkemmin.

<a id="the-five-steps"></a>

## Viisi vaihetta

Kappale kulkee viiden vaiheen läpi. Jokainen vaihe antaa yhden asian seuraavalle.

| Vaihe | Mitä se tekee | Esimerkkejä | Antaa eteenpäin |
|---|---|---|---|
| 1. **CAD** | Piirtää muodon. Se ei tiedä mitään työkaluista eikä koneista. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Määrittää aihion, kappaleen kiinnityksen, työkalut ja työvaiheet. Luo työstöradan ja tarkistaa sen sitten ylileikkausten ja törmäysten varalta. | CamCraft | CL-data (projektin sisällä), tallennetaan `.cc`-tiedostoon |
| 3. **Post** | Muuntaa neutraalin työstöradan yhden ohjauksen G-koodimurteeksi: sanat, lukumuoto, ohjelman ylätunniste, työkalunvaihto, jäähdytys. | CamCraftin mukana toimitettavat `.cps`-postprosessorit | G-koodi (`.nc` ja muut tiedostopäätteet) |
| 4. **Ohjaus** | Lukee G-koodia rivi riviltä ja ohjaa moottoreita. Jokainen merkki puhuu omaa murrettaan ja hylkää sen, mitä se ei tunne. | PathPilot, Mach3 ja Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Käynnissä oleva ohjelma ja koneenkäyttäjän määrittämät siirrot |
| 5. **Machine** | Akselit, kara tai lanka, työkalunvaihtaja, kiertoakselin työpöytä. Koneen koko ja raja-arvot ratkaisevat, mikä on mahdollista. | Tormach, Sienci AltMill, Haas | Lastuja (tai kipinöitä) |

CamCraft kattaa vaiheet 2 ja 3. CAD-ohjelma kattaa vaiheen 1. Vaiheet 4 ja 5 kuuluvat työosastolle: ohjaus tulee koneen mukana.

Postprosessori on kääntäjä eikä mitään muuta. Jos työstörata on väärä, postprosessori kirjoittaa uskollisesti väärää koodia. Siksi CamCraft tarkistaa ohjelman ennen postprosessointia. Katso [Postprosessointi](@/guide/check-and-post/posting.md) ja [Postprosessorin ja koneen erikoisuudet](@/guide/fundamentals/post-and-machine.md).

## Keskusteleva ohjelmointi: oikotie koneella

**Keskusteleva ohjelmointi** ohittaa vaiheet 1–3. Koneenkäyttäjä täyttää ohjauksella lomakkeen yksinkertaista työtä varten (tasaa kappaleen pinta, koneista suorakaiteen muotoinen tasku, poraa reikäympyrä, lastua kierre), ja ohjaus kirjoittaa G-koodin itse. CAD-mallia, CAMia ja postprosessoria ei ole.

- **Sopii:** nopeisiin yksittäiskappaleisiin ja yksinkertaisiin muotoihin. Se on nopeaa koneella, eikä tietokonetta tarvita.
- **Käytä sen sijaan CADia ja CAMia:** todellisiin 3D-muotoihin, useisiin työvaiheisiin, toistuviin kappaleisiin ja kaikkeen, mitä haluat simuloida ja tarkistaa ylileikkausten varalta ennen lastuamista.

Esimerkkejä keskustelevista ohjauksista ovat PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS ja Sodickin lankakipinäohjauksen keskusteleva puoli. Monet työosastot käyttävät molempia: keskustelevaa ohjelmointia nopeisiin töihin ja CAMia muihin. CamCraft ei korvaa keskustelevaa ohjausta.

## CNC-koneiden tyypit

Viisi vaihetta ovat samat kaikentyyppisille koneille. Se, mikä muuttuu, on tapa, jolla kone poistaa materiaalia, ja siten se, mitä työvaiheita, konetiedostoa ja postprosessoria tarvitset. [Konetyypit](@/guide/check-and-post/machines.md) luettelee, mitä kukin tyyppi sallii.

| Tyyppi | Materiaalin poistotapa | Esimerkkikoneita | CamCraftissa |
|---|---|---|---|
| Jyrsinkone (3-akselinen) | pyörivä jyrsin, kappale kiinteänä | Tormach 770MX ja 1100MX, Haas VF-2, Makera Carvera, LinuxCNC-jyrsinkoneet | Kyllä |
| Jyrsinkone, jossa on 4. tai 5. akseli | jyrsin sekä kiertoakselin työpöytä tai kallistuva pää | Tormach, jossa on microARC 4 | Kyllä: 3+1, 4-akselinen ja 5-akselinen (katso [Moniakselikoneistus](@/guide/multi-axis/_index.md)) |
| Yläjyrsin | nopea kara suuren tasaisen työpöydän yläpuolella | Sienci AltMill, Tormach 24R | Kyllä |
| Sorvi | kiinteä työkalu, kappale pyörii | Tormach 8L, 15L, 15LX | Kyllä: sorvaus (katso [Sorvaus](@/guide/operations/operations-turning.md)) |
| Plasma | sähköinen valokaari ohutlevyn läpi | Tormach 1300PL | Kyllä (katso [Plasma](@/guide/operations/operations-plasma.md)) |
| Vesileikkaus | korkeapaineinen vesi- ja hioma-ainesuihku | Itse kirjoittamasi vesileikkauksen konetiedostot | Waterjet Profile -työvaihe ja `waterjet-iso.cps`-postprosessori. Mukana ei toimiteta yhtään vesileikkauksen konetiedostoa. Katso [Vesileikkaus](@/guide/operations/operations-waterjet.md). |
| Lankakipinätyöstö | kipinät ohuesta langasta, kappale vedessä | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Kyllä: Wire Contour. Lankakipinätyöstön postprosessorit on lueteltu kohdassa [Postprosessointi](@/guide/check-and-post/posting.md#post-processors). Katso [EDM](@/guide/operations/operations-edm.md). |
| Uppokipinätyöstö | kipinät muotoillusta elektrodista | Mikä tahansa uppokipinäkone, jossa on ISO-tyyliset koodit | Yleinen `sinker-edm.mch`-mallipohja ja `sinker-iso.cps`-postprosessori. Täytät itse sen EDM-koodit. |

## 3D-tulostus on eri tapa

Kun kappale halutaan **tulostaa** eikä työstää materiaalia poistamalla, ketju on **CAD, sitten STL (tai 3MF), sitten viipalointiohjelma, sitten tulostin**. Viipalointiohjelma leikkaa mallin kerroksiksi ja kirjoittaa tulostimen G-koodin. Tämä on **CamCraftin soveltamisalan ulkopuolella**. CamCraft tekee työstöratoja materiaalia poistavaan työstöön, ei kerroksia tulostamiseen.

- **Avoimen lähdekoodin viipalointiohjelmat:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Kaupalliset viipalointiohjelmat:** Simplify3D. Hartsitulostimille: Lychee Slicer ja Chitubox.

Useimmat tulostinvalmistajat ohjaavat sinut jonkin näistä pariin. Käytä sitä, jossa on profiili tulostimellesi.

<a id="design-files-native-and-neutral"></a>

## Suunnittelutiedostot: natiivit ja neutraalit

Jokainen CAD-ohjelma tallentaa oman **natiivin** tiedostonsa. Se sisältää koko piirrehistorian (luonnokset, pursotukset ja pyöristykset, joita voi yhä muokata). **Neutraali** tiedosto, kuten STEP, sisältää vain lopullisen muodon, joten mikä tahansa ohjelma voi lukea sen.

| Tiedosto | Lähde | Tyyppi | Avautuuko CamCraftissa? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Natiivi | Kyllä, suoraan |
| `.step`, `.stp` | Mikä tahansa CAD-ohjelma (vienti) | Neutraali, vain muoto | Kyllä, suoraan |
| `.f3d` | Fusion | Natiivi | Ei. CamCraft hylkää sen ja mainitsee sen ilmoituksessa nimeltä. Vie malli STEP-muodossa tai muunna natiivitiedosto Dutchmanilla. |
| `.sldprt`, `.sldasm` | SolidWorks | Natiivi | Ei. Vie malli STEP-muodossa tai muunna natiivitiedosto Dutchmanilla. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Natiivi | Ei. Vie malli STEP-muodossa tai muunna natiivitiedosto Dutchmanilla. |
| `.stl`, `.obj` | 3D-tulostus, skannaukset | Vain kolmioita | Kyllä, mutta todellisia käyriä tai pintoja ei ole. Katso [Ensimmäinen käyttökerta](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D-piirrokset | 2D-profiilit | Kyllä, profiilina aihion päällä. Katso [DXF-profiilin sijoittaminen](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logot, kyltit | 2D-vektorigrafiikka | Kyllä, profiilina aihion päällä, MCP:n ja skriptien `import_svg`-komentojen kautta. Työpöytäsovelluksen ikkunassa ei vielä ole SVG-valikkokohtaa. |

Toisesta CAD-ohjelmasta tuontiin on kaksi tapaa:

- **STEP-vienti.** Se säilyttää vain muodon, ja se toimii kaikkialla.
- **Muunnos Dutchmanilla.** Se säilyttää muokattavan historian SolidCraftissa.

**Dutchman** on erillinen muunnin natiiveista CAD-tiedostoista SolidCraft-suunnitelmiksi. Se lukee useiden CAD-ohjelmien natiivitiedostoja ja kirjoittaa SolidCraft-suunnitelman (`.sc`). Se säilyttää muokattavat piirteet siltä osin kuin niille löytyy vastineet, ja muilta osin se säilyttää lopullisen muodon. Sitten SolidCraft muokkaa suunnitelmaa ja CamCraft koneistaa sen. Dutchman on varhaisessa kehitysvaiheessa: tarkista sen tuloksesta, mitä siirtyi mukana. Se ei ole osa CamCraftia.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Mikä kattaa mitkäkin vaiheet

| Ohjelmistokokonaisuus | CAD | CAM | Postprosessorin ajo | Ohjaus | Kone | Huomautus |
|---|---|---|---|---|---|---|
| SolidCraft ja CamCraft | Kyllä | Kyllä | Kyllä | | | Kaksi sovellusta. CamCraft avaa `.sc`- ja STEP-tiedostot suoraan, ja sen mukana toimitetaan sen omat postprosessorit. |
| Fusion | Kyllä | Kyllä | Kyllä | | | Yksi sovellus suunnitteluun, CAMiin ja postprosessoreihin. |
| SolidWorks ja CAM-lisäosa | Kyllä | Kyllä | Kyllä | | | CAD SolidWorksista. CAM ja postprosessorit lisäosasta. |
| Tormach ja PathPilot | | | | Kyllä | Kyllä | Koneen valmistaja toimittaa ohjauksen. PathPilot perustuu LinuxCNC:hen. |
| Mach3 tai Mach4 | | | | Kyllä | | PC:llä toimiva ohjausohjelma moniin harrastajakoneisiin ja jälkivarustettuihin koneisiin. Se tarvitsee liikkeenohjauskortin. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Konetiedosto ja postprosessori: mihin kumpikin vastaa

Molemmat tiedostot kuvaavat koneen puolta, mutta eri lukijoille. **Konetiedosto** on CamCraftia varten. **Postprosessori** on ohjausta varten.

**Konetiedosto (`.mch`): "Mitä tämä kone pystyy fyysisesti tekemään?"**

- Akselien liikealueet ja raja-arvot (X, Y, Z, kiertoakselit A ja B, lankasahauksen U ja V).
- Kinematiikka: missä kiertoakseli sijaitsee ja mihin suuntaan se pyörii.
- Karan pyörimisnopeuden alue ja teho sekä syötön raja-arvot.
- Työkalunvaihtajan koko.
- Lankasahauksessa (wire EDM): koneen EDM-koodit ja lankatiedot.
- Mitä postprosessoria CamCraft tarjoaa koneelle, kun tiedosto ilmoittaa sellaisen.

CamCraft käyttää sitä suunnitteluun ja tarkistamiseen. Se hylkää radan, jota kone ei pysty saavuttamaan. **Show work envelope** piirtää koneen liikealueen ääriviivana näkymään. Esimerkki on `assets/machines/tormach-770mx-microarc4.mch`. Katso [Konetyypit](@/guide/check-and-post/machines.md).

**Postprosessori (`.cps`): "Miten tämä ohjaus haluaa sen kirjoitettuna?"**

- G-, M- ja T-koodit sekä se, mitkä niistä ohjaus hyväksyy.
- Lukujen muoto (desimaalipiste, numeroiden määrä, tuuma tai mm).
- Ohjelman alkutiedot, työkalunvaihto, lastuamisneste ja ohjelman lopetus.
- Kaaret (I/J tai R), kiinteät työkierrot ja nollapisteen siirrot.
- Murteen yksityiskohdat, kuten Heidenhain Klartext verrattuna DIN/ISO-muotoon.

Esimerkki on `assets/posts/tormach.cps`. Katso [Postprosessointi](@/guide/check-and-post/posting.md#post-processors).

Yksi postprosessori voi palvella monta konetta. Esimerkiksi useat konetiedostot käyttävät yhteistä Tormach PathPilot -postprosessoria. Yksittäinen kone tarvitsee postprosessorin, joka puhuu sen ohjauksen kieltä. Pelkkä konetiedosto ei tarkoita, että sitä vastaava postprosessori on olemassa.

## Työkalut: kolmas asia, jonka postprosessori tarvitsee

Kappaleen ja koneen lisäksi CAM tarvitsee **teräsi**: halkaisija, urien lukumäärä, kulman pyöristyssäde, pituus ja pidin. Ohjauksella on oma **työkalutaulukko**: paikkanumerot sekä pituudet ja halkaisijat, jotka se on mitannut. Työkalun **numero** yhdistää nämä kaksi. Postprosessori kirjoittaa `T5 M6`, ja ohjaus hakee työkalun 5.

| CamCraftissa | Tuonti ja vienti |
|---|---|
| Sisäänrakennettu yleisten työkalujen **luettelo**, josta voi valita | `.camtools`: CamCraftin oma kirjasto, pitimineen |
| Oma **kirjastosi**: tallenna työkalut ja käytä niitä uudelleen eri projekteissa | `.csv`: Tormach PathPilotin työkalutaulukko |
| **Pitimet**: valitse pidinkirjastosta tai piirrä pitimen profiili | `.TCM`: Hurco WinMax -työkalukirjasto |
| **Työkalujen numerot**, jotka asetat vastaamaan koneesi työkalupaikkoja | |

Kun tuot ohjauksen taulukon, sen työkalujen numerot tulevat mukana, joten postprosessoidut ohjelmat kutsuvat oikeita työkaluja. Katso vaiheet, tuontitilat ja rajoitukset kohdasta [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md).

## Mitä CamCraftiin tuodaan ja mitä sieltä viedään

| | Tuonti | Vienti |
|---|---|---|
| **Kappaleen malli** | STEP, `.sc`, STL, OBJ | Pysyy projektissa |
| **Profiilit** | DXF, SVG | Pysyy projektissa |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, työkalujen runkomallit | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch`-konetiedostot | Muokataan ja tallennetaan projektissa |
| **Fixtures** | Koneruuvipuristimen ja kappaleen kiinnitysvälineiden mallit. Katso [Kappaleen kiinnitys](@/guide/set-up/workholding.md). | |
| **Program** | | G-koodi valitun postprosessorin kautta sekä asetuskortit |
| **Projekti** | `.cc` (vanhemmat tiedostot: `.camproj`) | `.cc` (kaikki yllä oleva yhdessä tiedostossa; `.camproj`-tiedosto avautuu edelleen) |

## Koneen ja postprosessorin parit

Nämä konetiedostot ja postprosessorit toimitetaan CamCraftin mukana. Konetiedosto on lähtökohta: tarkista sen liikealue, työkalut ja varmuusetäisyys omaa konettasi vasten. Täydellinen luettelo on kohdassa [Postprosessointi](@/guide/check-and-post/posting.md#post-processors).

| Kone | Ohjaus | Konetiedosto | Postprosessorin ajo | Tila |
|---|---|---|---|---|
| Tormach 770MX ja microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Toimitetaan mukana |
| Tormach 1300PL -plasma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Toimitetaan mukana |
| Sienci AltMill 2x4, 4x4 ja 4x8 | grblHAL | `sienci-altmill-4x4.mch` ja kaksi muuta kokoa | `grblhal.cps` | Toimitetaan mukana |
| Haas-jyrsinkoneet | Haas | `haas-vf2.mch` ja muut | `haas.cps` | Toimitetaan mukana |
| Jyrsinkone, jossa on Heidenhain-ohjaus | Heidenhain TNC (DIN/ISO) | Ei omaa tiedostoa | `heidenhain.cps` | Toimitetaan mukana |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Toimitetaan mukana |
| LinuxCNC-jyrsinkone | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Toimitetaan mukana |
| Mach3-jyrsinkone | Mach3 | Mach3-ajan mallipohjat: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Toimitetaan mukana. Valitse postprosessori käsin ja tarkista asennettu ohjaus. |
| Mach4-jyrsinkone | Mach4 | Ei omaa tiedostoa | `mach4.cps` | Toimitetaan mukana |
| Sodick ALC400G -lankasahauskone | **Ei varmistettu.** Postprosessori on kirjoitettu Mark 21 / EX21 -ohjaukselle. | `sodick-alc400g.mch` | `sodick-wire.cps` | Toimitetaan mukana. Valitse postprosessori käsin. Ei ole varmistettu, että ALC400G:n ohjaus vastaa Mark 21 -postprosessoria. |
| Sodick LN2W -lankasahauskone (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Toimitetaan mukana. Vain millimetrit. Korvaa esimerkkinä annetut teknologia-arvot (työstöehdot, ohjainten korkeudet) oman ohjauksesi arvoilla ennen lastuamista. |
| Brother HS-70A -lankasahauskone | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Luonnos, jota ei ole varmennettu ohjauksella. Syötä liikealueet ja korvaa esimerkkinä annetut työstöehdot. Lue `docs/user-guide/brother-hs70a-first-test.md` ennen ensimmäistä lastuamista. |

## Minkä postprosessorin valitsen?

1. **Selvitä ohjauksesi.** Katso merkki ja malli ohjauksen aloitusnäytöstä tai tyyppikilvestä: esimerkiksi Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL tai Sodick LN2W. Koneen merkki ei riitä: sama yläjyrsinkonemalli voidaan toimittaa eri ohjauksilla.
2. **Käytä tarkkaa vastinetta.** Jos CamCraftissa on postprosessori kyseiselle ohjaukselle, käytä sitä. Käytä vastaavaa konetiedostoa, kun sellainen on.
3. **Muuten valitse lähin murre.** Useimmat Fanuc-tyyliset jyrsinkoneet lukevat Fanuc-postprosessorin koodia. LinuxCNC ja PathPilot ovat läheistä sukua. Siemensillä ja Heidenhainilla on omat postprosessorinsa.
4. **Ensin koeajo ilmassa.** Kun kokeilet postprosessoria ensimmäistä kertaa, aja ohjelma ilmassa lastuamatta (kara pysäytettynä, Z nostettuna). Kirjaa jokainen rivi, jonka ohjaus hylkää tai josta se varoittaa.
5. **Eikö vieläkään löydy sopivaa?** Kysy [CamCraft Discordissa](https://discord.gg/bBWjkAgX5) tai avaa issue. Ilmoita ohjauksen malli ja sen viestit. Kuvaile, mitä ohjaus vaatii. Älä lähetä muilla CAM-ohjelmistoilla tehtyjä ohjelmia.

<a id="at-the-machine"></a>

## Koneella

Ohjelma on kirjoitettu. Ohjauksella tehdään kolme asiaa ennen metallin lastuamista.

1. **Lataa ohjelma.** Käytä USB-muistitikkua, verkkojakoa tai DNC:tä. Joihinkin koneisiin käy SD-kortti. PathPilot, Mach4 ja LinuxCNC avaavat tiedoston suoraan. Teollisuusohjaukset voivat vaatia ohjelmanumeron tai määrätyn tiedostonimen.
2. **Aseta nollapisteen siirto ja työkalujen pituudet.**
   - **Nollapisteen siirto** (`G54` ja muut) kertoo, missä kappaleen nollapiste on. Etsi se reunanhakijalla tai kosketusjärjestelmällä.
   - **Työkalujen pituudet** haetaan koskettamalla tai mitataan työkalun asetuslaitteella, ja ne tallennetaan ohjauksen työkalutaulukkoon kunkin työkalun numeron kohdalle.
   - CamCraftin asetuskortti kertoo, mitä nollapistettä ja mitä työkaluja ohjelma edellyttää. Katso [Asetuskortit](@/guide/set-up/setups.md#setup-sheets).
3. **Koeaja ohjelma.** Aja ohjelma **ilmassa lastuamatta** kappaleen yläpuolella (kuiva-ajo). Aja sitten ensimmäiset liikkeet **lause kerrallaan** -tilassa **syötön säätö** pienennettynä, ja pidä käsi lähellä syötön pysäytystä. Tarkista ensimmäinen sisäänpisto ja jokainen työkalunvaihto, ennen kuin annat ohjelman käydä. Katso [Koeajo](@/guide/fundamentals/proving-out.md).

## Miten voit auttaa CamCraftia tukemaan konettasi

Useimmat uudet koneet ja postprosessorit saadaan omistajilta, jotka kertovat meille, mitä heidän ohjauksensa tekee. Oikealla koneella tehdyt tarkistukset ovat parasta näyttöä, jota voimme saada.

**Jaa meille:**

- **Koneesi ja ohjauksesi:** merkki, malli, ohjauksen malli ja ohjelmistoversio aloitusnäytöstä tai tyyppikilvestä.
- **Valmistajan käsikirjat:** koneen tai ohjauksen valmistajan ohjelmointi- tai käyttöohjeet sekä G-, M- ja T-koodiluettelot PDF-tiedostona tai linkkinä.
- **Mitä ohjauksesi hyväksyy**, omin sanoin. Esimerkiksi: "se antaa hälytyksen koodista G21", "se vaatii Z0:n ennen kierteitystä", "kaaret tarvitsevat R:n, eivät I/J:tä".
- **Tarkat hälytysviestit** ja rivi, joka aiheutti kunkin niistä.
- **Ilmassa tehtyjen koeajojen ja kuiva-ajojen tulokset** CamCraft-ohjelmista, jotka lähetämme sinulle.
- **Koneesi lukuarvot:** liikealueet, karan kierrosalue, työkalunvaihtajan koko, kiertoakselien sijoittelu, ohjainten korkeudet.

**Älä jaa:**

- Muilla CAM-ohjelmistoilla tehtyjä ohjelmia.
- Muiden CAM-tuotteiden postprosessoritiedostoja.
- Muiden CAM-ohjelmistojen kuvakaappauksia tai asiakirjoja.
- Mitään salassapitosopimuksen (NDA) alaista tai tiedostoja, joita et saa luovuttaa eteenpäin.

CamCraft rakennetaan puhdashuonemenetelmällä (clean-room). Se voi oppia koneen valmistajan asiakirjoista ja siitä, miten koneesi käyttäytyy. Se ei koskaan opi toisen CAM-tuotteen koodista tai tulosteesta.

Lähetä se [CamCraft Discordiin](https://discord.gg/bBWjkAgX5) tai avaa issue osoitteessa [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Sanoja, joita tulet kuulemaan

Nämä termit löytyvät myös [sanastosta](@/guide/reference/glossary.md).

| Termi | Merkitys |
|---|---|
| **STEP** (`.step`, `.stp`) | Neutraali 3D-mallimuoto, jota useimmat CAD- ja CAM-ohjelmat lukevat. |
| **Natiivitiedosto** (`.f3d`, `.sldprt`) | CAD-ohjelman oma tiedosto, jossa on sen muokattava piirrehistoria. |
| **Dutchman** | Muunnin natiiveista CAD-tiedostoista SolidCraft-suunnitelmiksi. |
| **`.sc`** | SolidCraft-suunnitelmatiedosto. CamCraft avaa sen suoraan. |
| **CL-data** | Cutter location (terän sijainti): neutraali luettelo työkalun asemista, jonka CAM muodostaa ennen mitään postprosessoria. |
| **G-koodi** | Tekstimuotoinen ohjelma, jota ohjaus ajaa, yksi liike tai komento riviä kohti. |
| **Murre** | Yhden ohjauksen oma muunnelma G-koodista. Kaksi ohjausta voi olla eri mieltä samasta koodista. |
| **Work offset** (`G54` ja muut) | Kappaleen nollapisteen paikka työpöydällä. Käyttäjä asettaa sen koneella. |
| **Työkalun pituuskorjaus ja sädekorjaus** (`H`, `D`) | Työkalun mitattu pituus ja säde, jotka on tallennettu ohjaukseen työkalun numeron alle. |
| **Makasiinipaikan tai työkalun numero** | `T`-numero, jota ohjelma kutsuu. Sen täytyy vastata koneen siihen paikkaan ladattua työkalua. |
| **Yksittäislause** | Ohjaus suorittaa yhden rivin ja odottaa sitten. Se on turvallinen tapa käydä uusi ohjelma läpi askel kerrallaan. |
| **Kuiva-ajo tai koeajo ilmassa** | Ohjelman ajaminen ilman lastuamista, jotta hälytykset ja väärät liikkeet löydetään turvallisesti. |

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
