+++
title = "Spånevakuering och kylmedel"
description = "Att få ut spånor ur djupa skär, och de kylmedelsinställningar som CamCraft skriver."
weight = 5
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Principerna

**Spånorna måste lämna skäret.** En spåna som blir kvar i en djup ficka eller ett djupt spår skärs en gång till. Det värmer upp eggen, repar ytan och kan få verktyget att fastna. Risken ökar med djupet, med smala spår (där spånorna inte har någonstans att ta vägen) och med kletiga material.

**Djupa fickor och spår.** Skär i steg med begränsat djup i stället för med hela skärlängden. I ett spår kan spånorna bara komma ut genom spånkanalen, så använd ett lättare skär, ett mindre skärdjup eller ett verktyg med färre skär.

**Stickborrning.** I ett djupt hål går borren tillbaka, delvis eller helt, mellan sticken så att spånorna förs bort och kylmedlet kan nå spetsen. Ett hål som är djupare än några diametrar kräver vanligtvis detta.

**Luft, dimma eller flödkylning.** Flödkylning med kylmedel kyler och spolar bort spånor och passar för stål och djupa skär. Dimkylning är lättare. En luftstråle blåser bort spånor och undviker den termiska chock som intermittent kylmedel ger på hårdmetall, ett vanligt val för aluminium och plast. Kylmedel genom verktyget för fram vätska till spetsen i ett djupt hål.

## Vad CamCraft gör

- **Stickborrning.** **Cycle** i borroperationen erbjuder **Peck** för spånbrytning och **Deep peck (full retract)** för fullständig återdragning mellan sticken, tillsammans med cykler för borrning, gängning och urborrning. **Peck depth** anger stegets storlek. **Dwell at bottom** gäller för cykler som stöder det.
- **Stepdown** begränsar djupet per nivå i fickor och spår.
- **Coolant** väljs för varje operation: **Off**, **Flood**, **Mist**, **Air** eller **Through tool**. Postprocessorn slår på maskinens egen kod för operationen. **Air** är en luftstråle som blåser bort spånor utan vätska. Ett val som maskinen inte anger någon kod för, till exempel luft på en maskin utan någon post för luft, eller kylmedel genom verktyget på en maskin som saknar det, blockerar postningen och namnges, i stället för att skrivas som en gissning. Kylmedelslägena deklareras av maskinfilen; se [Maskintyper](@/guide/check-and-post/machines.md). En maskin vars enda kylmedel är luft startar nya operationer med **Air**.
- **Standardvärdet kommer från maskinen.** En ny operation börjar med det kylmedel som dess maskinfil anger som standard. Fräsarna Grbl, grblHAL, TinyG och Sienci AltMill startar nya operationer med **Off**: de flesta hobbyfräsar har ingen flödkylning, och deras M8-stift är ofta inte inkopplat eller driver något annat. Flood och Mist kan fortfarande väljas för en fräs som har dem. En maskinfil som inte anger någon standard startar nya operationer med **Flood**, eller med sitt första kylmedel om den inte anger någon flödkylning. En operation behåller det kylmedel som den har sparat, så ett befintligt dokument postas som förut.
- **Ett dokument har sin egen kopia av maskinen.** Ett dokument som sparades innan detta standardvärde fanns startar fortfarande nya operationer med **Flood**. Välj maskinen igen i maskinväljaren för att få dess standardvärde.

CamCraft modellerar inte spånor och kan därför inte tala om för dig att ett spår kommer att packas igen. Följ det första skäret noga.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
