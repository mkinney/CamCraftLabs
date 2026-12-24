+++
title = "Van model tot machine"
description = "Hoe een werkstuk van een 3D-model naar een bewegende machine gaat: CAD, CAM, postprocessor, besturing en machine, en welke plaats het machinebestand (.mch) en de postprocessor (.cps) daarin hebben."
weight = 0
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina beantwoordt de vragen die nieuwe gebruikers het eerst stellen. Wat is een postprocessor? Waarin verschilt die van het machinebestand? Welke postprocessor hoort bij mijn besturing? Welk bestand neem ik mee uit mijn CAD-programma? Waar hoort 3D-printen thuis? Elke sectie verwijst naar de pagina met de details.

<a id="the-five-steps"></a>

## De vijf stappen

Een werkstuk doorloopt vijf stappen. Elke stap geeft één ding door aan de volgende.

| Stap | Wat het doet | Voorbeelden | Geeft door |
|---|---|---|---|
| 1. **CAD** | Tekent de vorm. Weet niets van gereedschappen of machines. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Stelt ruwmateriaal, werkstukopspanning, gereedschappen en bewerkingen in. Genereert de gereedschapsbaan en controleert die daarna op ongewenst insnijden in het werkstuk en op botsingen. | CamCraft | CL-data (in het project), opgeslagen als `.cc` |
| 3. **Post** | Zet de neutrale gereedschapsbaan om in het G-code-dialect van één besturing: woorden, getalnotatie, programmakop, gereedschapswissel, koelvloeistof. | De `.cps`-postprocessors die CamCraft meelevert | G-code (`.nc` en andere extensies) |
| 4. **Besturing** | Leest de G-code regel voor regel en stuurt de motoren aan. Elk merk spreekt zijn eigen dialect en weigert wat het niet kent. | PathPilot, Mach3 en Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Het lopende programma, met de offsets van de operator |
| 5. **Machine** | Assen, spil of draad, gereedschapswisselaar, draaitafel. De grootte en de limieten van de machine bepalen wat mogelijk is. | Tormach, Sienci AltMill, Haas | Spanen (of vonken) |

CamCraft dekt stap 2 en 3. Een CAD-programma dekt stap 1. Stap 4 en 5 zijn de zaak van de werkplaats: de besturing komt met de machine mee.

De postprocessor is een vertaler en niets meer. Als de gereedschapsbaan fout is, schrijft de postprocessor getrouw foute code. Daarom controleert CamCraft het programma voordat het de postprocessor uitvoert. Zie [Postprocessing](@/guide/check-and-post/posting.md) en [Eigenaardigheden van postprocessor en machine](@/guide/fundamentals/post-and-machine.md).

## Conversationeel: de kortere weg aan de machine

**Conversationeel programmeren** slaat stap 1 tot en met 3 over. Aan de besturing vult de operator een formulier in voor een eenvoudige klus (een blok vlakfrezen, een rechthoekige pocket frezen, een steekcirkel boren, schroefdraad snijden) en de besturing schrijft zelf de G-code. Er is geen CAD-model, geen CAM en geen postprocessor.

- **Geschikt voor:** snelle enkelstuks en eenvoudige vormen. Het gaat snel aan de machine en er is geen computer nodig.
- **Gebruik liever CAD en CAM voor:** echte 3D-vormen, veel bewerkingen, herhaalstukken en alles wat u wilt simuleren en op ongewenst insnijden wilt controleren voordat u gaat verspanen.

Voorbeelden van conversationele besturingen zijn PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS en de conversationele kant van een Sodick-besturing voor draadvonken. Veel werkplaatsen gebruiken beide: conversationeel voor snel werk, CAM voor de rest. CamCraft vervangt geen conversationele besturing.

## Soorten CNC-machines

De vijf stappen zijn voor elk soort machine gelijk. Wat verschilt, is hoe de machine materiaal verwijdert, en dus welke bewerkingen, welk machinebestand en welke postprocessor u nodig hebt. [Machinetypen](@/guide/check-and-post/machines.md) geeft een overzicht van wat elk soort toelaat.

| Soort | Verwijdert materiaal met | Voorbeeldmachines | In CamCraft |
|---|---|---|---|
| Freesmachine (3-assig) | een draaiende frees, het werkstuk staat vast | Tormach 770MX en 1100MX, Haas VF-2, Makera Carvera, LinuxCNC-freesmachines | Ja |
| Freesmachine met een 4e of 5e as | een frees plus een draaitafel of zwenkkop | Tormach met een microARC 4 | Ja: 3+1, 4-assig en 5-assig (zie [Meerassig](@/guide/multi-axis/_index.md)) |
| Router | een snelle spil boven een grote vlakke tafel | Sienci AltMill, Tormach 24R | Ja |
| Draaibank | een vast gereedschap, het werkstuk draait | Tormach 8L, 15L, 15LX | Ja: draaien (zie [Draaien](@/guide/operations/operations-turning.md)) |
| Plasma | een elektrische boog door plaatmetaal | Tormach 1300PL | Ja (zie [Plasma](@/guide/operations/operations-plasma.md)) |
| Waterstraal | een hogedrukstraal van water en abrasief | Machinebestanden voor waterstraalsnijden die u zelf schrijft | De bewerking Waterjet Profile en de postprocessor `waterjet-iso.cps`. Er wordt geen machinebestand voor waterstraalsnijden meegeleverd. Zie [Waterstraalsnijden](@/guide/operations/operations-waterjet.md). |
| Draadvonken | vonken van een dunne draad, het werkstuk in water | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Ja: Wire Contour. De postprocessors voor draadvonken staan onder [Postprocessing](@/guide/check-and-post/posting.md#post-processors). Zie [EDM](@/guide/operations/operations-edm.md). |
| Zinkvonken | vonken van een gevormde elektrode | Elke zinkvonkmachine met woorden in ISO-stijl | Een algemeen sjabloon `sinker-edm.mch` en de postprocessor `sinker-iso.cps`. U vult zelf de EDM-codes in. |

## 3D-printen is een andere route

Om een werkstuk te **printen** in plaats van het te verspanen, is de keten **CAD, dan STL (of 3MF), dan een slicer, dan de printer**. De slicer snijdt het model in lagen en schrijft de G-code voor de printer. Dit valt **buiten het werkterrein van CamCraft**. CamCraft maakt gereedschapsbanen om te verspanen, geen lagen om te printen.

- **Opensourceslicers:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Commerciële slicers:** Simplify3D. Voor resinprinters: Lychee Slicer en Chitubox.

De meeste printerfabrikanten verwijzen u naar een van deze. Gebruik de slicer die een profiel voor uw printer heeft.

<a id="design-files-native-and-neutral"></a>

## Ontwerpbestanden: native en neutraal

Elk CAD-programma slaat zijn eigen **native** bestand op. Dat bevat de volledige modelleergeschiedenis (schetsen, extrusies en afrondingen die u nog kunt bewerken). Een **neutraal** bestand zoals STEP bevat alleen de uiteindelijke vorm, zodat elk programma het kan lezen.

| Bestand | Van | Soort | Opent in CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Native | Ja, rechtstreeks |
| `.step`, `.stp` | Elk CAD-programma (export) | Neutraal, alleen de vorm | Ja, rechtstreeks |
| `.f3d` | Fusion | Native | Nee. CamCraft weigert het bestand en noemt het daarbij bij naam. Exporteer STEP of converteer het met Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Native | Nee. Exporteer STEP of converteer het met Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Native | Nee. Exporteer STEP of converteer het met Dutchman. |
| `.stl`, `.obj` | 3D-printen, scans | Alleen driehoeken | Ja, maar er zijn geen echte krommen of vlakken. Zie [Eerste keer starten](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D-tekeningen | 2D-profielen | Ja, als profiel op het ruwmateriaal. Zie [Een DXF-profiel plaatsen](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logo's, borden | 2D-vectorafbeeldingen | Ja, als profiel op het ruwmateriaal, via de `import_svg`-opdrachten van MCP en script. Het desktopvenster heeft nog geen menu-item voor SVG. |

Er zijn twee routes vanuit het CAD-programma van iemand anders:

- **STEP exporteren.** Alleen de vorm blijft behouden, en het werkt overal.
- **Converteren met Dutchman.** De bewerkbare geschiedenis blijft behouden in SolidCraft.

**Dutchman** is een aparte converter van native CAD-bestanden naar SolidCraft-ontwerpen. Het leest native bestanden uit verschillende CAD-programma's en schrijft een SolidCraft-ontwerp (`.sc`). Het behoudt bewerkbare kenmerken waar die een tegenhanger hebben, en het behoudt de uiteindelijke vorm waar dat niet zo is. Daarna bewerkt SolidCraft het ontwerp en verspaant CamCraft het werkstuk. Dutchman is in een vroeg stadium van ontwikkeling: controleer in het resultaat wat er is overgekomen. Het is geen onderdeel van CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Wie dekt welke stappen

| Pakket | CAD | CAM | Post | Besturing | Machine | Opmerking |
|---|---|---|---|---|---|---|
| SolidCraft en CamCraft | Ja | Ja | Ja | | | Twee apps. CamCraft opent `.sc` en STEP rechtstreeks en levert zijn eigen postprocessors mee. |
| Fusion | Ja | Ja | Ja | | | Eén app voor ontwerp, CAM en postprocessors. |
| SolidWorks en een CAM-invoegtoepassing | Ja | Ja | Ja | | | CAD van SolidWorks. CAM en postprocessors van de invoegtoepassing. |
| Tormach en PathPilot | | | | Ja | Ja | De machinefabrikant levert de besturing mee. PathPilot is gebaseerd op LinuxCNC. |
| Mach3 of Mach4 | | | | Ja | | Een besturingsprogramma op een pc voor veel hobbymachines en omgebouwde machines. Er is een motionkaart voor nodig. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Machinebestand en postprocessor: welke vraag elk beantwoordt

Beide bestanden beschrijven de machinekant, maar voor verschillende lezers. Het **machinebestand** is voor CamCraft. De **postprocessor** is voor de besturing.

**Machinebestand (`.mch`): "Wat kan deze machine fysiek?"**

- Slag en limieten van de assen (X, Y, Z, rotatieassen A en B, draadassen U en V).
- Kinematica: waar een rotatieas zit en in welke richting die draait.
- Bereik van het spiltoerental, vermogen en limieten voor de voeding.
- Grootte van de gereedschapswisselaar.
- Voor draadvonken: de EDM-codes en de draadgegevens van de machine.
- Welke postprocessor CamCraft ervoor aanbiedt, als het bestand er een vermeldt.

CamCraft gebruikt het om te plannen en te controleren. Het weigert een baan die de machine niet kan bereiken. **Show work envelope** tekent de slag van de machine als een omtrek in de weergave. Een voorbeeld is `assets/machines/tormach-770mx-microarc4.mch`. Zie [Machinetypen](@/guide/check-and-post/machines.md).

**Postprocessor (`.cps`): "Hoe wil deze besturing het geschreven hebben?"**

- G-, M- en T-woorden, en welke daarvan de besturing accepteert.
- Getalnotatie (decimale punt, cijfers, inch of mm).
- Programmakop, gereedschapswissel, koelvloeistof en programma-einde.
- Bogen (I/J of R), vaste cycli en nulpuntverschuivingen.
- Details van het dialect, zoals Heidenhain Klartext tegenover DIN/ISO.

Een voorbeeld is `assets/posts/tormach.cps`. Zie [Postprocessing](@/guide/check-and-post/posting.md#post-processors).

Eén postprocessor kan veel machines bedienen. Zo delen meerdere machinebestanden de Tormach PathPilot-postprocessor. Een machine heeft de postprocessor nodig die de taal van haar besturing schrijft. Een machinebestand alleen betekent niet dat er een bijpassende postprocessor bestaat.

## Gereedschappen: het derde dat de postprocessor nodig heeft

Naast het werkstuk en de machine heeft CAM uw **gereedschappen** nodig: diameter, spaangroeven, afrondingsstraal, lengte en gereedschapshouder. De besturing heeft een eigen **gereedschapstabel**: plaatsnummers, en de lengtes en diameters die ze heeft gemeten. Het gereedschaps**nummer** verbindt die twee. De postprocessor schrijft `T5 M6`, en de besturing zoekt gereedschap 5 op.

| In CamCraft | Importeren en exporteren |
|---|---|
| Een ingebouwde **catalogus** met gangbare gereedschappen om uit te kiezen | `.camtools`: de eigen bibliotheek van CamCraft, met gereedschapshouders |
| Uw **bibliotheek**: sla gereedschappen op en gebruik ze opnieuw in andere projecten | `.csv`: de gereedschapstabel van Tormach PathPilot |
| **Gereedschapshouders**: kies uit de houderbibliotheek of teken een houderprofiel | `.TCM`: de gereedschapsbibliotheek van Hurco WinMax |
| **Gereedschapsnummers** die u zo instelt dat ze overeenkomen met de gereedschapsplaatsen van uw machine | |

Als u een tabel uit een besturing importeert, komen de gereedschapsnummers mee, zodat de programma's uit de postprocessor de juiste gereedschappen oproepen. Zie [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md) voor de stappen, de importmodi en de beperkingen.

## Wat CamCraft in en uit gaat

| | Import | Export |
|---|---|---|
| **Werkstukmodel** | STEP, `.sc`, STL, OBJ | Blijft in het project |
| **Profielen** | DXF, SVG | Blijft in het project |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, modellen van gereedschapsbody's | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch`-machinebestanden | Bewerkt en opgeslagen in het project |
| **Fixtures** | Modellen van bankschroeven en werkstukhouders. Zie [Werkstukopspanning](@/guide/set-up/workholding.md). | |
| **Program** | | G-code via de gekozen post, en opspanningsbladen |
| **Project** | `.cc` (oudere bestanden: `.camproj`) | `.cc` (al het bovenstaande in één bestand; een `.camproj`-bestand kan nog steeds worden geopend) |

## Combinaties van machine en post

Deze machinebestanden en posts worden met CamCraft meegeleverd. Een machinebestand is een uitgangspunt: controleer de slag, het gereedschap en de veiligheidsafstand ervan aan de hand van uw machine. [Posten](@/guide/check-and-post/posting.md#post-processors) bevat de volledige lijst.

| Machine | Besturing | Machinebestand | Post | Status |
|---|---|---|---|---|
| Tormach 770MX met microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Meegeleverd |
| Tormach 1300PL plasma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Meegeleverd |
| Sienci AltMill 2x4, 4x4 en 4x8 | grblHAL | `sienci-altmill-4x4.mch` en de andere twee maten | `grblhal.cps` | Meegeleverd |
| Haas-freesmachines | Haas | `haas-vf2.mch` en andere | `haas.cps` | Meegeleverd |
| Freesmachine met een Heidenhain-besturing | Heidenhain TNC (DIN/ISO) | Geen specifiek bestand | `heidenhain.cps` | Meegeleverd |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Meegeleverd |
| LinuxCNC-freesmachine | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Meegeleverd |
| Mach3-freesmachine | Mach3 | Sjablonen uit het Mach3-tijdperk: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Meegeleverd. Selecteer de post handmatig en controleer de geïnstalleerde besturing. |
| Mach4-freesmachine | Mach4 | Geen specifiek bestand | `mach4.cps` | Meegeleverd |
| Sodick ALC400G voor draadvonken | **Niet bevestigd.** De post is geschreven voor Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Meegeleverd. Selecteer de post handmatig. Het is niet bevestigd dat de ALC400G-besturing overeenkomt met de Mark 21-post. |
| Sodick LN2W voor draadvonken (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Meegeleverd. Alleen millimeters. Vervang vóór het snijden de voorbeeldwaarden voor de technologie (condities, geleiderhoogten) door de waarden van uw besturing. |
| Brother HS-70A voor draadvonken | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Als concept opgesteld, niet geverifieerd op een besturing. Voer de slagen in en vervang de voorbeeldcondities. Lees `docs/user-guide/brother-hs70a-first-test.md` vóór de eerste snede. |

## Welke post kies ik?

1. **Zoek uw besturing op.** Kijk op het startscherm of het typeplaatje van de besturing voor het merk en model: bijvoorbeeld Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL of Sodick LN2W. Het merk van de machine is niet genoeg: één model portaalfrees kan met verschillende besturingen worden geleverd.
2. **Gebruik een exacte overeenkomst.** Als CamCraft een post voor die besturing heeft, gebruik die dan. Gebruik het bijbehorende machinebestand als dat er is.
3. **Kies anders het dichtstbijzijnde dialect.** De meeste freesmachines in Fanuc-stijl lezen de Fanuc-post. LinuxCNC en PathPilot zijn nauw verwant. Siemens en Heidenhain hebben eigen posts.
4. **Eerst een lege snede.** Maak de eerste keer dat u een post probeert een lege snede (spil uit, Z omhoog). Noteer elke regel die de besturing weigert of waarvoor zij waarschuwt.
5. **Nog steeds niets geschikts?** Vraag het op de [CamCraft Discord](https://discord.gg/bBWjkAgX5) of open een issue. Geef het model van de besturing en de meldingen ervan. Beschrijf wat de besturing wil. Stuur geen programma's die met andere CAM-software zijn gemaakt.

<a id="at-the-machine"></a>

## Aan de machine

Het programma is geschreven. Aan de besturing gebeuren drie dingen voordat u metaal gaat bewerken.

1. **Laad het programma.** Gebruik een USB-stick, een netwerkshare of DNC. Sommige machines accepteren een SD-kaart. PathPilot, Mach4 en LinuxCNC openen het bestand direct. Industriële besturingen kunnen een programmanummer of een vaste bestandsnaam vereisen.
2. **Stel de nulpuntverschuiving en de gereedschapslengtes in.**
   - De **nulpuntverschuiving** (`G54` en de andere) geeft aan waar het werkstuknulpunt ligt. Bepaal dit met een kantentaster of een sonde.
   - De **gereedschapslengtes** worden bepaald door het gereedschap te laten aanraken, of gemeten met een gereedschapsmeter, en onder elk gereedschapsnummer opgeslagen in de gereedschapstabel van de besturing.
   - Het CamCraft-opspanningsblad vermeldt welk nulpunt en welk gereedschap het programma verwacht. Zie [Opspanningsbladen](@/guide/set-up/setups.md#setup-sheets).
3. **Test het programma.** Maak een **lege snede** boven het werkstuk (een proefrun). Draai daarna **NC-regel voor NC-regel** met de **aanzetoverride** teruggedraaid bij de eerste bewegingen, en houd een hand bij feed hold. Controleer het eerste insteken en elke gereedschapswissel voordat u het programma laat doorlopen. Zie [Inrijden](@/guide/fundamentals/proving-out.md).

## Hoe u CamCraft kunt helpen uw machine te ondersteunen

De meeste nieuwe machines en posts komen van eigenaren die ons vertellen wat hun besturing doet. Controles op echte machines zijn het beste bewijs dat we kunnen krijgen.

**Deel alstublieft:**

- **Uw machine en besturing:** merk, model, model van de besturing en softwareversie, van het startscherm of het typeplaatje.
- **De handleidingen van de fabrikant:** programmeer- of bedieningshandleidingen en lijsten met G-, M- en T-codes van de fabrikant van de machine of de besturing, als PDF of als link.
- **Wat uw besturing accepteert**, in uw eigen woorden. Bijvoorbeeld: "hij geeft een alarm bij G21", "hij wil Z0 vóór het schroefdraadsnijden", "bogen hebben R nodig, niet I/J".
- **Exacte alarmmeldingen**, en de regel die elk ervan veroorzaakte.
- **Resultaten van lege snedes en proefruns** van CamCraft-programma's die wij u sturen.
- **De gegevens van uw machine:** slagen, spiltoerentalbereik, grootte van de gereedschapswisselaar, indeling van de rotatieassen, geleiderhoogten.

**Deel alstublieft niet:**

- Programma's die met andere CAM-software zijn gemaakt.
- Postprocessorbestanden van andere CAM-producten.
- Schermafbeeldingen of documenten van andere CAM-software.
- Alles wat onder een NDA valt, of bestanden die u niet mag doorgeven.

CamCraft wordt clean-room gebouwd. Het kan leren van de documenten van de machinefabrikant en van hoe uw machine zich gedraagt. Het leert nooit van de code of de uitvoer van een ander CAM-product.

Stuur het naar de [CamCraft Discord](https://discord.gg/bBWjkAgX5), of open een issue op [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Woorden die u zult horen

Deze termen staan ook in de [woordenlijst](@/guide/reference/glossary.md).

| Term | Betekenis |
|---|---|
| **STEP** (`.step`, `.stp`) | Het neutrale 3D-modelformaat dat de meeste CAD- en CAM-programma's lezen. |
| **Native bestand** (`.f3d`, `.sldprt`) | Het eigen bestand van een CAD-programma, met de bewerkbare kenmerkgeschiedenis. |
| **Dutchman** | Een converter van native CAD-bestanden naar SolidCraft-ontwerpen. |
| **`.sc`** | Een SolidCraft-ontwerpbestand. CamCraft opent het direct. |
| **CL-data** | Cutter location: de neutrale lijst met gereedschapsposities die CAM maakt voordat er een post aan te pas komt. |
| **G-code** | Het tekstprogramma dat de besturing uitvoert, met één beweging of commando per regel. |
| **Dialect** | De variant van G-code van één besturing. Twee besturingen kunnen van mening verschillen over hetzelfde woord. |
| **Work offset** (`G54` en andere) | Waar het werkstuknulpunt op de tafel ligt, ingesteld door de operator aan de machine. |
| **Gereedschapscorrectie** (`H`, `D`) | De gemeten lengte en radius van een gereedschap, in de besturing opgeslagen onder het gereedschapsnummer. |
| **Magazijnplaats- of gereedschapsnummer** | Het `T`-nummer dat het programma aanroept. Het moet overeenkomen met het gereedschap dat op die plaats in de machine is geladen. |
| **NC-regel voor NC-regel** | De besturing voert één regel uit en wacht dan. Dit is de veilige manier om een nieuw programma stap voor stap te doorlopen. |
| **Proefrun of lege snede** | Het programma uitvoeren zonder te verspanen, om op een veilige manier alarmen en verkeerde bewegingen te vinden. |

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
