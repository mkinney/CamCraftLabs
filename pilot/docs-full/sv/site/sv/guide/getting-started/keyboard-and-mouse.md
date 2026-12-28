+++
title = "Tangentbord och mus"
description = "Alla kortkommandon och pekargester, för Windows, Linux och macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan listar de tangenter och pekargester som CamCraft har kopplat i dag. Varje rad har kontrollerats mot koden. Tangenterna använder plattformens kommandotangent: Ctrl i Windows och Linux, Cmd i macOS. Där en rad anger **Control** avses den fysiska Control-tangenten på alla plattformar, inte Cmd. Allt som inte finns i någon tabell finns under [Inte kopplat ännu](#not-bound-yet).

## Arkiv och Redigera

| Åtgärd | Windows/Linux | macOS |
|---|---|---|
| Nytt dokument | Ctrl+N | Cmd+N |
| Öppna en modell | Ctrl+I | Cmd+I |
| Öppna ett projekt | Ctrl+O | Cmd+O |
| Spara | Ctrl+S | Cmd+S |
| Spara som | Ctrl+Shift+S | Cmd+Shift+S |
| Posta programmet | Ctrl+P | Cmd+P |
| Avsluta | Ctrl+Q | Cmd+Q (Quit i appmenyn gör samma sak) |
| Ångra | Ctrl+Z | Cmd+Z |
| Gör om | Ctrl+Y eller Ctrl+Shift+Y | Cmd+Y eller Cmd+Shift+Y |
| Kopiera den markerade operationen | Ctrl+C | Cmd+C |
| Klistra in den kopierade operationen | Ctrl+V | Cmd+V |
| Ta bort det markerade objektet | Delete | Fn+Delete (tangenten för att radera framåt; inte kontrollerat på hårdvara) |
| Bekräfta ett inskrivet värde (fält för parametrar och STEP-budget) | Enter | Enter (Return) |

Nytt, öppna, spara, posta, avsluta, kopiera, klistra in och ta bort gör ingenting medan ett textfält har tangentbordet, så en inskriven bokstav öppnar aldrig en dialogruta. Ångra och gör om fungerar överallt.

Tangenterna som ändrar dokumentet bakom ett fönster (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P och I) gör inte heller något medan ett biblioteks-, redigerings-, inställnings- eller frågefönster är öppet, till exempel verktygsbiblioteket, och statusraden anger vilket fönster som håller tangenten; File-tangenterna (New, Open, Save, Post, Quit) fungerar fortfarande.

## Fönster och frågerutor

Escape stänger det översta fönstret i en stapel: **Tips**, **Keyboard shortcuts**, **Panel setups**, inmatningsrutan **Set API key** och liknande fönster. Ett tryck stänger ett fönster, aldrig det som ligger under, och Escape väntar medan en frågeruta är öppen. Om inmatningsrutan **Set API key** stängs sparas ingenting.

Enter besvarar aldrig en frågeruta som kräver ett beslut. I **Unsaved changes** klickar du på **Save**, **Don't Save** eller **Cancel**; i frågerutan om överskrivning klickar du på **Save As**, **Overwrite** eller **Cancel**. Escape och stängningsknappen betyder **Cancel**.

## Operationer

| Åtgärd | Windows/Linux | macOS |
|---|---|---|
| Generera den markerade operationen | Ctrl+G | Cmd+G |
| Simulera | Ctrl+M | Cmd+M |
| Sök kommandon (utanför ett textfält) | S | S |

## Vy

| Åtgärd | Windows/Linux | macOS |
|---|---|---|
| Visa hela scenen | F | F |
| Växla mellan perspektiv och ortografisk projektion | P | P |
| Vrid vyn 15 grader | Piltangenter: vänster, höger, upp eller ner | Samma |
| Vrid vyn 90 grader | Shift med en piltangent | Samma |
| Zooma in eller ut med faktorn 1.25, kring vyns mitt | PageUp eller PageDown | Samma |
| Measure features: aktivera eller stäng (utanför ett textfält) | I | I |
| Öka gränssnittets skalning | Ctrl+Plus eller Ctrl+Equals | Cmd+Plus eller Cmd+Equals |
| Minska gränssnittets skalning | Ctrl+Minus | Cmd+Minus |
| Återställ gränssnittets skalning | Ctrl+0 | Cmd+0 |

## Musen i visningsfönstret

| Åtgärd | Windows/Linux | macOS |
|---|---|---|
| Orbitera | Dra med vänster knapp (efter en förflyttning på mer än 4 px), eller dra med mittknappen | Samma. Att dra med mittknappen kräver en mittknapp |
| Panorera | Dra med höger knapp | Samma |
| Zooma | Mushjul med rad- eller sidrullning, mot markören (se hjulinställningarna nedan) | Samma |
| Välj (markera en modell, eller en yta, kant eller hörnpunkt i de lägena) | Vänsterklicka utan att dra | Vänsterklicka utan att dra |
| Hoppa till en standardvy med vykompassen | Vänsterklicka på en axelspets (klicka på den igen för motsatt sida) | Samma |
| Visa allt med vykompassen | Vänsterklicka på **Home** | Samma |
| Orbitera med vykompassen | Dra på kompassen | Samma |

Hjulinställningarna finns under **Settings > Navigation**, nedanför musmappningen:

- **Reverse zoom direction**: av som standard. Den vänder zoomriktningen för hjul, nypning och dragning. **SolidWorks** slår på den när du väljer den mappningen.
- **Zoom to the cursor**: på som standard. När den är av zoomar du kring vyns mitt.
- **Mouse wheel zoom speed**: 1.00x som standard, från 0.25x till 4.00x. Den skalar varje hjulsteg.
- **Smooth wheel zoom**: på som standard. När den är av utförs varje hjulsteg i en enda bildruta.

Piltangenterna och tangenterna PageUp och PageDown verkar bara när pekaren är över vyn, inget fält eller reglage har tangentbordsfokus och ingen meny eller popupruta är öppen. En simulering som spelas upp behåller piltangenterna. En öppen simulering behåller PageUp och PageDown.

Raderna Orbit och Pan gäller CamCrafts egen musmappning, som är standard. Om du vill ändra vad mittknappen och höger knapp gör, öppna **Settings > Navigation** och välj en **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD eller HFSS. Listan är densamma som i SolidCraft, så båda programmen kan använda samma mappning. Raden under listan talar om vad musen gör, och tipsraden i vyn följer mappningen. Att dra med vänster knapp orbiterar i alla mappningar, om inte mappningen ger den dragningen en annan funktion när Shift eller Alt hålls ned. Valet sparas för dig, inte i projektet.

Knapparna Orbit, Pan och Zoom låser ett verktyg för en **fysisk mus**. Verktyget tar över dragningar med alla musknappar. Direkt pekinmatning och gester på precisionsstyrplattor använder inte detta låsta musverktyg.

Ett vanligt klick på en tom yta i modelläget avmarkerar allt. Ett högerklick i visningsfönstret öppnar ingen meny; det påbörjar musmappningens dragning med höger knapp (panorering som standard), så ett högerklick utan rörelse gör ingenting.

## Pekskärm och styrplatta

På en pekskärm väljer ett tryck med fingret, och en dragning med ett finger orbiterar, precis som vänster knapp. Två fingrar panorerar vyn, och en nypgest zoomar kring gestens mitt. En pekgest behåller vyn tills det sista fingret lyfts, så att lyfta ett finger aldrig startar en orbitering eller ett val av misstag.

På en precisionsstyrplatta i Windows panorerar en rörelse med två fingrar vyn, och en nypgest zoomar mot pekaren. Ett mushjul zoomar fortfarande, som tidigare.

Medan en gest pågår visar tipsraden i vyn reglagen för pekskärm eller styrplatta i stället för musens ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Dessa rörelser ändrar bara vyn: de är inga ångringssteg.

Ett låst musverktyg ändrar inte dessa åtgärder för pekskärm och styrplatta. Ett mushjul vars indata kommer som rad- eller sidrullning behåller musens Zoom-åtgärd. Direkt pekinmatning har företräde medan fingrarna är på skärmen, så en syntetiserad rullning kan inte lägga till en andra panorering eller zoomning.

## Flytta och rotera i vyportens verktygsrad

När Move- eller Rotate-handtagen är aktiva håller du ned **Shift** medan du drar i ett handtag för att snäppa till verktygsradens **Snap**-steg. Det inledande flyttsteget är 1 mm; det inledande rotationssteget är 90 grader. Ändra Snap så att det passar jobbet. Flyttavstånd följer dokumentets visade enheter; vinklar anges i grader.

För att skriva in ett värde väljer du X, Y eller Z i vyportens verktygsrad, anger ett avstånd eller en vinkel med tecken och trycker sedan på **Enter** eller väljer **Set**. Om båda uppsättningarna handtag visas väljer du först **Move value** eller **Rotate value**. Värdet är en relativ förflyttning eller vridning, inte en absolut koordinat. En giltig inmatning använder samma ångringsbara kommando som när du drar i ett handtag. Ogiltig eller icke-ändlig indata avvisas utan att detaljen flyttas.

## Modifieringstangenter vid val

Val i vyporten läggs till i den öppna operationens geometri i lägena Face, Edge och Vertex. Ett vanligt klick ersätter valen.

| Åtgärd | Windows/Linux | macOS |
|---|---|---|
| Ersätt valen med detta | Klicka | Klicka |
| Lägg till en yta, ett hörn eller en kant till valen | Ctrl+klick eller Shift+klick | Cmd+klick eller Shift+klick |
| Lägg till en kant, eller ta bort den om den redan är vald (läget Edge) | Ctrl+klick eller Shift+klick | Cmd+klick eller Shift+klick |
| Välj hela ytslingan som kanten ligger på (läget Edge) | Dubbelklicka på kanten | Dubbelklicka på kanten |
| Välj ett segment i gallernätet i stället för hela kedjan (läget Edge, begränsningar) | Alt+klick | Option+klick |
| Ta bort en kant från valen | Ctrl+klick eller Shift+klick på den valda kanten | Cmd+klick eller Shift+klick på den valda kanten |

Detta är SolidCrafts markeringsgester.

I en begränsning växlar Ctrl eller Shift (Cmd eller Shift på macOS) ett val, en dubbelklickning på en kant sluter valen runt kantens ytslinga och Alt tar ett enda segment, med samma tangenter som ovan. En dubbelklickning på en yta tar de tangerande ytorna. Ctrl-, Cmd- eller Shift-klick på en yta eller ett hörn som redan är valt tar bort det ur valet, på samma sätt som för en kant.

På macOS är modifieringstangenten vid val Cmd (plattformens kommandotangent), så att Control förblir ledig för sin funktion som sekundärklick.

## Markera ytor eller kanter med en ruta

Öppna en operation och välj markeringsläget Face eller Edge. Håll ned Ctrl eller Shift (Cmd eller Shift på macOS) och dra med vänster knapp för att lägga till element i operationens geometri. I en musmappning som delas med SolidCraft (alla utom CamCrafts egen och OpenSCAD) ritar även en vanlig vänsterdragning på tom yta rutan, och vänster knapp flyttar ingen kamera, precis som i SolidCraft. I CamCrafts egen mappning orbiterar en vanlig vänsterdragning. Den här gesten är inte tillgänglig medan en annan geometriväljare är aktiv: medan ett punktval för start eller utkörning (Start/Exit) eller någon annan väljare samlar in val ritar en dragning ingen ruta och ersätter aldrig operationens bearbetningsgeometri.

Dra åt höger för att markera element som ligger helt inom rutan. Dra åt vänster för att markera element som ligger inom eller vidrör den. Dolda element utesluts om inte **Pick through** är på. Markeringen lägger till ett ångra-steg.

## Snabbmenyer vid högerklick

| Åtgärd | Windows/Linux | macOS |
|---|---|---|
| Operation i bläddraren: dess meny (kommandon och listan för typbyte) | Högerklicka på raden | Control-klick eller klick med två fingrar |
| Modell i bläddraren: använd eller sluta använda som fixtur | Högerklicka på raden | Samma |
| Raden Operations i en uppställning: Paste | Högerklicka på raden | Samma |
| En operationsknapp i menyfliksområdet: fäst eller lossa den | Högerklicka på knappen | Samma |
| En rad med felmeddelande på en sida eller i en dialogruta: Copy message | Högerklicka på raden | Samma |

## Skärmläsare och fältordning

Varje inmatningsfält på operationssidorna har ett tillgängligt namn för skärmläsare: etiketten på dess rad. Fälten på en operationssida följer ordningen för Tab och Enter. Detta omfattar antalet flikar och konicitetsvinkeln vid trådgnistning, orbitvektorerna och varven vid sänkgnistning, EDM-bearbetningsvillkoret, antalet stick vid gradning och den optimala belastningen.

I en smal Properties-panel, till exempel vid 1280 x 720, går knappen **Set** för STEP-fasettbudgeten och knappen **Edit** för uppställningens verktygslista fortfarande att nå.

<a id="not-bound-yet"></a>

## Ännu inte bundet

Följande har i dag ingen bindning till tangentbord eller mus i appen:

- Ctrl med piltangenterna för att panorera.
- Ett kortkommando för Paths och Deviate, eller för kommandona i gruppen Setup (Setup, Stock, Origin, Tools).
- Markera allt (Cmd+A eller Ctrl+A) utanför ett textfält.
- I standardmusmappningen: panorering genom att dra med Ctrl, Shift eller Alt, eller med enbart mittknappen. Andra mappningar har detta.
- Escape eller Enter i maskinredigeraren och redigeraren för verktygsform. Båda håller ett utkast som du skriver in, så ingen tangent tillämpar eller förkastar det: använd **Apply**, **Revert to mounted** eller stängningsknappen.
- Ett mittklick utan att dra (det gör ingenting).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
