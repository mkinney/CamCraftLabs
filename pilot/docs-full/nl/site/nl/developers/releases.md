+++
title = "Releases"
description = "Versies, issues, pull requests en de release-cut."
weight = 4
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## Versies

Versies volgen semantische versienummering, afgeleid van de commits in het cut-bereik (Conventional Commits: `feat:`, `fix:`, `docs:` enzovoort). Het bereik loopt van de vorige tag tot het splitspunt, plus de fixes die naar de cut zijn gekopieerd:

| Commits in het cut-bereik | Release |
|---|---|
| een breaking change (`feat!:`, `fix!:` of een `BREAKING CHANGE:`-footer) | major (minor zolang het major-nummer 0 is) |
| een willekeurige `feat` | minor |
| alleen `fix`, `perf` of `refactor` | geen eigen release; gaat mee in de volgende minor |
| alleen `docs`, `test`, `ci`, `build` of `chore` | geen release |

Alleen minor- en major-releases worden uitgebracht via een cut, als `vX.Y.0`-tags.

## Van issue tot main

Het werk wordt bijgehouden als GitHub-issues, die op prioriteit worden gekozen van `P1` tot `P9`, de lagere eerst (`P1` onveilige of verkeerde uitvoer, een crash of gegevensverlies; `P2` een kapotte `main` of een regressie zonder workaround; `P3` verkeerd gedrag met een workaround; `P4` tot `P9` gepland werk, verbeteringen, afwerking en ideeën voor later), en gewogen naar inspanning (`effort:low` tot `effort:max`).

1. **Claim** het issue met een opmerking voordat u code schrijft.
2. **Maak een branch** vanaf de nieuwste `main` (`issue/<N>-<short-name>`).
3. **Los het op** met een test die de wijziging vastlegt, en noteer elke genomen beslissing in `docs/decisions/<N>-<slug>.md`.
4. **Voer de gate uit** met `cargo xtask gate quick`.
5. **Open een concept-pull-request** dat vermeldt wat er is gewijzigd, hoe het is getest, wat niet is beproefd, een `Changelog:`-regel bevat en eindigt met `Fixes #N` (of `Refs #N` bij gedeeltelijk werk).
6. De PR wordt als gereed gemarkeerd zodra de gates slagen, en daarna **gereviewd** door een reviewer die hem niet heeft geschreven. `main` is beschermd: elke wijziging komt er via een pull request in, uitsluitend met merge-commits.

Een `fix`-, `perf`-, `refactor`- of `feat`-PR wordt gemerged zodra de review ervan geen problemen meer oplevert, ook een PR met een breaking change. Sommige wijzigingen wachten daarnaast op de maintainer, zoals een wijziging die een regel voor de agents versoepelt, en sommige pull requests van buitenaf.

## De release-cut

Een cut verloopt in de stappen splitsen, gate, taggen en terugmergen. Terwijl de cut loopt, gaat het mergen in `main` gewoon door.

1. **Cut-lijst.** De maintainer beslist welke openstaande issues en pull requests in de cut worden opgenomen. Elk pull request op de lijst waarop de cut wacht, ook een met een breaking change, wordt eerst in `main` gemerged.
2. **Splitspunt.** De branch `release/vX.Y.0` begint bij één commit van `main`. Deze krijgt de release-commits en de kopieën van de cut-fixes. De release-commits: `cargo xtask decisions --version X.Y.0` verzamelt de beslissingsbestanden in `RECOMMENDED.md`; de release notes, de regels in `CHANGELOG.md`, het manifest van bijdragers en de referentiesnapshots (goldens) worden geschreven; daarna commit `cargo xtask release --version X.Y.0 --no-tag --skip-gate` de versieverhoging. Een fix die de cut nodig heeft, wordt eerst in `main` gemerged en gekopieerd met `git cherry-pick -x`.
3. **Release-gate.** De workflow `cut.yml`, fase `gate`, voert het release-niveau van de gate uit op de release-branch op een zelfgehoste runner.
4. **Release-PR** `chore(release): X.Y.0`, van de release-branch naar `main`. Deze wordt vóór de tag gereviewd en aangehouden tot de tag bestaat.
5. **Tag.** `cut.yml`, fase `tag`, tagt de door de gate gekomen top van de release-branch als `vX.Y.0` en het splitspunt als `split/vX.Y.0`, en start `release.yml`. Die workflow bouwt de releasepakketten, publiceert de GitHub-release met de bijbehorende assets, en bouwt en publiceert deze site vanuit dezelfde getagde bronboom.
6. **Terug samenvoegen.** Na de tag wordt de release-pullrequest met een merge-commit samengevoegd in `main`.

Elke release overschrijft de site, zodat deze altijd de nieuwste release documenteert; oudere versies blijven op de [releasepagina](https://github.com/NeoTech/Camcraft/releases) staan.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
