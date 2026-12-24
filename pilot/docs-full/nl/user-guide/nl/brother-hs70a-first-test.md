> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# De Brother HS-70A-post testen

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

De post `brother-hs-wire.cps` ("Brother HS Wire EDM" (Brother HS-draadvonken)) en het machinebestand `brother-hs70a.mch` ("Brother HS-70A") zijn geschreven vanuit Brother-handleidingen, niet vanuit een werkende besturing (#7518). Niemand heeft de uitvoer ervan nog op een HS-70A gedraaid. Deze pagina vertelt de eerste tester hoe het programma veilig wordt gecontroleerd, stap voor stap, en wat er gemeld moet worden.

De bronnen en de pagina van elk feit staan in `docs/decisions/7518-brother-hs-wire-post.md`.

## Wat de post schrijft

Een vierkante pons van 20 x 20 mm, gepost met de standaardopties, is dit programma (het referentiebestand `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

De offset van 0.165 mm is de voorbeeldconditie (0.25 mm draad, 0.04 mm spleet).

- `G92 X Y` zegt "the wire stands on this point now" (de draad staat nu op dit punt). U plaatst de draad daar voor de start van de cyclus (joggen, kant zoeken of gat centreren, draad verticaal), zoals de bedieningshandleiding van de HS-70A beschrijft voor het bewerkingsstartpunt.
- Het programma stopt (`M00`) om u de draad te laten inrijgen en de conditie te laden, en nogmaals om u de draad te laten doorknippen en de prop te verwijderen.
- Geen `F`-woord: de conditie stelt de snijsnelheid in.
- Geen `G41` / `G42`: de draadoffset (straal van de draad plus vonkspleet) zit al in de baan. Zet de offset van de besturing op nul, of roep geen offsetregister aan.
- Bogen zijn `G2` / `G3` met `I J` gemeten vanaf de start van de boog.

## Vóór de eerste test

1. Open de machine-editor op "Brother HS-70A". Voer de slag in X, Y, U en V van uw machine in. De handleidingen geven ze niet, dus het bestand heeft er geen.
2. Vervang de voorbeeldcondities `1` en `2`: stel de diameter van de draad en de vonkspleet van de conditie die u op de besturing laadt in. De baanoffset is de helft van de diameter van de draad plus de spleet. Met de voorbeeldgetallen is de maat van het stuk fout.
3. Post een vierkante pons van 20 x 20 mm (Wire Contour, zijde Punch, startpunt 10 mm buiten het vierkant) op een vlakke schrootplaat, ongeveer 10 mm dik.

## Stap 1 - controleer het programma op het scherm van de besturing (geen beweging)

1. Laad het bestand in de besturing (zie de vragen hieronder voor de manier waarop). De gegevensbeschermingssleutel moet op OFF staan om een programma te laden of te bewerken.
2. Lees het programma op het scherm PROGRAM. Zoek naar alarmen wanneer de besturing het leest. Noteer het alarmnummer en de tekst van elk alarm.
3. Schakel de machinevergrendeling in ([M.LCK]) en draai het programma in de modus MEM. De assen bewegen niet. Controleer op het grafische scherm of het positiescherm dat:
   - de baan is een vierkant van 20 x 20, niet 20 x 20 µm en niet 1000 keer te groot (vraag over de decimaalpunt);
   - het startpunt is waar het commentaar van het programma zegt;
   - het programma stopt bij elke `M00`;
   - de uitvoering eindigt bij `M02` zonder alarm.
4. Schakel de machinevergrendeling uit.

## Stap 2 - droogloop met de draad niet ingeregen

1. Breng Z omhoog zodat de bovensproeier ruim vrij van de dikke plaat is.
2. Rijg de draad niet in. Houd het bewerkingsvermogen ([ELEC]) en het water uit.
3. Zet de draadgeleidingen op het startpunt.
4. Draai het programma in de modus MEM met een langzame voeding (droogloopmodus of de laagste snelheid van de tafel). Druk bij elke `M00` opnieuw op [START].
5. Let op dat de geleidingen het vierkant volgen. Stop met [HOLD] als een sproeier in de buurt van een klem komt.

## Stap 3 - het vierkant in schroot snijden

1. Gebruik een milde conditie uit uw eigen conditietabel (laag vermogen).
2. Rijg de draad in op het startpunt, draad verticaal.
3. Draai het programma. Laad bij de eerste `M00` de conditie en druk daarna op [START].
4. Na de snede, bij de tweede `M00`, knip de draad door en verwijder de prop.
5. Meet het vierkant. Meld de maat die u hebt gemeten en de draad, de spleet en de draadoffset die u hebt gebruikt.

## Postopties om te proberen als de besturing een woord weigert

| Optie | Standaard | Probeer dit wanneer |
|---|---|---|
| Getalformaat | Decimaalpunt (`X12.5`) | Het vierkant is 1000 keer te klein of de besturing weigert de punt: kies Integer um (`X12500`) |
| Startpunt | `G92 X Y` | De besturing weigert `G92`: kies nulpuntverschuiving, stel het nulpunt van het werk in op de besturing |
| Schrijf G21 / G20 | aan | De besturing weigert `G21` |
| Schrijf de O-regel | aan | De besturing weigert de `O`-regel in een bestand |
| Aanroep van de conditie | `M00`-stop en een notitie | U bevestigt dat `G210 U<n>` een opgeslagen conditie aanroept |
| Regeleinde | LF | De overdracht heeft CR LF nodig |

## Open vragen

Beantwoord alstublieft elk ervan in de issue of de PR, met de alarmtekst als er een is.

1. Leest de HS-70A een decimaalpunt (`X12.5`), of gehele µm (`X12500`)?
2. Accepteert hij `G21` en `G20`?
3. Accepteert hij `G92 X Y`? Zo niet, welke code stelt het startpunt in?
4. Accepteert hij `%` en een `O`-regel in een bestand?
5. Welke code roept een opgeslagen conditie aan (`G210 U<n>`)? Of stelt u condities alleen in op het scherm?
6. Met AWT: welke M-code rijgt de draad in (M522?) en welke M-code knipt hem door?
7. Welke code zet de coniciteit aan, en welk woord geeft de hoek? (De post weigert coniciteit totdat dit bekend is.)
8. Gebruikt uw werkplaats `G41` / `G42 H<n>` (de draadoffset van de besturing)?
9. Accepteert de besturing `M01`? (De post schrijft `M00` bij elke stop.)
10. Hoe komen programma's op de besturing (Ethernet, RS-232C, floppy, USB)? Welk regeleinde, welke baudrate en welke pariteit?
11. Wat zijn de slagen van X, Y, U, V en Z, en de maximale hoek van de coniciteit?
12. Staat de functie voor afschuining/afronding van hoeken standaard aan?

Als de test klaar is, meld het met het issueformulier "Machine support report".

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
