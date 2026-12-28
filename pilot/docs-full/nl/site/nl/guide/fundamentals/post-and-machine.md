+++
title = "Eigenaardigheden van postprocessor en machine"
description = "De start-NC-regel, eenheden, uitvoer op het gereedschapscentrumpunt en het controleren van het eerste programma op een nieuwe machine."
weight = 8
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## De principes

**Een postprocessor is een dialect.** Dezelfde gereedschapsbaan wordt voor verschillende besturingen anders geschreven: hoe een gereedschapswissel wordt aangeroepen, hoe een vaste cyclus wordt geschreven, welke woorden een besturing op één regel accepteert.

**Een veilige start-NC-regel.** Een programma mag niet afhangen van wat het vorige heeft achtergelaten. De eerste NC-regel geeft de modi uitdrukkelijk op: absolute positionering (G90), freesradiuscorrectie uit (G40), gereedschapslengtecorrectie geannuleerd (G49), vaste cycli geannuleerd (G80), de nulpuntverschuiving (G54 en verwante codes) en het vlak. Daarna volgen de gereedschapswissel en de lengtecorrectie.

**Inch of millimeter.** Een besturing die door het laatste programma in inch is achtergelaten, leest millimetergetallen als inches, een fout van een factor 25. De eenheid wordt opgegeven met G20 (inch) of G21 (millimeter), in een eigen NC-regel vóór elke beweging, volgens RS-274.

**Gereedschapscentrumpunt (TCP) of niet.** Op een machine met kantelassen voor de helling kan de besturing de gereedschapspunt op het geprogrammeerde punt houden terwijl de assen de helling instellen (TCP, ook RTCP of TCPM genoemd, met een woord zoals G43.4), of het programma kan in asposities worden geschreven. Een drieassige machine heeft geen van beide.

**Het eerste programma op een nieuwe machine.** Maak eerst een lege snede. Controleer de eenheden, de waarden van de nulpuntverschuiving en de gereedschapslengte aan de hand van wat in de machine is opgeslagen, de draairichting van de spil en hoe de machine een gereedschapswissel uitvoert. Ga daarna verder met [proefdraaien](@/guide/fundamentals/proving-out.md).

## Wat CamCraft doet

- **Ingebouwde postprocessors** zijn scripts. Voorbeelden zijn Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera en Fanuc Lathe. U kunt ook uw eigen postprocessor laden. De opspanning kiest haar postprocessor en machine; zie [Opspanningen](@/guide/set-up/setups.md) en [Machinetypen](@/guide/check-and-post/machines.md).
- **Start-NC-regels.** Bij elke bewerking schrijft de postprocessor van de Fanuc-familie de absolute modus, de nulpuntverschuiving, freesradiuscorrectie uit, lengtecorrectie geannuleerd en vaste cycli geannuleerd, daarna de gereedschapswissel en de lengtecorrectie. Zowel de Fanuc- als de Haas-postprocessor geeft het XY-vlak op.
- **Eenheden.** De instelling **Program units** van het document kiest millimeters of inches voor de weergave en het geposte programma. Het machinebestand kiest dit niet. De Fanuc- en Haas-postprocessors schrijven G21 (millimeter) of G20 (inch) in een eigen NC-regel vóór elke beweging. De Carvera-postprocessor weigert een document in inches, omdat de firmware ervan alleen millimeters accepteert. Controleer de eerste NC-regel aan de hand van de eenheden die uw besturing verwacht.
- **Uitvoer met helling.** De Fanuc-postprocessor activeert zijn modus voor het gereedschapscentrumpunt (G43.4) wanneer de baan het gereedschap onder een helling zet. De tussenstroom is zo gespecificeerd dat een postprocessor die de machine prismatisch houdt, een record met helling weigert in plaats van het anders te interpreteren ([de specificatie van de stroom](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Zie [Machinetypen](@/guide/check-and-post/machines.md) en [Meerassige bewerkingen](@/guide/multi-axis/operations-multiaxis.md).
- **Machinebestanden** geven feiten op (slag van de assen, bereik van de spil, gereedschapswisselaar, tappen zonder compensatiehouder, koelvloeistofcodes), en het programma wordt aan de opgegeven feiten getoetst. Een machinebestand is geen garantie dat een echte machine veilig is: controleer de getallen ervan aan de hand van de handleiding. Hoe u een nieuwe machine documenteert, staat in de [handleiding voor het toevoegen van machines](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

De uitvoer van de postprocessor is altijd een eerste versie. Lees het eerste programma regel voor regel na aan de hand van de handleiding van uw besturing voordat u het uitvoert. Zie [Posten](@/guide/check-and-post/posting.md).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
