+++
title = "Crate-kartta"
description = "Työtilan cratet ja niiden väliset riippuvuudet."
weight = 1
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

CamCraft on Cargo-työtila. Kukin crate kattaa yhden vastuualueen.

| Crate | Paketti | Tehtävä |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Hilaverkot, viipalointi, 2D-alueet, hilaverkkojen korjaus |
| `crates/cl` | `camcraft-cl` | Työkalun sijaintitietojen (CL, cutter location) liikevirta |
| `crates/tools` | `camcraft-tools` | Työkalukirjasto ja työkalujen lait |
| `crates/motion` | `camcraft-motion` | Työstöratojen generaattorit: 2D, 3D, poraus, moniakselikoneistus, sorvaus |
| `crates/sim` | `camcraft-sim` | Aihion simulointi ja varmentaja |
| `crates/simview` | `camcraft-simview` | Itsenäinen `camcraft-sim`-binääri: `cl` suorittaa CLFile-tiedoston lastuamisen laatikkomaisessa aihiossa; `check` arvioi postprosessoidun 3-akselisen G-kooditiedoston konetiedoston, postprosessorin ja aihion perusteella. Ominaisuus `window` lisää binäärin `camcraft-sim-window`, joka näyttää tämän tarkistuksen ohjelman vieressä |
| `crates/post` | `camcraft-post` | `.cps`-postprosessorien moottori ja itsenäinen `post`-binääri |
| `crates/kernel` | `camcraft-kernel` | B-rep-ytimen rajapinta: ohut `Kernel`-trait (primitiivit, Boolen operaatiot, offset eli yhdensuuntaissiirto, pyöristykset, mittaus) sekä testipenkki, joka vertailee ehdolla olevia ydinmoottoreita |
| `crates/gcode` | `camcraft-gcode` | 3-akselisen jyrsinnän G-koodin (RS-274/NGC, ISO 6983) jäsennin, joka muuntaa koodin CL-työstöradoiksi |
| `crates/nclint` | `camcraft-nclint` | Tarkistaa postprosessoidun G-koodin ohjausten murrekohtaisten sääntöjen mukaan (JSON-dataa, joka viittaa ohjausten käsikirjoihin); tyypitetyt lint-komennot ja `nclint`-komentorivibinääri |
| `crates/pathkernel` | `camcraft-pathkernel` | Yhden 2D-ratasuunnittelijan vaihetyypit (alue, ohjauskäyrät, kuormituksen ohjaus, järjestys, yhdysliikkeet, sisäänajo ja ulosajo) sekä niiden lait |
| `crates/gpu` | `camcraft-gpu` | Näytöttömän GPU-laskennan rajapinta: laitekäytäntö, kyvykkyyksien tunnistus, varatoteutus suorittimella |
| `crates/i18n` | `camcraft-i18n` | Käyttöliittymän kielet: käännösluettelo, sen jäsennin ja `tr!`-hakurajapinta |
| `crates/ui-kit` | `camcraft-ui-kit` | Sovelluskuoren suunnittelujärjestelmä: teemojen tunnisteet (tokens) ja tiedostot, kontrastitarkistukset, `ui-kit-gallery`-binääri |
| `crates/app` | `camcraft-app` | Dokumenttimalli Flecs ECS -maailmassa, komennot kumoamisineen ja uudelleen tekemisineen, työvaiheet, postprosessointi, `camcraft-cli`-binääri ja sen MCP-palvelin |
| `crates/ui` | `camcraft-ui` | egui-työpöytäkäyttöliittymä |
| `xtask` | `xtask` | Projektin työkalut: testiportit, paketointi ja julkaisuvaiheet |

`assets/` sisältää postprosessorit (`assets/posts/*.cps`), konemäärittelyt (`assets/machines/*.mch`), käyttöliittymän kuvakkeet, fontit ja teemat. `testdata/` sisältää testimallit.

## Kerrosrakenne

Kerrosrakenne on ehdoton: **ui → app → flecs**. Käyttöliittymän paneelit, käyttöliittymäelementit ja valintaikkunat eivät koskaan käsittele ECS-maailmaa suoraan; ne asettavat komentoja jonoon, ja vain sovelluskerroksen komennot ja järjestelmät tekevät suoria Flecs-kutsuja. ECS-komponentit esitellään yhdessä paikassa, `crates/app/src/schema.rs`, ja ne rekisteröidään jokaiseen binääriin käynnistyksen yhteydessä.

## Koodin rakenne

- Lähdekooditiedostot pysyvät alle noin 400 rivin mittaisina; kasvava tiedosto jaetaan sen aihealueen luontevaa rajaa pitkin. Postprosessorien skriptit ovat poikkeus: `.cps`-tiedosto on yksi skripti, jonka postprosessorimoottori suorittaa kokonaisena.
- Jokainen moduuli alkaa yksirivisellä alkuperäkommentilla: mitä se toteuttaa ja minkä julkisen lähteen pohjalta se on kirjoitettu.
- Ydinkoodissa ei tehdä alustakohtaisia oletuksia: sama lähdekoodi kääntyy Windowsissa, Linuxissa ja macOS:ssä.

## Ei koskaan kaatumista, ei koskaan leikkaamista valmiin pinnan sisään

Projektin ensimmäinen sääntö: tuloste on oikein, tai se hylätään diagnostiikkaviestin kera. Kutsuja `unwrap()`, `expect()` ja `panic!()` ei käytetä testien ulkopuolella; virheet käsitellään tai välitetään eteenpäin. Surkastunut syöte (nollapinta-alaiset kolmiot, rikkinäiset STEP-tiedostot, järjettömät toleranssit) tuottaa selkeän virheen, ei kaatumista eikä jumiutumista. Kaikki, minkä törmäystarkistus tai simulointi merkitsee vaaralliseksi, estää postprosessorin ajon.

## Puhdas huone

CamCraft toteuttaa käyttäjälle näkyvän toiminnan (työvaihetyypit, parametrit, työnkulun) uudelleen julkisen dokumentaation, G-koodistandardien (RS-274, ISO 6983) ja koneistuksen käsikirjojen pohjalta. Muiden ohjelmisto- tai laitevalmistajien koodia, tekstejä, kuvakkeita, työkalukirjastoja tai postprosessoreita ei lueta eikä kopioida, ja uudet työstöratojen algoritmit kirjoitetaan julkaistun teknisen kirjallisuuden pohjalta. Koko käytäntö on tiedostossa `AGENTS.md`.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
