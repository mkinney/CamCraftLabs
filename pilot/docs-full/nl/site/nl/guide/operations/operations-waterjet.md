+++
title = "Waterstraalsnijden"
description = "De bewerking Waterjet Profile: snijvoeg, richting van de snede, aan- en uitloop, bruggetjes, de waterstraalmachine en de post die nodig zijn, en de weigeringen die u het vaakst tegenkomt."
weight = 7
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is het naslagwerk voor **Waterstraalprofiel**, het enige type in de groep **Waterjet** van het lint [bewerkingen](@/guide/operations/_index.md). Zie die pagina voor de tabbladen zelf en voor wat een klik selecteert; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

Lengtes zijn in mm (inches in een document in inches), aanzetten in mm/min (in/min), tijden in seconden.

Blauw toont de verplaatsing van de bewerking; gestreept oranje toont het aanlopen en terugtrekken; grijs toont het werkstuk. Deze schema's zijn geen gegenereerde NC-banen en hebben geen schaal.

## De machine, het gereedschap en de post

**Een waterstraalmachine.** Waterjet Profile heeft een opspanning nodig waarvan de machine een waterstraalsnijmachine is (zie [Machines](@/guide/check-and-post/machines.md)).

**Een spuitmond.** Het gereedschap is een **Waterjet nozzle**, en de diameter ervan is de snijvoegbreedte. Een ander type gereedschap wordt geweigerd ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (een waterstraalprofiel gebruikt een waterstraalspuitmond, niet een ander gereedschap: de diameter ervan is de snijvoegbreedte)).

**Een waterstraalpost.** De generieke ISO-post voor abrasief waterstraalsnijden (`waterjet-iso.cps`) is alleen bedoeld voor waterstraalmachines. Hij opent en sluit de straal voor elke contour, en hij kan bogen als rechte lijnen uitvoeren voor een besturing zonder G2/G3. Wanneer een post zonder de hooks voor de straal een waterstraalsectie tegenkomt, noemen de postwaarschuwingen die post ("... does not define onJetOn / onJetOff - use a waterjet post" (de post definieert onJetOn / onJetOff niet: gebruik een waterstraalpost)).

## Waterstraalprofiel

{{ <icon name="op-waterjet-profile" /> }} ![Bovenaanzicht van de beweging van de straal vanaf een punt voor het doorsteken in het afval, langs een boogvormige aanloop en rond het buitenprofiel van de plaat.](../../../operation-paths.svg#WaterjetProfile)

**Voor:** het uitsnijden van stukken uit vlakke plaat: één snede door de volle plaatdikte per contour, met de snijvoeg verschoven naar de afvalzijde, aanlopen die in het afval beginnen, en gaten die worden gesneden vóór de buitencontour die het stuk lossnijdt.

**Selectie:** de gesloten contouren en open trajecten die u wilt snijden, op het tabblad Geometry. Zonder selectie snijdt de bewerking het silhouet van het model door de volle dikte.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Snijvoegbreedte | Spuitmond: de diameter van de spuitmond |
| Geometrie | Correctie | In de computer (verschoven baan); of in de besturing (G41/G42) |
| Geometrie | Richting | Buiten CW, gaten CCW; of Omgekeerd: buiten CCW, gaten CW |
| Geometrie | Kant bij open traject | Op de hartlijn |
| Geometrie | Bogen als lijnen versturen | uit (lijntolerantie 0.01 indien aan) |
| Hoogtes | Veiligheidsafstand (straal uit) / Bovenkant plaat / Onderkant plaat | uit de opspanning |
| Gangen | Vasthouden met bruggetjes | uit |
| Contour benaderen / Contour verlaten | Vorm van contour benaderen/verlaten | Boog |
| Contour benaderen / Contour verlaten | Lengte contour benaderen / Lengte contour verlaten | 3 / 2 |
| Voedingen | Voeding bij snijden | 100 |
| Voedingen | Tijd voor doorsteken / Vertraging abrasief | 1 / 0 |

**Snijvoeg.** De baan is het hart van de straal: elke snijbeweging ligt op een halve snijvoeg van het stuk, aan de afvalzijde. Er wordt één snede door de volle plaatdikte gemaakt, met de baan op de hoogte van de bovenkant van de plaat; er zijn geen dieptestappen.

**Bruggetjes.** **Hold with tabs** laat ongesneden openingen ter grootte van **Tab width** over die een stuk in de plaat vasthouden. **Automatic tabs** verdeelt een aantal bruggetjes, of één bruggetje per tussenafstand, gelijkmatig rond elke buitencontour, uit de buurt van scherpe hoeken. Bij een tussenafstand is geen enkele snede tussen twee bruggetjes langer dan die afstand: als een bruggetje van een hoek weg moet, voegt CamCraft een extra bruggetje toe. Een bruggetjespositie houdt de contour vast die het dichtst bij de X, Y ervan ligt. Een contouroverschrijving geeft de contour die het dichtst bij het punt ervan ligt eigen automatische bruggetjes, of geen. **Suppress an automatic tab** (tabblad Passes) laat het automatische bruggetje weg dat het dichtst bij een door u opgegeven punt ligt, binnen de bruggetjesbreedte plus de straal van de snijvoeg; de andere bruggetjes behouden hun plaats. Een punt dat geen automatisch bruggetje aanwijst, of twee punten die hetzelfde bruggetje aanwijzen, worden geweigerd, met vermelding van de naam. MCP `edit_operation` stelt de lijst in met `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (tabblad Passes) verplaatst het eerste automatische bruggetje van elke contour over deze afstand langs de snede ervan, vanaf het midden van de langste rand; de andere volgen, het aantal blijft gelijk, en de verschuiving loopt rond de contour door. 0 (de standaardwaarde) plaatst de bruggetjes waar ze altijd stonden. MCP `edit_operation` stelt dit in met `{"tabs": {"start_offset": 10}}`.

**Hoeklussen en oversnijding.** Net als bij [Plasma Profile (plasmaprofiel)](@/guide/operations/operations-plasma.md) kan een buitenhoek die de snede over een opgegeven hoek of meer draait een driehoekige of boogvormige lus in het afval krijgen, en **oversnijding** snijdt elke gesloten contour door tot voorbij het startpunt. Ze worden via MCP ingesteld (`corner_loops` en `overcut`), worden geweigerd met **In control**-correctie en worden met de snijvoeg getoetst aan het stuk en de aangrenzende stukken. Een lus waarvoor geen ruimte is, wordt ingekort, of geweigerd met vermelding van de naam.

**Aan- en uitloop.** Het doorsteken gebeurt in het afval. Een aanloop of uitloop waarvoor naast het stuk geen ruimte is, wordt ingekort, en bij een krap gat vindt het doorsteken in het midden plaats.

**Aanzetten.** Geef de gegevens voor de snede op voor het materiaal en de plaatdikte volgens het recept van de spuitmond. De standaardaanzet en de standaardtijd voor doorsteken zijn alleen een veilig beginpunt.

**Veelvoorkomende weigeringen:** "waterjet profile: no contour to cut" (waterstraalprofiel: geen contour om te snijden); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (waterstraalprofiel: de onderkant van de plaat ligt boven de bovenkant); "the kerf width must be a positive number (it is ...)" (de snijvoegbreedte moet een positief getal zijn); "the cut feed must be a positive number (it is ...)" (de aanzet voor de snede moet een positief getal zijn).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
