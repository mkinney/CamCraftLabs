+++
title = "Postprosessori ja koneen erikoisuudet"
description = "Aloituslause, yksiköt, työkalun keskipisteen mukainen tuloste ja ensimmäisen ohjelman tarkistaminen uudella koneella."
weight = 8
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Periaatteet

**Postprosessori on murre.** Sama työkalurata kirjoitetaan eri ohjauksille eri tavoin: miten työkalunvaihto kutsutaan, miten kiinteä työkierto kirjoitetaan ja mitä sanoja ohjaus hyväksyy yhdellä rivillä.

**Turvallinen aloituslause.** Ohjelman ei pidä olla riippuvainen siitä, mitä edellinen ohjelma jätti jälkeensä. Ensimmäinen lause ilmoittaa tilat nimenomaisesti: absoluuttinen paikoitus (G90), sädekorjaus pois (G40), työkalun pituuskorjaus peruutettu (G49), kiinteät työkierrot peruutettu (G80), nollapisteen siirto (G54 ja sen sukulaiset) ja taso. Sen jälkeen työkalunvaihto ja työkalun pituuskorjaus.

**Tuuma vai millimetri.** Edellisen ohjelman jäljiltä tuumatilaan jäänyt ohjaus lukee millimetriluvut tuumina, mikä on 25-kertainen virhe. Yksikkö ilmoitetaan koodilla G20 (tuuma) tai G21 (millimetri) omassa lauseessaan ennen mitään liikettä, RS-274:n mukaisesti.

**Työkalun keskipiste (TCP) vai ei.** Koneessa, jossa on kallistuvat akselit, ohjaus voi joko pitää työkalun kärjen ohjelmoidussa pisteessä akselien kallistuessa (TCP, jota kutsutaan myös nimillä RTCP tai TCPM, koodilla kuten G43.4), tai ohjelma voidaan kirjoittaa akseliasemien avulla. Kolmiakselisessa koneessa ei ole kumpaakaan.

**Uuden koneen ensimmäinen ohjelma.** Tee ensin koeajo ilmassa. Tarkista yksiköt, vertaa nollapisteen siirron ja työkalun pituuden lukuarvoja koneeseen tallennettuihin arvoihin, tarkista karan pyörimissuunta ja se, miten kone käsittelee työkalunvaihdon. Siirry sitten [koeajoon](@/guide/fundamentals/proving-out.md).

## Mitä CamCraft tekee

- **Sisäänrakennetut postprosessorit** ovat komentosarjoja. Esimerkkejä ovat Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera ja Fanuc Lathe. Voit myös ladata omasi. Asetus valitsee postprosessorinsa ja koneensa; katso [Asetukset](@/guide/set-up/setups.md) ja [Konetyypit](@/guide/check-and-post/machines.md).
- **Aloituslauseet.** Jokaisen työvaiheen kohdalla Fanuc-perheen postprosessori kirjoittaa absoluuttisen tilan, nollapisteen siirron, sädekorjauksen pois, työkalun pituuskorjauksen peruutuksen ja kiinteiden työkiertojen peruutuksen, sitten työkalunvaihdon ja työkalun pituuskorjauksen. Sekä Fanuc- että Haas-postprosessori ilmoittavat XY-tason.
- **Yksiköt.** Dokumentin **Program units** -asetus valitsee näytön ja postprosessoidun ohjelman yksiköksi millimetrit tai tuumat. Konetiedosto ei valitse sitä. Fanuc- ja Haas-postprosessorit kirjoittavat G21 (millimetrit) tai G20 (tuumat) omaan lauseeseensa ennen mitään liikettä. Carvera-postprosessori hylkää tuumadokumentin, koska sen laiteohjelmisto hyväksyy vain millimetrit. Tarkista, että ensimmäisen lauseen yksiköt vastaavat ohjauksesi odottamia yksiköitä.
- **Kallistettu tuloste.** Fanuc-postprosessori kytkee työkalun keskipisteen tilansa (G43.4) päälle, kun rata kallistaa työkalua. Välivirta on määritelty niin, että postprosessori, joka pitää koneen prismaattisena, hylkää kallistetun tietueen eikä tulkitse sitä uudelleen ([virran määrittely](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Katso [Konetyypit](@/guide/check-and-post/machines.md) ja [Moniakselikoneistuksen työvaiheet](@/guide/multi-axis/operations-multiaxis.md).
- **Konetiedostot** ilmoittavat tosiseikkoja (akselien liikealue, karan kierroslukualue, työkalunvaihtaja, jäykkä kierteitys, lastuamisnesteen koodit), ja ohjelma tarkistetaan ilmoitettuja tosiseikkoja vasten. Konetiedosto ei takaa, että todellinen kone on turvallinen: tarkista sen luvut käyttöohjeesta. Uuden koneen dokumentointi käsitellään [koneen käyttöönotto-oppaassa](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Postprosessorin tuloste on aina ensimmäinen luonnos. Lue ensimmäinen ohjelma rivi riviltä ohjauksesi käyttöohjeen avulla ennen kuin ajat sen. Katso [Postprosessointi](@/guide/check-and-post/posting.md).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
