+++
title = "Utgivelser"
description = "Versjoner, saker, pull requests og utgivelsesrunden."
weight = 4
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Versjoner

Versjonene følger semantisk versjonering, utledet av commitene i utgivelsesrundens område (Conventional Commits: `feat:`, `fix:`, `docs:` og så videre). Området går fra forrige tagg til avgreningspunktet, pluss rettelsene som er kopiert inn i runden:

| Commiter i utgivelsesrundens område | Utgivelse |
|---|---|
| en brytende endring (`feat!:`, `fix!:` eller en `BREAKING CHANGE:`-bunntekst) | hovedversjon (underversjon så lenge hovedversjonsnummeret er 0) |
| en hvilken som helst `feat` | underversjon |
| bare `fix`, `perf` eller `refactor` | ingen egen utgivelse; leveres i neste underversjon |
| bare `docs`, `test`, `ci`, `build` eller `chore` | ingen utgivelse |

Det lages bare underversjoner og hovedversjoner, som `vX.Y.0`-tagger.

## Fra sak til main

Arbeidet følges opp som saker (issues) på GitHub, som velges etter prioritet fra `P1` til `P9`, lavest først (`P1` utrygge eller feil utdata, en krasj eller tap av data; `P2` en ødelagt `main` eller en regresjon uten omgåelse; `P3` feil oppførsel med en omgåelse; `P4` til `P9` planlagt arbeid, forbedringer, finpuss og senere ideer), og vektes etter arbeidsmengde (`effort:low` til `effort:max`).

1. **Reserver** saken med en kommentar før du skriver kode.
2. **Opprett en gren** fra nyeste `main` (`issue/<N>-<short-name>`).
3. **Rett** den med en test som låser fast endringen, og loggfør alle beslutninger som er tatt, i `docs/decisions/<N>-<slug>.md`.
4. **Kjør den gjennom porten** med `cargo xtask gate quick`.
5. **Åpne et utkast til pull request** som sier hva som er endret, hvordan det ble testet, hva som ikke ble prøvd, har en `Changelog:`-linje, og slutter med `Fixes #N` (eller `Refs #N` for delvis arbeid).
6. PR-en merkes som klar når portene for den holder, og blir deretter **gjennomgått** av en som ikke har skrevet den. `main` er beskyttet: hver endring når dit gjennom en pull request, kun med merge-commiter.

En PR av typen `fix`, `perf`, `refactor` eller `feat` flettes inn så snart gjennomgangen av den er uten anmerkninger, også en med brytende endring. Noen endringer venter også på vedlikeholderen, for eksempel en som løsner på en regel for agentene, og det gjør også noen pull requests utenfra.

## Utgivelsesrunden

En utgivelsesrunde går slik: avgrening, port, tagg, tilbakefletting. Fletting inn i `main` fortsetter mens runden pågår.

1. **Liste for runden.** Vedlikeholderen bestemmer hvilke åpne saker og pull requests utgivelsesrunden omfatter. Hver oppført pull request som runden venter på, også de med brytende endringer, flettes først inn i `main`.
2. **Avgreningspunkt.** Grenen `release/vX.Y.0` starter ved én commit i `main`. Den får utgivelsescommitene og kopiene av rettelsene for runden. Utgivelsescommitene: `cargo xtask decisions --version X.Y.0` samler beslutningsfilene i `RECOMMENDED.md`; utgivelsesnotatene, radene i `CHANGELOG.md`, bidragsytermanifestet og referansefilene (golden) for øyeblikksbilder skrives; deretter committer `cargo xtask release --version X.Y.0 --no-tag --skip-gate` versjonsøkningen. En rettelse som runden trenger, flettes først inn i `main` og kopieres med `git cherry-pick -x`.
3. **Utgivelsesport.** Arbeidsflyten `cut.yml`, trinn `gate`, kjører portnivået release på utgivelsesgrenen på en selvdriftet runner.
4. **Utgivelses-PR** `chore(release): X.Y.0`, fra utgivelsesgrenen inn i `main`. Den gjennomgås før taggen settes, og holdes tilbake til taggen finnes.
5. **Tagg.** `cut.yml`, trinn `tag`, tagger tuppen av utgivelsesgrenen, som har bestått porten, som `vX.Y.0` og delingspunktet som `split/vX.Y.0`, og starter `release.yml`. Den arbeidsflyten bygger utgivelsespakkene, publiserer GitHub-utgivelsen med filene som hører til, og bygger og publiserer dette nettstedet fra det samme taggede kildetreet.
6. **Flett tilbake.** Etter taggen flettes utgivelsens pull request inn i `main` med en flettecommit.

Hver utgivelse overskriver nettstedet, så det dokumenterer alltid den nyeste utgivelsen; eldre versjoner blir liggende på [utgivelsessiden](https://github.com/NeoTech/Camcraft/releases).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
