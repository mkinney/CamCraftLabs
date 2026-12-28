+++
title = "Jäykkyys, värinä ja taipuma"
description = "Miksi pitkät työkalut, ohuet seinät ja löysät työkappaleen kiinnitykset lastuavat huonosti ja mitä kannattaa muuttaa."
weight = 4
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Periaatteet

**Työkalun pituuden suhde halkaisijaan.** Työkalu taipuu kuin ulokepalkki: taipuma kasvaa ulkoneman kolmannessa potenssissa ja pienenee halkaisijan neljännessä potenssissa. Kun ulkonema ylittää noin neljä kertaa halkaisijan, työkalu vaatii kevyempää lastuamista, ja noin kuusinkertaisen halkaisijan jälkeen paljon kevyempää. Taipunut työkalu lastuaa kartiomaisen seinän, jolloin kappale jää alhaalta leveämmäksi kuin ylhäältä.

**Ohuet seinät ja pohjat.** Ohut seinä joustaa pois työkalun tieltä, ponnahtaa takaisin ja tulee sitten lastutuksi uudelleen, mistä seuraa värinää, huono mittatarkkuus ja karkea pinnanlaatu. Ohut pohja käyttäytyy samoin aksiaalisen kuormituksen alaisena.

**Jätä aihioon materiaalia jäykkyyden vuoksi ja viimeistele se viimeisenä.** Rouhi, kun kappale on vielä paksu ja jäykkä möhkäle. Jätä silitystyövara ja lastua ohuet piirteet mittaan viimeisellä kevyellä työstökerralla, mieluiten useana matalana työstökertana, jotta työkalun alapuolella oleva lastuamaton materiaali tukee seinää.

**Kappaleen liikkuminen.** Lastuaminen vapauttaa materiaalin jännityksiä, ja kiinnitys voi vääristää ohutta kappaletta. Yleisiä tapoja antaa sen asettua ovat molempien puolien rouhinta ennen kummankaan silitystä sekä kiinnityksen avaaminen ja kevyt uudelleenkiristys ennen viimeistelyn työstökertaa.

**Kun työstö värisee.** Värinä on itseherätteistä värähtelyä: säännöllinen sävelkorkeus ja aaltoileva pinta. Muuta yhtä asiaa kerrallaan: pienennä säteittäistä työkalun kosketusta, lyhennä ulkonemaa, tarkista kappaleen kiinnitys ja muuta sitten karan pyörimisnopeutta hieman ylös- tai alaspäin (resonanssin välttävä nopeus löytyy kokeilemalla). Syötön pienentäminen samalla pyörimisnopeudella yleensä pahentaa tilannetta, koska lastusta tulee liian ohut.

## Mitä CamCraft tekee

- Passes-välilehden **Stock to leave** on silitystyövara: rouhinta jää sen verran vajaaksi mallista, ja myöhempi työvaihe viimeistelee sen. Sijoita viimeistely järjestyksessä viimeiseksi; katso [Työvaiheiden järjestys](@/guide/check-and-post/order-of-operations.md).
- **Muodon kiinnityskannakset** (kannasten määrä, leveys ja korkeus) pitävät muotoon lastuttavan kappaleen kiinni aihiossa, kun sen ääriviivaa lastutaan.
- **Sivuttaissiirto, lastuamissyvyys ja työkalun kosketus** ovat työvaihekohtaisia, joten ohuen seinän kevyt viimeistelyn työstökerta on erillinen työvaihe omine asetusarvoineen.
- **Työkalunpitimet ja ulkonema** tallennetaan työkalun tietoihin, ja niiden törmäykset tarkistetaan ([Työkalun valinta](@/guide/fundamentals/tool-selection.md)).
- **Workholding** ja kappaleen kiinnitysvälineet kuuluvat asetukseen, ja kappaleen kiinnitysvälineisiin kohdistuvat törmäykset tarkistetaan; katso [Kappaleen kiinnitys](@/guide/set-up/workholding.md).

CamCraft ei mallinna työkalun taipumaa, kappaleen joustoa eikä värinää. Se ei voi varoittaa, että seinä on liian ohut tai työkalu liian pitkä lastuamiseen. Tämä arviointi ja ensimmäisen lastuamisen tarkistus ovat sinun vastuullasi.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
