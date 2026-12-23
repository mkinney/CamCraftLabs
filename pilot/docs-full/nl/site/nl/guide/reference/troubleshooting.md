+++
title = "Problemen oplossen"
description = "Zoek de melding die u ziet, lees wat ze betekent en hoe u het probleem oplost."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Deze pagina is ingedeeld op wat u ziet. Zoek de melding (of het begin ervan; de delen tussen punthaken worden ingevuld met uw bewerking, gereedschap of getallen), lees wat ze betekent en volg dan de oplossing. Zie voor de regels achter de weigeringen [Een weigering lezen](@/guide/reference/refusals.md).

## De app opent geen venster

### `no GPU adapter could render to this window`

**Betekenis.** CamCraft tekent met de grafische kaart, en geen van de geprobeerde adapters kon in het venster weergeven. De melding somt daarna op wat is geprobeerd en wat is overgeslagen.

**Oorzaken.** Een verouderd of ontbrekend grafisch stuurprogramma; een extern bureaublad of virtuele machine zonder GPU; een stuurprogramma dat maar met één grafische backend werkt.

**Oplossing.**
1. Werk het grafische stuurprogramma bij en start de app opnieuw.
2. Kies een backend: start CamCraft met `--gpu-backend dx12`, `metal`, `vulkan` of `gl`, of stel de omgevingsvariabele `CAMCRAFT_GPU_BACKEND` in op een daarvan. De vlag heeft voorrang op de variabele.
3. Als de verkeerde kaart wordt gebruikt, noem dan de gewenste kaart met `--gpu <part of its name>` (of `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Betekenis.** De backend waar u om vroeg, is niet een van de vier. CamCraft weigert en noemt daarbij de naam, in plaats van stilzwijgend een andere te kiezen.

**Oplossing.** Corrigeer de spelling in `--gpu-backend` of `CAMCRAFT_GPU_BACKEND`. Een vlag zonder waarde (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) wordt op dezelfde manier geweigerd: geef er een waarde aan.

## Het bureaublad loopt vast of start opnieuw wanneer CamCraft wordt geopend (Linux, twee GPU's)

**Betekenis.** U hebt meer dan één videokaart, en CamCraft heeft zijn venster getekend op een losse videokaart waarop geen monitor is aangesloten, terwijl uw monitoren op de andere kaart zitten (vaak de kaart die in de processor is ingebouwd). Sommige Wayland-desktops slagen er niet in het beeld over te nemen van een kaart die geen monitor aanstuurt. Dit is gezien met KDE Plasma 6.8 en een Intel Arc-kaart op een desktop: de desktop logt `Vulkan device lost` en kan crashen, waardoor elk open venster wordt gesloten. Andere programma's op dezelfde kaart doen hetzelfde, bijvoorbeeld `vkcube`, dus de oorzaak ligt bij de desktop en het grafische stuurprogramma, niet bij CamCraft.

Het logbestand (`camcraft.log`) vermeldt welke kaart is gebruikt. Als er een tweede kaart beschikbaar was, bevat het ook een regel die begint met `gpu: drawing on the discrete`.

**Oplossing.** Kies de kaart waarop uw monitoren zijn aangesloten:
1. Start CamCraft met `--gpu <part of its name>`, bijvoorbeeld `--gpu "UHD Graphics 630"`, of stel `CAMCRAFT_GPU` in op dezelfde tekst. De namen staan in de `gpu: seen`-regels van het logbestand.
2. Of voer het uit via X11 in plaats van Wayland, waarbij de losse videokaart behouden blijft: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU-berekeningen vallen terug op de CPU

Het logbestand kan `uncaptured GPU error` of `GPU compute device lost` melden. Het gedeelde rekenapparaat blijft dan uitgeschakeld voor de rest van het proces. CamCraft bewaart de reden van de eerste fout, logt die één keer en gebruikt de CPU-route voor latere berekeningen van sneden in het uitgangsmateriaal. Het maakt het mislukte rekenapparaat niet herhaaldelijk opnieuw aan.

Om te starten met GPU-berekeningen uitgeschakeld, stelt u `CAMCRAFT_GPU_COMPUTE=off` in voordat u CamCraft start. Hiermee wordt niet de adapter gekozen die het venster tekent. Terugvallen van de berekeningen op de CPU is geen herstel van elke storing van het grafische stuurprogramma: als het venster niet kan worden getekend, volg dan de stappen voor het oplossen van vensterproblemen hierboven. Het terugvallen op de CPU omzeilt de verificatie niet en stelt de veiligheid van de machine niet vast.

## Postprocessen

Al deze meldingen verschijnen in het venster **Post refused**; er is niets naar het bestand geschreven.

### `no operations to post`

**Betekenis.** Het document heeft geen bewerking om weg te schrijven.

**Oplossing.** Voeg een bewerking toe, genereer die en post opnieuw.

### `no operations to post: every operation is suppressed`

**Betekenis.** Er zijn bewerkingen, maar ze zijn allemaal uitgeschakeld, dus het programma zou leeg zijn.

**Oplossing.** Hef de onderdrukking op van de bewerkingen die in het programma moeten staan.

### `<operation>: no toolpath yet - generate it first`

**Betekenis.** De bewerking is nooit gegenereerd, dus er is niets om te posten.

**Oplossing.** Selecteer de bewerking, klik op **Generate** en post opnieuw.

### `<operation>: inputs moved since generation - regenerate before posting`

**Betekenis.** De gereedschapsbaan van de bewerking is verouderd. Het model, het uitgangsmateriaal, het gereedschap, de nulpuntverschuiving of de eigen instellingen van de bewerking zijn gewijzigd nadat de baan was gegenereerd. De pagina van de bewerking toont dezelfde toestand als `Stale`, met de reden.

**Oplossing.** Selecteer de bewerking en klik op **Generate**. Zoek op de pagina's van de bewerkingen naar `Stale` om elke verouderde bewerking te vinden. Een gereedschap met dezelfde naam dat uit een gereedschapsbibliotheekbestand is geladen, maakt ook de bewerkingen die het gebruiken verouderd: genereer die opnieuw.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Betekenis.** Het gereedschap waarmee de bewerking is opgebouwd, is verwijderd, is geen gereedschap meer of kan dit soort bewerking niet snijden (de melding noemt wat de bewerking nodig heeft). Opnieuw genereren zou niet helpen, dus het posten wordt geblokkeerd, met vermelding van de naam.

**Oplossing.** Open de bewerking, kies een geschikt gereedschap op het tabblad Geometry (of voeg het gereedschap opnieuw toe) en klik opnieuw op **Generate**.

### `<operation>: tool <n> is not in the library`

**Betekenis.** Het gereedschapsnummer van de bewerking staat niet in de gereedschapsbibliotheek van het document.

**Oplossing.** Voeg het gereedschap toe of kies een ander voor de bewerking en genereer daarna opnieuw.

### `post blocked - <operation>: <n> warning(s): ...`

**Betekenis.** De eigen controles van de bewerking hebben iets onveiligs gevonden in de gereedschapsbaan. De gemarkeerde bewegingen zijn aangegeven in de viewport. De rijen hieronder leggen de veelvoorkomende waarschuwingen uit.

**Oplossing.** Lees de waarschuwingen, corrigeer de instelling of geometrie die elke waarschuwing noemt en genereer opnieuw.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Betekenis.** Bij het simuleren van het hele programma is gevonden dat er materiaal van het stuk is verwijderd, in een aantal rastercellen, met de grootste diepte en de plaats ervan.

**Oorzaken.** Een te kleine of negatieve overmaat; een gereedschap dat te groot is voor een hoek; uitgangsmateriaal of model dat verkeerd ten opzichte van elkaar is geplaatst; een gereedschapsbaan van een eerdere bewerking die in de oppervlakte van de eindbewerking snijdt.

**Oplossing.**
1. Voer **Simulate** en **Deviate** uit om te zien waar.
2. Corrigeer de bewerking die daar snijdt (controleer de overmaat, het gereedschap en de diepten) en genereer die opnieuw.
3. Post opnieuw.

### `stock sim did not judge this program: ...`

**Betekenis.** De simulatie van het uitgangsmateriaal kon het programma niet controleren, dus CamCraft kan niet zeggen dat het veilig is. Als ook geen andere controle de bewerkingen dekt, wordt het posten geweigerd in plaats van onbeoordeeld doorgelaten.

**Oplossing.** Lees de reden na de dubbele punt. Typische redenen zijn ontbrekend uitgangsmateriaal (zie hieronder bij `no stock yet`) of een bewerking zonder actueel resultaat: stel het uitgangsmateriaal in, genereer de genoemde bewerkingen opnieuw en post opnieuw.

### `<operation> carries no generator-time verify verdict`

**Betekenis.** De gereedschapsbaan van de bewerking is gegenereerd zonder de veiligheidscontrole die bij het genereren wordt uitgevoerd, dus niets heeft de baan beoordeeld.

**Oplossing.** Genereer de bewerking opnieuw.

## Bewerkingen raken verouderd na een update

Een nieuwe build kan een fout in een generator van gereedschapsbanen verhelpen. Als zo'n oplossing de gereedschapsbaan verandert, wordt elke gereedschapsbaan in de cache die een project vóór de oplossing heeft opgeslagen, één keer als verouderd gelezen. Genereer die bewerkingen opnieuw voordat u post. Een oude foute beweging kan dan nooit stilzwijgend worden gepost.

## Verify-waarschuwingen (botsingen)

Deze verschijnen op de pagina van de bewerking en in de viewport, en blokkeren het posten.

### `shank/holder at move <n> collides with the uncut stock` (of `... the part or an island`)

**Betekenis.** De schacht of de houder van het gereedschap komt bij die beweging in materiaal: het gereedschap is te kort voor de diepte, of de houder is te breed voor de ruimte.

**Oplossing.** Gebruik een langer gereedschap of een grotere uitsteeklengte (**Tools**, de houder en de lengte van het gereedschap), een slankere houder of een kleinere stapdiepte, en genereer opnieuw.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Betekenis.** De houder komt dichter bij het stuk of het ongesneden uitgangsmateriaal dan zijn veiligheidsafstand.

**Oplossing.** Hetzelfde als hierboven: een grotere uitsteeklengte of een kleinere houder.

De NC-simulatie van een extern programma (een programma dat niet door CamCraft is gegenereerd) leest ook het gereedschap zoals het is gemonteerd: de uitsteeklengte, de getekende hals en het lichaam van de houder, beoordeeld ten opzichte van het stuk, niet als een gewone cilinder. Een kraag van de houder die in zo'n programma het stuk raakt, wordt dus gemeld als een lichaamsbevinding van de simulatie en wordt niet stilzwijgend goedgekeurd.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Betekenis.** Een snelle beweging zou door het uitgangsmateriaal lopen in plaats van erboven. De beweging ligt onder het veiligheidsafstandsvlak, of ze ligt op het veiligheidsafstandsvlak en het vlak zelf ligt binnen het uitgangsmateriaal. In het tweede geval draagt de bewerking ook de opmerking `Clearance in stock: ...` met de hoogten.

**Oplossing.** Verhoog op het tabblad Heights van de bewerking de hoogte van de veiligheidsafstand tot de bovenkant van het uitgangsmateriaal of hoger, en genereer opnieuw. Het uitgangsmateriaal in een eerdere bewerking lager vlakfrezen verhelpt niet dat een veiligheidsafstandsvlak binnen het uitgangsmateriaal ligt: de eerste beweging van de bewerking moet nog steeds vrij blijven van het uitgangsmateriaal zoals het aan het begin was (zie hieronder het onderdeel over de eerste ijlgang).

De NC-simulatie van een gepost of extern programma snijdt het uitgangsmateriaal in de volgorde van het programma en beoordeelt elke ijlgang ten opzichte van het uitgangsmateriaal dat de eerdere bewegingen overlaten, zodat een ijlgang in nog niet gesneden uitgangsmateriaal daar ook wordt gevonden. Een ijlgang die de controle niet binnen haar budget kon bereiken, wordt gemeld als "rapid move <n> was not judged (station budget spent)" (niet beoordeeld, budget verbruikt). Dat is geen goedkeuring.

### `tool meets the part on rapid move <n>`

**Betekenis.** Het gereedschap, de schacht of de houder raakt het afgewerkte stuk bij een snelle beweging. De beweging kan omhoog of omlaag gaan, niet alleen een zijwaartse verplaatsing zijn. Dit is niet de melding over het uitgangsmateriaal hierboven: het veiligheidsafstandsvlak kan juist zijn. De diagnose toont de ijlgangen door het stuk in een eigen groep, los van de ijlgangen door het uitgangsmateriaal, elk met zijn bewegingsnummer. MCP `verify` meldt het type `rapid_in_part`. De bevinding blokkeert het posten.

**Oplossing.** Selecteer de genoemde beweging in de viewport. Verplaats de ingang of de verbindingsbeweging weg van het stuk, verhoog de hoogte voor het terugtrekken of die van de veiligheidsafstand, of gebruik een korter of slanker gereedschapssamenstel. Genereer daarna opnieuw.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Betekenis.** Na een gereedschapswissel weet de machine niet waar het gereedschap boven de tafel staat. Het gaat eerst omhoog of omlaag naar de hoogte van de veiligheidsafstand en beweegt dan op die hoogte zijwaarts naar het begin van de bewerking. Die beweging kan over elk deel van het uitgangsmateriaal of over elke werkstukhouder gaan. (De Haas-post gaat in plaats daarvan omhoog naar de veilige hoogte van de machine als het machinebestand die vermeldt, en komt omlaag bij het begin van de bewerking. De controle is dezelfde.) Hier is de hoogte van de veiligheidsafstand `Z<h>` lager dan de bovenkant van het uitgangsmateriaal of van een werkstukhouder (`Z<t>`), dus de beweging zou ertegenaan kunnen lopen. De controle leest het hele uitgangsmateriaal zoals het aan het begin was en elke werkstukhouder in de opspanning, waar ze ook staan, omdat de plaats waar het gereedschap vandaan komt niet bekend is. Bij een gekantelde bewerking (3+2) worden de hoogten langs het gekantelde gereedschap gemeten, vanaf de oorsprong van het gekantelde vlak.

**Oplossing.** Verhoog op het tabblad Heights van de bewerking de hoogte van de veiligheidsafstand tot boven `Z<t>` en genereer opnieuw. Dit geldt ook voor een bewerking in een pocket die een eerdere bewerking al heeft gesneden: de hoogte van de veiligheidsafstand moet nog steeds vrij zijn van de bovenkant van het uitgangsmateriaal zoals het aan het begin was, en van de bovenkant van elke werkstukhouder.

Bij het posten en bij **Verify** wordt deze controle opnieuw uitgevoerd tegen de werkstukhouders en het materiaal zoals ze er nu staan, zonder opnieuw te genereren. Een werkstukhouder die u na Generate toevoegt of hoger maakt, wordt bij het posten opgemerkt, en een werkstukhouder die u zo verplaatst dat de eerste beweging er vrij van blijft, houdt het posten niet meer tegen. Waar die nieuwe uitlezing niet kan worden voltooid, of de machinetafel niet kan beoordelen, blijven de oordelen van de laatste Generate gelden, en dat staat in de postregel. De pagina van de bewerking toont het oordeel van de laatste Generate totdat de bewerking opnieuw wordt gegenereerd.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Means.** Dezelfde controle als in het item hierboven, bij een 3+2-bewerking onder helling. De hoogten worden gemeten langs het gereedschap dat onder helling staat. `<h>` is de veiligheidsafstandshoogte zoals de bewerking die instelt, en `<t>` is het hoogste hoekpunt van het materiaal of van een werkstukhouder, op dezelfde manier gemeten. Het hoogste hoekpunt ligt aan de kant die door de helling omhoogkomt, en kan daardoor hoger liggen dan de bovenkant van het materiaal wanneer het materiaal rechtop staat.

**Fix.** Verhoog de veiligheidsafstandshoogte op het tabblad Heights van de bewerking met ten minste `<d>` mm en genereer opnieuw.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Means.** Het gereedschap, de gereedschapshouder of een ijlgang raakt een bankschroef, een klem of een andere werkstukhouder in de opspanning. De controle gebruikt het gereedschap zoals het is ingebouwd: de uitsteeklengte, de getekende hals en het lichaam van de houder. De NC-simulatie van een gepost programma beoordeelt dezelfde ingebouwde vorm ten opzichte van de werkstukhouders.

**Fix.** Verplaats de werkstukhouder of wijzig de afmetingen ervan op de pagina Fixtures van de opspanning, of wijzig de bewerking zodat die er vrij van blijft (een langer gereedschap, een andere benadering), en genereer opnieuw.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Means.** De opspanning heeft een werkstukopspanning, en de controle op de werkstukhouders is uitgevoerd zonder het spilhuis, omdat het machinebestand er geen afmeting voor opgeeft (of er is geen machine gemonteerd: de regel meldt dan "no machine is mounted" (er is geen machine gemonteerd)). Het gereedschap, de schacht en de gereedschapshouder zijn gecontroleerd. CamCraft neemt nooit een afmeting voor het spilhuis aan. Het verificatierapport en de NC-simulatie geven allebei deze regel. Het is een "not judged"-regel (niet beoordeeld), geen goedkeuring.

**Fix.** Geef de diameter en de lengte van het spillichaam op bij de kop van de machine (`body_diameter` en `body_length` in het bestand `.mch`), of monteer een machine die ze opgeeft, en verifieer opnieuw. Controleer tot die tijd aan de machine de veiligheidsafstand tussen het spilhuis en de werkstukopspanning.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Means.** De opspanning heeft een werkstukopspanning, en het machinebestand geeft alleen de spilneus op (`body_nose_only: true`). De controle op de werkstukhouders heeft het gereedschap, de schacht, de gereedschapshouder en de neus beoordeeld, maar niet de bredere spilkop boven de neus. De bestanden voor de Tormach PCNC 770 en PCNC 1100 geven deze regel: Tormach publiceert de afmeting van hun neus, maar niet de volledige vorm van de kop. Het is een "not judged"-regel (niet beoordeeld), geen goedkeuring.

**Fix.** Controleer aan de machine de veiligheidsafstand tussen de spilkop en een hoge werkstukopspanning. Als u de vorm van uw kop kent, geef dan in uw eigen kopie van het machinebestand een lichaam op dat de kop omvat, en verwijder `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Means.** De Envelope-verificatie heeft rechte snijbewegingen met een rechtopstaande vlakke vingerfrees of torusfrees gecontroleerd op insnijdingen in het vaste lichaam van het model (boogbewegingen of bewegingen onder een hoek worden veiligheidshalve als insnijding afgekeurd), maar heeft voor die frezen het resterende materiaal niet gemeten. Dat meet de verificatie wel voor een eindbewerking 3D Finish Waterline bij de daarvoor opgegeven snijdiepte (Stepdown); u ziet deze waarschuwing daar toch wanneer het model meer vlakken heeft dan de controle bemonstert, of een vlak dat binnen de niveaus omlaag gericht is. MCP `verify` meldt dit als soort `rest_unjudged`.

**Fix.** Omdat niet-gemeten resterend materiaal nooit als nul wordt behandeld, houdt deze waarschuwing het posten tegen. Gebruik een kogelfrees voor Envelope-eindbewerkingen, of controleer vóór het posten de modus van de bewerking en het soort gereedschap.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Means.** Een eindbewerking 3D Finish Waterline met een vlakke vingerfrees of torusfrees laat materiaal staan dat de frees niet kan bereiken: als de frees zo werd geplaatst dat hij het model daar raakt, zou hij in een aangrenzend vlak snijden. De gebruikelijke oorzaak is een binnenhoek met een kleinere radius dan die van het gereedschap. Het getal is het grootste resterende materiaal, gemeten op basis van de sneden van deze bewerking. MCP `verify` meldt dit als soort `rest_unformed`.

**Fix.** De waarschuwing houdt het posten tegen, ook wanneer een latere bewerking de hoek zou wegnemen. Gebruik een gereedschap waarvan de radius niet groter is dan die van de hoek.

## Machinelimieten

### `machine <name>: <n> limit problem(s): ...`

**Means.** Het programma vraagt meer dan de gemonteerde machine volgens haar opgave kan. Elk probleem wordt genoemd. Twee die u vaak zult zien:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (of `below`): het spiltoerental ligt buiten het bereik van de machine.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: een beweging gaat voorbij het einde van een as.

**Causes.** Het programma valt werkelijk buiten het bereik van de machine, of het getal in het machinebestand is fout.

**Oplossing.**
1. Wijzig bij rpm het spiltoerental van de bewerking (of dat van het gereedschap).
2. Verplaats bij een slag de nulpuntverschuiving of het stuk zodat de beweging binnen de slag blijft, of kies een andere machine.
3. Als het getal in het machinebestand fout is, corrigeer het dan in de machine-editor aan de hand van de handleiding van de machine.

## Materiaal, opspanningen en werkstukhouders

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Means.** De bewerking heeft materiaal nodig om mee te rekenen, en de opspanning heeft er geen.

**Fix.** Ga naar Setup > Stock en definieer het materiaal (zie [Opspanningen](@/guide/set-up/setups.md)), en genereer daarna opnieuw. Het dialoogvenster van de bankschroef zegt hetzelfde in andere woorden: een bankschroef klemt het materiaal vast, niet het geïmporteerde model.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Means.** De bankschroef en het materiaal overlappen elkaar, waardoor de bankschroef niet kan worden geplaatst.

**Fix.** Verplaats de bankschroef zodat die vrij van het materiaal staat (of corrigeer de afmeting of positie van het materiaal op de pagina Stock) en plaats de bankschroef opnieuw.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Means.** Een 2D Pocket, 2D Adaptive of 2D Offset met materiaal als bron, rond te behouden materiaal van het stuk, kan de frees nergens plaatsen in de strook materiaal die overblijft na de gebiedsinstellingen en het te laten staan materiaal. Bij een rechthoekige band tussen materiaal en stuk bevat de melding `(minimum side width <w>)`; bij gebogen of holle banden en banden met meerdere eilanden ontbreekt die breedte. Alle lengten zijn in documenteenheden.

**Fix.** Gebruik een kleiner gereedschap, vergroot de materiaaltoeslag in Setup > Stock, verminder het te laten staan materiaal, of laat in plaats daarvan de buitenkant van het stuk snijden met een **2D Contour**.

## Gereedschap

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Means.** Een draaigereedschap heeft geen oriëntatie van het snijplaatje, zodat CamCraft niet kan bepalen met welke hoek het gereedschap wordt aangeraakt om het nulpunt te bepalen.

**Fix.** Open het gereedschap in de gereedschapseditor en stel de draaibankoriëntatie in op het getal 1 tot 9 dat bij het snijplaatje past.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Means.** De gereedschapshouder die u hebt getekend, geïmporteerd of uit de bibliotheek gekozen, is niet geaccepteerd. De reden volgt. Voor een houder uit de bibliotheek kan dat `a Ø<d> mm shank does not fit - the holder takes <sizes>` of `there is no holder '<name>' in the holder library` zijn; voor een gereedschapslichaam `the tool body reaches into the flutes`.

**Fix.** Kies een gereedschapshouder waarin de schacht van het gereedschap past, of corrigeer het profiel zodat het aan het einde van de schacht begint, en pas het opnieuw toe. Het gereedschap behoudt zijn houdercilinder totdat een profiel is geaccepteerd.

## Het programma wordt niet geschreven

### `cannot write <path>: <reason>`

**Means.** Het NC-programma kon niet worden opgeslagen op de door u gekozen plaats. Er is niets gepost.

**Causes.** De map bestaat niet of is alleen-lezen, het bestand is geopend in een ander programma, of de schijf is vol.

**Fix.** Sluit het bestand in het andere programma, kies een map waarin u kunt schrijven en post opnieuw.

### `<operation>: no post resolved for its setup`

**Means.** De opspanning van de bewerking heeft geen postprocessor.

**Fix.** Open de pagina Post van de opspanning en kies een ingebouwde postprocessor, of laad een `.cps`-postscript met **Load post (.cps)**.

## Een model importeren

### `file is empty`

**Means.** Het bestand dat u hebt gekozen, heeft geen inhoud.

**Fix.** Exporteer het model opnieuw vanuit uw CAD-programma en importeer het nieuwe bestand.

### `corrupt STL: <reason>` (ook `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Means.** Het bestand kon niet worden gelezen als het formaat dat de extensie aangeeft. De reden na de dubbele punt zegt waar het misging. Er is niets geïmporteerd.

**Causes.** Een bestand dat is afgebroken door een mislukte kopie of download; een bestand dat is hernoemd naar een andere extensie; een export die iets anders dan een model heeft geschreven.

**Fix.** Exporteer opnieuw vanuit het CAD-programma en controleer of het bestand daar kan worden geopend.

### `STEP model not meshed: <reason>`

**Means.** Het STEP-bestand is gelezen, maar CamCraft kon van één lichaam geen raster maken dat binnen de importtolerantie blijft. De reden noemt het lichaam en wat het maken van het raster heeft gestopt. Er is niets geïmporteerd: een raster dat buiten zijn tolerantie valt, wordt nooit voor een gereedschapsbaan gebruikt.

**Causes.** Meestal een beperking van de rastergenerator, geen fout in het bestand. Zo zegt `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` dat de rastergenerator is gestopt met het verfijnen van vlak 0 terwijl de driehoeken nog 0.27 mm van de oppervlakte af lagen, en de import vereist 0.005 mm. Andere redenen noemen een lichaam dat te groot is voor de tolerantie, of een raster dat niet sluit.

**Fix.** Voor een vlak of een rand die `capped` was: exporteer die oppervlakte of curve opnieuw in een eenvoudigere vorm (bijvoorbeeld als B-spline van graad 3), of importeer een STL van het stuk. Voor de andere redenen: exporteer het model opnieuw of importeer een STL.

### Onderverdeling van STEP-curve geweigerd

**Means.** Een rand of geveegde curve is discontinu, levert niet-eindige punten op of overschrijdt het begrensde rekenbudget. De melding noemt de rand en de schaal, of het geveegde vlak. CamCraft stopt die import in plaats van onbegrensd veel tijd te besteden aan het onderverdelen ervan.

**Fix.** Repareer de brongeometrie of exporteer die opnieuw. Een samengevoegde B-spline-knoop kan geldig zijn; een werkelijke sprong kan niet veilig worden gemaakt met een grove tolerantie.

Een schil die hetzelfde vlak meer dan eens vermeldt, wordt geweigerd wanneer de schil wordt gelezen, voordat er ook maar één vlak in een raster wordt omgezet. De melding noemt het vlak, bijvoorbeeld "face #53 is used twice" (vlak twee keer gebruikt). Herstel het bronmodel; maak een tolerantie niet ruimer om hier voorbij te komen.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Betekenis.** Een opmerking, geen weigering. Een oppervlaktemodel (een plaat, geen gesloten vast lichaam) heeft twee vlakken waarvan de open randen naast elkaar lopen maar niet verbonden zijn: een scheur binnen in de plaat. De opmerking noemt elk paar vlakken één keer (de eerste acht, daarna "and N more" (en nog N)) en de breedste opening. De plaat wordt net als voorheen geïmporteerd. Bij een zeer grote plaat verschijnt in plaats daarvan "the free edges of the sheet were not checked for gaps between its faces" (de vrije randen van de plaat zijn niet gecontroleerd op openingen tussen de vlakken).

**Oplossing.** Als de scheur van belang is voor de gereedschapsbaan, hecht of naai die vlakken dan in het CAD-programma en importeer het bestand opnieuw.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Betekenis.** Een vast lichaam kon niet als gesloten raster worden opgebouwd, en CamCraft kon de vlakken die open blijven niet benoemen. Het weigert de import liever dan een model te geven met een gat waar geen enkele melding naar verwijst.

**Oplossing.** Herstel het vaste lichaam in het CAD-programma of exporteer het opnieuw.

### STEP-import geweigerd vanwege een hoekpunt dat niet op zijn randen ligt

**Betekenis.** Na het herstellen heeft het vaste lichaam bij een eindpunt nog steeds een opening die groter is dan de importlimiet. De limiet is 0.001 mm wanneer het bestand geen tolerantie vermeldt; een bestand dat er wel een vermeldt, krijgt die tolerantie, binnen 0.001 tot 0.01 mm. De weigering vermeldt de gebruikte limiet en geeft de opening en de coördinaten van het hoekpunt met de grootste opening in millimeters, bijvoorbeeld `vertex (40.000000, 40.000000, 60.500000) mm`, zodat u het in het CAD-programma kunt terugvinden.

**Oplossing.** Herstel het model bij dat hoekpunt of exporteer het opnieuw.

Sommige bestanden worden met minder problemen gelezen dan voorheen. Een vast lichaam wordt niet meer geweigerd wanneer de kernel een gemaakte kromme op een vlak een afrondingsverschil vóór de rand ervan laat eindigen (een ellipsrand uit Fusion op een afrondingsstraal). Een bestand waarvan de gebogen randen niet op hun oppervlakten liggen en dat een tolerantie vermeldt, kan nog één keer in een raster worden omgezet met een grovere tolerantie dan de gevraagde, voor zover de openingen aan de randen dat toelaten. Dat model heeft een verminderde nauwkeurigheid, en de controles behandelen het ook zo; een bestand dat zelfs dan niet in een raster kan worden omgezet, wordt geweigerd, en de melding noemt de gevraagde tolerantie. Het annuleren van het lezen van een STEP-bestand stopt nu ook tijdens het maken van de krommen van een vlak met veel randen.

### model '<model>' was `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Betekenis.** Het model is geladen om het te bekijken, maar bij een gesloten STEP-schil ontbreken er wanden na het omzetten in een raster. De modelpagina en de importstatus noemen het gat. Elke bewerking op het model wordt bij het posten geweigerd, omdat geen enkele controle op ongewenst insnijden ten opzichte van dat model betrouwbaar is.

**Oplossing.** Exporteer het model opnieuw of importeer een deugdelijke STL. Een hoger facetbudget helpt bij grove oppervlakten, niet bij deze ontbrekende wanden. Bij de import van een gereedschapslichaam en van een werkstukhouder worden zulke schillen nog steeds geweigerd in plaats van onvolledig geladen.

### `unsupported file type: <ext>`

**Betekenis.** CamCraft leest STEP-, STL- en OBJ-bestanden; deze extensie hoort bij geen daarvan.

**Oplossing.** Exporteer het model als STEP (het beste, dit behoudt exacte oppervlakten), STL of OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Betekenis.** IGES-bestanden (`.iges`, `.igs`) en eigen bestandsindelingen van CAD-pakketten (bijvoorbeeld `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) worden geweigerd met vermelding van hun naam: CamCraft kan ze niet lezen. De desktopapp heeft een rij **cadmpeg program** in **Settings > Tools and import** voor een converter van eigen CAD-bestandsindelingen naar STEP, maar er wordt nog geen enkele eigen indeling daarmee geconverteerd. In de browserversie worden dezelfde bestanden geweigerd voordat de import begint.

**Oplossing.** Exporteer het model opnieuw vanuit uw CAD-programma als STEP.

### `model exceeds the import limit`

**Betekenis.** Het model heeft meer facetten dan een import mag bevatten.

**Oplossing.** Exporteer een grover raster, of een STEP-bestand (dit wordt bij het importeren binnen een budget getesselleerd).

### `imported mesh contains non-finite coordinates`

**Betekenis.** Het bestand bevat een coördinaat die geen getal is, dus het model kan niet worden vertrouwd.

**Oplossing.** Herstel het model in het CAD-programma of exporteer het opnieuw.

### `the STEP file states no length unit`

**Betekenis.** Het STEP-bestand heeft geen lengte-eenheid in zijn eenheidscontexten. CamCraft leest het model niet in een geraden eenheid, omdat een verkeerde gok het stuk 25.4 keer te groot of te klein maakt.

**Oplossing.** Kies in de desktopapp de eenheid bij de vraag **Length unit** die de import toont. Een script of een MCP-client importeert het bestand opnieuw met `units` ingesteld op `"mm"` of `"in"`. Exporteer voor een gereedschapshouder of een werkstukhouder het bestand opnieuw met vermelding van de eenheid. CamCraft bewaart het antwoord niet: bij de volgende import van het bestand, ook de import die volgt op een wijziging in een gekoppeld bestand, wordt het opnieuw gevraagd.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Betekenis.** Een STEP-bestand geeft meer dan één lengte-eenheid op en die komen niet overeen. CamCraft weigert het liever dan de schaal van uw stuk te raden.

**Oplossing.** Exporteer het STEP-bestand opnieuw met één enkele lengte-eenheid. Een bestand in inches dat 25.4 keer te klein of te groot binnenkomt, is geëxporteerd zonder vermelde eenheid: controleer de afmetingen op de modelpagina en exporteer opnieuw in millimeters.

### Een raster voor de bewerking wordt geweigerd of opnieuw geprobeerd

Een raster voor de bewerking is de oppervlakte die de controles op ongewenst insnijden uitlezen. Als de gemeten afwijking ervan ten opzichte van het model groter is dan de gevraagde tolerantie, probeert CamCraft het nog één keer met de halve koorde, met behoud van elke acceptatiecontrole, en legt het de fijnere koorde vast in het rapport van het raster. De afwijking op spline-vlakken en omwentelingsvlakken wordt gemeten met orthogonale projectie, en de bovengrens geldt voor de oppervlakte tussen de meetpunten, niet alleen voor de meetpunten zelf. Een raster waarvan de bovengrens dan nog steeds de tolerantie overschrijdt, wordt geweigerd, met een melding die het bij naam noemt. Exporteer het model opnieuw met eenvoudigere vlakken, of accepteer een ruimere tolerantie, maar alleen als het stuk dat toelaat.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Betekenis.** Het STEP-model is grover getesselleerd dan de gebruikelijke limiet om binnen het facetbudget te blijven, en de modelpagina vermeldt dat.

**Oplossing.** Als u strengere controles nodig hebt, verhoog dan **STEP facet budget** op de modelpagina en importeer opnieuw. Waar een vlak de limiet voor evaluaties bij het verfijnen heeft bereikt, of een gebogen vlak niet kon worden gemeten, helpt een groter budget niet: exporteer het model opnieuw, of importeer een STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Betekenis.** De veiligheidscontroles van de bewerking hebben een fijner model nodig dan het geïmporteerde model, dus het posten wordt geblokkeerd in plaats van zonder beoordeling doorgelaten. Een verwante vorm eindigt op `imported too coarsely to verify; re-import with a larger STEP facet budget`. Twee andere vormen noemen hun oorzaak: `imported too coarsely to verify because a face hit the refinement evaluation cap` en `imported too coarsely to verify because a curved face could not be measured`. De oorzaak blijft bij het model bewaard, ook na wijzigingen, na ongedaan maken en in het projectbestand.

**Oplossing.** Doe wat de melding zegt. Importeer bij de algemene vorm het model opnieuw met een groter **STEP facet budget** en genereer daarna opnieuw. Bij de limiet voor evaluaties of een niet gemeten gebogen vlak helpt een groter budget niet: exporteer het model opnieuw vanuit uw CAD-programma, of importeer een STL, en genereer daarna opnieuw.

## Draaien

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Betekenis.** Een bewerking voor het draaien heeft een gereedschap gekregen dat geen snijplaatje voor het draaien is. De melding begint met dezelfde formulering bij Profile Rough, Profile Finish, Chamfering, Taper Turning en Multi-Pass Turning.

**Oplossing.** Kies een snijplaatje voor het draaien op het tabblad Geometry van de bewerking.

### `the part's axis of revolution is not the lathe spindle: ...`

**Betekenis.** Het stuk staat scheef, of ligt naast de hartlijn van de hoofdspil, zodat het bij het draaien zoals gepost een kegel of een excentrische vorm zou snijden. De melding geeft de scheefstand en de verschuiving.

**Oplossing.** Lijn de as van het stuk uit met de wereld-Z-as en verplaats de nulpuntverschuiving naar de hoofdspil, zoals de melding aangeeft, en genereer daarna opnieuw.

### `a Plasma Profile operation cannot be posted through a lathe post` (ook Probe)

**Betekenis.** Een postprocessor voor een draaibank laat het werkstuk draaien met het toerental van het gereedschap; een bewerking die niet wordt gedraaid, zou verkeerd worden weggeschreven. Een melding die begint met `a <kind> operation would be posted on the work spindle` is dezelfde weigering voor een bewerking voor het frezen.

**Oplossing.** Post de bewerking met de postprocessor voor de machine die bij die bewerking hoort, snijd deze met aangedreven gereedschap en de C-as als de machine dat heeft, of onderdruk de bewerking.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Betekenis.** Het gereedschap van de bewerking is geen toorts.

**Oplossing.** Kies een toorts als gereedschap; de diameter ervan is de breedte van de snijvoeg.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Betekenis.** Een plasmabewerking heeft geen gereedschapsbaan, dus de controles op de volgorde van snijden en op de snijvoeg hadden niets te beoordelen.

**Oplossing.** Selecteer de bewerking, klik op **Generate** en post daarna opnieuw.

### `the 3D stock sim does not run for plasma`

**Betekenis.** Geen fout: het rapport meldt dat een toorts wordt beoordeeld volgens de regels voor plasma (volgorde van snijden, kruisen van de snijvoeg en dergelijke) en niet door de 3D-simulatie van het materiaal.

**Oplossing.** Geen; als de regels voor plasma het programma weigeren, noemt de postprocessor het probleem.

## Een probleem melden of een functie aanvragen

Open **Report an issue** op de statusbalk, naast **Debug info**. Voer een korte titel in en kies dan **Report a bug** of **Request a feature**. CamCraft opent een vooraf ingevulde GitHub-issue in uw browser. De titel, de diagnostische informatie en het label voor bug of verbetering zijn ingevuld. Voeg toe wat er gebeurde en met welke stappen het te reproduceren is, en dien de issue daarna in op GitHub. Het openen van de browser dient de issue niet voor u in.

Dezelfde knop vraagt om een schermafbeelding van het hele venster van de applicatie en kopieert die naar het klembord. Plak de afbeelding in de beschrijving van de GitHub-issue. De statusregel bevestigt het kopiëren of meldt dat er geen schermafbeelding is aangekomen. Controleer eerst de openstaande issues om een dubbele melding te voorkomen. Als CamCraft de afbeelding van het venster niet kan teruglezen, meldt de statusregel dat en blijft deze niet op kopiëren staan. Het volledige tekstrapport blijft behouden.

## Verbindingsinstellingen van AI Chat

Open **AI Chat** via **View > Panels**. Kies een **Provider** en een **Model**. Desktopversies ondersteunen Anthropic, OpenAI (ChatGPT-modellen), Gemini en Ollama. Alle lokale voorinstellingen van het paneel gebruiken Ollama. Het paneel heeft geen veld voor een endpoint. Voor andere runtimes en externe agents, zie de [AI-handleiding](../../automate/ai/). Cloudsleutels worden eerst uit `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` of `GEMINI_API_KEY` gehaald, daarna uit de sleutelhanger van het besturingssysteem. Gebruik **Set API key...** in het paneel om een sleutel in de sleutelhanger van het besturingssysteem op te slaan; sleutels worden niet in het project of in de voorkeuren opgeslagen.

**Offline only** (in **Settings > AI**) wordt tussen sessies onthouden en staat alleen loopback-endpoints op deze computer toe. Schakel dit uit om een cloudprovider te gebruiken. Een niet-lokaal endpoint met onversleuteld HTTP wordt geweigerd. Dit is een korte verwijzing over de verbinding; zie de [AI-handleiding](../../automate/ai/) voor alle configuratiestappen.

## Nog niet behandeld

Weigeringen bij draadvonken en zinkvonken staan nog niet op deze pagina. Komt u een melding tegen die hier niet staat, [meld deze dan](https://github.com/NeoTech/Camcraft/issues) met de tekst en, als dat kan, het projectbestand.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
