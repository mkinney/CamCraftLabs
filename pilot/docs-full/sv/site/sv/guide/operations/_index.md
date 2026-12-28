+++
title = "Operationer"
description = "Operationstyperna, deras inställningsflikar och generering av verktygsbanor."
sort_by = "weight"
weight = 3
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

En operation är ett bearbetningssteg: ett verktyg, ett område att skära och hur det ska skäras. Menyfliksområdet visar de operationsgrupper som den monterade maskinen kan köra, så ett fräsdokument har inga operationer för svarvning och ett svarvdokument ingen 3D-fräsning. En fleroperationssvarv (en svarv med drivna verktyg) visar båda.

## Operationstyper

| Grupp | Operationer |
|---|---|
| 2D-fräsning | Planfräsning, Kontur, Ficka, Spår, Spår med trochoidfräsförfarande, Spår med underskärning, Trace, Adaptiv, Offset, Gravering, V-Carve, Fas, Cirkulär, Gänga |
| 3D-fräsning | 3D-ficka, 3D-färdigbearbetning, Avgradning |
| Borrning | Borra, Urborrning, Sond |
| Fleraxlig bearbetning | 5-axlig kontur, 5-axlig parallell, Swarf, Avanc. swarf, Kontur med rotationsaxel, Parallell med rotationsaxel, Offset med rotationsaxel, Flow med rotationsaxel, Styrd med rotationsaxel, Fleraxlig grovbearbetning, 5-axlig flow, Fleraxlig kontur, Fleraxlig avgradning |
| Svarvning | Planskärning, Grovbearbetning av profil, Färdigbearbetning av profil, Grovbearbetning av spår, Färdigbearbetning av spår, Detaljavstickning, Gängning, Fas, Kona, Flera stick, Form, Urborrning |
| Plasma | Plasmaprofil, Körnslag |
| Trådgnistning | Trådkontur |
| Sänkgnistning | Sänkgnistning, Sidgnistning |
| Vattenskärning | Vattenskärningsprofil |
| Laser | Laserprofil |

Varje typ av 3D-fräsning har ett eget avsnitt, med inställningar, standardvärden och vanliga avvisningar, i [3D-fräsoperationer (fräsning)](@/guide/operations/operations-3d.md).

Vissa typer har flera strategier. 3D-typerna omfattar adaptiv grovbearbetning per nivå, waterline, parallell, scallop, radiell, spiralformad, morph, flow, pencil och färdigbearbetning för branta/flacka ytor. Borra omfattar cyklerna spot, borrning, stickborrning, djuphålsborrning, gängning med gängtapp och urborrning, och **Detect holes** hittar hålen i modellen åt dig. Operationer för fräsning kan också indexeras (3+2) till ett lutat plan på en maskin som är lutningsbar.

Varje typ av 2D-fräsning och håloperation har ett eget avsnitt, med inställningar, standardvärden och vanliga avvisningar, i [2D-fräsoperationer (fräsning)](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Inställningsflikarna

En operations sida grupperar inställningarna på flikar. En typ visar bara de flikar som den har inställningar för. 2D-kontur är undantaget: dess sida är en enda kolumn med hopfällbara grupper med ett statusfält överst (se [2D-kontur](@/guide/operations/operations-2d.md#2d-contour)).

Flikarna är:

- **Geometry:** verktyget och vad som ska skäras. Välj ytor, kanter eller slingor i vyporten och ställ sedan in inneslutning, offset, förlängning och extra eller öppna begränsningar där typen har ett område. Med **Source** inställt på Selection visas knappen **Align WCS (3-2-1)** endast för typer som tar val av referenspunkter (en plan yta, en rak kantkedja och ett hörn eller en urborrning). Flow med rotationsaxel, Styrd med rotationsaxel, Fleraxlig kontur, Trådkontur, Sänkgnistning och Sidgnistning vid sänkgnistning tar inga sådana val, så de visar ingen knapp.
- **Heights:** höjderna för frigångsplan, återdragning, överkant och underkant, och varifrån var och en mäts.
- **Passes:** sidosteg, skärdjup, bearbetningstillägg och typens egna strategiinställningar.
- **Lead in / Lead out:** hur verktyget går in, förflyttar sig mellan nivåer och lämnar ingreppet, samt förbindelserna mellan skärstråken.
- **Feeds:** spindelvarvtal och matningshastigheter.
- **Machine:** endast på de få typer som styr en egen maskinfunktion.

Ändringar på en sida är väntande tills du klickar på **Apply** eller {{ <icon name="act-generate" /> }} **Generate**. **Close** och ett byte till en annan sida tillämpar dem också; **Discard edits** i sidans meny för fler alternativ förkastar dem. Tillämpade ändringar kan ångras med Ctrl+Z (Cmd+Z på macOS).

Varje typ av svarvning har ett eget avsnitt, med inställningar, standardvärden och vanliga avvisningar, i [Operationer för svarvning](@/guide/operations/operations-turning.md).

## Vad ett klick väljer

**Pick**-knappar har en svag markeringston när de är inaktiva. En aktiverad knapp har full markeringsfärg och en kontur. Detta visar det aktiva valmålet. Håll pekaren över en vald yta, kant eller ett valt hörn i vyporten för att markera dess rad på fliken Geometry.

Varje sida som tar ett val från vyporten (operationsgeometri, begränsningar, uppriktning av uppställningen, fixturkopplingar, arbetsstyckets origo) följer samma regel:

- **En yta är hela ytan.** Ett klick var som helst på en plan yta, eller på en slät krökt vägg, väljer hela ytan, aldrig en av de trianglar som modellen ritas med.
- **Ett klick väljer en yta; ett dubbelklick väljer de tangerande ytorna.** Ett vanligt klick väljer den enda yta som ligger under markören. Ett dubbelklick lägger till de ytor som fortsätter från den utan veck (en avrundning och väggarna den förbinder), i samma ångringssteg som det första klicket. Tipset för ytläget säger det: "Click: one face · Double-click: tangent faces" (klick: en yta, dubbelklick: tangerande ytor). En rutmarkering tar ett objekt för varje plan eller krökt yta. **Do not touch** följer samma regel: ett klick skyddar en yta, och ett dubbelklick skyddar det tangerande bandet.
- **En kant är en verklig modellkant:** där två ytor möts i ett veck, eller den öppna randen på en ytkropp. Linjerna mellan trianglarna inom en yta, eller runt en slät vägg, kan aldrig väljas.
- **En punkt är ett hörn** där modellkanter möts, eller änden på en öppen kant. Ett vertex inne i en yta eller längs en rund kant är inte en punkt.
- **Bara det du kan se.** Ett klick tar den yta som ligger främst, och en kant eller ett hörn bara när det syns där. Inget bakom detaljen väljs genom den; vrid vyn för att komma åt det.
- **Bara det som sidan frågar efter.** Nära en geometrisk detalj vinner ett hörn över en kant och en kant över en yta, men bara bland de typer som sidan tar emot: ett plan väljs via en yta, så valet fäster aldrig vid en kant.

Kantläget väljer ytan mellan kanterna när ingen kant ligger under markören; Alt+klick (Option+klick på macOS) väljer ett enskilt kantsegment i stället för hela kedjan. Samma regel gäller för val som en AI-agent gör via MCP med geometrielementets id: ett id som ett klick inte hade kunnat välja avvisas, och meddelandet anger vilket id det gäller.

## Ordning

Operationerna postas i den ordning som strukturträdet listar dem. Vilken ordning du bör välja, och varför, beskrivs i [Operationernas ordningsföljd](@/guide/check-and-post/order-of-operations.md).

## Skärrecept

Ett skärrecept sparar inställningarna för en operation som skar bra, så att du kan använda dem igen på annan geometri. Det innehåller operationens typ, dess verktyg, varje parameter (djup, skärdjup, matningar, hållbryggor, in- och utkörningar, ramper) och det gällande arbetsstyckesmaterialet. Recepten sparas i ditt eget receptbibliotek, inte i dokumentet.

- **Spara:** högerklicka på en operation i strukturträdet och välj **Save as Cut Recipe**. Skriv ett **Recipe name** och klicka på **Save**. Om namnet redan finns i biblioteket får du en fråga innan det receptet ersätts.
- **Tillämpa:** högerklicka på raden **Operations** och välj **Apply Cut Recipe…**. Välj ett recept och klicka sedan på **Apply to Current Pick** för att lägga till operationen på den modell eller geometri som du valde innan du öppnade listan, eller på **Apply to Stock**. Den nya operationen är ett enda ångringssteg och genereras inte förrän du genererar den.

Ett recept avvisas, med ett meddelande som anger receptets namn, när dess verktyg inte längre finns i dokumentet, eller när dess material inte är det gällande materialet; alla kontroller av en ny operation gäller också. Via MCP gör `save_cut_recipe`, `list_cut_recipes` och `apply_cut_recipe` samma sak. I det öppna fönstret väntar en agents `save_cut_recipe`, `rename_cut_recipe` eller `delete_cut_recipe` på att du tillåter att filen skrivs.

Det här receptet är inte samma sak som skärdata för ett vattenskärnings- eller laserverktyg (per material och tjocklek) på sidan [Maskiner](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generering

{{ <icon name="act-generate" /> }} **Generate** beräknar verktygsbanan och kontrollerar den. En operation kan vara i ett av tre tillstånd (visas med dess ikon i strukturträdet):

- {{ <icon name="badge-never" /> }} **Never generated:** den har aldrig genererats.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** något som den beror på (modellen, detaljämnet, verktyget, arbetsoffseten eller dess egna inställningar) har ändrats sedan den genererades. Generera den igen.
- {{ <icon name="badge-ok" /> }} **Up to date:** den cachade verktygsbanan stämmer med sina indata.

I skrivbordsappen genereras en verktygsbana i bakgrunden. Medan den körs visar ett kort högst upp i mitten av vyporten **Generering** med operationens namn, "(2 of 5)" när fler operationer väntar på sin tur, antalet sekunder den har körts, en förloppsindikator och knappen **Cancel generation**. Kortet försvinner när verktygsbanan är klar, när genereringen avvisas (orsaken finns kvar i kortet **Issues**) eller när du avbryter. Cancel behåller den gamla verktygsbanan och tar bort de väntande operationerna ur genereringskön.

Fönstret kan användas under tiden: du kan vrida vyn, markera och redigera. Om du redigerar, ångrar eller tar bort operationen medan den genereras förkastas dess resultat, och ett meddelande ber dig generera den igen, så att ett gammalt resultat aldrig skriver över nyare inställningar. **Regenerate all stale** använder samma bakgrundsprocess och förloppskort. Hela omgången införs som ett enda steg som kan ångras. **Cancel generation** stoppar omgången utan att ersätta de gamla verktygsbanorna. En enskild Generate som du startar under tiden väntar tills omgången är klar.

När CamCraft inte kan beräkna en säker bana för någon del av en operation {{ <icon name="badge-warning" /> }} får du inte en ofullständig eller gissad bana: genereringen stoppas med ett meddelande som anger vilken inställning eller geometri som är fel. Rörelser som kontrollerna flaggar som osäkra markeras i vyporten, och ett meddelande som anger en plats kan klickas för att rama in den.

### Misslyckat tillstånd, förlopp och Cancel

En avvisad generering ger ett fjärde tillstånd, **Failed**: operationen lagrar orsaken och platsen, visar orsaken där den visar operationens tillstånd och postas aldrig. Se [Att tolka en avvisning](@/guide/reference/refusals.md) för vad som tar bort tillståndet.

Medan ett jobb körs visar operationssidan och förloppskortet hur långt det har kommit. En 3D-operation visar ett procenttal, eller "step 7" (steg) när bara steg räknas. En 2D-operation visar inget procenttal: kortet högst upp i vyn visar operationen, antalet sekunder den har körts och en tom förloppsindikator, och statusraden på operationssidan visar bara "Generating" (genererar). Indikatorn fylls, och ett procenttal visas, bara när generatorn känner till sin totala omfattning. Procenttalet går aldrig bakåt, och det visar 100 % först när verktygsbanan är klar.

**Cancel generation** i överlägget stoppar bakgrundsprocessen vid dess nästa kontrollpunkt. Ett avbrutet jobb skriver ingen verktygsbana och ingen historikpost, så en operation som aldrig har genererats förblir ogenererad, och en gammal verktygsbana behåller sin egen status, aktuell eller inaktuell. Cancel rensar även de jobb som väntar i kön och en Regenerate All-omgång. En 2D-generator stoppas bara vid sina två kontrollpunkter: om du avbryter efter den andra förkastas resultatet, men beräkningen kan slutföras i bakgrunden. Öppna problem för en operation, även en misslyckad, visas också på [kortet Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Kontroll

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} när de är dolda) visar alla cachade verktygsbanor på en gång.
- {{ <icon name="act-simulate" /> }} **Simulate** spelar upp programmet mot detaljämnet. Uppspelningskortet längst ned i vyn har bakåt, spela upp eller paus och framåt, en tidslinje med ett namngivet segment för varje operation, tiden, hastigheten och **Stop**, som avslutar simuleringen. Klicka eller dra på tidslinjen för att flytta uppspelningspositionen; klicka på en operations namn för att gå till dess början. Håll muspekaren över en operations avsnitt av tidslinjen för att läsa dess namn, dess tid samt dess start och slut. Tiderna för alla operationer summeras till den totala tiden. Tidslinjen räknar inte med verktygsbyten, pauser eller byten av uppställning. Detta är simuleringstider: de använder maskinens hastigheter, och snabbmatningen till en operation räknas in i den operationen. De skiljer sig från uppskattningarna i verktygslistan, på operationssidan, i uppställningsbladet och i MCP, som räknar varje operations egen verktygsbana med en snabbmatning på 100 mm/s och lägger till 20 s för varje verktygsbyte. I ett fönster som är för lågt för kortet finns Pause och Stop kvar i en liten remsa längst ned till höger i vyn. **Next op** (Page Down) och **Previous op** (Page Up) pausar uppspelningen i början av en operation, med det detaljämne som de tidigare operationerna lämnar kvar. Avläsningen anger operationen och verktyget som skär, med dess T-nummer. Ett tunt märke på tidslinjen visar varje verktygsbyte, och infotexten för varje segment anger operationens T-nummer. När fönstret är för lågt för uppspelningsreglagen behåller en liten remsa längst ned till höger i vyn **Pause** (eller **Play**) och **Stop**, så att du alltid kan stoppa uppspelningen.
- {{ <icon name="tree-stock" /> }} **Deviate** jämför det bearbetade detaljämnet med modellen och färgar de ställen där material finns kvar eller där programmet har skurit in i detaljen. **Frame rest** och **Frame gouge** flyttar vyn till det värsta stället av respektive slag.

De fleraxliga typerna, sond, plasmaprofil, vattenskärningsprofil, laserprofil och EDM-typerna (trådkontur, sänkgnistning, sidosänkgnistning) har var sin referens, med inställningar, standardvärden och vanliga avvisningar: [Fleraxliga operationer](@/guide/multi-axis/operations-multiaxis.md), [Mätning med sond](@/guide/operations/operations-probing.md), [Plasmaskärning](@/guide/operations/operations-plasma.md), [Vattenskärning](@/guide/operations/operations-waterjet.md), [Laserskärning](@/guide/operations/operations-laser.md) och [Trådgnist och sänkgnist](@/guide/operations/operations-edm.md).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
