+++
title = "Plasmasnijden"
description = "De bewerking Plasma Profile (plasmaprofiel): snijvoeg, richting van de snede, contour benaderen en verlaten, kleine gaten, de benodigde plasmatafel en post, en de weigeringen die u het vaakst tegenkomt."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is de naslag voor **Plasma Profile** en **Center Punch** in de groep **Plasma** van het lint [bewerkingen](@/guide/operations/_index.md). Zie die pagina voor de tabbladen zelf en voor wat een klik selecteert; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

Lengtes zijn in mm (inches in een inchdocument), voedingen in mm/min (in/min).

Blauw toont de verplaatsing van de bewerking; gestreept oranje toont het aanlopen en terugtrekken; grijs toont het werkstuk. Deze schema's zijn geen gegenereerde NC-banen en hebben geen schaal.

## De machine, het gereedschap en de post

**Een plasmatafel.** Plasma Profile (plasmaprofiel) heeft een opspanning nodig waarvan de machine een plasmatafel is, zoals de ingebouwde **Tormach 1300PL**; een freesmachine, een draaibank of een frees-draaimachine (met aangedreven gereedschap) wordt geweigerd ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first" (een bewerking Plasma Profile is plasmasnijwerk; de machine van de opspanning is van een andere soort: monteer eerst een plasmatafel)). Een plasmatafel neemt op haar beurt geen andere soort aan ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)" (de machine van de opspanning is een plasmatafel, die alleen plasmabewerkingen snijdt)).

**Een toorts.** Het gereedschap is een plasmatoorts, en de diameter ervan is de snijvoegbreedte. Al het andere wordt geweigerd ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width" (een plasmaprofiel gebruikt een plasmatoorts, geen ander gereedschap; de diameter ervan is de snijvoegbreedte)); een toorts vermeldt geen toerental ("a plasma torch turns no spindle - its rpm must be 0 ..." (een plasmatoorts drijft geen spil aan; het toerental moet nul zijn)).

**Een plasmapost.** De post **Tormach PathPilot Plasma** is bestemd voor plasmatafels, en alleen daarvoor. De machinecontrole toetst de X/Y-slag en de voeding aan de tafel, en weigert een spilwoord, een gekantelde of gedraaide beweging, of meer gereedschappen dan de tafel kan bevatten. Z is de toortslift: de besturing stelt de hoogte voor doorsteken en snijden in, dus de snijdiepte en de Z-slag worden niet beoordeeld, en de 3D-materiaalsimulatie wordt niet uitgevoerd voor een toorts. De doorlopende snede wordt in plaats daarvan beoordeeld door de plasmaregels bij de postcontrole (hieronder).

## Plasma Profile (plasmaprofiel)

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Bovenaanzicht van de verplaatsing van de toorts vanaf een doorsteekpunt langs het contour benaderen en het buitenprofiel van de dikke plaat.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile (plasmaprofiel) gebruikt een startpunt en een uittreepunt. Het doorsteken gebeurt bij het contour benaderen dat op het startpunt uitkomt. Het contour verlaten en het uitschakelen van de toorts gebeuren op het uittreepunt. Een selectie waarbij een plasmaregel niet kan worden aangehouden, wordt geweigerd, met vermelding van de naam.

<a id="stored-torch-recipes"></a>

### Opgeslagen toortsrecepten

Een plasmatoorts kan recepten met snijgegevens opslaan per materiaal en exacte dikte van de dikke plaat. Elk recept vermeldt de voeding bij het snijden en de snijvoeg. Het kan ook de hoogtes voor snijden, doorsteken en overdracht bevatten, de doorsteekvertraging, het percentage en de wachttijd voor de puddle jump, de stroomsterkte, de boogspanning, de doorsteekcapaciteit en een markering voor starten vanaf de rand. Lege optionele waarden betekenen dat de eigen tabel van de besturing geldt; er worden geen waarden uit snijtabellen meegeleverd of afgeleid.

Recepten komen binnen via een project, een gereedschapsbibliotheek of een gereedschapsdefinitie via MCP. De gereedschapseditor behoudt ze, maar heeft nog geen recepteditor. **Opgeslagen recepten stellen nog geen bewerkingsparameters, gereedschapsbanen of geposte uitvoer in.** Stel de bewerking of de tabel van de besturing nog steeds uitdrukkelijk in.

Een ongeldig recept wordt geweigerd, en de melding noemt de naam van het gereedschap. Dikte, snijvoeg en voeding moeten positief zijn. Dubbele combinaties van materiaal en dikte worden geweigerd. Een dikke plaat die dikker is dan de opgegeven capaciteit voor doorsteken, vereist een start vanaf de rand. Het materiaal alleen kiest nooit een recept voor een dikte, en de dichtstbijzijnde dikte wordt niet gebruikt.

### Instellingen van de bewerking

**Waarvoor:** stukken uit een vlakke dikke plaat snijden: één doorlopende snede per contour, met de snijvoeg verschoven naar de afvalzijde, boogvormig contour benaderen en verlaten, eerst de gaten en dan pas de buitenomtrek die het stuk lossnijdt, en een langzamere snede met doorsteken in het midden voor kleine gaten.

**Selecties:** de te snijden gesloten contouren en open trajecten, op het tabblad Geometry. Zonder selecties wordt het doorlopende silhouet van het model gesneden. Een gesloten contour wordt gesneden met de snijvoeg aan de afvalzijde; een open traject wordt op zijn hartlijn gesneden, zonder snijvoegzijde en zonder contour benaderen of verlaten.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Snijvoegbreedte | Toorts: de diameter van de toorts |
| Geometrie | Correctie | In de computer (verschoven baan); of in de besturing (G41/G42) |
| Geometrie | Richting | Buiten CW, gaten CCW; of Omgekeerd: buiten CCW, gaten CW |
| Hoogtes | Veiligheidsafstand (toorts uit) | 25 boven de bovenkant van het ruwe materiaal |
| Hoogtes | Bovenkant dikke plaat / Onderkant dikke plaat | bovenkant model / onderkant model |
| Hoogtes | Hoogte bij doorsteken / Hoogte bij snijden | Besturing (leeg) |
| Gangen | Klein gat onder | 32 |
| Gangen | Voeding voor kleine gaten | 65 % |
| Gangen | Overbranden | 0 |
| Gangen | Vasthouden met bruggetjes | uit |
| Contour benaderen / Contour verlaten | Lengte contour benaderen / Lengte contour verlaten | 5 / 3 |
| Voedingen | Voeding bij snijden / Vertraging bij doorsteken | AutoFS (leeg: de materiaaltabel van de besturing) |

**Snijvoeg.** De baan is die van het midden van de toorts: elke beweging met brandende toorts ligt een halve snijvoeg van het stuk af, aan de afvalzijde. **In control** post de omtrek van het stuk met G41/G42 en laat de besturing die verschuiven; hiervoor zijn rechte bewegingen voor contour benaderen en verlaten nodig die minstens zo lang zijn als de straal van de snijvoeg.

**Richting.** Standaard worden buitencontouren rechtsom en gaten linksom doorlopen, zodat de haakse snijkant van de vlamboog op het stuk valt en de schuine snijkant op het afval. **Reversed** verwisselt beide, en de baan vermeldt dat.

**Contour benaderen en verlaten.** Bogen aan de afvalzijde. Als er naast het stuk geen ruimte is voor deze beweging, wordt ze ingekort, en de baan vermeldt dat ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). De ruimte wordt langs de hele beweging getest, koorde voor koorde, zodat een smal naburig stuk tussen twee punten van de beweging nooit wordt gekruist: de beweging wordt ingekort, of geweigerd met een melding die haar noemt wanneer geen enkele lengte past. Dezelfde test geldt voor het contour benaderen en verlaten bij waterstraal en laser, voor het contour benaderen bij kleine gaten en voor de lijn van het doorsteken.

**Kleine gaten.** Bij een gat met een doorsnede kleiner dan **Small hole below**, of kleiner dan 1.5x de dikte van de dikke plaat, begint het contour benaderen nabij het midden, is er geen beweging voor contour verlaten (in plaats daarvan loopt de **Overburn** voorbij het startpunt) en wordt er gesneden met **Small hole feed** van de voeding bij snijden.

**Bruggetjes.** **Hold with tabs** laat ongesneden openingen van **Tab width** over die een stuk in de dikke plaat vasthouden, zodat het niet omhoog tegen de toorts kan kantelen. **Automatic tabs** verdeelt een aantal bruggetjes, of een bruggetje per tussenafstand, gelijkmatig rond elke buitencontour, vrij van scherpe hoeken. Bij een tussenafstand is geen enkele snede tussen twee bruggetjes langer dan die tussenafstand: als een bruggetje van een hoek weg moet worden verplaatst, voegt CamCraft een extra bruggetje toe. Een bruggetjespositie houdt de contour vast die het dichtst bij zijn X, Y ligt. Een contouroverschrijving geeft de contour die het dichtst bij haar punt ligt eigen automatische bruggetjes, of geen. Een contour met bruggetjes wordt in delen gesneden: de toorts gaat bij elk bruggetje uit en wordt erna opnieuw ontstoken, met rechte bewegingen voor contour benaderen en verlaten. Een bruggetje op een klein gat, of op een contour met een startpunt of uittredepunt, wordt geweigerd met een melding die het noemt. Elk deel neemt de lengtes voor contour benaderen en verlaten van zijn contour over, inclusief de overschrijving daarvan; een stijl van contour benaderen of verlaten die over het bruggetje zou lopen, wordt haaks op de snede gelegd. Bij een start vanaf de rand begint elk deel afzonderlijk buiten de rand van de dikke plaat, en een deel dat door geen enkele rechte baan vanaf de rand van de dikke plaat wordt bereikt, wordt geweigerd met een melding die het noemt.

**Eén automatisch bruggetje onderdrukken.** De regels voor bruggetjes op het tabblad Passes tonen **Suppress an automatic tab** zolang een contour automatische bruggetjes heeft. Geef een punt op: het automatische bruggetje waarvan het midden van de opening het dichtst bij dat punt ligt, binnen de bruggetjesbreedte plus de straal van de snijvoeg, wordt weggelaten, en de andere bruggetjes blijven op hun plaats. **Remove suppressed tab** verwijdert het punt weer. Een punt dat geen automatisch bruggetje aanwijst, twee punten die hetzelfde bruggetje aanwijzen, een punt dat niet eindig is en een onderdrukking bij een bewerking zonder automatische bruggetjes worden geweigerd met een melding die ze noemt. MCP `edit_operation` stelt de lijst in met `{"tabs": {"suppress": [[x, y]]}}` en wist haar met een lege lijst.

**De automatische bruggetjes verplaatsen.** **Automatic tabs start offset** (tabblad Passes, zichtbaar zolang een contour automatische bruggetjes heeft) verplaatst het eerste automatische bruggetje van elke contour over deze afstand langs de snede, linksom, vanaf het midden van de langste zijde van de contour. De andere bruggetjes volgen met dezelfde steek, en het aantal verandert niet. De verschuiving loopt rond de contour door, en elk bruggetje wordt nog steeds, zoals voorheen, weg van een scherpe hoek of een handmatig bruggetje geschoven. 0 (de standaardwaarde) legt de bruggetjes waar ze altijd lagen. Een waarde die geen getal is, een negatieve waarde, een waarde boven 100000 mm en een verschuiving zonder automatische bruggetjes worden geweigerd met een melding die ze noemt. MCP `edit_operation` stelt dit in met `{"tabs": {"start_offset": 10}}`.

**Hoeklussen en oversnijden.** Elke buitenhoek waar de snede over een opgegeven hoek of meer draait, kan een lus in het afval krijgen, als driehoek of als boog: de snede loopt recht door voorbij de hoek, keert in het afval en komt terug op de volgende zijde, zodat de toorts op de hoek niet vertraagt en geen stilstandtijd op het stuk heeft. **Oversnijden** snijdt elke gesloten contour voorbij het startpunt verder; het contour verlaten begint aan het einde van het oversnijden. Beide worden via MCP ingesteld (`corner_loops` met `min_angle`, `size` en `shape`, en `overcut` in mm); het tabblad Passes toont ze niet. Elke lus wordt getest tegen het stuk en de naburige stukken, vergroot met de straal van de snijvoeg. Een lus zonder ruimte wordt verkleind (in totaal vier pogingen, eerst de opgegeven grootte), en de opmerkingen bij de baan vermelden dat; als geen enkele poging past, wordt de bewerking geweigerd met een melding die haar noemt. De opmerking bij de baan geeft het grootste bereik van de gelegde lussen: controleer dit ten opzichte van de rand van de dikke plaat en de klemmen. Beide worden geweigerd bij correctie met **In control**. Een contour met bruggetjes krijgt geen lus en geen oversnijden, en een klein gat krijgt geen lus (een klein gat behoudt **Overburn**). Een uittredepunt voor plasma moet op of voorbij het einde van het oversnijden liggen.

**Baanregels en actiepunten.** Regels op het tabblad Passes en het tabblad Lead in / Lead out tonen en bewerken voorschriften die de voeding langs de snede wijzigen. Elk voorschrift is een schakelaarregel; de bijbehorende regels zijn alleen zichtbaar zolang het ingeschakeld is, en een voedingsfactor wordt weergegeven als percentage van de voeding bij snijden.

- **Lock THC on small holes** vergrendelt de toortshoogteregeling bij kleine gaten.
- **Corner rule:** een hoek kleiner dan **Corner under angle** wordt gesneden met de voeding **Corner feed**, van **Corner before** vóór de hoek tot **Corner after** erna, met een optionele **Corner THC lock**. **Corner dwell** (standaard uit) laat de brandende toorts bij elke zulke hoek stilstaan gedurende de stilstandtijd **Corner dwell time**, 0.001 tot 60 s. De Tormach PathPilot-postprocessor voor plasma schrijft daar `G4 P<seconds>`; een postprocessor die geen stilstandtijd kan schrijven, weigert deze met een melding die haar noemt. Een stilstandtijd op de hoek kan niet met hoeklussen worden gecombineerd.
- **Cut end rule:** de laatste **Cut end distance** van een snede loopt met de voeding **Cut end feed**, met een optionele vergrendeling.
- **Lead-in rule** (tabblad Lead in / Lead out): het contour benaderen loopt met **Lead-in feed**, met een optionele vergrendeling.
- **Action points:** **Add action point** geeft een punt (X, Y), een lengte, een voedingsfactor, een THC-vergrendeling en een optionele signaalnaam (A-Z, 0-9, `_`). Het punt werkt over zijn lengte op het deel van de snede dat het dichtst bij zijn positie ligt. Er worden maximaal 256 punten bewaard; **Remove action point** verwijdert er een.

Voor de voorschriften is de verschuiving van de snijvoeg door de computer nodig, niet G41/G42. Toepassen legt ze vast als één wijziging die u ongedaan kunt maken.

**Hoogtes en voedingen.** Eén doorlopende snede aan de bovenkant van de dikke plaat; er zijn geen dieptestappen. Lege hoogtes, voeding en vertraging bij doorsteken worden aan de besturing overgelaten (AutoFS); een opgegeven waarde moet positief zijn ("a stated feed must be positive - leave it blank for the controller's" (een opgegeven voeding moet positief zijn - laat het veld leeg voor die van de besturing)).

**De plasmaregels.** Het genereren weigert elke beweging met brandende toorts waarbij de snijvoeg in het stuk zou komen, en elke rand die de snijvoeg nooit kan bereiken. Bij de controle vóór het posten leiden de snijvolgorde en een kruisende snede tot weigering; een kruisende snijvoeg en een kantelend stuk geven een waarschuwing, die op de regel wordt genoemd:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (geweigerd);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (contour C...: de toorts komt bij X... Y... nooit binnen één snijvoeg van de rand van het stuk - een gleuf, inkeping of spiebaan die smaller is dan de snijvoeg (... mm) wordt door de verschuiving overbrugd en niet gesneden; maak deze breder dan de snijvoeg of gebruik een smallere snijvoeg);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (snijvolgorde: contour C... wordt gesneden na contour C..., die haar omsluit - een gat na zijn buitenomtrek (of een eiland na zijn gat) snijdt in een stuk dat al is losgesneden);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (snedekruising: de snede van contour C... kruist die van contour C... - de snijvoeg loopt door een al uitgesneden stuk);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (snijvoegkruising: contour C... komt binnen een snijvoegbreedte van de snede van contour C... - de hoogteregeling van de toorts kan in de open snijvoeg duiken).

De twee waarschuwingen houden de postprocessor niet tegen. Verify vermeldt elke waarschuwing als een bevinding van het type `plasma_kerf_crossing` of `plasma_tip_up`, met `blocks_post: false`. Dezelfde tekst staat in de waarschuwingen van de bewerking. Lees ze voordat u gaat postprocessen: een schoon verificatieresultaat betekent niet dat er geen plasmawaarschuwingen zijn.

**Veelvoorkomende weigeringen:** "plasma profile: no contour to cut" (plasmaprofiel: geen contour om te snijden); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (de gekozen contour kruist zichzelf - een snijbaan kan haar eigen snijvoeg niet kruisen); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (de gekozen contour heeft geen oppervlakte (een ring met lengte nul of met collineaire punten) - er is niets om omheen te snijden); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (correctie in de besturing vereist om de contour te benaderen een rechte aanloop van minstens de snijvoegradius - de besturing bouwt daarover de verschuiving op; de aanloop om de contour te benaderen is te zien in de melding); "the clearance plane (...) must stand above the cut plane (...)" (het vlak op veiligheidsafstand moet boven het snijvlak liggen); "plasma profile: the plate's bottom (...) stands above its top (...)" (plasmaprofiel: de onderkant van de dikke plaat ligt boven de bovenkant ervan).

## Center Punch

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Bovenaanzicht van de kop in het midden van elke kleine cirkel, met één markering in elk middelpunt en geen markering in de grote cirkel.](../../../operation-paths.svg#CenterPunch)

Center Punch markeert het middelpunt van elk gat dat te klein is om schoon door te steken. Een boor volgt later de markering. De bewerking snijdt niets.

- **Geometry.** Kies de cirkels of gebruik het model: elke gesloten cirkel van de omtrek van het model is een kandidaat. **Minimum diameter** en **Maximum diameter** vormen een bereik. Een cirkel met een diameter binnen het bereik krijgt één markering in het middelpunt. Andere cirkels en andere contouren krijgen geen markering. Als geen enkele cirkel binnen het bereik valt, wordt de bewerking geweigerd en noemt de melding haar bij naam.
- **Dwell.** De wachttijd van elke markering, van 0.001 s tot 60 s.
- **Mark with.** **Torch** ontsteekt de toorts gedurende de wachttijd: de postprocessor schrijft `M200`, `M209 P<dwell>`, `G15`, `G16` en `M205`, zonder snijbeweging. **Marking head** gebruikt de tweede kop van de machine. Het machinebestand vermeldt die kop (zie [Machines](../../check-and-post/machines/)). De postprocessor stuurt de toorts naar de markering min de offset van de kop, en schrijft de inschakelcode van de kop, `G4 P<dwell>` en de uitschakelcode ervan. De toorts wordt niet ontstoken.

Plaats Center Punch vóór de sneden van zijn opspanning. Het programma wordt gepost in de volgorde van de boom. Een Center Punch die na een Plasma Profile (plasmaprofiel) staat, wordt bij de poort van de postprocessor geweigerd, met vermelding van de naam: de snede heeft het stuk losgemaakt, dus een latere markering is niet veilig.

De machinecontrole beoordeelt waar de toorts voor elke markering naartoe gaat, met de offset van de kop toegepast. Een markering die de toorts buiten de slag van X of Y brengt, wordt geweigerd en de melding noemt die bij naam. Een markeerkop die niet in het machinebestand is vermeld, wordt ook geweigerd met vermelding van de naam.

Opspanningen voor waterstraal en laser hebben deze bewerking nog niet.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
