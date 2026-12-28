> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Een STEP van een werkstukhouder of machine-bankschroef van een leverancier gebruiken

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Leveranciers van opspanplaten, grondplaten en modulaire bankschroeven publiceren STEP-modellen van hun hardware. Deze pagina toont hoe u er één in CamCraft brengt als werkstukhouder, het naar de juiste oriëntatie draait, het op de machine plaatst en het in de bibliotheek van werkstukhouders opslaat. De labels hieronder zijn de labels die de app toont.

## 1. Open het model: eenheden en schaal

1. Kies **File > Model** (Ctrl+O) en selecteer het bestand `.step` (of `.stp`).
2. Een STEP-bestand dat inches aangeeft, wordt in inches gelezen en in millimeter getoond. Controleer één bekende maat aan de hand van de tekening van de leverancier (bijvoorbeeld de totale lengte van een dikke plaat). Als die 25.4 keer afwijkt, is de eenheid van het bestand niet wat de tekening zegt; vraag de leverancier om een metrisch of gecorrigeerd model voordat u verdergaat.
3. De pagina **Post** van de opspanning heeft een keuze **Program units**, **Millimeters** of **Inches**. Die wijzigt hoe getallen worden getoond en ingevoerd, en de eenheid van het geposte programma. Het model zelf wordt altijd in millimeter opgeslagen.
4. Een STEP-samenstelling die een stuk via de instanties ervan verplaatst, draait of herhaalt, wordt geweigerd, en het bericht noemt de body. CamCraft past de plaatsingen van de samenstelling nog niet toe (#6707). Vóór #6707 kwam zo'n stuk op de verkeerde plaats binnen, of slechts één kopie. Vraag de leverancier om het model als één stuk, of exporteer het uit een CAD-toepassing als één stuk zonder de structuur van de samenstelling.

## 2. Oriënteer het zodat het op de opspantafel ligt

Het model moet met het montagevlak omlaag op de opspantafel liggen.

1. Selecteer het geïmporteerde model in de browserboom om de pagina **Model** ervan te openen. De knoppen **Turn X+ / X- / Y+ / Y- / Z+ / Z-** draaien het model een kwartslag om de wereldassen en worden meteen toegepast.
2. Typ voor elke andere hoek **Tilt about X (roll)**, **Tilt about Y (pitch)** en **Turn about Z (yaw)** in graden (en **X**, **Y**, **Z** om het te verplaatsen) en druk daarna op **Apply**. Elke wijziging is één stap voor ongedaan maken. (De besturingselementen voor draaien en **Align WCS (3-2-1)** op **Setup > Origin** verplaatsen het werkcoördinatenstelsel van de opspanning, niet het model. Gebruik ze niet om een werkstukhouder rechtop te zetten.)
3. Bekijk het model van boven voordat u verdergaat: het stuk hoort te staan zoals het op de machine komt te zitten.

## 3. Markeer het als een werkstukhouder

1. Open in de browserboom het menu van het model en kies **Use as fixture** (als werkstukhouder gebruiken) (of **Stop using as fixture** om het ongedaan te maken).
2. Een werkstukhouder wordt gecontroleerd op botsingen met de gereedschapsbanen. Het wordt niet verspaand: CamCraft weigert een bewerking waarvan de bron een werkstukhouder is.
3. Om een werkstukhouder rechtstreeks uit een bestand toe te voegen, open het knooppunt **Fixtures** van de opspanning en kies **Import fixture…**.

## 4. Plaats het op de machine

1. Open **Setup > Setups**, zoek de werkstukhouder in de sectie **Fixtures** en kies **Locate part…** op de rij ervan.
2. Kies één tot drie aansluitingen: een vlak of hoekpunt van het stuk, daarna het vlak of hoekpunt van de werkstukhouder waarop het ligt. Typische aansluitingen zijn een bodem, een vaste bek en een aanslag (drie punten, 3-2-1).
3. Stel zo nodig een verschuiving in millimeter of een draaiing in graden in, en kies daarna **Apply locate**. CamCraft weigert een plaatsing die het stuk binnen de werkstukhouder brengt en zegt waarom.
4. Dezelfde plaatsing kan worden gestart vanaf de rij **Locate in fixture** (lokaliseren in de werkstukhouder) van het stuk op de modelpagina.

## 5. Sla het op in de bibliotheek en hergebruik het

1. Kies op het knooppunt **Fixtures** van de opspanning **Save fixture to library…** (werkstukhouder in de bibliotheek opslaan). CamCraft vraagt voordat het een item met dezelfde naam vervangt.
2. In een andere opspanning of een ander document opent u het knooppunt **Fixtures** en kiest u **Insert from library…**, en daarna het item.

## 6. Beperkingen die u moet kennen

- **Vaste bekopening.** Een model van een machine-bankschroef van een leverancier heeft één bekopening. Modelleer het op de opening die u gaat gebruiken, of gebruik de ingebouwde parametrische machine-bankschroeven (geleverd in PR #802, #788).
- **Gatraster van de opspanplaat.** Ingebouwde opspanplaten plaatsen werkstukhouders in één stap op een raster van gaten (geleverd in PR #823, #819). Gebruik **Locate part…** om een werkstukhouder te plaatsen die niet op een raster van een opspanplaat ligt.
- **Controleer de veiligheidsafstanden.** Het model is slechts zo nauwkeurig als het bestand van de leverancier. Controleer de veiligheidsafstand aan de echte hardware vóór een eerste gang.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
