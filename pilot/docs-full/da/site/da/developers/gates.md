+++
title = "Testgates"
description = "Tre niveauer af testgates, der køres lokalt med cargo xtask gate."
weight = 3
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Tests køres lokalt, på ethvert operativsystem, med én kommando fra workspacets `xtask/`-crate: `cargo xtask gate <tier>`. Der er tre niveauer, så en ændring aldrig forsinkes af mange timers uvedkommende tests. Et separat let testspor bruges til review.

| Niveau | Hvornår | Hvad der køres | Mål |
|---|---|---|---|
| `quick` | hver ændring | kun de testprogrammer og testfunktioner, som diffen berører, i debug | 5 minutter eller mindre |
| `batch` | før en serie af commits | alle debug-testsuiter (undtagen de langsomme) samt testsuiterne for brugerfladen og clippy | 20 minutter eller mindre |
| `release` | ved klargøring af en udgivelse | alt, inklusive de ignorerede tunge testspor i release-tilstand | så længe det tager |

`cargo xtask gate light` kører de lette udgaver af de tunge tests (mindre testdata eller reducerede sæt) i release-tilstand på tidspunktet for review og merge.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Logfiler skrives til `gate-logs/<tier>-<timestamp>/`. Scriptene `scripts/gate.ps1` (PowerShell) og `scripts/gate.sh` (bash) er tynde wrappere, der sender videre til `cargo xtask gate`. Selve kommandoen `cargo xtask gate` er den samme på Windows, macOS og Linux.

## Test ændringen, ikke det hele

En rettelse bevises med de tests, der fastholder den, kørt én ad gangen. En hel testsuite køres kun, når ændringen berører det, som testsuiten dækker; hovedet i hver testsuite angiver de moduler, den dækker (dens gate-kort), og `quick` vælger testsuiter ud fra disse kort.

## Hvor testene ligger

- `crates/app/tests/`: tests af app og kommandoer, med fælles testopsætninger i `tests/common/`.
- `crates/ui/tests/`: tests af brugerfladen, der starter den rigtige app; kør dem med arbejdsmappen `crates/ui`.
- Hver af de øvrige crates har sine egne tests. Referenceoutput (golden) for værktøjsbaner og G-kode ligger under `tests/golden/`.
- Tests, der tager mere end cirka et minut i debug, markeres med `#[ignore]` med angivelse af deres tunge testspor og køres på release-niveauet.
- Pixel-snapshots af brugerfladen køres kun på release-niveauet. En pull request ændrer aldrig en snapshot-PNG; strukturelle tests kontrollerer det, som hvert snapshot beskytter, som tekst, der gælder på alle operativsystemer.

## GitHub Actions

Der er et budget for Actions-minutter, og en pull request starter ingen kørsel af sig selv. Hvert push til `main` kører batch-niveauet på en selvhostet runner (`post-merge.yml`). `release.yml` bygger og publicerer en udgivelse (og dette websted) fra et `vX.Y.0`-tag. En almindelig kørsel, der startes manuelt på en branch, bygger som en kontrol og publicerer intet; en kørsel, der startes manuelt på et `vX.Y.0`-tag, publicerer, ligesom tag-trinnet i `cut.yml` gør. En `site_only`-kørsel fra en `site/*`-branch udruller webstedet uden en udgivelse. Workflowet til klargøring af udgivelser (`cut.yml`) og testafvikleren for pull requests (`pr-test.yml`) startes manuelt og bruger selvhostede runnere.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
