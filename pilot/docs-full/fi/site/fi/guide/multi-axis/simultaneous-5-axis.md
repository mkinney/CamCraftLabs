+++
title = "5-akselinen simultaaninen"
description = "Swarf, virtaus, ääriviiva ja rouhinta liikkuvalla työkaluakselilla: ennakkokulma, sivukallistus ja kallistusraja."
weight = 4
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Samanaikaisessa 5-akselisessa työstössä **työkaluakseli liikkuu kappaleeseen nähden**, ja lineaariakselit seuraavat mukana. Kone voi kääntää karapäätä, työkappaletta tai molempia. CamCraftissa on tätä varten kahdeksan työvaihetta: 5-akselinen ääriviiva, 5-akselinen yhdensuuntainen, 5-akselinen virtaus, Swarf, Advanced Swarf, Moniakselikoneistuksen rouhinta, Moniakselikoneistuksen ääriviiva ja Moniakselikoneistuksen jäysteenpoisto, kaikki ryhmässä **Multi-axis**. Kunkin työvaiheen asetukset, oletusarvot, ennakkokulma, sivukallistus, suurin kallistus, työkalun varren törmäysten väistö ja hylkäykset ovat viiteoppaassa [Moniakselikoneistuksen työvaiheet](@/guide/multi-axis/operations-multiaxis.md). Tämä sivu kattaa sen, mitä viiteopas ei käsittele: mitä koneen ja postprosessorin täytyy tarjota, tarkistukset ja reseptin.

## Mitä tarvitaan

- Kone, joka kallistaa kahteen suuntaan: `tilthead.mch` on ainoa mukana toimitettu tiedosto, jossa on kaksi kallistuvaa kiertoakselia. Esimerkkikehto `ac-trunnion-mach4.mch` kallistaa A-akselilla ja kääntää kappaletta C-akselilla, mutta sen postprosessori `mach4.cps` hylkää samanaikaisen liikkeen. Doosan- ja microARC 4 -tiedostoissa on yksi A-työpöytä, joka voi saavuttaa asennon vain A-akseliin nähden poikittaisessa tasossa; konetarkistus hylkää asennon, jota se ei voi saavuttaa.
- Postprosessori, joka tulostaa TCP:tä: `fanuc.cps` tai `doosan-dnm.cps`. Kaikista muista mukana toimitetuista postprosessoreista tämä samanaikainen 5-akselinen tila puuttuu. Tormach- ja Haas-postprosessorit tukevat jatkuvaa työstöä, jossa A kiertyy X-akselin ympäri, mikä on eri tila. Mach4-postprosessori tukee vain indeksoitua AC-työstöä. Haas-postprosessori tulostaa myös samanaikaisen osuuden A B -kehdolle ilman TCP:tä: se ratkaisee nivelten asemat itse ja kirjoittaa ne G93-käänteisaikasyötöllä (katso [Postprosessointi](@/guide/check-and-post/posting.md)).

## Checks

Katso [Tarkistukset](@/guide/multi-axis/checks.md). Lyhyesti: konetarkistus arvioi asemoidut liikkeet kiertoakselien liikealuetta vasten, kallistetun työkalun ulottumasäännöt arvioivat työkalun varren ja työkalunpitimen kappaletta ja kappaleen kiinnitysvälineitä vasten, eikä aihion simulointi arvioi asemoituja ohjelmia.

## Resepti: viivapintaisen seinän silitys Swarf-työvaiheella

1. Asenna `tilthead.mch` ja käytä postprosessoria `fanuc.cps` tai `doosan-dnm.cps`.
2. Tuo kappale, jossa on viivapintainen seinä (siipimäinen tai kartiomainen sivuseinä).
3. Lisää **Swarf** ja valitse työkaluksi pallojyrsin. Jätä ennakkokulma ja sivukallistus nollaan, aseta Max tilt arvoon 90 ja jätä **Stepover** tyhjäksi, jolloin Cusp height määrää sen.
4. Aja se. Jos malli on kaksoiskaareva, hylkäysviesti mainitsee sen; käytä silloin sen sijaan työvaihetta **5-Axis Parallel**.
5. Aja postprosessori ja lue sitten konetarkistus ja mahdolliset varoitukset ennen lastuamista.

## Ei toteutettu

- Yleinen singulariteettien välttäminen mielivaltaisille konekokoonpanoille. Tuettu A/B-nivelratkaisin säilyttää edellisen tilansa ja hylkää ratkaisuhaaran vaihdot lastuamisen aikana, mutta se ei mallinna jokaisen ohjauksen kiertoakselien dynamiikkaa.
- Täydellinen koneen runkojen törmäyssimulointi. Määritelty karan runko osallistuu kappaleen kiinnitysvälineiden tarkistuksiin; se ei todista, että varmuusetäisyys riittää jokaiselle karapäälle, työpöydälle, kaapelille tai muulle kone-elimelle.
- Asemoidun ohjelman arviointi aihion simuloinnissa.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
