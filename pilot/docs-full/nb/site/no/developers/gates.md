+++
title = "Testporter"
description = "Tre portnivåer, kjørt lokalt med cargo xtask gate."
weight = 3
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Testene kjøres lokalt, på et hvilket som helst operativsystem, med én kommando fra arbeidsområdets crate `xtask/`: `cargo xtask gate <tier>`. Det er tre nivåer, slik at en endring aldri holdes tilbake av timevis med urelaterte tester. Et eget lett spor brukes til kodegjennomgang.

| Nivå | Når | Hva det kjører | Mål |
|---|---|---|---|
| `quick` | hver endring | bare testbinærfilene og testfunksjonene som diffen berører, i debug | 5 minutter eller mindre |
| `batch` | før en bunke med commits | alle debug-testsamlinger unntatt de trege, pluss testsamlingene for brukergrensesnittet og clippy | 20 minutter eller mindre |
| `release` | ved en utgivelsesrunde | alt, inkludert de ignorerte tunge sporene i release-modus | så lang tid det tar |

`cargo xtask gate light` kjører de lette tvillingene til de tunge testene (mindre testdata eller reduserte sett) i release-modus, ved gjennomgang og fletting.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Loggene havner i `gate-logs/<tier>-<timestamp>/`. Skriptene `scripts/gate.ps1` (PowerShell) og `scripts/gate.sh` (bash) er tynne omslag som sender videre til `cargo xtask gate`. Selve kommandoen `cargo xtask gate` er den samme på Windows, macOS og Linux.

## Test endringen, ikke alt

En rettelse bevises med testene som låser den fast, kjørt én og én. En hel testsamling kjøres bare når endringen berører det samlingen dekker; toppteksten i hver samling navngir modulene den dekker (portkartet for samlingen), og `quick` velger samlinger ut fra disse kartene.

## Hvor testene ligger

- `crates/app/tests/`: tester for app og kommandoer, med felles testdata i `tests/common/`.
- `crates/ui/tests/`: tester av brukergrensesnittet som starter den virkelige appen; kjør dem med `crates/ui` som arbeidskatalog.
- Hver av de andre cratene har sine egne tester. Referanseutdata (golden) for verktøybaner og G-kode ligger under `tests/golden/`.
- Tester som tar mer enn omtrent ett minutt i debug, merkes med `#[ignore]` med det tunge sporet angitt, og kjøres i release-nivået.
- Øyeblikksbilder på pikselnivå av brukergrensesnittet kjøres bare i release-nivået. En pull request endrer aldri en PNG-fil for et øyeblikksbilde; strukturelle tester bekrefter det hvert øyeblikksbilde vokter, som tekst som gjelder på alle operativsystemer.

## GitHub Actions

Minuttene i Actions er budsjettert, og en pull request starter ingen kjøring av seg selv. Hver push til `main` kjører batch-nivået på en selvdriftet runner (`post-merge.yml`). `release.yml` bygger og publiserer en utgivelse (og dette nettstedet) fra en `vX.Y.0`-tagg. En vanlig kjøring som startes manuelt på en gren, bygger som en kontroll og publiserer ingenting; en kjøring som startes manuelt på en `vX.Y.0`-tagg, publiserer, slik tag-trinnet i `cut.yml` gjør. En `site_only`-kjøring fra en `site/*`-gren ruller ut nettstedet uten en utgivelse. Arbeidsflyten for utgivelsesrunden (`cut.yml`) og testkjøreren for pull requests (`pr-test.yml`) startes manuelt og bruker selvdriftede runnere.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
