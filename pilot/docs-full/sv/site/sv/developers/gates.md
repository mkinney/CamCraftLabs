+++
title = "Testgrindar"
description = "Tre grindnivåer, som körs lokalt med cargo xtask gate."
weight = 3
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Testerna körs lokalt, i valfritt operativsystem, med ett enda kommando från arbetsytans crate `xtask/`: `cargo xtask gate <tier>`. Det finns tre nivåer, så en ändring blir aldrig uppehållen av timmar av tester som inte berör den. Ett separat lätt spår används vid granskning.

| Nivå | När | Vad den kör | Mål |
|---|---|---|---|
| `quick` | varje ändring | endast de testbinärfiler och testfunktioner som diffen berör, i debugläge | 5 minuter eller mindre |
| `batch` | före en omgång commits | alla debugsviter utom de långsamma, UI-sviterna och clippy | 20 minuter eller mindre |
| `release` | vid ett releaseuttag | allt, inklusive de ignorerade tunga spåren i releaseläge | så lång tid som det tar |

`cargo xtask gate light` kör de lätta tvillingarna till de tunga testerna (mindre testdata eller reducerade uppsättningar) i releaseläge, vid granskning och sammanslagning.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Loggarna hamnar i `gate-logs/<tier>-<timestamp>/`. Skripten `scripts/gate.ps1` (PowerShell) och `scripts/gate.sh` (bash) är tunna omslag som skickar vidare till `cargo xtask gate`. Själva kommandot `cargo xtask gate` är detsamma på Windows, macOS och Linux.

## Testa ändringen, inte allt

En korrigering bevisas av de tester som låser fast den, körda ett i taget. En hel svit körs bara när ändringen berör det som sviten täcker; varje svits filhuvud anger vilka moduler den täcker (dess grindkarta), och `quick` väljer sviter utifrån de kartorna.

## Var testerna finns

- `crates/app/tests/`: app- och kommandotester, med delade testdata och testuppställningar i `tests/common/`.
- `crates/ui/tests/`: UI-tester som startar den riktiga appen; kör dem med arbetskatalogen `crates/ui`.
- Varje annan crate har sina egna tester. Referensutdata (golden) för verktygsbanor och G-kod finns under `tests/golden/`.
- Tester som tar mer än ungefär en minut i debugläge märks med `#[ignore]` med namnet på sitt tunga spår, och körs i releasenivån.
- Pixelögonblicksbilder av användargränssnittet körs endast i releasenivån. En pull request ändrar aldrig en PNG-fil för en ögonblicksbild; strukturella tester kontrollerar det som varje ögonblicksbild skyddar, som text som stämmer i alla operativsystem.

## GitHub Actions

Minuterna i Actions är budgeterade, och en pull request startar ingen körning av sig själv. Varje push till `main` kör batch-nivån på en egen runner (`post-merge.yml`). `release.yml` bygger och publicerar en release (och den här webbplatsen) från en `vX.Y.0`-tagg. En vanlig körning som startas för hand på en gren bygger som en kontroll och publicerar ingenting; en körning som startas för hand på en `vX.Y.0`-tagg publicerar, precis som taggsteget i `cut.yml`. En `site_only`-körning från en `site/*`-gren driftsätter webbplatsen utan en release. Uttagsarbetsflödet (`cut.yml`) och testköraren för pull requests (`pr-test.yml`) startas för hand och använder egna runners.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
