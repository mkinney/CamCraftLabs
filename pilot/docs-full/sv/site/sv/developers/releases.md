+++
title = "Releaser"
description = "Versioner, ärenden, pull requests och releaseuttaget."
weight = 4
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Versioner

Versionerna följer semantisk versionshantering, härledd från commits i uttagets intervall (Conventional Commits: `feat:`, `fix:`, `docs:` och så vidare). Intervallet går från föregående tagg till delningspunkten, plus de korrigeringar som kopierats in i uttaget:

| Commits i uttagets intervall | Release |
|---|---|
| en brytande ändring (`feat!:`, `fix!:` eller en `BREAKING CHANGE:`-sidfot) | major (minor så länge major är 0) |
| någon `feat` | minor |
| endast `fix`, `perf` eller `refactor` | ingen egen release; levereras i nästa minor |
| endast `docs`, `test`, `ci`, `build` eller `chore` | ingen release |

Endast minor- och major-releaser tas ut, som `vX.Y.0`-taggar.

## Från ärende till main

Arbetet följs upp som GitHub-ärenden, som väljs efter prioritet från `P1` till `P9`, lägre först (`P1` osäkra eller felaktiga utdata, en krasch eller dataförlust; `P2` en trasig `main` eller en regression utan någon tillfällig lösning; `P3` felaktigt beteende med en tillfällig lösning; `P4` till `P9` planerat arbete, förbättringar, finputsning och senare idéer), och viktas efter arbetsinsats (`effort:low` till `effort:max`).

1. **Paxa** ärendet med en kommentar innan du skriver kod.
2. **Skapa en gren** från senaste `main` (`issue/<N>-<short-name>`).
3. **Åtgärda** ärendet med ett test som låser fast ändringen, och anteckna alla beslut som fattats i `docs/decisions/<N>-<slug>.md`.
4. **Kör grinden** för ändringen med `cargo xtask gate quick`.
5. **Öppna ett utkast till pull request** som anger vad som har ändrats, hur det har testats, vad som inte har provats, en `Changelog:`-rad, och som slutar med `Fixes #N` (eller `Refs #N` för delvis utfört arbete).
6. PR:en markeras som klar när dess grindar går igenom, och **granskas** sedan av en granskare som inte har skrivit den. `main` är skyddad: varje ändring når den via en pull request, endast med merge-commits.

En PR av typen `fix`, `perf`, `refactor` eller `feat` slås samman när granskningen är utan anmärkningar, även en med en brytande ändring. Vissa ändringar väntar också på den som underhåller projektet, till exempel en som lättar på en regel för agenterna, och det gör även vissa pull requests utifrån.

## Releaseuttaget

Ett uttag går i stegen delning, grind, tagg och återsammanslagning. Sammanslagningar till `main` fortsätter medan det pågår.

1. **Uttagslista.** Den som underhåller projektet bestämmer vilka öppna ärenden och pull requests som uttaget omfattar. Varje listad pull request som uttaget väntar på, även de med brytande ändringar, slås först samman till `main`.
2. **Delningspunkt.** Grenen `release/vX.Y.0` utgår från en commit i `main`. Den får release-commits och kopiorna av uttagets korrigeringar. Release-commits: `cargo xtask decisions --version X.Y.0` samlar beslutsfilerna i `RECOMMENDED.md`; versionsinformationen, raderna i `CHANGELOG.md`, förteckningen över bidragsgivare och referensögonblicksbilderna (golden) skrivs; därefter gör `cargo xtask release --version X.Y.0 --no-tag --skip-gate` en commit med versionshöjningen. En korrigering som uttaget behöver slås först samman till `main` och kopieras med `git cherry-pick -x`.
3. **Releasegrind.** Arbetsflödet `cut.yml`, steget `gate`, kör releasegrindens nivå på release-grenen på en egen runner.
4. **Release-PR** `chore(release): X.Y.0`, från release-grenen till `main`. Den granskas före taggningen och hålls kvar tills taggen finns.
5. **Tagg.** `cut.yml`, steget `tag`, taggar release-grenens grindgodkända spets som `vX.Y.0` och delningspunkten som `split/vX.Y.0`, och startar `release.yml`. Det arbetsflödet bygger releasepaketen, publicerar GitHub-releasen med dess filer, och bygger och publicerar den här webbplatsen från samma taggade källkodsträd.
6. **Sammanslagning tillbaka.** Efter taggningen slås releasens pull request ihop med `main` med en merge-commit.

Varje release skriver över webbplatsen, så den dokumenterar alltid den senaste releasen; äldre versioner finns kvar på [sidan med releaser](https://github.com/NeoTech/Camcraft/releases).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
