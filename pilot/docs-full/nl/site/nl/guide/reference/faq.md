+++
title = "Veelgestelde vragen"
description = "Snelle antwoorden en waar u hulp vindt."
weight = 7
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## CamCraft start niet op Windows, of mijn pc loopt vast. Wat moet ik proberen?

Begin met [Problemen oplossen onder Windows](@/guide/reference/windows-troubleshooting.md). Daar vindt u uitleg over de opties voor de grafische backend, controles voor een pc die vastloopt en wat u in een probleemmelding moet opnemen. Als CamCraft een weigeringsmelding toont, zoek die dan op in [Problemen oplossen](@/guide/reference/troubleshooting.md).

## Mijn geposte programma ziet er verkeerd uit in een online G-codeviewer

Vergelijk het programma eerst met de weergave van de gereedschapsbaan in CamCraft. Als die weergave er goed uitziet, controleer dan de instellingen van uw viewer voordat u een fout in de post meldt:

- **Draaibank- of diametermodus**: schakel de draaibank-/diametermodus uit voor programma's voor frezen (zo halveert **Diameter Mode (Lathe)** in NC Viewer de X-waarden en vervormt het de bogen).
- **Eenheden**: stem de eenheden van de viewer (`mm` of `inch`) af op de uitvoer van uw post.
- **Modus voor het boogmiddelpunt**: stem `G90.1` (absoluut) of `G91.1` (incrementeel) af op wat de post uitvoert.

Als het programma er na controle van die instellingen nog steeds verkeerd uitziet, vermeld dan in uw foutmelding de naam van de post en voeg het projectbestand en de geposte G-code toe.

<a id="support-camcraft"></a>

## CamCraft steunen

Steun CamCraft via [GitHub Sponsors](https://github.com/sponsors/NeoTech) of doe een [donatie via Ko-fi](https://ko-fi.com/camcraft).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
