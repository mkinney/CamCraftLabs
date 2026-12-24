+++
title = "Controles bij meerassig werk"
description = "Bereik en slag, de tolerantie voor helling, botsing van gereedschap en gereedschapshouder, de zwaai van de indextafel, en wat wordt geweigerd of alleen een waarschuwing geeft."
weight = 5
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Alles wat een controle als onveilig markeert, blokkeert de post. De onderstaande controles worden uitgevoerd voor meerassig werk. Bij elke controle staat wat ze dekt en wat niet.

## Machinecontrole: bereik en slag per as

Voordat een programma wordt gepost, beoordeelt de machinecontrole de gecachte bewegingen van elke bewerking aan de hand van het bestand van de gemonteerde machine, met één zin per probleem. Voor bewegingen onder helling en bewegingen van een rotatieas meldt ze:

- de beweging geeft het gereedschap een helling, maar de machine vermeldt geen rotatieas die een helling geeft;
- de beweging stuurt een letter van een rotatieas aan waarvoor de machine geen as vermeldt;
- de aangestuurde hoek ligt buiten de slag van die rotatieas (het bereik wordt afgedrukt);
- een enkele draaitafel om X kan de stand niet bereiken, beoordeeld via de gereedschapsas;
- een C-draai van de spil op een machine zonder C-as, of buiten de slag ervan.

Een machine die voor een as geen slag vermeldt, wordt daarop niet gecontroleerd ("the unstated-limit law", de wet van de niet-vermelde limiet). Controleer de getallen in uw machinebestand aan de hand van de handleiding van de machine. Als het aantal problemen de limiet van het rapport overschrijdt, wordt de rest geteld.

Een weigering vanwege de slag op een AC-machine noemt de oorspronkelijke beweging van het programma, zodat u die in de gereedschapsbaan kunt terugvinden.

## Tolerantie voor helling

De bereikregels beschouwen een gereedschap als rechtopstaand wanneer de helling ten opzichte van +Z binnen 1e-9 radialen ligt (`UPRIGHT_TILT_RAD`). Een beweging die alleen door floating-point-ruis helt (ongeveer 1e-10 graden, zoals een gedraaide opspanning kan opleveren), wordt dus als rechtopstaand beoordeeld en geeft geen valse botsing van de gereedschapshouder. Een werkelijke helling die groter is dan dat, wordt beoordeeld volgens de methode voor gereedschap onder helling.

## Botsing van schacht, gereedschapshouder en werkstukhouder

Langs bewegingen onder helling toetst de verificatie de schacht en de gereedschapshouder van het gereedschap aan het ongesneden materiaal en het stuk, en de banden van de werkstukhouder aan het gereedschap, in de stand van elke beweging. Een treffer wordt gemeld als een treffer van de schacht (eenmaal per beweging). Shank avoid bij de 5-assige bewerkingen verplaatst de stand binnen de kegel van Max tilt weg van zo'n treffer, voordat die wordt gemeld.

Een Rotary Flow op een draaiende A-as krijgt niet langer een valse weigering "spindle housing strikes a fixture" (spindelhuis raakt een werkstukhouder) wanneer de radiale stand de evenaar van de A-lijn kruist.

## Afspelen bij een draaitafel die het werk draait

Op een machine met een draaitafel die het werk draait (bijvoorbeeld een tafel A) tekent het afspelen van de simulatie de werkelijke kinematica. Het stuk, het materiaal en de werkstukopspanning draaien om de vermelde aslijn van de draaitafel. Het gereedschap blijft rechtop. Eerdere builds tekenden het gereedschap gezwenkt om de eigen punt. Dit is alleen een wijziging in de weergave: geen enkele controle leest dit. Het getraceerde materiaal dat bij het afspelen in plaats van het eenvoudige materiaalblok wordt getoond, draait ook met het werk mee. Zo staan het blok, het stuk en het getraceerde gesneden materiaal in één assenstelsel, in plaats van dat het materiaal blijft staan terwijl het stuk draait.

## Afspelen op een machine met een kop met helling

Op een machine met een kop met helling, waarbij de ene rotatieas de andere draagt, schrijft de post de scharnierhoeken die de hellingketen oplost, en beoordeelt de slagcontrole die hoeken. Het opnieuw afspelen van de simulatie leest dezelfde oplossing: de band van de rotatieas en de tijden per traject gebruiken de scharnierhoeken, en de uitlezing bij de afspeelbediening vermeldt die hoeken, niet de letters A en B van de stroom. Een machine zonder hellingketen is ongewijzigd. Dit is alleen een weergave en een tijdschatting; de geposte woorden veranderen niet.

<a id="index-swing"></a>

## Zwaai van de indextafel

Voordat een draaitafel die het werk draait (een tafel A of B) als indextafel verdraait, laat de post het gereedschap terugtrekken naar de veilige Z van de machine. De poortcontrole van de post controleert dan of de gereedschapspunt op die hoogte met een marge van 5 mm vrij blijft van de straal die het materiaal, de stukken en de werkstukopspanning die met de draaitafel meedraaien, rond de lijn van de draaitafel bestrijken. Bij een te kleine veiligheidsafstand wordt de post geweigerd, met vermelding hiervan bij naam.

- Hiervoor is de `nose_to_axis` van de draaitafel (de afstand van de spilneus tot de hartlijn bij de veilige Z) in het machinebestand nodig. Een niet-vermelde of ongeldige waarde leidt tot weigering, omdat de poortcontrole niet kan aantonen dat de draai vrij blijft.
- De zwaai wordt gemeten vanaf het draaipunt van de opspanning: een punt op de lijn van de draaitafel (bij twee draaitafels die het werk draaien: het punt waar hun lijnen elkaar snijden). Een opspanning vermeldt waar de oorsprong van het werkstukcoördinatenstelsel (WCS) ligt ten opzichte van dat draaipunt: de WCS-oorsprong min het draaipunt, in mm langs de assen van het document. `[0, 0, 0]` vermeldt dat de oorsprong op het draaipunt ligt.
  - **Op de opspanningspagina.** Klik op de rij **Machine** van de opspanning. Onder de rijen voor de hartlijn van de draaitafel toont **WCS origin from the rotary pivot** de tekst `not stated` totdat de opspanning de waarde vermeldt. Vink **This setup states its WCS origin from the rotary pivot** aan: de waarde begint op X 0, Y 0, Z 0 (de oorsprong op het draaipunt), en de pagina vermeldt dat. Typ een andere X, Y of Z in de velden, in de eenheid van het document. Elke wijziging is één stap voor ongedaan maken, en het vakje uitvinken wist de waarde. Een veld weigert tekst die geen eindig getal is, en een waarde boven 100000 mm, en zegt waarom; de waarde blijft zoals ze was.
  - **Via MCP.** `set_setup_wcs_from_pivot` neemt `[x, y, z]` aan, en `null` wist de waarde. Een coördinaat die niet eindig is of boven 100000 mm ligt, en een aanroep die niets wijzigt, worden geweigerd. `get_rotary_stack` leest de waarde terug als `stated_wcs_from_pivot`.

  De controle van het bestreken werk tegen het montagevlak en de vaste werkstukhouders (hieronder) gebruikt hetzelfde draaipunt. De post weigert een opspanning die niets vermeldt (`rotary pivot not stated`): een uitlezing rond de oorsprong van het werkstukcoördinatenstelsel (WCS) kan te hoog of te laag zijn wanneer het werkstuknulpunt op de bovenkant van het materiaal of op een plaat ligt.
- Een horizontale lijn van de draaitafel (A om X, B om Y) wordt beoordeeld. Een verticale (C) behoudt elke hoogte. Een schuine lijn leidt tot een weigering die dit bij naam noemt.
- Dit geldt niet voor een rotatieas die de kop draagt (een kop met helling).

De poortcontrole controleert het bestreken werk ook tegen het montagevlak van de draaitafel en de vaste werkstukhouders. De `axis_to_table` van de machine vermeldt de afstand van de hartlijn van de draaitafel tot het montagevlak ervan. Bij een botsing wordt de post geweigerd. Een niet-vermelde hoogte van het montagevlak, of vast staal dat de straalcontrole niet kan beoordelen, geeft een benoemd resultaat "not judged" (niet beoordeeld). Controleer die veiligheidsafstanden zelf; "not judged" is geen veiligheidsgoedkeuring.

## Geweigerd of alleen een waarschuwing

| Conditie | Resultaat |
|---|---|
| Helling op een machine zonder rotatieas die een helling geeft | Geweigerd door de machinecontrole en de post |
| Hoek van de rotatieas buiten de slag van de machine | Geweigerd |
| Helling buiten de geïndexeerde of simultane modi die de gekozen post ondersteunt | Geweigerd door de post; een getelde waarschuwing blokkeert de post |
| Te kleine veiligheidsafstand voor de zwaai van de indextafel, of `nose_to_axis` niet vermeld | Geweigerd, met vermelding bij naam |
| Schacht of gereedschapshouder in het stuk of het materiaal | Waarschuwing die de post blokkeert |
| Materiaalsimulatie van een programma met standen | "Not judged" (niet beoordeeld), met vermelding bij naam: de kolomengine kan een gereedschap onder helling niet beoordelen, dus er wordt geen goedkeuring geclaimd |
| Bestreken werk tegen een vermeld montagevlak of een vaste werkstukhouder die de poortcontrole kan beoordelen | Bij een botsing wordt de post geweigerd; onbekende geometrie geeft "not judged" |
| Vermeld spindellichaam tegen de geometrie van de werkstukhouder | Een gedetecteerde botsing blokkeert de post |
| Spil of volledig machinelichaam tegen het stuk en het materiaal | Niet gecontroleerd door de controle van spil tegen werkstukhouder |

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
