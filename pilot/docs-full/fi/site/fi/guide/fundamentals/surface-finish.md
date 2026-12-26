+++
title = "Pinnanlaatu ja toleranssi"
description = "Sivuttaissiirto ja harjanteen korkeus, viimeistelyn työvara, toleranssiasetukset ja mittojen pitäminen asetuksesta toiseen."
weight = 6
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Periaatteet

**Harjanteen korkeus.** Kaarevan pinnan yli sivuttain siirtyvä pallopäinen tai pyöreäkärkinen työkalu jättää työstökertojen väliin harjanteen. Kun pallon säde on `R` ja sivuttaissiirto `s`, harjanteen korkeus on `h = R - sqrt(R^2 - (s/2)^2)`, noin `s^2 / (8R)`. Tavoitekorkeuden saavuttamiseksi sivuttaissiirto on noin `sqrt(8 R h)`. Sivuttaissiirron puolittaminen pienentää harjanteen neljännekseen, mutta lastuamisaika kaksinkertaistuu. Tasaisella pohjalla tasapäisellä varsijyrsimellä sivuttaissiirto ei jätä harjannetta, mutta työstökertojen on silti oltava limittäin.

**Viimeistelyn työvara.** Jätä viimeistelyn työstökertaa varten pieni, tasainen kerros ja lastua se kevyellä, vakiona pysyvällä kuormalla. Jos kerros on liian pieni, viimeistelytyökalu hankaa epätasaisen rouhinnan jäljessä; jos liian suuri, työkalu taipuu.

**Mallin toleranssi ja työstöradan toleranssi.** Mallilla on mittatoleranssit (mitä piirros sallii). Työstöradalla on oma toleranssinsa: suurin virhe, joka syntyy, kun käyriä approksimoidaan lyhyillä liikkeillä. Pidä työstöradan toleranssi selvästi koneenosan toleranssin sisällä, esimerkiksi murto-osana siitä. Tiukempi arvo tekee ohjelmista suurempia ja koneen liikkeestä hitaampaa.

**Toleranssin pitäminen asetuksesta toiseen.** Jokainen uudelleenkiinnitys lisää paikoitusvirhettä. Piirteet, joiden keskinäisen suhteen on oltava tarkka, kannattaa lastuta samassa asetuksessa tai paikoittaa yhteisestä peruselementistä, kuten väljennetystä reiästä tai koneistetusta pinnasta.

## Mitä CamCraft tekee

- **Cusp height** on jyrsinnän työvaiheiden asetus. 3D-viimeistelyn lajeissa se on viimeistelyn budjetti: linjojen ja tasojen välit määritetään sen perusteella, joten harjanne on suunnilleen Cusp height -arvon korkuinen (karkealla arvolla hieman korkeampi). Kun sivuttaissiirto on **Auto**, CamCraft laskee sen Cusp height -arvosta ja työkalusta harjannekaavan avulla; käyttäjän antama sivuttaissiirto ohittaa sen.
- **Chord tolerance** -toleranssiasetus on käytettävissä niissä 3D-viimeistelyn kuvioissa, jotka tarjoavat sovitetut suorat ja kaaret. Se rajoittaa jännevirhettä, kun nämä liikkeet seuraavat mallia. **Auto** käyttää neljäsosaa Cusp height -arvosta. Tämä säätää käyrien approksimointia erillään työstökertojen välisen harjanteen korkeudesta.
- **Harjannetarkistus** 3D-silityksessä ilmoittaa harjanteesta, joka ylittää toleranssin. Se näytetään ja nimetään työvaiheessa, mutta se on laatua koskeva huomautus eikä koskaan estä postprosessorin ajoa (se ei ole ylileikkaus eikä törmäys).
- **Stock to leave** on silitystyövara.
- **Setups** siirtää aihion ja työkappaleen nollapisteen asetusten välillä (**Carry stock and WCS over**), ja myöhempi asetus näkee materiaalin, jonka aiempi jätti. Katso [Asetukset](@/guide/set-up/setups.md).

CamCraft ei lue toleransseja mallista eikä tarkista ohjelmoitua mittaa piirrosta vasten. Ohjelma on rata kohti mallin geometriaa; se, täyttääkö kappale piirroksen vaatimukset, ratkaistaan mittaamalla se. Asetuksen tarkkuus uudelleenkiinnitysten välillä riippuu kappaleen kiinnityksestäsi ja työkalulla koskettamalla tehdystä nollauksesta, eikä CamCraft voi sitä varmistaa.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
