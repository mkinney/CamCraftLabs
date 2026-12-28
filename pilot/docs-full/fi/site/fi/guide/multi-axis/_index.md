+++
title = "Moniakselikoneistus"
description = "Indeksoitu ja simultaaninen moniakselikoneistus: mitä CamCraft tekee kummassakin, miten se otetaan käyttöön ja mitä tarkistetaan."
sort_by = "weight"
weight = 5
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Moniakselikoneistus lisää kolmeen lineaariakseliin kiertoakseleita. Tämä osio käsittelee moniakselikoneistuksen neljä lajia: mitä CamCraft tekee kussakin, mitä sinä määrität ja mitä se tarkistaa ennen kuin postprosessori kirjoittaa ohjelman. Osio kuvaa `main`-haarassa olevaa ohjelmaa ja sanoo selvästi, missä jotakin ominaisuutta ei vielä ole.

| Tyyppi | Kiertoakselit | Nimi CamCraftissa | Sivu |
|---|---|---|---|
| 4-akselinen indeksoitu (3+1) | Yksi kiertoakseli kääntyy kiinteään kulmaan, sitten 3-akselinen lastuaminen | Kallistettu taso (3+2), jossa on vain A-kulma | [Indeksoitu työstö](@/guide/multi-axis/indexed.md) |
| 5-akselinen indeksoitu (3+2) | Kaksi kiertoakselia pitää kiinteän suunnan, sitten 3-akselinen lastuaminen | Kallistettu taso (3+2), jossa on A ja B | [Indeksoitu työstö](@/guide/multi-axis/indexed.md) |
| 4-akselinen jatkuva | Yksi kiertoakseli pyörii lastuamisen aikana | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Jatkuva 4-akselinen](@/guide/multi-axis/continuous-4-axis.md) |
| 5-akselinen simultaaninen | Kaikki akselit liikkuvat yhtä aikaa | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultaaninen 5-akselinen](@/guide/multi-axis/simultaneous-5-axis.md) |

Lue ensin [Koneet, kinematiikka ja TCP](@/guide/multi-axis/machines-and-tcp.md): kiinnittämäsi konetiedosto ratkaisee, mikä on sallittua, ja valitsemasi postprosessori ratkaisee, voidaanko kallistettuja liikkeitä postata lainkaan. [Tarkistusten](@/guide/multi-axis/checks.md) luettelo kertoo, mikä hylätään ja mistä vain varoitetaan.

## Koneet, joiden mukana toimitetaan kiertoakseli

Hakemiston `assets/machines/` konetiedostoista kuusi ilmoittaa kiertoakselin. Kaikki muut mukana toimitettavat koneet ovat 3-akselisia (tai sorveja).

| Konetiedosto | Kiertoakselit | Huomautukset |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + kiertoakselina toimiva työpöytä) | A X-akselin ympäri, liikealue -360000 asteesta 360000 asteeseen, ei `nose_to_axis`-arvoa | A-työpöytä. Parina on `doosan-dnm.cps`. Luettelo ei anna karan nenän ja akselin välistä mittaa, joten jokainen työvaihe hylätään, kunnes asetus ilmoittaa oman arvonsa (`SetSetupNoseToAxis`). Tavallinen 3-akselinen kone on `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A X-akselin ympäri, A:n liikealueen rajaa ei ole ilmoitettu, `nose_to_axis` 10.6 tuumaa | A-työpöytä. Parina on postprosessori `tormach.cps`, joka indeksoi A-akselia ja postaa myös työvaiheen sisällä pyörivän A-akselin (`G93`). Tiedosto ilmoittaa A:n nopeudeksi 360 astetta minuutissa. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A X-akselin ympäri (`table_rh`), A:n liikealueen rajaa ei ole ilmoitettu, `nose_to_axis` 457.6 mm | A-työpöytä. Parina on postprosessori `haas.cps`, joka indeksoi A-akselia ja postaa myös työvaiheen sisällä pyörivän A-akselin (`G93`). Tiedosto ilmoittaa A:n nopeudeksi 4500 astetta minuutissa. Tavallinen 3-akselinen kone on `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (kallistuvapäinen 5-akselinen) | A X-akselin ympäri ja B Y-akselin ympäri, kumpikin -120 – 120 astetta, ja ne kantavat jyrsinpäätä | Pää–pää-kallistus. Joukon 5-akselinen kone. |
| `ac-trunnion-mach4.mch` (5-akselinen AC-kehtokone (Mach4, esimerkki)) | A X-akselin ympäri, -120 – 30 astetta, ja se kantaa C:tä, joka pyörii Z-akselin ympäri, -720 – 720 astetta | Työpöytä–työpöytä-tyyppinen kehto postprosessorille `mach4.cps`, ilman työkalun kärjen ohjausta. Tämä on esimerkki: jokainen luku on keksitty, joten korvaa liikealueet, A:n kääntöpiste ja C:n siirto koneesi mitatuilla arvoilla. |
| `millturn.mch` (5-akselinen monitoimikone) | C Z-akselin ympäri, -360 – 360 astetta | Jyrsinsorvi (pyörivät työkalut); C-akseli ei kallista mitään. |

Kun lisäät kiertoakselin omaan konetiedostoosi, noudata ohjetta [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): ilmoita kiertoakselin osa ja sen `axis`-suunta, sen `travel` asteina sekä (kappaletta pyörittävälle työpöydälle) sen `nose_to_axis`.

## Aiheeseen liittyvät sivut

- Kokonainen indeksoitu työ Tormach 770MX -koneella ja microARC 4:llä, mallista postattuun ohjelmaan, on sivulla [Ensimmäinen 4-akselinen kappaleesi](@/guide/getting-started/first-4axis-part.md).
- Jatkuva työ samalla koneella, mallista postattuun ohjelmaan ja koeajoon ilmassa, on sivulla [Ensimmäinen jatkuva 4-akselinen ohjelmasi](@/guide/getting-started/first-continuous-4axis-part.md).
- Moniakselikoneistuksen työvaiheiden työvaihekohtainen viiteopas on sivulla [Moniakselikoneistuksen työvaiheet](@/guide/multi-axis/operations-multiaxis.md).
- Se, mitä kukin konetyyppi merkitsee asetusten ja työvaiheiden kannalta, kerrotaan sivulla [Konetyypit](@/guide/check-and-post/machines.md).
- Jos postprosessorin ajo hylätään, katso [Hylkäysilmoituksen lukeminen](@/guide/reference/refusals.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
