+++
title = "Egenheter hos postprocessor och maskin"
description = "Startblocket, enheter, utdata för verktygets centrumpunkt och kontroll av det första programmet på en ny maskin."
weight = 8
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Principerna

**En postprocessor är en dialekt.** Samma verktygsbana skrivs olika för olika styrsystem: hur ett verktygsbyte anropas, hur en fast cykel skrivs och vilka ord ett styrsystem accepterar på en rad.

**Ett säkert startblock.** Ett program bör inte vara beroende av vad det föregående lämnade efter sig. Det första blocket anger lägena uttryckligen: absolut positionering (G90), fräsradiekompensering av (G40), verktygslängdkompensering avbruten (G49), fasta cykler avbrutna (G80), nollpunktsförskjutningen (G54 och dess släktingar) och planet. Därefter verktygsbytet och längdoffseten.

**Tum eller millimeter.** Ett styrsystem som det senaste programmet lämnade i tum läser millimetervärden som tum, ett fel på 25 gånger. Enheten anges med G20 (tum) eller G21 (millimeter), i ett eget block före all rörelse, enligt RS-274.

**Verktygets centrumpunkt (TCP) eller inte.** På en maskin med lutningsbara axlar kan styrsystemet antingen hålla verktygsspetsen i den programmerade punkten medan axlarna lutar (TCP, även kallat RTCP eller TCPM, med ett ord som G43.4), eller så kan programmet skrivas i form av axlarnas positioner. En treaxlig maskin har ingetdera.

**Det första programmet på en ny maskin.** Kör först ett tomskär. Kontrollera enheterna, värdena för nollpunktsförskjutning och verktygslängd mot det som finns lagrat i maskinen, spindelns rotationsriktning och hur maskinen hanterar ett verktygsbyte. Gå sedan vidare till [provkörning](@/guide/fundamentals/proving-out.md).

## Vad CamCraft gör

- **Inbyggda postprocessorer** är skript. Exempel är Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera och Fanuc Lathe. Du kan också läsa in egna. Uppställningen väljer sin postprocessor och maskin; se [Uppställningar](@/guide/set-up/setups.md) och [Maskintyper](@/guide/check-and-post/machines.md).
- **Startblock.** Vid varje operation skriver postprocessorn i Fanuc-familjen absolut läge, nollpunktsförskjutningen, fräsradiekompensering av, längdoffset avbruten och fasta cykler avbrutna, därefter verktygsbytet och längdoffseten. Både Fanuc- och Haas-postprocessorn anger XY-planet.
- **Enheter.** Dokumentets inställning **Program units** väljer millimeter eller tum för visningen och det postprocessade programmet. Maskinfilen väljer inte detta. Fanuc- och Haas-postprocessorerna skriver G21 (millimeter) eller G20 (tum) i ett eget block före all rörelse. Carvera-postprocessorn avvisar ett dokument i tum eftersom dess fasta programvara bara accepterar millimeter. Kontrollera det första blocket mot de enheter som ditt styrsystem förväntar sig.
- **Utdata för lutningsbara axlar.** Fanuc-postprocessorn aktiverar sitt läge för verktygets centrumpunkt (G43.4) när verktygsbanan lutar verktyget. Mellanströmmen är specificerad så att en postprocessor som håller maskinen prismatisk avvisar en lutad datapost i stället för att omtolka den ([specifikationen för strömmen](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Se [Maskintyper](@/guide/check-and-post/machines.md) och [Fleraxliga operationer](@/guide/multi-axis/operations-multiaxis.md).
- **Maskinfiler** anger fakta (axlarnas rörelseområde, spindelns varvtalsområde, verktygsväxlare, synkroniserad gängning, koder för kylmedel), och programmet kontrolleras mot de angivna uppgifterna. En maskinfil är ingen garanti för att en verklig maskin är säker: kontrollera dess värden mot handboken. Hur man dokumenterar en ny maskin beskrivs i [guiden för att lägga till en maskin](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Utdata från postprocessorn är alltid ett första utkast. Läs det första programmet rad för rad mot handboken för ditt styrsystem innan du kör det. Se [Postprocessning](@/guide/check-and-post/posting.md).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
