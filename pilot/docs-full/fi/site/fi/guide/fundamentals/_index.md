+++
title = "CAM-perusteet"
description = "Hyvän ohjelman taustalla olevat keskeiset koneistuksen haasteet ja mitä CamCraft tekee kunkin suhteen."
sort_by = "weight"
weight = 8
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Työstörata on vain niin hyvä kuin sen taustalla olevat koneistuspäätökset. Nämä sivut selittävät jokaisessa CAM-työssä vastaan tulevat haasteet yleisin koneistuksen käsittein ja kertovat sitten selvästi, mitä CamCraft tekee kunkin suhteen: mikä asetusarvo sen hoitaa, mitä ohjelman tarkistusportti tarkistaa ja mikä jää sinun tehtäväksesi koneella.

Periaatteet ovat yleistä koneistustietoa: vakiokaavat ja työosaston eteenpäin välittämät tavat. Ne eivät ole syöttöarvojen ja pyörimisnopeuksien taulukoita. CamCraft ei tunne konettasi, materiaalieräsi ominaisuuksia eikä kappaleen kiinnitysvälinettäsi, joten kun sivulla sanotaan "tarkista", tarkistus on sinun tehtäväsi. Jos CamCraftissa ei ole jotakin asiaa varten toimintoa, sivulla kerrotaan se.

1. [Syöttöarvot ja pyörimisnopeudet](@/guide/fundamentals/feeds-and-speeds.md)
2. [Työkalun valinta ja ulottuma](@/guide/fundamentals/tool-selection.md)
3. [Työstöratastrategia](@/guide/fundamentals/toolpath-strategy.md)
4. [Jäykkyys, värinä ja taipuma](@/guide/fundamentals/rigidity.md)
5. [Lastun poisto ja lastuamisneste](@/guide/fundamentals/chips-and-coolant.md)
6. [Pinta, sen laatu ja toleranssi](@/guide/fundamentals/surface-finish.md)
7. [Ohjelman koeajo](@/guide/fundamentals/proving-out.md)
8. [Postprosessorin ja koneen erikoisuudet](@/guide/fundamentals/post-and-machine.md)

## Aiheeseen liittyvät oppaan sivut

Näillä aiheilla on omat sivunsa. Perusteiden sivut tiivistävät ne ja linkittävät niihin toistamisen sijaan:

- [Työvaiheiden järjestys](@/guide/check-and-post/order-of-operations.md)
- [Kappaleen kiinnitys ja kappaleen kiinnitysvälineet](@/guide/set-up/workholding.md)
- [Konetyypit](@/guide/check-and-post/machines.md)
- [Moniakselikoneistuksen työvaiheet](@/guide/multi-axis/operations-multiaxis.md)
- [Yksiköt ja koordinaatit](@/guide/reference/units-and-coordinates.md)
- [Yleiset työnkulut](@/guide/getting-started/workflows.md)
- [Vianmääritys](@/guide/reference/troubleshooting.md)
- [Sanasto](@/guide/reference/glossary.md)
- [Työvaiheet](@/guide/operations/_index.md), [Asetukset](@/guide/set-up/setups.md), [Postprosessointi](@/guide/check-and-post/posting.md) ja [Kieltäytymisilmoituksen lukeminen](@/guide/reference/refusals.md)

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
