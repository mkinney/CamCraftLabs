+++
title = "Julkaisut"
description = "Versiot, issuet, pull requestit ja julkaisun teko."
weight = 4
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Versiot

Versiot noudattavat semanttista versiointia, joka johdetaan julkaisuun kuuluvan välin commiteista (Conventional Commits: `feat:`, `fix:`, `docs:` ja niin edelleen). Väli ulottuu edellisestä tagista haarautumispisteeseen, ja siihen lisätään julkaisuun kopioidut korjaukset:

| Julkaisuun kuuluvan välin commitit | Julkaisu |
|---|---|
| yhteensopivuuden rikkova muutos (`feat!:`, `fix!:` tai `BREAKING CHANGE:`-alatunniste) | major (minor, kun major-numero on 0) |
| mikä tahansa `feat` | minor |
| vain `fix`, `perf` tai `refactor` | ei omaa julkaisua; toimitetaan seuraavassa minor-julkaisussa |
| vain `docs`, `test`, `ci`, `build` tai `chore` | ei julkaisua |

Vain minor- ja major-julkaisuja tehdään, `vX.Y.0`-tageina.

## Issuesta main-haaraan

Työtä seurataan GitHub-issueina, jotka valitaan prioriteetin mukaan välillä `P1`–`P9`, pienempi ensin (`P1` vaarallinen tai väärä tuloste, kaatuminen tai tietojen menetys; `P2` rikkinäinen `main` tai regressio, jolle ei ole kiertotapaa; `P3` virheellinen toiminta, jolle on kiertotapa; `P4`–`P9` suunniteltu työ, parannukset, viimeistely ja myöhemmät ideat), ja painotetaan työmäärän mukaan (`effort:low`–`effort:max`).

1. **Varaa** issue kommentilla ennen koodin kirjoittamista.
2. **Haaraudu** uusimmasta `main`-haarasta (`issue/<N>-<short-name>`).
3. **Korjaa** se ja lisää testi, joka lukitsee muutoksen, ja kirjaa mahdolliset tehdyt päätökset tiedostoon `docs/decisions/<N>-<slug>.md`.
4. **Aja portti** komennolla `cargo xtask gate quick`.
5. **Avaa pull request -luonnos**, joka kertoo, mitä muutettiin, miten se testattiin ja mitä ei kokeiltu, sisältää `Changelog:`-rivin ja päättyy merkintään `Fixes #N` (tai `Refs #N`, jos työ on osittainen).
6. PR merkitään valmiiksi, kun sen portit on läpäisty, minkä jälkeen sen **katselmoi** katselmoija, joka ei kirjoittanut sitä. `main` on suojattu: jokainen muutos päätyy siihen pull requestin kautta, ja vain merge-commiteilla.

`fix`-, `perf`-, `refactor`- tai `feat`-PR yhdistetään, kun sen katselmointi on puhdas, myös yhteensopivuuden rikkova. Jotkin muutokset odottavat lisäksi ylläpitäjää, esimerkiksi muutos, joka höllentää jotakin agenttien sääntöä, ja samoin jotkin ulkopuolelta tulevat pull requestit.

## Julkaisun teko

Julkaisun teko etenee näin: haarautus, portti, tag, yhdistäminen takaisin. `main`-haaraan yhdistetään edelleen muutoksia sen aikana.

1. **Julkaisulista.** Ylläpitäjä päättää, mitkä avoimet issuet ja pull requestit julkaisuun sisältyvät. Jokainen listattu pull request, jota julkaisu odottaa, myös yhteensopivuuden rikkovat, yhdistetään ensin haaraan `main`.
2. **Haarautumispiste.** Haara `release/vX.Y.0` alkaa yhdestä `main`-haaran commitista. Siihen tulevat julkaisucommitit ja julkaisuun otettujen korjausten kopiot. Julkaisucommitit: `cargo xtask decisions --version X.Y.0` kokoaa päätöstiedostot tiedostoon `RECOMMENDED.md`; julkaisutiedote, `CHANGELOG.md`-tiedoston rivit, tekijäluettelo (contributor manifest) ja vedosten vertailutiedostot (golden) kirjoitetaan; sitten `cargo xtask release --version X.Y.0 --no-tag --skip-gate` tekee versionnoston commitin. Julkaisun tarvitsema korjaus yhdistetään ensin haaraan `main` ja kopioidaan komennolla `git cherry-pick -x`.
3. **Julkaisuportti.** `cut.yml`-työnkulku, vaihe `gate`, ajaa julkaisuhaarassa release-tason portin itse ylläpidetyllä runnerilla.
4. **Julkaisun vetopyyntö** `chore(release): X.Y.0` julkaisuhaarasta haaraan `main`. Se katselmoidaan ennen tagia ja pidetään odottamassa, kunnes tagi on olemassa.
5. **Tagi.** `cut.yml`, vaihe `tag`, merkitsee julkaisuhaaran portin läpäisseen kärjen tagilla `vX.Y.0` ja haarautumiskohdan tagilla `split/vX.Y.0` sekä käynnistää työnkulun `release.yml`. Tämä työnkulku koostaa julkaisupaketit, julkaisee GitHub-julkaisun liitetiedostoineen sekä koostaa ja julkaisee tämän sivuston samasta tagilla merkitystä tiedostopuusta.
6. **Yhdistäminen takaisin.** Tagin jälkeen julkaisun vetopyyntö yhdistetään haaraan `main` yhdistämiscommitilla.

Jokainen julkaisu korvaa sivuston, joten se dokumentoi aina uusimman julkaisun. Vanhemmat versiot säilyvät [julkaisusivulla](https://github.com/NeoTech/Camcraft/releases).

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
