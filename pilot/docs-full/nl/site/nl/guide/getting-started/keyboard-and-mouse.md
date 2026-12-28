+++
title = "Toetsenbord en muis"
description = "Alle sneltoetsen en aanwijzergebaren, voor Windows, Linux en macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina geeft de toetsen en aanwijzergebaren die CamCraft nu koppelt. Elke rij is aan de code getoetst. De toetsen gebruiken de opdrachttoets van het platform: Ctrl op Windows en Linux, Cmd op macOS. Waar een rij **Control** vermeldt, is de toets op elk platform de fysieke Control-toets, niet Cmd. Alles wat niet in een tabel staat, staat in [Nog niet gekoppeld](#not-bound-yet).

## Bestand en Bewerken

| Actie | Windows/Linux | macOS |
|---|---|---|
| Nieuw document | Ctrl+N | Cmd+N |
| Een model openen | Ctrl+I | Cmd+I |
| Een project openen | Ctrl+O | Cmd+O |
| Opslaan | Ctrl+S | Cmd+S |
| Opslaan als | Ctrl+Shift+S | Cmd+Shift+S |
| Post het programma | Ctrl+P | Cmd+P |
| Afsluiten | Ctrl+Q | Cmd+Q (Quit in het app-menu doet hetzelfde) |
| Ongedaan maken | Ctrl+Z | Cmd+Z |
| Opnieuw uitvoeren | Ctrl+Y of Ctrl+Shift+Y | Cmd+Y of Cmd+Shift+Y |
| De geselecteerde bewerking kopiëren | Ctrl+C | Cmd+C |
| De gekopieerde bewerking plakken | Ctrl+V | Cmd+V |
| Het geselecteerde item verwijderen | Delete | Fn+Delete (de toets voor vooruit wissen; niet op hardware gecontroleerd) |
| Een getypte waarde bevestigen (velden voor parameters en stappenbudget) | Enter | Enter (Return) |

Nieuw, openen, opslaan, posten, afsluiten, kopiëren, plakken en verwijderen doen niets zolang een tekstveld de toetsenbordinvoer heeft, zodat een getypte letter nooit een dialoogvenster opent. Ongedaan maken en opnieuw uitvoeren werken overal.

De toetsen die het document achter een venster wijzigen (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P en I) doen ook niets zolang een bibliotheek-, editor-, instellingen- of vraagvenster open is, zoals de gereedschapsbibliotheek, en de statusregel zegt welk venster de toets vasthoudt; de toetsen voor File (New, Open, Save, Post, Quit) werken nog wel.

## Vensters en vragen

Escape sluit het bovenste venster van een stapel: **Tips**, **Keyboard shortcuts**, **Panel setups**, de invoer **Set API key** en vergelijkbare vensters. Eén druk sluit één venster, nooit het venster eronder, en Escape wacht zolang er een vraag openstaat. Bij het sluiten van de invoer **Set API key** wordt niets opgeslagen.

Enter beantwoordt nooit een vraag die om een beslissing vraagt. Klik in **Unsaved changes** op **Save**, **Don't Save** of **Cancel**; klik in de vraag over overschrijven op **Save As**, **Overwrite** of **Cancel**. Escape en de sluitknop zijn **Cancel**.

## Bewerkingen

| Actie | Windows/Linux | macOS |
|---|---|---|
| De geselecteerde bewerking genereren | Ctrl+G | Cmd+G |
| Simuleren | Ctrl+M | Cmd+M |
| Opdrachten zoeken (buiten een tekstveld) | S | S |

## Aanzicht

| Actie | Windows/Linux | macOS |
|---|---|---|
| De hele scène in beeld brengen | F | F |
| Wisselen tussen perspectivisch en orthografisch | P | P |
| Het aanzicht 15 graden draaien | Pijltoetsen: links, rechts, omhoog of omlaag | Hetzelfde |
| Het aanzicht 90 graden draaien | Shift met een pijltoets | Hetzelfde |
| In- of uitzoomen met een factor 1.25, rond het midden van het aanzicht | PageUp of PageDown | Hetzelfde |
| Kenmerken meten: activeren of sluiten (buiten een tekstveld) | I | I |
| Schaal van de interface vergroten | Ctrl+Plus of Ctrl+Equals | Cmd+Plus of Cmd+Equals |
| Schaal van de interface verkleinen | Ctrl+Minus | Cmd+Minus |
| Schaal van de interface herstellen | Ctrl+0 | Cmd+0 |

## Muis in de viewport

| Actie | Windows/Linux | macOS |
|---|---|---|
| Roteren | Slepen met de linkerknop (na meer dan 4 px beweging), of slepen met de middelste knop | Hetzelfde. Voor slepen met de middelste knop is een middelste knop nodig |
| Verschuiven | Slepen met de rechterknop | Hetzelfde |
| Zoomen | Muiswiel per regel of per pagina, in de richting van de cursor (zie de wielinstellingen hieronder) | Hetzelfde |
| Aanwijzen (een model selecteren, of in die modi een vlak, rand of hoekpunt) | Met de linkerknop klikken zonder te slepen | Met de linkerknop klikken zonder te slepen |
| Vanaf het aanzichtkompas naar een standaardaanzicht springen | Klik met de linkerknop op het uiteinde van een as (klik er nogmaals op voor de tegenoverliggende zijde) | Hetzelfde |
| Alles in beeld brengen vanaf het aanzichtkompas | Met de linkerknop op **Home** klikken | Hetzelfde |
| Roteren vanaf het aanzichtkompas | Op het kompas slepen | Hetzelfde |

De wielinstellingen staan in **Settings > Navigation**, onder de muisindeling:

- **Reverse zoom direction**: standaard uit. Het keert de zoomrichting om van het wiel, het knijpen en het slepen. **SolidWorks** schakelt dit in wanneer u die muisindeling kiest.
- **Zoom to the cursor**: standaard aan. Uitgeschakeld wordt er rond het midden van het aanzicht gezoomd.
- **Mouse wheel zoom speed**: standaard 1.00x, van 0.25x tot 4.00x. Het schaalt elke wielklik.
- **Smooth wheel zoom**: standaard aan. Uitgeschakeld wordt elke wielklik in één frame toegepast.

De pijltoetsen en de toetsen PageUp en PageDown werken alleen wanneer de aanwijzer boven het aanzicht staat, geen veld of besturingselement de toetsenbordfocus heeft en er geen menu of pop-up open is. Een afspelende simulatie houdt de pijltoetsen voor zichzelf. Een geopende simulatie houdt PageUp en PageDown voor zichzelf.

De rijen Roteren en Verschuiven zijn de eigen muisindeling van CamCraft, de standaard. Om te wijzigen wat de middelste en rechterknop doen, opent u **Settings > Navigation** en kiest u een **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD of HFSS. De lijst is dezelfde als die van SolidCraft, zodat beide programma's één muisindeling kunnen gebruiken. De regel onder de lijst vertelt wat de muis doet, en de hintregel in het aanzicht volgt de muisindeling. Slepen met de linkerknop roteert in elke muisindeling, tenzij de muisindeling aan dat slepen een andere actie geeft met Shift of Alt ingedrukt. De keuze wordt voor u bewaard, niet in het project.

De knoppen Orbit, Pan en Zoom zetten een gereedschap vast voor een **fysieke muis**. Het gereedschap neemt het slepen met de muis over, met elke muisknop. Gebaren met directe aanraking en op een precisietouchpad gebruiken dit vastgezette muisgereedschap niet.

Een gewone klik op een lege plek in de modelmodus wist de selectie. Een rechterklik in de viewport opent geen menu; die start het slepen met de rechterknop van de muisindeling (standaard verschuiven), dus een rechterklik zonder beweging doet niets.

## Aanraakscherm en touchpad

Op een aanraakscherm selecteert een tik en roteert slepen met één vinger, zoals de linkerknop doet. Twee vingers verschuiven het aanzicht, en knijpen zoomt rond het midden van het gebaar. Een aanraakgebaar houdt het aanzicht vast tot de laatste vinger loskomt, dus één vinger optillen start nooit per ongeluk een rotatie of een selectie.

Op een Windows-precisietouchpad verschuift een beweging met twee vingers het aanzicht, en knijpen zoomt in de richting van de aanwijzer. Een muiswiel zoomt nog steeds, zoals voorheen.

Terwijl een gebaar bezig is, toont de hintregel in het aanzicht de bediening met aanraking of touchpad in plaats van die met de muis ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Deze bewegingen wijzigen alleen het aanzicht: het zijn geen stappen die u ongedaan kunt maken.

Een vastgezet muisgereedschap wijzigt deze acties met aanraking en touchpad niet. Een muiswiel dat als scrollen per regel of per pagina binnenkomt, behoudt de zoomactie van de muis. Directe aanraking beheert de invoer zolang er vingers op het scherm zijn, dus een nagebootste scrollactie kan geen tweede verschuiving of zoom toevoegen.

## Verplaatsen en draaien in de viewportbalk

Houd bij actieve Move- of Rotate-handgrepen **Shift** ingedrukt terwijl u een handgreep sleept om te verspringen volgens de stap **Snap** van de balk. De beginstap voor verplaatsen is 1 mm; de beginstap voor draaien is 90 graden. Pas Snap aan het werk aan. Verplaatsingsafstanden volgen de weergegeven eenheden van het document; hoeken worden in graden opgegeven.

Voor een getypte waarde kiest u X, Y of Z in de viewportbalk, voert u een afstand of hoek met teken in en drukt u op **Enter** of kiest u **Set**. Als beide sets handgrepen zichtbaar zijn, kiest u eerst **Move value** of **Rotate value**. De waarde is een relatieve verplaatsing of draaiing, geen absolute coördinaat. Een geldige invoer gebruikt dezelfde opdracht, die ongedaan kan worden gemaakt, als het slepen van een handgreep. Ongeldige of niet-eindige invoer wordt geweigerd zonder het stuk te verplaatsen.

## Modificatietoetsen bij het selecteren

Selecties in de viewport worden in de modi Face, Edge en Vertex toegevoegd aan de geometrie van de geopende bewerking. Een gewone klik vervangt de selecties.

| Actie | Windows/Linux | macOS |
|---|---|---|
| De selecties door deze ene vervangen | Klikken | Klikken |
| Een vlak, hoekpunt of rand aan de selecties toevoegen | Ctrl+klik of Shift+klik | Cmd+klik of Shift+klik |
| Eén rand toevoegen, of verwijderen als die al geselecteerd is (modus Edge) | Ctrl+klik of Shift+klik | Cmd+klik of Shift+klik |
| De hele lus van het vlak selecteren waarop de rand ligt (modus Edge) | Dubbelklikken op de rand | Dubbelklikken op de rand |
| Eén rastersegment selecteren in plaats van de hele keten (modus Edge, begrenzingen) | Alt+klik | Option+klik |
| Een rand uit de selecties verwijderen | Ctrl+klik of Shift+klik op de geselecteerde rand | Cmd+klik of Shift+klik op de geselecteerde rand |

Dit zijn de selectiegebaren van SolidCraft.

In een begrenzing schakelt Ctrl of Shift (Cmd of Shift op macOS) een selectie aan of uit, sluit een dubbelklik op een rand de selecties rond de lus van hun vlak en neemt Alt één segment, met dezelfde toetsen als hierboven. Een dubbelklik op een vlak neemt de tangente vlakken mee. Met Ctrl-, Cmd- of Shift-klik op een vlak of hoekpunt dat al geselecteerd is, haalt u het weer uit de selectie, net als bij een rand.

Op macOS is de modificatietoets bij het selecteren Cmd (de opdrachttoets van het platform), zodat Control vrij blijft voor zijn betekenis als secundaire klik.

## Vlakken of randen selecteren met een kader

Open een bewerking en kies de selectiemodus Face of Edge. Houd Ctrl of Shift (Cmd of Shift op macOS) ingedrukt en sleep met de linkerknop om kenmerken aan de geometrie toe te voegen. In een muisindeling die met SolidCraft wordt gedeeld (elke indeling behalve die van CamCraft zelf en OpenSCAD) tekent ook gewoon slepen met de linkerknop op een lege plek het kader, en de linkerknop beweegt geen camera, net als in SolidCraft. In de eigen muisindeling van CamCraft roteert gewoon slepen met de linkerknop. Dit gebaar is niet beschikbaar terwijl een andere geometrieselectie actief is: terwijl een selectie van een Start/Exit-punt of een andere selectiefunctie invoer verzamelt, tekent slepen geen kader en vervangt het nooit de bewerkingsgeometrie van de bewerking.

Sleep naar rechts om kenmerken te selecteren die volledig binnen het kader liggen. Sleep naar links om kenmerken te selecteren die erbinnen liggen of het raken. Verborgen kenmerken worden uitgesloten, tenzij **Pick through** aan staat. De selectie voegt één stap toe die u ongedaan kunt maken.

## Menu's via rechtsklikken

| Actie | Windows/Linux | macOS |
|---|---|---|
| Bewerking in de browser: het menu ervan (opdrachten en de lijst om het type te wijzigen) | Met de rechterknop op de rij klikken | Control-klik of klik met twee vingers |
| Model in de browser: als werkstukhouder gebruiken of niet meer als zodanig gebruiken | Met de rechterknop op de rij klikken | Hetzelfde |
| De rij Operations van een opspanning: Plakken | Met de rechterknop op de rij klikken | Hetzelfde |
| Een bewerkingsknop op het lint: vastmaken of losmaken | Met de rechterknop op de knop klikken | Hetzelfde |
| Een regel met een foutmelding op een pagina of in een dialoogvenster: Copy message | Klik met de rechtermuisknop op de regel | Hetzelfde |

## Schermlezers en veldvolgorde

Elk invoerveld op de pagina's van de bewerkingen heeft een toegankelijke naam voor schermlezers: het label van de rij. De velden van een bewerkingspagina volgen de veldvolgorde van Tab en Enter. Dit omvat het aantal bruggetjes en de kegelhoek bij draadvonken, de orbitvectoren en omlopen bij zinkvonken, de EDM-conditie, het aantal gangen bij het afbramen en de optimale belasting.

In een smal Properties-deelvenster, bijvoorbeeld bij 1280 x 720, blijven de knop **Set** van het STEP-facetbudget en de knop **Edit** van de gereedschapslijst van de opspanning bereikbaar.

<a id="not-bound-yet"></a>

## Nog niet toegewezen

Hiervoor is er nu in de app geen toetsenbord- of muisbediening:

- Ctrl met de pijltoetsen om het beeld te verschuiven.
- Een sneltoets voor Paths (banen) en Deviate, of voor de opdrachten van de groep Setup (Setup, Stock, Origin (oorsprong), Tools (gereedschappen)).
- Alles selecteren (Cmd+A of Ctrl+A) buiten een tekstveld.
- In de standaard muisindeling: het beeld verschuiven door te slepen met Ctrl, Shift of Alt, of met alleen de middelste knop. Andere muisindelingen hebben dit wel.
- Escape of Enter in de machine-editor en de editor voor de gereedschapsvorm. Beide bevatten een concept dat u typt, dus geen enkele toets past het toe of verwerpt het: gebruik **Apply**, **Revert to mounted** of de sluitknop.
- Een middelste muisklik zonder slepen (die doet niets).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
