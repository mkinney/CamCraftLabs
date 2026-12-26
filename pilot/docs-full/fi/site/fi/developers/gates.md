+++
title = "Testiportit"
description = "Kolme porttitasoa, jotka ajetaan paikallisesti komennolla cargo xtask gate."
weight = 3
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

Testit ajetaan paikallisesti, millä tahansa käyttöjärjestelmällä, yhdellä komennolla työtilan `xtask/`-cratesta: `cargo xtask gate <tier>`. Tasoja on kolme, joten muutos ei koskaan viivästy tuntien mittaisten asiaan liittymättömien testien takia. Erillinen kevyt testikaista palvelee katselmointia.

| Taso | Milloin | Mitä ajetaan | Tavoite |
|---|---|---|---|
| `quick` | jokaisen muutoksen yhteydessä | vain ne testibinäärit ja testifunktiot, joita diff koskee, debug-tilassa | 5 minuuttia tai alle |
| `batch` | ennen commit-erää | kaikki debug-testisarjat paitsi hitaat, käyttöliittymän testisarjat ja clippy | 20 minuuttia tai alle |
| `release` | julkaisua tehtäessä | kaikki, myös ohitetut raskaat testikaistat release-tilassa | niin kauan kuin kestää |

`cargo xtask gate light` ajaa raskaiden testien kevyet vastineet (pienemmät testiaineistot tai suppeammat joukot) release-tilassa katselmoinnin ja yhdistämisen aikaan.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Lokit kirjoitetaan hakemistoon `gate-logs/<tier>-<timestamp>/`. Skriptit `scripts/gate.ps1` (PowerShell) ja `scripts/gate.sh` (bash) ovat ohuita kääreitä, jotka välittävät kutsun komennolle `cargo xtask gate`. Itse `cargo xtask gate`-komento on sama Windowsissa, macOS:ssä ja Linuxissa.

## Testaa muutos, älä kaikkea

Korjaus osoitetaan toimivaksi testeillä, jotka lukitsevat sen, yksi kerrallaan ajettuina. Kokonainen testisarja ajetaan vain, kun muutos koskee sitä, minkä kyseinen sarja kattaa; kunkin sarjan otsake nimeää sen kattamat moduulit (sen porttikartta), ja `quick` valitsee testisarjat näiden karttojen perusteella.

## Missä testit sijaitsevat

- `crates/app/tests/`: sovelluksen ja komentojen testit, joiden yhteiset testiaineistot ovat hakemistossa `tests/common/`.
- `crates/ui/tests/`: käyttöliittymätestit, jotka käynnistävät oikean sovelluksen; aja ne niin, että työhakemisto on `crates/ui`.
- Jokaisella muulla cratella on omat testinsä. Työstöratojen ja G-koodin vertailutulosteet (golden) ovat hakemistossa `tests/golden/`.
- Testit, jotka kestävät debug-tilassa yli noin minuutin, merkitään määritteellä `#[ignore]`, jossa niiden raskas testikaista nimetään, ja ne ajetaan release-tasolla.
- Käyttöliittymän pikselivedokset (snapshot) ajetaan vain release-tasolla. Pull request ei koskaan muuta vedoksen PNG-tiedostoa; rakenteelliset testit varmistavat sen, mitä kukin vedos vartioi, tekstinä, joka pätee kaikissa käyttöjärjestelmissä.

## GitHub Actions

Actions-minuuteilla on budjetti, eikä pull request käynnistä yhtään ajoa itsestään. Jokainen push haaraan `main` ajaa batch-tason itse ylläpidetyllä runnerilla (`post-merge.yml`). `release.yml` kääntää ja julkaisee julkaisun (ja tämän sivuston) `vX.Y.0`-tagista. Haarassa käsin käynnistetty tavallinen ajo kääntää tarkistuksen vuoksi eikä julkaise mitään; `vX.Y.0`-tagissa käsin käynnistetty ajo julkaisee, kuten `cut.yml`-työnkulun tag-vaihe tekee. `site_only`-ajo `site/*`-haarasta vie sivuston tuotantoon ilman julkaisua. Julkaisun tekevä työnkulku (`cut.yml`) ja pull requestien testiajaja (`pr-test.yml`) käynnistetään käsin, ja ne käyttävät itse ylläpidettyjä runnereita.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
