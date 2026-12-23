+++
title = "Almindelige arbejdsgange"
description = "Opskrifter på opgaver, fra planfræsning af en blok til ny postning til en anden maskine."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Korte vejledninger, én pr. opgave. De er ikke et opslagsværk: hver af dem linker til den side, der forklarer skærmbilledet i dybden. Hver opskrift slutter på samme måde: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** og derefter {{ <icon name="act-post" /> }} **Post**, som afviser og nævner problemet ved navn, hvis noget er usikkert (se [Sådan læses en afvisning](@/guide/reference/refusals.md)). En postning, der går igennem, er ingen garanti; læs programmet, og tørkør det ([Postning](@/guide/check-and-post/posting.md)).

Opskrifterne bruger én eksempelmaskindel: `testdata/models/Milling-test.step` i repositoriet, en lille STEP-model. Enhver STEP-maskindel, du selv har, fungerer på samme måde.

Alle opskrifter starter på samme måde: {{ <icon name="folder-open" /> }} **Model** til at importere maskindelen, {{ <icon name="tree-stock" /> }} **Stock** til at beskrive blokken, {{ <icon name="tree-wcs" /> }} **Origin** til at placere nulpunktforskydningen og {{ <icon name="tools" /> }} **Tools** > **New tool…** til at oprette fræserne ([Første kørsel](@/guide/getting-started/first-run.md)).

## Planfræsning af råemnets top

1. Vælg Box på siden **Stock**, og brug **Fit to Models**, så blokken dækker maskindelen. Fit to Models anvender først den akse, form, placering og drejning for råemnet, som du har indtastet som kladde på siden, så du behøver ikke klikke på Apply inden. Hver flade på kassen har sit eget overmål: giv toppen det ekstra materiale, du vil have planfræset væk.
2. Opret en flad fræser eller en planfræser under **Tools** > **New tool…**, som er større end den gennemløbsbredde, du ønsker.
3. Tilføj **Face** på fanen **2D**. Den tager snit fra råemnets top ned til toppen af maskindelen i trin på 0.5 mm. Vil du ændre det, skal du bruge **Cut Z** og, under **Levels**, **Stepdown** på **Heights**. Indstil **Stepover (Y spacing)** på **Passes**.
4. Klik på **Generate** og derefter på **Simulate**: værktøjet skal dække hele toppen af råemnet. **Deviate** viser eventuelt resterende materiale.

Læs mere: [Operationer](@/guide/operations/_index.md).

## Bearbejd en blok i vinkel i to opspændinger

1. Sæt den første side op som ovenfor: **Face** og derefter **Contour** rundt om ydersiden, idet du lader det materiale stå, som du vil beholde til det sidste gennemløb.
2. Setup > **Setups** > **New setup** med **Carry stock and WCS over** markeret. Den nye opspænding starter med en kopi af den førstes råemne og nulpunktforskydning.
3. Placér råemnet og nulpunktforskydningen på ny, så de beskriver den vendte blok (opspændingens Settings-side har justeringen, herunder vendinger som **Flip over X**).
4. På den nye opspændings Settings-side skal du indstille råemnets kilde til det, som den første opspænding efterlader, så verifikationen ser den planfræsede og profilerede blok.
5. Tilføj **Face** ned til den endelige tykkelse. **Generate**, **Simulate**.
6. **Post** skriver programmet for hver opspænding. CamCraft afviser et overført råemne, som det ikke kan verificere, for eksempel mellem opspændinger på forskellige maskiner.

Læs mere: [Opspændinger](@/guide/set-up/setups.md).

## Lomme og kontur på en 2D-maskindel

1. Importér STEP-modellen, og indstil råemnet som ovenfor.
2. Tilføj **Pocket** på fanen **2D**. På **Geometry** skal du vælge lommens bundflade eller dens sløjfe i viewporten (et klik vælger hele fladen).
3. På **Heights** skal du indstille **Bottom Z** ved lommens bund og indstille **Stepdown** under **Levels**. På **Passes** skal du indstille **Stepover** og **Stock to leave**, så skrubningen efterlader materiale til et sletgennemløb.
4. Klik på **Generate**. Tilføj endnu en **Pocket** eller en **Contour** på den samme geometri med **Stock to leave** på nul til sletgennemløbet, og **Contour** rundt om ydersiden på samme måde. Til sletbearbejdning af vægge med et enkelt værktøj kan du også slå **Finish in this operation** til i **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** og **Spring passes**) i stedet for at tilføje en operation mere; behold en separat skrub- og sletoperation, når du har brug for et andet værktøj, en anden indkørselsstrategi eller et separat sletgennemløb med **Pocket**.
5. **Simulate** og **Deviate**; knapperne **Frame gouge** og **Frame rest** flytter visningen til de værste steder.

## Bor og skær gevind i et hulmønster

1. Tilføj **Drill** på fanen **Drill**. Klik på **Detect holes** for at finde hullerne i modellen, eller vælg selv hullerne: klik på **Pick holes** på fanen Geometry, klik derefter på et huls væg eller runde kant i visningen for at tilføje det, og klik på et hul på listen for at fjerne det. Hvert valg er ét fortryd-trin. Klikkene virker i standardvalgtilstanden Models, og det andet klik i et dobbeltklik fjerner ikke hullet igen. Klik på **Stop picking holes**, når du er færdig. Bore og Thread har den samme knap; via MCP gør `add_picked_hole` og `remove_picked_hole` det samme.
2. Vælg cyklussen (**Cycle**): centerboring (spot), boring (drill), universal-dybdeboring (peck), dyb boring (deep) eller gevindskæring (tap). Ved universal-dybdeboring skal du indstille **Peck depth**.
3. Tilføj én operation pr. værktøj: først et NC-forbor, derefter boret, derefter en snittap (eller en **Thread**-operation på fanen **2D** til gevindfræsning).
4. **Generate** for hver, **Simulate** og **Post**. Stiv gevindskæring kræver en maskine, der angiver, at den understøtter det; en maskine uden den understøttelse afvises, og meddelelsen nævner maskinen ved navn.

## Affasning og afgratning af kanter

1. Tilføj **Chamfer** på fanen **2D** til kanter, du vælger, eller **Deburr** på fanen **3D** for at bryde alle kanter.
2. Brug et affasningsværktøj eller en lille kuglefræser; indstil dets størrelse under **Tools**.
3. **Generate**, og derefter **Deviate** for at kontrollere kantbrydningen mod modellen.

## 3D-skrubning og -sletbearbejdning af en overflade

1. Tilføj **Adaptive** på fanen **2D** eller en 3D-strategi til skrubning under **3D Pocket**, med **Stock to leave** på **Passes** til sletspånen.
2. Tilføj **3D Finish**, og vælg en strategi (parallel, scallop, waterline, pencil og andre). Brug en kuglefræser.
3. Til restbearbejdning skal du bruge indstillingen **Rest roughing** på skrubbeoperationen, så den arbejder på det, som den tidligere operation efterlod.
4. **Generate** for hver, **Simulate**, **Deviate**: se først efter overskæring (gouge), derefter efter restmateriale.

## Drej en simpel maskindel på en drejebænk

1. Klik på knappen til maskintilstand ved siden af båndets faner, og vælg **Turning**. Båndet indeholder nu fanen **Turn**.
2. Indstil råemnet som en cylinder og nulpunktforskydningen ved centrerpatronen eller endefladen.
3. Tilføj **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** og **Part** i den rækkefølge, hver med sit eget værktøj.
4. **Generate** for hver i rækkefølge, **Simulate**, og derefter **Post** med Fanuc Lathe-postprocessoren.

## Udskæring af en maskindel af plade

På en overfræser: følg den fulde gennemgang i [Din første maskindel på en overfræser](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, hjørne `G54`, `Drill`, `2D Pocket` og `2D Contour` med holdetapper — **Tab count**, **Tab width** og **Tab height** under **Passes** — samt noter om RichAuto DSP A11 til værkstedets overfræser).

På et plasmabord: klik på knappen til maskintilstand, og vælg **Plasma cutting**, tilføj en **Plasma Profile**, og indstil **Compensation** og **Direction** på dens side. Opret brænderværktøjet med **Kerf width**; **Pierce height** findes på operationens side.

**Simulate** og **Post** som sædvanlig.

## Postprocessér et job igen til en anden maskine

1. Åbn opspændingens side **Machine**, og klik på **Load machine (.mch)**, eller vælg en anden maskine, og vælg derefter dens postprocessor på siden **Post**.
2. Generér de forældede operationer igen (**Regenerate all stale**, eller **Generate** på hver enkelt).
3. **Post**. Læs, hvad der afvises: en afvisning på grund af en maskingrænse nævner aksen eller indstillingen og grænsen. Ret opspændingen, ikke grænsen.

## Brug værktøjsbiblioteket

**Tools** kan eksportere et bibliotek (**Export library…**), og **Import library…** læser det ind igen, så værktøjer genbruges på tværs af job.

## Gem en panelopstilling

Åbn **View > Panels > Panel setups...**, når du har arrangeret panelerne. Indtast et navn, og vælg **Save current setup**. Vælg **Load** ud for en gemt opstilling for at gendanne den, eller **Delete** for at fjerne den. **Reset layout** vender tilbage til standardopstillingen.

Den gemte opstilling bevarer åbne paneler, opdelingsstørrelser, fanernes rækkefølge, aktive faner, sammenklappede paneler og placeringen af flydende vinduer.

Du behøver ikke en gemt opsætning for at beholde panelerne, hvor du har sat dem. Når CamCraft lukkes, bevarer programmet opstillingen fra det øjeblik, og næste start åbner med den: en Properties-rude, som du har flyttet til venstre, under Browser, er der stadig. **Open with the panels as they were at the last close** er slået til som standard. Slå den fra for at starte med standardlayoutet. En nulstilling (**Reset layout**, eller **Reset to default** i dette vindue), før du lukker, giver standardlayoutet ved næste start. Hvis opstillingen fra den seneste lukning ikke kan læses, bruges den seneste opsætning, du har gemt eller indlæst, ellers standardlayoutet, og statuslinjen fortæller hvorfor.

Panelopsætninger er programindstillinger i `panel-setups.json`, adskilt fra projektet. Indlæsning af en opstilling ændrer visningens tilstand og kommer ikke med i fortrydelseshistorikken.

## Endnu ikke

Import af et værktøjsbibliotek fra et andet system og en maskintilstand til overfræser (holdetapper virker i dag på en Contour (kontur) på en fræsemaskine) beskrives ikke her, fordi de endnu ikke er på `main`.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
