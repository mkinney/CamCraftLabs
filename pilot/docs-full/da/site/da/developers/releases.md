+++
title = "Udgivelser"
description = "Versioner, issues, pull requests og klargøringen af udgivelser."
weight = 4
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Versioner

Versionerne følger semantisk versionering, udledt af commits i klargøringens interval (Conventional Commits: `feat:`, `fix:`, `docs:` og så videre). Intervallet går fra det forrige tag til splitpunktet, plus de rettelser, der er kopieret ind i klargøringen:

| Commits i klargøringens interval | Udgivelse |
|---|---|
| en inkompatibel ændring (`feat!:`, `fix!:` eller en `BREAKING CHANGE:`-footer) | major (minor, så længe major er 0) |
| mindst én `feat` | minor |
| kun `fix`, `perf` eller `refactor` | ingen selvstændig udgivelse; kommer med i den næste minor |
| kun `docs`, `test`, `ci`, `build` eller `chore` | ingen udgivelse |

Kun minor- og major-udgivelser klargøres, som `vX.Y.0`-tags.

## Fra issue til main

Arbejdet følges som GitHub-issues, der vælges efter prioritet fra `P1` til `P9`, laveste først (`P1` usikkert eller forkert output, et nedbrud eller tab af data; `P2` en ødelagt `main` eller en regression uden workaround; `P3` forkert adfærd med en workaround; `P4` til `P9` planlagt arbejde, forbedringer, finpudsning og senere idéer), og vægtes efter arbejdsindsats (`effort:low` til `effort:max`).

1. **Reservér** issuet med en kommentar, før du skriver kode.
2. **Opret en branch** ud fra den nyeste `main` (`issue/<N>-<short-name>`).
3. **Ret** det med en test, der fastholder ændringen, og notér enhver beslutning, der er truffet, i `docs/decisions/<N>-<slug>.md`.
4. **Kør testgaten** for det med `cargo xtask gate quick`.
5. **Åbn en draft pull request**, der fortæller, hvad der er ændret, hvordan det er testet, hvad der ikke er afprøvet, har en `Changelog:`-linje og slutter med `Fixes #N` (eller `Refs #N` ved delvist arbejde).
6. PR'en markeres som klar, når dens gates er bestået, og bliver derefter **gennemgået** af en reviewer, der ikke har skrevet den. `main` er beskyttet: enhver ændring når dertil gennem en pull request og kun med merge-commits.

En PR af typen `fix`, `perf`, `refactor` eller `feat` merges, når dens review er uden anmærkninger, også en inkompatibel. Nogle ændringer venter desuden på vedligeholderen, for eksempel en, der lemper en regel for agenterne, og det samme gør nogle pull requests udefra.

## Klargøringen af en udgivelse

En klargøring forløber i trinene split, gate, tag og merge tilbage. Der merges fortsat til `main`, mens den kører.

1. **Klargøringsliste.** Vedligeholderen beslutter, hvilke åbne issues og pull requests klargøringen omfatter. Hver pull request på listen, som klargøringen venter på, inklusive inkompatible, merges først ind i `main`.
2. **Splitpunkt.** Branchen `release/vX.Y.0` starter ved ét commit på `main`. Den får udgivelsescommits og kopierne af klargøringens rettelser. Udgivelsescommits: `cargo xtask decisions --version X.Y.0` samler beslutningsfilerne i `RECOMMENDED.md`; udgivelsesnoterne, rækkerne i `CHANGELOG.md`, bidragydermanifestet og golden-snapshots skrives; derefter committer `cargo xtask release --version X.Y.0 --no-tag --skip-gate` versionsløftet. En rettelse, som klargøringen har brug for, merges først ind i `main` og kopieres med `git cherry-pick -x`.
3. **Udgivelsesgate.** Workflowet `cut.yml`, trinnet `gate`, kører testgaten på release-niveauet på udgivelsesbranchen på en selvhostet runner.
4. **Udgivelses-PR** `chore(release): X.Y.0` fra udgivelsesgrenen til `main`. Den gennemgås før tagget og holdes tilbage, indtil tagget findes.
5. **Tagging.** `cut.yml`, trin `tag`, tagger den spids af udgivelsesgrenen, der har bestået kontrollen, som `vX.Y.0` og delingspunktet som `split/vX.Y.0` og starter `release.yml`. Den workflow bygger udgivelsespakkerne, offentliggør GitHub-udgivelsen med dens filer og bygger og offentliggør dette websted fra det samme taggede kildetræ.
6. **Flet tilbage.** Efter tagget flettes udgivelses-pull requesten ind i `main` med et merge commit.

Hver udgivelse overskriver webstedet, så det altid dokumenterer den seneste udgivelse; ældre versioner bliver liggende på [siden med udgivelser](https://github.com/NeoTech/Camcraft/releases).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
