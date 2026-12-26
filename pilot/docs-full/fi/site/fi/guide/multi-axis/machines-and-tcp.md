+++
title = "Koneet, kinematiikka ja TCP"
description = "Työpöytä–työpöytä-, pää–pää- ja kallistuspääkoneet, mitkä akselien raja-arvot ovat voimassa ja mitä kukin postprosessori tekee kallistetuille liikkeille."
weight = 1
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Mitä konetiedosto kertoo CamCraftille

Konetiedoston `parts`-puu ilmoittaa jokaisen akselin siinä järjestyksessä, jossa se liikkuu. Kiertoakseliosalla on suunta `axis` (suora, jonka ympäri se kiertyy), arvo `travel` asteina sekä sen alapuolella olevat osat. Tästä seuraa kolme asiaa:

- **Kallistaako kone työkalua?** CamCraft ratkaisee tämän geometrisesti. Kone voi kallistaa, jos jollekin kiertoakselille on ilmoitettu suunta, joka ei ole Z-akselin suunta. C-työpöytä (akseli Z:n suuntainen) ei kallista mitään. Kiertoakselin, jolle ei ole ilmoitettu suuntaa, ei katsota kallistavan mitään: kyvykkyys on ilmoitettava, sitä ei koskaan oleteta.
- **Kääntääkö kiertoakseli työkappaletta vai työkalua?** Kiertoakseli, jonka alapuolella puussa on pää, kääntää työkalua; kiertoakseli, jonka alapuolella päätä ei ole, kääntää työkappaletta. [Indeksoinnin heilahduksen tarkistus](@/guide/multi-axis/checks.md) koskee vain työkappaletta kääntäviä kiertoakseleita.
- **Mitkä raja-arvot ovat voimassa?** Kunkin kiertoakselin liikealue arvioidaan liikekohtaisesti, ja lineaariakselit arvioidaan omien liikepituuksiensa mukaan.

## Työpöytä-, pää- ja kallistuspääkoneet

- **Työpöytä–työpöytä tai pelkkä työpöytä (kehto tai 4. akselin työpöytä).** Kiertoakseli kääntää työkappaletta. Mukana toimitettavissa tiedostoissa `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` ja `haas-vf2-hrt210.mch` on kussakin yksi X:n ympäri kiertyvä A-työpöytä. Esimerkkikehdossa `ac-trunnion-mach4.mch` on X:n ympäri kiertyvä A, joka kantaa C-lautasta; sen luvut ovat keksittyjä. Kappale on kiertoakselin päällä, joten työkappaleen nollapisteen on oltava kiertoakselin keskilinjalla (katso [Indeksoitu työstö](@/guide/multi-axis/indexed.md)).
- **Pää–pää tai kallistuspää.** Kiertoakselit kantavat karaa, joten kappale pysyy paikallaan. `tilthead.mch` on tällainen: A X:n ympäri, sitten B Y:n ympäri, sitten pää, ja kummankin rajat ovat -120..120 astetta.
- **Jyrsinsorvaus (pyörivät työkalut).** Koneessa `millturn.mch` on Z:n ympäri kiertyvä C-akseli. Se on karan kiertoakseli pyörivillä työkaluilla tehtävään työstöön ja kiertoakselityöstöön, ei kallistus.

Miksi tällä on merkitystä:

- **Ulottuma.** Koneen tarkistus arvioi ratkaistut kiertoakselien kulmat niiden liikealueita vasten ja lineaariliikkeet niiden liikepituuksia vasten.
- **Mitkä raja-arvot ovat voimassa.** Kone, jonka ainoa kiertoakseli kiertyy X:n ympäri, arvioidaan työkaluakselin kautta: ilmoitettu asento, kuten A0 B180, luetaan sitä vastaavana asentona A180. Tuetulle ketjulle, jossa A kiertyy X:n ympäri ja B Y:n ympäri, CamCraft ratkaisee nivelkulmat konetiedoston ilmoittamassa järjestyksessä. Postprosessori, liikealueen tarkistus ja toisto käyttävät tätä samaa ratkaisua.
- **Singulariteetit ja haaran vaihdot.** Tuettu A/B-ratkaisija säilyttää nivelten edellisen tilan ja hylkää lastuavan liikkeen, joka vaatisi haaran vaihtoa. Tämä ei ole malli jokaisen ohjauksen kiertoakselien dynamiikasta. Koeaja ohjelma ohjauksen simuloinnissa ja tarkista koneen todelliset raja-arvot.

## TCP, RTCP ja työstö ilman TCP:tä

TCP (myös RTCP tai TCPM) on ohjauksen tila, jossa ohjelmoitu piste on työkalun kärki, ja ohjaus liikuttaa lineaariakseleita niin, että kärki pysyy radalla kiertoakselien kääntyessä. Ilman sitä ohjelman on sisällettävä kompensoivat lineaariliikkeet. `tormach.cps` ja `haas.cps` laskevat ne X:n ympäri kiertyvälle A-työpöydälle. `mach4.cps` tukee indeksoitua AC-kehtotyöstöä; se hylkää kiertoakselien samanaikaisen liikkeen.

Postprosessori lukee arvon `machine.rtcp` konetiedostosta (tosi, kun jonkin kiertoakselin ilmoitettu suunta poikkeaa Z-suunnasta) ja toimii seuraavasti:

| Postprosessorin ajo | Kallistetut liikkeet |
|---|---|
| `fanuc.cps` | Kun `machine.rtcp` on tosi, aktivoi koodin `G43.4 H<tool>` kerran työkalua kohti ja kirjoittaa kiertoakselien sanat modaalisina. Hylkää (laskettava varoitus, postprosessorin ajo estetty) kallistuksen koneessa, jossa ei ole kallistavaa kiertoakselia, kirjaimen, jolle kone ei ilmoita kiertoakselia, kallistuksen työkiertoryhmän sisällä sekä ainoan kiertoakselin, joka on ilmoitettu -X-suuntaan. |
| `doosan-dnm.cps` | Sama `G43.4`-käsittely, kun `machine.rtcp` on tosi. Kun se on epätosi, ilman TCP:tä toimiva haara indeksoi vain A-työpöytää: se vaatii koneen tai postprosessorin asetusten määrittelemät kiertoakselin lukitus- ja vapautuskoodit ja hylkää B- ja C-sanat. |
| `tormach.cps` | Ei TCP:tä. X-akselin ympäri kääntyvä A-työpöytä indeksoidaan työvaiheiden välillä; työvaiheen aikana pyörivä A-akseli kirjoitetaan `G93`-tilassa yhdessä postprosessorin laskemien X Y Z -liikkeiden kanssa. Katso [Indeksoitu työstö](@/guide/multi-axis/indexed.md) ja [Jatkuva 4-akselinen työstö](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Ei TCP:tä. X-akselin ympäri kääntyvä A-työpöytä indeksoidaan työvaiheiden välillä; työvaiheen aikana pyörivä A-akseli kirjoitetaan `G93`-tilassa yhdessä postprosessorin laskemien X Y Z -liikkeiden kanssa; kaikki muu kallistus hylätään. Katso [Indeksoitu työstö](@/guide/multi-axis/indexed.md) ja [Jatkuva 4-akselinen työstö](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Ei TCP:tä. Indeksoi AC-keinupöydän (työpöytä-työpöytä-rakenne) mitattujen kääntökeskiötietojen avulla. Hylkää kiertoakselien samanaikaisen liikkeen. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Hylkäävät kaikki kallistetut liikkeet: näissä postprosessoreissa ei ole RTCP-tulostusta. |
| `carvera.cps` | Hylkää kaikki kallistetut liikkeet: postprosessori on 3-akselinen. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Sorvin postprosessorit; `fanuc-lathe.cps` käsittelee C-akselin pyörivien työkalujen osuudet ja hylkää A/B-sanat. |

Hylätty kallistus on laskettava varoitus, joka estää postprosessorin ajon, joten se ei voi päätyä tiedostoon huomaamatta.

### Kun ohjauksessa ei ole TCP:tä

Käytä postprosessoria, joka tukee koneen todellista kokoonpanoa. Ilman TCP:tä `tormach.cps` ja `haas.cps` tukevat jatkuvaa työstöä, jossa A-akseli pyörii X-akselin ympäri, kun taas `mach4.cps` tukee vain indeksoitua AC-työstöä. Älä sovella näitä toimintatapoja muunlaiseen kiertoakselien sijoitteluun.

Kun `doosan-dnm.cps` toimii ilman TCP:tä, ensimmäinen indeksointi kirjoitetaan näkyviin myös silloin, kun se on A0, myös työkalunvaihdon jälkeen. Postprosessori vaatii määritellyt kiertoakselin lukitus- ja vapautuskoodit. Tarkista valitun postprosessorin vaatimukset, ennen kuin käytät sen tulostetta.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
