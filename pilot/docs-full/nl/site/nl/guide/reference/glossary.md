+++
title = "Woordenlijst"
description = "Wat de termen van CamCraft betekenen, in de woorden die de app gebruikt, met de pagina van de handleiding die elke term behandelt."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Elk item legt uit hoe CamCraft de term gebruikt en verwijst naar de pagina van de handleiding die de term uitgebreid behandelt. De termen staan in alfabetische volgorde.

**Adaptive.** Een bewerkingstype van Milling 2D dat een gebied in adaptieve gangen voorbewerkt, en ook een van de strategieën van 3D Pocket. Zie [Bewerkingen](@/guide/operations/_index.md).

**Capabilities.** Het masker dat een `.cps`-post in zijn manifest opgeeft: 1 voor frezen en 2 voor draaien. Een post die geen masker opgeeft, wordt gelezen als niet geschikt voor draaien, zodat CamCraft nooit raadt wat een dialect spreekt. Zie [Posten](@/guide/check-and-post/posting.md#post-processors).

**Overgedragen materiaal.** Het materiaal dat een opspanning achterlaat. Een latere opspanning kan dit als bron voor het uitgangsmateriaal nemen in plaats van het ruwe materiaal, zodat de verificatie en de restbewerking het al verwijderde materiaal zien. Nieuwe opspanningen kunnen ook het materiaal en de nulpuntverschuiving overnemen van de actieve opspanning. Zie [Opspanningen](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Botsing.** Een beweging die een werkstukhouder raakt. De post controleert het hele programma op botsingen en weigert het te schrijven als een beweging er een raakt. Zie [Posten](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL-data.** Cutter location data: de neutrale lijst met gereedschapsposities die CAM maakt voordat een post die omzet in G-code. Zie [Van model tot machine](@/guide/model-to-machine.md#the-five-steps).

**Dialect.** De eigen variant van G-code van de besturing, die een postscript schrijft. De pagina Post biedt de dialecten op naam aan. Zie [Posten](@/guide/check-and-post/posting.md#post-processors).

**Proefrun.** Een programma uitvoeren zonder te verspanen (een lege snede), om alarmen en verkeerde bewegingen veilig op te sporen. Zie [Van model tot machine](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Een aparte converter van native CAD-bestanden naar SolidCraft-ontwerpen (`.sc`). Het is geen onderdeel van CamCraft. Zie [Van model tot machine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Berekent de gereedschapsbaan van een bewerking en controleert die. Als het genereren geen veilige baan kan maken, stopt het met een melding die de instelling of geometrie noemt die de oorzaak is, en het laat nooit een gedeeltelijke baan achter. Zie [Bewerkingen](@/guide/operations/_index.md#generating).

**Ongewenste insnijding.** Materiaal dat van het stuk is weggenomen waar het programma in het model snijdt. De post weigert een programma met een ongewenste insnijding, en Deviate toont waar die zit. Zie [Een weigering lezen](@/guide/reference/refusals.md#common-post-refusals).

**Gereedschapshouder.** De gereedschapshouder die het gereedschap klemt. Een houderprofiel wordt in de gereedschapseditor getekend of uit de houderbibliotheek gehaald, en een houder die het stuk raakt, wordt als waarschuwing bij de bewerking gemarkeerd. De handleiding geeft details in [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md#holders-and-profiles).

**Houderbody.** De body van de gereedschapshouder, het deel boven de neus dat het tabblad Body van de gereedschapseditor tekent. Deze wordt net als de rest van de houder gecontroleerd ten opzichte van het stuk. Zie [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Aangedreven gereedschap.** Een aangedreven gereedschap in de revolverkop van een draaibank of een frees-draaimachine. Wanneer een baan C-hoeken van de spil opgeeft, is het werk met aangedreven gereedschap: het S-woord drijft het aangedreven gereedschap aan, en het werkstuk draait alleen op C. Zie [Opspanningen](@/guide/set-up/setups.md#machines).

**MCP.** Het Model Context Protocol. `camcraft-cli mcp` biedt CamCraft aan als MCP-server, zodat een AI-agent het zonder grafische interface kan aansturen met dezelfde commando's die ongedaan kunnen worden gemaakt en die het venster gebruikt. Zie [Posten](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** In CamCraft is dit een draaibank (een multitasking-draaicentrum) die ook freest met aangedreven gereedschap, meestal op een C-as, zodat hij in één opspanning freest en draait. Mill-turning in de groep Setup toont zowel de bewerkingsgroepen voor frezen als die voor draaien. De ingebouwde machine is `millturn.mch` (Multitasking 5-axis). Hetzelfde woord wordt soms gebruikt voor draaien op een freesmachine, wat een andere opspanning is: zie dat lemma. Zie [Opspanningen](@/guide/set-up/setups.md#machines).

**Model.** Een geïmporteerd 3D-raster, STEP-bestand of SolidCraft-ontwerp (STL, OBJ, STEP, `.sc` of `.solidcraft`) dat het werkstuk beschrijft. Importeer het met **Model** in de groep File. Zie [Eerste gebruik](@/guide/getting-started/first-run.md#a-first-toolpath).

**Native bestand.** Het eigen bestand van een CAD-programma (`.f3d`, `.sldprt`), met de bewerkbare kenmerkgeschiedenis. CamCraft opent het niet: exporteer STEP, of converteer het met Dutchman. Zie [Van model tot machine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Bewerking.** Eén bewerkingsstap: een gereedschap, een te bewerken gebied en de manier van bewerken, ingesteld op de tabbladen Geometry, Heights, Passes, Lead in / Lead out, Feeds en (bij enkele soorten) Machine. Zie [Bewerkingen](@/guide/operations/_index.md).

**Werkstuk.** Het fysieke stuk dat wordt bewerkt. De modellen beschrijven het, het uitgangsmateriaal wordt door verspanen tot dit stuk gevormd, en Deviate vergelijkt het bewerkte materiaal ermee. Zie [Eerste gebruik](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Een postprocessor: een `.cps`-script dat de bewerkingen omzet in het NC-programma van één besturing. Een opspanning kiest haar post op de pagina Post, of laadt een eigen post met **Load post (.cps)**. Zie [Posten](@/guide/check-and-post/posting.md#post-processors).

**Verminderde nauwkeurigheid.** Een STEP-model dat is geïmporteerd met een grover raster dan de importfunctie belooft. De modelpagina markeert dit, en de programmapoort weigert te posten op basis van oordelen die zij niet kan waarmaken, totdat het model opnieuw met een hoger stappenbudget is geïmporteerd. Zie [Eerste gebruik](@/guide/getting-started/first-run.md#a-first-toolpath).

**Weigering.** CamCraft wijst een handeling af die het niet veilig kan maken. Een geweigerde post, wijziging of generatie schrijft niets en noemt de reden; het is geen crash. Zie [Een weigering lezen](@/guide/reference/refusals.md).

**Restmateriaal.** Het materiaal dat na de eerdere bewerkingen nog niet is weggenomen en van waaruit latere bewerkingen en de restbewerking werken. **Frame rest** brengt het beeld naar de ergste niet-bewerkte plek. Zie [Bewerkingen](@/guide/operations/_index.md#checking).

**Opspanning.** Eén manier waarop het werkstuk op één machine wordt vastgehouden: het uitgangsmateriaal, de nulpuntverschuiving, de machine, de post, de werkstukhouders, de gereedschappen en de bewerkingen. Zie [Opspanningen](@/guide/set-up/setups.md).

**Opspanningsblad.** Een tekstpagina voor één opspanning met haar gereedschappen in wisselvolgorde, met de lengtes van de snijbewegingen en de ijlgangbewegingen en de geschatte tijd. **Export setup sheets…** schrijft deze bladen; posten doet dat niet. Zie [Opspanningen](@/guide/set-up/setups.md#setup-sheets).

**Single block.** Een modus van de besturing die één NC-regel uitvoert en dan wacht. Het is de veilige manier om een nieuw programma stap voor stap te doorlopen. Zie [Proefdraaien](@/guide/fundamentals/proving-out.md).

**Verouderd.** Een bewerking waarvan de gereedschapsbaan niet meer overeenkomt met de invoer: het model, het uitgangsmateriaal, het gereedschap, de nulpuntverschuiving of de eigen instellingen zijn gewijzigd nadat de baan is gegenereerd. Een verouderde bewerking blokkeert het posten totdat ze opnieuw is gegenereerd. Zie [Bewerkingen](@/guide/operations/_index.md#generating).

**Snijdiepte.** De verspaande diepte per gang langs de gereedschapsas, een instelling op het tabblad Passes. Zie [Bewerkingen](@/guide/operations/_index.md#the-settings-tabs).

**Zijdelingse verplaatsing.** De zijwaartse afstand tussen aangrenzende gangen, een instelling op het tabblad Passes. Auto past de restribbelwet toe waar de bewerkingssoort die biedt. Zie [Bewerkingen](@/guide/operations/_index.md#the-settings-tabs).

**Uitsteeklengte.** De lengte van de gereedschapspunt tot het neusvlak van de gereedschapshouder: de spaangroef plus de schacht, weergegeven op het houderprofiel van het gereedschap. Zie [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md#holders-and-profiles).

**Uitgangsmateriaal.** Het ruwe blok waaruit het werkstuk wordt verspaand: een balk, een cilinder of een kopie van een model, ingesteld met **Stock** in de groep Setup. Verify en de simulatie nemen er materiaal van weg. Zie [Opspanningen](@/guide/set-up/setups.md).

**Overmaat.** Materiaal dat op het werkstuk blijft staan om door een latere bewerking te worden verwijderd, ingesteld als **Stock to leave** op het tabblad Passes. Zie [Bewerkingen](@/guide/operations/_index.md#the-settings-tabs).

**Gereedschapsnummer.** Het `T`-nummer dat een programma oproept (ook het pocketnummer genoemd). Het moet overeenkomen met het gereedschap dat op die plaats in de machine is geladen, en met de rij van het gereedschap in de gereedschapstabel van de besturing. Zie [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md).

**Lengtecorrectie en radiuscorrectie.** De gemeten lengte (`H`) en radius (`D`) van een gereedschap, opgeslagen in de besturing onder het gereedschapsnummer. Zie [Van model tot machine](@/guide/model-to-machine.md#at-the-machine).

**Gereedschapsspil.** De spil die de frees laat draaien, in tegenstelling tot de hoofdspil die de klauwplaat draagt. De S van een post voor frezen drijft deze spil aan. Zie [Opspanningen](@/guide/set-up/setups.md#machines).

**Gereedschapsbaan.** De freesbewegingen die een bewerking genereert en bij de bewerking in de cache bewaart. **Paths** toont alle gereedschapsbanen in de cache tegelijk. Zie [Bewerkingen](@/guide/operations/_index.md#generating).

**Draaien op een freesmachine.** Een freesmachine die als draaibank wordt gebruikt: het werkstuk draait in de freesspil, de draaibeitels staan op de tafel en elk gereedschap heeft een eigen nulpuntverschuiving. Sommige werkplaatsen noemen dit ook "mill-turn", maar het is niet de soort Mill-turn van CamCraft (aangedreven gereedschap op een draaibank). CamCraft heeft hiervoor bij een freesopspanning een modus met het werkstuk in de spil, die alleen via MCP kan worden ingesteld. De neus van de spantang en de naburige gereedschappen op de tafel worden nog niet op botsingen gecontroleerd: controleer die veiligheidsafstanden zelf.

**Verify.** De controle van het hele programma voordat het wordt geschreven: in het gesimuleerde materiaal is nergens in het model gesneden, geen beweging raakt een werkstukhouder, en geen beweging overschrijdt een grens die de gemonteerde machine opgeeft. Zie [Posten](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Het werkstukcoördinatenstelsel waarin het programma is geschreven. Elke opspanning heeft er een, en de post benoemt het als G54 tot en met G59. Zie [Opspanningen](@/guide/set-up/setups.md#work-offset).

**Nulpuntverschuiving.** De plaatsing van het coördinatenstelsel (WCS) op het uitgangsmateriaal, ingesteld met **Origin** in de groep Setup. Hoogtes die vanaf de nulpuntverschuiving worden gemeten, lezen de verschuiving van de opspanning. Zie [Opspanningen](@/guide/set-up/setups.md#work-offset).

**Hoofdspil.** De spil die de klauwplaat draagt op een draaibank of mill-turn-machine. Een sectie voor draaien begint op deze spil, en een constant toerental (G97) boven de toegestane waarde van de klauwplaat in de opspanning wordt geweigerd in plaats van begrensd. Zie [Opspanningen](@/guide/set-up/setups.md#machines).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
