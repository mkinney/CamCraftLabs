+++
title = "Yksiköt ja koordinaatit"
description = "Missä yksikössä kukin luku on ja mistä koordinaatistosta kukin koordinaatti mitataan."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Useimmat yksikkö- ja koordinaattivirheet johtuvat oletuksesta, että kahdella luvulla on sama yksikkö tai nollakohta, vaikka näin ei ole. Tällä sivulla luetellaan jokaisesta CamCraftin lukutyypistä, missä yksikössä ja mistä se mitataan.

## Dokumentin yksikkö ja ohjelman yksikkö

CamCraftin sisällä kaikki pituudet ovat aina millimetrejä. **Dokumentin yksikkö** (millimetrit tai tuumat, valitaan **Program units** -asetuksella Post-sivulla) on vain linssi: se muuttaa sen, miten pituudet ja syöttöarvot näytetään ja syötetään ja miten viesteissä ne ilmoitetaan. Tuumina syötetty arvo muunnetaan millimetreiksi syöttöhetkellä, eivätkä tallennettu geometria ja parametrit muutu, kun vaihdat linssin takaisin.

**Ohjelman yksikkö** on se, jossa postprosessori kirjoittaa, ja se on dokumentin yksikkö: jokaiselle postprosessorille välitetään tämä valinta, ei koskaan konetiedoston yksikköä.

- Useimmat postprosessorit kirjoittavat millimetri- tai tuumaohjelmia. Aseta dokumentin yksiköksi tuumat ja generoi ohjelma tuumina.
- Postprosessorit Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM ja Sodick LN2W kirjoittavat vain millimetrejä ja hylkäävät tuumayksikköisen dokumentin viestillä, jossa se nimetään.
- Sivun **Post** loppuyksikön valinta ("Program's unit", "Inch (G20)", "mm (G21)") määrää vain, minkä yksikkökoodin sitä tukeva postprosessori kirjoittaa ennen ohjelman loppua, jotta ohjaus ei jää toiseen yksikköön. Oletusarvo jättää ohjelman oman yksikön voimaan.

Tarkista ensimmäisen ohjelmasi yksikkökoodi ja muutama koordinaatti, ennen kuin ajat sen.

<a id="imported-models"></a>

## Tuodut mallit

- **STEP** ilmoittaa pituusyksikkönsä tiedostossa. CamCraft lukee sen ennen kuin mitään geometriaa rakennetaan: millimetrit, metrit ja muut SI-etuliitteiset yksiköt sekä muuntokertoimeen perustuvat yksiköt, kuten tuuma, skaalataan tuonnissa millimetreiksi. Tilarivin tuontiyhteenveto nimeää yksikön, esimerkiksi `length unit: in (stated by the file)`. Jos tiedoston yksikkökontekstit ovat keskenään ristiriidassa tai CamCraft ei pysty muuntamaan sen yksikköä, tiedosto hylätään viestillä, jossa se nimetään, eikä yksikköä arvata.
- **STEP-tiedostoa, joka ei ilmoita pituusyksikköä,** ei koskaan lueta arvatussa yksikössä. Työpöytäsovellus kysyy yksikön, jossa malli piirrettiin: **Millimeters (mm)** tai **Inches (in)**. Sitten se tuo tiedoston kyseisessä yksikössä, ja yhteenvedossa lukee `stated at import`. **Cancel** ei tuo mitään. Kysymys esitetään uudelleen, kun kyseinen tiedosto tuodaan seuraavan kerran. Komentosarja tai MCP-asiakas ilmoittaa yksikön parametrilla `units` (`"mm"` tai `"in"`); ilman sitä tuonti hylätään. Tällaisesta tiedostosta tuotava työkalunpidin tai kappaleen kiinnitysväline hylätään: vie tiedosto uudelleen yksikön kanssa.
- **STL** ja **OBJ** eivät sisällä yksikköä. Lukijat eivät skaalaa mitään, joten niiden luvut otetaan sellaisinaan eli millimetreinä. Tuumina viety malli on siksi tuotuna 25.4 kertaa liian pieni.
- **DXF- ja SVG-profiilit** ovat 2D-piirroksia, jotka sijaitsevat asetuksen aihion yläpinnalla (`import_dxf` ja `import_svg` MCP:n kautta, `cam.importDxf` ja `cam.importSvg` skripteissä). DXF ilmoittaa yksikkönsä muuttujassa `$INSUNITS`. SVG ilmoittaa kokonsa `<svg>`-elementin määritteissä `width` ja `height`: mm, cm, in, pt, pc tai px (96 px tuumaa kohti), ja `viewBox` määrittää piirrosyksiköt. Piirros, joka ei ilmoita kumpaakaan, hylätään, ja ilmoitus nimeää sen, kunnes annat yhden piirrosyksikön yksikön (mm tai in); sitä ei koskaan arvata. SVG:n Y-akseli osoittaa alaspäin, joten CamCraft kääntää sen: piirros näyttää samalta kuin Inkscapessa tai Illustratorissa. Ympyränkaaret pysyvät kaarina; Bézier-käyristä ja muista ellipseistä tulee lyhyitä suoria, jotka pysyvät 0.005 mm:n sisällä. Tuonti soveltaa ryhmämuunnokset ja käyttää ylimmän tason ryhmien otsikoita tai tunnuksia luonnoksen tasoina. Koon, kuten `10MM`, yksikköpääte luetaan kirjainkoosta välittämättä. Jos SVG:llä ei ole fyysistä kokoa, anna tuontiasetuksissa `units: "mm"` tai `units: "in"`. Jos SVG:llä on koko, jätä `units` pois. Tuonti ohittaa tekstit, kuvat, rajauspolut, maskit ja merkit (markers) ja laskee niiden määrän vastaukseen. Muunna tekstit poluiksi editorissa ennen vientiä. Täyttöä ja viivaa (fill, stroke) ei lueta: muoto, jolla on viiva, tuodaan sen keskiviivana, ei viivan ääriviivana. Jos haluat lastuta ääriviivan, muunna viiva poluksi editorissa. Tyylitiedosto saa sisältää vain maalaus- ja tekstisääntöjä. Tiedosto, jossa on muodon piilottava, siirtävä tai sen kokoa muuttava sääntö, animaatioelementti tai viittaus DOCTYPE-entiteettiin, hylätään, ja ilmoitus nimeää sen: tuonti ei koskaan lastua muotoa, jonka editori näyttää erikokoisena tai jota se ei näytä.
- **Tarkista koko jokaisen tuonnin jälkeen.** Stock-sivu ilmoittaa mallien koon ja ulottuvuudet. Vertaa yhtä mittaa, jonka tunnet, esimerkiksi 2 in levyä, jonka pitäisi näkyä arvona 50.8 mm (tai 2.0000 in, kun dokumentin yksikkö on tuuma). Jos tulos on 25.4-kertaisesti pielessä, tiedoston yksikkö ei ollut se, mitä oletettiin.
- **STEP-tahkobudjetti** on suurin kolmioiden määrä, jonka yksi STEP-tuonti saa tuottaa tesseloinnin aikana (kenttä mallisivulla; skripteissä komennon `cam.import` argumentti `facetBudget`). Se on laaturaja, ei yksikkö, mutta liian pieneksi asetettu budjetti tuottaa karkean mallin. Sallitun alueen ulkopuolinen arvo hylätään, ja ilmoitus nimeää sen. Budjetti tallennetaan mallin mukana vain, kun se poikkeaa oletusarvosta.

## Työkalut, työkalukirjastot, koneet ja pitimet

- **Työkalukirjaston** tiedostossa (`format: camcraft-tools`) on valinnainen ylimmän tason `units`. Lukijat hyväksyvät vain arvon `mm` (tai sen, että `units` puuttuu) ja hylkäävät kaiken muun ("lengths are mm", eli pituudet ovat millimetrejä). Kaikki tiedoston luvut ovat millimetrejä, olipa dokumentin yksikkö mikä tahansa.
- **Konetiedosto** (`.mch`) ilmoittaa oman pituusyksikkönsä kohdassa `kinematics.default.units.length`: `mm` tai `inch` / `inches`. Kun yksiköksi on ilmoitettu tuuma, lukija kertoo latauksen yhteydessä jokaisen etäisyyden ja etäisyyden minuutissa luvulla 25.4, joten liikealueet, turvallinen vetäytyminen ja vastaavat luvut ilmoitetaan tiedoston yksikössä ja käytetään millimetreinä. Koneen ominaisuusnäkymä näyttää luvut sellaisina kuin tiedosto ne ilmoittaa. `units.angle` on asteina. Muu pituusyksikkö kuin mm tai tuuma johtaa tiedoston hylkäämiseen.
- **Työkalunpitimet ja kappaleen kiinnitysvälineet** ovat hilaverkkoja, joten ne noudattavat mallien sääntöä: hilaverkon luvut ovat millimetrejä, ellei STEP-tiedosto ilmoita muuta. STEP-tiedosto, joka ei ilmoita yksikköä, hylätään tässä yhteydessä. Ohjelmistotyökalujen ja MCP:n komennoille annetut pituudet ovat millimetrejä, eivät dokumentin yksikössä.

## Koordinaatistot ja koordinaatit

1. **Mallin koordinaatisto.** Tuodun geometrian koordinaatit (millimetreinä, sen jälkeen kun STEP-yksikkö on otettu huomioon).
2. **Asetuksen koordinaatisto.** Jokaisessa asetuksessa kappale voi olla kiinnitettynä eri tavalla: asetuksen kappaleen kohdistus on jäykkä muunnos mallin koordinaatistosta asetukseen, ja se määrää, mikä pinta on työpöytää vasten tai mikä särmä kulkee X-akselin suuntaisesti. Asetuksen aihio, WCS ja kappaleen kiinnitysvälineet sijoitetaan tähän koordinaatistoon.
3. **WCS (työkappaleen koordinaatisto).** Jokaisella asetuksella on täsmälleen yksi: alkupiste ja akselit. Valinnat, joilla se määritetään (alkupisteen sekä X-, Y- ja Z-roolit näkymän piirteistä tai ankkuriruudukko), lisäävät kaikki jonoon saman komennon, jonka voi kumota. Korkeudet "from the work offset" (työkappaleen nollapisteestä) lukevat tätä samaa WCS:ää.
4. **Työkappaleen nollapisteen sana.** `G54`–`G59` on vain tunnus, jonka postprosessori kirjoittaa asetuksen WCS:lle. Sen vaihtaminen ei siirrä mitään; se ei valitse tallennettua alkupistettä. Asetus, jolle ei ole annettu tunnusta, kirjoittaa sanan `G54`. Yhden tiedoston ohjelma, jossa kaksi asetusta tulostaa saman sanan eri sijoituksilla, hylätään, koska ohjauksessa on yksi rekisteri sanaa kohti.
5. **Koneen koordinaatisto.** Ohjauksen omat koordinaatit. Ohjelma on WCS-koordinaateissa: postprosessori vähentää WCS:n alkupisteen maailmankoordinaateista, ja ohjaus lisää tallennetun `G54`-arvonsa takaisin ajon aikana. Koneen nollapiste on se, minkä olet asettanut ohjaukseen koskettamalla.

Postprosessori siirtää ohjelmaan koordinaatiston siirtymän sekä Z-akselin ympäri kierretyn työkappaleen nollapisteen niissä postprosessoreissa ja työvaiheissa, jotka tukevat sitä (laskettuna valmiiksi XY-koordinaatteihin tai ohjauksen omana kiertona). Kallistettu työkappaleen nollapiste hylätään, ja ilmoitus nimeää sen. Kierto Z-akselin ympäri hylätään myös silloin, kun sitä ei ole varmennettu, esimerkiksi mittauksessa koetinkärjellä, EDM-työstössä, sorvauksessa, kiertoakselityössä, moniakselikoneistuksessa ja kallistetussa 3+2-työssä; käytä niissä asetuksen kappaleen kohdistusta.

**Miksi Z-nolla on tärkeä.** Jokainen ohjelmaan kirjoitettu Z on suhteessa WCS:n alkupisteeseen. Jos alkupiste on aihion yläpinnalla, 5 mm:n syvyys kirjoitetaan postprosessorissa muodossa `Z-5`; jos se on työpöydän tasolla, sama lastuamisliike kirjoitetaan positiivisena Z-arvona. Aseta ohjauksen nollapiste koskettamalla siihen kohtaan, johon sijoitit WCS:n alkupisteen, tai ohjelma on siirtynyt näiden erotuksen verran.

## Aihio

Aihio on laatikko, lieriö tai mallista muodostettu solidi, joka on sijoitettu asetuksen koordinaatistoon samoin kuin WCS. WCS:n alkupiste on nollapiste, josta ohjelma kirjoitetaan, ja aihio on vain materiaali; kumpikaan ei määritä toista. Kun laatikko tai lieriö on suorassa asetukseen nähden, kappaleen kääntäminen säilyttää aihion työvaran kullakin sivulla, joten yläpuoli pysyy yläpuolena. Toinen asetus voi sen sijaan ottaa materiaalin, jonka edellinen asetus jättää.

## Kiertoakselit ja sorvit

- Kulmat ovat kaikkialla asteina: konetiedostoissa, kiertoakselien liikealueissa ja ohjelman sanoissa.
- Kiertoakselin `axis`-vektori antaa sen suunnan, ja vektorin etumerkki määrää kiertosuunnan: `[1, 0, 0]` tarkoittaa, että positiivinen A kiertää työkalua kappaleeseen nähden +X-akselin ympäri oikean käden säännön mukaisesti. Kone, joka kiertää toiseen suuntaan, ilmoittaa `[-1, 0, 0]`, ja Tormach-postprosessori vaihtaa sitä varten A-sanojensa etumerkin.
- Sorvien postprosessorit (Fanuc Lathe, Tormach lathe) käyttävät X-arvona **halkaisijaa**: X-sana on kaksi kertaa säde karan akselilta, G18 (ZX) -tasossa.

## Yleiset virheet

- Skeema tai skripti, joka ilmoittaa agentille väärän yksikön pitimen siirrolle, olisi sijoittanut pitimen 25.4-kertaisesti väärin: ohjelmistotyökalujen ja MCP:n luvut ovat millimetrejä, näyttipä dokumentti mitä tahansa.
- Tuumamittainen STL tai OBJ, joka on tuotu ilman koon tarkistusta (25.4 kertaa liian pieni).
- Z-nollan mittaaminen väärästä kohdasta tai asetuksen merkitseminen tunnuksella `G55`, vaikka ohjauksen `G55`-nollapistettä ei ole koskaan asetettu koskettamalla.
- Konetiedoston lukujen lukeminen millimetreinä, kun tiedostossa lukee `inch`.
- Sorvin X-sanan lukeminen säteenä.
- Hylkäysilmoituksen luvun lukeminen väärässä yksikössä: tarkista yksikkö, jonka ilmoitus mainitsee.

Katso myös [Asetukset](@/guide/set-up/setups.md) ja [Postprosessointi](@/guide/check-and-post/posting.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
