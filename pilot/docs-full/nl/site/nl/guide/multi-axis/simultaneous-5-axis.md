+++
title = "5-assig simultaan"
description = "Swarf, flow, contour en grove verwerking met bewegende gereedschapsas: voorloop, zijdelingse helling en de hellingsgrens."
weight = 4
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Bij simultaan 5-assig werk **beweegt de gereedschapsas ten opzichte van het werkstuk** terwijl de lineaire assen volgen. De machine kan de kop, het werkstuk of beide draaien. CamCraft heeft daarvoor acht bewerkingen: 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf, Advanced Swarf, Meerassige grove verwerking, Meerassige contour en Meerassig afbramen, allemaal in de groep **Multi-axis**. De instellingen, standaardwaarden, voorloop, zijdelingse helling, maximale helling, het vermijden van botsingen met de schacht en de weigeringen van elke bewerking staan in de referentie [Meerassige bewerkingen](@/guide/multi-axis/operations-multiaxis.md). Deze pagina behandelt wat die referentie weglaat: wat de machine en de postprocessor moeten bieden, de controles en een recept.

## Wat er nodig is

- Een machine die in twee richtingen een helling kan instellen: `tilthead.mch` is het enige meegeleverde bestand met twee kantelende rotatieassen. De voorbeeldmachine met tappentafel `ac-trunnion-mach4.mch` stelt de helling in met A en draait het werkstuk met C, maar de bijbehorende postprocessor `mach4.cps` weigert een simultane beweging. De bestanden voor Doosan en microARC 4 hebben één enkele A-tafel, die een stand alleen kan bereiken in het vlak dwars op A; de machinecontrole weigert een stand die de machine niet kan bereiken.
- Een post die TCP schrijft: `fanuc.cps` of `doosan-dnm.cps`. Alle andere meegeleverde posts missen deze simultane 5-assige modus. De Tormach- en Haas-posts ondersteunen continu A-om-X-werk, wat een andere modus is. De Mach4-post ondersteunt alleen geïndexeerd AC-werk. De Haas-post schrijft ook een simultane sectie op een A B-taptafel zonder TCP: hij berekent zelf de posities van de machineassen en schrijft ze in G93 inverse tijd (zie [Postprocessing](@/guide/check-and-post/posting.md)).

## Checks

Zie [Controles](@/guide/multi-axis/checks.md). Kort gezegd: de machinecontrole beoordeelt de gezwenkte bewegingen aan de hand van het bereik van de rotatieassen, de bereikregels voor gekanteld gereedschap beoordelen de schacht en de gereedschapshouder ten opzichte van het stuk en de werkstukhouders, en de materiaalsimulatie beoordeelt geen programma's met gezwenkte bewegingen.

## Recept: eindbewerking van een regelvlakwand met Swarf

1. Monteer `tilthead.mch` met `fanuc.cps` of `doosan-dnm.cps`.
2. Importeer een stuk met een regelvlakwand (een zijwand met schoepen of een conische zijwand).
3. Voeg **Swarf** toe met een kogelfrees als gereedschap. Laat de voorloophoek en de zijdelingse helling op nul, stel Max tilt in op 90 en laat **Stepover** leeg, zodat Cusp height deze waarde bepaalt.
4. Voer de bewerking uit. Als het model dubbel gekromd is, vermeldt de weigering dat; gebruik dan in plaats daarvan **5-Axis Parallel**.
5. Voer de postprocessing uit en lees daarna vóór het verspanen de machinecontrole en eventuele waarschuwingen.

## Niet geïmplementeerd

- Algemene vermijding van singulariteiten voor willekeurige machineconfiguraties. De ondersteunde solver voor de A/B-asposities behoudt zijn vorige toestand en weigert omslagen van de oplossingstak tijdens het snijden, maar modelleert niet de dynamica van de rotatieassen bij elke besturing.
- Een volledige botsingssimulatie van het machinelichaam. Een opgegeven spindellichaam doet mee in de controles op werkstukhouders; dat bewijst niet dat er voldoende veiligheidsafstand is voor elke machinekop, tafel, kabel of ander component.
- Het beoordelen van een programma met gezwenkte bewegingen in de materiaalsimulatie.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
