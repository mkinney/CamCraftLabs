+++
title = "Meerassig"
description = "Geïndexeerd en simultaan meerassig werk: wat CamCraft voor elke soort doet, hoe u het instelt en wat wordt gecontroleerd."
sort_by = "weight"
weight = 5
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Meerassig verspanen voegt rotatieassen toe aan de drie lineaire assen. Dit gedeelte behandelt de vier soorten meerassig werk, wat CamCraft voor elk doet, wat u instelt en wat het controleert voordat een programma wordt gepost. Het beschrijft het programma op `main` en zegt duidelijk waar een functie nog niet bestaat.

| Soort | De rotatieassen | Hoe CamCraft het noemt | Pagina |
|---|---|---|---|
| 4-assig geïndexeerd (3+1) | Eén draaitafel draait naar een vaste hoek, daarna 3-assig verspanen | Een gekanteld vlak (3+2) met alleen de A-hoek | [Geïndexeerd werk](@/guide/multi-axis/indexed.md) |
| 5-assig geïndexeerd (3+2) | Twee rotatieassen houden een vaste oriëntatie aan, daarna 3-assig verspanen | Een gekanteld vlak (3+2) met A en B | [Geïndexeerd werk](@/guide/multi-axis/indexed.md) |
| 4-assig continu | Eén draaitafel draait tijdens het verspanen | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Continu 4-assig](@/guide/multi-axis/continuous-4-axis.md) |
| 5-assig simultaan | Alle assen bewegen samen | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultaan 5-assig](@/guide/multi-axis/simultaneous-5-axis.md) |

Lees eerst [Machines, kinematica en TCP](@/guide/multi-axis/machines-and-tcp.md): welk machinebestand u koppelt, bepaalt wat is toegestaan, en de post die u kiest, bepaalt of bewegingen onder een hoek überhaupt worden gepost. De lijst met [controles](@/guide/multi-axis/checks.md) vermeldt wat wordt geweigerd en waarvoor alleen wordt gewaarschuwd.

## Machines die met een rotatieas worden meegeleverd

Van de machinebestanden in `assets/machines/` geven er zes een rotatieas op. Elke andere meegeleverde machine is 3-assig (of een draaibank).

| Machinebestand | Rotatieassen | Opmerkingen |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + draaitafel) | A om X, slag van -360000 tot 360000 graden, geen `nose_to_axis` | Een tafel. Hoort bij `doosan-dnm.cps`. De catalogus geeft geen maat van spilneus tot as, dus elke bewerking weigert totdat de opspanning een eigen waarde opgeeft (`SetSetupNoseToAxis`). De gewone 3-assige machine is `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A om X, geen opgegeven limiet voor de slag van A, `nose_to_axis` 10.6 inch | Een tafel. Hoort bij `tormach.cps`, die A als indextafel aanstuurt en een A post die binnen een bewerking draait (`G93`). Het bestand geeft voor A een snelheid van 360 graden per minuut op. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A om X (`table_rh`), geen opgegeven limiet voor de slag van A, `nose_to_axis` 457.6 mm | Een tafel. Hoort bij `haas.cps`, die A als indextafel aanstuurt en een A post die binnen een bewerking draait (`G93`). Het bestand geeft voor A een snelheid van 4500 graden per minuut op. De gewone 3-assige machine is `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-assig met kantelbare kop) | A om X en B om Y, elk van -120 tot 120 graden, die de kop dragen | Kop-kop-kanteling. De 5-assige machine in de set. |
| `ac-trunnion-mach4.mch` (5-assige AC-taptafel (Mach4, voorbeeld)) | A om X, -120 tot 30 graden, die C om Z draagt, -720 tot 720 graden | Taptafel van het type tafel-tafel voor `mach4.cps`, zonder besturing van de gereedschapspunt. Een voorbeeld: elk getal is verzonnen, dus vervang de slagen, het draaipunt van A en de offset van C door de gemeten waarden van uw machine. |
| `millturn.mch` (5-assige multitaskingmachine) | C om Z, -360 tot 360 graden | Draai-freesmachine (aangedreven gereedschap); een C-as kantelt niets. |

Volg [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) om een draaitafel aan uw eigen machinebestand toe te voegen: vermeld het draaitafelonderdeel met de richting `axis`, de `travel` in graden en (voor een tafel die het werk draait) de `nose_to_axis`.

## Verwante pagina's

- Een volledige geïndexeerde opgave op de Tormach 770MX en de microARC 4, van het model tot het geposte programma, staat in [Uw eerste 4-assige stuk](@/guide/getting-started/first-4axis-part.md).
- Een continue opgave op dezelfde machine, van het model tot het geposte programma en een lege snede, staat in [Uw eerste continue 4-assige programma](@/guide/getting-started/first-continuous-4axis-part.md).
- De naslag per bewerking voor de meerassige bewerkingen staat in [Meerassige bewerkingen](@/guide/multi-axis/operations-multiaxis.md).
- Wat elk machinetype betekent voor opspanningen en bewerkingen staat in [Machinetypen](@/guide/check-and-post/machines.md).
- Zie [Een weigering lezen](@/guide/reference/refusals.md) als een post wordt geweigerd.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
