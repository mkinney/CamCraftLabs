+++
title = "Veelgebruikte werkwijzen"
description = "Stappenplannen per taak, van het vlakfrezen van een blok tot opnieuw posten voor een andere machine."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Korte stappenplannen, één per taak. Ze zijn geen naslagwerk: elk verwijst naar de pagina die het scherm uitvoerig uitlegt. Elk stappenplan eindigt op dezelfde manier: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** en daarna {{ <icon name="act-post" /> }} **Post**, dat weigert als iets onveilig is en dan in de melding noemt wat het is (zie [Een weigering lezen](@/guide/reference/refusals.md)). Een geslaagde post is geen garantie; lees het programma en laat het proefdraaien ([Posten](@/guide/check-and-post/posting.md)).

De stappenplannen gebruiken één voorbeeldstuk: `testdata/models/Milling-test.step` in de repository, een klein STEP-model. Elk eigen STEP-stuk werkt op dezelfde manier.

Alle stappenplannen beginnen op dezelfde manier: {{ <icon name="folder-open" /> }} **Model** om het stuk te importeren, {{ <icon name="tree-stock" /> }} **Stock** om het blok te beschrijven, {{ <icon name="tree-wcs" /> }} **Origin** om de nulpuntverschuiving te plaatsen, {{ <icon name="tools" /> }} **Tools** > **New tool…** om de frezen te maken ([Eerste gebruik](@/guide/getting-started/first-run.md)).

## De bovenkant van het ruwe materiaal vlakfrezen

1. Kies op de pagina **Stock** de optie Box en gebruik **Fit to Models**, zodat het blok het stuk bedekt. Fit to Models past eerst de as, vorm, plaats en draaiing van het ruwe materiaal toe die u op de pagina als concept hebt ingevoerd, dus u hoeft vooraf niet op Apply te klikken. Elk vlak van de box heeft zijn eigen toegave: geef de bovenkant het extra materiaal dat u wilt laten vlakfrezen.
2. Maak onder **Tools** > **New tool…** een vlakke frees of een frees om te vlakfrezen, groter dan de gewenste gangbreedte.
3. Voeg **Face** toe op het tabblad **2D**. De snede loopt van de bovenkant van het ruwe materiaal omlaag tot de bovenkant van het stuk, in stappen van 0.5 mm. Om dit te wijzigen gebruikt u **Cut Z** en, onder **Levels**, **Stepdown** op **Heights**. Stel op **Passes** de waarde **Stepover (Y spacing)** in.
4. Klik op **Generate** en daarna op **Simulate**: het gereedschap moet de hele bovenkant van het ruwe materiaal bewerken. **Deviate** toont eventueel achtergebleven materiaal.

Meer: [Bewerkingen](@/guide/operations/_index.md).

## Een blok haaks bewerken in twee opspanningen

1. Stel de eerste zijde in zoals hierboven: **Face** en daarna **Contour** rond de buitenkant, waarbij u het materiaal laat staan dat u voor de laatste gang wilt overhouden.
2. Setup > **Setups** > **New setup**, met **Carry stock and WCS over** aangevinkt. De nieuwe opspanning begint met een kopie van het ruwe materiaal en de nulpuntverschuiving van de eerste.
3. Plaats het ruwe materiaal en de nulpuntverschuiving opnieuw, zodat ze het omgedraaide blok beschrijven (de pagina Settings van de opspanning bevat de uitlijning, ook omdraaiingen zoals **Flip over X**).
4. Stel op de pagina Settings van de nieuwe opspanning als bron van het ruwe materiaal in wat de eerste opspanning achterlaat, zodat de verificatie het vlakgefreesde en geprofileerde blok ziet.
5. Voeg **Face** toe tot de einddikte. **Generate**, **Simulate**.
6. **Post** schrijft het programma voor elke opspanning. CamCraft weigert overgedragen ruw materiaal dat het niet kan verifiëren, bijvoorbeeld tussen opspanningen op verschillende machines.

Meer: [Opspanningen](@/guide/set-up/setups.md).

## Een pocket en een contour van een 2D-stuk bewerken

1. Importeer het STEP-model en stel het ruwe materiaal in zoals hierboven.
2. Voeg **Pocket** toe op het tabblad **2D**. Kies op **Geometry** in de viewport het bodemvlak van de pocket of de omtrek ervan (een klik kiest het hele vlak).
3. Stel op **Heights** de waarde **Bottom Z** in op de bodem van de pocket en stel **Stepdown** in onder **Levels**. Stel op **Passes** de waarden **Stepover** en **Stock to leave** zo in dat het afruwen materiaal laat staan voor een gang voor de eindbewerking.
4. Klik op **Generate**. Voeg voor de gang voor de eindbewerking een tweede **Pocket** of een **Contour** toe op dezelfde geometrie, met **Stock to leave** op nul, en op dezelfde manier **Contour** rond de buitenkant. Voor de eindbewerking van een wand met één gereedschap kunt u in **2D Contour** ook **Finish in this operation** inschakelen (**Passes** -> **Finish allowance**, **Finishing passes** en **Spring passes**) in plaats van een tweede bewerking toe te voegen; houd de grove verwerking en de eindbewerking in aparte bewerkingen wanneer u een ander gereedschap, een andere insteekstrategie of een aparte gang voor de eindbewerking met **Pocket** nodig hebt.
5. **Simulate** en **Deviate**; de knoppen **Frame gouge** en **Frame rest** brengen het beeld naar de slechtste plekken.

## Een gatenpatroon bewerken met boor en tap

1. Voeg **Drill** toe op het tabblad **Drill**. Klik op **Detect holes** om de gaten in het model te zoeken, of kies de gaten zelf: klik op **Pick holes** op het tabblad Geometry, klik daarna in de weergave op de wand of de ronde rand van een gat om het toe te voegen, en klik op een gat in de lijst om het te verwijderen. Elke keuze is één stap voor ongedaan maken. De klikken werken in de standaard selectiemodus Models, en de tweede klik van een dubbelklik verwijdert het gat niet weer. Klik op **Stop picking holes** wanneer u klaar bent. Bore (boring) en Thread (schroefdraad) hebben dezelfde knop; via MCP doen `add_picked_hole` en `remove_picked_hole` hetzelfde.
2. Kies de cyclus (**Cycle**): centreren, boren, universeel-diepboren, diepboren of tappen. Stel voor universeel-diepboren **Peck depth** in.
3. Voeg één bewerking per gereedschap toe: eerst een centreerboor, dan de boor, dan een tap (of een **Thread**-bewerking op het tabblad **2D** om de schroefdraad te frezen).
4. **Generate** voor elke bewerking, **Simulate** en **Post**. Voor star tappen is een machine nodig die aangeeft dit te ondersteunen; een machine zonder die ondersteuning wordt geweigerd, en de melding noemt de naam ervan.

## Randen afbramen en van een afschuining voorzien

1. Voeg **Chamfer** toe op het tabblad **2D** voor randen die u kiest, of **Deburr** op het tabblad **3D** om elke rand te breken.
2. Gebruik een gereedschap voor een afschuining of een kleine bolfrees; stel de maat ervan in onder **Tools**.
3. **Generate** en daarna **Deviate** om de gebroken rand met het model te vergelijken.

## 3D: grove verwerking en eindbewerking van een oppervlakte

1. Voeg **Adaptive** toe op het tabblad **2D** of een 3D-strategie voor het afruwen onder **3D Pocket**, met **Stock to leave** op **Passes** voor de eindbewerking.
2. Voeg **3D Finish** toe en kies een strategie (parallel, scallop, waterline, pencil en andere). Gebruik een bolfrees.
3. Gebruik voor restbewerking de instelling **Rest roughing** bij de bewerking voor het afruwen, zodat die werkt op wat de eerdere bewerking heeft laten staan.
4. **Generate** voor elke bewerking, **Simulate**, **Deviate**: controleer eerst of er ergens te diep in het stuk is gesneden en daarna of er restmateriaal is.

## Een eenvoudig stuk draaien op een draaibank

1. Klik op de knop voor de machinemodus naast de tabbladen van het lint en kies **Turning**. Het lint bevat nu ook het tabblad **Turn**.
2. Stel het ruwe materiaal in als cilinder en plaats de nulpuntverschuiving bij de klauwplaat of op het kopvlak.
3. Voeg **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** en **Part** toe, in die volgorde, elk met een eigen gereedschap.
4. **Generate** voor elke bewerking op volgorde, **Simulate** en daarna **Post** met de post Fanuc Lathe.

## Een stuk uit plaat snijden

Op een router: volg de volledige uitleg in [Uw eerste routerstuk](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, hoek `G54`, `Drill`, `2D Pocket` en `2D Contour` met bevestigingsbruggetjes — **Tab count**, **Tab width** en **Tab height** onder **Passes** — plus opmerkingen over de RichAuto DSP A11 voor routers in de werkplaats).

Op een plasmatafel: klik op de knop voor de machinemodus en kies **Plasma cutting**, voeg een **Plasma Profile** toe en stel **Compensation** en **Direction** in op de pagina ervan. Maak het gereedschap voor de toorts met **Kerf width**; **Pierce height** staat op de pagina van de bewerking.

**Simulate** en **Post** zoals gewoonlijk.

## Een opdracht opnieuw posten voor een andere machine

1. Open de pagina **Machine** van de opspanning en **Load machine (.mch)**, of kies een andere machine, en kies daarna de bijbehorende post op de pagina **Post**.
2. Genereer de verouderde bewerkingen opnieuw (**Regenerate all stale**, of **Generate** bij elk ervan).
3. **Post**. Lees wat er wordt geweigerd: een weigering vanwege een machinelimiet noemt de as of instelling en de limiet. Pas de opspanning aan, niet de limiet.

## De gereedschapsbibliotheek gebruiken

**Tools** kan een bibliotheek exporteren (**Export library…**) en **Import library…** leest er weer een in, zodat gereedschappen in meerdere opdrachten opnieuw worden gebruikt.

## Een paneelindeling opslaan

Open **View > Panels > Panel setups...** nadat u de panelen hebt gerangschikt. Voer een naam in en kies **Save current setup**. Kies **Load** naast een opgeslagen indeling om deze te herstellen, of **Delete** om deze te verwijderen. **Reset layout** keert terug naar de standaardindeling.

De opgeslagen indeling bewaart de geopende panelen, de afmetingen van de splitsingen, de volgorde van de tabbladen, de actieve tabbladen, de ingeklapte panelen en de posities van zwevende vensters.

U hebt geen opgeslagen indeling nodig om de panelen te houden waar u ze hebt geplaatst. Wanneer CamCraft wordt gesloten, bewaart het de indeling van dat moment, en bij de volgende start wordt die weer geopend: een Properties-deelvenster dat u naar links hebt verplaatst, onder de Browser, staat daar dan nog steeds. **Open with the panels as they were at the last close** is standaard ingeschakeld. Schakel dit uit om met de standaardlay-out te starten. Als u vóór het sluiten de lay-out herstelt (**Reset layout**, of **Reset to default** in dit venster), krijgt u bij de volgende start de standaardlay-out. Als de indeling van de laatste keer sluiten niet kan worden gelezen, wordt de laatste indeling gebruikt die u hebt opgeslagen of geladen, anders de standaardlay-out, en de statusregel vermeldt waarom.

Paneelindelingen zijn toepassingsinstellingen in `panel-setups.json`, los van het project. Het laden van een indeling wijzigt de weergavestatus en komt niet in de geschiedenis voor ongedaan maken.

## Nog niet

Het importeren van een gereedschapsbibliotheek uit een ander systeem en een machinemodus voor de router (houdbruggen werken nu al bij een Contour op de freesmachine) worden hier niet beschreven, omdat ze nog niet op `main` staan.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
