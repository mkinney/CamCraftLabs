+++
title = "Työstöratastrategia"
description = "Adaptiivinen ja tavanomainen rouhinta, myötäjyrsiminen ja vastajyrsintä, silitysstrategiat ja jäännöstyöstö."
weight = 3
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Periaatteet

**Tavanomainen rouhinta** tyhjentää taskun siirtorenkaina tai rasterina. Kulmissa ja renkaan sulkeutuessa työkalun kosketus materiaaliin kasvaa äkillisesti, joten kuormitus piikittää. Syöttö ja syvyys on asetettava pahimman kohdan mukaan.

**Adaptiivinen (vakiokosketuksen) rouhinta** muotoilee radan niin, että työkalun kosketus pysyy kaikkialla lähellä asetettua rajaa, ja käyttää kaaria jyrkkien käännösten sijaan. Koska kuormitus on tasainen, se sallii suuremman aksiaalisen lastuamissyvyyden ja suuremman syötön sekä jakaa kulutuksen koko kierukkauran pituudelle.

**Myötäjyrsiminen vai vastajyrsintä.** Myötäjyrsimisessä työkalu pyörii kosketuskohdassa syötön suuntaan: lastu on alussa paksu ja lopussa ohut. Se antaa yleensä paremman pinnanlaadun ja vähemmän hankausta ja vetää työkalua lastuamiskohtaan, joten se vaatii välyksettömän koneen. Vastajyrsinnässä lastu on alussa ohut ja lopussa paksu, ja työkalu työntyy poispäin. Kovan pintahilseen rouhinta suosii joskus vastajyrsintää. Myötäjyrsiminen on tavallinen oletus.

**Silitysstrategian valinta pinnan mukaan.** Jyrkille seinille sopivat työstökerrat, jotka seuraavat vakiokorkuisia Z-tasoja (waterline). Loiville ja tasaisille alueille sopivat työstökerrat, jotka seuraavat pintaa rasterina, koska waterline-työstössä työstökertojen väli kasvaa pinnan loivetessa. Pohjille sopii yksi tasainen työstökerta. Useimmat 3D-kappaleet tarvitsevat molempia: jaa kaltevuuden mukaan, jotta kumpikin strategia lastuaa ne pinnat, joihin se sopii hyvin.

**Jäännöstyöstö.** Suuren työkalun jäljiltä kulmiin ja kapeille alueille jää materiaalia. Myöhempi pienemmällä työkalulla tehtävä työvaihe voidaan rajata vain näille alueille sen sijaan, että kaikki lastuttaisiin uudelleen.

## Mitä CamCraft tekee

- **Adaptive** on työvaiheen tyyppi (2D). Sen **Method**-asetuksella valitaan **Spiral** tai **Trochoidal**, ja Passes-välilehdellä ovat **Optimal load** ja **Stock to leave**. Trochoidal-menetelmässä on lisäksi **Max engagement**, **Loop width** ja **Return** (**Auto**, **Microlift** tai **Retract**). **Forward step** kuuluu erilliseen Trochoidal Slot -työvaiheeseen. Myös 3D Pocket -työvaiheessa on tasokohtainen adaptiivinen strategia.
- **Climb milling** on valintaruutu jyrsintätyyppien Feeds-välilehdellä (syöttöarvot).
- **3D Finish** tarjoaa seuraavat: Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph ja Flow. **Steep and shallow** jakaa pinnan kaltevuuden mukaan, ja kummallakin puolella on oma asetuksensa.
- **Rest roughing** on 3D Pocket -työvaiheen valintaruutu: lopuksi ajettava porrastettu sarja lastuaa sen, mitä tasot jättävät jäljelle. Asetusten välillä aihio voidaan siirtää edellisestä asetuksesta, jotta myöhemmät tarkistukset näkevät, mitä aiempi jätti.
- Pencil-silitys kulkee niitä koveria kulmia pitkin, jotka suurempi vertailupallo jättää työstämättä.

Täydellinen luettelo tyypeistä ja niiden asetuksista on sivulla [Työvaiheet](@/guide/operations/_index.md); niiden järjestämistä käsitellään sivulla [Työvaiheiden järjestys](@/guide/check-and-post/order-of-operations.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
