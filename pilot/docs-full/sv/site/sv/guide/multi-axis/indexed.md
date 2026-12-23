+++
title = "Indexerad bearbetning: 3+1 och 3+2"
description = "Vrid rotationsaxeln till en fast vinkel och skär sedan med vanliga 3-axliga operationer."
weight = 2
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Vid indexerad bearbetning står rotationsaxlarna stilla medan verktyget skär. Verktyget eller detaljen hålls i en och samma orientering under hela operationen, så själva skärningen är vanlig 3-axlig bearbetning. Använd det för flera ytor på en detalj i en uppställning, för att komma åt en vinklad yta och för kortare verktyg vid djupa geometrielement.

CamCraft har ett enda reglage för båda typerna: gruppen **Tilted plane (3+2)** i en plan operation. Det är inte ett separat maskinläge.

## Så här ställer du in det

1. Montera en maskinfil med den rotationsaxel du behöver (se [listan över medföljande filer](@/guide/multi-axis/_index.md)).
2. Lägg till en plan operation. Följande godtar lutningen: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer och Circular. Borrning, 3D-operationerna och de fleraxliga operationerna, svarvning, Trochoidal Slot, Probe och Plasma har ingen sådan.
3. Markera **Tilted plane (3+2)** i operationens egenskaper. Ställ in **Tool axis A** och **Tool axis B** (grader) och **Plane origin** X, Y och Z (den punkt där skärplanet är förankrat, i globala mm). A är begränsad till -90..90 och B till -180..180 när kommandot skapas; allt annat avvisas. C överlåts åt maskinen.
4. Varje rörelse i operationen håller denna enda orientering. Operationens val, offsetvärden och begränsningar tolkas i det lutade planet, med planets egna X och Y.

Varje operation har sin egen lutning, så en uppställning kan innehålla flera indexeringar: ställ in en annan lutning för varje operation. Att ändra lutningen är en vanlig parameterändring som kan ångras.

**3+1** är en lutning med A inställd och B på noll på en maskin med ett A-bord (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** ställer in både A och B på en maskin med två rotationsaxlar (`tilthead.mch`).

## Arbetsoffseten vid varje indexering

På en maskin med ett roterande bord placeras arbetsoffseten i uppställningens koordinatram, och den indexerade postprocessningen vrider bordet kring rotationsaxelns centrumlinje. `tormach.cps` och `haas.cps` skriver sin lutade verktygsbana i den indexerade koordinatramen, så arbetsoffsetens Y0 och Z0 måste ligga på A-axelns centrumlinje; båda anger detta i en anmärkning vid den första indexeringen. Kontrollen av svängutrymmet vid indexering gör samma antagande: koordinatsystemets (WCS) origo ligger på rotationsaxelns linje. En uppställning vars WCS-origo ligger någon annanstans (en första sida med arbetsnollpunkten på detaljämnets ovansida) anger hur långt origo ligger från vridpunkten, och kontrollen mäter därifrån ([Svängutrymme vid indexering](@/guide/multi-axis/checks.md#index-swing)).

Hur en indexering postas beror på postprocessorn:

- `tormach.cps` skriver A ensamt, som `G0 A..` efter en återdragning till maskinens säkra Z, i början av en sektion. På en indexerad yta skriver den inget A-ord på en skärande rörelse. Den avvisar en lutning i B eller C, ett A utanför det angivna rörelseområdet, en cirkelbåge under en lutning (en lutad bana består av kordor), en annan rörelse än en rak `G0` / `G1` som vrider A samt en lutning på en maskin som saknar A kring X. Ett A som vrids inuti en operation skrivs i `G93` (se [Kontinuerlig 4-axlig bearbetning](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` skriver A på samma sätt, som `G53 G0 Z` till maskinens säkra Z och därefter `G0 A..` ensamt, i början av en sektion, med `M11` före och `M10` efter när alternativet **Use rotary brake codes** är på. Den vrider tillbaka A till 0 i slutet av programmet. Den avvisar en lutning i B eller C, ett A utanför det angivna rörelseområdet, en cirkelbåge, en fast cykel eller en sondrörelse på ett indexerat A eller som vrider A, ett A som vrids inuti en operation på en maskin som inte anger någon matningshastighet för A, samt en lutning på en maskin som saknar A kring X. Ett A som vrids inuti en operation skrivs i `G93` (se [Kontinuerlig 4-axlig bearbetning](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` och `doosan-dnm.cps` med `machine.rtcp` satt till true aktiverar `G43.4` och skriver vinklarna (se [Maskiner, kinematik och TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` stöder indexerad AC-bearbetning på en maskin med bord-bord och uppmätta pivotdata. Den avvisar simultan rörelse i rotationsaxlarna. Använd exemplets vaggbord först efter att du har ersatt dess påhittade mått med uppmätta värden.
- Övriga postprocessorer avvisar lutningen.

## En DXF i en 3+2-uppställning

När en andra uppställning tar med detaljämnet från modellen och vrider det med en detaljinriktning (till exempel A -90), står detaljämnets gamla ovansida på sidan. `import_dxf` in i den uppställningen lägger profilen på uppställningens eget övre plan: höjden är det högsta Z-värdet för det vridna detaljämnet i uppställningens koordinatsystem, vilket är den ovansida på detaljämnet som `get_job` visar. Planet måste ligga plant i uppställningens koordinatsystem, så vridningen sker endast kring Z. Origo i XY och vridningen kring Z är de som detaljämnet hade före inriktningen, så inriktningen flyttar inte profilen. Ett modellerat detaljämne som lutar utan att någon inriktning förklarar lutningen, och ett detaljämne utan ändlig ovansida, avvisas, och de anges vid namn i meddelandet. `import_svg`, `insert_text` och `insert_outline_text` anger samma orsak när detaljämnet saknar plan ovansida. Ett upprätt detaljämne och varje vanlig 3-axlig uppställning behåller sin placering.

## Vad som kontrolleras

- Maskinkontrollen vid postning: en lutning på en maskin som inte anger någon lutningsbar rotationsaxel, en vinkel utanför en rotationsaxels rörelseområde och en ställning som maskinens enda rotationsaxel inte kan nå anges var och en vid namn och blockerar postningen.
- Verktygskompensering i styrsystemet fungerar inte med en lutad 2D-kontur: välj **In computer**.
- Verktygets skaft och verktygshållaren mot detaljen och fixturerna längs lutade rörelser.
- Svängningen vid indexering: se [Kontroller](@/guide/multi-axis/checks.md).

![Osäkert exempel på indexerad planskärning i CamCraft med varningar för överskärning över ett rektangulärt arbetsstycke](../../../images/guide/op-indexed-3plus2.png)

**Osäkert exempel. Posta inte och bearbeta inte.** Skärmbilden visar en tidigare bana för `Indexed Face1` i `examples/guide-multiaxis.camproj`. Den visar **30 varningar för överskärning** där fräsen tränger in i den skyddade slutbearbetningsytan och **1 varning för för låg första förflyttning**. Efter ett verktygsbyte kan den första förflyttningen korsa vilken del som helst av detaljämnet. På skärmbilden ligger det högsta hörnet 11.114 mm från planets origo längs den lutade verktygsaxeln, och frigångsplanets höjd är bara 10 mm längs den axeln.

Den sparade operationen ställer nu in frigångsplanets höjd på 34 mm och Top Z på 30 mm, med ett skärdjup på 1.5 mm. I operationens höjdreferens ligger detaljämnets högsta hörn på 31.114 mm. Det första skäret tar bort högst 1.114 mm av detaljämnet, och frigångsplanet ligger ovanför det hörnet. Den omgenererade banan har fortfarande **51 varningar för överskärning** där den korsar den skyddade slutbearbetningsytan. Postningen avvisar projektet så länge dessa varningar finns kvar.

För en uppställning som ska bearbetas ska frigångsplanets höjd ställas in ovanför detaljämnet och alla fixturer. Rikta in det lutade planet och dess origo mot den avsedda ytan, och korrigera sedan skärdjupet och skärbegränsningen så att fräsen går fri från den skyddade färdigbearbetade modellen. Generera om verktygsbanan och kontrollera att det inte finns några varningar för överskärning eller kollision innan du postar eller bearbetar. Ett program med ställda axlar som materialsimuleringen rapporterar som "not judged" (inte bedömt) har inte klarat någon säkerhetskontroll. Se [Kontroller](@/guide/multi-axis/checks.md).

## Recept: ett block med tre sidor, 3+1

På en maskin med ett A-bord (till exempel filen för Tormach microARC 4).

1. Kläm fast blocket på rundmatningsbordet och placera arbetsoffsetet på dess centrumlinje.
2. Op 1: 2D-fickfräsning eller planskärning på ovansidan, ingen lutning (A0).
3. Op 2: kopiera den, markera **Tilted plane (3+2)**, A = 90, B = 0, och ställ in planets origo på punkten på den ytan.
4. Op 3: samma sak med A = -90.
5. Kör varje operation och därefter Post.

På ett bord med en enda A-axel når det här reglaget för lutat plan A-vinklar från -90 till 90 grader. För att nå den motsatta ytan använder du en andra uppställning med detaljinriktningen **Flip over X**. Använd plana operationer utan lutat plan i den inriktade uppställningen; att kombinera uppställningens inriktning med ett lutat plan avvisas.

## Recept: ett vinklat hål, 3+2

CamCrafts borroperation Drill har ingen lutning, så ett hål som inte är lodrätt skärs som en cirkel: på en maskin med lutningsbart huvud lägger du till en operation av typen **Circular** (en cirkulär ficka kring ett angivet centrum och med angiven radie), markerar **Tilted plane (3+2)**, ställer in A och B så att verktygsaxeln går längs hålet, ställer in planets origo på hålets ingångspunkt och ställer in djupet. En borrcykel med lutad verktygsaxel är inte implementerad.

## Inte implementerat

- Lutade borrcykler.
- Bedömning av ett lutat program i materialsimuleringen: ett program med ställda axlar rapporteras uttryckligen som "not judged" (inte bedömt) i stället för att bedömas som om verktyget stod lodrätt. Kontrollerna av räckvidd och skaft ovan körs fortfarande.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
