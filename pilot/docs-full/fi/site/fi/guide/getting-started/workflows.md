+++
title = "Yleiset työnkulut"
description = "Työohjeita aihion tasojyrsinnästä uudelleen postprosessointiin toiselle koneelle."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Lyhyitä toimintaohjeita, yksi tehtävää kohti. Ne eivät ole hakuteos: jokaisessa on linkki sivulle, joka selittää näytön perusteellisesti. Jokainen ohje päättyy samalla tavalla: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** ja sitten {{ <icon name="act-post" /> }} **Post**, joka kieltäytyy ja mainitsee kohteen nimeltä, jos jokin ei ole turvallista (katso [Kieltäytymisilmoituksen lukeminen](@/guide/reference/refusals.md)). Onnistunut postprosessorin ajo ei ole tae; lue ohjelma ja tee sille kuivaharjoitusajo ([Postprosessointi](@/guide/check-and-post/posting.md)).

Ohjeissa käytetään yhtä esimerkkikappaletta: repositorion tiedostoa `testdata/models/Milling-test.step`, joka on pieni STEP-malli. Mikä tahansa oma STEP-kappaleesi toimii samalla tavalla.

Kaikki ohjeet alkavat samalla tavalla: {{ <icon name="folder-open" /> }} **Model** kappaleen tuomiseen, {{ <icon name="tree-stock" /> }} **Stock** aihion kuvaamiseen, {{ <icon name="tree-wcs" /> }} **Origin** työkappaleen nollapisteen sijoittamiseen ja {{ <icon name="tools" /> }} **Tools** > **New tool…** terien luomiseen ([Ensimmäinen käyttökerta](@/guide/getting-started/first-run.md)).

## Aihion yläpinnan tasojyrsintä

1. Valitse **Stock**-sivulla Box ja käytä **Fit to Models** -toimintoa, jotta aihio peittää kappaleen. Fit to Models ottaa ensin käyttöön sivulle luonnostelemasi aihion akselin, muodon, sijainnin ja käännön, joten sinun ei tarvitse napsauttaa Apply-painiketta ennen sitä. Laatikon jokaisella pinnalla on oma työvaransa: anna yläpinnalle se ylimääräinen materiaali, jonka haluat tasojyrsiä pois.
2. Luo tasapäinen jyrsin tai tasojyrsin kohdassa **Tools** > **New tool…**. Sen on oltava haluamaasi työstöleveyttä suurempi.
3. Lisää **Face** **2D**-välilehdeltä. Se lastuaa aihion yläpinnasta alas kappaleen yläpintaan asti 0.5 mm:n portain. Voit muuttaa tätä asetuksella **Cut Z** sekä **Heights**-sivulla kohdan **Levels** asetuksella **Stepdown**. Aseta **Passes**-sivulla **Stepover (Y spacing)**.
4. Napsauta **Generate** ja sitten **Simulate**: työkalun täytyy työstää aihion koko yläpinta. **Deviate** näyttää mahdollisesti jäljelle jääneen materiaalin.

Lisätietoja: [Työvaiheet](@/guide/operations/_index.md).

## Aihion suorakulmaistaminen kahdella asetuksella

1. Tee ensimmäisen puolen asetus kuten edellä: **Face** ja sitten **Contour** ulkopuolen ympäri. Jätä aihioon se materiaali, jonka haluat säästää viimeistä työstökertaa varten.
2. Setup > **Setups** > **New setup** niin, että **Carry stock and WCS over** on valittuna. Uusi asetus saa lähtökohdakseen kopion ensimmäisen asetuksen aihiosta ja työkappaleen nollapisteestä.
3. Sijoita aihio ja työkappaleen nollapiste uudelleen niin, että ne kuvaavat käännettyä aihiota (asetuksen Settings-sivulla on kohdistus, myös käännöt kuten **Flip over X**).
4. Aseta uuden asetuksen Settings-sivulla aihion lähteeksi se, mitä ensimmäisestä asetuksesta jää jäljelle, jotta tarkistus näkee tasojyrsityn ja profiloidun aihion.
5. Lisää **Face** lopulliseen paksuuteen asti. **Generate**, **Simulate**.
6. **Post** kirjoittaa ohjelman jokaiselle asetukselle. CamCraft kieltäytyy siirretystä aihiosta, jota se ei voi varmentaa, esimerkiksi eri koneiden asetusten välillä.

Lisätietoja: [Asetukset](@/guide/set-up/setups.md).

## 2D-kappaleen tasku ja ääriviiva

1. Tuo STEP-malli ja määritä aihio kuten edellä.
2. Lisää **Pocket** **2D**-välilehdeltä. Poimi **Geometry**-sivulla näkymäalueelta taskun pohjapinta tai sen silmukka (napsautus poimii koko pinnan).
3. Aseta **Heights**-sivulla **Bottom Z** taskun pohjan tasolle ja aseta **Stepdown** kohdassa **Levels**. Aseta **Passes**-sivulla **Stepover** ja **Stock to leave** niin, että rouhinta jättää materiaalia viimeistelylastua varten.
4. Napsauta **Generate**. Lisää samalle geometrialle viimeistelylastua varten toinen **Pocket** tai **Contour**, jossa **Stock to leave** on nolla, ja lisää samalla tavalla **Contour** ulkopuolen ympäri. Jos viimeistelet seinän yhdellä työkalulla, voit myös toisen työvaiheen lisäämisen sijaan kytkeä ääriviivatyövaiheessa **2D Contour** päälle asetuksen **Finish in this operation** (**Passes** -> **Finish allowance**, **Finishing passes** ja **Spring passes**). Pidä rouhinta ja viimeistely erillisinä työvaiheina aina, kun tarvitset eri työkalun, erilaisen sisäänajotavan tai erillisen **Pocket**-viimeistelylastun.
5. **Simulate** ja **Deviate**; painikkeet **Frame gouge** ja **Frame rest** siirtävät näkymän pahimpiin kohtiin.

## Reikäkuvion poraaminen ja kierteittäminen

1. Lisää **Drill** **Drill**-välilehdeltä. Etsi mallin reiät napsauttamalla **Detect holes** tai poimi reiät itse: napsauta Geometry-välilehdellä **Pick holes**, lisää sitten reikä napsauttamalla näkymässä sen seinää tai pyöreää reunaa ja poista reikä napsauttamalla sitä, kun se on jo luettelossa. Jokainen poiminta on yksi kumoamisaskel. Napsautukset toimivat oletusarvoisessa Models-valintatilassa, eikä kaksoisnapsautuksen toinen napsautus poista ensimmäisellä napsautuksella lisättyä reikää. Kun olet valmis, napsauta **Stop picking holes**. Bore-työvaiheessa (väljennys) ja Thread-työvaiheessa (kierre) on sama painike; MCP:n kautta `add_picked_hole` ja `remove_picked_hole` tekevät saman.
2. Valitse työkierto (**Cycle**): spot (keskiöporaus), drill (poraus), peck (yleispistoporaus), deep (syväporaus) tai tap (kierteitys). Yleispistoporausta varten aseta **Peck depth**.
3. Lisää yksi työvaihe kutakin työkalua kohti: ensin NC-pora, sitten pora ja sitten kierretappi (tai **Thread**-työvaihe **2D**-välilehdellä kierrejyrsintää varten).
4. **Generate** kukin, **Simulate** ja **Post**. Jäykkä kierteitys vaatii koneen, jonka ilmoitetaan tukevan sitä; kone, jolta tuki puuttuu, hylätään, ja ilmoituksessa kone mainitaan nimeltä.

## Reunojen viisteet ja jäysteenpoisto

1. Lisää **Chamfer** **2D**-välilehdellä itse valitsemillesi reunoille tai **Deburr** **3D**-välilehdellä kaikkien reunojen taittamiseksi.
2. Käytä viistetyökalua tai pientä pallopääjyrsintä; määritä sen koko kohdassa **Tools**.
3. **Generate** ja sitten **Deviate**, jotta voit tarkistaa reunan taiton mallia vasten.

## Pinnan 3D-rouhinta ja -viimeistely

1. Lisää **Adaptive** **2D**-välilehdellä tai 3D-rouhintastrategia kohdassa **3D Pocket** ja aseta **Stock to leave** kohdassa **Passes** viimeistelyä varten.
2. Lisää **3D Finish** ja valitse strategia (yhdensuuntainen, tasaharjanne, vesiraja, kynä ja muita). Käytä pallopääjyrsintä.
3. Käytä jäännöskoneistuksessa rouhintatyövaiheen asetusta **Rest roughing**, jotta se työstää sitä, mitä aiempi työvaihe jätti.
4. **Generate** kukin, **Simulate**, **Deviate**: etsi ensin ylilastuamiset ja sitten jäännösmateriaali.

## Sorvaa yksinkertainen kappale sorvissa

1. Napsauta valintanauhan välilehtien vieressä olevaa konetilan painiketta ja valitse **Turning**. Valintanauhassa on nyt myös **Turn**-välilehti.
2. Määritä aihio sylinteriksi ja työkappaleen nollapiste istukkaan tai otsapintaan.
3. Lisää **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** ja **Part** tässä järjestyksessä, kullekin oma työkalunsa.
4. **Generate** kukin järjestyksessä, **Simulate** ja sitten **Post** Fanuc Lathe -postprosessorilla.

## Levykappaleen leikkaaminen

Yläjyrsimellä: seuraa täydellistä läpikäyntiä kohdassa [Ensimmäinen yläjyrsinkappaleesi](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, kulma `G54`, `Drill`, `2D Pocket` ja `2D Contour` kiinnityskannaksilla — **Tab count**, **Tab width** ja **Tab height** kohdassa **Passes** — sekä RichAuto DSP A11 -huomautukset työosaston yläjyrsintä varten).

Plasmaleikkauksen työpöydällä: napsauta konetilan painiketta ja valitse **Plasma cutting**, lisää **Plasma Profile** ja määritä **Compensation** ja **Direction** sen sivulla. Luo poltintyökalu ja määritä sille **Kerf width**; **Pierce height** on työvaiheen sivulla.

**Simulate** ja **Post** tavalliseen tapaan.

## Työn postprosessointi uudelleen toiselle koneelle

1. Avaa asetuksen **Machine**-sivu ja **Load machine (.mch)**, tai valitse toinen kone, ja valitse sitten sen postprosessori **Post**-sivulla.
2. Luo vanhentuneet työvaiheet uudelleen (**Regenerate all stale** tai **Generate** kunkin kohdalla).
3. **Post**. Lue, mitä hylätään: koneen raja-arvosta johtuva hylkäys nimeää akselin tai asetusarvon sekä raja-arvon. Korjaa asetus, älä raja-arvoa.

## Työkalukirjaston käyttö

**Tools** voi viedä kirjaston (**Export library…**), ja **Import library…** lukee sellaisen takaisin, joten työkaluja voi käyttää uudelleen eri töissä.

## Paneelijärjestelyn tallentaminen

Avaa **View > Panels > Panel setups...**, kun olet järjestänyt paneelit. Kirjoita nimi ja valitse **Save current setup**. Palauta tallennettu järjestely valitsemalla sen vierestä **Load** tai poista se valitsemalla **Delete**. **Reset layout** palauttaa oletusjärjestelyn.

Tallennettu järjestely säilyttää avoimet paneelit, jakokoot, välilehtien järjestyksen, aktiiviset välilehdet, kutistetut paneelit ja kelluvien ikkunoiden sijainnit.

Et tarvitse tallennettua asetusta, jotta paneelit pysyvät siellä, minne ne sijoitit. Kun CamCraft suljetaan, se säilyttää sen hetkisen järjestelyn, ja seuraava käynnistys avautuu siihen: Properties-ruutu, jonka siirsit vasemmalle Browser-ruudun alle, on yhä siellä. **Open with the panels as they were at the last close** on oletuksena käytössä. Poista se käytöstä, jos haluat aloittaa oletusasettelulla. Palautus (**Reset layout** tai tässä ikkunassa **Reset to default**) ennen sulkemista antaa oletusasettelun seuraavalla käynnistyksellä. Jos viimeisimmän sulkemisen järjestelyä ei voida lukea, käytetään viimeksi tallentamaasi tai lataamaasi asetusta, muuten oletusasettelua, ja tilarivi kertoo syyn.

Paneeliasetukset ovat sovelluksen asetuksia tiedostossa `panel-setups.json`, erillään projektista. Järjestelyn lataaminen muuttaa näkymän tilaa eikä tallennu kumoamishistoriaan.

## Ei vielä

Työkalukirjaston tuontia toisesta järjestelmästä ja yläjyrsimen konetilaa (kannakset toimivat nykyään jyrsinnän ääriviivatyövaiheessa Contour) ei kuvata tässä, koska ne eivät vielä ole haarassa `main`.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
