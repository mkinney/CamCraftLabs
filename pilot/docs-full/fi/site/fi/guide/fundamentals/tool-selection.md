+++
title = "Työkalun valinta ja ulottuma"
description = "Lyhimmän riittävästi ulottuvan työkalun valinta sekä se, miten CamCraft tarkistaa ulottuman ja pitimet."
weight = 2
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Periaatteet

**Lyhin riittävästi ulottuva työkalu.** Työkalun jäykkyys on kääntäen verrannollinen sen tukemattoman pituuden kuutioon. Käytä lyhintä työkalua ja pienintä ulkonemaa (pituus pitimen otsapinnasta kärkeen), joka ulottuu syvimpään piirteeseen niin, että pitimelle jää varmuusetäisyys. Katso [Jäykkyys](@/guide/fundamentals/rigidity.md).

**Halkaisija kappaleeseen nähden.** Työkalu ei voi lastuta sisäkulmaa, joka on terävämpi kuin sen oma säde, joten pienin sisäkulman pyöristyssäde rajoittaa suurinta työkalua, jolla kyseisen kulman voi tehdä silityksessä. Rouhinta voidaan tehdä suuremmalla työkalulla; pienempi työkalu siistii sitten jäljelle jääneen materiaalin (jäännöstyöstö, katso [Työstöratastrategia](@/guide/fundamentals/toolpath-strategy.md)). Kapeassa taskussa työkalun on myös mahduttava kapeimpaan kohtaan niin, että sillä on tilaa liikkua.

**Lastu-urat ja materiaali.** Harvemmat lastu-urat jättävät enemmän tilaa lastuille, mikä sopii pehmeälle, tahmealle materiaalille ja syville urille. Useammat lastu-urat sallivat suuremman syötön samalla hammassyötöllä ja antavat hienomman pinnanlaadun kovemmassa materiaalissa. Kovametalli toimii suuremmilla nopeuksilla ja on jäykempää kuin HSS, mutta lohkeilee helpommin iskukuormituksessa.

**Pitimen varmuusetäisyys.** Pidin on leveämpi kuin lastuava työkalu. Kun ulotutaan alas seinää pitkin tai taskuun, pidin tai työkalun varsi voi osua kappaleeseen tai kiinnittimeen ennen kuin kärki osuu.

## Mitä CamCraft tekee

Työkaluun tallennetaan sen halkaisija, kierukkauran pituus, varren halkaisija ja pituus, pitimen halkaisija ja pituus, lastu-urien määrä, särmän materiaali sekä se, lastuaako se keskelle asti. Pidin voi olla myös mallinnettu kappale, hilaverkko tai piirretty profiili, jolloin tarkistukset lukevat tämän muodon pelkän lieriön sijaan.

- **Porauksen ulottuma tarkistetaan radan luonnin yhteydessä.** Pora ei saa mennä materiaaliin syvemmälle kuin sen käytettävissä oleva lastu-ura, ja sen pitimen on pysyttävä irti aihiosta jokaisen liikkeen koko matkalla. Kumpikin tarkistus hylkää radan ja mainitsee hylkäysviestissä kohteen nimen, ennen kuin rata voi päätyä postprosessorille.
- **Jyrsinnän ulottumahuomautukset** osoittavat taskun, Adaptive-, Offset- tai 2D-ääriviivatyövaiheen, joka lastuaa syvemmälle kuin työkalun kierukkauran pituus. Huomautus ei yksinään estä postprosessorin ajoa; sen ratkaisevat työkalun varren ja pitimen törmäystarkistukset.
- **Törmäykset tarkistetaan simuloidusta ohjelmasta.** Simulointi merkitsee liikkeet, joissa työkalun varsi tai pidin kulkee materiaalin läpi, joissa liike vie työkalun kappaleen kiinnitysvälineen läpi ja joissa pikaliike kulkee aihion läpi. Merkityt liikkeet korostetaan näkymässä, eikä merkittyä ohjelmaa ajeta postprosessorin läpi. Liike luetaan sen jokaisen pisteen korkeudella, kaaret ja kierukkaliikkeet mukaan lukien: kierukkamainen vetäytyminen tai kierrejyrsin, joka nousee reiän pohjalta, nimetään siinä kohdassa, jossa sen varsi tai pidin ohittaa seinän seinän yläreunan alapuolella, mutta kaarta, joka laskeutuu seinän ohi vasta päästyään siitä vapaaksi, ei nimetä.
- **Koneen työkalurajat** (makasiinin hyväksymä työkalun pituus ja halkaisija) tarkistetaan asennettua konetta vasten, kun kone ilmoittaa ne.

CamCraftissa ei ole erillistä raporttia, joka kertoisi ”tämän kappaleen pienimmän sisäsäteen työkaluusi verrattuna”. Kulmaan liian suuri työkalu yksinkertaisesti jättää sinne materiaalia; **Deviate** näyttää jäljelle jääneen materiaalin, ja jäännöstyöstö pienemmällä työkalulla voi poistaa sen.

Katso pidintä ja ulkonemaa koskevat termit sivulta [Työvaiheet](@/guide/operations/_index.md) ja [sanastosta](@/guide/reference/glossary.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
