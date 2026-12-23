+++
title = "Geïndexeerd werk: 3+1 en 3+2"
description = "Draai de draaitafel naar een vaste hoek en ga dan snijden met gewone 3-assige bewerkingen."
weight = 2
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Bij geïndexeerd werk staan de rotatieassen stil terwijl het gereedschap snijdt. Het gereedschap of het stuk wordt gedurende de hele bewerking in één oriëntatie gehouden, zodat het snijden zelf gewoon 3-assig werk is. Gebruik het voor meerdere vlakken van één stuk in één opspanning, om een schuin vlak te bereiken en voor kortere gereedschappen bij diepe kenmerken.

CamCraft heeft één bedieningselement voor beide soorten: de groep **Tilted plane (3+2)** bij een vlakke bewerking. Het is geen aparte machinemodus.

## Instellen

1. Monteer een machinebestand met de draaitafel die u nodig hebt (zie de [meegeleverde lijst](@/guide/multi-axis/_index.md)).
2. Voeg een vlakke bewerking toe. Deze accepteren de helling: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer en Circular. Boren, de 3D- en meerassige bewerkingen, draaien, Trochoidal Slot, Probe en Plasma hebben er geen.
3. Vink in de eigenschappen ervan **Tilted plane (3+2)** aan. Stel **Tool axis A** en **Tool axis B** (graden) in, en de **Plane origin** X, Y en Z (het punt waaraan het vlak van de snede is verankerd, in wereld-mm). A is bij het aanmaken van de opdracht beperkt tot -90..90 en B tot -180..180; al het andere wordt geweigerd. C wordt aan de machine overgelaten.
4. Elke beweging van de bewerking houdt die ene stand aan. De selecties, offsets en begrenzingen van de bewerking worden in het gekantelde vlak gelezen, met de eigen X en Y van het vlak.

Elke bewerking heeft haar eigen helling, zodat één opspanning meerdere indexposities kan bevatten: stel bij elke bewerking een andere helling in. De helling wijzigen is een gewone parameterwijziging die u ongedaan kunt maken.

**3+1** is een helling met A ingesteld en B op nul op een machine met één A-tafel (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** stelt zowel A als B in op een machine met twee rotatieassen (`tilthead.mch`).

## De nulpuntverschuiving bij elke indexpositie

Op een machine met een draaitafel aan de tafelzijde wordt de nulpuntverschuiving in het assenstelsel van de opspanning geplaatst, en de geïndexeerde post draait de tafel om de hartlijn van de draaitafel. `tormach.cps` en `haas.cps` schrijven hun gekantelde baan in het geïndexeerde assenstelsel, dus de Y0 en Z0 van de nulpuntverschuiving moeten op de hartlijn van A liggen; beide melden dit in een opmerking bij de eerste indexpositie. De controle van de zwaai bij indexeren gaat van dezelfde aanname uit: de oorsprong van het WCS-coördinatenstelsel ligt op de lijn van de draaitafel. Een opspanning waarvan de WCS-oorsprong ergens anders ligt (een eerste zijde met het werkstuknulpunt op de bovenkant van het materiaal) geeft aan hoe ver de oorsprong van het draaipunt ligt, en de controle meet vanaf daar ([Zwaai bij indexeren](@/guide/multi-axis/checks.md#index-swing)).

Hoe de postverwerking van een indexpositie verloopt, hangt af van de post:

- `tormach.cps` schrijft alleen A, als `G0 A..` na het terugtrekken naar de veilige Z van de machine, aan het begin van een sectie. Op een geïndexeerd vlak schrijft deze post geen A-woord bij een snijdende beweging. De post weigert een B- of C-helling, een A buiten de opgegeven slag, een boog onder een helling (een gekantelde baan bestaat uit koorden), een andere beweging dan een rechte `G0` / `G1` die A draait, en een helling op een machine zonder A om X. Een A die binnen een bewerking draait, wordt in `G93` geschreven (zie [Continu 4-assig](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` schrijft A op dezelfde manier, als `G53 G0 Z` naar de veilige Z van de machine en daarna `G0 A..` alleen, aan het begin van een sectie, met `M11` ervoor en `M10` erna wanneer de optie **Use rotary brake codes** aan staat. De post draait A aan het einde van het programma terug naar 0. De post weigert een B- of C-helling, een A buiten de opgegeven slag, een boog, een vaste cyclus of een sondebeweging die op een geïndexeerde A wordt uitgevoerd of die zelf A draait, een A die binnen een bewerking draait op een machine die geen A-snelheid opgeeft, en een helling op een machine zonder A om X. Een A die binnen een bewerking draait, wordt in `G93` geschreven (zie [Continu 4-assig](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` en `doosan-dnm.cps` met `machine.rtcp` op true activeren `G43.4` en schrijven de hoeken (zie [Machines, kinematica en TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` ondersteunt geïndexeerd AC-werk in tafel-tafelopstelling met gemeten draaipuntgegevens. De post weigert simultane beweging van de draaitafel. Gebruik de voorbeeld-tapdraaitafel pas nadat u de verzonnen afmetingen ervan door gemeten waarden hebt vervangen.
- Andere posts weigeren de helling.

## Een DXF in een 3+2-opspanning

Wanneer een tweede opspanning het materiaal uit het model overneemt en het met een stukuitlijning draait (bijvoorbeeld A -90), staat het oude bovenvlak van het materiaal op zijn kant. `import_dxf` in die opspanning legt het profiel op het eigen bovenvlak van de opspanning: de hoogte is de hoogste Z van het gedraaide materiaal in het assenstelsel van de opspanning, en dat is de bovenkant van het materiaal die `get_job` toont. Het vlak moet plat liggen in het assenstelsel van de opspanning, dus de verdraaiing is alleen om Z. De XY-oorsprong en de verdraaiing om Z zijn die van het materiaal vóór de uitlijning, dus de uitlijning verplaatst het profiel niet. Modelmateriaal met een helling zonder een uitlijning die de helling verklaart, en materiaal zonder eindige bovenkant, worden geweigerd, en de melding noemt ze bij naam. `import_svg`, `insert_text` en `insert_outline_text` noemen dezelfde reden wanneer het materiaal geen vlakke bovenkant heeft. Rechtopstaand materiaal en elke gewone 3-assige opspanning behouden hun plaatsing.

## Wat wordt gecontroleerd

- De machinecontrole bij de postverwerking: een helling op een machine die geen kantelende rotatieas opgeeft, een hoek buiten de slag van een rotatieas en een stand die de enige rotatieas van de machine niet kan bereiken, worden elk bij naam genoemd en blokkeren de postverwerking.
- Freescorrectie in de besturing werkt niet bij een gekantelde 2D Contour: kies **In computer**.
- Schacht van het gereedschap en gereedschapshouder ten opzichte van het stuk en de werkstukhouders langs gekantelde bewegingen.
- De zwaai bij indexeren: zie [Controles](@/guide/multi-axis/checks.md).

![Onveilig voorbeeld van geïndexeerd vlakfrezen in CamCraft met waarschuwingen voor insnijding boven een rechthoekig werkstuk](../../../images/guide/op-indexed-3plus2.png)

**Onveilig voorbeeld. Voer geen postverwerking uit en bewerk dit niet.** De schermafbeelding toont een eerdere baan voor `Indexed Face1` in `examples/guide-multiaxis.camproj`. Ze toont **30 waarschuwingen voor insnijding** waar de frees in de beschermde oppervlakte van de eindbewerking dringt en **1 waarschuwing voor een te lage eerste ijlgangbeweging**. Na een gereedschapswissel kan de eerste ijlgangbeweging elk deel van het materiaal kruisen. In de schermafbeelding ligt de hoogste hoek op 11.114 mm van de oorsprong van het vlak, gemeten langs de gekantelde gereedschapsas, en is de hoogte van de veiligheidsafstand slechts 10 mm langs die as.

De opgeslagen bewerking stelt nu de hoogte van de veiligheidsafstand in op 34 mm en Top Z op 30 mm, met een snijdiepte van 1.5 mm. In de hoogtereferentie van de bewerking ligt de hoogste hoek van het materiaal op 31.114 mm. De eerste snede verwijdert hoogstens 1.114 mm materiaal, en de hoogte van de veiligheidsafstand ligt boven die hoek. De opnieuw gegenereerde baan heeft nog steeds **51 gouge-waarschuwingen** waar ze de beschermde eindbewerkingsoppervlakte kruist. Post weigert het project zolang deze waarschuwingen blijven bestaan.

Stel voor een opspanning voor verspaning de hoogte van de veiligheidsafstand in boven het materiaal en alle werkstukhouders. Lijn het hellende vlak en de oorsprong ervan uit met het bedoelde vlak van het stuk en corrigeer daarna de diepte van de snede en de begrenzing voor het snijden, zodat de frees vrij blijft van het beschermde afgewerkte model. Genereer de gereedschapsbaan opnieuw en controleer vóór het posten of verspanen of er geen waarschuwingen voor gouges of botsingen zijn. Een programma met een schuine gereedschapsstand dat de materiaalsimulatie meldt als "not judged" (niet beoordeeld) heeft geen veiligheidscontrole doorstaan. Zie [Controles](@/guide/multi-axis/checks.md).

## Recept: een blok met drie zijden, 3+1

Op een machine met een A-tafel (bijvoorbeeld het bestand voor de Tormach microARC 4).

1. Klem het blok op de draaitafel en plaats de nulpuntverschuiving op de hartlijn ervan.
2. Op 1: 2D Pocket of Face op de bovenkant, zonder helling (A0).
3. Op 2: kopieer deze, vink **Tilted plane (3+2)** aan, A = 90, B = 0, en stel de oorsprong van het vlak in op het punt op dat zijvlak.
4. Op 3: hetzelfde met A = -90.
5. Voer elke bewerking uit en daarna Post.

Op een tafel met één A-as bereikt dit bedieningselement voor het hellende vlak A-hoeken van -90 tot 90 graden. Gebruik om het tegenoverliggende zijvlak te bereiken een tweede opspanning met uitlijning **Flip over X** van het stuk. Gebruik in die uitgelijnde opspanning vlakke bewerkingen zonder hellend vlak; het combineren van een uitlijning van de opspanning met een hellend vlak wordt geweigerd.

## Recept: een schuin gat, 3+2

De boorbewerking Drill van CamCraft kent geen helling, dus een gat dat van de verticaal afwijkt, wordt als cirkel gesneden: voeg op een machine met een hellingkop een bewerking **Circular** toe (een cirkelvormige pocket rond een opgegeven middelpunt en straal), vink **Tilted plane (3+2)** aan, stel A en B zo in dat de gereedschapsas in de richting van de hartlijn van het gat ligt, stel de oorsprong van het vlak in op het intredepunt van het gat en stel de diepte in. Een boorcyclus onder een hoek is niet geïmplementeerd.

## Niet geïmplementeerd

- Boorcycli met helling.
- Het beoordelen van een programma met helling in de materiaalsimulatie: een programma met een schuine gereedschapsstand wordt met naam gemeld als "not judged" (niet beoordeeld), in plaats van te worden beoordeeld alsof het gereedschap verticaal staat. De bovengenoemde controles op bereik en schacht worden nog steeds uitgevoerd.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
