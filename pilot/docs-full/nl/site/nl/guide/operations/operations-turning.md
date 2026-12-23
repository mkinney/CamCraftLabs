+++
title = "Bewerkingen voor draaien"
description = "Eén paragraaf per soort draaien: waarvoor die dient, de belangrijkste instellingen en standaardwaarden, het gereedschap dat ervoor nodig is en de weigeringen die u het waarschijnlijkst tegenkomt."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is het naslagwerk voor de soorten in de groep **Turning** van het lint [bewerkingen](@/guide/operations/_index.md): Vlakdraaien, Profiel grove verwerking, Profiel eindbewerking, Groef grove verwerking, Groef eindbewerking, Afsteken, Draadsnijden, Afschuining, Kegel, Multi-Pass, Vorm en Boring. Het lint toont ze bij een document voor een draaibank of mill-turn (aangedreven gereedschap). Zie die pagina voor de tabbladen zelf; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

> **Twee betekenissen van "mill-turn".**
>
> - **Mill-turn (aangedreven gereedschap)**: een draaibank, of een multitasking-draaicentrum, dat ook freest met aangedreven gereedschap in de revolverkop, meestal met een C-as en soms een Y-as. Dit is het machinetype dat CamCraft **Mill-turn** noemt: de ingebouwde `millturn.mch` (Multitasking 5-assig) en het tabblad **Mill-turning** op het lint.
> - **Draaien op een freesmachine**: een freesmachine die als draaibank wordt gebruikt. Het werkstuk draait in de spil van de freesmachine, de draaigereedschappen staan op de tafel en elk gereedschap heeft zijn eigen nulpuntverschuiving. De opspanningsmodus is beschikbaar via MCP, na het onderzoek in #2580. Deze staat draaien en een Boor op het hart toe, maar weigert frezen en dwarsboren. De volledige workflow voor de gebruikersinterface en het posten is nog niet beschikbaar.
>
> In deze handleiding betekent "mill-turn" altijd het type met aangedreven gereedschap.

Lengtes zijn in mm (inches in een inchdocument), voedingen in mm/min (in/min). De onderstaande standaardwaarden zijn die waarmee een nieuw aangemaakte bewerking begint: voeding 1200, insteekvoeding 300, veiligheidsafstand 25 boven de bovenkant van het materiaal, Bovenkant werkstuk Z op de bovenkant van het model, de onderste hoogte (Onderkant werkstuk Z of Afsteekvlak Z) op de onderkant van het model, en tolerantie 0.05. Vlakdraaien is de uitzondering: het begint aan de bovenkant van het materiaal en draait vlak tot op de bovenkant van het model. Een bewerking waarvan het type is gewijzigd, behoudt de getallen die ze al had.

Blauw toont de verplaatsing van de bewerking; gestreept oranje toont het aanlopen en terugtrekken; grijs toont het werkstuk. Deze schema's zijn geen gegenereerde NC-banen en hebben geen schaal.

## Wat elke soort draaien gemeen heeft

**Start- en uitgangspunten.** Een soort draaien werkt vanaf het model dat om zijn as is gedraaid: de grens ervan is het eigen silhouet van het gedraaide profiel, gelezen tussen de twee hoogtes, en de instellingen voor de begrenzing zijn niet van toepassing. Elke soort behalve Draadsnijden heeft een **Start point** en een **Exit point** op het tabblad Geometry, elk een punt in het (Z, X)-vlak van de draaibank (MCP: `picks`, waarbij elke pick zijn `z` opgeeft, en de radius om de draaias wordt gelezen). De eerste gang begint in het startpunt en de laatste gang vertrekt in het uitgangspunt. Zonder opgegeven punt is de baan dezelfde als voorheen. Draadsnijden houdt zijn eigen startregel. Een punt dat niet kan worden gebruikt, wordt geweigerd met een melding die de bewerking en het punt bij naam noemt:

- Vlakdraaien, Profiel grove verwerking, Profiel eindbewerking, Afschuining, Kegel en Multi-Pass (de soorten met een neussnijplaatje): het punt moet in de lucht liggen, buiten het materiaal, de ijlgang ernaartoe en ervandaan mag de staaf niet kruisen, en de voeding tussen het punt en de snede moet de neus van het werkstuk weghouden. Een onmogelijk punt wordt geweigerd met een melding die het bij naam noemt.
- Groef grove verwerking en Groef eindbewerking: de regel voor het blad toetst de breedte van het blad, niet één cirkel. Een punt binnen de radius van de staaf of de halve bladbreedte vóór het vrije uiteinde van de staaf, een ijlgang die de staaf kruist, een voeding waarvan de strook het werkstuk plus het te laten staan materiaal raakt (zodat een zijkant van het blad door een groefwand zou gaan), een voeding die niet in de lengterichting van het blad aankomt, en een punt op een baan van het blad die een boog bevat, worden allemaal geweigerd.
- Afsteken behoudt het midden van de snijvoeg, beide zijkanten van het blad en het geselecteerde stuk; de laatste controle van de snijvoeg loopt over de hele baan. Vormdraaien behoudt het kroonprofiel en de radiale snede bij elk dal, en een verandering in Z verloopt door de lucht, buiten het materiaal, op de geselecteerde radius. Uitdraaien neemt een radius op de radiale aanloop of terugtrekking tussen de gecentreerde neus en de wand, en, op de radius van de gecentreerde neus, een Z langs de axiale route. Uitdraaien controleert de neus, de kop en de schacht tegen het werkstuk, het ruwe materiaal en de voltooide sneden, en weigert een diagonale route die het niet kan bewijzen. De controle van het volledige snijplaatje omvat vaste werkstukhouders en draaiende klauwen, en bij het posten wordt ze herhaald tegen de huidige plaatsing van de werkstukhouder. Een pick kan naast een plaatselijke trap worden geweigerd, omdat de omhullende van de veiligheidsafstand van de uitwendige soorten conservatief is.

**Het gereedschap.** Elke soort controleert zijn gereedschapstype: Vlakdraaien, Profiel grove verwerking, Profiel eindbewerking, Afschuining, Kegel en Multi-Pass gebruiken een snijplaatje voor draaien; Groef grove verwerking, Groef eindbewerking en Afsteken een blad voor het insteken; Draadsnijden een snijplaatje voor draadsnijden; Vorm een vormkaliber; Boring een boorstang. Een verkeerd gereedschap wordt geweigerd met een melding die het bij naam noemt ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). De neusradius van het snijplaatje, de breedte van het blad, de breedte en de profielhoek van het snijplaatje voor schroefdraad, en de bandbreedte en kroonradius van het vormkaliber worden op het gereedschap ingesteld, niet op de bewerking.

**De spilas.** De draaibank programmeert elke diameter rond de wereld-Z via de nulpuntverschuiving. Een werkstuk waarvan de as schuin staat ten opzichte van de wereld-Z, of van de oorsprong af ligt, met meer dan de postprocessor kan schrijven, wordt geweigerd, vóór het genereren en opnieuw bij de postprocessor: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (de omwentelingsas van het werkstuk is niet de spil van de draaibank: ze staat scheef ten opzichte van de wereld-Z; lijn de as van het werkstuk uit met de wereld-Z en verplaats de nulpuntverschuiving ernaartoe).

**Snijsnelheid en voeding per omwenteling.** Een snijplaatje voor draaien, een blad voor het insteken, een vormkaliber of een boorstang kan op de gereedschapspagina gegevens voor het draaien opgeven: **Surface speed** (m/min, ft/min in een inchdocument), **Feed per rev** (mm/rev) en een eigen **Max rpm**. Als dit is opgegeven, post elke soort draaien behalve Draadsnijden een constante snijsnelheid (G96); zonder dit wordt het toerental van het gereedschap gepost (G97). Draadsnijden loopt altijd met een constant toerental: een gesynchroniseerde gang heeft dat nodig. De suggestie van het tabblad Feeds leest de draaidiameter van het materiaal; als u ze toepast, stelt ze de voedingen in mm/min in die worden gepost als de voeding per omwenteling uit de tabel.

**Het maximale toerental.** Een opspanning kan het toegestane maximale toerental van haar klauwplaat of spantang opgeven (de rij voor de werkstukopspanning op de pagina Setups). De constante snijsnelheid wordt begrensd tot de laagste van de grens van de machine, die van het gereedschap en die grens. Een gedeelte met constant toerental dat daarboven ligt, wordt bij de postprocessor geweigerd en nooit stilzwijgend afgetopt: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (het werkstuk draait sneller dan het maximum van de werkstukopspanning van de opspanning; verlaag het toerental van het gereedschap of geef de werkelijke toegestane waarde van de klauwplaat op).

**De beitelhouder.** Het lichaam van een gereedschap dat op de draaibank is vastgezet, wordt bij elke beweging gecontroleerd tegen het ruwe materiaal zoals dat er op dat moment bij staat; alleen het snijdende oppervlak mag het materiaal raken.

**Niet op de werkstukspil.** Een postprocessor voor een draaibank laat het werkstuk draaien voor de soorten draaien en voor een Boor op de spilas. Een soort frezen die naar een postprocessor voor een draaibank wordt gestuurd, wordt geweigerd ("a <kind> operation would be posted on the work spindle
- ..."), tenzij de baan ervan een C-hoek opgeeft: dat is werk met aangedreven gereedschap, waarbij het gereedschap draait en het werkstuk op C wordt vastgehouden.

## Vlakdraaien

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Zijaanzicht van radiale gangen die het uiteinde van een draaiende staaf vlakdraaien.](../../../operation-paths.svg#Facing)

**Voor:** het uiteinde van de staaf haaks op de as vlakdraaien, met stappen vanaf de bovenkant van het werkstuk naar het vlakdraaivlak. Kies dit om het uiteinde schoon te maken vóór het profileren; een soort voor het profiel draait langs de staaf, niet over het uiteinde ervan.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant werkstuk Z / Vlakdraaivlak Z | 25 boven de bovenkant van het materiaal / bovenkant van het materiaal / bovenkant van het model |
| Hoogtes | Snijdiepte (axiale aanzet per trede) | 0.5 |
| Gangen | Tolerantie | 0.05 |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

De snijdiepte moet kleiner blijven dan tweemaal de neusradius van het snijplaatje, anders zou de richel tussen de treden blijven staan.

**Veelvoorkomende weigeringen:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (de snijdiepte gaat verder dan het bereik van de neus; verklein de snijdiepte); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (vlakdraaien is een boog, geen lijn; deze neusradius is een wiskundig punt, en een punt kan niet vlakdraaien); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (niets om vlak te draaien: het vlakdraaivlak ligt op of boven de bovenkant van zowel het werkstuk als het ruwe materiaal ervan); "the facing ladder would run ... stations - the stepdown is far too fine ..." (de trapsgewijze reeks voor het vlakdraaien zou te veel posities tellen: de snijdiepte is veel te klein).

## Profiel grove verwerking

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Zijaanzicht van opeenvolgende gangen voor grove verwerking buiten een gedraaid profiel.](../../../operation-paths.svg#ProfileRough)

**Voor:** de grove verwerking van het buitenprofiel via een reeks radiale treden omlaag, waarbij een dunne laag overblijft voor een gang voor de eindbewerking. Kies dit vóór Profiel eindbewerking; kies Multi-Pass voor grove verwerking en eindbewerking in één bewerking.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Hoogtes | Snijdiepte (radiale laag per trede) | 0.5 |
| Hoogtes | Overmaat | 0.25 |
| Gangen | Tolerantie | 0.05 |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

Het gereedschap gaat aan het ene uiteinde van het venster insteken en schuift er aan het andere uit.

Profiel grove verwerking accepteert een omwentelingsstuk met een kegel en haakse schouders. Een generatie die zo'n model weigerde omdat de normalen geen rotatie-as deelden, past nu opnieuw het gemeenschappelijke punt van de facetnormalen in binnen de gebruikelijke afstandstolerantie, en gebruikt die nieuwe inpassing alleen als elk oorspronkelijk contact binnen die tolerantie blijft. De aanlig- en weigeringscontroles behouden hun limieten, en een stuk met een grote verdikking buiten de as wordt nog steeds geweigerd, met een melding die het bij naam noemt.

**Veelvoorkomende weigeringen:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (de snijdiepte gaat voorbij het bereik van de neus: een kogel met die radius ruimt maar een laag van een bepaalde dikte; verklein de snijdiepte); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (deze waarde voor het over te laten materiaal betekent materiaal wegnemen; het profiel zelf is voor de gang van de eindbewerking); "nothing to turn - the height window holds no length of the bar" (niets te draaien: het hoogtevenster bevat geen lengte van de staaf); "the roughing ladder holds no rung" (de ladder voor de grove verwerking bevat geen trede); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (de ladder voor de grove verwerking zou te veel radiale treden krijgen: de snijdiepte is veel te ...).

## Profiel eindbewerking

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Zijaanzicht van één gang voor de eindbewerking langs een gedraaid profiel.](../../../operation-paths.svg#ProfileFinish)

**Voor:** één keer de neus van het snijplaatje langs het afgewerkte profiel laten lopen. Kies deze bewerking na Profiel grove verwerking (of na ruw materiaal dat al dicht bij de maat is).

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Gangen | Tolerantie | 0.05 |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

Er is geen snijdiepte: het patroon is één enkele doorgang.

**Veelvoorkomende weigeringen:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (profileren gebeurt met een boog, niet met een lijn: zo'n neusradius is een wiskundig punt, en een punt kan geen profiel volgen); "nothing to turn - the height window holds no length of the bar" (niets te draaien: het hoogtevenster bevat geen lengte van de staaf); "the turned profile has nothing to ride" (het gedraaide profiel heeft niets om te volgen).

## Groef grove verwerking

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Zijaanzicht van opeenvolgende keren insteken met een mes over een groef.](../../../operation-paths.svg#GrooveRough)

**Voor:** een groef uitsteken met een mes voor insteken, steek na steek insteken, waarbij een laagje op de wanden en de bodem achterblijft. Kies deze bewerking in plaats van Profiel grove verwerking waar het profiel een achtersnijding heeft (een groef die een snijplaatje met neusradius niet kan bereiken); doe de eindbewerking met Groef eindbewerking.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Hoogtes | Snijdiepte | 0.5 |
| Hoogtes | Overmaat | 0.25 |
| Gangen | Tolerantie | 0.05 |
| Voedingen | Voeding bij insteken | 300 |

De breedte van het mes is de snijvoeg: de groef wordt over het venster gesneden op opeenvolgende posities van het hart van het mes.

**Veelvoorkomende weigeringen:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (het venster is smaller dan het mes: een groef past niet op de gevraagde plaats); "a blade of width ... cuts no band ..." (een mes met die breedte snijdt geen strook); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (deze waarde voor het over te laten materiaal betekent materiaal wegnemen; de bodem is de bodem, een negatieve overmaat bestaat niet); "grooving needs a positive stepdown" (insteken vereist een positieve snijdiepte); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (het doorlopen van de hartposities zou te veel gangen vergen: het mes is veel te smal voor het venster).

## Groef eindbewerking

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Zijaanzicht van het insteken met een mes tot op de afgewerkte bodem van de groef.](../../../operation-paths.svg#GrooveFinish)

**Voor:** één keer insteken per hartpositie tot op de bodem van de groef, zonder overmaat. Kies deze bewerking na Groef grove verwerking.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Gangen | Tolerantie | 0.05 |
| Voedingen | Voeding bij insteken | 300 |

**Veelvoorkomende weigeringen:** de weigeringen van Groef grove verwerking voor het venster en het mes, en "nothing to groove - the height window holds no length of the bar" (geen groef te maken: het hoogtevenster bevat geen lengte van de staaf).

## Afsteken

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Zijaanzicht van één radiale baan voor het afsteken in de richting van de spilas.](../../../operation-paths.svg#Part)

**Voor:** het afgewerkte stuk van de staaf afsteken met een mes voor insteken, op het afsteekvlak. De ladder loopt omlaag door de volledige hoogte van de staaf en de laatste trede brengt de punt op de as. Kies deze bewerking als laatste.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Afsteekvlak Z | 25 boven bovenkant materiaal / onderkant model |
| Hoogtes | Snijdiepte (radiale dwarsaanzet per trede) | 0.5 |
| Gangen | Tolerantie | 0.05 |
| Gangen | Het stuk is | Afgestoken stuk |
| Gangen | Materiaal achter | 0 |
| Voedingen | Voeding bij insteken | 300 |
| Staafaanvoer | Staaf laden vóór de snede / Staafdoorvoer | uit / Aanvoeraanslag |
| Staafaanvoer | Stuk uitnemen na de snede / Overnemen naar subspil | uit / uit |
| Staafaanvoer | Sondebudget | Uit |

**The part is** bepaalt welk deel het afgewerkte stuk is. **Cut-off piece** behoudt het stuk dat van het vrije uiteinde wordt afgestoken. **Chuck piece** behoudt het stuk in de klauwplaat en snijdt een reststuk van het vrije uiteinde af. De volledige snijvoeg blijft aan de afvalzijde van het afsteekvlak.

**Back stock** verschuift de volledige snijvoeg weg van het afsteekvlak. Het stuk houdt zoveel materiaal op het kopvlak over voor een latere gang voor het vlakdraaien. Nul plaatst de zijkant van het mes op het afsteekvlak.

Het tabblad Staafaanvoer vormt geen gereedschapsbaan: het bepaalt wat het geposte programma rond de snede signaleert. **Transfer to sub-spindle** wordt bij de programmacontrole geweigerd op een machine die geen tweede spil opgeeft. Een **Probe budget** post een meting van het afgewerkte stuk, en houdt het posten tegen wanneer er meer materiaal dan dat boven het model uitsteekt.

**Veelvoorkomende weigeringen:** "nothing to part - the parting plane stands off the end of the bar" (niets af te steken: het afsteekvlak ligt voorbij het uiteinde van de staaf); "nothing to part - the parting plane stands in the air past the bar's top" (niets af te steken: het afsteekvlak ligt in de lucht voorbij de bovenkant van de staaf); "parting needs a positive stepdown" (afsteken vereist een positieve snijdiepte).

## Schroefdraadsnijden

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Aanzicht van gesynchroniseerde schroeflijnvormige gangen voor het schroefdraadsnijden op een roterende staaf.](../../../operation-paths.svg#Threading)

**Voor:** schroefdraadsnijden met één snijpunt van een gemodelleerde schroefdraad (een omwentelings-V-profiel) met een snijplaatje voor schroefdraad, in gangen met oplopende diepte. Elke gang loopt naar de klauwplaat toe.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Gangen | Tolerantie | 0.05 |
| Gangen | Spoed | 2 |
| Gangen | Diepte | 1.08 |
| Gangen | Dwarsaanzet | 0.4 |
| Gangen | Draadrichting | Rechtse draad |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

De hoek van de V komt van het gereedschap (de vormhoek ervan), niet van de bewerking. Rechtse draad wordt gepost met M03; linkse draad met M04, waarbij het snijplaatje voor omgekeerde draairichting is gemonteerd. Schroefdraadsnijden post een constant toerental (G97).

**Repeat each depth**, standaard uitgeschakeld bij Passes, herhaalt elke gang voor de grove verwerking met dezelfde diepte, tandflank en fase van de schroeflijn. De gangen voor de eindbewerking of de veergangen op de draadbodem worden niet herhaald. G32/G33-uitvoer bevat die herhaalde gangen; de G76-cycli van Fanuc en Tormach PathPilot weigeren deze optie omdat hun cycli elke diepte van de grove verwerking één keer snijden.

Met de postoptie **G76** voor Fanuc beschrijven de toegave voor de eindbewerking en het aantal veergangen de geverifieerde gangen. De standaard metrische schroefdraad schrijft nu `R0.4` in plaats van `R0`, om een extra gang op volle diepte te vermijden. G32 blijft de standaarduitvoer. G76 weigert een alternerende dwarsaanzet, een schroefdraad in één gang, of een verdubbelde tandflankhoek anders dan 0, 29, 30, 55, 60 of 80 graden. Het weigert ook een schema met afgeronde woorden dat niet kan overeenkomen met het geverifieerde aantal gangen. Dit zijn softwarecontroles; het gedrag van Fanuc G76 met aanzet langs de tandflank moet nog met een proefrun op een besturing worden getest. Lees het programma en controleer de cyclus van de besturing vóór het bewerken.

De schroefdraadkernel weigert een spoed, diepte of dwarsaanzet die niet eindig en positief is, en een voeding of voeding bij insteken die niet eindig is, en noemt de waarde in de melding bij naam. Er worden daarvoor geen bewegingen geschreven.

**Veelvoorkomende weigeringen:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (geen schroefdraad te snijden: in het venster ligt geen dal onder de oppervlakte van de staaf; schroefdraadsnijden snijdt een GEMODELLEERDE schroefdraad); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (het snijplaatje past niet bij de spoed: de V is breder dan de groef die moet worden gesneden); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (een schroefdraad van die diepte op een staaf met die kopradius loopt voorbij de as); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (bij een schroefdraad waarvan de diepte binnen de eigen tolerantie valt, is het dal niet van de top te onderscheiden: maak de schroefdraad dieper of de tolerantie nauwer); "the bar's axis stands ... degrees off the spindle ..." (de as van de staaf wijkt een aantal graden af van de spil); "the thread would run more than ... turns ..." (de schroefdraad zou te veel omwentelingen krijgen); "threading needs a positive pitch" (schroefdraadsnijden vereist een positieve spoed) (of diepte, of dwarsaanzet).

## Afschuining

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Zijaanzicht van een gang bij het draaien over een gemodelleerde afschuining.](../../../operation-paths.svg#Chamfering)

**Voor:** een afschuining die het model al heeft, onder een opgegeven hoek volgen met een snijplaatje voor draaien. Kies deze bewerking in plaats van Profiel eindbewerking om één gemodelleerde kegel afzonderlijk te snijden, binnen een smal venster.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Gangen | Tolerantie | 0.05 |
| Gangen | Hoek vanaf de cilinder | 45° |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

**Veelvoorkomende weigeringen:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (het model is in dit venster geen afschuining met die hoek: de buitenkant wijkt op een bepaalde positie af van de opgegeven kegel; modelleer het vlak of versmal het venster tot dat vlak); "a chamfer of ... degrees is a face - facing is its own kind" (een afschuining met die hoek is een kopvlak: vlakdraaien is een eigen bewerkingstype); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (een afschuining met die hoek is een cilinder: dit bewerkingstype kent alleen een kegel).

## Kegel

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Zijaanzicht van een gang bij het draaien langs een gemodelleerde kegel.](../../../operation-paths.svg#TaperTurning)

**Voor:** een gemodelleerde kegel tussen twee opgegeven diameters volgen met een snijplaatje voor draaien.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Gangen | Tolerantie | 0.05 |
| Gangen | Onderste diameter / Bovenste diameter | 20 / 16 |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

De diameters zijn een belofte waaraan het model binnen de tolerantie moet voldoen.

**Veelvoorkomende weigeringen:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (het model is niet de opgegeven kegel: de buitenkant wijkt op een bepaalde positie af van de kegellijn; voer bij de staaf in de buurt ervan een grove verwerking uit, of breng de kegel als profiel in het model aan); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (zo'n diameter is geen maat: de uiteinden van de kegel liggen op de as of ...); "a taper that stands on the axis at both ends is a line, not a part ..." (een kegel die aan beide uiteinden op de as ligt, is een lijn, geen stuk).

## Meerdere gangen

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Zijaanzicht van gangen voor de grove verwerking en de eindbewerking langs een gedraaid profiel.](../../../operation-paths.svg#MultiPassTurning)

**Voor:** de grove verwerking en de eindbewerking van het buitenprofiel in één bewerking: de ladder van Profiel grove verwerking, daarna gangen voor de eindbewerking die de overmaat onderling verdelen. Kies deze bewerking in plaats van het paar Profiel grove verwerking en Profiel eindbewerking wanneer één gereedschap beide doet.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Gangen | Tolerantie | 0.05 |
| Gangen | Snijdiepte | 0.5 |
| Gangen | Overmaat | 0.25 |
| Gangen | Gangen voor eindbewerking | 3 |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

**Veelvoorkomende weigeringen:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (draaien in meerdere gangen zonder gang voor de eindbewerking laat het materiaal staan: het profiel is voor de eindbewerking); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (zoveel gangen voor de eindbewerking is een polijstreeks, geen programma voor draaien: dit bewerkingstype begrenst de ladders); de weigeringen van Profiel grove verwerking voor de snijdiepte en het over te laten materiaal.

## Vorm

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Zijaanzicht van een vormgereedschap dat gaat insteken in een gebogen groef.](../../../operation-paths.svg#FormTurning)

**Voor:** het insteken van een gemodelleerde vorm (een omwentelingsgroef met een gebogen bodem) met een vormbeitel waarvan de geslepen bolling daarbij past. Kies dit in plaats van Groove Rough als de bodem een boog is die de vormbeitel zelf heeft.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Gangen | Tolerantie | 0.05 |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

Er is geen diepte in te stellen: het model legt die vast, en de bolling komt van het gereedschap.

**Veelvoorkomende weigeringen:** "nothing to form - no surface stands ... down from the bar in this window ..." (niets te vormen: in dit venster ligt geen oppervlakte ... onder de oppervlakte van de staaf); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (een bolling met deze radius is helemaal geen boog: een vlakke bodem is werk voor een breed mes); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (een band van deze breedte is verder geslepen dan het bereik van zijn eigen bolling: slijp smaller of maak de bolling vlakker); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (het venster bevat meer gevormde oppervlaktes dan deze kernel in één bewerking in een programma zet; splits het venster); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (de bolling die in het dal op dit station past, ligt op de as of loopt erdoorheen: dat is een gat, en gaten zijn werk voor uitdraaien).

## Boring

<!-- catalog:examples:start -->
**Voorbeelden**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Zijaanzicht van een boorstang die de wand van een bestaand gat volgt.](../../../operation-paths.svg#BoringTurning)

**Voor:** het draaien van de binnenwand van een gat dat het stuk al heeft, met een boorstang die op zijn neus langs de wand loopt. Kies dit voor een binnendiameter die het model heeft; waar het model op de as massief is, weigert de bewerking, omdat uitdraaien niet boort.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant stuk Z / Onderkant stuk Z | 25 boven bovenkant materiaal / bovenkant model / onderkant model |
| Gangen | Tolerantie | 0.05 |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

De maat die de boring aanhoudt, komt van de neusradius van de boorstang, die bij het gereedschap is ingesteld.

**Veelvoorkomende weigeringen:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (geen boring te draaien: in het venster ligt de holle ruimte van geen enkel gat open; op dit station is de as massief metaal, en boren is niet wat deze bewerking belooft); "the window's bottom stands within the nose's reach of the hole's floor ..." (de onderkant van het venster ligt binnen het bereik van de neus tot de bodem van het gat); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (de bovenkant van het venster ligt binnen het bereik van de neus tot een plafond, een vlak dat het gat aan de bovenkant afsluit; verlaag de bovenste Z tot ten hoogste de genoemde waarde); "nothing to bore - the window holds no wall off the axis" (geen boring te draaien: het venster bevat geen wand buiten de as).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
