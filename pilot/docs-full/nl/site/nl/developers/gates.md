+++
title = "Testgates"
description = "Drie gate-niveaus, lokaal uitgevoerd met cargo xtask gate."
weight = 3
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Tests worden lokaal uitgevoerd, op elk OS, met één commando uit de crate `xtask/` van de workspace: `cargo xtask gate <tier>`. Er zijn drie niveaus, zodat een wijziging nooit wordt opgehouden door uren aan tests die er niets mee te maken hebben. Een aparte lichte testreeks is bedoeld voor de review.

| Niveau | Wanneer | Wat het uitvoert | Streefwaarde |
|---|---|---|---|
| `quick` | bij elke wijziging | alleen de testbinary's en testfuncties die de diff raakt, in debug | 5 minuten of minder |
| `batch` | vóór een reeks commits | elke debug-testsuite (behalve de trage), de UI-suites en clippy | 20 minuten of minder |
| `release` | bij een release-cut | alles, inclusief de genegeerde zware testreeksen in release-modus | zo lang als nodig is |

`cargo xtask gate light` voert de lichte tegenhangers van de zware tests (kleinere testgegevens of beperkte sets) uit in release-modus, bij de review en bij het mergen.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Logboeken komen in `gate-logs/<tier>-<timestamp>/` terecht. De scripts `scripts/gate.ps1` (PowerShell) en `scripts/gate.sh` (bash) zijn dunne wrappers die doorsturen naar `cargo xtask gate`. Het commando `cargo xtask gate` zelf is hetzelfde op Windows, macOS en Linux.

## Test de wijziging, niet alles

Een fix wordt bewezen door de tests die hem vastleggen, een voor een uitgevoerd. Een volledige suite wordt alleen uitgevoerd wanneer de wijziging raakt aan wat die suite dekt; de header van elke suite noemt de modules die ze dekt (haar gate-map), en `quick` kiest suites op basis van die maps.

## Waar de tests staan

- `crates/app/tests/`: tests van de app en de commando's, met gedeelde testgegevens in `tests/common/`.
- `crates/ui/tests/`: UI-tests die de echte app starten; voer ze uit met als werkmap `crates/ui`.
- Elke andere crate heeft zijn eigen tests. De referentie-uitvoer (golden) van gereedschapsbanen en G-code staat onder `tests/golden/`.
- Tests die in debug meer dan ongeveer een minuut duren, worden gemarkeerd met `#[ignore]`, met vermelding van hun zware testreeks, en worden op release-niveau uitgevoerd.
- Pixelsnapshots van de UI worden alleen op release-niveau uitgevoerd. Een pull request wijzigt nooit een snapshot-PNG; structurele tests controleren wat elke snapshot bewaakt, als tekst die op elk OS geldt.

## GitHub Actions

Voor de Actions-minuten geldt een budget, en een pull request start uit zichzelf geen run. Elke push naar `main` voert het batch-niveau uit op een zelfgehoste runner (`post-merge.yml`). `release.yml` bouwt en publiceert een release (en deze site) vanaf een `vX.Y.0`-tag. Een gewone run die handmatig op een branch wordt gestart, bouwt ter controle en publiceert niets; een run die handmatig op een `vX.Y.0`-tag wordt gestart, publiceert wel, net als de tag-fase van `cut.yml`. Een `site_only`-run vanaf een `site/*`-branch zet de site online zonder release. De cut-workflow (`cut.yml`) en de testrunner voor pull requests (`pr-test.yml`) worden handmatig gestart en gebruiken zelfgehoste runners.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
