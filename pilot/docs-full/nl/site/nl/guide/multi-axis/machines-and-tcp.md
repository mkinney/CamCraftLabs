+++
title = "Machines, kinematica en TCP"
description = "Machines van het type tafel-tafel, kop-kop en met hellingkop, welke limieten per as gelden en wat elke postprocessor doet met bewegingen met helling."
weight = 1
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## Wat een machinebestand aan CamCraft doorgeeft

De boom `parts` van het machinebestand vermeldt elke as in de volgorde waarin die beweegt. Een roterend onderdeel heeft een richting `axis` (de lijn waar het om draait), een `travel` in graden en de onderdelen eronder. Daaruit volgen drie dingen:

- **Geeft de machine het gereedschap een helling?** CamCraft beantwoordt dit geometrisch. Een machine kan een helling maken als een rotatieas een richting opgeeft die niet de Z-kolom is. Een C-tafel (as langs Z) geeft niets een helling. Een rotatieas zonder opgegeven richting telt als een as die niets een helling geeft: een mogelijkheid moet worden opgegeven en wordt nooit aangenomen.
- **Draait de rotatieas het werkstuk of het gereedschap?** Een rotatieas met de kop eronder in de boom draait het gereedschap; een rotatieas zonder kop eronder draait het werkstuk. De [controle van de zwaai van de indextafel](@/guide/multi-axis/checks.md) geldt alleen voor rotatieassen die het werkstuk draaien.
- **Welke limieten gelden?** De slag van elke rotatieas wordt per beweging beoordeeld, en de lineaire assen worden beoordeeld aan de hand van hun eigen slag.

## Machines met tafel, kop en hellingkop

- **Tafel-tafel of alleen tafel (een tapdraaitafel of een tafel voor de 4e as).** De draaitafel draait het werkstuk. De meegeleverde `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` en `haas-vf2-hrt210.mch` hebben elk één A-tafel om X. De voorbeeld-tapdraaitafel `ac-trunnion-mach4.mch` heeft A om X met daarop een C-draaischijf; de getallen ervan zijn verzonnen. Het stuk zit op de draaitafel, dus de nulpuntverschuiving moet op de hartlijn van de draaitafel liggen (zie [Geïndexeerd werk](@/guide/multi-axis/indexed.md)).
- **Kop-kop of hellingkop.** De rotatieassen dragen de spil, dus het stuk blijft stilstaan. `tilthead.mch` is zo'n machine: A om X, dan B om Y, dan de kop, elk begrensd tot -120..120 graden.
- **Frees-draaimachine (aangedreven gereedschap).** `millturn.mch` heeft een C-as om Z. Dat is een rotatieas van de spil voor werk met aangedreven gereedschap en roterend werk, geen helling.

Waarom dit van belang is:

- **Bereik.** De machinecontrole beoordeelt de berekende hoeken van de rotatieassen aan de hand van hun slag en de lineaire bewegingen aan de hand van hun slag.
- **Welke limieten gelden.** Een machine waarvan de enige rotatieas om X draait, wordt via de gereedschapsas beoordeeld: een opgegeven stand zoals A0 B180 wordt gelezen als de A180 ervan. Voor een ondersteunde keten van A om X en B om Y lost CamCraft de scharnierhoeken op in de volgorde die het machinebestand vermeldt. De postprocessor, de controle van de slag en het afspelen gebruiken diezelfde oplossing.
- **Singulariteiten en wisselingen van tak.** De ondersteunde A/B-solver behoudt de vorige scharnierstand en weigert een snijbeweging die een omslag naar een andere tak vereist. Dit is geen model van de dynamica van de rotatieassen van elke besturing. Test het programma in de simulatie van de besturing en controleer de werkelijke limieten van de machine.

## TCP, RTCP en geen TCP

TCP (ook RTCP of TCPM genoemd) is de modus van de besturing waarin het geprogrammeerde punt de punt van het gereedschap is, en de besturing de lineaire assen verplaatst om die punt op de baan te houden terwijl de rotatieassen draaien. Zonder TCP moet het programma de compenserende lineaire bewegingen bevatten. `tormach.cps` en `haas.cps` berekenen die voor een A-tafel om X. `mach4.cps` ondersteunt geïndexeerd werk op een AC-tapdraaitafel; simultane beweging van de rotatieassen wordt geweigerd.

De postprocessor leest `machine.rtcp` uit het machinebestand (waar wanneer een rotatieas een richting buiten Z opgeeft) en doet het volgende:

| Post | Bewegingen met helling |
|---|---|
| `fanuc.cps` | Als `machine.rtcp` waar is, activeert `G43.4 H<tool>` eenmaal per gereedschap en schrijft de woorden voor de rotatieassen modaal. Weigert (getelde waarschuwing, post geblokkeerd) een helling op een machine zonder rotatieas voor helling, een letter waarvoor de machine geen rotatieas opgeeft, een helling binnen een groep met een vaste cyclus en een enkele rotatieas die langs -X is opgegeven. |
| `doosan-dnm.cps` | Dezelfde werkwijze met `G43.4` wanneer `machine.rtcp` waar is. Wanneer dit onwaar is, gebruikt een werkwijze zonder TCP alleen een A-tafel als indextafel: hiervoor zijn door de machine of de opties van de postprocessor opgegeven codes nodig voor het klemmen en losmaken van de draaitafel, en B- of C-woorden worden geweigerd. |
| `tormach.cps` | Geen TCP. Een tafel om X wordt tussen bewerkingen geïndexeerd; een A die binnen een bewerking draait, wordt in `G93` geschreven met de X Y Z-bewegingen die de postprocessor berekent. Zie [Geïndexeerd werk](@/guide/multi-axis/indexed.md) en [Continu 4-assig](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Geen TCP. Een A-tafel om X wordt tussen bewerkingen geïndexeerd; een A die binnen een bewerking draait, wordt in `G93` geschreven met de X Y Z-bewegingen die de postprocessor berekent; elke andere helling wordt geweigerd. Zie [Geïndexeerd werk](@/guide/multi-axis/indexed.md) en [Continu 4-assig](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Geen TCP. Gebruikt een AC-tapdraaitafel van het type tafel-tafel met gemeten draaipuntgegevens als indextafel. Weigert simultane beweging van de draaitafels. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Weigeren elke beweging met helling: deze postprocessors hebben geen RTCP-uitvoer. |
| `carvera.cps` | Weigert elke beweging met helling: de postprocessor is 3-assig. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprocessors voor draaibanken; `fanuc-lathe.cps` verwerkt secties die de C-as met aangedreven gereedschap gebruiken en weigert A/B-woorden. |

Een geweigerde helling is een getelde waarschuwing die de post blokkeert, zodat ze niet ongemerkt in een bestand terecht kan komen.

### Wanneer uw besturing geen TCP heeft

Gebruik een postprocessor die de werkelijke configuratie van de machine ondersteunt. Zonder TCP ondersteunen `tormach.cps` en `haas.cps` continu werk met A om X, terwijl `mach4.cps` alleen geïndexeerd AC-werk ondersteunt. Breid die modi niet uit naar een andere opstelling van rotatieassen.

Bij de werkwijze zonder TCP van `doosan-dnm.cps` wordt de eerste positionering van de indextafel expliciet uitgevoerd, ook wanneer die A0 is, ook na een gereedschapswissel. De postprocessor heeft opgegeven codes nodig voor het klemmen en losmaken van de draaitafel. Controleer de vereisten van de gekozen postprocessor voordat u de uitvoer ervan gebruikt.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
