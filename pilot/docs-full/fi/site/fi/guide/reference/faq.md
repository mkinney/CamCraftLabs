+++
title = "UKK"
description = "Nopeat vastaukset ja mistä saat apua."
weight = 7
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## CamCraft ei käynnisty Windowsissa, tai tietokoneeni jumiutuu. Mitä minun kannattaa kokeilla?

Aloita sivusta [Windowsin vianmääritys](@/guide/reference/windows-troubleshooting.md). Siinä selitetään grafiikan taustajärjestelmän vaihtoehdot, jumiutuvan tietokoneen tarkistukset ja se, mitä ongelmaraporttiin pitää sisällyttää. Jos CamCraft näyttää hylkäysviestin, etsi se sivulta [Vianmääritys](@/guide/reference/troubleshooting.md).

## Postprosessoitu ohjelmani näyttää väärältä verkossa toimivassa G-koodin katseluohjelmassa

Vertaa ensin ohjelmaa CamCraftin työkaluratanäkymään. Jos työkaluratanäkymä näyttää oikealta, tarkista katseluohjelman asetukset ennen kuin ilmoitat postprosessorin virheestä:

- **Sorvi- tai halkaisijatila**: kytke sorvi-/halkaisijatila pois jyrsintäohjelmia varten (esimerkiksi NC Viewerin **Diameter Mode (Lathe)** puolittaa X-arvot ja vääristää kaaret).
- **Yksiköt**: aseta katseluohjelman yksiköt (`mm` tai `inch`) vastaamaan postprosessorin tulostetta.
- **Kaaren keskipisteen tila**: aseta `G90.1` (absoluuttinen) tai `G91.1` (inkrementaalinen) vastaamaan sitä, mitä postprosessori tulostaa.

Jos ohjelma näyttää näiden asetusten tarkistamisen jälkeen edelleen väärältä, liitä virheilmoitukseen postprosessorin nimi, projektitiedosto ja postprosessoitu G-koodi.

<a id="support-camcraft"></a>

## Tue CamCraftia

Tue CamCraftia [GitHub Sponsors -palvelun](https://github.com/sponsors/NeoTech) kautta tai tee [lahjoitus Ko-fi-palvelussa](https://ko-fi.com/camcraft).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
