> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Een Agie Classic Cut 2S-opgave posten

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

CamCraft schrijft de nominale contour, het bronmanifest en het stukscript rechtstreeks. De opgave opent met nul erosiestappen. De opgave vraagt koudwerkmatrijzenstaal (materiaal 0001), Berco Cut-draad van 0.25 mm en een beoogde oppervlaktekwaliteit van Ra 0.30 µm. Controleer de effectieve werktechnologie op de geïnstalleerde besturing voordat u enige stappen voor het snijden toewijst. De besturing berekent de offsets en de trims. De preview van de draadmiddenlijn van CamCraft gebruikt een representatieve nabewerkingsspleet van 0.005 mm.

## Posten vanuit de werkruimte voor draadvonken

1. Monteer **AGIECUT Classic 2S (template)** als de machine van de opspanning. Open in de machine-editor **EDM** en voeg een conditie toe met ID **AGIE_QN2**, rol **rough** voor voorbewerking, draaddiameter **0.25 mm** en voorbeeldspleet **0.005 mm**. Pas deze wijziging toe op de gemonteerde machine. Kies **Agie Wire EDM (AgieVision)** in de postkiezer voor draadvonken.
2. Definieer rechthoekig ruwmateriaal uitgelijnd met de assen, van hoogstens 350 × 250 mm in bovenaanzicht. Kies een dikte van het ruwmateriaal van 15, 20, 40 of 80 mm. Het ruwmateriaal en de werkoorsprong moeten samen in dat bereik passen. Controleer het geïnstalleerde referentiepunt van het werk en de beschikbare slag van de as op de besturing Agie Control. CamCraft weigert profielen met een vermelde slagbegrenzing voor X of Y, omdat het voorbeeld de volledige residente baan niet tegen die begrenzing kan controleren. Plaats de eerste, niet gedraaide werkoorsprong op de bovenkant van het ruwmateriaal. De XY-positie ervan bepaalt de coördinaten van de opgave.
3. Gebruik één gemodelleerd werkstuk en maak één **Wire Contour**. Volg voor twee tot negen stempels op hetzelfde ruwmateriaal **Groepeer opgevangen stempels** hieronder. Volg voor een matrijsopening **Een matrijsopening selecteren** hieronder. Volg voor twee openingen in één dikke plaat **Twee matrijsopeningen in één dikke plaat groeperen** hieronder. Selecteer voor een stempel het volledige stempelmodel. Gebruik een stempel met rechte zijden, verticale wanden en vlakke uiteinden op de vlakken van het ruwmateriaal. Schuine zijvlakken worden ondersteund. Laat ten minste 0.4 mm ruwmateriaal rond de nominale veelhoek. Scherpe hoeken kunnen meer ruwmateriaal nodig hebben: de post controleert ook het snijpunt van de twee offsetlijnen van de zijvlakken en de geveegde draad in die hoek. CamCraft controleert elke hoek met de gemeten offset van de voorbewerking voor de gekozen dikte van het ruwmateriaal. De marge van het ruwmateriaal omvat de draadradius van 0.125 mm. Sommige inspringende contouren worden ondersteund. Een krappe binnenhoek faalt als de offset van de voorbewerking voor de gekozen dikte van het ruwmateriaal meer dan 0.002 mm overlaat op het nominale hoekpunt. Korte segmenten en dicht bij elkaar liggende zijvlakken falen als aangrenzende banen van de voorbewerking elkaar zouden kunnen raken. De stempel moet een recht buitenste zijvlak hebben dat toelaat dat de aanloop volledig aan de afvalzijde blijft. Extra body's, geselecteerde subprofielen, gaten en stappen worden geweigerd. Selecteer een draad van 0.25 mm en conditie **AGIE_QN2**. Stel de werkvlakken in op de boven- en onderkant van het ruwmateriaal en geef aan hoe de stempel wordt opgevangen. De opvanginstelling bevestigt de ondersteuning van de stempel wanneer die wordt vrijgegeven. Houd de draad verticaal. Coniciteit, vier assen, uitbranden, expliciete nasneden, bruggetjes en modellen van de werkstukhouder worden niet ondersteund.
4. Plaats het middelpunt van een voorgeboord inrijggat van 2 mm in het afval. Het hele gat moet binnen het ruwmateriaal liggen. Laat een loodrechte nadering naar het inwendige van een recht zijvlak toe met ten minste 3 mm aanloop, en met ten minste 3 mm recht zijvlak aan elke zijde van de insteek. Genereer de bewerking.
5. Open **Post**, kies **One program** en houd de algemene postinstellingen van het programma op hun standaardwaarden. Stel onder **Wire EDM technology** voor draadvonken **Separation cut length (mm)** in op **1.0**. Bij een gesloten contour laat nul de scheiding onbepaald en blokkeert nul de post. Voor een open afsnijding, zie **Post een rechte open afsnijding**. Deze lengte geldt voor het scheidingssegment dat de besturing Agie Control genereert. Controleer de positie, de trims en de vrijgavevolgorde ervan in de opgavepreview van de besturing. Voer de bovenliggende map en een nieuwe **Job folder name** in, zoals `PUNCH40`. Gebruik maximaal acht hoofdletters of cijfers, te beginnen met een letter. De post publiceert de volledige directory na validatie. Om een eerdere opgave te behouden, geeft u de nieuwe opgave een andere naam.

### Een matrijsopening selecteren

Gebruik een behouden dikke plaat van 20 mm met één doorlopende opening, vlakke eindvlakken en verticale wanden. Andere dikten van de dikke plaat worden geweigerd: de besturing heeft de matrijscyclus alleen bij 20 mm gecontroleerd. Kies op het tabblad **Geometry** van de draadcontour **Edges** en dubbelklik op één rand van de bovenrand van de opening om de hele bovenrand te nemen, of klik de verbonden randen ervan één voor één aan met Ctrl+klik of Shift+klik. Stel de draadzijde in op **Die** en stel **Freed piece captured** in wanneer de opspanning de vrijgekomen prop vasthoudt. CamCraft vergelijkt de geselecteerde bovenrand met de opening over de volledige hoogte van de dikke plaat. Een blinde kamer, een buitenrand of een onvolledige bovenrand wordt geweigerd.

De afgeronde hoeken van een vast lichaam (een STEP-model) worden als bogen geschreven. CamCraft leest elke boog terug uit het raster van het model, zoals de Wire Contour dat doet, en het ISO-object heeft dezelfde `G03`-NC-regels als voor een tekening van de opening. Dan gelden de voorwaarden van **Matrijsopening uit een DXF-keten van lijnen en bogen**. Als de bogen niet geschreven kunnen worden, gebruikt CamCraft de facetten als rechte wanden, en een afwijzing zegt ook waarom de bogen niet zijn geschreven.

Een opening van rechte wanden moet convex zijn. De besturing past op een matrijs een offset naar de binnenkant van de opening toe, zodat elke hoek van de opening een binnenhoek van de dikke plaat is. Elke hoek faalt als de offset van de voorbewerking van de rij van 20 mm (0.245 mm) meer dan 0.002 mm overlaat op het nominale hoekpunt. Een haakse hoek faalt. De facetten van een raster, zoals aan de gefacetteerde uiteinden van het voorbeeld, slagen wanneer ze lang genoeg zijn om hun voorbewerkingshoeken uit elkaar te houden. Laat ten minste 0.4 mm van de dikke plaat en van het ruwmateriaal over tussen elke wand en de rand van het ruwmateriaal.

Plaats het volledige inrijggat van 2 mm binnen de opening. CamCraft gaat de dichtstbijzijnde rechte wand binnen die ten minste 3 mm aanloop vanaf het gat heeft en ten minste 3 mm rechte wand aan elke zijde van de loodrechte insteek. Het insteekpunt blijft ten minste 0.4 mm van elke andere wand. Het ISO-object vermeldt de nominale opening linksom vanaf de insteek, en het script van de opspanning vermeldt de matrijszijde (`c_die`).

### Twee matrijsopeningen in één dikke plaat groeperen

Gebruik één behouden dikke plaat met precies twee doorlopende openingen, één opspanning, ruwmateriaal van 20 mm en dezelfde draadconditie **AGIE_QN2** voor beide bewerkingen. De dikke plaat moet het enige model zijn, zonder geplaatste tekening. Maak één **Wire Contour** voor elke opening. Selecteer de bovenrand van elke opening, voer binnen die opening het eigen inrijggat in en bevestig de opvang van de prop. Elke opening moet voldoen aan de regels van **Een matrijsopening selecteren** hierboven. Laat een vrije strook van de dikke plaat langs X of Y tussen de twee snijgebieden. Het snijgebied van elk werk omvat de opening, het inrijggat ervan, de aanloop van 3 mm, de verste hoek van de voorbewerking en de draadradius van 0.125 mm. Genereer beide bewerkingen en post naar een nieuwe opgavemap met een naam van maximaal zeven tekens. CamCraft weigert een stempel en een matrijs in één groep, dezelfde opening tweemaal geselecteerd, een dikke plaat met een ander aantal openingen en AGIE_BERCO_RA035.

Voer het oorspronkelijke voorbeeld met twee openingen uit vanaf de projectroot.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

De map `DUODI20` bevat twee ISO-bestanden, één SBR en één SBL. Het linker werk `CUT1` heeft het inrijgpunt op X−35.5 Y0. Het rechter werk `CUT2` heeft het inrijgpunt op X24.5 Y0. Beide werken vermelden de matrijszijde (`c_die`) en verwijzen naar één kwaliteit CCB030. Wijs de rij TECCUT aan elk werk toe.

In de offline controle van de besturing toonde elk werk **Matrijs** en `CCB030[4]` na TECCUT, met offsets van 0.245, 0.155, 0.140 en 0.134 mm binnen de eigen opening. De formele controle meldde geen fouten. De plot sneed eerst de hoofdgang van beide openingen, daarna de twee scheidingen van 1 mm, daarna de drie trims van `CUT1` en de drie trims van `CUT2`. Geen snijdende beweging kruiste de dikke plaat tussen de openingen. Ondersteun beide proppen voordat de besturing elke scheidingssectie vrijgeeft. Controleer elke inwaartse offset en de vrijgave van beide proppen in de preview van de besturing voordat u de opgave uitvoert.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2-offsets per dikte van het ruwmateriaal

De besturing Agie Control berekende deze offsets van de draadmiddenlijn op de rechte buitenste zijvlakken van een synthetische rechthoekige stempel. Alle afmetingen zijn in millimeters. De AgieVision-opgave stuurt nominale geometrie. De residente technologie past elke offset toe. De controle van de post noemt de offsets van de gekozen dikte. Controleer ze in de besturing vóór GRAFICHECK en FORMALCHECK.

| Dikte van het ruwmateriaal | Voorbewerking | Trim 1 | Trim 2 | Trim 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

De controle van de veiligheidsafstand rondt de offset van de voorbewerking plus de draadradius naar boven af tot de volgende tiende van een millimeter. Voor deze vier dikten geeft dit 0.4 mm op een recht zijvlak. Bij een spitse hoek controleert de post het verstek voor die dikte afzonderlijk. Andere dikten worden geweigerd. Ze hebben hun eigen metingen van de besturing nodig.

### Ra 0.35 µm aanvragen voor één stempel van 20 mm

Voor één stempel met een gesloten veelhoek in koudwerkmatrijzenstaal van 20 mm kunt u kwaliteit **CCB035** aanvragen in plaats van CCB030. Voeg een conditie van de gemonteerde machine toe met ID **AGIE_BERCO_RA035**, rol **rough** voor voorbewerking, draaddiameter **0.25 mm** en voorbeeldspleet **0.005 mm**. Selecteer **AGIE_BERCO_RA035** in het conditieveld van de draadcontour. Het projectbestand behoudt de selectie. De opgave vraagt **Ra 0.35**, **Te 1.50** en **Tkm 1.00**, met de snelheidsoptie (**Snelheid** op de besturing) ingeschakeld en de andere twee opties uitgeschakeld. De opgave activeert geen technologie: na het importeren toont het werk **CCB035[0]**. Alle andere bestanden van de opgave zijn dezelfde als voor CCB030.

Op de offline besturing toont de TECCUT-kop voor deze aanvraag **TYPE:VS**, en TECCUT selecteert vooraf de Ra 0.35-technologie **`estbca25nsn060b035020`**. Identificeer de technologie aan deze naam. Het getal in de eerste TECCUT-kolom is een overeenkomstafstand die met de aanvraag verandert; het is geen rijnummer. Met deze toegewezen technologie heeft het werk **5 gangen** (de hoofdsnede en vier trims) bij deze offsets: **0.234, 0.189, 0.154, 0.139 en 0.129 mm**. De laatste trim loopt in de richting van de hoofdsnede en eindigt op het vlak van de contour. Als de kop, de voorgeselecteerde technologie, het aantal gangen of de offsets afwijken, stop dan en snijd niet. Ra is de gevraagde waarde; alleen een fysieke snede kan het oppervlak meten.

CamCraft weigert AGIE_BERCO_RA035 voor andere materiaaldiktes, een matrijsopening, een open afsnijding, een stempelgroep en een DXF-cirkel of renbaan. Er wordt geen bestand geschreven. Gebruik AGIE_QN2 voor die jobs.

Voer `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` uit naar een nieuwe map `FINE20`.

### Vraag Cobra Cut D 0.25 mm aan voor één stempel van 40 mm

Voor één gesloten polygoonstempel in koudwerkstaal van 40 mm kunt u draad Cobra Cut D 0.25 mm gebruiken. Voeg een gemonteerde machineconditie toe met rol **rough** (voorbewerking), draaddiameter **0.25 mm** en previewspleet **0.005 mm**, en selecteer die in het contourconditieveld Wire Contour. Elke conditie vraagt een eigen kwaliteitsnaam:

| Conditie | Kwaliteit | Aanvraag | Gangen | Offsets in mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, drie opties uitgeschakeld | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, drie opties uitgeschakeld | 3 | 0.245, 0.165, 0.140 |

Het stuk en het werk stellen beide de draad **Cobra Cut D 0.25** in. De job behoudt de scheiding van 1 mm. CamCraft gebruikt de eerste offset van de kwaliteit voor zijn controles van de veiligheidsafstand bij de voorbewerking. De offsets komen uit twee synthetische offline jobs. Het zijn bewegingswaarden; alleen een fysiek stuk kan het oppervlak meten. Controleer, voordat u TECCUT toewijst, of de besturing Cobra Cut D 0.25, de gevraagde kwaliteit en het aantal gangen toont. Als er één afwijkt, stop dan en snijd niet.

CamCraft weigert AGIE_COBRA_RA030 en AGIE_COBRA_RA070 voor andere materiaaldiktes, een matrijsopening, een open afsnijding, een stempelgroep en een DXF-cirkel of renbaan. Er wordt geen bestand geschreven.

## Probeer de synthetische stempel

Voer vanuit de projectroot het meegeleverde script uit met een lokale CamCraft-desktop-CLI-build.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Het script importeert een originele rechthoekige stempel van 40 × 20 × 20 mm, plaatst die in materiaal van 80 × 60 × 20 mm en zet het inrijgpunt op X−30 Y0. Zijn postaanroep selecteert de scheidingssnede met `options: {separationLengthMm: 1.0}`. De bovenkant van het materiaal is Z0 in de job. De map `PUNCH40` bevat de nominale contour in `PUNCH40.ISO`, zijn importreferentie in `PUNCH40.SBR` en het stuk, het startpunt en de gevraagde kwaliteit in `PUNCH40.SBL`. Bestaande bestemmingen worden geweigerd. Wijzig de uitvoernaam van het script om een andere job te maken.

Voer voor een schuine insteek `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` uit met een nieuwe bestemming `POLY20`. Deze vijfhoekige stempel heeft een schuin insteekvlak van 3:4. Zijn inrijggat op X−20.5 Y6 nadert X−12.5 Y0 loodrecht op het midden van dat vlak.

Voer `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` uit voor een insteekvlak van 7:10. De job `SLOPE20` behoudt het geboorde gat op X−20.5 Y6. Zijn loodrechte insteek valt tussen ISO-coördinaten met vijf decimalen. CamCraft kan de insteek tot 0.00001 mm naar het afval verplaatsen, met behoud van de aanloop, de scheidingsruimte en de veiligheidsafstand van de voorbewerkingsgang. Beide jobs openen met nul erosiestappen, zoals de rechthoekige job.

Voer `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` uit voor een inspringende inkeping van 20 mm breed en 1 mm diep. De job `NOTCH20` steekt in op X−20 Y0 vanuit het gat op X−30 Y0. De nominale punt van de inkeping ligt op X0 Y9. De job opent met nul erosiestappen, zoals de andere jobs.

Voer `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` uit voor een matrijsopening. Het script selecteert de volledige bovenrand van een dikke plaat van 60 × 60 × 20 mm in materiaal van 70 × 70 × 20 mm. De opening met 38 zijden heeft rechte wanden op X±12.5 en gefacetteerde halfronde uiteinden. De job `DIE20` steekt de wand in op X−12.5 Y0 vanuit het gat op X−5.5 Y0. Zij opent met nul erosiestappen. Het opspanningsscript ervan is de stempelopspanning met de matrijszijde.

## Groepeer opgevangen stempels

Gebruik één opspanning met materiaal van 20 mm en twee tot negen volledige gemodelleerde stempels. Maak een **Wire Contour** voor elke stempel. Selecteer voor allemaal het stempelmodel, de draadzijde **Punch** en hetzelfde draadgereedschap en dezelfde conditie **AGIE_QN2**. Geef elke bewerking een eigen inrijggat, en bevestig de opvang apart voor elke stempel. Elk model moet de stempel van één bewerking zijn. Een ander model, een geplaatste tekening, een matrijsopening, een open afsnijding of een tiende bewerking wordt geweigerd.

Houd een vrije strook langs X of Y tussen de volledige snijgebieden van elk paar stempels, ook van twee stempels die in het programma niet naast elkaar liggen. Het gebied van elke stempel omvat de body, het inrijggat, de aanloop van 3 mm, de verste hoek van de voorbewerking van de rij van 20 mm en de draadradius van 0.125 mm. CamCraft weigert de job wanneer twee gebieden niet gescheiden zijn, en het bericht noemt de twee werken. Deze controle kan sommige veilige geneste of diagonale indelingen weigeren.

Kies een nieuwe jobnaam van maximaal zeven letters en cijfers. De post voegt voor elk ISO-object één cijfer aan de naam toe, bijvoorbeeld `PAIR201.ISO` en `PAIR202.ISO`. De ene SBR vermeldt alle ISO-objecten, en de ene SBL heeft één groep met de werken `CUT1`, `CUT2` enzovoort in de volgorde van het programma. Alle werken gebruiken de oorsprong van het materiaal en de ene gevraagde kwaliteit. Elk werk opent met nul erosiestappen. Wijs TECCUT aan elk werk toe. Controleer in de preview van de besturing de volgorde van profiel en scheiding en het inrijggat van elk werk. De besturing kan de profielgangen van alle stempels voltooien voordat zij hun scheidingssneden start.

Voer het originele voorbeeld uit vanaf de repositoryroot:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

De linker rechthoekige stempel start op X-30 Y0. De rechter vijfzijdige stempel start op X1 Y0. Kopieer alle vier de bestanden van de map `PAIR20` samen.

Het voorbeeld met drie stempels schrijft een job `TRIO20` van vijf bestanden. Het rastervoorbeeld plaatst negen rechthoekige stempels op een steek van 32 mm op materiaal van 120 × 100 × 20 mm en schrijft elf bestanden in de map `NINE20`. Elke stempel start 13 mm links van zijn middelpunt.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Post een rechte open afsnijding

Gebruik koudwerkstaal van 20 mm, Berco Cut 0.25 mm en AGIE_QN2. Modelleer de behouden body als één prisma over de volle hoogte. Selecteer de rechte wandrand evenwijdig aan X of Y die de tegenoverliggende vlakken van het rechthoekige materiaal bereikt. Kies in **Geometry** **Left** of **Right** zodat de snijvoeg aan de afvalzijde ligt terwijl de geselecteerde keten wordt doorlopen. Vink **Start hole stated** uit. De AgieVision-post verlengt elk uiteinde van de nominale snede 4 mm buiten het materiaal. Hij gebruikt aan elk uiteinde een aparte loodrechte aanloop.

Klem beide resulterende stukken onafhankelijk van elkaar vast. Houd de klemmen vrij van de volledige draadbaan, de staarten van 4 mm en beide aanlopen van 3 mm. De voorbewerkingsgang snijdt het afvalstuk af vóór drie verdere trims. Een opvanger alleen is niet genoeg: het afvalstuk kan dan nog bewegen. Centreer het materiaal op de middelpunten van de geïnstalleerde X- en Y-slagen. Bevestig in **Passes** **Both pieces clamped through all passes** en **Stock centered in installed XY travel**. De post controleert de staarten buiten het materiaal, de aanlooppunten, de oorsprong van het werk en de omhullende van de draad ten opzichte van de gecentreerde slag van 350 × 250 mm. Hij gebruikt de offset van de voorbewerking van de rij van 20 mm (0.245 mm) plus de draadradius van 0.125 mm. Gebruik een veiligheidsafstand voor de uitloop van 3.6 mm of minder.

Kies **Agie Wire EDM (AgieVision)** (draadvonken), zet **Separation cut length (mm)** op nul en kies een nieuwe uitvoermap. De controller wisselt bij opeenvolgende gangen de bewegingsrichting over het stuk af. Na TECCUT liggen de vier gangen van de rij van 20 mm offset 0.245, 0.155, 0.140 en 0.134 mm naar het afval. Inspecteer de formele controle en de geplotte vier snijgangen vóór het bewerken.

Voer een van beide originele voorbeelden uit vanaf de repositoryroot:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

De voorbeelden selecteren tegenoverliggende zijden van synthetisch materiaal van 80 × 60 × 20 mm. Elk schrijft één AgieVision-job, genaamd `LOWER20` of `UPPER20`. Elke job opent met nul erosiestappen en geen scheidingssnede. De linker job heeft de zijde `c_left` en de rechter job heeft `c_right`. Het insteekpunt `stp1` en het uitgangspunt `stp2` liggen 4 mm voorbij tegenoverliggende vlakken van het materiaal en 3 mm aan de afvalzijde van de lijn. Wijs de passende TECCUT-rij op de besturing toe vóór de formele controle.

## Stempel uit een DXF-cirkel of renbaan

Maak blokmateriaal met een dikte van 20 mm, importeer één DXF-profiel en plaats het op de bovenkant van het materiaal. Maak een verticale **Wire Contour** voor een opgevangen stempel. Selecteer in **Geometry** de gesloten keten van de stempelomtrek. De keten moet één DXF `CIRCLE` zijn, of een renbaan van twee rechte lijnen en twee halfronde `ARC` entiteiten die tangent zijn, met dezelfde straal. De rechte zijden moeten ten minste 6 mm lang zijn. Overige geometrie van de tekening moet vrij van de snede blijven.

De generator en de wetten van de draad gebruiken een polygoon die elke echte boog insluit binnen 0.000025 mm. Het AgieVision-ISO-object heeft de nominale bogen: `G03`-NC-regels met de exacte boogmiddelpunten als incrementele `I`- en `J`-waarden. De besturing past de eigen offset van de draad toe. Het opspanningscript is dat van de gemodelleerde stempel.

De AgieVision-opgave heeft deze beperkingen:

- De renbaan heeft rechte zijden evenwijdig aan X of Y. Plaats het inrijggat minstens 3 mm buiten een rechte zijde, met minstens 3 mm van die zijde aan elke kant van de loodrechte insteek.
- De cirkel heeft een straal van 6 tot 15 mm. Plaats het inrijggat op een horizontale of verticale straal, minstens 3 mm voorbij de cirkel. Het ISO-object begint op dat punt van de cirkel en heeft twee halve cirkels. De besturing past de scheiding van 1 mm langs de cirkel toe.
- De middelpunten, de straal en de boogeinden moeten op het ISO-raster met vijf decimalen liggen.
- Het materiaal moet minstens 0.4 mm voorbij elk boogextremum hebben, en het volledige gat moet binnen het materiaal liggen. De rest van de tekening moet buiten hetzelfde gebied blijven.

Matrijsopeningen met bogen, andere materiaalhoogten en groepen worden geweigerd. Voer de oorspronkelijke voorbeelden uit vanaf de root van de repository, elk met een nieuwe bestemming:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

De `RACE20`-opgave heeft een renbaan van R10, verplaatst en 90 graden gedraaid, met de middelpunten van de kappen op X−6 Y1 en X10 Y1. De `CIRCLE20`-opgave heeft een cirkel van R10 met het gat op X−17 Y0. De `NORTH15`-opgave heeft een cirkel van R15 met het gat op X0 Y22.

## Stempel uit een convexe DXF-lus van tangente lijnen en bogen

Een gesloten DXF-keten van `LINE`- en `ARC`-entiteiten die geen cirkel of renbaan is, kan ook een stempel zijn. Selecteer de keten zoals voor een renbaan. Deze voorwaarden gelden:

- Elke overgang moet tangent zijn, en de lus moet convex zijn: elke boog draait linksom rond de stempel, over hoogstens 180 graden. De bogen kunnen verschillende stralen van 0.5 tot 20 mm hebben.
- De lus heeft minstens één rechte zijde en hoogstens 128 segmenten.
- Minstens één rechte zijde is evenwijdig aan X of Y. Plaats het inrijggat minstens 3 mm buiten die zijde, met minstens 3 mm van die zijde aan elke kant van de loodrechte insteek. De andere zijden kunnen schuin zijn.
- Alle overgangen en boogmiddelpunten moeten op het ISO-raster met vijf decimalen liggen. De post controleert het exacte kwadraat van de straal aan beide einden van elke boog en de tangentrichting bij elke overgang in rastereenheden.
- Het materiaal moet minstens 0.4 mm voorbij elk extremum van de lus hebben, en het volledige gat moet binnen het materiaal liggen. De rest van de tekening moet buiten hetzelfde gebied blijven.

De generator en de wetten van de draad gebruiken een polygoon die, met ten hoogste 2,048 (tweeduizend achtenveertig) hoekpunten, elke echte boog insluit binnen 0.000025 mm. Het AgieVision-ISO-object behoudt elk nominaal eindpunt en elk boogmiddelpunt. De besturing past de eigen offset van de draad toe op elke boog en elke rechte.

Voer de oorspronkelijke voorbeelden uit vanaf de root van de repository, elk met een nieuwe bestemming:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

De `ROUND20`-opgave heeft vier hoekbogen met afwisselende stralen van 6 en 4 mm, en het gat op X0 Y−21. De `THREEARC`-opgave heeft drie bogen van R5 die ongeveer 143.13, 126.87 en 90 graden bestrijken, een schuine rechte zijde, en het gat op X12 Y−12.

## Matrijsopening uit een DXF-keten van lijnen en bogen

Een gesloten DXF-keten van `LINE`- en `ARC`-entiteiten kan één matrijsopening zijn in een dikke plaat van 20 mm. De opening kan inspringend zijn: delen van de dikke plaat kunnen erin uitsteken. Stel de draadzijde in op **Die**, selecteer de keten zoals voor een stempel, plaats het inrijggat binnen de opening en stel **Freed piece captured** in. Deze voorwaarden gelden:

- Elke boog sluit tangentiaal aan op zijn buren. Alleen twee rechte wanden kunnen elkaar in een scherpe hoek ontmoeten.
- Een scherpe hoek waar de dikke plaat in de opening uitsteekt, wordt geaccepteerd: de besturing draait de draad eromheen. Een scherpe binnenhoek van de dikke plaat faalt als de offset van de voorbewerking (0.245 mm) meer dan 0.002 mm bij het hoekpunt overlaat. Gebruik daar een afronding.
- Een boog die linksom draait in de linksom lopende opening (een inwendige afronding van de dikke plaat) moet een straal hebben die groter is dan de offset van de voorbewerking, 0.245 mm. De besturing weigert een kleinere boog niet: ze laat die boog weg uit elke gang waarvan de offset groter is en gaat over tot het snijden van een scherpe hoek. CamCraft weigert die boog. Alle bogen hebben stralen van 0.5 tot 20 mm.
- Wanden die niet elkaars buren zijn, blijven meer dan twee offsets van de voorbewerking plus de langste hoek van de voorbewerking van elkaar, ongeveer 1 tot 1.2 mm.
- Minstens één rechte wand is evenwijdig aan X of Y. Plaats het gat minstens 3 mm binnen die wand, met minstens 3 mm van de wand aan elke kant van de loodrechte insteek. Het volledige gat van 2 mm is meer dan 1 mm van elke wand verwijderd, en de rechte aanloop blijft meer dan 0.4 mm van elke andere wand verwijderd. CamCraft gaat de dichtstbijzijnde dergelijke wand binnen.
- Alle overgangen en boogmiddelpunten moeten op het ISO-raster met vijf decimalen liggen, met gelijke kwadraten van de stralen aan beide einden van elke boog. De besturing verplaatst het middelpunt van een boog waarvan de stralen licht verschillen en plot geen baan wanneer ze meer verschillen.
- Laat minstens 0.4 mm van de dikke plaat over tussen elke wand en elk boogextremum van de opening en de rand van het ruwmateriaal. Andere geometrie van de tekening mag de opening niet raken of binnengaan.

Het ISO-object vermeldt de nominale opening linksom vanaf de insteek met `G01`-, `G02`- en `G03`-NC-regels en incrementele `I`/`J`-middelpunten. Het opspanningscript is de matrijsopspanning (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

De `REENT20`-opgave heeft hoeken van R2, een tand met twee scherpe punten op de rechterwand, een tong met een ronde punt van R4 op de bovenwand, en het gat op X0 Y−7. Op een offline kopie van de besturingssoftware werd de opgave met nul stappen geïmporteerd, nam zij de TECCUT-rij voor 20 mm en doorstond zij FORMALCHECK. De plot toonde de voorbewerkingsgang binnen de opening, een concentrische boog voor elke afronding, een ronde draai bij elke tandpunt en de scheiding van 1 mm vóór de insteek.

## Open de opgave in de besturing Agie Control

Houd alle bestanden van de map van de opgave bij elkaar. Een stempelgroep heeft één ISO-object voor elk werk: importeer elk daarvan. Open in het bestandsbeheer van de besturing **Imp/exp** en importeer het ISO-object in **ISO Sys**. Importeer daarna de SBL in **SBL Sys** en houd de bijbehorende SBR naast de SBL. Kies in de werkstuklijst **New workpiece → Script Files**, selecteer de geïmporteerde SBL en bevestig met **OK**.

Selecteer het nieuw aangemaakte stuk. Na een herhaalde import kan een eerder stuk zijn bewerkingsstappen behouden. Stem de ISO-geometrie en het inrijggat van het nieuwe werk af op de opspanning. Controleer dat het nieuwe werk **[0]** toont. Op dit punt hoort **FORMALCHECK** ongedefinieerde technologie te melden.

1. Open **Work Details** op het nieuwe werk. Controleer staal **0001**, draad **Berco Cut 0.25**, de materiaalhoogte die u hebt gekozen (**15**, **20**, **40** of **80 mm** voor een stempel, **20 mm** voor een matrijs) en de effectieve werkkwaliteit. De gevraagde **CCB030**-waarden zijn **Ra 0.30**, **Te 1.50** en **Tkm 1.00**, met drie opties uitgeschakeld. Voor **CCB035** is de gevraagde Ra **0.35** en de snelheidsoptie is ingeschakeld. Controleer de twee opties die de besturing toont. Een residente kwaliteit met dezelfde naam kan andere waarden bevatten.
2. Als een zichtbare waarde afwijkt, gebruik **Quality → Define** op dit werk om de gevraagde waarden te selecteren. Bevestig de effectieve instellingen voordat u verdergaat.
3. Open **Technology**, selecteer **TECCUT** en kies **Assign** op de passende rij. Inspecteer de gegenereerde stappen. De offsets van de voorbewerking en van het trimmen moeten overeenkomen met de rij van de geselecteerde materiaaldikte in [QN2-offsets per materiaaldikte](#qn2-offsets-by-stock-thickness), in die volgorde. De review van de post noemt dezelfde vier offsets. Controleer voor **CCB035** in plaats daarvan de technologienaam en de vijf offsets onder **Ra 0.35 µm aanvragen voor één stempel van 20 mm**. Een matrijs van dikke plaat en een open afsnijding zijn altijd 20 mm dik, dus gebruiken ze de rij van 20 mm. Voor materiaal van 20 mm zijn de offsets **0.245, 0.155, 0.140 en 0.134 mm**.
4. Voer **FORMALCHECK** uit. Inspecteer fouten en waarschuwingen. Sla het stuk op en voer **GRAFICHECK** uit. Controleer het geïnstalleerde XY-referentiepunt en de slag, de nadering vanuit het gat en de correctie: buiten een stempel, binnen een matrijsopening. Controleer de scheidingssectie van 1 mm, de volgorde van het trimmen en de steun voor het lossen van de stempel of het uitvalstuk. CamCraft geeft geen commando voor een handmatige pauze vóór de scheidingssnede.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=nl&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=nl&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).
