+++
title = "Första körningen"
description = "Fönstret, menyfliksområdet och en första verktygsbana."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Prova först i webbläsaren

När den här webbplatsens utgåva har en webbläsarversion öppnar [CamCraft i webbläsaren](@/app.md) den utan att något behöver installeras (det krävs en webbläsare med WebGL2: en aktuell version av Chrome, Firefox, Edge eller Safari), så att du kan se dig om i fönstret som beskrivs nedan. Om utgåvan inte har någon webbläsarversion står det på den sidan, och förstasidan anger vilket som gäller. Webbläsarversionen öppnar en modell eller ett projekt med webbläsarens filväljare. Save och Save As laddar ned projektet. Post laddar ned programmet när Output är inställt på ett enda sammanslaget program; en fil för varje operation avvisas. Uppställningsbladet, verktygslistan, STL-filen för det bearbetade detaljämnet och exporten av verktygsbiblioteket laddas också ned som filer. Filkommandon som kräver en mapp eller en väljare som webbläsaren ännu inte har (senaste filer, temafiler, fixturfiler och fixturbiblioteket samt några exporter såsom Agie-inspektionsfilen, profil-DXF och filer för verktygshållare) är nedtonade, eller avvisas med orsaken angiven på statusraden. För skarpt arbete ska du installera en [skrivbordsversion](@/guide/getting-started/install.md).

## Fönstret

Kortkommandon på den här sidan skrivs med Ctrl. På macOS trycker du på Cmd i stället (Cmd+N, Cmd+O och så vidare): CamCraft binder dem till kommandotangenten där.

- **Programfältet** är den mörka remsan allra högst upp. Till vänster finns namnet CamCraft och menyerna **File**, **Edit**, **View**, **Operations**, **Window** och **Help**; därefter snabbåtgärderna **Save**, **Undo** och **Redo**, knappen **Home** (startsidan, se nedan) och en flik för det öppna dokumentet med en stängningsknapp. Till höger finns **Donate**, **Feedback**, **Help** och **Settings**. Varje meny byggs från samma kommandotabell som menyfliksområdet, så att ett kommando finns på endast en meny, och en rad som öppnar en dialogruta slutar med "…". **Operations** listar Setups, Stock och Origin, en undermeny för varje operationsavsnitt, Generate samt Simulate, Paths och Deviate. **View** har undermenyn **Panels** (visa eller dölj rutorna för utforskaren, egenskaper, maskiner och AI Chat, paneluppställningar, återställ layouten) och undermenyn **Theme** (temana, **Browse…** och lägena för färgseende). När fönstret är för smalt flyttas de menyer som inte får plats in bakom menyn **More**.
- **Menyfliksområdet** är ett kort under programfältet. Dess flikar följer arbetets ordning: **Setup**, en flik för varje operationsavsnitt som maskinen kan köra, **Simulate** och **Post**. En maskin för fräsning har Setup, 2D, 3D, Drill, Multi-axis, Simulate och Post; en svarv har Setup, Drill, Turn, Simulate och Post. När du öppnar en operation väljs fliken för dess avsnitt. Varje grupp har sitt namn under knapparna (på fliken Setup: File, Setup, Edit och View; på en avsnittsflik: Create, Toolpath, Inspect och Output; på Simulate: Playback, Stock och View; på Post: Output och File). Klicka på en grupps namn för att öppna en meny med alla gruppens kommandon. I ett fönster som är minst 800 punkter högt har knapparna etiketter; i ett lägre fönster visar raden bara ikoner, och varje knapps knappbeskrivning anger dess kommando. I ett smalt fönster blir knapparna smalare, därefter fälls en grupp ihop till en knapp och sedan in i menyn **»** i slutet av raden; inget kommando tas bort. Tangenterna Left och Right flyttar mellan flikarna.
  - **Setup:** gruppen File har {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importera en modell, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (ett projekt, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) och **Save As** (Ctrl+Shift+S). Gruppen för uppställning, Setup, har {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (arbetsoffset) och {{ <icon name="tools" /> }} **Tools**. Gruppen Edit har **Undo** (Ctrl+Z) och **Redo** (Ctrl+Y). Gruppen View har **Panels** och **Theme**. **Panels** visar eller döljer Browser, Properties, Machines och AI Chat. **Panel setups...** sparar panelarrangemang; **Reset layout** återställer standardlayouten.
  - **Maskinläget** (fräsning, svarvning, frässvarvning) är en knapp till vänster på flikraden. Klicka på den och sedan på en rad för att byta arbetsyta.
  - **Operationsflikarna** beror på maskinläget. För fräsning finns **2D**, **3D**, **Drill** och **Multi-axis**; en svarv har **Turn**. Gruppen Create listar operationerna. Högerklicka på en operation för att fästa den (högst fyra fästa). Gruppen för verktygsbana, Toolpath, har {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) och **Delete**. Inspect har {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) och {{ <icon name="act-frame-all" /> }} **Frame** (F). Output har **Post** (Ctrl+P).
  - En avsnittsflik visar sina operationer på en rad. Om fliken är för smal fälls de sista in bakom knappen **More**, som listar alla. En nedtonad operation anger orsaken i sin knappbeskrivning.
  - **Simulate:** spela upp verktygsbanan med **Simulate**, jämför det bearbetade detaljämnet med **Deviate**, visa **Paths** eller använd **Frame** för att rama in scenen.
  - **Post:** {{ <icon name="act-post" /> }} **Post** skriver programmet; **Save** och **Save As** sparar projektet.
  - **Search commands** är fältet längst till höger på flikraden. Tryck på **S** (när inget textfält har tangentbordsfokus) eller klicka i fältet, skriv en del av ett namn, en flik, en grupp eller en menysökväg och tryck på Enter eller klicka på en rad för att köra kommandot, oavsett vilken flik det finns på. Ett kommando som inte kan köras just nu visas nedtonat.
  - **Fold** fäller ihop menyfliksområdet till flikraden så att vyn får kommandoradens plats; **Open** tar tillbaka den. CamCraft behåller valet till nästa start.
- **Utforskaren** listar dokumentet: {{ <icon name="tree-part" /> }} modeller, {{ <icon name="tree-setup" /> }} uppställningar med deras {{ <icon name="tree-stock" /> }} detaljämne, {{ <icon name="tree-machine" /> }} maskin, {{ <icon name="act-post" /> }} postprocessor, {{ <icon name="tree-fixture" /> }} fixturer och {{ <icon name="tools" /> }} verktyg samt {{ <icon name="tree-op-group" /> }} operationerna.
  - Varje operationsrad har ett statusord: **current**, **never** (inte genererad ännu), **stale**, **review**, **refused** (postprocessorn avvisar den) eller **blocked**. En rad utan anmärkning eller med varning visar sitt ord i slutet av raden; en rad med stale eller review, eller en med varningar, har dessutom ett varningsmärke. En rad med refused eller blocked, eller en rad vars generering misslyckades, har ett felmärke och en knapp "Show ... in Issues" (med operationens namn) i stället för ordet. Knappen öppnar kortet Issues vid operationens rad, där orsaken anges. Texten som visas när du håller pekaren över raden börjar med statusordet och typen av operation och innehåller radens varningar.
  - Rader fälls ihop med sina pilar, och ögat på en rad döljer eller visar den. Alternativknappen på en uppställningsrad gör den till aktiv uppställning. Dra en operation för att ändra programordningen: om du släpper på de översta 30 procenten av en rad placeras den före den raden, och om du släpper på resten placeras den efter.
  - Tangentbordet fungerar i trädet: piltangenterna går genom raderna, Left och Right fäller ihop och fäller ut, Enter öppnar en rad på samma sätt som ett klick, och F2 byter namn på en modellgrupp.
  - Dokumentets verktyg hanteras i fönstret **Tool library** – cellen Tools i menyfliksområdet eller menyn View i den här utforskaren: det listar alla verktyg och öppnar, redigerar och tar bort ett verktyg. Under en uppställning listar **Tools in this setup** de verktyg som uppställningens operationer använder, med deras verktygsnummer.
  - Raden Machine visar **not set** med ett varningsmärke när uppställningen inte har någon maskin; ett klick öppnar maskinsidan.
  - Så länge programmet inte har någon operation visar en ledtext längst ned i utforskaren "Setup first: machine, stock and work zero, then the operations in program order." (Först uppställningen: maskin, detaljämne och arbetsstyckets nollpunkt, sedan operationerna i programordning.)
  - Samma status, antal varningar och antal avvisningar från postprocessorn visas i Properties-bandet, i pillren, på raden i utforskaren och på statusraden. En operation som postprocessorn avvisar visar aldrig "OK" eller "up to date".
- **Egenskapsrutan** visar sidan för det du har markerat. För ett verktyg visar den det verktygets inställningar; bläddring i verktygsbiblioteket sker i det separata fönstret **Tool library** (se [Verktyg](@/guide/set-up/tools.md)).
- **Visningsområdet** visar modellen, detaljämnet, verktygsbanorna och simuleringen. Det är det utrymme som korten för utforskaren och egenskaperna lämnar fritt, och det ritas under dem. Det har inget flikfält.
- **Meddelanden** visas som små notiser längst ned till höger i visningsområdet. Ett vanligt meddelande försvinner efter några sekunder; en avvisning eller en varning ligger kvar tills du stänger den. En avvisad postning och en misslyckad import finns också kvar i kortet **Issues**.
- **Statusremsan** längst ned visar tre etiketter till höger: **enheterna**, **arbetsoffset** som uppställningens postprocessor använder (till exempel G54, eller `preset 1` i en Heidenhain-postprocessor) och **postprocessorn**. Håll pekaren över en etikett för att läsa vad den är. Remsan visar inte antalet operationer. **Regenerate all stale** körs i bakgrunden med ett förloppskort och **Cancel**, och fönstret går fortfarande att använda.

### Kort, hopfällning och piller

Utforskaren, egenskapsrutan och de andra rutorna är kort med rundade hörn, ett litet mellanrum mellan dem och en mjuk skugga. Arbetsytan bygger på SolidCrafts panelvärd: du kan öppna, stänga, fälla ihop, ändra storlek på, stapla och frikoppla ett kort och spara layouten som en paneluppställning (**View > Panels**). Paneluppställningar som sparats av en äldre version konverteras när de läses in. En uppställning som inte kan konverteras avvisas, meddelandet anger uppställningens namn och standardlayouten ligger kvar; inläsningen skriver aldrig om den sparade filen, så en äldre version kan fortfarande läsa den.

Om du fäller ihop ett sidokort ligger det kvar på sin plats som sin rubrikremsa: greppet, titeln med kortets status som text och en expanderingspil, överst i sin kolumn och med samma bredd som det öppna kortet. Resten av kolumnen går till vyn. Ett klick på pilen öppnar kortet igen på samma plats och i samma storlek. Ett klick eller en dragning på en hopfälld remsa varken markerar eller orbiterar i vyn. En hopfällning är ett vytillstånd: den är inget kommando och lägger inte till något i Undo.

### I vyfönstret

- **Display-pillen** längst ned i mitten är vyfönstrets verktygsfält. Den innehåller **Display** och, som standard, vyreglagen: vyerna framifrån, ovanifrån, från höger och isometrisk, orbitering, panorering, zoom och visa allt. Verktygsbanor och omkopplaren för trådmodell finns inte i verktygsfältet som standard. Visa verktygsbanorna med **Paths** i gruppen Inspect i menyfliksområdet, och välj trådmodellsutseendet i Display-menyn under **Display mode**. Du kan lägga tillbaka båda knapparna i verktygsfältet. Högerklicka på verktygsfältet, eller öppna **Settings > Viewport toolbar**, för att lägga till en knapp (andra vyer, projektion, verktygsbanor, trådmodell, Generate, Simulate, Post), ta bort en, flytta en åt vänster eller höger eller återställa standardknapparna. Verktygsfältet rymmer upp till 12 knappar. Valet sparas för dig, inte i projektet. De andra verktygen (Move, Rotate, pick through, Orbit, Pan, Zoom, världsaxlar, projektion) finns i Display-menyn, i gruppen **Tools** överst i menyn. I en smal vy krymper pillen till enbart knappen Display, och dess meny listar verktygsfältets knappar som rader. Den förblir synlig ned till en vy som är 128 punkter bred och 260 punkter hög; under det visar vyn ingen pill och ingen vykompass.
- **Measure features** (en rad i gruppen **Look at** i Display-menyn, tangenten **I** eller **Measure** i Search commands) öppnar panelen **Measure**. Raden är markerad medan verktyget är på; välj den eller tryck på **I** igen för att stänga verktyget. Klicka på en yta, en kant eller en punkt på en detalj, en fixtur eller detaljämnet: ett val läser av dess geometri (en ytas höjd, area och normal, ett håls diameter och djup, en kants längd, en punkts X Y Z), och ett andra val lägger till dX, dY, dZ, det raka avståndet och, för två parallella plana ytor, gapet mellan dem. Avläsningarna anges i den aktiva uppställningens koordinatsystem (WCS, standardvalet) eller i World, och de talar om hur exakt modellens gallernät är. Mätningen ändrar ingenting och lägger inte till något ångringssteg. Över MCP ger `measure` samma avläsningar.
- **Tipsraden** under pillen anger den aktiva inmatningen. I viloläge listar den musåtgärderna. En gest på pekskärm visar tryckning, orbitering med ett finger, panorering med två fingrar och nypzoom. En gest på en precisionsstyrplatta visar panorering och nypzoom. Raden anger också kameraläget medan en dragning pågår.
- **Höjdförklaringen** uppe till vänster listar den öppna operationens höjder, var och en med sin färg och sitt värde. En Z-höjd visas i vyn som ett plan. I en operation med rotationsaxel visas en höjd som är en radie som en genomskinlig cylinder kring rotationsaxeln, och dess värde börjar med "R".
- **Förklaringen för rörelsetyper** uppe till vänster listar de slags rörelser i verktygsbanorna som vyn visar (matning, nedmatning, snabbmatning), var och en med sin banfärg. Den visas när banorna visas och på fliken Simulate. Den lämnar plats åt höjdförklaringen medan gruppen Heights i en operation är öppen, så de två korten står aldrig tillsammans.
- **Riktningspilar** på en bana är små fyllda pilar i en andra färg (blågröna i det mörka vyfönstret). Deras storlek förblir ungefär densamma på alla zoomnivåer, och en lång bana har en pil för en lång matningssträcka.
- **Vykompassen** uppe till höger i vyn har sex axelspetsar. Klicka på en spets för att titta längs den axeln; klicka på den igen för att titta från motsatt sida. **Home** visar hela scenen i bild, och en dragning på kompassen orbiterar vyn. Den isometriska vyn är knappen **Iso** i verktygsfältet. En bildtext under kompassen anger den aktiva nollpunktsförskjutningen och vyn.
- **Standardvyn** tittar från operatörssidan, framifrån och uppifrån (+X, -Y, +Z).
- **WCS page** anger, i hovringstexten för en nedtonad kvartsvarvsknapp, varför den är nedtonad. Raderna Flip X, Flip Y och Flip Z ser ut som knappar.

### Utseende och kontrast

Gränssnittet använder SolidCrafts palett, typsnitten IBM Plex och SolidCrafts kontrastregel: brödtext har en kontrast på minst 4.5:1 och sekundära etiketter minst 3:1 i de inbyggda temana. Fliken för den öppna operationen och de aktiverade primärknapparna använder en mörkare accentfyllning så att deras etiketter uppfyller den regeln. **Donate**-pillen är ett enkelt reglage i programfältet, i fältets egen nyans, så att **Generate** förblir den enda primära åtgärden. Varningar, fel och lyckade resultat behåller sina egna färger. Fönster, dialogrutor och menyer har en hårfin ram, rundare hörn och en skugga, och formulärreglagen (kryssrutor, knappar, rullgardinslistor, sifferfält) är gränssnittsbibliotekets; ett sifferfält som du lämnar utan att skriva något behåller sitt exakta värde.

Håll pekaren över en knapp i menyfliksområdet för att läsa vad den gör. En nedtonad operation anger varför i sin knappbeskrivning, till exempel "No tool yet - add one (Setup > Tools)" (inget verktyg ännu, lägg till ett) eller "No stock yet - set up stock first (Setup > Stock)" (inget detaljämne ännu, ställ först in detaljämnet).

Alla kortkommandon och musgester, för Windows, Linux och macOS, finns på sidan [Tangentbord och mus](@/guide/getting-started/keyboard-and-mouse.md).

### Startsidan

När du startar CamCraft utan att ange någon fil öppnas det projekt igen som var öppet vid den senaste normala avslutningen, om **Reopen the last project at start** är på (Settings > Appearance). Annars visas startsidan i stället för panelerna. Sidan listar dina senaste projekt, med det nyaste först. Klicka på ett projekt för att öppna det. En projektfil som inte längre finns kvar är nedtonad och märkt **(missing)**; håll pekaren över den för att se var den fanns. Sidan har också **Open project…**, **New project** och **Back to the project**.

Knappen **Home** i programfältet visar sidan igen när som helst. Tryck på den igen, eller välj **Back to the project**, för att återgå till ditt dokument. Sidan stängs av sig själv när dokumentet ändras, till exempel när ett projekt öppnas. När du öppnar ett projekt från sidan får du först en fråga om du har osparade ändringar, precis som vid all öppning av projekt. Menyfliksområdet visar versionsnumret när det finns plats.

### Öppna ett exempelprojekt

Ett utgivningspaket levereras med exempelprojekt i en mapp `examples` bredvid programmet. Välj {{ <icon name="file-import" /> }} **Open** i gruppen File på fliken **Setup**, sedan **Open example**, och välj ett projekt. Listan visar projektfilerna (`.cc` och `.camproj`) i den mappen i namnordning. Om mappen inte innehåller några visar posten **No example projects**. Posten saknas när mappen inte finns och i webbläsarversionen. När du öppnar ett exempel får du först en fråga om du har osparade ändringar, precis som vid all öppning av projekt.

### Öppna en fil från kommandoraden

Skrivbordsversionens körbara fil tar emot en fil på kommandoraden:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

En modellfil importeras; en projektfil öppnas. Alternativ kan anges tillsammans med sökvägen. En oläsbar fil, ett okänt filtillägg eller flera filsökvägar ger statusmeddelandet `open refused` och lämnar ett tomt projekt. Se [Kommandoraden](@/guide/automate/cli.md#open-a-file-in-the-window) för vilka filtillägg som stöds och för skillnaden mot verktyget utan grafiskt gränssnitt. Om ett projekt vars länkade modellfil har ändrats sedan den senaste sparningen öppnas utan grafiskt gränssnitt, öppnas projektet ändå: den ändrade filen importeras igen, och öppningen räknas inte som misslyckad.

### Det här ser du när du har öppnat ett dokument

När ett dokument öppnas riktas kameran in på den öppnade detaljen och detaljämnet, så att orbitering sker kring detaljen och inte kring den gamla vyns målpunkt. Tryck på F för att rama in på nytt när som helst. För en svarv lägger vyfönstret spindelaxeln från vänster till höger med tvärsliden uppåt (en svarvfräs, det vill säga en svarv med drivna verktyg, behåller vyn för fräsning). Detta ändrar bara vyn, inte nollpunktsförskjutningen eller det postprocessade programmet.

### Uppdateringsmeddelanden

Skrivbordsappen söker i GitHub Releases vid start, högst en gång per 24 timmar. När den hittar en nyare version visas **Update available: vX.Y.Z** i menyfliksområdet. Välj det för att öppna versionsinformationen i din webbläsare. Om du vill stänga av kontrollen vid start avmarkerar du **Check for updates** i **Settings**.

### Om

**Settings** har ett avsnitt **Om**: vad CamCraft är, länkar till förvaltaren och kodförrådet, byggets **Version**, **Build time** och **Source commit**, länkar till meddelandena om tredjepartskomponenter och CamCrafts licens samt en lista **Contributors** med offentliga GitHub-användarnamn. Listan är lagrad i bygget och visas även offline; ett bygge utan den anger det. Botar, förvaltaren och användarnamn på listan över dem som har avböjt visas inte. CamCraft är fristående från Autodesk, som äger varumärket HSMWorks.

### Teman och skärmläsare

Menyfliksområdet, dess grupprubriker, operationernas flikar och modellträdet hämtar storlekar och färger från temat, så att text och symboler kan läsas tydligt i både Horizon Day och Teal Night. Raderna i modellträdet, deras ögonknappar för att visa och dölja och raderna i snabbmenyerna har tillgänglighetsetiketter, så att en skärmläsare eller ett automatiserat test kan namnge dem.

Temalistan på sidan **Appearance** i **Settings** har **Dark** och **Light** först, sedan de inbyggda teman som har SolidCrafts utseende, till exempel Nord, Gruvbox, Tokyo Night och SolidCraft 95. De korta temalistorna (**View > Theme** och temaknappen i menyfliksområdet) slutar med **More themes…**, som öppnar den sidan. Ett tema ändrar fönster, menyer och paneler. 3D-vyn behåller bakgrunden från Dark eller Light, så att verktygsbanor, rörelser och varningar ser likadana ut i alla teman. **Browse…** läser in en temafil i CamCrafts eget format eller i SolidCrafts temaformat. Ett tema som det aktiva färgseendeläget inte kan läsa nekas redan vid valet, och meddelandet anger temats namn ("theme not selected: ..."), och ingenting ändras.

### Linjebredd och kantutjämning

Öppna **Settings** i programfältet och välj sedan **Graphics** för att ställa in hur visningsfönstret ritas:

- **Line width** (1, 1.5, 2 eller 3 pt; 1.5 är standard) anger bredden på verktygsbanor, höjdplan, konturer och axlar. Dessa linjer har alltid jämna kanter.
- **Anti-aliasing** (Off, 2x eller 4x; 4x är standard) jämnar ut kanterna på modeller och detaljämne. 4x använder mest grafikminne; sänk värdet på en långsam integrerad grafikkrets. Ett värde som grafikenheten inte erbjuder visas, men kan inte väljas.

Båda valen sparas till nästa start.

Fönstret **Settings** har en sidlista till vänster och ett sökfält som hittar en inställning på alla sidor. Ett val visas direkt, men det sparas först när du klickar på **Apply** eller **OK**. **Cancel**, eller Esc, återställer alla ändringar. **Restore page defaults** återställer den öppna sidan till dess standardvärden. Inställningar ingår inte i ångra-historiken.

## Kortet Issues

**Issues card** är informations- och felfönstret under vyn. Det är ett kort i panelvärden precis som de andra, så du kan docka det, fälla ihop det och låta det flyta fritt. I en ny layout är det stängt från början, och ett stängt kort visas som en liten bricka. Flikraden har tre flikar: **Issues**, med antalet öppna problem; **Jobs**, med antalet pågående och väntande genereringar; och **Checks**. Kortet öppnas på fliken Issues.

### Issues

Fliken Issues har en rad för varje öppet problem. Varje rad är ett rapportkort: rubriken är orsaken i en mening, underrubriken är ordet för dess nivå (misslyckad, inaktuell, granska eller anmärkning), och det har en åtgärdsknapp. Vik ut en rad för att se detaljerna; **Copy details** kopierar hela orsaken, och orsaken finns även i radens hovringstext. Kortets knapp **Report** öppnar fönstret för att rapportera ett problem. Dess knapp **Delete** tar inte bort någonting: ett problem försvinner när orsaken är åtgärdad, och statusraden säger det. Misslyckade rader kommer först, och siffran på fliken räknar alla rader.

| Orsaken | Knappen | Vad det gör |
|---|---|---|
| Verktyget passar inte för operationen | **Choose tool** | Öppnar operationssidan vid raden Tool (verktyg) |
| Postprocessorn nekar operationen | **Show warnings** | Öppnar operationssidan |
| Den senaste genereringen av operationen misslyckades (ett sparat tillstånd Failed, se [Läsa ett nekande](@/guide/reference/refusals.md)) | **Regenerate** | Genererar operationen igen, på samma sätt som dess knapp Generate |
| Ett fönster **Post refused** är öppet | **Show refusal** | Flyttar fram det fönstret |
| Verktygsbanan är inaktuell | **Regenerate** | Genererar operationen igen, på samma sätt som dess knapp Generate |
| Operationen har varningar att läsa | **Show warnings** | Öppnar operationssidan |
| Operationen har bara anmärkningar om inkörningen | **Show warnings** | Öppnar operationssidan |
| En uppställning saknar maskin | **Choose machine** | Öppnar sidan Machine för den uppställningen |

En operation som aldrig har genererats har ingen rad; modellträdet visar den som **never**. Raderna läser samma operationstillstånd som modellträdet, bandet Properties och statusraden, så de fyra visar aldrig olika saker. Kortet är det enda stället som anger orsaken till ett fel: en misslyckad generering öppnar kortet vid dess rad, och bandet och raden i modellträdet hänvisar dit. En rad om en nekad postning finns kvar när du har redigerat dokumentet, och den får tillägget "The document has changed since." (Dokumentet har ändrats sedan dess.) Raden försvinner när en postning går igenom, när du stänger fönstret **Post refused**, eller när du öppnar eller påbörjar ett annat dokument.

### Jobs

Fliken Jobs har en rad för den pågående genereringen: operationen, tiden den har körts, hur långt den har kommit (i procent, eller som ett steg när generatorn inte anger någon totalsumma), en förloppsindikator och **Cancel**. Varje väntande jobb har också en rad med **Cancel**. En rads Cancel stoppar bara det jobbet, och kön fortsätter; **Cancel generation** i överlagringen i vyn stoppar fortfarande det pågående jobbet och tömmer kön. Under dem listar fliken de misslyckade och nekade operationerna (vid var och en står det "see Issues" (se Issues)), ett fel som inget operationstillstånd registrerar, med hela orsaken, och de senaste genererade och avbrutna avsluten. Flikens etikett räknar misslyckade och nekade var för sig, till exempel "Jobs 0 · 1 failed". En postning som pågår har den första raden.

### Checks

Fliken Checks har tre rader: **Collision** (kollision), **Machine travel** och **Fixture** (fixtur). Varje rad visar godkänd, misslyckad eller ej körd. En kontroll godkänns bara när alla operationer har en aktuell verktygsbana och ingenting hittades; annars har den inte körts, och den anger hur många. Utan maskin har kontrollerna av rörelseområde och fixtur inte körts. Raden Fixture räknar sina kroppar. Om den inte hittar någon kollision och hoppar över en kropp visar den **partly checked** och "Not checked: ghost (no geometry to read)." (Inte kontrollerad: ghost (ingen geometri att läsa).) En misslyckad kontroll visas i flikens etikett ("Checks · 1 failed"). Postspärren gäller fortfarande.

### Issues-brickan

Fäll ihop eller stäng kortet så blir det **Issues pill** (en liten bricka) längst ned till vänster i vyn. Brickan visar "Issues" och sedan en symbol och antalen som text, till exempel "1 failed · 1 note". Ett öppet fönster **Post refused** räknas för sig som "refused", så antalet "failed" är lika med antalet misslyckade och nekade operationer i modellträdets bricka. Ett klick på brickan öppnar kortet igen. Brickans stängknapp rensar den inte ("Issues cannot be cleared" (problemen kan inte rensas)): problemen försvinner när deras orsaker är åtgärdade.

<a id="a-first-toolpath"></a>

## En första verktygsbana

1. **Importera en modell.** Klicka på {{ <icon name="folder-open" /> }} **Model** och välj en STL-, OBJ- eller STEP-fil. Om ett importerat gallernät har hål finns **Repair mesh** på modellens sida, som svetsar samman hörnpunkter, fyller hål och rapporterar vad den har ändrat. Slutna STL- och OBJ-skal med inåtvända normaler vänds utåt vid importen, så att solidkontrollerna för dem använder detaljens utsida. Ett slutet STEP-skal vars gallernät får saknade väggar kan läsas in som **Incomplete** för visning och uppställning. Dess sida anger hålet; varje operation på det nekas vid postningen. Exportera om en felfri modell eller importera en STL; att höja facettbudgeten reparerar inte saknade väggar.
2. **Ställ in detaljämnet.** Klicka på {{ <icon name="tree-stock" /> }} **Stock**. Detaljämnet är ett rätblock, en cylinder eller en kopia av en modell.
3. **Placera arbetsoffseten.** Klicka på {{ <icon name="tree-wcs" /> }} **Origin** för att ställa in det arbetsstyckskoordinatsystem (WCS) som programmet skrivs i.
4. **Lägg till ett verktyg.** Klicka på {{ <icon name="tools" /> }} **Tools** och sedan på **New tool…**. Fyll i skärverktygets typ och storlek och välj sedan **Add tool**. Se [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md) för verktygshållare, verktygsnummer samt import och export av `.camtools`-bibliotek.
5. **Lägg till en operation.** Välj en i en operationsgrupp, till exempel {{ <icon name="op-face" /> }} **Face** på fliken **2D**. Dess sida öppnas med flikarna Geometry, Heights, Passes, Lead in / Lead out, Feeds (och Machine för några få typer). En typ visar bara de flikar som den har inställningar för.
6. **Generera.** Klicka på {{ <icon name="act-generate" /> }} **Generate** längst ned på sidan. **Apply** verkställer ändrade inställningar utan att generera; **Clear toolpath** tar bort verktygsbanan men behåller operationen.
7. **Kontrollera den.** Använd {{ <icon name="act-simulate" /> }} **Simulate** för att spela upp programmet mot detaljämnet, och {{ <icon name="tree-stock" /> }} **Deviate** för att jämföra det bearbetade detaljämnet med modellen.
8. {{ <icon name="device-floppy" /> }} **Save** projektet (`.cc`) och {{ <icon name="act-post" /> }} [posta](@/guide/check-and-post/posting.md) det.

Fler uppgifter: [Vanliga arbetsflöden](@/guide/getting-started/workflows.md).

Kompletta första detaljer på varsin maskin: [Din första routerdetalj](@/guide/getting-started/first-router-part.md) (ett routerjobb i skivmaterial) och [Din första 4-axliga detalj](@/guide/getting-started/first-4axis-part.md) (indexerad 3+1-bearbetning på en Tormach 770MX med en microARC 4). På samma maskin postar [Ditt första kontinuerliga 4-axliga program](@/guide/getting-started/first-continuous-4axis-part.md) ett program som vrider A under matningsrörelserna och provkör det i tomskär.

## Ångra

Varje ändring av dokumentet är ett kommando, så Ctrl+Z och Ctrl+Y (Cmd+Z och Cmd+Y i macOS) stegar genom importer, detaljämne, verktyg, operationsinställningar och uppställningar. Temabyten, förflyttning av vyn, hovring och simuleringens uppspelningsläge ingår inte i historiken.

Innan du importerar en modell, läs [Enheter och koordinater](@/guide/reference/units-and-coordinates.md): en STL- eller OBJ-fil har ingen enhet, och ett fel på 25.4 gånger är lätt att missa.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
