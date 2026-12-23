+++
title = "Lasersnijden"
description = "De bewerking Laser Profile (laserprofiel): snijvoeg, richting van de snede, contour benaderen en verlaten, bruggetjes, vermogen, de benodigde lasersnijder en de weigeringen die u het vaakst tegenkomt."
weight = 8
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is de naslag voor **Laserprofiel** (laserprofiel), de enige soort in de groep **Laser** van het lint [bewerkingen](@/guide/operations/_index.md). Zie die pagina voor de tabbladen zelf en voor wat een klik selecteert; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

Lengtes zijn in mm (inches in een inchdocument), voedingen in mm/min (in/min), tijden in seconden, vermogen in procenten van het maximum van de laserbron.

Blauw toont de verplaatsing van de bewerking; grijs toont het werkstuk. Het schema is geen gegenereerde NC-baan en heeft geen schaal.

## De machine, het gereedschap en de post

**Een lasersnijder.** Laser Profile (laserprofiel) heeft een opspanning nodig waarvan de machine een lasersnijder is (machinesoort `laser`, zie [Machines](@/guide/check-and-post/machines.md)).

**Een laserkop.** Het gereedschap is een **Laser head**, en de diameter ervan is de snijvoegbreedte. De startcatalogus bevat `LZ-KERF-020` (snijvoeg 0.2 mm). Een andere gereedschapssoort wordt geweigerd ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (een laserprofiel gebruikt een laserkop, geen ander gereedschap; de diameter ervan is de snijvoegbreedte)).

**De post Grbl 1.1 Laser.** De meegeleverde machinesjabloon `Grbl laser cutter (template)` (de machinemodus **Laser cutting**) noemt de post `Grbl 1.1 Laser`, en dat is de enige post die een lasersnijder krijgt. Voor elke snede schrijft deze een ijlgang naar het doorsteekpunt, het doorsteken met constant vermogen (`M3` met een wachttijd `G4` ter lengte van de doorsteektijd, geen wachttijd als de doorsteektijd 0 is), dan de snede met dynamisch vermogen (`M4`), en `M5` vóór de volgende ijlgang. Het S-woord is het vermogen: vol vermogen is S1000, tenzij u de postoptie `maxPower` wijzigt. De programmakop geeft aan dat u vóór de run op de besturing `$32=1` (lasermodus) moet instellen en `$30` op die waarde moet zetten.

De post weigert, met vermelding van de naam, een sectie zonder laservermogen (een baan voor frezen, plasma of waterstraal), een machine die geen lasersnijder is, een spiltoerental, koelvloeistof, **In control**-correctie (G41/G42), een snede waarbij Z verandert, een vaste cyclus en een snede buiten de opgegeven slag. Een andere post op een lasersnijder wordt geweigerd, met vermelding van de naam. De materiaalsimulatie beoordeelt de verwijdering door de laser niet.

## Laserprofiel

{{ <icon name="op-laser-profile" /> }} ![Bovenaanzicht van de straal die eerst het gat snijdt vanaf een doorsteekpunt in het gat, en daarna de omtrek van de dikke plaat vanaf een doorsteekpunt in het afval.](../../../operation-paths.svg#LaserProfile)

**Voor:** het uitsnijden van stukken uit vlakke plaat met een laserstraal: één doorlopende snede per contour, met de snijvoeg verschoven naar de afvalkant, contour benaderen dat in het afval begint, en gaten die worden gesneden vóór de buitenomtrek die het stuk losmaakt. De snede volgt dezelfde regels als het [Waterjet Profile (waterstraalprofiel)](@/guide/operations/operations-waterjet.md).

**Selecties:** de gesloten contouren en open trajecten die moeten worden gesneden, op het tabblad Geometry. Zonder selecties wordt het doorlopende silhouet van het model gesneden. Een geplaatst DXF-profiel in zijn geheel werkt ook als bron: elke keten van de schets wordt via de plaatsing ervan gelezen, de snijvoeg ligt aan de afvalkant (buiten de buitenomtrek, binnen een gat), en de gaten worden eerst gesneden. Een ongeldige ring wordt geweigerd, met vermelding van de naam. Geselecteerde ketens van een DXF-profiel worden nog steeds geweigerd, met vermelding van de naam.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Snijvoegbreedte | Laserkop: de diameter van de laserkop |
| Geometrie | Correctie | In de computer (verschoven baan); of in de besturing (G41/G42) |
| Geometrie | Richting | Buiten CW, gaten CCW; of Omgekeerd: buiten CCW, gaten CW |
| Geometrie | Kant bij open traject | Op de hartlijn |
| Geometrie | Bogen als lijnen versturen | uit (lijntolerantie 0.01 indien aan) |
| Hoogtes | Veiligheidsafstand (straal uit) / Bovenkant plaat / Onderkant plaat | uit de opspanning |
| Gangen | Vasthouden met bruggetjes | uit |
| Contour benaderen / Contour verlaten | Vorm van contour benaderen/verlaten | Boog |
| Contour benaderen / Contour verlaten | Lengte contour benaderen / Lengte contour verlaten | 2 / 1 |
| Voedingen | Voeding bij snijden | 600 |
| Voedingen | Vermogen | 50 % |
| Voedingen | Doorsteektijd | 0.5 |

**Snijvoeg.** De baan is het midden van de straal: elke snijbeweging ligt op een halve snijvoeg van het stuk, aan de afvalkant. Er wordt één doorlopende snede gemaakt aan de bovenkant van de plaat; er zijn geen dieptestappen.

**Bruggetjes.** **Hold with tabs** laat ongesneden openingen ter grootte van **Tab width** over die een stuk in de plaat vasthouden. **Automatic tabs** verdeelt een aantal bruggetjes, of één bruggetje per tussenafstand, gelijkmatig rond elke buitencontour, uit de buurt van scherpe hoeken. Bij een tussenafstand is geen enkele snede tussen twee bruggetjes langer dan die afstand: als een bruggetje van een hoek weg moet, voegt CamCraft een extra bruggetje toe. Een bruggetjespositie houdt de contour vast die het dichtst bij de X, Y ervan ligt. Een contouroverschrijving geeft de contour die het dichtst bij het punt ervan ligt eigen automatische bruggetjes, of geen. **Suppress an automatic tab** (tabblad Passes) laat het automatische bruggetje weg dat het dichtst bij een door u opgegeven punt ligt, binnen de bruggetjesbreedte plus de straal van de snijvoeg; de andere bruggetjes behouden hun plaats. Een punt dat geen automatisch bruggetje aanwijst, of twee punten die hetzelfde bruggetje aanwijzen, worden geweigerd, met vermelding van de naam. MCP `edit_operation` stelt de lijst in met `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (tabblad Passes) verplaatst het eerste automatische bruggetje van elke contour over deze afstand langs de snede ervan, vanaf het midden van de langste rand; de andere volgen, het aantal blijft gelijk, en de verschuiving loopt rond de contour door. 0 (de standaardwaarde) plaatst de bruggetjes waar ze altijd stonden. MCP `edit_operation` stelt dit in met `{"tabs": {"start_offset": 10}}`.

**Hoeklussen en oversnijding.** Net als bij [Plasma Profile (plasmaprofiel)](@/guide/operations/operations-plasma.md) kan een buitenhoek die de snede over een opgegeven hoek of meer draait een driehoekige of boogvormige lus in het afval krijgen, en **oversnijding** snijdt elke gesloten contour door tot voorbij het startpunt. Ze worden via MCP ingesteld (`corner_loops` en `overcut`), worden geweigerd met **In control**-correctie en worden met de snijvoeg getoetst aan het stuk en de aangrenzende stukken. Een lus waarvoor geen ruimte is, wordt ingekort, of geweigerd met vermelding van de naam.

**Vermogen.** Het vermogen is een percentage van het maximum van de bron: meer dan 0 en ten hoogste 100. De pagina noemt een vermogen buiten dat bereik, en de opdracht weigert het.

**Voedingen.** Geef het vermogen en de voeding voor het materiaal en de plaatdikte op volgens de snijgegevens van de bron. De standaardwaarden zijn slechts een uitgangspunt.

**Veelvoorkomende weigeringen:** "laser profile: no contour to cut" (laserprofiel: geen contour om te snijden); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (laserprofiel: het vermogen ligt buiten het toegestane percentage van het maximum van de bron); "laser profile: the kerf width must be a positive number (it is ...)" (laserprofiel: de snijvoegbreedte moet een positief getal zijn); "laser profile: the sheet's bottom (...) stands above its top (...)" (laserprofiel: de onderkant van de plaat ligt boven de bovenkant ervan).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
