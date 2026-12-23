> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testen in Milling Machine Simulator 2

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Het spel Milling Machine Simulator 2 heeft een "Five-axis CNC mill" (vijfassige CNC-freesmachine): een horizontale freesmachine met de opbouw van een Grob G550. CamCraft heeft er een machinebestand voor en post de programma's ervoor met de Fanuc-post. Deze handleiding legt uit hoe u een programma post, hoe u het de eerste keer in het spel uitvoert en wat u moet controleren. Het werk staat in issue #7522. Meld daar wat u ziet.

CamCraft is nog niet met het spel uitgeprobeerd. Beschouw elk programma als ongetest totdat u de onderstaande testset voor de lege snede hebt uitgevoerd.

## De machine

- **Machinebestand:** `Horizontal 5-axis A/B (G550-style, MMS2)` in de machinebibliotheek (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Assen:** de spil is horizontaal, langs Z. X is horizontaal, Y wijst omhoog. De tafel zit op een zwenkarm (A, om X, -45 tot +225 deg). De draaitafel (B) zit op de arm en kan eindeloos draaien.
- **Bij A0 B0 wijst de tafel omhoog.** B draait dan om de verticale lijn (Y). Bij A90 is het tafelvlak naar de spil gericht.
- **Slagen:** X 510, Y 825, Z 1350 mm (de getallen die het spel toont).
- **Besturing:** G-code in Fanuc-stijl met 5-assige besturing van het gereedschapsmiddelpunt (`G43.4`). Het programma geeft de gereedschapspunt op in de nulpuntverschuiving, en de besturing draait A en B en verplaatst X, Y en Z zodat de punt op de baan blijft. Het spel stelt de nulpuntverschuiving in bij A0 B0.

Waarden die niet bekend zijn, zijn in het machinebestand gemarkeerd met EXAMPLE, of zijn niet vermeld (zie "Open vragen").

## De opdracht instellen in CamCraft

1. **Machine:** selecteer `Horizontal 5-axis A/B (G550-style, MMS2)` voor de opspanning. De post ervan is `Fanuc`.
2. **Postoptie:** stel in de opties van de Fanuc-post (groep "Behavior") **Tool offset words** in op **Mounted tool**. Het spel neemt de lengte en de radius van het gereedschap in de spil, dus de post schrijft dan `G43`, `G43.4` en `G41`/`G42` zonder `H`-woord en zonder `D`-woord. Met deze optie weigert de post slijtagecorrectie: het spel past de volledige gereedschapsradius toe. Vanaf de opdrachtregel: `--option toolOffsetWords=mounted`.
3. **Nulpuntverschuiving (WCS):** X, Y en Z van het programma moeten bij A0 B0 gelijk zijn aan die van het spel. Draai het coördinatenstelsel (WCS) van de opspanning zo dat:
   - X van het coördinatenstelsel (WCS) langs X van de machine loopt (van links naar rechts als u voor de tafel staat);
   - Y van het coördinatenstelsel (WCS) omhoog wijst, uit het tafelvlak (voor een stuk dat met Z omhoog is gemodelleerd, is Y van het WCS de +Z van het model);
   - Z van het coördinatenstelsel (WCS) van het stuk naar de spil wijst (horizontaal).

   Controleer vóór het posten het assenkruis van het coördinatenstelsel (WCS) in het aanzichtvenster. Het bovenvlak van een stuk wordt dan bij A90 bereikt. Een 3-assige bewerking bij A0 B0 maakt een snede in het vlak van het stuk dat naar de spil gericht is.
4. **Oorsprong:** leg de oorsprong van het coördinatenstelsel (WCS) waar mogelijk op de B-as (het middelpunt van de draaitafel), bijvoorbeeld in het midden van het bovenvlak van het materiaal. De eigen indexeercontrole van CamCraft gaat ervan uit dat de A-lijn en de B-lijn door de oorsprong lopen. De uitvoer met `G43.4` is daar niet van afhankelijk: het spel houdt de punt ten opzichte van de nulpuntverschuiving die u instelt.

## Post

Post zoals gewoonlijk en sla het programma op als `.nc`-bestand. Het programma:

- begint met `%` en een `O`-nummer, en schrijft `G21` (mm);
- schakelt `G43.4` in vóór de eerste beweging onder een helling, en schrijft A en B op NC-regels met `G00`/`G01`; de aanzet is in mm/min (`G94`);
- schrijft de A- en B-hoeken van de machine (een positieve A draait het tafelvlak naar de spil, zie "Open vragen");
- laat B voorbij 360 deg gaan: B neemt de kortste weg vanaf de laatste hoek, dus een gang over B 180 loopt door naar 190 en niet terug naar -170;
- brengt tussen bewerkingen Z omhoog met `G91 G28 Z0` en draait A en B terug naar het nulpunt. Als B op dat moment op 270 of 360 staat, draait B bij de omhooggebrachte Z evenveel terug.

CamCraft weigert in de volgende gevallen te posten en noemt daarbij het betreffende geval bij naam:

- een A buiten -45..225 deg;
- een snede waarbij A of B veel verder zou draaien dan de gereedschapsas van richting verandert. Dit gebeurt bij A90 in de buurt, waar B geen betekenis heeft: als een baan over de hartlijn van de tafel gaat terwijl het gereedschap in de richting van die lijn staat, moet B daar een halve omwenteling draaien. Splits de baan of geef het gereedschap een helling weg van de verticaal;
- een vaste cyclus onder een helling (`G81`-`G89` onder `G43.4`).

## Het programma in het spel laden

Kopieer het `.nc`-bestand naar de map waaruit het spel zijn programma's leest, en open het op de vijfassige freesmachine. Het spel toont de NC-regels op zijn scherm.

## De eerste veilige test: de testset voor de lege snede

Gebruik eerst de programma's in `docs/tester-kits/horizontal-ab-5axis-mms2/`. Ze houden de punt ten minste 10 mm van een kubus van 100 mm en maken nooit een snede. Lees in de README van die map wat elk programma doet.

1. Zet een kubus van 100 mm op de tafel, gecentreerd op de B-as. Gebruik een gereedschap met een diameter van ten hoogste 10 mm en een lengte van ten hoogste 80 mm.
2. Stel bij A0 B0 G54 in op het midden van het bovenvlak van de kubus. **Stel voor de eerste uitvoering G54 Y 100 mm hoger in dan het vlak.** Alles loopt dan 100 mm boven de kubus.
3. Voer `indexed_faces.nc` uit in **single block** met een **lage override voor aanzet en ijlgang**, als het spel die heeft. Bekijk elke NC-regel voordat u de volgende start.
4. Als de eerste uitvoering goed is, zet G54 Y dan terug op het vlak en voer het programma opnieuw uit. Voer daarna `tcp_cone.nc` op dezelfde manier uit.

## Wat u moet controleren

- **Het programma wordt geladen.** Meld het ons als het spel `%`, de regel `O0001`, `G43 Z200.` zonder `H` of een andere NC-regel weigert. Vermeld de regel.
- **Richting +A.** Bij de eerste NC-regel met `A90.` moet het tafelvlak naar de spil draaien. Als het van de spil af draait, stop dan: het teken van A in het machinebestand is verkeerd voor het spel.
- **Richting +B.** In `indexed_faces.nc` brengt de NC-regel `B90.` het vlak van de kubus dat op +X lag (bij A0 B0) naar de spil. Als het vlak -X komt, is het teken van B verkeerd.
- **Besturing van het gereedschapsmiddelpunt.** In `tcp_cone.nc` moet de punt op één plaats blijven terwijl A en B draaien. In `indexed_faces.nc` moeten de vier vierkanten boven het bovenvlak (B0, B90, B180, B-90) boven dezelfde plaats van de kubus liggen.
- **B loopt door.** B loopt op tot 270 bij de zijvlakken en tot 360 bij de kegel. B mag bij 180 niet terugdraaien.
- **Geen botsing.** CamCraft heeft het lichaam van het gereedschap alleen tegen de kubus gecontroleerd. Het kent de vorm van de zwenkarm, de tafel en het spilhuis niet. Houd deze in de gaten wanneer de helling van A richting -45 en richting 90 gaat.

## Wat CamCraft hier niet controleert

- `camcraft-sim` kan geen programma's met A- en B-woorden lezen, dus de materiaalsimulatie werkt daar niet op. De tests van de testset controleren met een eigen model het lichaam van het gereedschap tegen de kubus.
- De machinecontrole van CamCraft beoordeelt de slag van A, de gekozen oplossing voor de draaiassen bij elke beweging, en X, Y en Z zoals het programma ze opgeeft (de punt in de nulpuntverschuiving). Ze beoordeelt niet de posities van de sledes onder `G43.4`: het spel zet de punt om in sledeposities, en CamCraft weet niet waar de draaimiddelpunten liggen. Een programma dat de controle doorstaat, kan in het spel toch de grens van een slede bereiken.

## Open vragen

Beantwoord ze in #7522. Elk antwoord verandert het machinebestand, en sommige veranderen het programma.

1. Waar ligt de hartlijn van de A-as ten opzichte van het machinenulpunt, en waar ligt het middelpunt van de B-tafel? Hoe hoog ligt de bovenkant van de tafel boven het middelpunt van B?
2. In welke richting draait de tafel voor +A en voor +B?
3. Wat zijn de ijlgangsnelheden en de hoogste aanzet van X, Y, Z (mm/min) en van A en B (deg/min)?
4. Waar vindt de gereedschapswissel plaats? Waar ligt Z0 van de machine: is dat de positie na het terugtrekken, weg van de tafel?
5. Weigert of negeert het spel een `H`-woord bij `G43`/`G43.4` en een `D`-woord bij `G41`/`G42`?
6. Springt de B-weergave bij 360 deg terug, of houdt ze een waarde over meerdere omwentelingen bij (bijvoorbeeld 720)?
7. Wat is het hoogste spiltoerental, en hoeveel gereedschapsplaatsen zijn er?
8. Accepteert het spel `%` en de regel met het `O`-nummer aan het begin van het programma?

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
